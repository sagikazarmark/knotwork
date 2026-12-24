//! The bridge between Dioxus and the pure core: signals in context and the
//! scheduler that keeps `Derived` in step with the Document.

use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_core::Knot;
use web_time::Instant;

use crate::core::derive::{
    DeriveJob, Derived, DerivedCell, FAST_PATH_PIVOTS, Lod, Stage, TRASH_SLICE_MS, ViewChoice, pivot_count, run_slow,
    scene_key,
};
use crate::core::geometry::{P2, RectMm};
use crate::core::grid_tool::{Input, Mods};
use crate::core::state::{Action, KeyName, Session};

thread_local! {
    static EPOCH: Instant = Instant::now();
}

/// A fresh Document also replaces inspector and Canvas state in the input
/// task. Keep only genuinely small adoptions inline; local edits retain their
/// normal 900-Pivot fast path.
const ADOPTION_FAST_PATH_PIVOTS: usize = 100;

/// Milliseconds since start-up (monotonic; works on wasm32 through `web-time`).
pub fn now_ms() -> f64 {
    EPOCH.with(|e| e.elapsed().as_secs_f64() * 1e3)
}

/// Yields to the event loop so the browser can paint and handle input
/// (no save picker): a zero timeout on the web, one executor turn on
/// desktop. Spaces out background work (freeing); see [`yield_now`] for the
/// slow path.
pub async fn yield_frame() {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(0).await;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut yielded = false;
        std::future::poll_fn(move |cx| {
            if yielded {
                std::task::Poll::Ready(())
            } else {
                yielded = true;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        })
        .await;
    }
}

/// Yields to the event loop and resumes in a new task as soon as possible:
/// input and rendering get their turn, but there is no idle gap. On the web a
/// `MessageChannel` message — browsers clamp nested zero timeouts to ≥ 4 ms,
/// which cost a 200×200 toggle ~50 such gaps; one
/// executor turn on desktop.
pub async fn yield_now() {
    #[cfg(target_arch = "wasm32")]
    web_yield::next().await;
    #[cfg(not(target_arch = "wasm32"))]
    yield_frame().await;
}

#[cfg(target_arch = "wasm32")]
mod web_yield {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::*;

    /// One channel for the session: each yield posts a message to `port`;
    /// each message resolves the oldest waiting yield.
    struct Channel {
        port: web_sys::MessagePort,
        waiting: Rc<RefCell<VecDeque<js_sys::Function>>>,
        _channel: web_sys::MessageChannel,
        _on_message: Closure<dyn FnMut()>,
    }

    impl Channel {
        fn new() -> Option<Channel> {
            let channel = web_sys::MessageChannel::new().ok()?;
            let waiting: Rc<RefCell<VecDeque<js_sys::Function>>> = Rc::default();
            let w = waiting.clone();
            let on_message = Closure::<dyn FnMut()>::new(move || {
                let next = w.borrow_mut().pop_front();
                if let Some(resolve) = next {
                    let _ = resolve.call0(&JsValue::UNDEFINED);
                }
            });
            channel.port2().set_onmessage(Some(on_message.as_ref().unchecked_ref()));
            Some(Channel { port: channel.port1(), waiting, _channel: channel, _on_message: on_message })
        }
    }

    thread_local! {
        static CHANNEL: Option<Channel> = Channel::new();
    }

    pub(super) async fn next() {
        let mut posted = false;
        let promise = js_sys::Promise::new(&mut |resolve, _reject| {
            CHANNEL.with(|c| {
                if let Some(c) = c
                    && c.port.post_message(&JsValue::UNDEFINED).is_ok()
                {
                    c.waiting.borrow_mut().push_back(resolve);
                    posted = true;
                }
            });
        });
        if posted {
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        } else {
            gloo_timers::future::TimeoutFuture::new(0).await;
        }
    }
}

/// The app's state handles, provided as context at the root so every route and
/// later dialog (Export, Print, Settings…) shares one Session.
pub type ActiveSession = MappedMutSignal<
    Session,
    Signal<Option<Session>>,
    fn(&Option<Session>) -> &Session,
    fn(&mut Option<Session>) -> &mut Session,
