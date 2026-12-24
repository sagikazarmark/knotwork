//! The session's Free-graph, sandbox and playback surface: pointer clicks and
//! drags through [`super::free_tool`], keyboard
//! focus and keys, Relax (animated unless reduced motion), sandbox Flips and
//! Terminations, the Validity fixes and the construction player. Every edit
//! is one [`Op`] through the undo log; previews (a vertex being dragged, a
//! Relax in motion) write the Document without the log and are replaced by
//! one command when they end.

use knotwork_core::{
    CrossingId, DartRef, EdgeEnd, EdgeRef, EdgeState, Hand, Knot, StrandId, Termination, TerminationKind,
};

use super::cursor::Dir;
use super::free::{self, FreeHit, Refusal};
use super::free_tool::{ClickCtx, ClickEffect, ClickTool, Hit, reduce};
use super::geometry::P2;
use super::grid_tool::{Input, Mods, PointerKind, Tool};
use super::ops::{Op, VertexEdit};
use super::playback::{PlaybackAction, step as play_step};
use super::sandbox::{self, SandboxHit, SandboxHits};
use super::state::{Action, Fix, FreeAction, KeyName, Locate, RelaxAnim, Session};
use crate::i18n::{Arg, Msg, t, tf};

/// Frames of an animated Relax (about 0.4 s at the UI's 30 ms timer).
pub const RELAX_FRAMES: u32 = 12;

fn vertex_no(v: knotwork_core::FreeVertexId) -> u32 {
    v.0 + 1
}

fn edge_no(e: knotwork_core::FreeEdgeId) -> u32 {
    e.0 + 1
}

/// `{strands}` stands for the new Strand count until the derivation completes it.
fn strands() -> Arg {
    Arg::from("{strands}")
}

/// What a derivation publishes to the Session ([`Session::publish_derived`]):
/// the list offset, the Crossing positions (list mm) and, with the sandbox
/// on, the sandbox sites.
pub fn publication(s: &Session, d: &super::derive::Derived) -> (P2, Vec<P2>, Option<SandboxHits>) {
    let offset = match &d.lists {
        Some(l) => P2::new(l.main.list.header().offset.x, l.main.list.header().offset.y),
        None if d.empty => P2::default(),
        None => s.editor.list_offset,
    };
    let current = d.knot_for == s.doc.design_rev;
    let crossing_at: Vec<P2> = match (&d.scene, current) {
        (Some(sc), true) => sc.crossings.iter().map(|c| P2::new(c.at.x + offset.x, c.at.y + offset.y)).collect(),
        _ => Vec::new(),
    };
    let hits = match (s.editor.sandbox, &d.knot, &d.scene, current) {
        (true, Some(k), Some(sc), true) => Some(sandbox::sandbox_hits(s.doc.design(), k, sc, offset)),
        _ => None,
    };
    (offset, crossing_at, hits)
}

impl Session {
    fn to_scene(&self, list: P2) -> P2 {
        P2::new(list.x - self.editor.list_offset.x, list.y - self.editor.list_offset.y)
    }

    fn to_list(&self, scene: P2) -> P2 {
        P2::new(scene.x + self.editor.list_offset.x, scene.y + self.editor.list_offset.y)
    }

    fn refuse(&mut self, r: Refusal) {
        let msg = t(r.message_id());
        self.ui.notice = Some(msg.clone());
        self.announce(msg);
    }

    /// Commits `op` as one undo entry and announces `text` (with `{strands}`).
    fn commit_edit(&mut self, op: Op, label: Msg, text: String, now_ms: f64) -> bool {
        let ok = self.dispatch(op, label, now_ms);
        if ok {
            self.announce_with_count(text);
        }
        ok
    }

    /// Ends a Free/sandbox gesture: a vertex being dragged goes back.
    pub(super) fn cancel_click_tool(&mut self) {
        if let ClickTool::Dragging { vertex, origin, .. } = self.editor.click_tool.clone() {
            self.restore_vertex(vertex, origin);
        }
        self.editor.click_tool = ClickTool::Idle;
        self.editor.dragging = false;
    }

    /// Writes a vertex back without the undo log (end of a preview).
    fn restore_vertex(&mut self, id: knotwork_core::FreeVertexId, to: knotwork_core::FreeVertex) -> bool {
        let Some(cur) = free::free(self.doc.design()).and_then(|g| g.vertices.get(&id).copied()) else { return false };
        if cur == to {
            return false;
        }
        let op = Op::FreeVertices(vec![VertexEdit { id, before: Some(cur), after: Some(to) }]);
        self.doc.apply(&op).is_ok()
    }

    // ── pointer ────────────────────────────────────────────────────────

    /// The hit radius in mm for `px` CSS pixels at the current zoom.
    fn px_mm(&self, px: f64) -> f64 {
        px / self.editor.viewport.scale()
    }

