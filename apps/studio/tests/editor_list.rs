//! Complete compact editor lists remain ready at every viewport and revision.
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_format::Document;
use knotwork_geom::Style;
use knotwork_studio::core::{
    chunks::CullIndex,
    derive::{Derived, ViewChoice, is_detail},
    doc::DocState,
    geometry::RectMm,
};

#[test]
fn offscreen_edits_publish_all_geometry_and_exact_spatial_visibility() {
    for cols in [39, 40] {
        let mut doc = DocState::new(Document::new(Design::grid(GridSource::new(cols, 40)), Style::default()));
        let mut d = Derived::default();
        for edit in 0..5 {
            if edit > 0 {
                doc.document.design.set_break(Pivot::new(60 + edit * 2, 61), Break::Horizontal).unwrap();
                doc.design_rev += 1;
            }
            d.derive_sync(&doc, ViewChoice::Finished);
            let lists = d.lists.as_ref().unwrap();
            assert!(lists.complete && d.scene_complete);
            let list = &lists.main.list;
            assert!(list.is_compact());
            let before = d.render_reuse.stats();
            let timings = d.timings.diagnostic_json();
            let (scene, style) = d.list_inputs(&doc).unwrap();
            let eager = knotwork_render::display_list(
                &scene,
                &knotwork_render::View::finished(),
                &style,
                &knotwork_studio::core::derive::list_options(),
            )
            .unwrap();
            assert_eq!(list.to_display_list(), eager);
            let index = CullIndex::new(list);
            // Visit the formerly offscreen edit, the border, and the whole Design.
            for (x, y, width) in [(0., 0., 30.), (280., 280., 70.), (-20., -20., 450.), (170., 50., 10.)] {
                let rect = RectMm { x0: x, y0: y, x1: x + width, y1: y + width };
                let mut actual = Vec::new();
                index.visit(list, &rect, |i| {
                    actual.push(i);
                    true
                });
                actual.sort_unstable();
                let expected: Vec<_> = eager
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(i, it)| {
                        let b = it.bbox;
                        rect.intersects(&RectMm { x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1 }).then_some(i)
                    })
                    .collect();
                assert_eq!(actual, expected);
                for i in actual {
                    assert_eq!(list.item(i), eager.items[i]);
                    let it = &eager.items[i];
                    let detail = matches!(it.role, knotwork_geom::Role::RibbonEdge | knotwork_geom::Role::Cusp)
                        || it
                            .group
                            .as_deref()
                            .is_some_and(|g| g.starts_with("pass-kerb") || g.starts_with("pass-over-kerb"));
                    assert_eq!(is_detail(list, i), detail);
                }
            }
            assert_eq!(d.render_reuse.stats(), before);
            assert_eq!(d.timings.diagnostic_json(), timings);
            while !d.trash.borrow_mut().collect(1000) {}
        }
    }
}
