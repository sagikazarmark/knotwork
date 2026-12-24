//! Variable width: per-Strand profiles, global taper and swell are
//! honoured by the Ribbon edges, the halos and the True trims; a constant
//! variation is the identity.

mod common;

use common::*;
use knotwork_core::{Border, BorderPath, BorderSource, Design, GridSource, Pivot, Side, SideSet, TerminationKind};
use knotwork_geom::kurbo::Point;
use knotwork_geom::{
    Ease, EndKind, GeometryMode, LayoutBuilder, LayoutOptions, Purpose, Role, Scene, Style, Swell, Taper,
    VariableWidth, WidthProfile, WidthStop, flatten, layout, scene_fingerprint,
};

fn scene(d: &Design, style: &Style, mode: GeometryMode) -> Scene {
    let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
    layout(&knot(d), d, style, Purpose::Screen, &opts).unwrap()
}

fn with(v: VariableWidth) -> Style {
    Style { variable_width: v, ..Style::default() }
}

fn profile(stops: &[(f64, f64)]) -> WidthProfile {
    WidthProfile { stops: stops.iter().map(|&(t, factor)| WidthStop { t, factor }).collect(), ease: Ease::Smooth }
}

fn pointed_border() -> Design {
    let mut u = GridSource::new(3, 2);
    u.breaks.insert(Pivot::new(3, 2), knotwork_core::Break::Horizontal);
    Design::border(BorderSource {
        terminations: (Some(TerminationKind::Point), Some(TerminationKind::Point)),
        ..BorderSource::new(BorderPath::Straight { length_units: 18.0 }, u)
    })
}

