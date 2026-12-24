//! Deformation: the warp is applied to Centrelines before the
//! Ribbons, so the Width stays constant in the deformed frame; tangents follow
//! the Jacobian; no deformation (or an identity one) changes nothing.

mod common;
#[path = "common/parity.rs"]
mod parity;

use std::sync::Arc;

use common::*;
use knotwork_core::{BorderPath, BorderSource, Break, Design, GridSource, Pivot};
use knotwork_geom::kurbo::{Point, Rect, Vec2};
use knotwork_geom::{
    Deformation, Envelope, FlowField, GeometryMode, LayoutBuilder, LayoutOptions, Purpose, Role, Scene, Style, Warning,
    Warp, flatten, layout, scene_fingerprint, warp_path,
};

fn scene(d: &Design, style: &Style, mode: GeometryMode) -> Scene {
    let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
    layout(&knot(d), d, style, Purpose::Screen, &opts).unwrap()
}

fn warped(d: Deformation) -> Style {
    Style { deformation: Some(d), ..Style::default() }
}

fn band() -> Design {
    let mut u = GridSource::new(3, 2);
    u.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    Design::border(BorderSource {
        repeats: Some(8),
        ..BorderSource::new(BorderPath::Straight { length_units: 24.0 }, u)
    })
}

fn deformations() -> Vec<(&'static str, Deformation)> {
    vec![
        ("arc", Deformation::Arc { bend_deg: 120.0 }),
        ("arc-down", Deformation::Arc { bend_deg: -90.0 }),
        ("bulge", Deformation::Envelope(Envelope::bulge(0.15))),
        ("arch", Deformation::Envelope(Envelope::arch(0.2))),
        ("taper", Deformation::Envelope(Envelope::taper(0.15))),
        ("wave", Deformation::Flow(FlowField::wave(5.0, 1.0))),
    ]
}