    /// Hit-test of the active tool at a list-mm point.
    fn tool_hit(&self, at: P2, pointer: PointerKind) -> Option<Hit> {
        let tool = self.editor.tool;
        if tool.is_sandbox() {
            let hits = self.editor.sandbox_hits.as_deref()?;
            let u = hits.unit_mm.max(1e-3);
            return match tool {
                Tool::Flip => {
                    let r = self.px_mm(pointer.hit_radius_px(0.0) + 2.0).max(0.35 * u).min(0.5 * u);
                    hits.crossing_at(at, r).map(|i| Hit::Sandbox(SandboxHit::Crossing(i)))
                }
                _ => {
                    let r = self.px_mm(pointer.hit_radius_px(0.0)).max(0.25 * u).min(0.4 * u);
                    hits.corner_at(at, r).map(|i| Hit::Sandbox(SandboxHit::Corner(i)))
                }
            };
        }
        let g = free::free(self.doc.design())?;
        let vr = self.px_mm(pointer.hit_radius_px(0.0));
        let er = self.px_mm(match pointer {
            PointerKind::Mouse => 8.0,
            PointerKind::Pen => 12.0,
            PointerKind::Touch => 24.0,
        });
        free::hit(g, self.to_scene(at), vr, er).map(Hit::Free)
    }

    /// The pointer path of the Free-graph and sandbox tools. Returns true
    /// when the Document changed.
    pub(super) fn click_pointer(&mut self, input: Input, knot: Option<&Knot>, now_ms: f64) -> bool {
        match input {
            Input::Move { mm, .. } | Input::Down { mm, .. } => self.editor.pointer_mm = Some(mm),
            Input::Leave => self.editor.pointer_mm = None,
            _ => {}
        }
        if let Input::Down { .. } = input
            && self.editor.space_held
        {
            self.editor.space_panned = true;
        }
        let offset = self.editor.list_offset;
        let hit = |at: P2, p: PointerKind| self.tool_hit(at, p);
        let design = self.doc.design();
        let vertex = |v: knotwork_core::FreeVertexId| {
            let x = *free::free(design)?.vertices.get(&v)?;
            Some((P2::new(x.pos[0] + offset.x, x.pos[1] + offset.y), x))
        };
        let ctx = ClickCtx { tool: self.editor.tool, space_held: self.editor.space_held, hit: &hit, vertex: &vertex };
        let (next, effects) = reduce(&self.editor.click_tool, &input, &ctx);
        self.editor.click_tool = next;
        let mut changed = false;
        for e in effects {
            match e {
                ClickEffect::Hover(h) => self.editor.hit_hover = h,
                ClickEffect::Click { hit, at, mods, secondary } => {
                    changed |= self.click(hit, at, mods, secondary, knot, now_ms);
                }
                ClickEffect::DragTo { vertex, to } => changed |= self.drag_to(vertex, to),
                ClickEffect::DragEnd { vertex, origin, commit } => {
                    changed |= self.drag_end(vertex, origin, commit, now_ms);
                }
                ClickEffect::Pan { dx, dy } => {
                    self.editor.navigated = true;
                    self.editor.viewport.pan_px(dx, dy);
                    self.clamp_view();
                }
                ClickEffect::Dragging(d) => self.editor.dragging = d,
            }
        }
        changed
    }

    fn click(&mut self, hit: Option<Hit>, at: P2, mods: Mods, secondary: bool, knot: Option<&Knot>, now: f64) -> bool {
        let tool = self.editor.tool;
        if tool.is_sandbox() {
            return match hit {
                Some(Hit::Sandbox(h)) if !secondary => self.sandbox_click(h, knot, now),
                _ => false,
            };
        }
        if secondary {
            return match hit {
                Some(Hit::Free(h)) => self.delete(h, now),
                _ => {
                    self.end_chain();
                    false
                }
            };
        }
        let fh = match hit {
            Some(Hit::Free(h)) => Some(h),
            _ => None,
        };
        let snap = self.editor.prefs.snap;
        let scene_at = free::snap(self.to_scene(at), snap);
        match (tool, fh) {
            (Tool::AddVertex, None) => self.add_vertex_at(scene_at, now),
            (Tool::EdgeChain, Some(FreeHit::Vertex(v))) => self.chain_to(v, now),
            (Tool::EdgeChain, None) => self.chain_new(scene_at, now),
            (Tool::EdgeState, Some(FreeHit::Edge(e))) => self.cycle_edge(e, mods.shift, now),
            (Tool::Pin, Some(FreeHit::Vertex(v))) => self.toggle_pin(v, now),
            (_, h) => {
                self.focus(h);
                false
            }
        }
    }

