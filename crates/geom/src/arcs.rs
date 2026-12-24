//! Arc polylines for DXF and CNC: lines and circular arcs in bulge
//! form, fitted to Bézier pieces with biarcs.

use alloc::vec::Vec;

use kurbo::{Arc, BezPath, CubicBez, ParamCurve, ParamCurveNearest, PathEl, PathSeg, Point, Vec2};

use crate::geo::{hyp, unit};

/// A polyline whose segments are straight or circular, in the bulge form of a
/// DXF `LWPOLYLINE`.
///
/// `vertices[i] = (point, bulge)`: the bulge describes the segment from vertex
/// `i` to vertex `i + 1` (for a closed polyline the last one describes the
/// closing segment back to vertex 0; for an open one it is 0). `bulge =
/// tan(θ/4)` with `θ` the arc's signed included angle, **positive when the arc
/// turns counter-clockwise in the stored coordinates' mathematical sense** (x
/// right, y up) — i.e. clockwise on screen in Scene coordinates, which have +y
/// down. A DXF writer that maps Scene `y` to `−y` must also negate every bulge:
/// [`ArcPolyline::flip_y`] does both. `bulge = 0` is a straight segment.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ArcPolyline {
    /// Closed (the last vertex connects back to the first).
    pub closed: bool,
    /// Vertices with the bulge of the segment that starts there.
    pub vertices: Vec<(Point, f64)>,
}

impl ArcPolyline {
    /// The polyline mirrored about the horizontal line `y = y0 / 2`
    /// (`y ↦ y0 − y`) with bulges negated: Scene (+y down) to DXF (+y up)
    /// with `y0` the height of the drawing (or 0 to just negate y).
    pub fn flip_y(&self, y0: f64) -> ArcPolyline {
        ArcPolyline {
            closed: self.closed,
            vertices: self.vertices.iter().map(|(p, b)| (Point::new(p.x, y0 - p.y), -b)).collect(),
        }
    }

    /// Number of arc segments (non-zero bulges).
    pub fn arc_count(&self) -> usize {
        let n = self.segment_count();
        self.vertices.iter().take(n).filter(|v| v.1 != 0.0).count()
    }

    /// Number of segments.
    pub fn segment_count(&self) -> usize {
        let n = self.vertices.len();
        if self.closed { n } else { n.saturating_sub(1) }
    }

    /// The polyline as a path (arcs as cubic Béziers within 1e-6 mm).
    pub fn to_bezpath(&self) -> BezPath {
        let mut p = BezPath::new();
        let n = self.vertices.len();
        if n == 0 {
            return p;
        }
        p.move_to(self.vertices[0].0);
        for i in 0..self.segment_count() {
            let (a, bulge) = self.vertices[i];
            let b = self.vertices[(i + 1) % n].0;
            match ArcSeg::from_bulge(a, b, bulge) {
                Some(arc) => {
                    let k = Arc::new(arc.c, Vec2::new(arc.r, arc.r), arc.a0, arc.sweep, 0.0);
                    k.to_cubic_beziers(1e-6, |p1, p2, p3| p.curve_to(p1, p2, p3));
                }
                None => p.line_to(b),
            }
        }
        if self.closed {
            p.close_path();
        }
        p
    }
}

/// A circular arc: centre, radius, start angle and signed sweep (math sense of
/// the stored coordinates; kurbo's `Arc` uses the same convention).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcSeg {
    pub(crate) a: Point,
    pub(crate) b: Point,
    pub(crate) c: Point,
    pub(crate) r: f64,
    pub(crate) a0: f64,
    pub(crate) sweep: f64,
}

impl ArcSeg {
    /// The arc leaving `a` along unit tangent `t` and ending at `b`; `None`
    /// when that is (nearly) a straight line.
    pub(crate) fn from_tangent(a: Point, t: Vec2, b: Point) -> Option<ArcSeg> {
        let ch = b - a;
        let l = hyp(ch);
        if l < 1e-12 {
            return None;
        }
        let alpha = libm::atan2(t.cross(ch), t.dot(ch));
        if alpha.abs() < 1e-9 {
            return None;
        }
        let r = l / (2.0 * libm::sin(alpha).abs());
        let n = Vec2::new(-t.y, t.x);
        let c = if alpha > 0.0 { a + n * r } else { a - n * r };
        let a0 = libm::atan2(a.y - c.y, a.x - c.x);
        Some(ArcSeg { a, b, c, r, a0, sweep: 2.0 * alpha })
    }

