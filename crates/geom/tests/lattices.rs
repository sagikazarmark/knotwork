//! S2 for Polar and lattice Sources: every one lays
//! out; Scene indices match the Knot; Polar crossings sit on circles; crossing
//! angles follow the lattice's corners; a wrapped Source is drawn as its unrolled
//! strip with seam Crossings on both sides; Painted and True agree.

mod common;
#[path = "common/parity.rs"]
mod parity;

use knotwork_core::{Axis, Break, Design, Half, LatticeSource, Pivot, PolarSource, Wrap};
use knotwork_geom::kurbo::Point;
use knotwork_geom::{LayoutOptions, Purpose, Role, Scene, Style, Warning, layout};

fn designs() -> Vec<(&'static str, Design)> {
    let mut cyl = LatticeSource::wrapped(8, 2, Wrap::Cylinder { axis: Axis::Y });
    cyl.breaks.insert(Pivot::new(0, 3), Break::Horizontal);
    let mut broken = PolarSource::annulus(12, Half::int(2));
    broken.breaks.insert(Pivot::new(1, 2), Break::Vertical);
    vec![
        ("annulus-1x3", Design::polar(PolarSource::annulus(3, Half::int(1)))),
        ("annulus-1.5x3", Design::polar(PolarSource::annulus(3, Half(3)))),
        ("annulus-2.5x12", Design::polar(PolarSource::annulus(12, Half(5)))),
        ("annulus-2x12-break", Design::polar(broken)),
        ("disc-3x8", Design::polar(PolarSource::disc(8, 3))),
        ("rosette-3x12-k4", Design::polar(PolarSource::rosette(12, 3, 4))),
        ("triangle-4", Design::lattice(LatticeSource::triangle(4))),
        ("hex-2", Design::lattice(LatticeSource::hexagon(2))),
        ("tilted-4x4", Design::lattice(LatticeSource::tilted(4, 4))),
        ("torus-4x4", Design::lattice(LatticeSource::wrapped(4, 4, Wrap::Torus))),
        ("torus-3x5", Design::lattice(LatticeSource::wrapped(3, 5, Wrap::Torus))),
        ("cylinder-8x2", Design::lattice(cyl)),
    ]
}