    fn drag_to(&mut self, v: knotwork_core::FreeVertexId, to: P2) -> bool {
        if self.knot_locked() {
            return false;
        }
        let to = free::snap(self.to_scene(to), self.editor.prefs.snap);
        let Some(cur) = free::free(self.doc.design()).and_then(|g| free::pos(g, v)) else { return false };
        if cur == to {
            return false;
        }
        // The vertex travels from where it is towards `to` and stops before
        // the first place where the drawing would stop being planar, so a
        // fast drag cannot jump an edge across another.
        let g = free::free(self.doc.design()).unwrap();
        let mut guard = free::MoveGuard::new(g, v);
        let steps = (cur.dist(to) / 0.5).ceil().clamp(1.0, 200.0) as u32;
        let mut reached = None;
        let mut refusal = None;
        for i in 1..=steps {
            let k = f64::from(i) / f64::from(steps);
            let p = P2::new(cur.x + (to.x - cur.x) * k, cur.y + (to.y - cur.y) * k);
            match guard.check(p) {
                None => reached = Some(p),
                // Passing close to another vertex is fine; landing on it is not.
                Some(Refusal::TooClose) if i < steps => {}
                Some(r) => {
                    refusal = Some(r);
                    break;
                }
            }
        }
        let target = match (refusal, reached) {
            (None, _) => Some(to),
            (Some(_), Some(p)) => Some(p),
            (Some(_), None) => None,
        };
        if let Some(r) = refusal {
            // Say why once; the vertex stays at its last valid place.
            let msg = t(r.message_id());
            if self.ui.notice.as_deref() != Some(msg.as_str()) {
                self.ui.notice = Some(msg);
            }
        } else {
            self.ui.notice = None;
        }
        match target.filter(|p| *p != cur).map(|p| free::move_vertex(self.doc.design(), v, p)) {
            Some(Ok(op)) => self.doc.apply(&op).is_ok(),
            _ => false,
        }
    }

    fn drag_end(
        &mut self,
        v: knotwork_core::FreeVertexId,
        origin: knotwork_core::FreeVertex,
        commit: bool,
        now: f64,
    ) -> bool {
        let Some(cur) = free::free(self.doc.design()).and_then(|g| g.vertices.get(&v).copied()) else { return false };
        let restored = self.restore_vertex(v, origin);
        if !commit || cur == origin {
            return restored;
        }
        let op = Op::FreeVertices(vec![VertexEdit { id: v, before: Some(origin), after: Some(cur) }]);
        let label = Msg::new("history-free-move").arg("n", vertex_no(v));
        let text = tf("a11y-free-moved", &[("n", vertex_no(v).into()), ("strands", strands())]);
        self.commit_edit(op, label, text, now);
        true
    }

    // ── commands ───────────────────────────────────────────────────────

    fn add_vertex_at(&mut self, at: P2, now: f64) -> bool {
        match free::add_vertex(self.doc.design(), at) {
            Ok((op, id)) => {
                let label = Msg::new("history-free-add-vertex").arg("n", vertex_no(id));
                let text = tf("a11y-free-vertex", &[("n", vertex_no(id).into()), ("strands", strands())]);
                let ok = self.commit_edit(op, label, text, now);
                if ok {
                    self.editor.free_focus = Some(FreeHit::Vertex(id));
                }
                ok
            }
            Err(r) => {
                self.refuse(r);
                false
            }
        }
    }

    fn edge_label(&self, a: knotwork_core::FreeVertexId, b: knotwork_core::FreeVertexId) -> (Msg, String) {
        (
            Msg::new("history-free-add-edge").arg("a", vertex_no(a)).arg("b", vertex_no(b)),
            tf("a11y-free-edge", &[("a", vertex_no(a).into()), ("b", vertex_no(b).into()), ("strands", strands())]),
        )
    }

    /// An Edge-chain click on vertex `v`: starts the chain, extends it with
    /// an edge, or (on the chain's own end) ends it.
    fn chain_to(&mut self, v: knotwork_core::FreeVertexId, now: f64) -> bool {
        self.editor.free_focus = Some(FreeHit::Vertex(v));
        match self.editor.chain {
            None => {
                self.editor.chain = Some(v);
                self.announce(tf("a11y-free-chain-start", &[("n", vertex_no(v).into())]));
                false
            }
            Some(from) if from == v => {
                self.end_chain();
                false
            }
            Some(from) => match free::add_edge(self.doc.design(), from, v) {
                Ok((op, _)) => {
                    let (label, text) = self.edge_label(from, v);
                    let ok = self.commit_edit(op, label, text, now);
                    if ok {
                        self.editor.chain = Some(v);
                    }
                    ok
                }
                Err(r) => {
                    self.refuse(r);
                    false
                }
            },
        }
    }

    /// An Edge-chain click on empty space: a new vertex, joined to the chain.
    fn chain_new(&mut self, at: P2, now: f64) -> bool {
        let Some(from) = self.editor.chain else {
            let ok = self.add_vertex_at(at, now);
            if let (true, Some(FreeHit::Vertex(v))) = (ok, self.editor.free_focus) {
                self.editor.chain = Some(v);
            }
            return ok;
        };
        match free::add_vertex_and_edge(self.doc.design(), from, at) {
            Ok((op, id)) => {
                let (label, text) = self.edge_label(from, id);
                let ok = self.commit_edit(op, label, text, now);
                if ok {
                    self.editor.chain = Some(id);
                    self.editor.free_focus = Some(FreeHit::Vertex(id));
                }
                ok
            }
            Err(r) => {
                self.refuse(r);
                false
            }
        }
    }

    fn end_chain(&mut self) {
        if self.editor.chain.take().is_some() {
            self.announce(t("a11y-free-chain-end"));
        }
    }

    fn cycle_edge(&mut self, e: knotwork_core::FreeEdgeId, reverse: bool, now: f64) -> bool {
        self.editor.free_focus = Some(FreeHit::Edge(e));
        let Some((op, state)) = free::cycle_state(self.doc.design(), e, reverse, self.editor.sandbox) else {
            return false;
        };
        let key = free::state_key(state);
        let label = Msg::new("history-free-state").arg("n", edge_no(e)).arg("state", key);
        let text = tf("a11y-free-state", &[("n", edge_no(e).into()), ("state", key.into()), ("strands", strands())]);
        self.commit_edit(op, label, text, now)
    }