>;

#[derive(Clone, Copy, PartialEq)]
pub struct Ctl {
    /// Document, history, editor and UI state.
    pub session: ActiveSession,
    /// No Session exists on Home. The mapped handle above is for mounted
    /// editor components only; app-level consumers check `has_document`.
    workspace: Signal<Option<Session>>,
    /// Shared exact dirty comparison. Invalidated by every Session write,
    /// including direct persisted edits that do not bump geometry revisions.
    pub dirty: Memo<bool>,
    present: Memo<bool>,
    /// Knot → Scene → DisplayList.
    pub derived: Signal<Derived>,
    /// Generation of the running slow-path job (newer supersedes older).
    job: Signal<u64>,
    /// What the running slow-path job derives.
    job_target: Signal<(u64, u64, ViewChoice)>,
    job_glyph: Signal<u64>,
    /// A task is freeing superseded Scenes and lists.
    collecting: Signal<bool>,
    /// Canvas element's client-rect origin (px), for pointer → canvas px.
    pub canvas_origin: Signal<P2>,
    /// A Grid draft belongs to this Document, including while Help replaces the shell.
    pub(super) resize: Signal<super::design_panel::ResizeDraft>,
    /// The LOD the canvas draws (written by the canvas, not reactive): at
    /// [`Lod::Skeleton`] the slow path publishes Skeleton-first lists.
    pub drawn_lod: CopyValue<Lod>,
    /// An animated Relax is running.
    relaxing: Signal<bool>,
    /// The last Knot seen by [`Ctl::post_derive`] with the Session's load
    /// count, for re-keying Strand overrides across an edit (not reactive).
    last_knot: CopyValue<Option<(u64, Rc<Knot>)>>,
    /// Adoption includes replacing editor UI and fitting a new viewport. Give
    /// medium Designs the cooperative path even when an edit fits inline.
    adoption_pending: CopyValue<bool>,
}

impl Ctl {
    /// Creates the signals (call once, in the root component) and derives the
    /// start Document synchronously.
    ///
    /// The signals are owned by [`ScopeId::ROOT`], not the calling component:
    /// the background tasks ([`dioxus::core::spawn_forever`]) run in the root
    /// scope and read and write them there.
    pub fn new(session: Session) -> Ctl {
        Self::with_session(Some(session))
    }

    /// Studio starts without constructing a Document or deriving geometry.
    pub fn empty() -> Ctl {
        Self::with_session(None)
    }

    fn with_session(session: Option<Session>) -> Ctl {
        let mut derived = Derived::default();
        if let Some(s) = &session
            && pivot_count(&s.doc) <= FAST_PATH_PIVOTS
        {
            derived.derive_sync(&s.doc, s.editor.view);
        }
        let root = ScopeId::ROOT;
        let workspace = Signal::new_in_scope(session, root);
        let (present, dirty) = dioxus::core::Runtime::current().in_scope(root, || {
            (
                Memo::new(move || workspace.read().is_some()),
                Memo::new(move || workspace.read().as_ref().is_some_and(Session::is_dirty)),
            )
        });
        let session = workspace.map_mut(
            (|s: &Option<Session>| s.as_ref().expect("editor requires an active Document"))
                as fn(&Option<Session>) -> &Session,
            (|s: &mut Option<Session>| s.as_mut().expect("editor requires an active Document"))
                as fn(&mut Option<Session>) -> &mut Session,
        );
        let ctl = Ctl {
            session,
            workspace,
            present,
            dirty,
            derived: Signal::new_in_scope(derived, root),
            job: Signal::new_in_scope(0, root),
            job_target: Signal::new_in_scope((0, 0, ViewChoice::Finished), root),
            job_glyph: Signal::new_in_scope(0, root),
            collecting: Signal::new_in_scope(false, root),
            canvas_origin: Signal::new_in_scope(P2::default(), root),
            resize: Signal::new_in_scope(Default::default(), root),
            drawn_lod: CopyValue::new_in_scope(Lod::Full, root),
            relaxing: Signal::new_in_scope(false, root),
            last_knot: CopyValue::new_in_scope(None, root),
            adoption_pending: CopyValue::new_in_scope(false, root),
        };
        if ctl.has_document() {
            if ctl.derived.peek().knot.is_some() || ctl.derived.peek().empty {
                ctl.post_derive();
            }
            ctl.sync();
        }
        ctl
    }

