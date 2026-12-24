//! Historical colours are checked through the Session and the actual renderer.
use dioxus::prelude::*;
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::{Colouring, Palette, Rgb, Style};
use knotwork_studio::core::{
    derive::Derived,
    state::{Action, Session},
};
use knotwork_studio::ui::ctl::Ctl;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone)]
struct Seed {
    session: Session,
    out: Rc<RefCell<Option<Ctl>>>,
}

fn root(seed: Seed) -> Element {
    let ctl = use_hook(|| Ctl::new(seed.session));
    *seed.out.borrow_mut() = Some(ctl);
    rsx! {}
}

struct Editor {
    dom: VirtualDom,
    ctl: Ctl,
}

impl Editor {
    fn new(session: Session) -> Self {
        let out = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Seed { session, out: out.clone() });
        dom.rebuild_in_place();
        let mut editor = Self { dom, ctl: out.borrow().unwrap() };
        editor.settle();
        editor
    }

    fn settle(&mut self) {
        for _ in 0..100_000 {
            self.dom.process_events();
            self.dom.render_immediate(&mut dioxus::core::NoOpMutations);
            if self.dom.in_runtime(|| {
                self.ctl.derived.peek().is_current(&self.ctl.session.peek().doc, self.ctl.session.peek().editor.view)
            }) {
                assert!(self.ctl.derived.peek().error.is_none());
                return;
            }
            pollster::block_on(self.dom.wait_for_work());
        }
        panic!("derivation did not settle");
    }

    fn act(&mut self, action: Action) {
        self.dom.in_runtime(|| self.ctl.act(action));
        self.settle();
    }
}

fn session(size: u32) -> Session {
    Session::new(Document::new(
        Design::grid(GridSource::new(size, size)),
        Style {
            colouring: Colouring::PerStrand { overrides: Default::default() },
            palette: Palette::Custom(vec![Rgb(220, 20, 30), Rgb(20, 180, 40), Rgb(30, 40, 220), Rgb(210, 170, 20)]),
            ..Style::default()
        },
    ))
}

fn derive(s: &mut Session, d: &mut Derived) {
    d.derive_sync(&s.doc, s.editor.view);
    assert!(d.error.is_none(), "{:?}", d.error);
    s.record_colours(d);
    while !d.trash.borrow_mut().collect(usize::MAX) {}
}

fn walk(size: u32) {
    let mut e = Editor::new(session(size));
    // Keep exact renderer geometry and paint, rather than a second assignment algorithm.
    let original = e.ctl.derived.peek().lists.as_ref().unwrap().main.list.clone();
    let mut slots = vec![e.ctl.derived.peek().slots.clone()];
    for i in 0..15 {
        e.act(Action::SetBreakAt(Pivot::new(2 + 2 * i, 1), Break::Horizontal));
        slots.push(e.ctl.derived.peek().slots.clone());
    }
    assert_eq!(e.ctl.session.peek().history.index(), 15);
    for i in (0..15).rev() {
        e.act(Action::Undo);
        assert_eq!(e.ctl.derived.peek().slots, slots[i], "{size}×{size}, undo to {i}");
    }
    assert_eq!(e.ctl.derived.peek().lists.as_ref().unwrap().main.list, original);
    for expected in slots.iter().skip(1) {
        e.act(Action::Redo);
        assert_eq!(&e.ctl.derived.peek().slots, expected);
    }
    e.act(Action::Jump(0));
    assert_eq!(e.ctl.derived.peek().lists.as_ref().unwrap().main.list, original);
}

#[test]
fn historical_colours_20() {
    walk(20);
}

#[test]
fn historical_colours_200() {
    walk(200);
}

#[test]
fn branch_before_navigation_publishes_matches_settled_branch() {
    for navigation in [Action::Undo, Action::Jump(0)] {
        let branch = |settle_navigation: bool| {
            let mut e = Editor::new(session(30));
            e.act(Action::SetBreakAt(Pivot::new(2, 1), Break::Horizontal));
            if navigation == Action::Jump(0) {
                e.act(Action::SetBreakAt(Pivot::new(4, 1), Break::Horizontal));
            }
            e.dom.in_runtime(|| e.ctl.act(navigation.clone()));
            assert!(!e.ctl.derived.peek().is_current(&e.ctl.session.peek().doc, e.ctl.session.peek().editor.view));
            if settle_navigation {
                e.settle();
            }
            e.act(Action::SetBreakAt(Pivot::new(6, 1), Break::Horizontal));
            let d = e.ctl.derived.peek();
            (d.slots.clone(), d.lists.as_ref().unwrap().main.list.clone())
        };
        let (fast_slots, fast_list) = branch(false);
        let (settled_slots, settled_list) = branch(true);
        assert_eq!(fast_slots, settled_slots, "{navigation:?}: future colours must not seed the branch");
        assert_eq!(fast_list, settled_list);
    }
}