    fn toggle_pin(&mut self, v: knotwork_core::FreeVertexId, now: f64) -> bool {
        self.editor.free_focus = Some(FreeHit::Vertex(v));
        let Some(pinned) = free::free(self.doc.design()).and_then(|g| g.vertices.get(&v)).map(|x| !x.pinned) else {
            return false;
        };
        let Some(op) = free::set_pin(self.doc.design(), v, pinned) else { return false };
        let label = Msg::new("history-free-pin").arg("n", vertex_no(v)).arg("pinned", pinned);
        let ok = self.dispatch(op, label, now);
        if ok {
            self.announce(tf("a11y-free-pin", &[("n", vertex_no(v).into()), ("pinned", pinned.into())]));
        }
        ok
    }

    fn delete(&mut self, h: FreeHit, now: f64) -> bool {
        let design = self.doc.design().clone();
        let (op, label, text) = match h {
            FreeHit::Vertex(v) => (
                free::delete_vertex(&design, v),
                Msg::new("history-free-delete-vertex").arg("n", vertex_no(v)),
                tf("a11y-free-deleted-vertex", &[("n", vertex_no(v).into()), ("strands", strands())]),
            ),
            FreeHit::Edge(e) => (
                free::delete_edge(&design, e),
                Msg::new("history-free-delete-edge").arg("n", edge_no(e)),
                tf("a11y-free-deleted-edge", &[("n", edge_no(e).into()), ("strands", strands())]),
            ),
        };
        let Some(op) = op else { return false };
        if self.editor.chain.is_some_and(|c| h == FreeHit::Vertex(c)) {
            self.editor.chain = None;
        }
        if self.editor.free_focus == Some(h) {
            self.editor.free_focus = None;
        }
        self.commit_edit(op, label, text, now)
    }

    /// Moves the keyboard focus and describes the element.
    fn focus(&mut self, h: Option<FreeHit>) {
        self.editor.free_focus = h;
        let Some(g) = free::free(self.doc.design()) else { return };
        let text = match h {
            Some(FreeHit::Vertex(v)) => {
                let Some(x) = g.vertices.get(&v) else { return };
                let degree = g.edges.values().filter(|e| e.a == v || e.b == v).count();
                tf(
                    "a11y-free-focus-vertex",
                    &[("n", vertex_no(v).into()), ("degree", degree.into()), ("pinned", x.pinned.into())],
                )
            }
            Some(FreeHit::Edge(e)) => {
                let Some(x) = g.edges.get(&e) else { return };
                tf(
                    "a11y-free-focus-edge",
                    &[
                        ("n", edge_no(e).into()),
                        ("a", vertex_no(x.a).into()),
                        ("b", vertex_no(x.b).into()),
                        ("state", free::state_key(x.state).into()),
                    ],
                )
            }
            None => return,
        };
        self.announce(text);
    }

    // ── keyboard ───────────────────────────────────────────────────────

    /// Keys of Free graphs (and the sandbox keys of Grids): `Some(used)`
    /// when handled here, `None` to fall through to the shared table.
    pub(super) fn free_key(&mut self, key: KeyName, mods: Mods, knot: Option<&Knot>, now: f64) -> Option<bool> {
        use KeyName as K;
        if !self.is_free() {
            if !self.editor.sandbox {
                return None;
            }
            return match key {
                K::Char('i') => {
                    self.flip_at_cursor(now);
                    Some(true)
                }
                K::Char('u') => {
                    self.cut_at_cursor(knot, now);
                    Some(true)
                }
                _ => None,
            };
        }
        let tool = |s: &mut Session, t: Tool| {
            s.act(Action::SetTool(t), knot, now);
            Some(true)
        };
        match key {
            K::Nav(d) => {
                self.free_nav(d, mods.shift, now);
                Some(true)
            }
            K::Enter => {
                self.free_enter(mods.shift, knot, now);
                Some(true)
            }
            K::Escape => {
                self.cancel_click_tool();
                self.end_chain();
                self.editor.measure = None;
                self.editor.guide_drag = None;
                self.editor.located = None;
                Some(true)
            }
            K::Delete | K::Backspace => {
                if let Some(h) = self.editor.free_focus {
                    self.delete(h, now);
                }
                Some(true)
            }
            K::Char(']') | K::Char('.') => {
                self.focus_step(1);
                Some(true)
            }
            K::Char('[') | K::Char(',') => {
                self.focus_step(-1);
                Some(true)
            }
            K::Char('a') => {
                let at = self.centre_scene();
                self.add_vertex_at(at, now);
                Some(true)
            }
            K::Char('c') => {
                if let Some(FreeHit::Vertex(v)) = self.editor.free_focus {
                    self.chain_to(v, now);
                }
                Some(true)
            }
            K::Char('r') if mods.shift => {
                self.free_action(FreeAction::Relax, knot, now);
                Some(true)
            }
            K::Char('i') if self.editor.sandbox => {
                if let Some(FreeHit::Edge(e)) = self.editor.free_focus {
                    self.flip_edge(EdgeRef::Free(e), now);
                }
                Some(true)
            }
            K::Char('x') if self.editor.sandbox => {
                if let Some(FreeHit::Edge(e)) = self.editor.free_focus {
                    let r = DartRef { edge: EdgeRef::Free(e), end: EdgeEnd::A, hand: Hand::Left };
                    self.cut_dart(r, knot, now);
                }
                Some(true)
            }
            K::Char('v') if !mods.shift => tool(self, Tool::AddVertex),
            K::Char('e') => tool(self, Tool::EdgeChain),
            K::Char('t') => tool(self, Tool::EdgeState),
            K::Char('o') => tool(self, Tool::MoveVertex),
            K::Char('k') => tool(self, Tool::Pin),
            // Grid-only keys do nothing here.
            K::Char('h' | 'v' | 'b' | 'm' | 's' | 'n' | 'x') => Some(true),
            _ => None,
        }
    }