    /// Reactive presence check for Home and app-level lifecycle consumers.
    pub fn has_document(&self) -> bool {
        (self.present)()
    }

    /// Adopt at the workspace boundary. Existing editor state and history are
    /// replaced only here, after lifecycle confirmation has succeeded.
    pub fn adopt_document(&self, document: knotwork_format::Document) {
        let mut resize = self.resize;
        resize.set(Default::default());
        // No subscriber can observe the reset viewport with the old lists.
        // Invalidate the running job in this same synchronous transaction;
        // retirement preserves the queue used by an existing collector.
        let mut job = self.job;
        *job.write() += 1;
        let mut derived = self.derived;
        derived.write().retire_display();
        let mut pending = self.adoption_pending;
        pending.set(true);
        let mut workspace = self.workspace;
        let mut state = workspace.write();
        if let Some(s) = state.as_mut() {
            crate::core::lifecycle::load_document(s, document);
        } else {
            *state = Some(Session::new(document));
        }
        drop(state);
        self.collect_trash();
    }

    /// The Knot when it matches the Document (Join and what-if need that).
    pub fn current_knot(&self) -> Option<Rc<Knot>> {
        if !self.has_document() {
            return None;
        }
        let rev = self.session.peek().doc.design_rev;
        let d = self.derived.peek();
        d.knot.clone().filter(|_| d.knot_for == rev && d.stage == Stage::Idle)
    }

    /// Performs an action and brings `Derived` up to date.
    pub fn act(&self, action: Action) {
        if !self.has_document() {
            return;
        }
        let resize = matches!(action, Action::Resize(_, _));
        let knot = self.current_knot();
        let mut session = self.session;
        let sandbox = session.peek().editor.sandbox;
        session.write().act(action, knot.as_deref(), now_ms());
        if resize {
            // A resize rebuilds geometry and the visible controls together,
            // unlike a local Break. Reuse adoption's cooperative size threshold.
            let mut pending = self.adoption_pending;
            pending.set(true);
        }
        self.sync();
        self.fit_if_needed();
        if session.peek().editor.sandbox != sandbox {
            self.publish();
        }
        self.drive_relax();
    }

    /// Commits a command built outside the editor (an Export-dialog Fix, a
    /// wizard's fit) as one undo entry and brings `Derived` up to date.
    pub fn commit(&self, op: crate::core::ops::Op, label: crate::i18n::Msg) -> bool {
        let mut session = self.session;
        let ok = session.write().commit(op, label, now_ms());
        self.sync();
        self.fit_if_needed();
        ok
    }

    /// The Knot of the current Design: the derived one when current, else
    /// woven now.
    pub fn knot_now(&self) -> Option<Rc<Knot>> {
        let rev = self.session.peek().doc.design_rev;
        {
            let d = self.derived.peek();
            if let Some(k) = d.knot.clone().filter(|_| d.knot_for == rev) {
                return Some(k);
            }
        }
        self.session.peek().doc.document.design.weave().ok().map(Rc::new)
    }

    /// Feeds a raw pointer event (canvas px, its id and type) through the
    /// gesture recogniser (pinch, palm rejection, long press) to
    /// the tools, and starts the long-press timer of a finger or pen.
    pub fn pointer_event(&self, ev: crate::core::edit_session::PointerEv) {
        let knot = self.current_knot();
        let frame = self.derived.peek().lists.as_ref().and_then(|l| l.frame);
        let mut session = self.session;
        let out = session.write().pointer_event(ev, frame.as_ref(), knot.as_deref(), now_ms());
        if out.changed {
            self.sync();
        }
        if out.long_press_timer {
            let ctl = *self;
            let id = ev.id;
            dioxus::core::spawn_forever(async move {
                super::lifecycle::sleep_ms(crate::core::pointer::LONG_PRESS_MS as u32).await;
                ctl.act(Action::LongPress(id));
            });
        }
    }

