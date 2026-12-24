use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{LayoutBuilder, LayoutOptions, Purpose, Style, layout};

#[test]
fn local_break_reuses_reach_and_preserves_complete_scene() {
    let mut design = Design::grid(GridSource::new(20, 20));
    let mut reuse = None;
    for (i, brk) in [Break::None, Break::Horizontal, Break::Vertical, Break::None].into_iter().enumerate() {
        design.set_break(Pivot::new(2, 1), brk).unwrap();
        let knot = design.weave().unwrap();
        let (scene, next, stats) =
            LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                .unwrap()
                .with_reuse(reuse)
                .finish_with_reuse()
                .unwrap();
        if i > 0 {
            assert!(stats.hits > 0, "{stats:?}");
        }
        assert_eq!(
            scene,
            layout(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap()
        );
        reuse = next;
    }
}

#[test]
fn joins_splits_seeded_edits_and_repeated_states_match_fresh() {
    for (cols, rows) in [(9, 10), (10, 10)] {
        let mut design = Design::grid(GridSource::new(cols, rows));
        let pivots: Vec<_> = design.as_grid().unwrap().user_pivots().collect();
        let mut reuse = None;
        let mut seed = 42u64;
        let mut counts = Vec::new();
        let mut hits = 0;
        for i in 0..50 {
            let knot = design.weave().unwrap();
            counts.push(knot.strands().len());
            let mut builder =
                LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                    .unwrap()
                    .with_reuse(reuse)
                    .with_skeleton_checkpoint();
            while !builder.step(7).is_finished() {
                let _ = builder.take_skeleton();
            }
            let (scene, next, stats) = builder.finish_with_reuse().unwrap();
            assert_eq!(
                scene,
                layout(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap(),
                "{cols}x{rows} edit {i}"
            );
            assert!(stats.bytes <= 8 * 1024 * 1024);
            hits += stats.hits;
            reuse = next;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let p = if i < 12 { Pivot::new(2, 1) } else { pivots[(seed >> 32) as usize % pivots.len()] };
            design.set_break(p, [Break::Horizontal, Break::Vertical, Break::None][i % 3]).unwrap();
        }
        assert!(counts.windows(2).any(|w| w[0] < w[1]));
        assert!(counts.windows(2).any(|w| w[0] > w[1]));
        assert!(hits > 0);
    }
}

#[test]
fn ineligible_styles_and_custom_warps_bypass_reuse() {
    use knotwork_geom::{
        Warp,
        kurbo::{Point, Vec2},
    };
    use std::sync::Arc;
    struct Shift;
    impl Warp for Shift {
        fn map(&self, p: Point) -> Point {
            p + Vec2::new(1.0, 2.0)
        }
    }
    let design = Design::grid(GridSource::new(5, 6));
    let knot = design.weave().unwrap();
    for style in [Style { background: None, ..Style::default() }, Style { slide: 0.4, ..Style::default() }] {
        let (scene, reuse, stats) =
            LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default())
                .unwrap()
                .with_reuse(None)
                .finish_with_reuse()
                .unwrap();
        assert!(reuse.is_none());
        assert_eq!(stats.hits + stats.misses, 0);
        assert_eq!(scene, layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default()).unwrap());
    }
    for attach_first in [true, false] {
        let b =
            LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
        let b = if attach_first {
            b.with_reuse(None).with_warp(Arc::new(Shift))
        } else {
            b.with_warp(Arc::new(Shift)).with_reuse(None)
        };
        let (scene, reuse, _) = b.finish_with_reuse().unwrap();
        assert!(reuse.is_none());
        let fresh = LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
            .unwrap()
            .with_warp(Arc::new(Shift))
            .finish()
            .unwrap();
        assert_eq!(scene, fresh);
    }
}

#[test]
fn dense_breaks_bound_retention_and_still_match_fresh() {
    let mut design = Design::grid(GridSource::new(48, 48));
    let pivots: Vec<_> = design.as_grid().unwrap().user_pivots().collect();
    for (i, p) in pivots.into_iter().enumerate() {
        if i % 3 == 0 {
            design.set_break(p, if i % 2 == 0 { Break::Horizontal } else { Break::Vertical }).unwrap();
        }
    }
    let knot = design.weave().unwrap();
    let mut reuse = None;
    let fresh = layout(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
    for _ in 0..4 {
        let (scene, next, stats) =
            LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                .unwrap()
                .with_reuse(reuse)
                .finish_with_reuse()
                .unwrap();
        assert_eq!(scene, fresh);
        assert!(stats.bytes <= 8 * 1024 * 1024);
        reuse = next;
    }
}

#[test]
fn distinct_interior_edits_reuse_within_the_original_long_strand() {
    let mut design = Design::grid(GridSource::new(29, 30));
    assert_eq!(design.weave().unwrap().strands().len(), 1);
    let mut reuse = None;
    let mut hits = 0;
    for i in 0..8 {
        if i > 0 {
            design
                .set_break(Pivot::new(2 * i, 31), if i % 2 == 0 { Break::Horizontal } else { Break::Vertical })
                .unwrap();
        }
        let knot = design.weave().unwrap();
        let (scene, next, stats) =
            LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                .unwrap()
                .with_reuse(reuse)
                .finish_with_reuse()
                .unwrap();
        hits += stats.hits;
        assert_eq!(
            scene,
            layout(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap()
        );
        reuse = next;
    }
    assert!(hits > 0, "distinct edits must reuse local calculations, not only repeated whole states");
}

#[test]
fn distinct_browser_walk_reuses_local_inputs_and_key_workspace() {
    let mut design = Design::grid(GridSource::new(29, 30));
    let mut reuse = None;
    let mut misses = 0;
    for i in 0..=6 {
        if i > 0 {
            design.set_break(Pivot::new(4 + 2 * i, 3), Break::Horizontal).unwrap();
        }
        let knot = design.weave().unwrap();
        let (scene, next, stats) =
            LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                .unwrap()
                .with_reuse(reuse)
                .finish_with_reuse()
                .unwrap();
        assert_eq!(
            scene,
            layout(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap()
        );
        assert!(
            stats.key_buffer_growths <= 4,
            "reuse key workspace instead of allocating for every Crossing: {stats:?}"
        );
        misses += stats.misses;
        if i > 0 {
            assert!(stats.misses <= 12, "local arc origins must survive distinct edits: {stats:?}");
            assert!(stats.hits > 100, "{stats:?}");
        }
        reuse = next;
    }
    assert!(misses > 100, "exercise cold computations as well as hits");
}
