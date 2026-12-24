//! The session's pen/touch routing, Polar and lattice editing, underlay,
//! layers, clipboard and per-element overrides. Every Document edit is one [`Op`](crate::core::ops::Op) through the
//! undo log; underlay and layer changes are editor settings stored in the
//! Document's `editor` block (not undo entries, like guides).

use std::collections::BTreeSet;
use std::rc::Rc;

use knotwork_core::{Break, Knot, Pivot};

use super::clipboard::{Fragment, PasteError};
use super::cursor::{Dir, PivotCursor, pivot_row_col};
use super::explain::break_id;
use super::geometry::{GridFrame, P2, RectMm};
use super::grid_tool::{Button, Ctx, Gesture, Input, Mods, PointerKind, Tool};
use super::layers::LayerId;
use super::overrides;
use super::pointer::Route;
use super::sites::{SiteCtx, Sites, uses_sites};
use super::state::{Action, ClipAction, ContextMenu, LayerAction, OverrideAction, PasteAt, Session, UnderlayAction};
use super::underlay::{Stored, Underlay, UnderlayDrag};
use crate::i18n::{Arg, Msg, t, tf};

/// What a raw pointer event is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// `pointerdown` with this button.
    Down(Button),
    /// `pointermove` (contact or hover).
    Move,
    /// `pointerup`.
    Up,
    /// `pointercancel`.
    Cancel,
    /// `pointerleave`.
    Leave,
}

/// A raw pointer event from the canvas (canvas-local px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerEv {
    /// `pointerId`.
    pub id: i32,
    /// `pointerType`.
    pub kind: PointerKind,
    /// What happened.
    pub phase: Phase,
    /// Where (canvas px).
    pub px: P2,
    /// Modifiers.
    pub mods: Mods,
    /// When (ms).
    pub t_ms: f64,
}

/// What [`Session::pointer_event`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PointerOutcome {
    /// The Document changed.
    pub changed: bool,
    /// Start the long-press timer for this pointer.
    pub long_press_timer: bool,
}

impl Session {
    // ── pen and touch ───────────────────────────────────────────

    /// Routes one raw pointer event through the gesture recogniser (palm
    /// rejection, pinch, long press) to the tools.
    pub fn pointer_event(
        &mut self,
        ev: PointerEv,
        frame: Option<&GridFrame>,
        knot: Option<&Knot>,
        now_ms: f64,
    ) -> PointerOutcome {
        let PointerEv { id, kind, phase, px, mods, t_ms } = ev;
        // The pointer takes over from the keyboard: the Pivot cursor's ring
        // goes until the next keyboard move (`:focus-visible` convention).
        if matches!(phase, Phase::Down(_)) {
            self.editor.cursor_visible = false;
        }
        // 44 px targets once a finger or pen has been used — switched on when the
        // gesture ends, so the layout does not shift under the finger mid-tap.
        if kind != PointerKind::Mouse && matches!(phase, Phase::Up | Phase::Cancel) {
            self.ui.coarse = true;
        }
        if kind != PointerKind::Touch && matches!(phase, Phase::Move | Phase::Down(_)) {
            self.editor.hover_kind = kind;
        } else if kind == PointerKind::Touch && matches!(phase, Phase::Down(_)) {
            self.editor.hover_kind = PointerKind::Touch;
        }
        let g = &mut self.editor.gestures;
        let route = match phase {
            Phase::Down(_) => g.down(id, kind, px, t_ms),
            Phase::Move => g.moved(id, kind, px, t_ms),
            Phase::Up => g.up(id, kind, t_ms),
            Phase::Cancel => g.cancel(id),
            Phase::Leave if kind == PointerKind::Touch => Route::Ignore,
            Phase::Leave => Route::Tool,
        };
        let timer = matches!(phase, Phase::Down(_)) && self.editor.gestures.wants_timer(id);
        let mm = self.editor.viewport.px_to_mm(px);
        let mut out = PointerOutcome { changed: false, long_press_timer: timer };
        let to_tool = |s: &mut Session| -> bool {
            let input = match phase {
                Phase::Down(button) => Input::Down { px, mm, button, mods, pointer: kind, t_ms },
                Phase::Move => Input::Move { px, mm, mods },
                Phase::Up => Input::Up { px, mm, mods, t_ms },
                Phase::Cancel => Input::Cancel,
                Phase::Leave => Input::Leave,
            };
            if let Phase::Down(b) = phase {
                s.editor.context = None;
                if b == Button::Secondary && !s.is_free() && !s.editor.tool.is_sandbox() {
                    return s.secondary_at(px, kind, frame, now_ms);
                }
            }
            s.pointer(input, frame, knot, now_ms)
        };
        match route {
            Route::Ignore | Route::PinchEnd => {}
            Route::PinchStart => {
                self.pointer(Input::Cancel, frame, knot, now_ms);
                self.editor.context = None;
            }
            Route::Pinch { centre, scale, pan } => {
                self.editor.navigated = true;
                self.editor.viewport.pan_px(pan.x, pan.y);
                let z = self.editor.viewport.zoom * scale;
                self.editor.viewport.zoom_about(centre, z);
                self.clamp_view();
            }
            Route::CancelThenTool => {
                self.pointer(Input::Cancel, frame, knot, now_ms);
                if !matches!(phase, Phase::Cancel) {
                    out.changed = to_tool(self);
                }
            }
            Route::Tool => out.changed = to_tool(self),
        }
        // A released finger no longer hovers. Keep the last hit for inspection,
        // but don't leave a forecast for the next tap over the completed edit.
        if kind == PointerKind::Touch && matches!(phase, Phase::Up | Phase::Cancel) {
            self.editor.what_if = None;
        }
        out
    }