/// Share of Centreline samples (away from this Strand's under-gaps) whose
/// distance to the Strand's own Ribbon edges is half the Width within `tol`.
fn width_kept(s: &Scene, strand: u32, tol: f64) -> f64 {
    let edges: Vec<Vec<Point>> = s
        .items
        .iter()
        .filter(|i| i.role == Role::RibbonEdge && i.prov.strand == Some(strand))
        .map(|i| flatten(&i.path, 0.01))
        .collect();
    let cl = s.items.iter().find(|i| i.role == Role::Centreline && i.prov.strand == Some(strand)).unwrap();
    let o: f64 = s.outline_mm.iter().sum();
    let (mut ok, mut n) = (0, 0);
    for p in flatten(&cl.path, 0.01).into_iter().step_by(7) {
        if s.crossings.iter().any(|c| c.under == strand && (c.at - p).hypot() < 0.5 * s.width_mm + s.gap_mm + o + 0.5) {
            continue;
        }
        let mut d = f64::INFINITY;
        for e in &edges {
            for w in e.windows(2) {
                let ab = w[1] - w[0];
                let t = if ab.hypot2() > 0.0 { ((p - w[0]).dot(ab) / ab.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
                d = d.min((w[0] + ab * t - p).hypot());
            }
        }
        n += 1;
        if (d - 0.5 * s.width_mm).abs() <= tol {
            ok += 1;
        }
    }
    f64::from(ok) / f64::from(n.max(1))
}

#[test]
fn no_or_identity_deformation_changes_nothing() {
    for (name, d) in fixtures() {
        let base = scene(&d, &Style::default(), GeometryMode::True);
        for def in [
            Deformation::Envelope(Envelope::identity()),
            Deformation::Arc { bend_deg: 0.0 },
            Deformation::Flow(FlowField::wave(0.0, 2.0)),
        ] {
            assert!(def.is_identity());
            let s = scene(&d, &warped(def), GeometryMode::True);
            assert_eq!(scene_fingerprint(&s), scene_fingerprint(&base), "{name}");
        }
    }
}

#[test]
fn width_stays_constant_in_the_deformed_frame() {
    for (name, def) in deformations() {
        for d in [band(), plait(5, 4)] {
            for mode in [GeometryMode::True, GeometryMode::Painted] {
                let s = scene(&d, &warped(def.clone()), mode);
                assert!(!s.warnings.iter().any(|w| matches!(w, Warning::WarpFolds { .. })), "{name}");
                for k in 0..s.strands.len() as u32 {
                    let share = width_kept(&s, k, 0.02);
                    // Misses are samples at turn-backs, where the inner side is closer.
                    assert!(share >= 0.85, "{name} {mode:?} strand {k}: {share}");
                }
            }
        }
    }
}

#[test]
fn crossings_and_tangents_follow_the_warp() {
    let d = plait(5, 4);
    let base = scene(&d, &Style::default(), GeometryMode::True);
    for (name, def) in deformations() {
        let s = scene(&d, &warped(def.clone()), GeometryMode::True);
        // The frame the warp is defined on: the cell centres' box inflated by half a cell.
        let frame = Rect::new(5.0, 5.0, 45.0, 35.0).inflate(5.0, 5.0);
        let w = def.warp(frame);
        for (a, b) in base.crossings.iter().zip(&s.crossings) {
            assert!((w.map(a.at) - b.at).hypot() < 1e-6, "{name}: {:?} vs {:?}", w.map(a.at), b.at);
            let t = w.map_vec(a.at, a.over_tangent);
            let t = t / t.hypot();
            assert!((t - b.over_tangent).hypot() < 1e-6, "{name}");
        }
        // Jacobian matches central differences.
        for p in [Point::new(3.0, 4.0), Point::new(25.0, 20.0), Point::new(44.0, 33.0)] {
            let [jx, jy] = w.jacobian(p);
            let h = 1e-5;
            let nx = (w.map(p + Vec2::new(h, 0.0)) - w.map(p - Vec2::new(h, 0.0))) / (2.0 * h);
            let ny = (w.map(p + Vec2::new(0.0, h)) - w.map(p - Vec2::new(0.0, h))) / (2.0 * h);
            assert!((jx - nx).hypot() < 1e-5 && (jy - ny).hypot() < 1e-5, "{name}");
        }
    }
}

struct Rotate(f64);

impl Warp for Rotate {
    fn map(&self, p: Point) -> Point {
        let (s, c) = self.0.sin_cos();
        Point::new(c * p.x - s * p.y, s * p.x + c * p.y)
    }
}

#[test]
fn custom_warps_plug_in() {
    let d = plait(3, 3);
    let k = knot(&d);
    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..LayoutOptions::default() };
    let base = layout(&k, &d, &Style::default(), Purpose::Screen, &opts).unwrap();
    let rot = Rotate(0.5);
    let b =
        LayoutBuilder::new(&k, &d, &Style::default(), Purpose::Screen, &opts).unwrap().with_warp(Arc::new(Rotate(0.5)));
    let s = b.finish().unwrap();
    for (a, b) in base.crossings.iter().zip(&s.crossings) {
        assert!((rot.map(a.at) - b.at).hypot() < 1e-6);
    }
    for (a, b) in base.strands.iter().zip(&s.strands) {
        assert!((a.length_mm - b.length_mm).abs() < 0.01 * a.length_mm, "{} vs {}", a.length_mm, b.length_mm);
    }
    // warp_path maps an outline the same way.
    let mut sq = knotwork_geom::kurbo::BezPath::new();
    sq.move_to((0.0, 0.0));
    sq.line_to((10.0, 0.0));
    sq.line_to((10.0, 10.0));
    sq.close_path();
    let out = warp_path(&sq, &rot);
    for p in flatten(&out, 0.01) {
        assert!((p.to_vec2().hypot() - 0.0).abs() < 15.0);
    }
    assert!((flatten(&out, 0.01)[0] - rot.map(Point::ZERO)).hypot() < 1e-9);
}

#[test]
fn folding_deformations_warn() {
    let mut e = Envelope::identity();
    e.corners.swap(0, 1);
    let s = scene(&plait(3, 3), &warped(Deformation::Envelope(e)), GeometryMode::True);
    assert!(s.warnings.iter().any(|w| matches!(w, Warning::WarpFolds { probes } if *probes > 0)));
}

#[test]
fn deformation_is_deterministic_and_incremental() {
    let d = band();
    let style = warped(Deformation::Arc { bend_deg: 90.0 });
    let k = knot(&d);
    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..LayoutOptions::default() };
    let one = layout(&k, &d, &style, Purpose::Screen, &opts).unwrap();
    let mut b = LayoutBuilder::new(&k, &d, &style, Purpose::Screen, &opts).unwrap();
    while !b.step(5).is_finished() {}
    assert_eq!(one, b.finish().unwrap());
}

/// Painted and True agree on a warped band as on a straight one.
#[test]
fn warped_parity() {
    let p = parity::parity_with(&band(), &warped(Deformation::Arc { bend_deg: 120.0 }), 300.0, false);
    eprintln!("arc-warped band: {:.3} % identical", p.percent);
    assert!(p.percent >= 99.4, "{:.3}", p.percent);
}
