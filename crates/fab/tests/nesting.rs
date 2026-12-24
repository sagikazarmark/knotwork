//! S3: sheet layout / nesting.

use knotwork_fab::{
    Layered, Nest, NestPart, NestSpec, NestStrategy, layered_extent, nest, nest_layered, placement_affine,
};
use knotwork_geom::kurbo::{BezPath, Point, Rect, Shape};

const STRATEGIES: [NestStrategy; 2] = [NestStrategy::Shelf, NestStrategy::BottomLeft];

/// A deterministic mix of part sizes.
fn mix() -> Vec<NestPart> {
    let mut v = Vec::new();
    let mut x: u64 = 7;
    for _ in 0..40 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let w = 20.0 + (x >> 33) as f64 % 90.0;
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let h = 15.0 + (x >> 33) as f64 % 60.0;
        v.push(NestPart::rect(w, h));
    }
    v
}

fn check_valid(parts: &[NestPart], n: &Nest, spec: &NestSpec) {
    let (w, h, m, sp) = (spec.sheet_w_mm, spec.sheet_h_mm, spec.margin_mm, spec.spacing_mm);
    for p in &n.placements {
        let r = p.rect();
        assert!(r.x0 >= m - 1e-9 && r.y0 >= m - 1e-9, "{r:?} inside the margin");
        assert!(r.x1 <= w - m + 1e-9 && r.y1 <= h - m + 1e-9, "{r:?} within the sheet");
        let part = parts[p.part];
        let (ew, eh) = if p.rotated { (part.h_mm, part.w_mm) } else { (part.w_mm, part.h_mm) };
        assert_eq!((p.w_mm, p.h_mm), (ew, eh));
    }
    for (i, a) in n.placements.iter().enumerate() {
        for b in &n.placements[i + 1..] {
            if a.sheet != b.sheet {
                continue;
            }
            let (ra, rb) = (a.rect(), b.rect());
            let apart_x = ra.x1 + sp <= rb.x0 + 1e-9 || rb.x1 + sp <= ra.x0 + 1e-9;
            let apart_y = ra.y1 + sp <= rb.y0 + 1e-9 || rb.y1 + sp <= ra.y0 + 1e-9;
            assert!(
                apart_x || apart_y,
                "parts {} and {} overlap or are closer than {sp}: {ra:?} {rb:?}",
                a.part,
                b.part
            );
        }
    }
    let mut seen: Vec<usize> = n.placements.iter().map(|p| p.part).chain(n.unplaced.iter().copied()).collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..parts.len()).collect::<Vec<_>>(), "every part placed or listed unplaced, once");
}

/// No overlaps, every part within the sheet's margin, spacing kept, every
/// part accounted for — on a Glowforge-sized and a CO₂-bed-sized sheet.
#[test]
fn no_overlaps_within_sheet() {
    let parts = mix();
    for strategy in STRATEGIES {
        for (w, h) in [(495.0, 279.0), (600.0, 400.0), (200.0, 150.0)] {
            for rotate in [true, false] {
                let spec = NestSpec { strategy, rotate, ..NestSpec::sheet(w, h) };
                let n = nest(&parts, &spec).unwrap();
                check_valid(&parts, &n, &spec);
                assert!(n.unplaced.is_empty(), "{strategy:?} {w}×{h}: all fit on some sheet");
                assert_eq!(n.utilisation.len() as u32, n.sheets);
                assert!(n.utilisation.iter().all(|u| *u > 0.0 && *u <= 1.0));
                if !rotate {
                    assert!(n.placements.iter().all(|p| !p.rotated));
                }
            }
        }
    }
}

/// Copies fill sheets in order: 10 × (100 × 100) on 220 × 220 (margin 5,
/// spacing 2) is four to a sheet → three sheets, utilisation 4·10⁴/220².
#[test]
fn copies_overflow_to_new_sheets() {
    let parts = vec![NestPart::rect(100.0, 100.0); 10];
    for strategy in STRATEGIES {
        let spec = NestSpec { strategy, ..NestSpec::sheet(212.0, 212.0) };
        let n = nest(&parts, &spec).unwrap();
        check_valid(&parts, &n, &spec);
        assert_eq!(n.sheets, 3, "{strategy:?}");
        assert_eq!(n.on_sheet(0).count(), 4);
        assert_eq!(n.on_sheet(2).count(), 2);
        assert!((n.utilisation[0] - 4e4 / (212.0 * 212.0)).abs() < 1e-12);
        // One mm less and only one fits per sheet across.
        let tight = NestSpec { strategy, ..NestSpec::sheet(211.0, 211.0) };
        assert_eq!(nest(&parts, &tight).unwrap().sheets, 10);
    }
}