    /// Feeds a pointer input (canvas-local px) through the reducer.
    pub fn pointer(&self, input: Input) {
        let knot = self.current_knot();
        let frame = self.derived.peek().lists.as_ref().and_then(|l| l.frame);
        let mut session = self.session;
        let changed = session.write().pointer(input, frame.as_ref(), knot.as_deref(), now_ms());
        if changed {
            self.sync();
        }
    }

    /// A key press on the canvas; returns true when handled.
    pub fn key(&self, key: KeyName, mods: Mods) -> bool {
        let knot = self.current_knot();
        let mut session = self.session;
        let sandbox = session.peek().editor.sandbox;
        let handled = session.write().key(key, mods, knot.as_deref(), now_ms());
        self.sync();
        self.fit_if_needed();
        if session.peek().editor.sandbox != sandbox {
            self.publish();
        }
        self.drive_relax();
        handled
    }

    /// A key release on the canvas.
    pub fn key_up(&self, key: KeyName, mods: Mods) -> bool {
        // Session::key_up only handles a held Space (tap-to-cycle or end pan).
        // Taking a write guard for Enter/navigation otherwise notifies every
        // Session subscriber despite changing nothing, scheduling a second
        // full UI turn after the keydown's DOM commit.
        if key != KeyName::Space || !self.session.peek().editor.space_held {
            return false;
        }
        let mut session = self.session;
        let handled = session.write().key_up(key, mods, now_ms());
        self.sync();
        handled
    }

    /// Fits the viewport once the first lists and the canvas size are known.
    pub fn fit_if_needed(&self) {
        if !self.has_document() {
            return;
        }
        if self.session.peek().editor.fitted {
            return;
        }
        let rev = self.session.peek().doc.design_rev;
        let size = {
            let d = self.derived.peek();
            if d.knot_for != rev || (d.stage != Stage::Idle && d.lists.as_ref().is_none_or(|l| l.complete)) {
                return; // wait for the lists of this Design
            }
            match &d.lists {
                Some(l) => Some(l.main.list.header().size),
                None if d.empty && self.session.peek().is_free() => {
                    drop(d);
                    let mut session = self.session;
                    let art =
                        crate::core::free::artboard(session.peek().doc.design()).unwrap_or(crate::core::free::ARTBOARD);
                    session.write().ensure_fit(art);
                    return;
                }
                None => None,
            }
        };
        let Some(size) = size else { return };
        let mut session = self.session;
        session.write().ensure_fit(RectMm { x0: 0.0, y0: 0.0, x1: size.width, y1: size.height });
    }

    /// After a derivation: completes the pending announcement, publishes the
    /// Grid frame, refreshes hover previews and fits the first view.
    fn post_derive(&self) {
        let (strands, frame, knot, bounds, validity) = {
            let d = self.derived.peek();
            let bounds = d.lists.as_ref().map(|l| RectMm {
                x0: 0.0,
                y0: 0.0,
                x1: l.main.list.header().size.width,
                y1: l.main.list.header().size.height,
            });
            let validity =
                d.knot.as_ref().filter(|_| !d.no_weave()).map(|k| crate::core::explain::validity_key(k.validity()));
            (d.strand_count(), d.lists.as_ref().and_then(|l| l.frame), d.knot.clone(), bounds, validity)
        };
        let mut session = self.session;
        session.write().record_colours(&self.derived.peek());
        // Strand overrides follow their Strands across the edit.
        let mut rekeyed = false;
        if let Some(new) = knot.clone().filter(|_| self.derived.peek().knot_for == session.peek().doc.design_rev) {
            let loads = session.peek().loads;
            let prev = self.last_knot.peek().clone();
            if let Some((l, prev)) = prev
                && l == loads
                && !Rc::ptr_eq(&prev, &new)
                && !session.peek().doc.design().strand_overrides.is_empty()
            {
                rekeyed = session.write().rekey_overrides(&prev, &new);
            }
            let mut last = self.last_knot;
            last.set(Some((loads, new)));
        }
        {
            let mut s = session.write();
            s.finish_announcement(strands, validity);
            // Compare published extents, so Style edits, Fit, undo, redo and
            // History jumps all honour the same automatic/manual framing mode.
            if !s.editor.navigated && bounds != s.editor.bounds {
                s.editor.fitted = false;
            }
            s.editor.frame = frame;
            s.editor.bounds = bounds;
            if bounds.is_none() && s.is_free() {
                s.editor.bounds = crate::core::free::artboard(s.doc.design());
            }
            s.refresh_hover(knot.as_deref());
        }
        self.publish();
        self.fit_if_needed();
        self.collect_trash();
        if rekeyed {
            self.sync();
        }
    }

