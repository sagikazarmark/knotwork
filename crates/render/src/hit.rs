//! Hit testing on a DisplayList.

use knotwork_geom::kurbo::{BezPath, ParamCurveNearest, Point, Shape};

use crate::types::{DisplayList, HitRegion, HitShape, HitTarget};

fn dist_to_path(path: &BezPath, at: Point) -> f64 {
    libm::sqrt(path.segments().map(|s| s.nearest(at, 1e-4).distance_sq).fold(f64::INFINITY, f64::min))
}

fn hits(h: &HitRegion, at: Point, tol: f64) -> bool {
    match &h.shape {
        HitShape::Stroke { half_width, path } => dist_to_path(path, at) <= half_width + tol,
        HitShape::Disc { centre, r } => (at - *centre).hypot() <= r + tol,
        HitShape::Polygon { path } => path.winding(at) != 0 || (tol > 0.0 && dist_to_path(path, at) <= tol),
    }
}

/// The topmost hit target at `at` (list coordinates, mm) within `tol_mm`:
/// undrawn overlay targets (Pivots in the Construction sheet) first, then
/// items from the top of the draw order down. Strands hit within `w/2 + tol`.
pub fn hit_test(list: &DisplayList, at: Point, tol_mm: f64) -> Option<HitTarget> {
    let tol = if tol_mm.is_finite() { tol_mm.max(0.0) } else { 0.0 };
    if let Some(h) = list.hits.iter().find(|h| hits(h, at, tol)) {
        return Some(h.target);
    }
    list.items.iter().rev().find_map(|it| {
        let h = it.hit.as_ref()?;
        let pad = match &h.shape {
            HitShape::Stroke { half_width, .. } => half_width + tol,
            _ => tol,
        };
        if !it.bbox.inflate(pad, pad).contains(at) {
            return None;
        }
        hits(h, at, tol).then_some(h.target)
    })
}