/// A part that only fits turned is turned; one that fits neither way is
/// unplaced; `max_sheets` leaves the rest unplaced.
#[test]
fn rotation_and_unplaced() {
    for strategy in STRATEGIES {
        let spec = NestSpec { strategy, ..NestSpec::sheet(150.0, 350.0) };
        let n = nest(&[NestPart::rect(300.0, 100.0), NestPart::rect(400.0, 400.0)], &spec).unwrap();
        assert_eq!(n.placements.len(), 1);
        assert!(n.placements[0].rotated);
        assert_eq!(n.unplaced, vec![1]);
        let no = NestSpec { rotate: false, ..spec.clone() };
        assert_eq!(nest(&[NestPart::rect(300.0, 100.0)], &no).unwrap().unplaced, vec![0]);
        let capped = NestSpec { max_sheets: 1, ..NestSpec::sheet(120.0, 120.0) };
        let n = nest(&[NestPart::rect(100.0, 100.0); 3], &capped).unwrap();
        assert_eq!((n.sheets, n.placements.len(), n.unplaced.len()), (1, 1, 2));
    }
    assert!(nest(&[], &NestSpec::sheet(10.0, 10.0)).is_err(), "margin leaves no room");
    assert!(nest(&[NestPart::rect(f64::NAN, 1.0)], &NestSpec::sheet(100.0, 100.0)).is_err());
}

/// Same input → same placements; bottom-left packs at least as densely as
/// shelves on the mix (fewer or equal sheets).
#[test]
fn deterministic_and_dense() {
    let parts = mix();
    for strategy in STRATEGIES {
        let spec = NestSpec { strategy, ..NestSpec::sheet(300.0, 200.0) };
        assert_eq!(nest(&parts, &spec).unwrap(), nest(&parts, &spec).unwrap());
    }
    let shelf = nest(&parts, &NestSpec { strategy: NestStrategy::Shelf, ..NestSpec::sheet(300.0, 200.0) }).unwrap();
    let bl = nest(&parts, &NestSpec { strategy: NestStrategy::BottomLeft, ..NestSpec::sheet(300.0, 200.0) }).unwrap();
    assert!(bl.sheets <= shelf.sheets, "bottom-left {} vs shelf {}", bl.sheets, shelf.sheets);
}

fn rect_path(r: Rect) -> BezPath {
    r.to_path(0.1)
}

/// `nest_layered` moves each part's paths into its placement (turned when
/// rotated), the kerf allowance split on both sides; the sheet is the bounds.
#[test]
fn nest_layered_moves_geometry() {
    let part = Layered { cut: vec![rect_path(Rect::new(10.0, 20.0, 110.0, 50.0))], ..Layered::default() }.with_bounds();
    let mut tri = BezPath::new();
    tri.move_to((10.0, 20.0));
    tri.line_to((110.0, 20.0));
    tri.line_to((10.0, 50.0));
    tri.close_path();
    let marked = Layered { score: vec![tri], ..part.clone() };
    let kerf = 0.2;
    let parts = [NestPart::of_layered(&part, kerf), NestPart::of_layered(&marked, kerf)];
    let spec = NestSpec::sheet(120.0, 250.0);
    let n = nest(&parts, &spec).unwrap();
    let laid = nest_layered(&[&part, &marked], &n, 0, &spec, kerf);
    assert_eq!(laid.bounds, Rect::new(0.0, 0.0, 120.0, 250.0));
    assert_eq!(laid.cut.len(), 2);
    for (p, path) in n.placements.iter().zip(&laid.cut) {
        let b = path.bounding_box();
        let r = p.rect().inset(-0.1);
        assert!((b.x0 - r.x0).abs() < 1e-9 && (b.y0 - r.y0).abs() < 1e-9, "{b:?} vs {r:?}");
        assert!((b.width() - r.width()).abs() < 1e-9 && (b.height() - r.height()).abs() < 1e-9);
    }
    // A 90° turn keeps shapes: the triangle's right angle stays a right angle.
    let p = n.placements[1];
    let a = placement_affine(marked.bounds, &p);
    let (q0, q1, q2) = (a * Point::new(10.0, 20.0), a * Point::new(110.0, 20.0), a * Point::new(10.0, 50.0));
    assert!(((q1 - q0).dot(q2 - q0)).abs() < 1e-9);
    assert!(((q1 - q0).hypot() - 100.0).abs() < 1e-9);
    assert!(layered_extent(&laid).is_some_and(|e| e.x1 <= 120.0 && e.y1 <= 250.0));
}