    /// The long-press timer fired: a still finger or pen gets the secondary
    /// action (clear the Break under it, else the context menu).
    pub(super) fn long_press(&mut self, id: i32, knot: Option<&Knot>, now_ms: f64) -> bool {
        let Some(px) = self.editor.gestures.long_press(id, now_ms) else { return false };
        let frame = self.editor.frame;
        self.pointer(Input::Cancel, frame.as_ref(), knot, now_ms);
        if self.is_free() || self.editor.tool.is_sandbox() {
            // The Free-graph tools' secondary action (delete) through their reducer.
            let mm = self.editor.viewport.px_to_mm(px);
            let down = Input::Down {
                px,
                mm,
                button: Button::Secondary,
                mods: Mods::default(),
                pointer: PointerKind::Touch,
                t_ms: now_ms,
            };
            let a = self.pointer(down, frame.as_ref(), knot, now_ms);
            let b =
                self.pointer(Input::Up { px, mm, mods: Mods::default(), t_ms: now_ms }, frame.as_ref(), knot, now_ms);
            return a || b;
        }
        self.secondary_at(px, PointerKind::Touch, frame.as_ref(), now_ms)
    }

    /// The editable Pivot under a list-mm point for `kind` (Grid or sites).
    pub(super) fn pivot_hit(&self, mm: P2, kind: PointerKind, frame: Option<&GridFrame>) -> Option<Pivot> {
        let px_per_mm = self.editor.viewport.scale();
        if let Some(s) = self.editor.sites.as_deref().filter(|_| uses_sites(self.doc.design())) {
            return s.hit(&self.doc.design().source, mm, px_per_mm, kind);
        }
        let (grid, frame) = (self.doc.grid()?, frame?);
        let ctx = Ctx { tool: self.editor.tool, grid, frame, px_per_mm, space_held: false, hover_kind: kind };
        ctx.hit_pivot(mm, kind)
    }

    /// Right-click or long press on a Grid, Polar or lattice Design: with the
    /// Break tool on a Pivot, clear its Break; anywhere else, the context menu.
    fn secondary_at(&mut self, px: P2, kind: PointerKind, frame: Option<&GridFrame>, now_ms: f64) -> bool {
        let mm = self.editor.viewport.px_to_mm(px);
        let pivot = self.pivot_hit(mm, kind, frame);
        if self.editor.tool == Tool::Break
            && let Some(p) = pivot
            && self.break_of(p) != Break::None
        {
            if self.knot_locked() {
                return false;
            }
            return self.commit_gesture(Gesture::Clear { pivot: p }, now_ms);
        }
        self.editor.context = Some(ContextMenu { px, mm, strand: self.editor.hover_strand, pivot });
        false
    }

    // ── Polar and lattice Sources ─────────────────────────────────────

    /// Takes the sites of the current derivation.
    pub fn publish_sites(&mut self, sites: Option<Sites>) {
        self.editor.sites = sites.map(Rc::new);
        let src = self.doc.design().source.clone();
        if uses_sites(self.doc.design())
            && let Some(sites) = self.editor.sites.as_deref()
            && !sites.editable(&src, self.editor.cursor.pivot)
            && let Some(p) = sites.first(&src)
        {
            self.editor.cursor = PivotCursor { pivot: p, goal_x: p.x };
        }
    }

    /// The pointer path of a Polar or lattice Design.
    pub(super) fn site_pointer(&mut self, input: Input, knot: Option<&Knot>, now_ms: f64) -> bool {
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
        let Some(sites) = self.editor.sites.clone() else { return false };
        let design = self.doc.design().clone();
        let ctx = SiteCtx {
            tool: self.editor.tool,
            design: &design,
            sites: &sites,
            px_per_mm: self.editor.viewport.scale(),
            space_held: self.editor.space_held,
            hover_kind: self.editor.hover_kind,
        };
        let (next, effects) = super::sites::reduce(&self.editor.site_tool, &input, &ctx);
        self.editor.site_tool = next;
        self.apply_effects(effects, knot, now_ms, &|s, rect, add, subtract| s.select_sites(rect, add, subtract))
    }

    fn select_sites(&mut self, rect: RectMm, add: bool, subtract: bool) {
        let Some(sites) = self.editor.sites.clone() else { return };
        let src = self.doc.design().source.clone();
        let pivots: BTreeSet<Pivot> = sites
            .sites
            .iter()
            .filter(|s| rect.contains(s.at) && sites.editable(&src, s.pivot))
            .map(|s| s.pivot)
            .collect();
        let cells: BTreeSet<knotwork_core::Cell> =
            sites.cells.iter().filter(|c| rect.contains(c.at)).map(|c| c.cell).collect();
        let sel = &mut self.editor.selection;
        if subtract {
            sel.pivots.retain(|p| !pivots.contains(p));
            sel.cells.retain(|c| !cells.contains(c));
        } else if add {
            sel.pivots.extend(pivots);
            sel.cells.extend(cells);
        } else {
            sel.pivots = pivots;
            sel.cells = cells;
        }
    }

