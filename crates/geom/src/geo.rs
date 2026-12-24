//! Small vector helpers (all `no_std`: transcendental functions go through `libm`).
//!
//! Conventions: Scene coordinates are mm with +y down. "Visual" rotations and
//! angles are counter-clockwise *as seen on screen*; "raw" ones are the plain
//! mathematical rotations of the stored coordinates (clockwise on screen).

use alloc::vec::Vec;

use kurbo::{Point, Vec2};

/// Length of a vector.
pub(crate) fn hyp(v: Vec2) -> f64 {
    libm::hypot(v.x, v.y)
}

/// Unit vector (zero for the zero vector).
pub(crate) fn unit(v: Vec2) -> Vec2 {
    let l = hyp(v);
    if l > 1e-300 { v / l } else { Vec2::ZERO }
}

/// The visual left normal of a direction: east (1, 0) → north (0, −1).
pub(crate) fn left(t: Vec2) -> Vec2 {
    Vec2::new(t.y, -t.x)
}

/// The point of segment `ab` nearest `p` and the distance to it (`a` for a
/// zero-length segment).
pub(crate) fn project_to_segment(p: Point, a: Point, b: Point) -> (f64, Point) {
    let ab = b - a;
    let l2 = ab.hypot2();
    let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = a + ab * t;
    (hyp(p - q), q)
}

/// Distance from `p` to segment `ab` — the one measure render and fab share,
/// through `libm` so it is the same on every target.
pub fn dist_to_segment(p: Point, a: Point, b: Point) -> f64 {
    project_to_segment(p, a, b).0
}

/// Rotates `v` visually counter-clockwise by `b` radians.
pub(crate) fn rot_vis(v: Vec2, b: f64) -> Vec2 {
    let (s, c) = (libm::sin(b), libm::cos(b));
    Vec2::new(v.x * c + v.y * s, -v.x * s + v.y * c)
}

/// Visual angle of a vector (counter-clockwise on screen from east).
pub(crate) fn ang_vis(v: Vec2) -> f64 {
    libm::atan2(-v.y, v.x)
}

/// `a mod 2π` in `[0, 2π)`.
pub(crate) fn wrap_tau(a: f64) -> f64 {
    let tau = core::f64::consts::TAU;
    let mut r = a % tau;
    if r < 0.0 {
        r += tau;
    }
    r
}

/// Intersects the forward ray `p0 + s·d0` with the backward ray `p1 − u·d1`;
/// returns the point and `(s, u)` when both are positive.
pub(crate) fn meet(p0: Point, d0: Vec2, p1: Point, d1: Vec2) -> Option<(Point, f64, f64)> {
    let det = d0.cross(d1);
    if det.abs() < 1e-9 {
        return None;
    }
    let dd = p1 - p0;
    let s = dd.cross(d1) / det;
    let u = d0.cross(dd) / det;
    let eps = 1e-9;
    (s > eps && u > eps).then(|| (p0 + d0 * s, s, u))
}

/// Where the lines through `p0` along `d0` and through `p1` along `d1` meet
/// (any parameters); None when parallel.
pub(crate) fn lines_meet(p0: Point, d0: Vec2, p1: Point, d1: Vec2) -> Option<Point> {
    let det = d0.cross(d1);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = (p1 - p0).cross(d1) / det;
    Some(p0 + d0 * s)
}

/// Proper intersection of segments `ab` and `cd` (parameters strictly inside).
pub(crate) fn seg_intersect(a: Point, b: Point, c: Point, d: Point) -> Option<(f64, f64)> {
    if a.x.max(b.x) < c.x.min(d.x)
        || c.x.max(d.x) < a.x.min(b.x)
        || a.y.max(b.y) < c.y.min(d.y)
        || c.y.max(d.y) < a.y.min(b.y)
    {
        return None;
    }
    let r = b - a;
    let s = d - c;
    let den = r.cross(s);
    if den.abs() < 1e-14 {
        return None;
    }
    let ca = c - a;
    let t = ca.cross(s) / den;
    let u = ca.cross(r) / den;
    let e = 1e-9;
    (t > e && t < 1.0 - e && u > e && u < 1.0 - e).then_some((t, u))
}

