//! The compact representation is a complete, exact eager-list projection.
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{LayoutOptions, Purpose, ScreenDetail, Style, layout};
use knotwork_render::{DisplayListBuilder, RenderReuse, SvgOptions, View, display_list, write_svg};

#[test]
fn extended_painted_scene_with_trailing_glyph_uses_exact_eager_fallback() {
    use knotwork_geom::{
        Layer, Provenance, Role, SceneItem,
        kurbo::{Rect, Shape},
        scene_with_items,
    };

    let design = Design::grid(GridSource::new(4, 5));
    let style = Style::default();
    let opts = SvgOptions::default();
    let view = View::finished();
    let knot = design.weave().unwrap();
    let scene = layout(
        &knot,
        &design,
        &style,
        Purpose::Screen,
        &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
    )
    .unwrap();
    // Real drawable geometry attached to an existing Strand, with ordinary
    // default paint and options. Only Scene extension distinguishes this request.
    let mut items = scene.items.clone();
    items.push(SceneItem {
        path: Rect::new(1.0, 2.0, 4.0, 6.0).to_path(0.1),
        role: Role::Glyph,
        layer: Layer::Strands,
        prov: Provenance { strand: Some(0), ..Default::default() },
        z: 3,
    });
    let extended = scene_with_items(&scene, items, scene.bounds);
    assert_eq!(extended.detail, ScreenDetail::Painted);
    let expected = display_list(&extended, &view, &style, &opts).unwrap();
    assert!(expected.items.iter().any(|it| it.role == Role::Glyph));
    assert_eq!(expected.items.last().unwrap().role, Role::Glyph);
    assert_eq!(
        expected.items.iter().filter(|it| it.id.as_deref().is_some_and(|id| id.starts_with("crossing-"))).count(),
        scene.crossings.len()
    );

    for cached in [false, true] {
        let mut builder = DisplayListBuilder::new(&extended, &view, &style, &opts).unwrap();
        if cached {
            builder = builder.with_reuse(RenderReuse::new());
        }
        let mut builder = builder.for_editor();
        while !builder.step(7).is_finished() {}
        let actual = builder.finish_editor().unwrap();
        assert_eq!(actual.len(), expected.items.len());
        let mut ordinals = std::collections::BTreeSet::new();
        let mut bounds = Vec::new();
        actual.visit_bounds(|i, bbox| bounds.push((i, bbox)));
        assert_eq!(bounds, expected.items.iter().enumerate().map(|(i, it)| (i, it.bbox)).collect::<Vec<_>>());
        for (i, item) in expected.items.iter().enumerate() {
            let projected = actual.item(i);
            assert!(ordinals.insert(projected.z), "duplicate ordinal, cached={cached}");
            assert_eq!(projected.z, i as u32);
            assert_eq!(projected, *item);
            assert_eq!(actual.bbox(i), item.bbox);
            assert_eq!(actual.role_group(i), (item.role, item.group.as_deref(), item.layer));
        }
        let projected = actual.to_display_list();
        assert_eq!(projected, expected);
        assert_eq!(write_svg(&projected, &opts), write_svg(&expected, &opts));
        assert!(!actual.is_compact());
    }
}

#[test]
fn compact_crossing_passes_equal_eager_after_distinct_edits() {
    for cols in [12, 13] {
        let mut design = Design::grid(GridSource::new(cols, 12));
        let style = Style::default();
        let opts = SvgOptions::default();
        let view = View::finished();
        let reuse = RenderReuse::new();
        for edit in 0..10 {
            if edit > 0 {
                design.set_break(Pivot::new(2 + 2 * edit, 3), Break::Horizontal).unwrap();
            }
            let knot = design.weave().unwrap();
            let scene = layout(
                &knot,
                &design,
                &style,
                Purpose::Screen,
                &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
            )
            .unwrap();
            let expected = display_list(&scene, &view, &style, &opts).unwrap();
            let mut builder =
                DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap().with_reuse(reuse.clone()).for_editor();
            while !builder.step(13).is_finished() {}
            let actual = builder.finish_editor().unwrap();
            assert!(actual.is_compact());
            assert!(actual.header().items.len() < actual.len() / 2);
            let before = reuse.stats();
            assert_eq!(actual.to_display_list(), expected, "{cols}, edit {edit}");
            assert_eq!(write_svg(&actual.to_display_list(), &opts), write_svg(&expected, &opts));
            for (i, item) in expected.items.iter().enumerate().rev() {
                assert_eq!(actual.bbox(i), item.bbox);
                assert_eq!(actual.role_group(i), (item.role, item.group.as_deref(), item.layer));
                assert_eq!(actual.item(i), *item);
            }
            assert_eq!(reuse.stats(), before, "access performs no preparation");
        }
    }
}