    /// Arrow keys on a Polar or lattice Design.
    pub(super) fn move_site_cursor(&mut self, d: Dir) {
        let Some(sites) = self.editor.sites.clone() else { return };
        self.editor.cursor_visible = true;
        let src = self.doc.design().source.clone();
        match sites.step(&src, self.editor.cursor, d) {
            Some(c) => {
                self.editor.cursor = c;
                let (row, col) = pivot_row_col(c.pivot);
                let b = sites.break_at(self.doc.design(), c.pivot);
                self.announce(tf(
                    "a11y-cursor",
                    &[("row", row.into()), ("col", col.into()), ("brk", t(break_id(b)).into())],
                ));
            }
            None => self.announce(t("a11y-edge")),
        }
    }

    /// X on a Polar or lattice Design: the selected cells, or the cell
    /// nearest the cursor.
    pub(super) fn toggle_site_mask_at_cursor(&mut self, now_ms: f64) {
        let Some(sites) = self.editor.sites.clone() else { return };
        let src = self.doc.design().source.clone();
        let cells: Vec<knotwork_core::Cell> = if self.editor.selection.cells.is_empty() {
            let Some(at) = sites.pos(self.editor.cursor.pivot) else { return };
            sites
                .cells
                .iter()
                .filter(|c| src.check_cell(c.cell).is_ok())
                .min_by(|a, b| a.at.dist(at).total_cmp(&b.at.dist(at)))
                .map(|c| c.cell)
                .into_iter()
                .collect()
        } else {
            self.editor.selection.cells.iter().copied().collect()
        };
        let Some(first) = cells.first() else { return };
        let on = !super::ops::source_masks_of(&src).is_some_and(|m| m.contains(first));
        self.commit_gesture(Gesture::Masks { cells, value: on }, now_ms);
    }

    /// The Pivot cursor in list mm with the cell size there.
    pub(super) fn cursor_mm(&self) -> Option<(P2, f64)> {
        if let Some(s) = self.editor.sites.as_deref().filter(|_| uses_sites(self.doc.design())) {
            return s.pos(self.editor.cursor.pivot).map(|p| (p, s.cell_mm));
        }
        let f = self.editor.frame?;
        Some((f.pivot_mm(self.editor.cursor.pivot), f.cell_mm))
    }

    // ── layers ────────────────────────────────────────────────

    /// True (with a notice) when the Knot layer is locked.
    pub(super) fn knot_locked(&mut self) -> bool {
        if !self.editor.layers.locked(LayerId::Knot) {
            return false;
        }
        let msg = t("layer-locked-knot");
        self.ui.notice = Some(msg.clone());
        self.announce(msg);
        true
    }

    /// Refuses a press of an editing tool on a locked Knot layer.
    pub(super) fn refuse_locked(&mut self, input: &Input) -> bool {
        let editing = matches!(
            self.editor.tool,
            Tool::Break
                | Tool::MaskPaint
                | Tool::MaskFlood
                | Tool::AddVertex
                | Tool::EdgeChain
                | Tool::EdgeState
                | Tool::MoveVertex
                | Tool::Pin
                | Tool::Flip
                | Tool::Cut
        );
        match input {
            Input::Down { button: Button::Primary | Button::Secondary, .. } if editing && !self.editor.space_held => {
                self.knot_locked()
            }
            _ => false,
        }
    }

    pub(super) fn layer_action(&mut self, a: LayerAction) {
        let (id, on, visible) = match a {
            LayerAction::Visible(id, v) => {
                self.editor.layers.set_visible(id, v);
                (id, v, true)
            }
            LayerAction::Locked(id, l) => {
                self.editor.layers.set_locked(id, l);
                (id, l, false)
            }
        };
        if id == LayerId::Underlay
            && let Some(u) = self.editor.underlay.as_mut()
        {
            if visible {
                u.hidden = !on;
            } else {
                u.locked = on;
            }
            if u.hidden || u.locked {
                self.editor.underlay_edit = false;
                self.editor.underlay_drag = None;
            }
            self.store_underlay();
        }
        if id == LayerId::Knot && !visible && on {
            self.editor.grid_tool = super::grid_tool::GridTool::Idle;
            self.editor.site_tool = super::sites::SiteTool::Idle;
            self.cancel_click_tool();
        }
        let layers = self.editor.layers;
        layers.write(&mut self.doc.document);
        let key = match (visible, on) {
            (true, true) => "a11y-layer-shown",
            (true, false) => "a11y-layer-hidden",
            (false, true) => "a11y-layer-locked",
            (false, false) => "a11y-layer-unlocked",
        };
        self.announce(tf(key, &[("layer", t(id.label_id()).into())]));
    }

    // ── underlay ──────────────────────────────────────────────

    fn scene_of(&self, list: P2) -> P2 {
        P2::new(list.x - self.editor.list_offset.x, list.y - self.editor.list_offset.y)
    }

