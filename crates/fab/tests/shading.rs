//! S3: engrave shading — hatch and cross-hatch lines clipped to the engrave
//! polygons.
#![cfg(feature = "dxf")]

mod common;

use knotwork_fab::{
    ExportSettings, Format, HatchPattern, LaserSpec, Shading, export, hatch, hatch_frame, hatch_segments, laser_layers,
    shipped_profile,
};
use knotwork_geom::kurbo::{BezPath, PathEl, Point, Rect};
use knotwork_geom::{GeometryMode, Polygon, Polys, Purpose, Role, Tolerances};

/// A 10 × 10 mm square with a 4 × 4 mm hole, plus a triangle.
fn shapes() -> Polys {
    let square = Polygon {
        outer: vec![Point::new(0.0, 0.0), Point::new(10.0, 0.0), Point::new(10.0, 10.0), Point::new(0.0, 10.0)],
        holes: vec![vec![Point::new(3.0, 3.0), Point::new(3.0, 7.0), Point::new(7.0, 7.0), Point::new(7.0, 3.0)]],
    };
    let tri =
        Polygon { outer: vec![Point::new(20.0, 0.0), Point::new(32.0, 1.0), Point::new(24.0, 9.5)], holes: vec![] };
    Polys { polygons: vec![square, tri] }
}

fn on_boundary(p: &Polys, q: Point) -> bool {
    p.polygons.iter().flat_map(|g| g.contours()).any(|c| {
        (0..c.len()).any(|i| {
            let (a, b) = (c[i], c[(i + 1) % c.len()]);
            let ab = b - a;
            let t = ((q - a).dot(ab) / ab.hypot2()).clamp(0.0, 1.0);
            (a + ab * t).distance(q) < 1e-6
        })
    })
}

/// Every segment lies inside the polygons (sampled along it), ends on their
/// boundary, sits on a line `s = k·spacing` of its family, and neighbouring
/// lines are exactly one spacing apart; the total length × spacing is the
/// area.
#[test]
fn hatch_lines_inside_with_the_spacing() {
    let p = shapes();
    for (angle, spacing) in [(0.0, 0.5), (45.0, 0.5), (30.0, 0.3), (90.0, 1.0), (-60.0, 0.25)] {
        let (d, n) = hatch_frame(angle);
        let per_polygon = hatch_segments(&p, spacing, angle).unwrap();
        assert_eq!(per_polygon.len(), 2);
        let mut length = 0.0;
        for segs in &per_polygon {
            let mut offsets: Vec<f64> = Vec::new();
            assert!(!segs.is_empty());
            for &(a, b) in segs {
                assert!(on_boundary(&p, a) && on_boundary(&p, b), "{angle}°: ends on the outline");
                for k in 1..10 {
                    let q = a.lerp(b, k as f64 / 10.0);
                    assert!(p.contains(q), "{angle}°: {q:?} inside");
                }
                assert!(((b - a).normalize().cross(d)).abs() < 1e-9, "parallel to the hatch direction");
                let s = a.to_vec2().dot(n);
                let k = s / spacing;
                assert!((k - k.round()).abs() < 1e-9, "{angle}°: on a line of the family");
                offsets.push(k.round());
                length += a.distance(b);
            }
            offsets.sort_by(f64::total_cmp);
            offsets.dedup();
            assert!(offsets.windows(2).all(|w| w[1] - w[0] == 1.0), "{angle}°: consecutive lines one spacing apart");
        }
        let area = p.area();
        assert!((length * spacing - area).abs() < 0.08 * area, "{angle}°: {length} × {spacing} ≈ {area}");
        // The hole is clear.
        for segs in &per_polygon {
            for &(a, b) in segs {
                let m = a.midpoint(b);
                assert!(!Rect::new(3.0 + 1e-6, 3.0 + 1e-6, 7.0 - 1e-6, 7.0 - 1e-6).contains(m));
            }
        }
    }
}

/// Cross-hatch = both families; alternate lines run in opposite directions;
/// an inset keeps lines off the outline; bad spacings are refused.
#[test]
fn cross_hatch_inset_and_errors() {
    let p = shapes();
    let one = hatch(&p, &Shading { spacing_mm: 0.5, angle_deg: 0.0, ..Shading::default() }).unwrap();
    let cross = hatch(
        &p,
        &Shading { pattern: HatchPattern::CrossHatch, spacing_mm: 0.5, angle_deg: 0.0, ..Shading::default() },
    )
    .unwrap();
    assert_eq!(one.len(), 2);
    assert_eq!(cross.len(), 4, "two families per polygon");
    let segs = hatch_segments(&p, 0.5, 0.0).unwrap();
    let dirs: Vec<f64> = segs[0].iter().map(|(a, b)| (b.x - a.x).signum()).collect();
    assert!(dirs.contains(&1.0) && dirs.contains(&-1.0), "boustrophedon");
    let inset = hatch(&p, &Shading { spacing_mm: 0.5, angle_deg: 0.0, inset_mm: 0.4, ..Shading::default() }).unwrap();
    let shrunk = p.buffer(-0.39);
    for path in &inset {
        for el in path.elements() {
            if let PathEl::MoveTo(q) | PathEl::LineTo(q) = el {
                assert!(shrunk.contains(*q) || on_boundary(&p.buffer(-0.4), *q), "inset: {q:?}");
            }
        }
    }
    for bad in [0.0, -1.0, f64::NAN] {
        assert!(hatch_segments(&p, bad, 0.0).is_err());
    }
    assert!(hatch_segments(&p, 1e-5, 0.0).is_err(), "too many lines");
}

