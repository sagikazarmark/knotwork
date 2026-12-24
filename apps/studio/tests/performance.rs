//! Performance contracts, independent of machine speed.
use knotwork_core::{Capsule, Design, FreeSource, GridSource, Source};
use knotwork_format::Document;
use knotwork_geom::{Palette, Rgb, Style};
use knotwork_studio::core::derive::{DeriveJob, Derived, FAST_PATH_PIVOTS, Phase, ViewChoice, work_estimate};
use knotwork_studio::core::doc::DocState;
use knotwork_studio::core::geometry::Viewport;
use knotwork_studio::core::ops::Op;
use knotwork_studio::ui::canvas::visible_for;

#[test]
fn scheduling_accounts_for_free_graphs_masks_and_capsule_libraries() {
    let small = Design::grid(GridSource::new(20, 20));
    assert!(work_estimate(&small) <= FAST_PATH_PIVOTS);
    let large = Design::grid(GridSource::new(199, 200));
    assert!(work_estimate(&large) > FAST_PATH_PIVOTS);
    let mut free = small.clone();
    free.source = Source::Free(FreeSource::polygon(400, 100.0));
    assert!(work_estimate(&free) > FAST_PATH_PIVOTS);
    let mut host = Design::grid(GridSource::new(1, 1));
    host.capsule_library.push(Capsule::new("large", large));
    assert!(work_estimate(&host) > FAST_PATH_PIVOTS);
    let mut masked = GridSource::new(200, 200);
    masked.masks.extend((0..200).flat_map(|row| (0..200).map(move |col| knotwork_core::Cell::new(col, row))));
    assert!(work_estimate(&Design::grid(masked)) > FAST_PATH_PIVOTS);
    let mut doc = DocState::new(Document::new(small, Style::default()));
    doc.document.style.palette = Palette::Custom(vec![Rgb(1, 2, 3); 10_000]);
    assert!(knotwork_studio::core::derive::pivot_count(&doc) > FAST_PATH_PIVOTS);
}

#[test]
fn style_only_constructor_is_deferred_and_timed() {
    let mut doc = DocState::new(Document::new(Design::grid(GridSource::new(3, 4)), Style::default()));
    let mut derived = Derived::default();
    derived.derive_sync(&doc, ViewChoice::Finished);
    doc.style_rev += 1;
    let mut job = DeriveJob::new(&doc, &derived, ViewChoice::Finished);
    assert!(matches!(job.phase, Phase::PrepareLayout(_)));
    assert_eq!(job.timings.layout, 0.0);
    assert!(!job.run_for(f64::MAX), "constructor gets its own slice even with an unlimited budget");
    assert!(matches!(job.phase, Phase::Layout { .. }));
    assert!(job.timings.layout > 0.0);
    assert_eq!(job.timings.layout_prepare, job.timings.layout);
    assert_eq!(job.timings.longest_step[2], job.timings.layout_prepare);
}

#[test]
fn retained_heap_counts_recursive_data_and_spare_capacity() {
    let empty = Style::default();
    let mut full = empty.clone();
    full.palette = Palette::Custom(Vec::<Rgb>::with_capacity(10_000));
    let base = Op::SetStyle { before: Box::new(empty.clone()), after: Box::new(empty) }.approx_bytes();
    let grown = Op::SetStyle { before: Box::new(full.clone()), after: Box::new(full) }.approx_bytes();
    assert!(grown >= base + 10_000 * size_of::<Rgb>());
    let small = Design::grid(GridSource::new(2, 2));
    let mut nested = small.clone();
    let mut graph = small.clone();
    graph.source = Source::Free(FreeSource::polygon(1000, 100.0));
    nested.capsule_library.push(Capsule::new("nested", graph));
    let small_bytes = Op::ReplaceDesign { before: Box::new(small.clone()), after: Box::new(small) }.approx_bytes();
    let large_bytes = Op::ReplaceDesign { before: Box::new(nested.clone()), after: Box::new(nested) }.approx_bytes();
    assert!(large_bytes > small_bytes + 100_000);
    let design = Design::grid(GridSource::new(3, 4));
    let bytes = knotwork_studio::core::ops::design_approx_bytes(&design);
    let op = Op::ReplaceDesign { before: Box::new(design.clone()), after: Box::new(design) };
    assert_eq!(op.approx_bytes(), size_of::<Op>() + 2 * bytes);
    let json =
        Op::SetVertexOverrides { before: vec![], after: vec![serde_json::json!({"nested": ["x".repeat(100_000)]})] };
    assert!(json.approx_bytes() >= 100_000);
    let mut batch = Vec::with_capacity(10);
    batch.push(json);
    let expected = size_of::<Op>() + batch.capacity() * size_of::<Op>() + batch[0].approx_bytes() - size_of::<Op>();
    assert_eq!(Op::Batch(batch).approx_bytes(), expected);
}

#[test]
fn skeleton_visibility_matches_its_list() {
    let doc = DocState::new(Document::new(Design::grid(GridSource::new(5, 6)), Style::default()));
    let mut d = Derived::default();
    d.derive_sync(&doc, ViewChoice::Finished);
    let lists = d.lists.as_ref().unwrap();
    for (zoom, dragging) in [(0.1, false), (0.2, true)] {
        let vp = Viewport { zoom, ..Viewport::default() };
        let visible = visible_for(lists, &vp, dragging);
        assert_eq!(visible.lod, knotwork_studio::core::derive::Lod::Skeleton);
        assert_eq!(visible.bits.len(), lists.skeleton.as_ref().unwrap().list.len());
    }
}