#[test]
fn dense_breaks_palette_and_options_project_exactly_with_and_without_cache() {
    use knotwork_geom::{Colouring, Rgba};
    let mut design = Design::grid(GridSource::new(9, 10));
    let default = Style::default();
    let view = View::finished();
    let reuse = RenderReuse::new();
    for edit in 0..40 {
        let pivot = Pivot::new(2 + 2 * (edit % 7), 1 + 2 * (edit / 7));
        design.set_break(pivot, if edit % 2 == 0 { Break::Vertical } else { Break::Horizontal }).unwrap();
        let knot = design.weave().unwrap();
        let scene = layout(
            &knot,
            &design,
            &default,
            Purpose::Screen,
            &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
        )
        .unwrap();
        let style = Style { colouring: Colouring::Single(Rgba(19, 72, 133, 255)), ..default.clone() };
        let opts = SvgOptions { ids: edit % 2 == 0, a11y: edit % 3 == 0, ..Default::default() };
        let expected = display_list(&scene, &view, &style, &opts).unwrap();
        for cached in [false, true] {
            let mut builder = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap();
            if cached {
                builder = builder.with_reuse(reuse.clone());
            }
            let compact = builder.for_editor().finish_editor().unwrap();
            assert!(compact.is_compact());
            assert_eq!(compact.to_display_list(), expected, "edit {edit}, cached {cached}");
        }
    }
}

#[test]
fn full_and_skeleton_requests_keep_eager_adapter() {
    let design = Design::grid(GridSource::new(4, 5));
    let style = Style::default();
    let opts = SvgOptions::default();
    let knot = design.weave().unwrap();
    let scene = layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default()).unwrap();
    for view in [View::finished(), View::skeleton(knotwork_render::UnderGap::None)] {
        let actual =
            DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap().for_editor().finish_editor().unwrap();
        assert!(!actual.is_compact());
        assert_eq!(actual.to_display_list(), display_list(&scene, &view, &style, &opts).unwrap());
    }
}

#[test]
fn immutable_frames_keep_geometry_alive_across_retirement_and_late_activation() {
    use std::sync::Arc;
    let design = Design::grid(GridSource::new(12, 13));
    let style = Style::default();
    let opts = SvgOptions::default();
    let view = View::finished();
    let knot = design.weave().unwrap();
    let scene = layout(
        &knot,
        &design,
        &style,
        Purpose::Screen,
        &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
    )
    .unwrap();
    let reuse = RenderReuse::new();
    let build = || {
        DisplayListBuilder::new(&scene, &view, &style, &opts)
            .unwrap()
            .with_reuse(reuse.clone())
            .for_editor()
            .finish_editor()
            .unwrap()
    };
    let first = build();
    let second = build();
    let i = first.header().items.len();
    assert!(Arc::ptr_eq(&first.item(i).path, &second.item(i).path));
    let cloned = first.clone();
    let expected = cloned.to_display_list();
    let mut disposal = first.into_disposal();
    while !disposal.step() {}
    drop(disposal.into_header());
    assert_eq!(cloned.to_display_list(), expected);
    let mut late = DisplayListBuilder::new(&scene, &view, &style, &opts).unwrap();
    late.step(50);
    let late = late.for_editor().finish_editor().unwrap();
    assert!(!late.is_compact());
    assert_eq!(late.to_display_list(), expected);
}