    /// Publishes the list offset, the Crossing positions and (sandbox on)
    /// the sandbox sites of the current derivation to the Session.
    pub fn publish(&self) {
        let (offset, crossing_at, hits) = {
            let s = self.session.peek();
            let d = self.derived.peek();
            crate::core::free_session::publication(&s, &d)
        };
        let sites = {
            let s = self.session.peek();
            let d = self.derived.peek();
            if crate::core::sites::uses_sites(s.doc.design()) {
                let cell = knotwork_geom::resolve_style(&s.doc.document.style, knotwork_geom::Purpose::Screen)
                    .map(|r| r.cell_mm);
                let knot = d.knot.as_deref().filter(|_| d.knot_for == s.doc.design_rev);
                cell.ok().and_then(|c| crate::core::sites::Sites::build(s.doc.design(), c, offset, knot))
            } else {
                None
            }
        };
        let mut session = self.session;
        let mut s = session.write();
        s.publish_derived(offset, crossing_at, hits);
        s.publish_sites(sites);
    }

    /// Runs an animated Relax: one frame every 30 ms until it commits.
    fn drive_relax(&self) {
        if self.session.peek().editor.relax_anim.is_none() || *self.relaxing.peek() {
            return;
        }
        let mut flag = self.relaxing;
        flag.set(true);
        let ctl = *self;
        dioxus::core::spawn_forever(async move {
            loop {
                super::lifecycle::sleep_ms(30).await;
                if ctl.session.peek().editor.relax_anim.is_none() {
                    break;
                }
                ctl.act(Action::Free(crate::core::state::FreeAction::RelaxFrame));
            }
            flag.set(false);
        });
    }

    /// Frees superseded Scenes and lists a few milliseconds per frame (they
    /// take tens of milliseconds to free at once on a 200×200 Grid).
    fn collect_trash(&self) {
        let trash = self.derived.peek().trash.clone();
        if trash.borrow().is_empty() || *self.collecting.peek() {
            return;
        }
        let mut collecting = self.collecting;
        collecting.set(true);
        dioxus::core::spawn_forever(async move {
            loop {
                yield_frame().await;
                if trash.borrow_mut().collect_for(TRASH_SLICE_MS) {
                    break;
                }
            }
            collecting.set(false);
        });
    }