    fn from_bulge(a: Point, b: Point, bulge: f64) -> Option<ArcSeg> {
        if bulge == 0.0 || !bulge.is_finite() {
            return None;
        }
        let alpha = 2.0 * libm::atan(bulge);
        let ch = unit(b - a);
        // The start tangent is the chord rotated back by α.
        let (s, c) = (libm::sin(-alpha), libm::cos(-alpha));
        let t = Vec2::new(ch.x * c - ch.y * s, ch.x * s + ch.y * c);
        ArcSeg::from_tangent(a, t, b)
    }

    fn bulge(&self) -> f64 {
        libm::tan(self.sweep / 4.0)
    }

    pub(crate) fn end_tangent(&self) -> Vec2 {
        let e = self.a0 + self.sweep;
        let s = if self.sweep > 0.0 { 1.0 } else { -1.0 };
        Vec2::new(-libm::sin(e) * s, libm::cos(e) * s)
    }

    fn point(&self, t: f64) -> Point {
        let a = self.a0 + self.sweep * t;
        self.c + Vec2::new(libm::cos(a), libm::sin(a)) * self.r
    }

    fn dist(&self, p: Point) -> f64 {
        let tau = core::f64::consts::TAU;
        let ang = libm::atan2(p.y - self.c.y, p.x - self.c.x);
        let mut d = if self.sweep > 0.0 { ang - self.a0 } else { self.a0 - ang };
        d %= tau;
        if d < 0.0 {
            d += tau;
        }
        if d <= self.sweep.abs() { (hyp(p - self.c) - self.r).abs() } else { hyp(p - self.a).min(hyp(p - self.b)) }
    }
}

/// One fitted piece.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Piece {
    Line(Point),
    Arc(ArcSeg),
}

fn tangent0(c: &CubicBez) -> Vec2 {
    for v in [c.p1 - c.p0, c.p2 - c.p0, c.p3 - c.p0] {
        if hyp(v) > 1e-12 {
            return unit(v);
        }
    }
    Vec2::ZERO
}

fn tangent1(c: &CubicBez) -> Vec2 {
    for v in [c.p3 - c.p2, c.p3 - c.p1, c.p3 - c.p0] {
        if hyp(v) > 1e-12 {
            return unit(v);
        }
    }
    Vec2::ZERO
}