    /// The drawing's extent in Scene mm (where a new underlay is fitted).
    fn scene_bounds(&self) -> RectMm {
        let o = self.editor.list_offset;
        match self.editor.bounds {
            Some(b) => RectMm { x0: b.x0 - o.x, y0: b.y0 - o.y, x1: b.x1 - o.x, y1: b.y1 - o.y },
            None => super::free::artboard(self.doc.design()).unwrap_or(super::free::ARTBOARD),
        }
    }

    fn store_underlay(&mut self) -> Option<Stored> {
        let u = self.editor.underlay.clone();
        super::underlay::write(&mut self.doc.document, u.as_ref())
    }

    /// The underlay's handles take the pointer while adjusting. Returns true
    /// when the input was used.
    pub(super) fn underlay_input(&mut self, input: &Input) -> bool {
        if !self.editor.underlay_edit || self.editor.space_held {
            return false;
        }
        let Some(u) = self.editor.underlay.clone() else { return false };
        match *input {
            Input::Down { mm, button: Button::Primary, pointer, .. } => {
                let at = self.scene_of(mm);
                if let Some(handle) = u.hit(at, self.editor.viewport.scale(), pointer) {
                    self.editor.underlay_drag = Some(UnderlayDrag { handle, from: at, start: u });
                    self.editor.dragging = true;
                }
                // While adjusting, presses never edit the knot.
                true
            }
            Input::Move { mm, mods, .. } => {
                self.editor.pointer_mm = Some(mm);
                let at = self.scene_of(mm);
                match self.editor.underlay_drag.as_ref() {
                    Some(d) => {
                        self.editor.underlay = Some(d.apply(at, mods.shift));
                        true
                    }
                    None => false,
                }
            }
            Input::Up { .. } => match self.editor.underlay_drag.take() {
                Some(_) => {
                    self.editor.dragging = false;
                    self.store_underlay();
                    true
                }
                None => true,
            },
            Input::Cancel | Input::Leave => {
                if let Some(d) = self.editor.underlay_drag.take() {
                    self.editor.underlay = Some(d.start);
                    self.editor.dragging = false;
                }
                false
            }
            Input::Down { .. } => false,
        }
    }