    /// The viewport centre in scene mm, snapped.
    fn centre_scene(&self) -> P2 {
        free::snap(self.to_scene(self.editor.viewport.centre), self.editor.prefs.snap)
    }

    fn focus_step(&mut self, by: i32) {
        let Some(g) = free::free(self.doc.design()) else { return };
        let order = free::focus_order(g);
        if order.is_empty() {
            return;
        }
        let n = order.len() as i32;
        let i = match self.editor.free_focus.and_then(|f| order.iter().position(|x| *x == f)) {
            Some(i) => (i as i32 + by).rem_euclid(n),
            None if by > 0 => 0,
            None => n - 1,
        };
        self.focus(Some(order[i as usize]));
        self.reveal_focus();
    }

    /// Scrolls the focused element into view.
    fn reveal_focus(&mut self) {
        let Some(g) = free::free(self.doc.design()) else { return };
        let at = match self.editor.free_focus {
            Some(FreeHit::Vertex(v)) => free::pos(g, v),
            Some(FreeHit::Edge(e)) => {
                g.edges.get(&e).and_then(|x| Some(free::midpoint(free::pos(g, x.a)?, free::pos(g, x.b)?, x.bend)))
            }
            None => None,
        };
        if let Some(at) = at {
            let at = self.to_list(at);
            let vb = self.editor.viewport.view_box();
            if !vb.padded(-0.05).contains(at) {
                self.editor.viewport.centre = at;
            }
        }
    }

    fn free_nav(&mut self, d: Dir, shift: bool, now: f64) {
        let step = if shift { 10.0 } else { 1.0 };
        let delta = match d {
            Dir::Left => Some((-step, 0.0)),
            Dir::Right => Some((step, 0.0)),
            Dir::Up => Some((0.0, -step)),
            Dir::Down => Some((0.0, step)),
            Dir::Home | Dir::First => {
                self.editor.free_focus = None;
                self.focus_step(1);
                None
            }
            Dir::End => {
                self.editor.free_focus = None;
                self.focus_step(-1);
                None
            }
            Dir::PageDown => {
                self.focus_step(1);
                None
            }
            Dir::PageUp => {
                self.focus_step(-1);
                None
            }
        };
        let Some((dx, dy)) = delta else { return };
        match self.editor.free_focus {
            Some(FreeHit::Vertex(v)) => {
                let Some(p) = free::free(self.doc.design()).and_then(|g| free::pos(g, v)) else { return };
                let to = P2::new(p.x + dx, p.y + dy);
                match free::move_vertex(self.doc.design(), v, to) {
                    Ok(op) => {
                        let label = Msg::new("history-free-move").arg("n", vertex_no(v));
                        let text = tf("a11y-free-moved", &[("n", vertex_no(v).into()), ("strands", strands())]);
                        self.commit_edit(op, label, text, now);
                        self.reveal_focus();
                    }
                    Err(r) => self.refuse(r),
                }
            }
            _ => self.focus_step(if dx + dy > 0.0 { 1 } else { -1 }),
        }
    }

    /// Enter (or a released Space): the active tool acts on the focused element.
    pub(super) fn free_enter(&mut self, shift: bool, knot: Option<&Knot>, now: f64) {
        let focus = self.editor.free_focus;
        match (self.editor.tool, focus) {
            (Tool::AddVertex, _) => {
                let at = self.centre_scene();
                self.add_vertex_at(at, now);
            }
            (Tool::EdgeChain, Some(FreeHit::Vertex(v))) => {
                self.chain_to(v, now);
            }
            (Tool::EdgeState, Some(FreeHit::Edge(e))) => {
                self.cycle_edge(e, shift, now);
            }
            (Tool::Pin, Some(FreeHit::Vertex(v))) => {
                self.toggle_pin(v, now);
            }
            (Tool::Flip, Some(FreeHit::Edge(e))) => {
                self.flip_edge(EdgeRef::Free(e), now);
            }
            (Tool::Cut, Some(FreeHit::Edge(e))) => {
                let r = DartRef { edge: EdgeRef::Free(e), end: EdgeEnd::A, hand: Hand::Left };
                self.cut_dart(r, knot, now);
            }
            (_, None) => self.focus_step(1),
            (_, h) => self.focus(h),
        }
    }

    // ── Free-graph actions ─────────────────────────────────────────────