fn open(p: &BezPath) -> bool {
    !p.elements().iter().any(|e| matches!(e, PathEl::ClosePath))
}

/// Through the laser pipeline: the Engrave layer becomes open hatch lines
/// inside the Regions (never on a ribbon), stroked in the engrave colour in
/// the LightBurn SVG; cross-hatch roughly doubles the line length.
#[test]
fn laser_engrave_shading() {
    let s = common::scene(&common::breaks_5x7(), Purpose::Laser, Some(GeometryMode::True));
    let profile = shipped_profile("lightburn").unwrap();
    let base = LaserSpec { engrave_regions: true, ..LaserSpec::default() };
    let shading = Shading { spacing_mm: 0.4, angle_deg: 45.0, ..Shading::default() };
    let hatched = LaserSpec { shading: Some(shading), ..base.clone() };
    let l = laser_layers(&s, &hatched, profile, None).unwrap();
    assert!(!l.engrave.is_empty());
    assert!(l.engrave.iter().all(open), "hatch lines are open");
    let tol = Tolerances::default();
    let ribbons: Vec<Polys> =
        s.items.iter().filter(|i| i.role == Role::RibbonBody).map(|i| Polys::from_path(&i.path, &tol)).collect();
    let fills = laser_layers(&s, &base, profile, None).unwrap();
    let regions: Vec<Polys> = fills.engrave.iter().map(|p| Polys::from_path(p, &tol)).collect();
    let mut length = 0.0;
    for p in &l.engrave {
        let pts: Vec<Point> = p
            .elements()
            .iter()
            .filter_map(|e| match e {
                PathEl::MoveTo(q) | PathEl::LineTo(q) => Some(*q),
                _ => None,
            })
            .collect();
        for w in pts.chunks(2) {
            let m = w[0].midpoint(w[1]);
            length += w[0].distance(w[1]);
            assert!(!ribbons.iter().any(|r| r.contains(m)), "hatch midpoint {m:?} on a ribbon");
            assert!(regions.iter().any(|r| r.contains(m)), "hatch midpoint {m:?} inside a Region");
        }
    }
    let area: f64 = regions.iter().map(Polys::area).sum();
    assert!((length * 0.4 - area).abs() < 0.1 * area, "{length} × 0.4 ≈ {area}");
    let cross = LaserSpec { shading: Some(Shading { pattern: HatchPattern::CrossHatch, ..shading }), ..base.clone() };
    let lc = laser_layers(&s, &cross, profile, None).unwrap();
    let len = |l: &knotwork_fab::Layered| -> f64 {
        l.engrave
            .iter()
            .flat_map(|p| {
                let pts: Vec<Point> = p
                    .elements()
                    .iter()
                    .filter_map(|e| match e {
                        PathEl::MoveTo(q) | PathEl::LineTo(q) => Some(*q),
                        _ => None,
                    })
                    .collect();
                pts.chunks(2).map(|w| w[0].distance(w[1])).collect::<Vec<_>>()
            })
            .sum()
    };
    let ratio = len(&lc) / length;
    assert!((ratio - 2.0).abs() < 0.1, "cross-hatch ≈ twice the lines: {ratio}");

    // SVG: the engrave group is stroked black, unfilled; Cut and Score unchanged.
    let st = ExportSettings { format: Some(Format::Svg), laser: Some(hatched), ..ExportSettings::default() };
    let svg = String::from_utf8(export(&s, Purpose::Laser, profile, None, &st).unwrap().bytes).unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let ink = "http://www.inkscape.org/namespaces/inkscape";
    let g = doc
        .descendants()
        .find(|n| n.has_tag_name("g") && n.attribute((ink, "label")) == Some("C00"))
        .expect("engrave layer C00");
    let paint = |k: &str| {
        g.attribute(k).or_else(|| g.descendants().filter(|n| n.has_tag_name("path")).find_map(|p| p.attribute(k)))
    };
    assert_eq!(paint("stroke"), Some("#000000"));
    assert!(svg.contains("#ff0000") && svg.contains("#0000ff"), "cut and score unchanged");
    assert!(paint("fill").is_none_or(|f| f == "none"));
    // DXF: the lines on ENGRAVE.
    let st = ExportSettings {
        format: Some(Format::Dxf),
        laser: Some(LaserSpec { shading: Some(shading), ..base }),
        ..ExportSettings::default()
    };
    let dxf = String::from_utf8(export(&s, Purpose::Laser, profile, None, &st).unwrap().bytes).unwrap();
    assert!(dxf.contains("\nENGRAVE\n"));
}