    pub(super) fn underlay_action(&mut self, a: UnderlayAction) {
        match a {
            UnderlayAction::Import { name, mime, bytes } => {
                let fit = self.scene_bounds();
                let mut u = match Underlay::from_bytes(&name, &mime, &bytes, fit) {
                    Ok(u) => u,
                    Err(_) => {
                        let msg = tf("underlay-unsupported", &[("name", Arg::from(name))]);
                        self.ui.notice = Some(msg.clone());
                        self.announce(msg);
                        return;
                    }
                };
                // Re-importing a reference-only underlay keeps its placement.
                if let Some(old) = self.editor.underlay.as_ref().filter(|o| o.data.is_none() && o.name == name) {
                    u.centre = old.centre;
                    u.mm_per_px = old.mm_per_px * old.px.0 / u.px.0.max(1.0);
                    u.rotation_deg = old.rotation_deg;
                    u.opacity = old.opacity;
                }
                self.editor.underlay = Some(u);
                self.editor.layers.set_visible(LayerId::Underlay, true);
                self.editor.layers.set_locked(LayerId::Underlay, false);
                let layers = self.editor.layers;
                layers.write(&mut self.doc.document);
                self.editor.underlay_edit = true;
                let stored = self.store_underlay();
                let text = if stored == Some(Stored::ReferenceOnly) {
                    let mb = crate::i18n::num(bytes.len() as f64 / (1024.0 * 1024.0), 1);
                    let warn = tf("underlay-too-large", &[("name", Arg::from(name.clone())), ("mb", Arg::from(mb))]);
                    self.ui.notice = Some(warn.clone());
                    warn
                } else {
                    self.ui.notice = None;
                    tf("a11y-underlay-added", &[("name", Arg::from(name))])
                };
                self.announce(text);
            }
            UnderlayAction::Remove => {
                if self.editor.underlay.take().is_some() {
                    self.editor.underlay_edit = false;
                    self.editor.underlay_drag = None;
                    self.store_underlay();
                    self.announce(t("a11y-underlay-removed"));
                }
            }
            UnderlayAction::Adjust(on) => {
                let ok = self.editor.underlay.as_ref().is_some_and(|u| !u.locked && !u.hidden);
                self.editor.underlay_edit = on && ok;
                if self.editor.underlay_edit {
                    self.editor.grid_tool = super::grid_tool::GridTool::Idle;
                    self.editor.site_tool = super::sites::SiteTool::Idle;
                }
            }
            other => {
                let fit = self.scene_bounds();
                let Some(u) = self.editor.underlay.as_mut() else { return };
                match other {
                    UnderlayAction::Opacity(v) => u.opacity = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.5 },
                    UnderlayAction::Lock(l) => u.locked = l,
                    UnderlayAction::Hide(h) => u.hidden = h,
                    UnderlayAction::Fit => u.fit(fit),
                    UnderlayAction::ResetRotation => u.rotation_deg = 0.0,
                    _ => {}
                }
                let (hidden, locked) = (u.hidden, u.locked);
                self.editor.layers.set_visible(LayerId::Underlay, !hidden);
                self.editor.layers.set_locked(LayerId::Underlay, locked);
                if hidden || locked {
                    self.editor.underlay_edit = false;
                }
                let layers = self.editor.layers;
                layers.write(&mut self.doc.document);
                self.store_underlay();
            }
        }
    }

    // ── clipboard ─────────────────────────────────────────────

    fn paste_anchor(&self, at: PasteAt) -> Option<(i32, i32)> {
        let mm = match at {
            PasteAt::Cursor => None,
            PasteAt::Pointer => self.editor.pointer_mm,
            PasteAt::Mm(p) => Some(p),
        };
        let Some(mm) = mm else {
            let p = self.editor.cursor.pivot;
            return Some((p.x, p.y));
        };
        if let Some(s) = self.editor.sites.as_deref().filter(|_| uses_sites(self.doc.design())) {
            let c = s.cells.iter().min_by(|a, b| a.at.dist(mm).total_cmp(&b.at.dist(mm)))?;
            return Some((2 * c.cell.col as i32, 2 * c.cell.row as i32));
        }
        let f = self.editor.frame?;
        let d = f.doubled(mm);
        Some((d.x.floor() as i32, d.y.floor() as i32))
    }

    pub(super) fn clipboard(&mut self, a: ClipAction, now_ms: f64) -> bool {
        let notice = |s: &mut Session, id: &str| {
            let msg = t(id);
            s.ui.notice = Some(msg.clone());
            s.announce(msg);
        };
        match a {
            ClipAction::Copy | ClipAction::Cut => {
                let sel = self.editor.selection.clone();
                let Some(f) = Fragment::copy(self.doc.design(), &sel.pivots, &sel.cells) else {
                    notice(self, "clip-nothing");
                    return false;
                };
                let n = f.breaks.len() + f.cells.len();
                self.ui.clipboard_out = Some(f.to_text());
                self.editor.clipboard = Some(f);
                if a == ClipAction::Copy {
                    self.announce(tf("a11y-copied", &[("count", n.into())]));
                    return false;
                }
                if self.knot_locked() {
                    return false;
                }
                let Some(op) = Fragment::cut_op(self.doc.design(), &sel.pivots, &sel.cells) else { return false };
                let ok = self.dispatch(op, Msg::new("history-clip-cut").arg("n", n), now_ms);
                if ok {
                    self.announce_with_count(tf(
                        "a11y-clip-cut",
                        &[("count", n.into()), ("strands", "{strands}".into())],
                    ));
                }
                ok
            }
            ClipAction::RequestPaste(at) => {
                self.ui.paste_request = Some(at);
                false
            }
            ClipAction::Paste { text, at } => {
                if self.knot_locked() {
                    return false;
                }
                let parsed = text.as_deref().and_then(Fragment::from_text);
                if let Some(f) = &parsed {
                    self.editor.clipboard = Some(f.clone());
                }
                let Some(f) = parsed.or_else(|| self.editor.clipboard.clone()) else {
                    notice(self, "clip-empty");
                    return false;
                };
                let Some(anchor) = self.paste_anchor(at) else { return false };
                match f.paste_op(self.doc.design(), anchor) {
                    Ok((op, n)) => {
                        let ok = self.dispatch(op, Msg::new("history-paste").arg("n", n), now_ms);
                        if ok {
                            self.announce_with_count(tf(
                                "a11y-pasted",
                                &[("count", n.into()), ("strands", "{strands}".into())],
                            ));
                        }
                        ok
                    }
                    Err(e) => {
                        let id = match e {
                            PasteError::Empty => "clip-empty",
                            PasteError::Family => "clip-family",
                            PasteError::Outside => "clip-outside",
                            PasteError::NoPivots => "clip-no-pivots",
                        };
                        notice(self, id);
                        false
                    }
                }
            }
        }
    }

    // ── per-element overrides ─────────────────────────────────

    /// Selects a Strand (the Inspector shows its colour).
    pub(super) fn select_strand(&mut self, s: Option<u32>, add: bool) {
        let sel = &mut self.editor.selection.strands;
        match s {
            None => sel.clear(),
            Some(i) if add => {
                if !sel.remove(&i) {
                    sel.insert(i);
                }
            }
            Some(i) => {
                sel.clear();
                sel.insert(i);
            }
        }
        self.editor.context = None;
    }

    pub(super) fn override_action(&mut self, a: OverrideAction, knot: Option<&Knot>, now_ms: f64) -> bool {
        let keep = self.editor.selection.strands.clone();
        let ok = match a {
            OverrideAction::StrandColour(i, colour) => {
                let Some(fp) = knot.and_then(|k| k.strands().get(i as usize)).map(|s| s.fingerprint) else {
                    return false;
                };
                let op = overrides::colour_op(self.doc.design(), fp, colour);
                let id = if colour.is_some() { "history-strand-colour" } else { "history-strand-colour-reset" };
                let ok = self.dispatch(op, Msg::new(id).arg("n", i + 1), now_ms);
                if ok {
                    self.announce(tf(id, &[("n", (i + 1).into())]));
                    if !overrides::colouring_takes_overrides(&self.doc.document.style) {
                        self.ui.notice = Some(t("override-needs-per-strand"));
                    }
                }
                ok
            }
            OverrideAction::DropOrphans => {
                let Some(op) = knot.and_then(|k| overrides::drop_orphans(&self.doc.document, k)) else { return false };
                let ok = self.dispatch(op, Msg::new("history-drop-orphans"), now_ms);
                if ok {
                    self.announce(t("history-drop-orphans"));
                }
                ok
            }
            OverrideAction::VertexCusp(v, cusp) => {
                let op = overrides::vertex_cusp_op(&self.doc.document, &format!("v{}", v.0), cusp.as_deref());
                self.dispatch(op, Msg::new("history-vertex-cusp").arg("n", v.0 + 1), now_ms)
            }
        };
        // Colours do not re-weave: the Strand indices still hold.
        self.editor.selection.strands = keep;
        ok
    }

    /// Keeps Strand overrides attached to their Strands across an edit
    /// ([`overrides::rekey`]); bumps the Style revision when it re-keyed.
    pub fn rekey_overrides(&mut self, prev: &Knot, new: &Knot) -> bool {
        let pairs = overrides::rekey(self.doc.design(), prev, new);
        if pairs.is_empty() {
            return false;
        }
        overrides::apply_rekey(&mut self.doc.document.design, &pairs);
        self.doc.style_rev += 1;
        true
    }

    /// The context menu's Paste here.
    pub fn context_paste_at(&self) -> Option<PasteAt> {
        self.editor.context.map(|c| PasteAt::Mm(c.mm))
    }
}