#[test]
fn early_geometry_is_provisional_and_final_lists_match_sync() {
    use knotwork_studio::core::derive::{Stage, run_slow};
    use std::cell::{Cell, RefCell};
    let doc = DocState::new(Document::new(Design::grid(GridSource::new(29, 30)), Style::default()));
    let derived = RefCell::new(Derived::default());
    let job = DeriveJob::new(&doc, &derived.borrow(), ViewChoice::Finished);
    let published = Cell::new(false);
    let checkpoint_path = RefCell::new(None);
    let completed = pollster::block_on(run_slow(
        &derived,
        Some(job),
        &doc,
        ViewChoice::Finished,
        || async { true },
        Some(|| {
            let d = derived.borrow();
            assert!(!d.scene_complete);
            assert!(!d.lists.as_ref().unwrap().complete);
            assert!(!d.lists.as_ref().unwrap().main.list.is_empty(), "checkpoint must actually draw centrelines");
            assert!(!d.is_current(&doc, ViewChoice::Finished));
            assert!(matches!(d.stage, Stage::LayingOut { .. }));
            assert!(d.scene.as_ref().unwrap().items.iter().all(|i| i.role == knotwork_geom::Role::Centreline));
            assert!(d.list_inputs(&doc).is_none(), "provisional Scene cannot be relisted as final");
            checkpoint_path.replace(Some(d.lists.as_ref().unwrap().main.list.item(0).path));
            published.set(true);
        }),
    ));
    assert!(completed && published.get());
    let mut sync = Derived::default();
    sync.derive_sync(&doc, ViewChoice::Finished);
    let d = derived.borrow();
    assert!(d.scene_complete && d.is_current(&doc, ViewChoice::Finished));
    assert_eq!(d.scene, sync.scene);
    assert_eq!(d.lists, sync.lists);
    let hover = &d.lists.as_ref().unwrap().skeleton.as_ref().unwrap().list;
    assert!(std::sync::Arc::ptr_eq(checkpoint_path.borrow().as_ref().unwrap(), &hover.item(0).path));
}

#[test]
fn cancelling_after_checkpoint_never_publishes_final_geometry() {
    use knotwork_studio::core::derive::run_slow;
    use std::cell::{Cell, RefCell};
    let doc = DocState::new(Document::new(Design::grid(GridSource::new(29, 30)), Style::default()));
    let derived = RefCell::new(Derived::default());
    let job = DeriveJob::new(&doc, &derived.borrow(), ViewChoice::Finished);
    let cancelled = Cell::new(false);
    assert!(!pollster::block_on(run_slow(
        &derived,
        Some(job),
        &doc,
        ViewChoice::Finished,
        || async { !cancelled.get() },
        Some(|| cancelled.set(true))
    )));
    let d = derived.borrow();
    assert!(cancelled.get());
    assert!(!d.scene_complete && !d.is_current(&doc, ViewChoice::Finished));
}

#[test]
fn glyph_replacement_while_checkpoint_lists_build_cancels_publication() {
    use knotwork_studio::core::{derive::run_slow, packs};
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };
    struct Restore(packs::PackSet);
    impl Drop for Restore {
        fn drop(&mut self) {
            packs::install_glyphs(&self.0);
        }
    }
    let _restore = Restore(packs::installed());
    let mut pack = (*packs::default_pack()).clone();
    pack.manifest.id = "acme.checkpoint".into();
    let mut glyph = knotwork_geom::GlyphLibrary::builtin().get("knot.heads.hound").unwrap().clone();
    glyph.id = "acme.checkpoint.head".into();
    pack.glyphs = vec![knotwork_format::pack::PackGlyph {
        file: "heads/test.json".into(),
        dto: knotwork_format::glyph::glyph_to_dto(&glyph),
        glyph,
    }];
    let replacement = packs::PackSet::bundled().with_user(packs::UserPack {
        pack: Rc::new(pack),
        zip: Rc::new(Vec::new()),
        enabled: true,
        integrity: knotwork_format::pack::Integrity::Unsealed { hash: String::new() },
    });
    let doc = DocState::new(Document::new(Design::grid(GridSource::new(29, 30)), Style::default()));
    let derived = RefCell::new(Derived::default());
    let job = DeriveJob::new(&doc, &derived.borrow(), ViewChoice::Finished);
    let changed = Cell::new(false);
    let published = Cell::new(false);
    let done = pollster::block_on(run_slow(
        &derived,
        Some(job),
        &doc,
        ViewChoice::Finished,
        || async {
            if matches!(derived.borrow().stage, knotwork_studio::core::derive::Stage::LayingOut { .. })
                && !changed.replace(true)
            {
                packs::install_glyphs(&replacement);
            }
            true
        },
        Some(|| published.set(true)),
    ));
    assert!(changed.get() && !done && !published.get());
    assert!(derived.borrow().scene.is_none());
    let job = DeriveJob::new(&doc, &derived.borrow(), ViewChoice::Finished);
    let done = pollster::block_on(run_slow(
        &derived,
        Some(job),
        &doc,
        ViewChoice::Finished,
        || async { true },
        Some(|| {
            published.set(true);
            packs::install_glyphs(&packs::PackSet::bundled());
        }),
    ));
    assert!(published.get() && !done, "glyph replacement after publication cancels the continuing builder");
    assert!(!derived.borrow().scene_complete);
    assert_ne!(derived.borrow().glyph_for, packs::glyph_revision());
}