fn scene(d: &Design) -> Scene {
    let k = d.weave().unwrap();
    layout(&k, d, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap()
}

#[test]
fn every_new_source_lays_out_with_knot_indices() {
    for (name, d) in designs() {
        let k = d.weave().unwrap();
        let s = scene(&d);
        let (ns, nc) = (k.strands().len(), k.crossings().len());
        assert_eq!(s.summary.strands, ns, "{name}");
        assert_eq!(s.summary.crossings, nc, "{name}");
        assert_eq!(s.strands.len(), ns, "{name}: one StrandInfo per Strand");
        for (i, info) in s.strands.iter().enumerate() {
            assert_eq!(info.index as usize, i, "{name}");
            assert_eq!(info.fingerprint, k.strands()[i].fingerprint, "{name}");
            assert!(info.length_mm > 0.0, "{name}");
        }
        assert!(s.crossings.len() >= nc, "{name}");
        for (i, c) in s.crossings.iter().enumerate() {
            if i < nc {
                assert_eq!(c.index as usize, i, "{name}: Crossing positions are CrossingIds");
            }
            assert!((c.index as usize) < nc, "{name}");
            let kc = k.crossing(knotwork_core::CrossingId(c.index));
            assert_eq!((c.over, c.under), (kc.over.strand.0, kc.under.strand.0), "{name}: over/under strands");
        }
        let mut centrelines = vec![0; ns];
        for it in &s.items {
            if let Some(st) = it.prov.strand {
                assert!((st as usize) < ns, "{name}");
                if it.role == Role::Centreline {
                    centrelines[st as usize] += 1;
                }
            }
            if let Some(c) = it.prov.crossing {
                assert!((c as usize) < s.crossings.len(), "{name}");
            }
        }
        assert!(centrelines.iter().all(|n| *n == 1), "{name}: one Centreline item per Strand");
        assert!(s.construction.is_none() || name.starts_with("torus") || name.starts_with("cylinder"), "{name}");
    }
}

#[test]
fn polar_crossings_sit_on_rings() {
    // Annulus 1 × 3: the three crossings on one circle, 120° apart.
    let s = scene(&Design::polar(PolarSource::annulus(3, Half::int(1))));
    let c = s.crossings.iter().fold(Point::ZERO, |a, x| a + x.at.to_vec2() / 3.0);
    let r: Vec<f64> = s.crossings.iter().map(|x| (x.at - c).hypot()).collect();
    assert!(r.iter().all(|x| (x - r[0]).abs() < 1e-6), "{r:?}");
    // Annulus 2 × 12: crossings lie on three radii (two ring centres, one boundary).
    let s = scene(&Design::polar(PolarSource::annulus(12, Half::int(2))));
    let mut radii: Vec<i64> = s.crossings.iter().map(|x| (x.at.to_vec2().hypot() * 1e3).round() as i64).collect();
    radii.sort();
    radii.dedup();
    assert_eq!(radii.len(), 3, "{radii:?}");
}

#[test]
fn crossing_angles_follow_the_lattice() {
    let angle = |d: &Design| {
        let s = scene(d);
        let n = s.crossings.len() as f64;
        s.crossings.iter().map(|c| c.angle_deg).sum::<f64>() / n
    };
    // Strands cross at 2θ: 90° on square cells, 120° (reported 60°) on triangles
    // (θ = 60°) and on the honeycomb (θ = 30°).
    assert!((angle(&common::plait(3, 3)) - 90.0).abs() < 1e-6);
    assert!((angle(&Design::lattice(LatticeSource::tilted(3, 3))) - 90.0).abs() < 1e-6);
    let tri = scene(&Design::lattice(LatticeSource::triangle(4)));
    assert!(tri.crossings.iter().all(|c| (c.angle_deg - 60.0).abs() < 1e-6));
    let hex = scene(&Design::lattice(LatticeSource::hexagon(1)));
    assert!(hex.crossings.iter().all(|c| (c.angle_deg - 60.0).abs() < 1e-6));
}

#[test]
fn wrapped_sources_draw_seam_crossings_twice() {
    // A 4 × 4 torus has 4 + 4 seam edges, each drawn on both sides of the strip.
    let d = Design::lattice(LatticeSource::wrapped(4, 4, Wrap::Torus));
    let s = scene(&d);
    assert_eq!(s.crossings.len(), 32 + 8);
    assert!(s.strands.iter().all(|i| !i.closed), "every torus Strand crosses a seam: drawn open there");
    assert!(s.summary.source_label.contains("torus"));
    // The unrolled strip is a 4 × 4 panel plus run-offs.
    assert!(s.bounds.width() < 60.0 && s.bounds.height() < 60.0, "{:?}", s.bounds);
    // Its Construction sheet is the Grid's, with the seam Pivots added.
    let c = s.construction.as_ref().unwrap();
    assert_eq!(c.pivots.len(), 2 * 4 * 4);
}

#[test]
fn polar_ring_ratio_warns() {
    let wide = scene(&Design::polar(PolarSource::annulus(24, Half::int(8))));
    assert!(wide.warnings.iter().any(|w| matches!(w, Warning::RingRatio { ratio } if *ratio > 2.0)));
    let narrow = scene(&Design::polar(PolarSource::annulus(12, Half::int(2))));
    assert!(!narrow.warnings.iter().any(|w| matches!(w, Warning::RingRatio { .. })));
}

/// 300 dpi like `parity.rs`; floors a little under the current figures. What differs is
/// anti-aliasing at gap ends, as on Grids.
#[test]
fn painted_and_true_rasterise_alike_on_new_sources() {
    for (name, floor) in [
        ("annulus-1x3", 99.8),
        ("annulus-2.5x12", 99.5),
        ("triangle-4", 99.7),
        // Gap ends in three directions: more anti-aliased cut ends per area.
        ("hex-2", 99.4),
        ("torus-4x4", 99.5),
    ] {
        let d = designs().into_iter().find(|(n, _)| *n == name).unwrap().1;
        let p = parity::parity(&d, 300.0, false);
        eprintln!("{name}: {:.3} % identical", p.percent);
        assert!(p.percent >= floor, "{name}: {:.3} % < {floor} %", p.percent);
    }
}