/// Convenience for the UI: the action list a context menu offers.
pub fn context_items(s: &Session) -> Vec<(&'static str, Action)> {
    let Some(c) = s.editor.context else { return Vec::new() };
    let mut v: Vec<(&'static str, Action)> = Vec::new();
    if let Some(i) = c.strand {
        v.push(("ctx-strand-colour", Action::SelectStrand(Some(i), false)));
    }
    if let Some(p) = c.pivot
        && s.break_of(p) != Break::None
    {
        v.push(("ctx-clear-break", Action::SetBreakAt(p, Break::None)));
    }
    if !s.editor.selection.pivots.is_empty() || !s.editor.selection.cells.is_empty() {
        v.push(("ui-copy", Action::Clipboard(ClipAction::Copy)));
        v.push(("ui-cut", Action::Clipboard(ClipAction::Cut)));
    }
    if s.doc.design().source.breaks().is_some() {
        v.push(("ctx-paste-here", Action::Clipboard(ClipAction::RequestPaste(PasteAt::Mm(c.mm)))));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::layers::LayerId;
    use crate::core::state::Hover;
    use knotwork_core::{Design, GridSource, Half, PolarSource};
    use knotwork_format::Document;

    fn grid_session(cols: u32, rows: u32) -> (Session, GridFrame) {
        let mut s =
            Session::new(Document::new(Design::grid(GridSource::new(cols, rows)), knotwork_geom::Style::default()));
        let f = GridFrame { origin: P2::new(0.0, 0.0), cell_mm: 10.0, cols, rows };
        s.editor.frame = Some(f);
        s.editor.viewport.size_px = P2::new(800.0, 600.0);
        s.editor.viewport.fit(f.rect());
        (s, f)
    }

    fn ev(id: i32, kind: PointerKind, phase: Phase, px: P2, t: f64) -> PointerEv {
        PointerEv { id, kind, phase, px, mods: Mods::default(), t_ms: t }
    }

    #[test]
    fn a_tap_with_a_finger_cycles_a_break_and_a_pinch_zooms() {
        let (mut s, f) = grid_session(4, 4);
        let p = Pivot::new(3, 2);
        let px = s.editor.viewport.mm_to_px(f.pivot_mm(p));
        // 30 px off still hits with a finger (44 px radius).
        let near = P2::new(px.x + 30.0, px.y);
        let o =
            s.pointer_event(ev(1, PointerKind::Touch, Phase::Down(Button::Primary), near, 0.0), Some(&f), None, 0.0);
        assert!(o.long_press_timer);
        let o = s.pointer_event(ev(1, PointerKind::Touch, Phase::Up, near, 80.0), Some(&f), None, 80.0);
        assert!(o.changed);
        assert_eq!(s.doc.design().source.break_at(p), Break::Horizontal);
        assert_eq!(s.history.entries().len(), 1);
        // Pinch: fingers 100 px apart spread to 200 px → zoom doubles.
        let z0 = s.editor.viewport.zoom;
        s.pointer_event(
            ev(2, PointerKind::Touch, Phase::Down(Button::Primary), P2::new(300.0, 300.0), 1000.0),
            Some(&f),
            None,
            1000.0,
        );
        s.pointer_event(
            ev(3, PointerKind::Touch, Phase::Down(Button::Primary), P2::new(400.0, 300.0), 1001.0),
            Some(&f),
            None,
            1001.0,
        );
        s.pointer_event(ev(3, PointerKind::Touch, Phase::Move, P2::new(500.0, 300.0), 1010.0), Some(&f), None, 1010.0);
        assert!((s.editor.viewport.zoom / z0 - 2.0).abs() < 1e-6, "{} → {}", z0, s.editor.viewport.zoom);
        s.pointer_event(ev(3, PointerKind::Touch, Phase::Up, P2::new(500.0, 300.0), 1020.0), Some(&f), None, 1020.0);
        s.pointer_event(ev(2, PointerKind::Touch, Phase::Up, P2::new(300.0, 300.0), 1021.0), Some(&f), None, 1021.0);
        assert_eq!(s.history.entries().len(), 1, "a pinch edits nothing");
    }

    #[test]
    fn long_press_clears_a_break_or_opens_the_context_menu() {
        let (mut s, f) = grid_session(4, 4);
        let p = Pivot::new(3, 2);
        s.doc.document.design.set_break(p, Break::Vertical).unwrap();
        let px = s.editor.viewport.mm_to_px(f.pivot_mm(p));
        s.pointer_event(ev(1, PointerKind::Touch, Phase::Down(Button::Primary), px, 0.0), Some(&f), None, 0.0);
        assert!(s.act(Action::LongPress(1), None, 600.0));
        assert_eq!(s.doc.design().source.break_at(p), Break::None);
        // The release does not also cycle.
        let o = s.pointer_event(ev(1, PointerKind::Touch, Phase::Up, px, 700.0), Some(&f), None, 700.0);
        assert!(!o.changed);
        assert_eq!(s.history.entries().len(), 1);
        // On an empty Pivot: the context menu.
        s.pointer_event(ev(2, PointerKind::Touch, Phase::Down(Button::Primary), px, 1000.0), Some(&f), None, 1000.0);
        s.act(Action::LongPress(2), None, 1600.0);
        assert_eq!(s.editor.context.map(|c| c.pivot), Some(Some(p)));
        // A mouse right-click on an empty Pivot opens it too.
        s.act(Action::CloseContext, None, 0.0);
        s.pointer_event(ev(9, PointerKind::Mouse, Phase::Down(Button::Secondary), px, 2000.0), Some(&f), None, 2000.0);
        assert!(s.editor.context.is_some());
    }

    #[test]
    fn the_context_menu_opens_at_the_pivot_cursor_from_the_keyboard() {
        let (mut s, _) = grid_session(4, 4);
        s.doc.document.design.set_break(Pivot::new(3, 2), Break::Vertical).unwrap();
        s.editor.cursor = PivotCursor { pivot: Pivot::new(3, 2), goal_x: 3 };
        s.act(Action::ContextAtCursor, None, 0.0);
        let c = s.editor.context.expect("open");
        assert_eq!(c.pivot, Some(Pivot::new(3, 2)));
        let items: Vec<&str> = context_items(&s).into_iter().map(|(id, _)| id).collect();
        assert!(items.contains(&"ctx-clear-break"), "{items:?}");
    }

    #[test]
    fn palm_is_ignored_while_the_pen_draws() {
        let (mut s, f) = grid_session(4, 4);
        let p = Pivot::new(3, 2);
        let px = s.editor.viewport.mm_to_px(f.pivot_mm(p));
        let q = s.editor.viewport.mm_to_px(f.pivot_mm(Pivot::new(5, 2)));
        s.pointer_event(ev(7, PointerKind::Pen, Phase::Move, px, 0.0), Some(&f), None, 0.0);
        assert_eq!(s.editor.hover, Hover::Pivot(p), "pen hover");
        s.pointer_event(ev(7, PointerKind::Pen, Phase::Down(Button::Primary), px, 10.0), Some(&f), None, 10.0);
        // The palm lands on another Pivot and lifts: nothing happens.
        s.pointer_event(ev(1, PointerKind::Touch, Phase::Down(Button::Primary), q, 20.0), Some(&f), None, 20.0);
        s.pointer_event(ev(1, PointerKind::Touch, Phase::Up, q, 40.0), Some(&f), None, 40.0);
        s.pointer_event(ev(7, PointerKind::Pen, Phase::Up, px, 60.0), Some(&f), None, 60.0);
        assert_eq!(s.doc.design().source.break_at(p), Break::Horizontal);
        assert_eq!(s.doc.design().source.break_at(Pivot::new(5, 2)), Break::None);
        assert_eq!(s.history.entries().len(), 1);
    }

    #[test]
    fn polar_sites_edit_and_select_with_symmetry() {
        let doc = Document::new(Design::polar(PolarSource::annulus(6, Half::int(2))), knotwork_geom::Style::default());
        let mut s = Session::new(doc);
        let sites = Sites::build(s.doc.design(), 10.0, P2::new(20.0, 20.0), None).unwrap();
        let site = sites.sites[3];
        s.publish_sites(Some(sites));
        s.editor.viewport.size_px = P2::new(800.0, 600.0);
        s.editor.viewport.fit(RectMm { x0: 0.0, y0: 0.0, x1: 80.0, y1: 80.0 });
        s.act(Action::SetPolarRot(Some(3)), None, 0.0);
        let px = s.editor.viewport.mm_to_px(site.at);
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Down(Button::Primary), px, 0.0), None, None, 0.0);
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Up, px, 50.0), None, None, 50.0);
        let written: Vec<Pivot> = s.doc.design().source.breaks().unwrap().keys().copied().collect();
        assert_eq!(written.len(), 3, "PolarRot(3) writes the orbit: {written:?}");
        assert_eq!(s.history.entries().len(), 1);
        // Keyboard: Delete at the cursor (moved onto the site).
        s.editor.cursor = PivotCursor { pivot: site.pivot, goal_x: site.pivot.x };
        s.act(Action::SetPolarRot(None), None, 0.0);
        s.key(super::super::state::KeyName::Delete, Mods::default(), None, 100.0);
        assert_eq!(s.doc.design().source.breaks().unwrap().len(), 2);
        // The Knot layer locked: taps are refused with a notice.
        s.act(Action::Layer(LayerAction::Locked(LayerId::Knot, true)), None, 0.0);
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Down(Button::Primary), px, 200.0), None, None, 200.0);
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Up, px, 250.0), None, None, 250.0);
        assert_eq!(s.history.entries().len(), 2);
        assert!(s.ui.notice.is_some());
    }

    #[test]
    fn copy_paste_and_cut_through_the_session_work_across_documents() {
        let (mut s, f) = grid_session(6, 6);
        s.doc.document.design.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
        s.editor.selection.pivots = [Pivot::new(3, 2), Pivot::new(4, 3)].into();
        s.act(Action::Clipboard(ClipAction::Copy), None, 0.0);
        let text = s.ui.clipboard_out.take().unwrap();
        assert!(text.contains("knot-fragment"));
        // Another Document, same session lifecycle (the clipboard carries over).
        let clip = s.editor.clipboard.clone();
        let mut t2 = Session::new(Document::new(Design::grid(GridSource::new(6, 6)), knotwork_geom::Style::default()));
        t2.editor.clipboard = clip;
        t2.editor.frame = Some(f);
        t2.editor.cursor = PivotCursor { pivot: Pivot::new(7, 6), goal_x: 7 };
        assert!(t2.act(Action::Clipboard(ClipAction::Paste { text: None, at: PasteAt::Cursor }), None, 0.0));
        assert_eq!(t2.doc.design().source.break_at(Pivot::new(7, 6)), Break::Horizontal);
        assert_eq!(t2.history.entries().len(), 1);
        t2.act(Action::Undo, None, 0.0);
        assert!(t2.doc.design().source.breaks().unwrap().is_empty());
        // The platform text wins over the internal clipboard.
        assert!(t2.act(Action::Clipboard(ClipAction::Paste { text: Some(text), at: PasteAt::Cursor }), None, 0.0));
        // Cut.
        s.act(Action::Clipboard(ClipAction::Cut), None, 0.0);
        assert!(s.doc.design().source.breaks().unwrap().is_empty());
        assert_eq!(s.history.entries().len(), 1);
    }

    #[test]
    fn underlay_import_adjust_and_persist() {
        let (mut s, f) = grid_session(4, 4);
        s.editor.bounds = Some(f.rect());
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(200u32.to_be_bytes());
        png.extend(100u32.to_be_bytes());
        s.act(
            Action::Underlay(UnderlayAction::Import {
                name: "sketch.png".into(),
                mime: "image/png".into(),
                bytes: png,
            }),
            None,
            0.0,
        );
        let u = s.editor.underlay.clone().unwrap();
        assert_eq!(u.size_mm(), (40.0, 20.0));
        assert!(s.editor.underlay_edit);
        // Drag the body 5 mm right: moves, no undo entry, persisted.
        let a = s.editor.viewport.mm_to_px(u.centre);
        let b = s.editor.viewport.mm_to_px(P2::new(u.centre.x + 5.0, u.centre.y));
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Down(Button::Primary), a, 0.0), Some(&f), None, 0.0);
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Move, b, 10.0), Some(&f), None, 10.0);
        s.pointer_event(ev(1, PointerKind::Mouse, Phase::Up, b, 20.0), Some(&f), None, 20.0);
        assert!((s.editor.underlay.as_ref().unwrap().centre.x - (u.centre.x + 5.0)).abs() < 1e-6);
        assert!(s.history.entries().is_empty());
        s.act(Action::Underlay(UnderlayAction::Opacity(0.25)), None, 0.0);
        let back = Session::new(s.doc.document.clone());
        assert_eq!(back.editor.underlay.as_ref().map(|u| u.opacity), Some(0.25));
        // Hide through the Layers panel.
        s.act(Action::Layer(LayerAction::Visible(LayerId::Underlay, false)), None, 0.0);
        assert!(s.editor.underlay.as_ref().unwrap().hidden && !s.editor.underlay_edit);
        s.act(Action::Underlay(UnderlayAction::Remove), None, 0.0);
        assert!(super::super::underlay::read(&s.doc.document).is_none());
    }

    #[test]
    fn strand_colour_through_the_session() {
        let (mut s, _) = grid_session(2, 2);
        let knot = s.doc.design().weave().unwrap();
        s.act(Action::SelectStrand(Some(0), false), None, 0.0);
        assert!(s.act(
            Action::Override(OverrideAction::StrandColour(0, Some(knotwork_geom::Rgba(1, 2, 3, 255)))),
            Some(&knot),
            0.0
        ));
        assert_eq!(s.editor.selection.strands.iter().copied().collect::<Vec<_>>(), vec![0], "selection kept");
        assert_eq!(s.doc.design().strand_overrides.len(), 1);
        s.act(Action::Undo, None, 0.0);
        assert!(s.doc.design().strand_overrides.is_empty());
    }
}
