//! Ornament: a plain circular band drawn around the finished
//! drawing. It is not a Strand — it crosses nothing and the Knot is unchanged
//! — so it is one `Role::Ornament` item on the Strands layer, sized from the
//! drawing's bounds, and it grows the Scene's bounds.

mod common;

use common::*;
use knotwork_geom::kurbo::{PathEl, Point, Shape};
use knotwork_geom::{
    GeometryMode, Layer, LayoutOptions, Ornament, Purpose, Quantity, Ring, Role, Scene, Style, layout,
    scene_fingerprint,
};

fn scene(d: &knotwork_core::Design, style: &Style, purpose: Purpose) -> Scene {
    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..LayoutOptions::default() };
    layout(&knot(d), d, style, purpose, &opts).unwrap()
}

fn ringed(ring: Ring) -> Style {
    Style { ornament: Some(Ornament::Ring(ring)), ..Style::default() }
}

/// The ring item's two circles as (centre, radius), inner first.
fn circles(s: &Scene) -> (Point, f64, f64) {
    let items: Vec<_> = s.items.iter().filter(|i| i.role == Role::Ornament).collect();
    assert_eq!(items.len(), 1, "one ring item");
    let it = items[0];
    assert_eq!(it.layer, Layer::Strands);
    assert_eq!(it.prov.strand, None);
    let subpaths = it.path.elements().iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count();
    assert_eq!(subpaths, 2, "an annulus: two closed circles");
    let bb = it.path.bounding_box();
    let c = bb.center();
    let mut radii: Vec<f64> = Vec::new();
    for e in it.path.elements() {
        if let PathEl::MoveTo(p) = e {
            radii.push((*p - c).hypot());
        }
    }
    radii.sort_by(f64::total_cmp);
    (c, radii[0], radii[1])
}

#[test]
fn a_ring_surrounds_the_drawing_and_grows_the_bounds() {
    let d = plait(4, 4);
    let base = scene(&d, &Style::default(), Purpose::Screen);
    assert!(base.items.iter().all(|i| i.role != Role::Ornament), "no ornament by default");

    let s = scene(&d, &ringed(Ring::default()), Purpose::Screen);
    let (c, r_in, r_out) = circles(&s);
    let o: f64 = s.outline_mm.iter().sum();
    // Centred on the drawing, with the drawing's circumcircle inside the band.
    let bc = base.bounds.center();
    assert!((c - bc).hypot() < 0.05, "centred on the drawing: {c:?} vs {bc:?}");
    let circum = 0.5 * (base.bounds.width().hypot(base.bounds.height()));
    assert!(r_in >= circum - 1e-6, "inner edge clears the corners: {r_in} ≥ {circum}");
    // The default band is one Width wide.
    assert!((r_out - r_in - s.width_mm).abs() < 0.05, "band width {} ≈ Width {}", r_out - r_in, s.width_mm);
    // The ring is inside the Scene's bounds (with its outline).
    assert!(s.bounds.x0 <= c.x - r_out - o + 1e-6 && s.bounds.x1 >= c.x + r_out + o - 1e-6);
    assert!(s.bounds.y0 <= c.y - r_out - o + 1e-6 && s.bounds.y1 >= c.y + r_out + o - 1e-6);
    // Everything else is as before: same Strands, Crossings and strand geometry.
    let strands_only = |s: &Scene| -> Vec<_> { s.items.iter().filter(|i| i.role != Role::Ornament).cloned().collect() };
    assert_eq!(strands_only(&s), strands_only(&base));
    assert_eq!(s.summary, base.summary);
    assert_ne!(scene_fingerprint(&s), scene_fingerprint(&base));
}

#[test]
fn radius_width_and_purpose_are_honoured() {
    let d = plait(3, 5);
    let r = Ring { radius: Some(Quantity::cell(6.0)), width: Quantity::mm(2.5), ..Ring::default() };
    let s = scene(&d, &ringed(r), Purpose::Print);
    let (_, r_in, r_out) = circles(&s);
    assert!((r_in - 60.0).abs() < 0.05, "inner radius 6 cells = 60 mm: {r_in}");
    assert!((r_out - r_in - 2.5).abs() < 0.05, "band 2.5 mm: {}", r_out - r_in);

    // A ring that would fall inside the drawing is pushed out to the drawing's circumcircle.
    let tiny = Ring { radius: Some(Quantity::mm(1.0)), ..Ring::default() };
    let s = scene(&d, &ringed(tiny), Purpose::Screen);
    let base = scene(&d, &Style::default(), Purpose::Screen);
    let (_, r_in, _) = circles(&s);
    let circum = 0.5 * (base.bounds.width().hypot(base.bounds.height()));
    assert!(r_in >= circum - 1e-6, "{r_in} ≥ {circum}");

    // A stencil never has one — a Cut stencil, or a Laser with a Frame and
    // Windows: a closed band would drop its centre as an Island.
    let opts = LayoutOptions {
        mode: Some(GeometryMode::True),
        frame_margin_mm: Some(10.0),
        with_islands: true,
        ..LayoutOptions::default()
    };
    for purpose in [Purpose::CutStencil, Purpose::Laser] {
        let s = layout(&knot(&d), &d, &ringed(Ring::default()), purpose, &opts).unwrap();
        assert!(s.items.iter().all(|i| i.role != Role::Ornament), "{purpose:?}");
    }
    // A plain Laser or Plotter job keeps it (engraved or drawn).
    for purpose in [Purpose::Laser, Purpose::Plotter] {
        let s = scene(&d, &ringed(Ring::default()), purpose);
        assert_eq!(s.items.iter().filter(|i| i.role == Role::Ornament).count(), 1, "{purpose:?}");
    }
}

#[test]
fn every_source_kind_takes_a_ring() {
    for (name, d) in fixtures() {
        let s = scene(&d, &ringed(Ring::default()), Purpose::Screen);
        let n = s.items.iter().filter(|i| i.role == Role::Ornament).count();
        assert_eq!(n, 1, "{name}");
    }
}