/// Douglas–Peucker: the vertices of `pts` needed to stay within `tol` of it
/// (first and last always kept).
pub(crate) fn decimate(pts: &[Point], tol: f64) -> Vec<Point> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let mut keep = alloc::vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    let mut stack = alloc::vec![(0usize, n - 1)];
    while let Some((a, b)) = stack.pop() {
        let (pa, pb) = (pts[a], pts[b]);
        let ab = pb - pa;
        let l = hyp(ab);
        let mut best = (0.0, a);
        for i in a + 1..b {
            let d = if l > 1e-12 { ((pts[i] - pa).cross(ab) / l).abs() } else { hyp(pts[i] - pa) };
            if d > best.0 {
                best = (d, i);
            }
        }
        if best.0 > tol {
            keep[best.1] = true;
            stack.push((a, best.1));
            stack.push((best.1, b));
        }
    }
    pts.iter().zip(keep).filter_map(|(p, k)| k.then_some(*p)).collect()
}

/// Drops consecutive duplicates and interior vertices that lie on the straight
/// line between their neighbours (within 1 nm); the first and last points stay.
pub(crate) fn simplify(pts: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(pts.len());
    for &c in pts {
        if out.last().is_some_and(|l| (*l - c).hypot2() < 1e-18) {
            continue;
        }
        let n = out.len();
        if n >= 2 {
            let (a, b) = (out[n - 2], out[n - 1]);
            let (ab, bc, ac) = (b - a, c - b, c - a);
            if ab.dot(bc) > 0.0 && ac.cross(ab).abs() <= 1e-6 * ac.hypot() {
                out[n - 1] = c;
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// The region a Painted halo erases: the OverSegment stroked to
/// half-width `r` with butt caps and round joins. True-mode trims use exactly
/// this region so that both modes cut the under Ribbon in the same place.
pub(crate) struct Halo {
    poly: Vec<Point>,
    /// Per segment: start, unit direction, length.
    segs: Vec<(Point, Vec2, f64)>,
    straight: Option<(Point, Vec2, f64)>,
    /// The polyline's bounds grown by `r`.
    bbox: (Point, Point),
    r: f64,
}

impl Halo {
    /// A halo around a polyline (consecutive duplicates are dropped).
    pub(crate) fn new(pts: &[Point], r: f64) -> Halo {
        let mut poly: Vec<Point> = Vec::with_capacity(pts.len());
        for p in pts {
            if poly.last().is_none_or(|q| hyp(*p - *q) > 1e-9) {
                poly.push(*p);
            }
        }
        let segs: Vec<_> = poly.windows(2).map(|w| (w[0], unit(w[1] - w[0]), hyp(w[1] - w[0]))).collect();
        let straight = segs.first().and_then(|&(a, u, _)| {
            segs.iter()
                .all(|&(p, v, _)| (p - a).cross(u).abs() < 1e-12 && (v - u).hypot2() < 1e-24)
                .then(|| (a, u, segs.iter().map(|s| s.2).sum()))
        });
        let (mut lo, mut hi) =
            (Point::new(f64::INFINITY, f64::INFINITY), Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
        for p in &poly {
            lo = Point::new(lo.x.min(p.x - r), lo.y.min(p.y - r));
            hi = Point::new(hi.x.max(p.x + r), hi.y.max(p.y + r));
        }
        Halo { poly, segs, straight, bbox: (lo, hi), r }
    }

    /// True when `p` is inside the halo.
    pub(crate) fn contains(&self, p: Point) -> bool {
        let (lo, hi) = self.bbox;
        if p.x < lo.x || p.y < lo.y || p.x > hi.x || p.y > hi.y {
            return false;
        }
        let r = self.r;
        if self.segs.iter().any(|&(a, u, l)| {
            let t = (p - a).dot(u);
            (0.0..=l).contains(&t) && (p - a).cross(u).abs() < r
        }) {
            return true;
        }
        // Round joins: the part of the disk at an interior vertex between the
        // incoming segment's end and the outgoing segment's start.
        self.segs.windows(2).any(|w| {
            let (v, ui, uo) = (w[1].0, w[0].1, w[1].1);
            let d = p - v;
            d.hypot2() < r * r && d.dot(ui) >= 0.0 && d.dot(uo) <= 0.0
        })
    }

    /// Exit of an inside-to-outside chord from a single straight, butt-capped
    /// halo. Its four sides are linear half-planes, so no bisection is needed.
    /// Curved halos retain the general boundary search.
    pub(crate) fn straight_exit(&self, inside: Point, outside: Point) -> Option<f64> {
        let (a, u, len) = self.straight?;
        let start = inside - a;
        let delta = outside - inside;
        let (along, across) = (start.dot(u), start.cross(u));
        let (da, dc) = (delta.dot(u), delta.cross(u));
        let mut exit = 1.0_f64;
        for (value, change, lo, hi) in [(along, da, 0.0, len), (across, dc, -self.r, self.r)] {
            if change > 0.0 {
                exit = exit.min((hi - value) / change);
            } else if change < 0.0 {
                exit = exit.min((lo - value) / change);
            }
        }
        Some(exit.clamp(0.0, 1.0))
    }

    /// True when `p` lies on a side of the halo (within 1 nm of `r` from the
    /// interior of a segment) and on no other part of it.
    fn on_side(&self, p: Point) -> bool {
        let r = self.r;
        let near = self.segs.iter().any(|&(a, u, l)| {
            let t = (p - a).dot(u);
            (0.0..=l).contains(&t) && ((p - a).cross(u).abs() - r).abs() < 1e-9
        });
        near && !self.contains(p)
    }

    /// The halo boundary between two boundary points `a` and `b` (both
    /// exclusive): every `STEP` along the chord `ab` the boundary is found on
    /// the line perpendicular to the chord (bisected to 1 nm), so that caps,
    /// joins and folded inner offsets are all followed; collinear points are
    /// dropped, others kept as long as the result stays within `tol`. Where that
    /// line meets no boundary within `2·r` the chord stays.
    pub(crate) fn boundary(&self, a: Point, b: Point, tol: f64) -> Vec<Point> {
        const STEP: f64 = 0.1;
        let ab = b - a;
        let len = hyp(ab);
        if self.poly.len() < 2 || len < 1e-9 {
            return Vec::new();
        }
        // Fast path: the chord runs along a straight side.
        if [0.0, 0.25, 0.5, 0.75, 1.0].iter().all(|t| self.on_side(a.lerp(b, *t))) {
            return Vec::new();
        }
        // `d` is perpendicular to the chord, pointing away from the polyline.
        let mid = a.lerp(b, 0.5);
        let near = self.nearest(mid);
        let mut d = left(ab / len);
        if d.dot(mid - near) < 0.0 {
            d = -d;
        }
        let k = libm::ceil(len / STEP).clamp(1.0, 1e5) as usize;
        let mut pts = Vec::with_capacity(k + 1);
        pts.push(a);
        for i in 1..k {
            let q = a.lerp(b, i as f64 / k as f64);
            pts.push(if self.on_side(q) { q } else { self.cross_boundary(q, d).unwrap_or(q) });
        }
        pts.push(b);
        let mut s = decimate(&simplify(&pts), tol);
        s.pop();
        if !s.is_empty() {
            s.remove(0);
        }
        s
    }

    /// The nearest point of the polyline.
    fn nearest(&self, q: Point) -> Point {
        let mut best = (f64::INFINITY, self.poly[0]);
        for &(a, u, l) in &self.segs {
            let f = a + u * (q - a).dot(u).clamp(0.0, l);
            let dd = hyp(q - f);
            if dd < best.0 {
                best = (dd, f);
            }
        }
        best.1
    }

    /// Arc length along the polyline of the point nearest to `q`.
    pub(crate) fn nearest_s(&self, q: Point) -> f64 {
        let mut best = (f64::INFINITY, 0.0);
        let mut acc = 0.0;
        for &(a, u, l) in &self.segs {
            let t = (q - a).dot(u).clamp(0.0, l);
            let dd = hyp(q - (a + u * t));
            if dd < best.0 {
                best = (dd, acc + t);
            }
            acc += l;
        }
        best.1
    }

    /// The polyline's length.
    pub(crate) fn len(&self) -> f64 {
        self.segs.iter().map(|s| s.2).sum()
    }

    /// Where the line through `q` along `d` crosses the boundary nearest to
    /// `q`: outwards (+`d`) from inside, inwards (−`d`) from outside.
    fn cross_boundary(&self, q: Point, d: Vec2) -> Option<Point> {
        const STEP: f64 = 0.05;
        let inside = self.contains(q);
        let dir = if inside { d } else { -d };
        let n = libm::ceil(2.0 * self.r / STEP) as usize;
        let mut lo = 0.0;
        for j in 1..=n {
            let t = j as f64 * STEP;
            if self.contains(q + dir * t) != inside {
                let mut hi = t;
                for _ in 0..26 {
                    let m = 0.5 * (lo + hi);
                    if self.contains(q + dir * m) == inside {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                // The point on the halo's side of the crossing.
                return Some(q + dir * if inside { lo } else { hi });
            }
            lo = t;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_halo_exit_matches_boundary_bisection() {
        for direction in [Vec2::new(1.0, 0.0), unit(Vec2::new(3.0, 7.0))] {
            let origin = Point::new(123.0, -91.0);
            // A piece through a Crossing has several collinear segments, not
            // just a single segment: this is the common Grid fast path.
            let h = Halo::new(&[origin, origin + direction * 3.0, origin + direction * 10.0], 1.0);
            for start in [0.0, 0.5, 5.0, 9.5, 10.0] {
                let inside = origin + direction * start;
                for end in [(-2.0, 0.0), (12.0, 0.0), (5.0, -3.0), (5.0, 3.0), (12.0, 3.0)] {
                    let outside = origin + direction * end.0 + left(direction) * end.1;
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..40 {
                        let mid = 0.5 * (lo + hi);
                        if h.contains(inside.lerp(outside, mid)) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    let exact = h.straight_exit(inside, outside).unwrap();
                    assert!((exact - hi).abs() < 1e-9, "{start} {end:?}: {exact} vs {hi}");
                }
            }
        }
        let curved = Halo::new(&[Point::ZERO, Point::new(1.0, 0.0), Point::new(1.0, 1.0)], 0.1);
        assert_eq!(curved.straight_exit(Point::new(0.5, 0.0), Point::new(0.5, 2.0)), None);
    }

    #[test]
    fn rotations() {
        let e = Vec2::new(1.0, 0.0);
        let n = rot_vis(e, core::f64::consts::FRAC_PI_2);
        assert!((n - Vec2::new(0.0, -1.0)).hypot() < 1e-12);
        assert!((left(e) - n).hypot() < 1e-12);
        assert!((ang_vis(n) - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }

    #[test]
    fn rays() {
        let (x, s, u) =
            meet(Point::new(0.0, 0.0), Vec2::new(1.0, 0.0), Point::new(2.0, 2.0), Vec2::new(0.0, 1.0)).unwrap();
        assert!((x - Point::new(2.0, 0.0)).hypot() < 1e-12);
        assert!((s - 2.0).abs() < 1e-12 && (u - 2.0).abs() < 1e-12);
        assert!(meet(Point::ZERO, Vec2::new(1.0, 0.0), Point::new(0.0, 1.0), Vec2::new(1.0, 0.0)).is_none());
    }

    #[test]
    fn segments() {
        let hit = seg_intersect(Point::new(0.0, 0.0), Point::new(2.0, 2.0), Point::new(0.0, 2.0), Point::new(2.0, 0.0));
        assert!(hit.is_some());
    }

    #[test]
    fn halo_is_a_butt_capped_round_joined_stroke() {
        // An L: (0,0) → (10,0) → (10,10), half-width 1.
        let h = Halo::new(&[Point::new(0.0, 0.0), Point::new(10.0, 0.0), Point::new(10.0, 10.0)], 1.0);
        assert!(h.contains(Point::new(5.0, 0.9)));
        assert!(!h.contains(Point::new(5.0, 1.1)));
        assert!(!h.contains(Point::new(-0.1, 0.0)), "butt cap at the start");
        assert!(!h.contains(Point::new(10.0, 10.1)), "butt cap at the end");
        assert!(h.contains(Point::new(10.6, -0.6)), "round join on the outside");
        assert!(!h.contains(Point::new(10.8, -0.8)));
        // A straight cut across the side stays on the side line.
        let b = h.boundary(Point::new(3.0, 1.0), Point::new(6.0, 1.0), 1e-9);
        assert!(b.is_empty(), "{b:?}");
        // Around the outer join the boundary follows the arc.
        let b = h.boundary(Point::new(10.0, -1.0), Point::new(11.0, 0.0), 1e-9);
        assert!(b.len() > 5, "{b:?}");
        assert!(b.iter().all(|p| ((*p - Point::new(10.0, 0.0)).hypot() - 1.0).abs() < 1e-9), "{b:?}");
        // On the inner side the two offsets meet at (9, 1).
        let b = h.boundary(Point::new(8.0, 1.0), Point::new(9.0, 2.0), 1e-9);
        assert!(
            b.contains(&Point::new(9.0, 1.0)) || b.iter().any(|p| (*p - Point::new(9.0, 1.0)).hypot() < 0.08),
            "{b:?}"
        );
        let on = |p: &Point, x: f64, y: f64| (p.x - x).abs() < 1e-9 || (p.y - y).abs() < 1e-9;
        assert!(b.iter().all(|p| on(p, 9.0, 1.0)), "{b:?}");
        // From the side to the start cap.
        let b = h.boundary(Point::new(1.0, 1.0), Point::new(0.0, 0.5), 1e-9);
        assert!(!b.is_empty() && b.iter().all(|p| on(p, 0.0, 1.0)), "{b:?}");
    }
}