#[test]
fn pending_branch_preserves_nearest_future_snapshot_across_truncation() {
    let branch = |settle_navigation: bool| {
        let mut e = Editor::new(session(30));
        for batch in 0..2 {
            e.dom.in_runtime(|| {
                for i in (batch * 5)..(batch * 5 + 5) {
                    e.ctl.act(Action::SetBreakAt(Pivot::new(2 + 2 * i, 1), Break::Horizontal));
                }
            });
            e.settle();
        }
        e.dom.in_runtime(|| e.ctl.act(Action::Jump(4)));
        assert!(e.ctl.session.peek().doc.colours.position.snapshot().is_none());
        if settle_navigation {
            e.settle();
        }
        e.act(Action::SetBreakAt(Pivot::new(26, 1), Break::Horizontal));
        assert!(!e.ctl.session.peek().history.can_redo());
        let d = e.ctl.derived.peek();
        (d.slots.clone(), d.lists.as_ref().unwrap().main.list.clone())
    };
    let (pending_slots, pending_list) = branch(false);
    let (settled_slots, settled_list) = branch(true);
    assert_eq!(pending_slots, settled_slots);
    assert_eq!(pending_list, settled_list);
}

#[test]
fn pending_branch_after_inherited_appearance_matches_settled_navigation() {
    use knotwork_studio::core::ops::Op;
    use knotwork_studio::i18n::Msg;
    let branch = |settle_navigation: bool| {
        let mut e = Editor::new(session(30));
        e.act(Action::SetBreakAt(Pivot::new(2, 1), Break::Horizontal));
        e.dom.in_runtime(|| e.ctl.act(Action::Undo));
        if settle_navigation {
            e.settle();
        }
        e.dom.in_runtime(|| {
            let before = e.ctl.session.peek().doc.document.style.clone();
            let mut after = before.clone();
            after.palette = Palette::Custom(vec![Rgb(1, 2, 3), Rgb(4, 5, 6), Rgb(7, 8, 9), Rgb(10, 11, 12)]);
            e.ctl.commit(Op::SetStyle { before: Box::new(before), after: Box::new(after) }, Msg::new("palette"));
            assert!(e.ctl.session.peek().doc.colours.position.snapshot().is_some());
            assert!(!e.ctl.session.peek().doc.colours.position.is_published());
            e.ctl.act(Action::SetBreakAt(Pivot::new(6, 1), Break::Horizontal));
        });
        e.settle();
        let d = e.ctl.derived.peek();
        (d.slots.clone(), d.lists.as_ref().unwrap().main.list.clone())
    };
    let (pending_slots, pending_list) = branch(false);
    let (settled_slots, settled_list) = branch(true);
    assert_eq!(pending_slots, settled_slots);
    assert_eq!(pending_list, settled_list);
}