    /// Brings `Derived` up to date with the Document and View: a View change
    /// within the Scene's geometry mode re-lists, a Design/Style change or a
    /// View that needs the other mode ([`scene_key`]: X-ray and the Construction
    /// sheet force True) runs the chain — inline for small Grids (fast path),
    /// in a yielding task otherwise (slow path).
    pub fn sync(&self) {
        if !self.has_document() {
            return;
        }
        let (revs, view, key) = {
            let s = self.session.peek();
            ((s.doc.design_rev, s.doc.style_rev), s.editor.view, scene_key(&s.doc, s.editor.view))
        };
        let glyph_revision = crate::core::packs::glyph_revision();
        let (attempted, scene_for, stage, has_scene, glyph_current, attempt_current) = {
            let d = self.derived.peek();
            (
                d.attempted,
                d.scene_for,
                d.stage,
                d.scene_complete && d.scene.is_some() && d.knot.is_some(),
                d.glyph_for == glyph_revision,
                d.attempted_glyph == glyph_revision,
            )
        };
        let target = (revs.0, revs.1, view);
        if attempted == target && stage == Stage::Idle && attempt_current {
            return;
        }
        if !*self.adoption_pending.peek()
            && stage != Stage::Idle
            && *self.job_target.peek() == target
            && *self.job_glyph.peek() == glyph_revision
        {
            return;
        }
        let mut derived = self.derived;
        // Keep small Document creation inline; adoption's UI replacement leaves
        // less of the input-task budget than a local edit (Grid20 has 760 Pivots).
        let mut pending = self.adoption_pending;
        let limit = if *pending.peek() { ADOPTION_FAST_PATH_PIVOTS } else { FAST_PATH_PIVOTS };
        pending.set(false);
        let fast = pivot_count(&self.session.peek().doc) <= limit;
        if scene_for == key && has_scene && glyph_current {
            // Only the View changed, within the Scene's mode (or a listing was superseded).
            if fast {
                let mut job = self.job;
                *job.write() += 1; // cancels any slow job
                derived.write().relist(&self.session.peek().doc, view);
                self.post_derive();
            } else {
                self.spawn_slow(revs, view, true);
            }
            return;
        }
        if fast {
            let mut job = self.job;
            *job.write() += 1; // cancels any slow job
            derived.write().derive_sync(&self.session.peek().doc, view);
            self.post_derive();
            return;
        }
        self.spawn_slow(revs, view, false);
    }

    /// The slow path ([`run_slow`]) in a task that yields a frame
    /// between slices; a newer job supersedes this one at its next yield.
    /// `list_only`: the Scene is current and only the lists are rebuilt.
    fn spawn_slow(&self, revs: (u64, u64), view: ViewChoice, list_only: bool) {
        let mut target = self.job_target;
        let glyph_revision = crate::core::packs::glyph_revision();
        let mut job_glyph = self.job_glyph;
        job_glyph.set(glyph_revision);
        target.set((revs.0, revs.1, view));
        let mut job_sig = self.job;
        let generation = {
            let mut g = job_sig.write();
            *g += 1;
            *g
        };
        let ctl = *self;
        let mut derived = self.derived;
        derived.write().stage = match list_only {
            false => Stage::Weaving { done: 0, total: 1 },
            true => Stage::Listing { done: 0, total: 1 },
        };
        dioxus::core::spawn_forever(async move {
            yield_now().await;
            if *job_sig.peek() != generation || crate::core::packs::glyph_revision() != glyph_revision {
                ctl.sync();
                return;
            }
            let doc = ctl.session.peek().doc.clone();
            let job = (!list_only).then(|| DeriveJob::new(&doc, &derived.peek(), view));
            let pause = move || async move {
                yield_now().await;
                *job_sig.peek() == generation && crate::core::packs::glyph_revision() == glyph_revision
            };
            // At the Skeleton LOD, draw (and announce) as soon as the Skeleton is built.
            let early = (*ctl.drawn_lod.peek() == Lod::Skeleton || derived.peek().lists.is_none())
                .then_some(move || ctl.post_derive());
            if run_slow(SignalCell(derived), job, &doc, view, pause, early).await {
                ctl.post_derive();
                ctl.sync();
            } else if crate::core::packs::glyph_revision() != glyph_revision {
                ctl.sync();
            }
        });
    }
}

/// [`Derived`] behind its signal, for [`run_slow`].
struct SignalCell(Signal<Derived>);

impl DerivedCell for SignalCell {
    fn read<R>(&mut self, f: impl FnOnce(&Derived) -> R) -> R {
        f(&self.0.peek())
    }

    fn update<R>(&mut self, f: impl FnOnce(&mut Derived) -> R) -> R {
        f(&mut self.0.write())
    }
}

/// The controller from context.
pub fn use_ctl() -> Ctl {
    use_context::<Ctl>()
}

