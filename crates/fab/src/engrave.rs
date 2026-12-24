//! Engrave shading: parallel hatch or
//! cross-hatch lines inside the engrave polygons (Regions and/or ribbon
//! bodies), as vector lines a laser engraves in Line mode instead of a
//! raster fill.
//!
//! **Lines.** For a hatch angle θ (degrees, from +x towards +y — clockwise on
//! screen, since the Scene's y points down) the lines run along
//! `d = (cos θ, sin θ)` at the offsets `s = k·spacing` along the normal
//! `n = (−sin θ, cos θ)`, `k` integer: anchored at the Scene origin, so the
//! hatch of every polygon is one global family and neighbouring pieces line
//! up. Each line is clipped to the polygons by an exact scanline: its
//! crossings with every contour edge (half-open in `s`, so a vertex on the
//! line counts once) are sorted along `d` and paired even-odd, which keeps
//! holes clear. Lines alternate direction (boustrophedon) to shorten the
//! laser's travel. A cross-hatch adds the family at θ + 90°. With
//! `inset_mm > 0` the polygons are first shrunk by that much (a 1 µm
//! Boolean buffer) so the lines stay off the cut outline.

use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, Point, Vec2};
use knotwork_geom::{Polygon, Polys};

use crate::Error;

/// Most hatch segments one call may produce (a guard against a tiny spacing).
pub const MAX_HATCH_SEGMENTS: usize = 500_000;

/// One or two families of lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HatchPattern {
    /// Parallel lines at the angle.
    #[default]
    Hatch,
    /// Two families, at the angle and at the angle + 90°.
    CrossHatch,
}

/// Hatch settings (`--shading`, `--hatch-spacing`, `--hatch-angle`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shading {
    /// Hatch or cross-hatch.
    pub pattern: HatchPattern,
    /// Distance between neighbouring lines, mm (default 0.5).
    pub spacing_mm: f64,
    /// Line direction, degrees from +x (default 45).
    pub angle_deg: f64,
    /// Shrink the polygons by this much first, mm (default 0).
    pub inset_mm: f64,
}

impl Default for Shading {
    fn default() -> Self {
        Shading { pattern: HatchPattern::Hatch, spacing_mm: 0.5, angle_deg: 45.0, inset_mm: 0.0 }
    }
}

impl Shading {
    /// The line angles of the pattern, degrees.
    pub fn angles(&self) -> Vec<f64> {
        match self.pattern {
            HatchPattern::Hatch => alloc::vec![self.angle_deg],
            HatchPattern::CrossHatch => alloc::vec![self.angle_deg, self.angle_deg + 90.0],
        }
    }
}

/// The unit direction and normal of a hatch angle.
pub fn hatch_frame(angle_deg: f64) -> (Vec2, Vec2) {
    let a = angle_deg.to_radians();
    let d = Vec2::new(libm::cos(a), libm::sin(a));
    (d, Vec2::new(-d.y, d.x))
}

/// The clipped hatch segments of one polygon at one angle, in line order
/// (alternating direction). `budget` counts down the segments allowed.
fn polygon_lines(
    g: &Polygon,
    spacing: f64,
    d: Vec2,
    n: Vec2,
    budget: &mut usize,
) -> Result<Vec<(Point, Point)>, Error> {
    let contours: Vec<&Vec<Point>> = g.contours().filter(|c| c.len() >= 3).collect();
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for c in &contours {
        for p in c.iter() {
            let s = p.to_vec2().dot(n);
            lo = lo.min(s);
            hi = hi.max(s);
        }
    }
    let mut out = Vec::new();
    if !(lo.is_finite() && hi.is_finite()) {
        return Ok(out);
    }
    // Lines strictly inside: none along an extreme edge or through an
    // extreme vertex.
    let k0 = (libm::floor(lo / spacing) + 1.0) as i64;
    let k1 = (libm::ceil(hi / spacing) - 1.0) as i64;
    if k1.saturating_sub(k0) > MAX_HATCH_SEGMENTS as i64 {
        return Err(Error::InvalidSetting("the hatch would exceed 500,000 lines; widen --hatch-spacing"));
    }
    let mut ts: Vec<f64> = Vec::new();
    for k in k0..=k1 {
        let s = k as f64 * spacing;
        ts.clear();
        for c in &contours {
            let m = c.len();
            for i in 0..m {
                let (p, q) = (c[i], c[(i + 1) % m]);
                let (sp, sq) = (p.to_vec2().dot(n), q.to_vec2().dot(n));
                if (sp > s) != (sq > s) {
                    let at = p + (q - p) * ((s - sp) / (sq - sp));
                    ts.push(at.to_vec2().dot(d));
                }
            }
        }
        ts.sort_by(f64::total_cmp);
        let mut segs: Vec<(Point, Point)> = ts
            .as_chunks::<2>()
            .0
            .iter()
            .filter(|[a, b]| b - a > 1e-6)
            .map(|[a, b]| ((n * s + d * *a).to_point(), (n * s + d * *b).to_point()))
            .collect();
        if k.rem_euclid(2) == 1 {
            segs.reverse();
            for sg in &mut segs {
                *sg = (sg.1, sg.0);
            }
        }
        if segs.len() > *budget {
            return Err(Error::InvalidSetting("the hatch would exceed 500,000 lines; widen --hatch-spacing"));
        }
        *budget -= segs.len();
        out.extend(segs);
    }
    Ok(out)
}

/// The hatch segments of `polys` at `spacing_mm` and `angle_deg`, polygon by
/// polygon, each polygon's lines in order. Errors: [`Error::InvalidSetting`]
/// for a non-positive spacing or more than [`MAX_HATCH_SEGMENTS`] segments.
pub fn hatch_segments(polys: &Polys, spacing_mm: f64, angle_deg: f64) -> Result<Vec<Vec<(Point, Point)>>, Error> {
    if !(spacing_mm.is_finite() && spacing_mm > 0.0) || !angle_deg.is_finite() {
        return Err(Error::InvalidSetting("the hatch spacing must be a positive length and the angle finite"));
    }
    let (d, n) = hatch_frame(angle_deg);
    let mut budget = MAX_HATCH_SEGMENTS;
    polys.polygons.iter().map(|g| polygon_lines(g, spacing_mm, d, n, &mut budget)).collect()
}

/// The shading of `polys` as engrave paths: one path per polygon
/// and line family, each segment a sub-path `M a L b`. Errors as
/// [`hatch_segments`]; an inset larger than a polygon simply removes it.
pub fn hatch(polys: &Polys, shading: &Shading) -> Result<Vec<BezPath>, Error> {
    let inset = shading.inset_mm;
    let shrunk;
    let polys = if inset.is_finite() && inset > 0.0 {
        shrunk = polys.buffer(-inset);
        &shrunk
    } else {
        polys
    };
    let mut out = Vec::new();
    let mut all: Vec<Vec<Vec<(Point, Point)>>> = Vec::new();
    for a in shading.angles() {
        all.push(hatch_segments(polys, shading.spacing_mm, a)?);
    }
    if all.iter().flatten().flatten().count() > MAX_HATCH_SEGMENTS {
        return Err(Error::InvalidSetting("the hatch would exceed 500,000 lines; widen --hatch-spacing"));
    }
    for g in 0..polys.polygons.len() {
        for fam in &all {
            let segs = &fam[g];
            if segs.is_empty() {
                continue;
            }
            let mut p = BezPath::new();
            for (a, b) in segs {
                p.move_to(*a);
                p.line_to(*b);
            }
            out.push(p);
        }
    }
    Ok(out)
}
