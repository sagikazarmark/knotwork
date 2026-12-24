use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::{
    derive::{Derived, ViewChoice},
    doc::DocState,
    history::History,
    ops::Op,
};
use knotwork_studio::i18n::Msg;

#[test]
fn accepted_reach_reuse_survives_real_undo_with_fresh_scene_parity() {
    let mut doc = DocState::new(Document::new(Design::grid(GridSource::new(10, 10)), Style::default()));
    let mut derived = Derived::default();
    let mut history = History::default();
    derived.derive_sync(&doc, ViewChoice::Finished);
    let op = Op::set_breaks(doc.design(), [(Pivot::new(2, 1), Break::Horizontal)]).unwrap();
    history.dispatch(&mut doc, op, Msg::new("test"), None, 0.0).unwrap();
    for undo in [false, true] {
        if undo {
            history.undo(&mut doc).unwrap();
        }
        derived.derive_sync(&doc, ViewChoice::Finished);
        assert!(derived.layout_reuse_stats.hits > 0);
        let mut fresh = Derived::default();
        fresh.derive_sync(&doc, ViewChoice::Finished);
        assert_eq!(derived.scene, fresh.scene);
    }
    history.redo(&mut doc).unwrap();
    derived.derive_sync(&doc, ViewChoice::Finished);
    assert!(derived.layout_reuse_stats.hits > 0);
    let mut fresh = Derived::default();
    fresh.derive_sync(&doc, ViewChoice::Finished);
    assert_eq!(derived.scene, fresh.scene);
    derived.derive_sync(&doc, ViewChoice::XRay);
    assert!(derived.layout_reuse.is_none(), "True geometry uses the fresh path");
}

#[test]
fn cancelled_skeleton_and_stale_completed_job_cannot_publish_reuse() {
    use knotwork_studio::core::derive::{DeriveJob, run_slow};
    use std::{
        cell::{Cell, RefCell},
        sync::Arc,
    };
    let mut doc = DocState::new(Document::new(Design::grid(GridSource::new(29, 30)), Style::default()));
    let mut accepted = Derived::default();
    accepted.derive_sync(&doc, ViewChoice::Finished);
    let snapshot = accepted.layout_reuse.clone().unwrap();
    doc.apply(&Op::set_breaks(doc.design(), [(Pivot::new(2, 1), Break::Horizontal)]).unwrap()).unwrap();
    let derived = RefCell::new(accepted);
    let job = DeriveJob::new(&doc, &derived.borrow(), ViewChoice::Finished);
    let cancelled = Cell::new(false);
    assert!(!pollster::block_on(run_slow(
        &derived,
        Some(job),
        &doc,
        ViewChoice::Finished,
        || async { !cancelled.get() },
        Some(|| cancelled.set(true)),
    )));
    assert!(cancelled.get());
    assert!(!derived.borrow().scene_complete);
    assert!(Arc::ptr_eq(&snapshot, derived.borrow().layout_reuse.as_ref().unwrap()));
    let mut stale = DeriveJob::new(&doc, &derived.borrow(), ViewChoice::Finished);
    while !stale.is_done() {
        stale.step(usize::MAX);
    }
    doc.design_rev += 1;
    assert!(!derived.borrow_mut().accept_scene(stale, &doc, ViewChoice::Finished));
    assert!(Arc::ptr_eq(&snapshot, derived.borrow().layout_reuse.as_ref().unwrap()));
    derived.borrow_mut().derive_sync(&doc, ViewChoice::Finished);
    let mut fresh = Derived::default();
    fresh.derive_sync(&doc, ViewChoice::Finished);
    assert_eq!(derived.borrow().scene, fresh.scene);
}