    /// A Free-graph command from the panel or a key.
    pub(super) fn free_action(&mut self, a: FreeAction, _knot: Option<&Knot>, now: f64) -> bool {
        match a {
            FreeAction::Relax => self.relax(now),
            FreeAction::RelaxFrame => self.relax_frame(now),
            FreeAction::DeleteFocused => self.editor.free_focus.is_some_and(|h| self.delete(h, now)),
            FreeAction::TogglePinFocused => match self.editor.free_focus {
                Some(FreeHit::Vertex(v)) => self.toggle_pin(v, now),
                _ => false,
            },
            FreeAction::EndChain => {
                self.end_chain();
                false
            }
            FreeAction::Focus(h) => {
                self.focus(h);
                self.reveal_focus();
                false
            }
        }
    }

    fn relax(&mut self, now: f64) -> bool {
        if self.knot_locked() {
            return false;
        }
        match free::relax(self.doc.design()) {
            Ok(Some(op)) if self.ui.reduced_motion => self.commit_relax(op, now),
            Ok(Some(op)) => {
                self.editor.relax_anim = Some(RelaxAnim { op, frame: 0, frames: RELAX_FRAMES });
                self.relax_frame(now)
            }
            Ok(None) => {
                self.announce(t("a11y-free-relax-none"));
                false
            }
            Err(r) => {
                self.refuse(r);
                false
            }
        }
    }

    fn commit_relax(&mut self, op: Op, now: f64) -> bool {
        let n = match &op {
            Op::FreeVertices(e) => e.len(),
            _ => 0,
        };
        let label = Msg::new("history-free-relax").arg("n", n);
        let text = tf("a11y-free-relaxed", &[("n", n.into()), ("strands", strands())]);
        self.commit_edit(op, label, text, now)
    }

    /// One frame of an animated Relax (eased positions written without the
    /// log); the last frame commits the command. True when the Document changed.
    pub fn relax_frame(&mut self, now: f64) -> bool {
        if self.editor.layers.locked(super::layers::LayerId::Knot) {
            self.finish_relax(now);
            return false;
        }
        let Some(anim) = self.editor.relax_anim.as_mut() else { return false };
        anim.frame += 1;
        let (frame, frames) = (anim.frame, anim.frames);
        if frame >= frames {
            self.finish_relax(now);
            return true;
        }
        let Op::FreeVertices(edits) = anim.op.clone() else { return false };
        let s = f64::from(frame) / f64::from(frames);
        let k = s * s * (3.0 - 2.0 * s);
        let g = free::free(self.doc.design()).cloned();
        let Some(g) = g else { return false };
        let step: Vec<VertexEdit> = edits
            .iter()
            .filter_map(|e| {
                let (from, to, cur) = (e.before?, e.after?, *g.vertices.get(&e.id)?);
                let pos = [from.pos[0] + (to.pos[0] - from.pos[0]) * k, from.pos[1] + (to.pos[1] - from.pos[1]) * k];
                Some(VertexEdit { id: e.id, before: Some(cur), after: Some(knotwork_core::FreeVertex { pos, ..cur }) })
            })
            .collect();
        self.doc.apply(&Op::FreeVertices(step)).is_ok()
    }

    /// Ends an animated Relax: back to the start positions without the log,
    /// then the whole Relax as one command.
    pub(super) fn finish_relax(&mut self, now: f64) {
        let Some(anim) = self.editor.relax_anim.take() else { return };
        let Op::FreeVertices(edits) = &anim.op else { return };
        let g = free::free(self.doc.design()).cloned().unwrap_or_default();
        let back: Vec<VertexEdit> = edits
            .iter()
            .map(|e| VertexEdit { id: e.id, before: g.vertices.get(&e.id).copied(), after: e.before })
            .collect();
        let _ = self.doc.apply(&Op::FreeVertices(back));
        self.commit_relax(anim.op, now);
    }

    // ── sandbox ────────────────────────────────────────────────────────

    pub(super) fn set_sandbox(&mut self, on: bool) {
        if self.editor.sandbox == on {
            return;
        }
        self.editor.sandbox = on;
        if !on {
            if self.editor.tool.is_sandbox() {
                self.editor.tool = if self.is_free() { Tool::EdgeState } else { Tool::Break };
            }
            self.editor.sandbox_hits = None;
            self.editor.hit_hover = None;
        }
        self.announce(tf("a11y-sandbox", &[("on", on.into())]));
    }

    fn sandbox_click(&mut self, h: SandboxHit, knot: Option<&Knot>, now: f64) -> bool {
        let Some(hits) = self.editor.sandbox_hits.clone() else { return false };
        match h {
            SandboxHit::Crossing(i) => match hits.crossings.get(i) {
                Some(c) => self.flip_edge(c.edge, now),
                None => false,
            },
            SandboxHit::Corner(i) => match hits.corners.get(i) {
                Some(c) => self.cut_dart(c.dart, knot, now),
                None => false,
            },
        }
    }