/// Distance from `p` to the nearest point of the polylines.
fn dist(p: Point, lines: &[Vec<Point>]) -> f64 {
    let mut best = f64::INFINITY;
    for l in lines {
        for w in l.windows(2) {
            let (a, b) = (w[0], w[1]);
            let ab = b - a;
            let t = if ab.hypot2() > 0.0 { ((p - a).dot(ab) / ab.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
            best = best.min((a + ab * t - p).hypot());
        }
    }
    best
}

/// Samples a Strand's Centreline every `step` mm and compares the distance to
/// its own Ribbon edges with half the track's Width. Returns the share of
/// samples within `tol`, away from Crossings (where True mode cuts the
/// under edges); samples at turn-backs, where the inner side is closer, miss.
fn width_honoured(s: &Scene, strand: u32, step: f64, tol: f64) -> f64 {
    let info = &s.strands[strand as usize];
    let track = info.width.as_ref().expect("variable width");
    let cl = s.items.iter().find(|i| i.role == Role::Centreline && i.prov.strand == Some(strand)).unwrap();
    let edges: Vec<Vec<Point>> = s
        .items
        .iter()
        .filter(|i| i.role == Role::RibbonEdge && i.prov.strand == Some(strand))
        .map(|i| flatten(&i.path, 0.01))
        .collect();
    let pts = flatten(&cl.path, 0.005);
    let (mut acc, mut next, mut ok, mut n) = (0.0, 0.0, 0, 0);
    for w in pts.windows(2) {
        let l = (w[1] - w[0]).hypot();
        while next <= acc + l {
            let p = w[0].lerp(w[1], (next - acc) / l.max(1e-12));
            let o: f64 = s.outline_mm.iter().sum();
            let near = s
                .crossings
                .iter()
                .any(|c| c.under == strand && (c.at - p).hypot() < 0.5 * c.over_width_mm + s.gap_mm + o + 0.5);
            if !near {
                let d = dist(p, &edges);
                n += 1;
                if (d - 0.5 * track.at(next)).abs() <= tol {
                    ok += 1;
                }
            }
            next += step;
        }
        acc += l;
    }
    f64::from(ok) / f64::from(n.max(1))
}

#[test]
fn constant_variation_is_the_identity() {
    for (name, d) in fixtures() {
        for mode in [GeometryMode::Painted, GeometryMode::True] {
            let base = scene(&d, &Style::default(), mode);
            for v in [
                VariableWidth::default(),
                VariableWidth { taper: Some(Taper { tip: 1.0, ..Taper::default() }), ..VariableWidth::default() },
                VariableWidth { swell: Some(Swell { amount: 0.0 }), ..VariableWidth::default() },
                VariableWidth {
                    strands: [("1:0000000000000000".to_string(), profile(&[(0.0, 1.0)]))].into_iter().collect(),
                    ..VariableWidth::default()
                },
            ] {
                let s = scene(&d, &with(v), mode);
                assert_eq!(scene_fingerprint(&s), scene_fingerprint(&base), "{name}");
                assert!(s.strands.iter().all(|i| i.width.is_none()), "{name}");
                assert_eq!(s.crossings, base.crossings, "{name}");
            }
        }
    }
}

#[test]
fn strand_profile_is_honoured_by_the_ribbon_edges() {
    let d = plait(3, 2);
    let k = knot(&d);
    let fp = k.strands()[0].fingerprint.to_string();
    let prof = profile(&[(0.0, 0.5), (0.5, 1.4), (1.0, 0.5)]);
    let v = VariableWidth { strands: [(fp, prof.clone())].into_iter().collect(), ..VariableWidth::default() };
    for mode in [GeometryMode::True, GeometryMode::Painted] {
        let s = scene(&d, &with(v.clone()), mode);
        let t = s.strands[0].width.as_ref().unwrap();
        assert!(t.closed);
        for k in 0..=40 {
            let x = t.length_mm * f64::from(k) / 40.0;
            let want = s.width_mm * prof.factor(x / t.length_mm);
            assert!((t.at(x) - want).abs() < 0.02, "{x}: {} vs {want}", t.at(x));
        }
        assert!((t.min_mm() - 0.5 * s.width_mm).abs() < 1e-6);
        assert!((t.max_mm() - 1.4 * s.width_mm).abs() < 0.01);
        let share = width_honoured(&s, 0, 0.25, 0.03);
        eprintln!("{mode:?}: {:.1} % of samples at the local half-width", 100.0 * share);
        assert!(share >= 0.95, "{share}");
        // Halos are sized by the over Pass's local Width.
        for c in &s.crossings {
            assert!(c.over_width_mm >= t.min_mm() - 1e-9 && c.over_width_mm <= t.max_mm() + 1e-9);
        }
    }
}

#[test]
fn taper_narrows_point_ends_only() {
    let d = pointed_border();
    let v = VariableWidth { taper: Some(Taper { tip: 0.2, ..Taper::default() }), ..VariableWidth::default() };
    let s = scene(&d, &with(v), GeometryMode::True);
    let w = s.width_mm;
    let mut tapered = 0;
    for e in &s.ends {
        let t = s.strands[e.strand as usize].width.as_ref();
        if e.kind == EndKind::Point {
            let t = t.expect("a Point end tapers");
            let at = if e.at_end { t.length_mm } else { 0.0 };
            assert!((t.at(at) - 0.2 * w).abs() < 1e-6, "{}", t.at(at));
            assert!((e.width_mm - 0.2 * w).abs() < 1e-6);
            // Two cells (20 mm) in, the Width is back.
            let mid = if e.at_end { t.length_mm - 20.5 } else { 20.5 };
            assert!((t.at(mid) - w).abs() < 1e-6);
            tapered += 1;
        }
    }
    assert!(tapered >= 2);
    let long = s.strands.iter().filter(|i| i.width.is_some()).max_by(|a, b| a.length_mm.total_cmp(&b.length_mm));
    let share = width_honoured(&s, long.unwrap().index, 0.25, 0.03);
    assert!(share >= 0.9, "{share}");
    // Run-offs keep the Width unless asked.
    let mut g = GridSource::new(4, 3);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let open = Design::grid(g);
    let v = VariableWidth { taper: Some(Taper::default()), ..VariableWidth::default() };
    let s = scene(&open, &with(v), GeometryMode::True);
    assert!(s.strands.iter().all(|i| i.width.is_none()));
    let v = VariableWidth { taper: Some(Taper { run_offs: true, ..Taper::default() }), ..VariableWidth::default() };
    let s = scene(&open, &with(v), GeometryMode::True);
    assert!(s.strands.iter().any(|i| i.width.is_some()));
}

#[test]
fn swell_peaks_at_crossings() {
    let d = plait(4, 3);
    for amount in [0.3, -0.4] {
        let v = VariableWidth { swell: Some(Swell { amount }), ..VariableWidth::default() };
        let s = scene(&d, &with(v), GeometryMode::True);
        let w = s.width_mm;
        for c in &s.crossings {
            assert!((c.over_width_mm - w * (1.0 + amount)).abs() < 0.02 * w, "{} vs {}", c.over_width_mm, w);
        }
        let t = s.strands[0].width.as_ref().unwrap();
        assert!((t.max_mm() - w * (1.0f64 + amount).max(1.0)).abs() < 0.02 * w);
        assert!((t.min_mm() - w * (1.0f64 + amount).min(1.0)).abs() < 0.02 * w);
        assert!(width_honoured(&s, 0, 0.25, 0.03) >= 0.9);
    }
}

#[test]
fn variable_width_is_deterministic_and_incremental() {
    let d = pointed_border();
    let v =
        VariableWidth { taper: Some(Taper::default()), swell: Some(Swell { amount: 0.2 }), ..VariableWidth::default() };
    let style = with(v);
    for mode in [GeometryMode::Painted, GeometryMode::True] {
        let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
        let k = knot(&d);
        let one = layout(&k, &d, &style, Purpose::Screen, &opts).unwrap();
        let mut b = LayoutBuilder::new(&k, &d, &style, Purpose::Screen, &opts).unwrap();
        while !b.step(7).is_finished() {}
        let inc = b.finish().unwrap();
        assert_eq!(one, inc);
        assert_eq!(
            scene_fingerprint(&one),
            scene_fingerprint(&layout(&k, &d, &style, Purpose::Screen, &opts).unwrap())
        );
    }
}

/// A True-mode cut stencil of a tapered Design still yields closed bodies and
/// a material map.
#[test]
fn tapered_stencil_builds() {
    let d = pointed_border();
    let v = VariableWidth { taper: Some(Taper { tip: 0.4, ..Taper::default() }), ..VariableWidth::default() };
    let opts = LayoutOptions { frame_margin_mm: Some(10.0), with_islands: true, ..LayoutOptions::default() };
    let s = layout(&knot(&d), &d, &with(v), Purpose::CutStencil, &opts).unwrap();
    assert!(s.items.iter().any(|i| i.role == Role::Window));
    assert!(!s.bridges.is_empty());
}