/// Reactive installed-glyph identity for Scene/Artifact caches. Reading the
/// pack Signal is essential: the core revision is deliberately UI-independent.
pub fn use_glyph_revision() -> Memo<u64> {
    let packs = try_consume_context::<super::packs::PacksCtl>();
    use_memo(move || {
        if let Some(packs) = packs {
            let _ = packs.set.read();
        }
        crate::core::packs::glyph_revision()
    })
}

/// Reactive installed content identity for Preset-dependent validation.
pub fn use_installed_revision() -> Memo<u64> {
    let packs = try_consume_context::<super::packs::PacksCtl>();
    use_memo(move || {
        if let Some(packs) = packs {
            let _ = packs.set.read();
        }
        crate::core::packs::installed_revision()
    })
}

#[cfg(test)]
mod persistence_tests {
    use super::*;

    #[test]
    fn unhandled_key_release_does_not_invalidate_session_subscribers() {
        fn root() -> Element {
            use_hook(|| {
                let mut ctl = Ctl::new(Session::default());
                let runs = Rc::new(std::cell::Cell::new(0));
                let count = runs.clone();
                let revision = Memo::new(move || {
                    count.set(count.get() + 1);
                    ctl.session.read().doc.design_rev
                });
                let before = revision();
                let n = runs.get();
                for key in
                    [KeyName::Enter, KeyName::Char('g'), KeyName::Space, KeyName::Nav(crate::core::cursor::Dir::Right)]
                {
                    assert!(!ctl.key_up(key, Mods::default()));
                    assert_eq!(revision(), before);
                    assert_eq!(runs.get(), n, "no-op release must not notify a Session subscriber");
                }
                ctl.session.write().editor.space_held = true;
                assert!(ctl.key_up(KeyName::Space, Mods::default()));
                assert!(revision() > before, "Space tap still cycles the Pivot");
                assert!(!ctl.session.peek().editor.space_held);
                let after_tap = revision();
                {
                    let mut s = ctl.session.write();
                    s.editor.space_held = true;
                }
                ctl.pointer(Input::Down {
                    px: P2::default(),
                    mm: P2::default(),
                    button: crate::core::grid_tool::Button::Primary,
                    mods: Mods::default(),
                    pointer: crate::core::grid_tool::PointerKind::Mouse,
                    t_ms: 0.0,
                });
                assert!(ctl.key_up(KeyName::Space, Mods::default()));
                assert_eq!(revision(), after_tap, "Space pan release must not edit the Design");
                assert!(!ctl.session.peek().editor.space_held);
            });
            rsx! {}
        }
        VirtualDom::new(root).rebuild_in_place();
    }

    #[test]
    fn shared_dirty_tracks_direct_persisted_edits_and_save_races_before_render() {
        fn root() -> Element {
            use_hook(|| {
                let mut ctl = Ctl::new(Session::default());
                let saved_a = ctl.session.peek().document_snapshot();
                let revs = (ctl.session.peek().doc.design_rev, ctl.session.peek().doc.style_rev);
                assert!(!(ctl.dirty)());
                ctl.session.write().doc.document.meta.notes = Some("direct edit".into());
                assert!((ctl.dirty)());
                let saved_b = ctl.session.peek().document_snapshot();
                ctl.session.write().doc.document = saved_a.clone();
                assert!(!(ctl.dirty)());
                ctl.session.write().mark_saved_snapshot(saved_b.clone());
                assert!((ctl.dirty)(), "completion of saving B must make A dirty");
                ctl.session.write().doc.document = saved_b.clone();
                assert!(!(ctl.dirty)());
                ctl.session.write().doc.document.design.global_flip = !saved_b.design.global_flip;
                assert!((ctl.dirty)(), "even direct Design edits without a revision are detected");
                ctl.session.write().doc.document = saved_b;
                assert!(!(ctl.dirty)());
                ctl.session.write().editor.pointer_mm = Some(P2 { x: 3.0, y: 4.0 });
                assert!(!(ctl.dirty)());
                assert_eq!((ctl.session.peek().doc.design_rev, ctl.session.peek().doc.style_rev), revs);
            });
            rsx! {}
        }
        VirtualDom::new(root).rebuild_in_place();
    }
}