    /// Toggles the Flip at an edge that carries a Crossing.
    fn flip_edge(&mut self, edge: EdgeRef, now: f64) -> bool {
        let design = self.doc.design().clone();
        // Only edges with a Crossing (state Cross or Flip).
        let crossing = match (edge, free::free(&design), design.as_grid()) {
            (EdgeRef::Free(id), Some(g), _) => {
                g.edges.get(&id).is_some_and(|e| matches!(e.state, EdgeState::Cross | EdgeState::Flip))
            }
            (EdgeRef::Pivot(p), _, Some(g)) => g.is_active_pivot(p) && g.break_at(p) == knotwork_core::Break::None,
            _ => false,
        };
        if !crossing {
            return false;
        }
        let n = self
            .editor
            .sandbox_hits
            .as_ref()
            .and_then(|h| h.crossings.iter().find(|c| c.edge == edge).map(|c| c.crossing + 1))
            .unwrap_or(0);
        let on = !design.flips.contains(&edge);
        let op = sandbox::toggle_flip(&design, edge);
        let label = Msg::new("history-flip").arg("n", n).arg("on", on);
        let text = tf("a11y-flip", &[("n", n.into()), ("on", on.into()), ("strands", strands())]);
        self.commit_edit(op, label, text, now)
    }

    /// Cuts (or un-cuts) the strand piece at a stable dart reference with the
    /// Cut tool's kind: Point, Loop or Zoomorph at once; Merge on the second
    /// end picked. A cut corner (either end of a Merge) is un-cut.
    fn cut_dart(&mut self, r: DartRef, knot: Option<&Knot>, now: f64) -> bool {
        let Some(knot) = knot else { return false };
        let sc = knot.scaffold();
        let Some(corner) = sandbox::corner_of(sc, r) else { return false };
        let design = self.doc.design().clone();
        if let Some(i) = sandbox::termination_at(&design, sc, corner) {
            self.editor.merge_first = None;
            let op = sandbox::remove_termination(&design, i);
            let label = Msg::new("history-cut").arg("on", false);
            let text = tf("a11y-cut", &[("on", false.into()), ("strands", strands())]);
            return self.commit_edit(op, label, text, now);
        }
        if sc.termination_at(corner).is_some() {
            return false; // an Open-border stub or a Border end
        }
        let here = sandbox::dart_ref(sc, corner);
        let kind = self.editor.cut_kind;
        let t = match kind.kind(&self.editor.zoomorph_glyph) {
            Some(k) => Termination { at: here, kind: k },
            None => match self.editor.merge_first.take() {
                None => {
                    self.editor.merge_first = Some(here);
                    self.announce(t("a11y-merge-first"));
                    return false;
                }
                Some(first) if sandbox::corner_of(sc, first) == Some(corner) => {
                    self.announce(t("a11y-merge-cancelled"));
                    return false;
                }
                Some(first) => Termination { at: first, kind: TerminationKind::Merge { with: here } },
            },
        };
        let op = sandbox::add_termination(&design, t);
        // A Merge may be refused by the core (a corner merges once only).
        let mut probe = self.doc.document.clone();
        if let Err(e) = op
            .apply(&mut probe)
            .map_err(|e| e.to_string())
            .and_then(|_| probe.design.weave().map(|_| ()).map_err(|e| e.to_string()))
        {
            let msg = tf("cut-refused", &[("msg", e.into())]);
            self.ui.notice = Some(msg.clone());
            self.announce(msg);
            return false;
        }
        let (label, text) = if kind == sandbox::CutKind::Point {
            (Msg::new("history-cut").arg("on", true), tf("a11y-cut", &[("on", true.into()), ("strands", strands())]))
        } else {
            (
                Msg::new("history-termination").arg("kind", kind.key()),
                tf("a11y-termination", &[("kind", kind.key().into()), ("strands", strands())]),
            )
        };
        self.commit_edit(op, label, text, now)
    }

    fn flip_at_cursor(&mut self, now: f64) {
        let p = self.editor.cursor.pivot;
        self.flip_edge(EdgeRef::Pivot(p), now);
    }

    fn cut_at_cursor(&mut self, knot: Option<&Knot>, now: f64) {
        let p = self.editor.cursor.pivot;
        let border = super::borders::is_border(self.doc.design()) && self.user_pivot(p);
        if border || self.doc.grid().is_some_and(|g| g.is_active_pivot(p)) {
            self.cut_dart(DartRef { edge: EdgeRef::Pivot(p), end: EdgeEnd::A, hand: Hand::Left }, knot, now);
        }
    }

    /// A Validity fix as one undo entry.
    pub(super) fn fix(&mut self, f: Fix, knot: Option<&Knot>, now: f64) -> bool {
        let Some(knot) = knot else { return false };
        let design = self.doc.design().clone();
        let (op, label) = match f {
            Fix::RemoveFlip(c) => (
                sandbox::remove_flip(&design, knot, CrossingId(c)),
                Msg::new("history-fix-remove-flip").arg("n", c + 1),
            ),
            Fix::RemoveAllFlips => (sandbox::remove_all_flips(&design, knot), Msg::new("history-fix-remove-all-flips")),
            Fix::MoveTermination(s) => (
                sandbox::move_termination(&design, knot, StrandId(s)),
                Msg::new("history-fix-move-termination").arg("n", s + 1),
            ),
            Fix::MakePlain => (sandbox::make_plain(&design), Msg::new("history-fix-make-plain")),
        };
        match op {
            Some(op) => self.commit(op, label, now),
            None => false,
        }
    }