/// Largest distance between a cubic and a set of pieces (both directions, sampled).
fn deviation(c: &CubicBez, pieces: &[Piece], start: Point) -> f64 {
    const N: usize = 16;
    let piece_dist = |p: Point| {
        let mut from = start;
        let mut best = f64::INFINITY;
        for pc in pieces {
            let d = match pc {
                Piece::Line(b) => {
                    let ab = *b - from;
                    let l2 = ab.hypot2();
                    let t = if l2 > 0.0 { ((p - from).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    let d = hyp(p - (from + ab * t));
                    from = *b;
                    d
                }
                Piece::Arc(a) => {
                    from = a.b;
                    a.dist(p)
                }
            };
            best = best.min(d);
        }
        best
    };
    let mut worst: f64 = 0.0;
    for i in 1..N {
        worst = worst.max(piece_dist(c.eval(i as f64 / N as f64)));
    }
    let mut from = start;
    for pc in pieces {
        match pc {
            Piece::Line(b) => {
                for i in 1..4 {
                    worst = worst.max(libm::sqrt(c.nearest(from.lerp(*b, i as f64 / 4.0), 1e-9).distance_sq));
                }
                from = *b;
            }
            Piece::Arc(a) => {
                for i in 1..8 {
                    worst = worst.max(libm::sqrt(c.nearest(a.point(i as f64 / 8.0), 1e-9).distance_sq));
                }
                from = a.b;
            }
        }
    }
    worst
}

/// The biarc of a cubic's end points and end tangents, or a line when the
/// cubic is straight.
fn biarc(c: &CubicBez) -> Vec<Piece> {
    biarc_between(c.p0, tangent0(c), c.p3, tangent1(c))
}

/// The biarc from `p0` leaving along unit tangent `t0` to `p3` arriving along
/// `t1` (Ryan Juckett's equal-length construction): two tangent-continuous
/// arcs, either of which degenerates to a line where its chord runs along
/// the tangent. Empty when the points coincide.
pub(crate) fn biarc_between(p0: Point, t0: Vec2, p3: Point, t1: Vec2) -> Vec<Piece> {
    let v = p3 - p0;
    if hyp(v) < 1e-12 {
        return Vec::new();
    }
    let t = t0 + t1;
    let denom = 2.0 * (1.0 - t0.dot(t1));
    let pm = if denom.abs() < 1e-12 {
        let vt = v.dot(t1);
        if vt.abs() < 1e-12 {
            p0.midpoint(p3)
        } else {
            let d = v.dot(v) / (4.0 * vt);
            (p0 + t0 * d).midpoint(p3 - t1 * d)
        }
    } else {
        let vt = v.dot(t);
        let d = (-vt + libm::sqrt(vt * vt + denom * v.dot(v))) / denom;
        (p0 + t0 * d).midpoint(p3 - t1 * d)
    };
    let first = ArcSeg::from_tangent(p0, t0, pm);
    let tm = match first {
        Some(a) => a.end_tangent(),
        None => unit(pm - p0),
    };
    let second = ArcSeg::from_tangent(pm, tm, p3);
    alloc::vec![first.map_or(Piece::Line(pm), Piece::Arc), second.map_or(Piece::Line(p3), Piece::Arc)]
}

/// The exact circular arc a cubic approximates (a `kurbo::Arc` piece, or an
/// offset of one), when it is one within `eps`.
fn as_arc(c: &CubicBez, eps: f64) -> Option<ArcSeg> {
    let t0 = tangent0(c);
    let t1 = tangent1(c);
    let ch = c.p3 - c.p0;
    let a0 = libm::atan2(t0.cross(ch), t0.dot(ch));
    let a1 = libm::atan2(ch.cross(t1), ch.dot(t1));
    if (a0 - a1).abs() > 1e-4 || a0.abs() < 1e-6 {
        return None;
    }
    let arc = ArcSeg::from_tangent(c.p0, t0, c.p3)?;
    (1..16).all(|i| arc.dist(c.eval(i as f64 / 16.0)) <= eps).then_some(arc)
}

fn fit(c: &CubicBez, tol: f64, depth: u32, out: &mut Vec<Piece>) {
    let flat = {
        let ch = c.p3 - c.p0;
        let l = hyp(ch);
        let off = |p: Point| if l > 1e-12 { ((p - c.p0).cross(ch) / l).abs() } else { hyp(p - c.p0) };
        off(c.p1).max(off(c.p2))
    };
    if flat <= 0.25 * tol && (c.p1 - c.p0).dot(c.p3 - c.p0) >= 0.0 && (c.p3 - c.p2).dot(c.p3 - c.p0) >= 0.0 {
        out.push(Piece::Line(c.p3));
        return;
    }
    if let Some(a) = as_arc(c, (0.05 * tol).min(1e-3)) {
        out.push(Piece::Arc(a));
        return;
    }
    let b = biarc(c);
    if depth >= 12 || (!b.is_empty() && deviation(c, &b, c.p0) <= tol) {
        if b.is_empty() {
            out.push(Piece::Line(c.p3));
        } else {
            out.extend(b);
        }
        return;
    }
    let (l, r) = c.subdivide();
    fit(&l, tol, depth + 1, out);
    fit(&r, tol, depth + 1, out);
}

/// Builder of one polyline, merging consecutive arcs of one circle.
struct Poly {
    v: Vec<(Point, f64)>,
    /// The arc that ends at the last vertex (for merging).
    last_arc: Option<ArcSeg>,
}

impl Poly {
    fn push(&mut self, pc: Piece) {
        let Some(&(from, _)) = self.v.last() else { return };
        match pc {
            Piece::Line(b) => {
                if hyp(b - from) > 1e-9 {
                    self.v.push((b, 0.0));
                }
                self.last_arc = None;
            }
            Piece::Arc(mut a) => {
                if let Some(prev) = self.last_arc
                    && self.v.len() >= 2
                    && hyp(prev.c - a.c) < 1e-6
                    && (prev.r - a.r).abs() < 1e-6
                    && prev.sweep * a.sweep > 0.0
                    && (prev.sweep + a.sweep).abs() <= core::f64::consts::PI + 1e-9
                {
                    // Extend the previous arc instead of starting a new one.
                    self.v.pop();
                    a = ArcSeg { a: prev.a, a0: prev.a0, sweep: prev.sweep + a.sweep, ..a };
                }
                let n = self.v.len();
                self.v[n - 1].1 = a.bulge();
                self.v.push((a.b, 0.0));
                self.last_arc = Some(a);
            }
        }
    }
}

/// Converts a path into arc polylines, one per sub-path: lines stay
/// lines; a cubic that is a circular arc (Arc-line pieces, their offsets)
/// becomes that exact arc, consecutive arcs of one circle merged up to 180°;
/// any other cubic (quadratics are raised) is fitted with biarcs, subdivided
/// until the sampled distance between curve and arcs is within `tol` mm (use
/// `Tolerances::flatten_mm`). Deterministic; no `std` needed.
pub fn to_arc_polyline(path: &BezPath, tol: f64) -> Vec<ArcPolyline> {
    let tol = if tol.is_finite() && tol > 0.0 { tol } else { 0.02 };
    let mut out = Vec::new();
    let mut cur: Option<Poly> = None;
    let finish = |p: Option<Poly>, closed: bool, out: &mut Vec<ArcPolyline>| {
        let Some(mut p) = p else { return };
        if p.v.len() < 2 {
            return;
        }
        let first = p.v[0].0;
        if closed && p.v.len() > 2 && hyp(p.v[p.v.len() - 1].0 - first) < 1e-9 {
            p.v.pop();
        }
        out.push(ArcPolyline { closed, vertices: p.v });
    };
    let mut last = Point::ZERO;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                finish(cur.take(), false, &mut out);
                cur = Some(Poly { v: alloc::vec![(p, 0.0)], last_arc: None });
                last = p;
            }
            PathEl::ClosePath => {
                if let Some(p) = cur.as_mut()
                    && let Some(&(f, _)) = p.v.first()
                    && hyp(last - f) > 1e-9
                {
                    p.push(Piece::Line(f));
                }
                finish(cur.take(), true, &mut out);
            }
            e => {
                let p = cur.get_or_insert_with(|| Poly { v: alloc::vec![(last, 0.0)], last_arc: None });
                let seg = match e {
                    PathEl::LineTo(q) => PathSeg::Line(kurbo::Line::new(last, q)),
                    PathEl::QuadTo(a, q) => PathSeg::Quad(kurbo::QuadBez::new(last, a, q)),
                    PathEl::CurveTo(a, b, q) => PathSeg::Cubic(CubicBez::new(last, a, b, q)),
                    _ => continue,
                };
                match seg {
                    PathSeg::Line(l) => p.push(Piece::Line(l.p1)),
                    PathSeg::Quad(q) => {
                        let mut pcs = Vec::new();
                        fit(&q.raise(), tol, 0, &mut pcs);
                        pcs.into_iter().for_each(|pc| p.push(pc));
                    }
                    PathSeg::Cubic(c) => {
                        let mut pcs = Vec::new();
                        fit(&c, tol, 0, &mut pcs);
                        pcs.into_iter().for_each(|pc| p.push(pc));
                    }
                }
                last = seg.end();
            }
        }
    }
    finish(cur, false, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_round_trip_and_sign() {
        // Quarter circle of radius 5 about the origin, counter-clockwise in math sense.
        let a = ArcSeg::from_tangent(Point::new(5.0, 0.0), Vec2::new(0.0, 1.0), Point::new(0.0, 5.0)).unwrap();
        assert!((a.r - 5.0).abs() < 1e-12 && hyp(a.c.to_vec2()) < 1e-12);
        assert!((a.bulge() - libm::tan(core::f64::consts::FRAC_PI_8)).abs() < 1e-12);
        let b = ArcSeg::from_bulge(a.a, a.b, a.bulge()).unwrap();
        assert!(hyp(b.c - a.c) < 1e-9 && (b.sweep - a.sweep).abs() < 1e-12);
        assert!(a.dist(Point::new(0.0, 0.0)) - 5.0 < 1e-12);
        assert!(hyp(a.end_tangent() - Vec2::new(-1.0, 0.0)) < 1e-12);
    }
}
