//! Hit testing.

mod common;

use common::*;
use knotwork_geom::Style;
use knotwork_geom::kurbo::Point;
use knotwork_render::{DrawMode, HitTarget, UnderGap, View, display_list, hit_test};

#[test]
fn plait_2x3_painted() {
    let scene = painted(&plait(2, 3));
    let list = display_list(&scene, &View::finished(), &Style::default(), &opts()).unwrap();
    assert_eq!(list.mode, DrawMode::Painted);
    let at = |p: Point| p + list.offset;
    // Every Crossing point hits its over redraw, the topmost item there.
    for c in &scene.crossings {
        assert_eq!(hit_test(&list, at(c.at), 0.1), Some(HitTarget::Crossing(c.index)), "crossing {}", c.index);
    }
    // A cusp corner on the centreline, far from every redraw, hits the strand.
    assert_eq!(hit_test(&list, at(Point::new(2.5, 2.5)), 0.1), Some(HitTarget::Strand(0)));
    // Within w/2 + tol of the centreline still hits; beyond it does not.
    let w = scene.width_mm;
    assert_eq!(hit_test(&list, at(Point::new(2.5 - 0.5 * w - 0.05, 3.0)), 0.1), Some(HitTarget::Strand(0)));
    assert_eq!(hit_test(&list, at(Point::new(2.5 - 0.5 * w - 0.3, 3.0)), 0.1), None);
    // Outside the drawing and in a Region's interior: nothing.
    assert_eq!(hit_test(&list, Point::new(-5.0, -5.0), 0.5), None);
    assert_eq!(hit_test(&list, at(Point::new(5.0, 15.0)), 0.1), None);
}

#[test]
fn true_mode_polygons() {
    let scene = trued(&plait(2, 3));
    let view = View::Finished { mode: DrawMode::True };
    let list = display_list(&scene, &view, &Style::default(), &opts()).unwrap();
    let at = |p: Point| p + list.offset;
    assert_eq!(hit_test(&list, at(Point::new(2.5, 2.5)), 0.0), Some(HitTarget::Strand(0)));
    assert_eq!(hit_test(&list, at(Point::new(5.0, 15.0)), 0.0), None);
}

#[test]
fn construction_pivots() {
    let scene = painted(&breaks_5x7());
    let list = display_list(&scene, &View::construction(), &Style::default(), &opts()).unwrap();
    let c = scene.construction.as_ref().unwrap();
    for p in &c.pivots {
        assert_eq!(hit_test(&list, p.at + list.offset, 0.0), Some(HitTarget::Pivot { x: p.x, y: p.y }));
    }
    // Skeleton strands are hit within half the line width plus the tolerance.
    let list = display_list(&scene, &View::skeleton(UnderGap::None), &Style::default(), &opts()).unwrap();
    let cusp = Point::new(0.0, 0.0) + list.offset;
    let on = scene.crossings[0].at + list.offset;
    assert!(matches!(hit_test(&list, on, 0.0), Some(HitTarget::Strand(_))));
    assert_eq!(hit_test(&list, cusp, 0.1), None);
}
