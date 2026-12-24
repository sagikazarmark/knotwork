//! Prepared geometry must share storage, but never stale per-list metadata.
mod common;

use common::*;
use knotwork_core::{Break, Pivot};
use knotwork_geom::{Colouring, Rgba, Role, Style};
use knotwork_render::{DisplayListBuilder, HitShape, RenderReuse, View, display_list, write_svg};
use std::sync::Arc;

#[test]
fn prepared_paths_and_hits_share_storage_and_detach_on_edit() {
    let scene = painted(&plait(12, 13));
    let style = Style::default();
    let view = View::finished();
    let opts = opts();
    let reuse = RenderReuse::new();
    let build = |style: &Style| {
        DisplayListBuilder::new(&scene, &view, style, &opts).unwrap().with_reuse(reuse.clone()).finish().unwrap()
    };
    let first = build(&style);
    let style = Style { colouring: Colouring::Single(Rgba(32, 80, 140, 255)), ..style };
    let second = build(&style);
    assert_eq!(second, display_list(&scene, &view, &style, &opts).unwrap());
    let mut shared = 0;
    for (a, b) in first.items.iter().zip(&second.items).filter(|(a, _)| a.role == Role::OverSegment) {
        assert!(Arc::ptr_eq(&a.path, &b.path));
        if let (Some(a), Some(b)) = (&a.hit, &b.hit) {
            let (HitShape::Stroke { path: a, .. }, HitShape::Stroke { path: b, .. }) = (&a.shape, &b.shape) else {
                panic!("stroke hits")
            };
            assert!(Arc::ptr_eq(a, b));
        }
        shared += 1;
    }
    assert!(shared > 300);
    let mut copy = second.clone();
    let i = copy.items.iter().position(|i| i.role == Role::OverSegment).unwrap();
    assert!(Arc::ptr_eq(&copy.items[i].path, &second.items[i].path));
    copy.items[i].d.push_str(" M 0 0");
    assert!(!Arc::ptr_eq(&copy.items[i].path, &second.items[i].path));
    assert_ne!(copy.items[i].d, second.items[i].d);
    assert_eq!(second, display_list(&scene, &view, &style, &opts).unwrap());
}

#[test]
fn physical_direction_cache_survives_distinct_breaks_and_reverting() {
    let mut design = plait(19, 20);
    let reuse = RenderReuse::new();
    let style = Style::default();
    let view = View::finished();
    let opts = opts();
    for edit in 0..24 {
        if edit > 0 {
            let pivot = Pivot::new(if edit <= 3 { 10 } else { 2 + 2 * ((edit - 4) % 9) }, 9);
            let state = if edit <= 3 {
                [Break::None, Break::Horizontal, Break::Vertical, Break::None][edit as usize]
            } else if edit < 13 {
                Break::Horizontal
            } else {
                Break::None
            };
            design.set_break(pivot, state).unwrap();
        }
        let scene = painted(&design);
        let before = reuse.stats();
        let expected = display_list(&scene, &view, &style, &opts).unwrap();
        let mut builder = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap().with_reuse(reuse.clone());
        while !builder.step(13).is_finished() {}
        let actual = builder.finish().unwrap();
        assert_eq!(actual, expected, "edit {edit}");
        assert_eq!(write_svg(&actual, &opts), write_svg(&expected, &opts));
        let after = reuse.stats();
        if edit > 3 {
            assert!(after.hits - before.hits > scene.crossings.len() / 2, "distinct edit {edit}");
        }
        assert!(after.entries <= 2 * 19 * 20 * 2);
    }
}

/// Native large-workload oracle; includes full geometry and complete lists.
#[test]
#[ignore = "large native full-geometry oracle"]
fn large_painted_detail_reuse_equals_full_reference() {
    use knotwork_geom::{LayoutOptions, Purpose, ScreenDetail, layout};
    for cols in [200, 199] {
        let mut design = plait(cols, 200);
        let style = Style::default();
        let view = View::finished();
        let opts = opts();
        let reuse = RenderReuse::new();
        for edit in 0..5 {
            if edit > 0 {
                design.set_break(Pivot::new(100 + 4 * edit, 99), Break::Horizontal).unwrap();
            }
            let knot = design.weave().unwrap();
            let full = layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default()).unwrap();
            let expected = display_list(&full, &view, &style, &opts).unwrap();
            let small = layout(
                &knot,
                &design,
                &style,
                Purpose::Screen,
                &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
            )
            .unwrap();
            let actual = DisplayListBuilder::new(&small, &view, &style, &opts)
                .unwrap()
                .with_reuse(reuse.clone())
                .finish()
                .unwrap();
            assert_eq!(actual, expected, "{cols}x200 edit {edit}");
            assert_eq!(write_svg(&actual, &opts), write_svg(&expected, &opts));
            let compact = DisplayListBuilder::new(&small, &view, &style, &opts)
                .unwrap()
                .with_reuse(reuse.clone())
                .for_editor()
                .finish_editor()
                .unwrap();
            assert!(compact.is_compact());
            let before = reuse.stats();
            assert_eq!(compact.to_display_list(), expected);
            assert_eq!(write_svg(&compact.to_display_list(), &opts), write_svg(&expected, &opts));
            assert_eq!(reuse.stats(), before);
        }
    }
}