#[test]
fn palette_indices_overrides_and_artifacts_survive_history() {
    use knotwork_geom::Rgba;
    use knotwork_studio::core::{export, ops::Op};
    use knotwork_studio::i18n::Msg;
    let mut s = session(20);
    let fp = s.doc.document.design.weave().unwrap().strands()[0].fingerprint;
    s.doc.document.design.strand_overrides.entry(fp).or_default().colour = Some([123, 45, 67, 255]);
    let mut e = Editor::new(s);
    let original = e.ctl.derived.peek().lists.as_ref().unwrap().main.list.clone();
    let slots = e.ctl.derived.peek().slots.clone();
    for i in 0..15 {
        e.act(Action::SetBreakAt(Pivot::new(2 + 2 * i, 1), Break::Horizontal));
    }
    e.dom.in_runtime(|| {
        let doc = e.ctl.session.peek().document_snapshot();
        let options = export::ExportOptions { embed: false, ..Default::default() };
        let historical = export::export(&doc, &options, Some(&e.ctl.derived.peek().slots)).unwrap();
        let canonical = export::export(&doc, &options, None).unwrap();
        assert_ne!(historical.bytes, canonical.bytes, "Artifact must consume the historical slots");
    });
    e.act(Action::Jump(0));
    assert_eq!(e.ctl.derived.peek().lists.as_ref().unwrap().main.list, original);
    let export = |c: Ctl| {
        export::export(
            &c.session.peek().document_snapshot(),
            &export::ExportOptions { embed: false, ..Default::default() },
            Some(&c.derived.peek().slots),
        )
        .unwrap()
        .bytes
    };
    let original_svg = e.dom.in_runtime(|| export(e.ctl));
    let before = e.ctl.session.peek().doc.document.style.clone();
    let mut after = before.clone();
    after.palette = Palette::Custom(vec![Rgb(2, 99, 7), Rgb(80, 90, 100)]);
    e.dom.in_runtime(|| {
        e.ctl.commit(Op::SetStyle { before: Box::new(before), after: Box::new(after) }, Msg::new("palette"));
    });
    e.settle();
    assert_eq!(e.ctl.derived.peek().slots, slots, "shrinking palette must not reduce stored indices");
    let green = e.ctl.derived.peek().lists.as_ref().unwrap().main.list.clone();
    assert_ne!(green, original);
    assert!(
        original
            .to_display_list()
            .items
            .iter()
            .any(|i| i.paint.fill == Some(Rgba(220, 20, 30, 255)) || i.paint.stroke == Some(Rgba(220, 20, 30, 255)))
    );
    assert!(
        green
            .to_display_list()
            .items
            .iter()
            .any(|i| i.paint.fill == Some(Rgba(2, 99, 7, 255)) || i.paint.stroke == Some(Rgba(2, 99, 7, 255)))
    );
    assert!(
        green
            .to_display_list()
            .items
            .iter()
            .any(|i| i.paint.fill == Some(Rgba(123, 45, 67, 255)) || i.paint.stroke == Some(Rgba(123, 45, 67, 255)))
    );
    let green_svg = e.dom.in_runtime(|| export(e.ctl));
    assert_ne!(green_svg, original_svg);
    e.act(Action::Undo);
    assert_eq!(e.ctl.derived.peek().lists.as_ref().unwrap().main.list, original);
    assert_eq!(e.dom.in_runtime(|| export(e.ctl)), original_svg);
    e.act(Action::Redo);
    assert_eq!(e.ctl.derived.peek().lists.as_ref().unwrap().main.list, green);
    assert_eq!(e.dom.in_runtime(|| export(e.ctl)), green_svg);
    // Growing beyond the original length still uses the unreduced indices.
    let before = e.ctl.session.peek().doc.document.style.clone();
    let mut after = before.clone();
    after.palette = Palette::Custom(vec![Rgb(1, 2, 3), Rgb(4, 5, 6), Rgb(7, 8, 9), Rgb(10, 11, 12), Rgb(13, 14, 15)]);
    e.dom.in_runtime(|| {
        e.ctl.commit(Op::SetStyle { before: Box::new(before), after: Box::new(after) }, Msg::new("palette"));
    });
    e.settle();
    assert_eq!(e.ctl.derived.peek().slots, slots);
    e.act(Action::Undo);
    assert_eq!(e.ctl.derived.peek().lists.as_ref().unwrap().main.list, green);
}

#[test]
fn unseen_positions_and_edits_before_first_derive_are_repeatable() {
    let mut s = session(20);
    let mut d = Derived::default();
    for i in 0..15 {
        s.act(Action::SetBreakAt(Pivot::new(2 + 2 * i, 1), Break::Horizontal), None, 0.0);
    }
    derive(&mut s, &mut d);
    let tip = d.slots.clone();
    s.act(Action::Jump(7), None, 0.0);
    derive(&mut s, &mut d);
    let middle = d.lists.as_ref().unwrap().main.list.clone();
    s.act(Action::Jump(0), None, 0.0);
    derive(&mut s, &mut d);
    let base = d.lists.as_ref().unwrap().main.list.clone();
    s.act(Action::Jump(15), None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.slots, tip);
    s.act(Action::Jump(7), None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.lists.as_ref().unwrap().main.list, middle);
    s.act(Action::Jump(0), None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.lists.as_ref().unwrap().main.list, base);
}