    /// Selects and shows a Crossing or Strand (a Validity chip).
    pub(super) fn locate(&mut self, l: Option<Locate>, knot: Option<&Knot>) {
        self.editor.located = l;
        self.editor.selection.strands.clear();
        let at = match l {
            Some(Locate::Crossing(c)) => {
                self.announce(tf("a11y-located-crossing", &[("n", (c + 1).into())]));
                self.editor.crossing_at.get(c as usize).copied()
            }
            Some(Locate::Strand(s)) => {
                self.editor.selection.strands.insert(s);
                self.announce(tf("a11y-located-strand", &[("n", (s + 1).into())]));
                knot.and_then(|k| k.strands().get(s as usize))
                    .and_then(|st| st.passes.first())
                    .and_then(|p| self.editor.crossing_at.get(p.crossing.0 as usize).copied())
            }
            None => None,
        };
        if let Some(at) = at {
            let vb = self.editor.viewport.view_box();
            if !vb.padded(-0.1).contains(at) {
                self.editor.viewport.centre = at;
            }
        }
    }

    /// Publishes what the last derivation placed: the list offset (a Free
    /// graph's view follows its drawing when the offset moves), the Crossing
    /// positions and, with the sandbox on, the sandbox sites.
    pub fn publish_derived(&mut self, offset: P2, crossing_at: Vec<P2>, hits: Option<SandboxHits>) {
        let old = self.editor.list_offset;
        if self.is_free() && offset != old {
            self.editor.viewport.centre.x += offset.x - old.x;
            self.editor.viewport.centre.y += offset.y - old.y;
        }
        self.editor.list_offset = offset;
        self.editor.crossing_at = std::rc::Rc::new(crossing_at);
        self.editor.sandbox_hits = hits.map(std::rc::Rc::new);
    }

    // ── playback ───────────────────────────────────────────────────────

    /// A player input; announces the step when it changes.
    pub(super) fn playback(&mut self, a: PlaybackAction) {
        if a == PlaybackAction::Open && self.doc.grid().is_none() {
            let msg = t("playback-grid-only");
            self.ui.notice = Some(msg.clone());
            self.announce(msg);
            return;
        }
        let reduced = self.ui.reduced_motion;
        let opened = a == PlaybackAction::Open;
        let changed = self.editor.playback.act(a, reduced);
        if changed || opened {
            let n = self.editor.playback.step;
            let title = t(play_step(n).title_id);
            self.announce(tf("a11y-playback-step", &[("n", n.into()), ("title", title.into())]));
        }
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;
    use crate::core::layers::LayerId;
    use crate::core::state::{LayerAction, OverrideAction};

    #[test]
    fn locked_free_graph_refuses_keyboard_inspector_and_external_commands() {
        let mut s = Session::new(free::new_document());
        assert!(s.add_vertex_at(P2::new(0.0, 0.0), 0.0));
        let Some(FreeHit::Vertex(a)) = s.editor.free_focus else { panic!() };
        assert!(s.add_vertex_at(P2::new(20.0, 0.0), 1.0));
        let Some(FreeHit::Vertex(b)) = s.editor.free_focus else { panic!() };
        let (op, edge) = free::add_edge(s.doc.design(), a, b).unwrap();
        assert!(s.commit(op, Msg::new("edge"), 2.0));
        s.act(Action::Layer(LayerAction::Locked(LayerId::Knot, true)), None, 3.0);
        let document = s.document_snapshot();
        let history = s.history.clone();
        for key in [KeyName::Delete, KeyName::Backspace, KeyName::Char('a'), KeyName::Nav(Dir::Right)] {
            s.editor.free_focus = Some(FreeHit::Vertex(a));
            s.editor.tool = Tool::MoveVertex;
            s.key(key, Mods::default(), None, 4.0);
            assert_eq!(s.document_snapshot(), document, "{key:?}");
        }
        for action in [FreeAction::DeleteFocused, FreeAction::TogglePinFocused, FreeAction::Relax] {
            s.editor.free_focus = Some(FreeHit::Vertex(a));
            s.act(Action::Free(action), None, 5.0);
            assert_eq!(s.document_snapshot(), document, "{action:?}");
        }
        s.editor.free_focus = Some(FreeHit::Edge(edge));
        s.editor.tool = Tool::EdgeState;
        s.key(KeyName::Enter, Mods::default(), None, 6.0);
        s.act(Action::Override(OverrideAction::VertexCusp(a, Some("round".into()))), None, 7.0);
        let op = free::move_vertex(s.doc.design(), a, P2::new(1.0, 1.0)).unwrap();
        assert!(!s.commit(op, Msg::new("move"), 8.0));
        assert_eq!(s.document_snapshot(), document);
        assert_eq!(s.history, history);
        assert!(s.editor.relax_anim.is_none());
        // Focus navigation remains available while locked.
        s.key(KeyName::Char(']'), Mods::default(), None, 9.0);
        assert!(s.editor.free_focus.is_some());
        s.act(Action::Layer(LayerAction::Locked(LayerId::Knot, false)), None, 10.0);
        assert!(s.add_vertex_at(P2::new(40.0, 0.0), 11.0));
    }
}
