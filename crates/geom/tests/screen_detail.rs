use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{LayoutBuilder, LayoutOptions, Purpose, Role, ScreenDetail, Style, layout};

#[test]
fn painted_is_exact_full_projection_including_bounds() {
    for (cols, rows) in [(1, 1), (2, 3), (9, 10), (10, 10)] {
        let mut grid = GridSource::new(cols, rows);
        for i in 0..18 {
            if cols > 1 && rows > 1 {
                grid.breaks.insert(Pivot::new(2, 1), [Break::None, Break::Horizontal, Break::Vertical][i % 3]);
                if i > 2 {
                    let x = 1 + (i as i32 / 3) % (cols as i32 - 1);
                    let y = (i as i32 / 2) % (rows as i32 - 1);
                    grid.breaks.insert(Pivot::new(2 * x, 2 * y + 1), [Break::Horizontal, Break::Vertical][i % 2]);
                }
            }
            let d = Design::grid(grid.clone());
            let k = d.weave().unwrap();
            let opts = LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() };
            let mut reference = layout(&k, &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
            reference.items.retain(|i| i.role != Role::RibbonEdge);
            reference.detail = ScreenDetail::Painted;
            let mut builder = LayoutBuilder::new(&k, &d, &Style::default(), Purpose::Screen, &opts).unwrap();
            while !builder.step(7).is_finished() {}
            assert_eq!(builder.finish().unwrap(), reference, "{cols}x{rows} edit {i}");
        }
    }
}

#[test]
fn explicit_ineligible_requests_fail_and_full_json_stays_unchanged() {
    let d = Design::grid(GridSource::new(4, 5));
    let k = d.weave().unwrap();
    let opts = LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() };
    for purpose in [Purpose::Print, Purpose::TransferSheet, Purpose::CutStencil, Purpose::Solid] {
        assert!(LayoutBuilder::new(&k, &d, &Style::default(), purpose, &opts).is_err());
    }
    let style = Style { background: None, ..Default::default() };
    assert!(LayoutBuilder::new(&k, &d, &style, Purpose::Screen, &opts).is_err());
    let opts = LayoutOptions { mode: Some(knotwork_geom::GeometryMode::True), ..opts };
    assert!(LayoutBuilder::new(&k, &d, &Style::default(), Purpose::Screen, &opts).is_err());
    #[cfg(feature = "serde")]
    {
        let full = layout(&k, &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
        assert!(serde_json::to_value(&full).unwrap().get("detail").is_none());
        let small = layout(
            &k,
            &d,
            &Style::default(),
            Purpose::Screen,
            &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
        )
        .unwrap();
        assert_eq!(serde_json::to_value(&small).unwrap()["detail"], "Painted");
        assert_eq!(knotwork_geom::scene_with_items(&small, small.items.clone(), small.bounds), small);
    }
}

#[test]
fn cached_checkpoint_layouts_keep_exact_full_projection_and_reject_warps() {
    use std::sync::Arc;
    struct Shift;
    impl knotwork_geom::Warp for Shift {
        fn map(&self, p: knotwork_geom::kurbo::Point) -> knotwork_geom::kurbo::Point {
            p + (1.0, 2.0)
        }
    }
    let mut d = Design::grid(GridSource::new(9, 10));
    let opts = LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() };
    let mut reuse = None;
    for brk in [Break::Horizontal, Break::Vertical, Break::None] {
        d.set_break(Pivot::new(2, 1), brk).unwrap();
        let k = d.weave().unwrap();
        let mut b = LayoutBuilder::new(&k, &d, &Style::default(), Purpose::Screen, &opts)
            .unwrap()
            .with_reuse(reuse)
            .with_skeleton_checkpoint();
        while !b.step(11).is_finished() {
            if let Some(checkpoint) = b.take_skeleton() {
                assert_eq!(checkpoint.detail, ScreenDetail::Painted);
            }
        }
        let (actual, next, _) = b.finish_with_reuse().unwrap();
        reuse = next;
        let mut full = layout(&k, &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
        full.items.retain(|i| i.role != Role::RibbonEdge);
        full.detail = ScreenDetail::Painted;
        assert_eq!(actual, full);
        for warp_first in [false, true] {
            let b = LayoutBuilder::new(&k, &d, &Style::default(), Purpose::Screen, &opts).unwrap();
            let b = if warp_first {
                b.with_warp(Arc::new(Shift)).with_reuse(None)
            } else {
                b.with_reuse(None).with_warp(Arc::new(Shift))
            };
            assert_eq!(b.finish().unwrap_err(), knotwork_geom::Error::UnsupportedScreenDetail);
        }
    }
}

#[cfg(feature = "layout-profile")]
#[test]
fn unused_edge_flattening_work_is_skipped_not_just_stripped() {
    let d = Design::grid(GridSource::new(20, 20));
    let k = d.weave().unwrap();
    knotwork_geom::profile::take();
    let full = layout(&k, &d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    let before = knotwork_geom::profile::take();
    let small = layout(
        &k,
        &d,
        &Style::default(),
        Purpose::Screen,
        &LayoutOptions { detail: ScreenDetail::Painted, ..Default::default() },
    )
    .unwrap();
    let after = knotwork_geom::profile::take();
    assert!(after.flattens < before.flattens / 2, "{before:?} -> {after:?}");
    assert_eq!(before.crossings, after.crossings);
    assert!(after.sides < before.sides / 2, "interior offsets need no reconstruction: {before:?} -> {after:?}");
    assert!(small.items.len() < full.items.len() * 3 / 5);
}