#[test]
fn coalescing_branch_and_cap_keep_position_identity() {
    use knotwork_studio::core::{history::History, ops::Op};
    use knotwork_studio::i18n::Msg;
    let mut s = session(20);
    s.history = History::new(2500);
    s.history.bind_colours(&mut s.doc);
    let mut d = Derived::default();
    derive(&mut s, &mut d);
    let base = d.slots.clone();
    let mut saved = Vec::new();
    for i in 0..15 {
        let op = Op::set_breaks(s.doc.design(), [(Pivot::new(2 + 2 * i, 1), Break::Horizontal)]).unwrap();
        s.history.dispatch(&mut s.doc, op, Msg::new("break"), Some("gesture"), f64::from(i / 2) * 2000.0).unwrap();
        derive(&mut s, &mut d);
        saved.push((s.doc.colours.position.clone(), d.slots.clone()));
    }
    assert_ne!(saved[0].0, saved[1].0, "coalescing invalidates the published endpoint");
    assert!(s.history.folded > 0);
    assert!(s.history.bytes() <= 2500);
    while s.history.can_undo() {
        s.act(Action::Undo, None, 0.0);
        derive(&mut s, &mut d);
        let expected =
            saved.iter().find(|(id, _)| id == &s.doc.colours.position).map(|(_, slots)| slots).unwrap_or(&base);
        assert_eq!(&d.slots, expected);
    }
    let old = s.doc.colours.position.clone();
    let op = Op::set_breaks(s.doc.design(), [(Pivot::new(1, 2), Break::Horizontal)]).unwrap();
    s.history.dispatch(&mut s.doc, op, Msg::new("branch"), Some("gesture"), 0.0).unwrap();
    derive(&mut s, &mut d);
    assert!(!s.history.can_redo());
    assert_ne!(s.doc.colours.position, old);
    s.act(Action::Undo, None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(s.doc.colours.position, old);
}

#[test]
fn cancelled_derivations_only_remember_published_colours() {
    use knotwork_studio::core::derive::{DeriveJob, run_slow};
    use std::cell::Cell;
    let mut s = session(30);
    let mut d = Derived::default();
    derive(&mut s, &mut d);
    let base = d.slots.clone();
    s.act(Action::SetBreakAt(Pivot::new(2, 1), Break::Horizontal), None, 0.0);
    let abandoned = s.doc.colours.position.clone();
    let mut job = DeriveJob::new(&s.doc, &d, s.editor.view);
    while !job.is_done() {
        job.step(usize::MAX);
    }
    assert!(d.accept_scene(job, &s.doc, s.editor.view));
    assert!(abandoned.snapshot().is_none(), "accepting a Scene is not publication");
    s.act(Action::SetBreakAt(Pivot::new(4, 1), Break::Horizontal), None, 0.0);
    let doc = s.doc.clone();
    let derived = RefCell::new(d);
    let job = DeriveJob::new(&doc, &derived.borrow(), s.editor.view);
    let published = Cell::new(false);
    assert!(!pollster::block_on(run_slow(
        &derived,
        Some(job),
        &doc,
        s.editor.view,
        || async { !published.get() },
        Some(|| published.set(true))
    )));
    assert!(published.get());
    assert!(doc.colours.position.snapshot().is_some(), "a visible checkpoint must be remembered");
    let checkpoint = derived.borrow().slots.clone();
    let mut d = derived.into_inner();
    s.record_colours(&d);
    s.act(Action::Jump(0), None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.slots, base);
    s.act(Action::Jump(2), None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.slots, checkpoint);
    assert!(abandoned.snapshot().is_none());
    // A detached job cannot populate a new branch at the same numeric index.
    let mut stale = DeriveJob::new(&s.doc, &d, s.editor.view);
    while !stale.is_done() {
        stale.step(usize::MAX);
    }
    s.act(Action::Jump(0), None, 0.0);
    s.act(Action::SetBreakAt(Pivot::new(6, 1), Break::Horizontal), None, 0.0);
    assert!(!d.accept_scene(stale, &s.doc, s.editor.view));
    assert!(s.doc.colours.position.snapshot().is_none());
    derive(&mut s, &mut d);
    let branch = d.slots.clone();
    s.act(Action::Undo, None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.slots, base);
    s.act(Action::Redo, None, 0.0);
    derive(&mut s, &mut d);
    assert_eq!(d.slots, branch);
}

#[test]
fn stale_slow_jobs_cannot_publish_or_record_current_position() {
    use knotwork_studio::core::derive::{DeriveJob, run_slow};
    use std::cell::Cell;
    for finished in [false, true] {
        for different_family in [false, true] {
            let mut s = session(30);
            let mut d = Derived::default();
            derive(&mut s, &mut d);
            s.act(Action::SetBreakAt(Pivot::new(2, 1), Break::Horizontal), None, 0.0);
            let old_position = s.doc.colours.position.clone();
            let mut stale = DeriveJob::new(&s.doc, &d, s.editor.view);
            if finished {
                while !stale.is_done() {
                    stale.step(usize::MAX);
                }
            }
            let mut current = if different_family { session(30) } else { s };
            current.act(Action::SetBreakAt(Pivot::new(4, 1), Break::Horizontal), None, 0.0);
            // Isolate history identity from revision checks, including adoption
            // with identical counters and a different Document family.
            current.doc.design_rev = stale.design_rev;
            current.doc.style_rev = stale.style_rev;
            let published = Cell::new(false);
            let generation = d.generation;
            let derived = RefCell::new(d);
            let accepted = pollster::block_on(run_slow(
                &derived,
                Some(stale),
                &current.doc,
                current.editor.view,
                || async { true },
                Some(|| published.set(true)),
            ));
            assert!(!published.get(), "stale job published a checkpoint");
            assert!(current.doc.colours.position.snapshot().is_none(), "stale job contaminated current snapshot");
            assert!(old_position.snapshot().is_none());
            assert!(!accepted, "stale job must report cancellation, including when already finished");
            assert_eq!(derived.borrow().generation, generation);
        }
    }
}
