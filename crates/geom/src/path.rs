//! A Strand's centreline as a list of tagged segments, addressed by
//! `(segment, arc-length offset)` positions so that slicing is independent of
//! what precedes a segment (cusp styles change only their own segments).

use alloc::vec::Vec;

use kurbo::{BezPath, CubicBez, Line, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathSeg, Point, Vec2};

use crate::geo::{hyp, unit};

/// Arc-length accuracy used internally (mm).
pub(crate) const ACC: f64 = 1e-6;

/// One segment of a centreline.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seg {
    pub seg: PathSeg,
    pub len: f64,
    /// The cusp span this segment belongs to, if any.
    pub cusp: Option<u32>,
}

impl Seg {
    pub(crate) fn new(seg: PathSeg, cusp: Option<u32>) -> Seg {
        #[cfg(feature = "layout-profile")]
        let _profile = (!matches!(seg, PathSeg::Line(_))).then(|| crate::profile::Scope(7, std::time::Instant::now()));
        let len = match seg {
            PathSeg::Line(l) => hyp(l.p1 - l.p0),
            s => s.arclen(ACC),
        };
        Seg { seg, len, cusp }
    }

    /// Unit tangent at parameter `t`.
    pub(crate) fn tangent(&self, t: f64) -> Vec2 {
        match self.seg {
            PathSeg::Line(l) => unit(l.p1 - l.p0),
            PathSeg::Quad(q) => cubic_tangent(q.raise(), t),
            PathSeg::Cubic(c) => cubic_tangent(c, t),
        }
    }

    /// Parameter at arc length `off` from the start.
    pub(crate) fn param(&self, off: f64) -> f64 {
        #[cfg(feature = "layout-profile")]
        let _profile = (!matches!(self.seg, PathSeg::Line(_)) && off > 0.0 && off < self.len)
            .then(|| crate::profile::Scope(8, std::time::Instant::now()));
        if self.len <= 0.0 {
            return 0.0;
        }
        match self.seg {
            PathSeg::Line(_) => (off / self.len).clamp(0.0, 1.0),
            s => {
                if off <= 0.0 {
                    0.0
                } else if off >= self.len {
                    1.0
                } else {
                    s.inv_arclen(off, ACC)
                }
            }
        }
    }

    /// The sub-segment between arc lengths `a` and `b`.
    pub(crate) fn sub(&self, a: f64, b: f64) -> PathSeg {
        if a <= 0.0 && b >= self.len {
            return self.seg;
        }
        let (ta, tb) = (self.param(a), self.param(b));
        self.seg.subsegment(ta..tb)
    }
}

fn cubic_tangent(c: CubicBez, t: f64) -> Vec2 {
    let d = c.deriv().eval(t).to_vec2();
    if hyp(d) > 1e-9 {
        return unit(d);
    }
    // Degenerate handle: fall back to the control polygon.
    let alt = if t < 0.5 { c.p2 - c.p0 } else { c.p3 - c.p1 };
    if hyp(alt) > 1e-12 { unit(alt) } else { unit(c.p3 - c.p0) }
}

/// A position on a [`SegPath`]: segment index and arc length into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pos {
    pub seg: usize,
    pub off: f64,
}

/// A centreline as tagged segments.
#[derive(Clone, Debug)]
pub(crate) struct SegPath {
    pub segs: Vec<Seg>,
    pub closed: bool,
    /// Cumulative arc length at the start of each segment.
    pub cum: Vec<f64>,
    pub len: f64,
}

impl SegPath {
    pub(crate) fn new(segs: Vec<Seg>, closed: bool) -> SegPath {
        let mut cum = Vec::with_capacity(segs.len());
        let mut acc = 0.0;
        for s in &segs {
            cum.push(acc);
            acc += s.len;
        }
        SegPath { segs, closed, cum, len: acc }
    }

    pub(crate) fn n(&self) -> usize {
        self.segs.len()
    }

    /// A bounded, unwrapped window of original segments, including neighbours
    /// for endpoint interpolation. Lengths are accumulated locally, never
    /// recovered by subtracting rounded whole-Strand cumulative lengths.
    pub(crate) fn local_window(&self, a: Pos, b: Pos) -> Option<(Self, usize)> {
        // A wrap inside one segment traverses the whole Strand, not a local
        // window. Full-loop pieces are rejected by the caller as well.
        if a.seg == b.seg && b.off < a.off {
            return None;
        }
        let count = if b.seg >= a.seg {
            b.seg - a.seg + 1
        } else if self.closed {
            self.n() - a.seg + b.seg + 1
        } else {
            return None;
        };
        if count + 2 > 32 || count + 2 > self.n() {
            return None;
        }
        let first = if a.seg > 0 {
            a.seg - 1
        } else if self.closed {
            self.n() - 1
        } else {
            0
        };
        let before = usize::from(first != a.seg);
        let after = usize::from(self.closed || b.seg + 1 < self.n());
        let segs = (0..count + before + after).map(|i| self.segs[(first + i) % self.n()]).collect();
        Some((Self::new(segs, false), first))
    }

    /// Map an original segment address into an unwrapped local window.
    pub(crate) fn local_pos(&self, p: Pos, first: usize, source_n: usize) -> Option<Pos> {
        let seg = (p.seg + source_n - first) % source_n;
        (seg < self.n()).then_some(Pos { seg, off: p.off })
    }

    /// Normalises a position that points one past the last segment.
    pub(crate) fn norm(&self, p: Pos) -> Pos {
        if p.seg >= self.n() {
            if self.closed {
                Pos { seg: 0, off: 0.0 }
            } else {
                Pos { seg: self.n() - 1, off: self.segs[self.n() - 1].len }
            }
        } else {
            p
        }
    }

    pub(crate) fn start(&self) -> Pos {
        Pos { seg: 0, off: 0.0 }
    }

    pub(crate) fn end(&self) -> Pos {
        Pos { seg: self.n() - 1, off: self.segs[self.n() - 1].len }
    }

    /// Global arc length of a position.
    pub(crate) fn s_of(&self, p: Pos) -> f64 {
        self.cum[p.seg] + p.off
    }

    /// The position at global arc length `s` (modulo the length when closed,
    /// clamped when open); a segment boundary maps to the start of the later segment.
    pub(crate) fn pos_at(&self, s: f64) -> Pos {
        let n = self.n();
        let mut s = s;
        if self.closed && self.len > 0.0 {
            s %= self.len;
            if s < 0.0 {
                s += self.len;
            }
        }
        let s = s.clamp(0.0, self.len);
        let i = self.cum.partition_point(|c| *c <= s).saturating_sub(1).min(n - 1);
        Pos { seg: i, off: (s - self.cum[i]).clamp(0.0, self.segs[i].len) }
    }

    pub(crate) fn point(&self, p: Pos) -> Point {
        let s = &self.segs[p.seg];
        s.seg.eval(s.param(p.off))
    }

    pub(crate) fn tangent_at(&self, p: Pos) -> Vec2 {
        let s = &self.segs[p.seg];
        s.tangent(s.param(p.off))
    }

    /// Does the tangent anywhere on the forward slice `a..b` oppose `dir`?
    pub(crate) fn turns_back(&self, a: Pos, b: Pos, dir: Vec2) -> bool {
        let mut reversed = false;
        self.slice_raw(a, b, false, |seg| {
            reversed |= match seg {
                PathSeg::Line(l) => (l.p1 - l.p0).dot(dir) < 0.0,
                PathSeg::Quad(q) => (q.p1 - q.p0).dot(dir) < 0.0 || (q.p2 - q.p1).dot(dir) < 0.0,
                PathSeg::Cubic(c) => {
                    // The projected derivative divided by three is
                    // x(1-t)² + 2y(1-t)t + zt². With nonnegative endpoints
                    // it dips below zero only when y < -sqrt(xz).
                    let x = (c.p1 - c.p0).dot(dir);
                    let y = (c.p2 - c.p1).dot(dir);
                    let z = (c.p3 - c.p2).dot(dir);
                    x < 0.0 || z < 0.0 || (y < 0.0 && y * y > x * z)
                }
            };
        });
        reversed
    }

    fn counted(&self, i: usize, skip_cusp: bool) -> bool {
        !(skip_cusp && self.segs[i].cusp.is_some())
    }

    /// Walks forward by `dist` (≥ 0). With `skip_cusp`, cusp segments have zero
    /// length and a walk ending exactly at a cusp stops before it. Open paths
    /// clamp at the end.
    pub(crate) fn forward(&self, from: Pos, dist: f64, skip_cusp: bool) -> Pos {
        let n = self.n();
        let (mut seg, mut off, mut rem) = (from.seg, from.off, dist.max(0.0));
        for _ in 0..=2 * n + 1 {
            let s = &self.segs[seg];
            if self.counted(seg, skip_cusp) {
                let avail = s.len - off;
                if rem <= avail {
                    return Pos { seg, off: off + rem };
                }
                rem -= avail;
                if rem <= 1e-9 {
                    return Pos { seg, off: s.len };
                }
            }
            seg += 1;
            off = 0.0;
            if seg == n {
                if self.closed {
                    seg = 0;
                } else {
                    return self.end();
                }
            }
        }
        Pos { seg, off }
    }

    /// Walks backward by `dist` (≥ 0); open paths clamp at the start.
    pub(crate) fn backward(&self, from: Pos, dist: f64) -> Pos {
        let n = self.n();
        let (mut seg, mut off, mut rem) = (from.seg, from.off, dist.max(0.0));
        for _ in 0..=2 * n + 1 {
            if rem <= off {
                return Pos { seg, off: off - rem };
            }
            rem -= off;
            if seg == 0 {
                if self.closed {
                    seg = n - 1;
                } else {
                    return self.start();
                }
            } else {
                seg -= 1;
            }
            off = self.segs[seg].len;
        }
        Pos { seg, off }
    }

    /// Forward distance from `a` to `b` (`full`: `a == b` means the whole loop).
    pub(crate) fn between(&self, a: Pos, b: Pos, full: bool, skip_cusp: bool) -> f64 {
        let len_of = |i: usize| if self.counted(i, skip_cusp) { self.segs[i].len } else { 0.0 };
        if !full && a.seg == b.seg && b.off >= a.off {
            return if self.counted(a.seg, skip_cusp) { b.off - a.off } else { 0.0 };
        }
        let n = self.n();
        let mut d = if self.counted(a.seg, skip_cusp) { self.segs[a.seg].len - a.off } else { 0.0 };
        let mut i = a.seg;
        loop {
            i += 1;
            if i == n {
                if !self.closed {
                    return d;
                }
                i = 0;
            }
            if i == b.seg {
                break;
            }
            d += len_of(i);
        }
        d + if self.counted(b.seg, skip_cusp) { b.off } else { 0.0 }
    }

    /// The path between two positions (forward; `full`: `a == b` is the whole loop).
    pub(crate) fn slice(&self, a: Pos, b: Pos, full: bool) -> BezPath {
        let mut p = BezPath::with_capacity(self.slice_len(a, b, full) + 1);
        self.slice_raw(a, b, full, |s| {
            if p.elements().is_empty() {
                p.move_to(seg_start(s));
            }
            push_el(&mut p, s);
        });
        p
    }

    /// The segments of [`Self::slice`] exactly as `slice(..).segments()` yields
    /// them (each starting where the previous one ends), without building the path.
    pub(crate) fn slice_segments(&self, a: Pos, b: Pos, full: bool, mut f: impl FnMut(PathSeg)) {
        let mut last: Option<Point> = None;
        self.slice_raw(a, b, full, |s| {
            let p0 = last.unwrap_or_else(|| seg_start(s));
            let s = match s {
                PathSeg::Line(l) => PathSeg::Line(Line::new(p0, l.p1)),
                PathSeg::Quad(q) => PathSeg::Quad(kurbo::QuadBez::new(p0, q.p1, q.p2)),
                PathSeg::Cubic(c) => PathSeg::Cubic(CubicBez::new(p0, c.p1, c.p2, c.p3)),
            };
            last = Some(s.end());
            f(s);
        });
    }

    /// An upper bound of the number of segments of a slice.
    fn slice_len(&self, a: Pos, b: Pos, full: bool) -> usize {
        if !full && a.seg == b.seg && b.off >= a.off {
            1
        } else if b.seg > a.seg {
            b.seg - a.seg + 1
        } else {
            self.n() - a.seg + b.seg + 1
        }
    }

    /// The raw sub-segments between two positions, in order.
    fn slice_raw(&self, a: Pos, b: Pos, full: bool, mut f: impl FnMut(PathSeg)) {
        let tiny = 1e-9;
        if !full && a.seg == b.seg && b.off >= a.off {
            if b.off - a.off > tiny {
                f(self.segs[a.seg].sub(a.off, b.off));
            }
            return;
        }
        let n = self.n();
        let first = &self.segs[a.seg];
        if first.len - a.off > tiny {
            f(first.sub(a.off, first.len));
        }
        let mut i = a.seg;
        loop {
            i += 1;
            if i == n {
                if !self.closed {
                    break;
                }
                i = 0;
            }
            if i == b.seg {
                if b.off > tiny {
                    f(self.segs[i].sub(0.0, b.off));
                }
                break;
            }
            f(self.segs[i].seg);
        }
    }

    /// The whole path.
    pub(crate) fn to_bezpath(&self) -> BezPath {
        let mut p = BezPath::with_capacity(self.segs.len() + 2);
        if let Some(first) = self.segs.first() {
            p.move_to(seg_start(first.seg));
            for s in &self.segs {
                push_el(&mut p, s.seg);
            }
            if self.closed {
                p.close_path();
            }
        }
        p
    }
}

/// Appends a segment's element (its start is where the path is).
fn push_el(p: &mut BezPath, s: PathSeg) {
    match s {
        PathSeg::Line(l) => p.line_to(l.p1),
        PathSeg::Quad(q) => p.quad_to(q.p1, q.p2),
        PathSeg::Cubic(c) => p.curve_to(c.p1, c.p2, c.p3),
    }
}

/// Joins consecutive segments into one sub-path.
pub(crate) fn to_bezpath(segs: &[PathSeg], close: bool) -> BezPath {
    let mut p = BezPath::with_capacity(segs.len() + 2);
    let Some(first) = segs.first() else {
        return p;
    };
    p.move_to(seg_start(*first));
    for s in segs {
        push_el(&mut p, *s);
    }
    if close {
        p.close_path();
    }
    p
}

pub(crate) fn seg_start(s: PathSeg) -> Point {
    match s {
        PathSeg::Line(l) => l.p0,
        PathSeg::Quad(q) => q.p0,
        PathSeg::Cubic(c) => c.p0,
    }
}

/// A line segment as a `PathSeg`.
pub(crate) fn line(a: Point, b: Point) -> PathSeg {
    PathSeg::Line(Line::new(a, b))
}

/// Circular arc as cubics: centre, radius, raw start angle and signed raw sweep.
pub(crate) fn arc_cubics(c: Point, r: f64, a0: f64, sweep: f64, out: &mut Vec<PathSeg>) {
    let n = libm::ceil(sweep.abs() / core::f64::consts::FRAC_PI_2).max(1.0) as usize;
    let phi = sweep / n as f64;
    let k = 4.0 / 3.0 * libm::tan(phi / 4.0);
    let at = |a: f64| Point::new(c.x + r * libm::cos(a), c.y + r * libm::sin(a));
    let der = |a: f64| Vec2::new(-r * libm::sin(a), r * libm::cos(a));
    for i in 0..n {
        let t0 = a0 + phi * i as f64;
        let t1 = t0 + phi;
        let (p0, p3) = (at(t0), at(t1));
        out.push(PathSeg::Cubic(CubicBez::new(p0, p0 + der(t0) * k, p3 - der(t1) * k, p3)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> SegPath {
        let pts = [Point::new(0.0, 0.0), Point::new(1.0, 0.0), Point::new(1.0, 1.0), Point::new(0.0, 1.0)];
        let segs = (0..4).map(|i| Seg::new(line(pts[i], pts[(i + 1) % 4]), (i == 2).then_some(0))).collect();
        SegPath::new(segs, true)
    }

    #[test]
    fn walking() {
        let p = square();
        assert_eq!(p.len, 4.0);
        let a = p.forward(Pos { seg: 0, off: 0.5 }, 1.0, false);
        assert_eq!(a, Pos { seg: 1, off: 0.5 });
        // skipping the cusp segment: 1.5 from 0.5 lands at the end of seg 1, before the cusp
        let b = p.forward(Pos { seg: 0, off: 0.5 }, 1.5, true);
        assert_eq!(b, Pos { seg: 1, off: 1.0 });
        let c = p.forward(Pos { seg: 0, off: 0.5 }, 1.75, true);
        assert_eq!(c, Pos { seg: 3, off: 0.25 });
        let d = p.backward(Pos { seg: 0, off: 0.25 }, 0.5);
        assert_eq!(d, Pos { seg: 3, off: 0.75 });
        assert!((p.between(Pos { seg: 0, off: 0.5 }, Pos { seg: 0, off: 0.5 }, true, false) - 4.0).abs() < 1e-12);
        assert!((p.between(Pos { seg: 0, off: 0.5 }, Pos { seg: 0, off: 0.5 }, true, true) - 3.0).abs() < 1e-12);
        assert!((p.between(Pos { seg: 3, off: 0.5 }, Pos { seg: 0, off: 0.5 }, false, false) - 1.0).abs() < 1e-12);
        let sl = p.slice(Pos { seg: 3, off: 0.5 }, Pos { seg: 0, off: 0.5 }, false);
        assert_eq!(sl.elements().len(), 3);
    }

    #[test]
    fn turn_back_inside_a_cubic() {
        // Both end tangents point right. A backwards control edge can
        // produce either a vertical tangent or a genuine reversal.
        let curve = |x| {
            let c = CubicBez::new((0., 0.), (1., 1.), (x, 2.), (x + 1., 3.));
            SegPath::new(alloc::vec![Seg::new(PathSeg::Cubic(c), None)], false)
        };
        let right = Vec2::new(1., 0.);
        let touch = curve(0.);
        assert!(!touch.turns_back(touch.start(), touch.end(), right));
        let bend = curve(-0.5);
        assert!(bend.turns_back(bend.start(), bend.end(), right));
        assert!(!bend.turns_back(bend.start(), bend.forward(bend.start(), 0.5, false), right));
    }

    #[test]
    fn arcs() {
        let mut out = Vec::new();
        arc_cubics(Point::ZERO, 2.0, 0.0, core::f64::consts::PI, &mut out);
        assert_eq!(out.len(), 2);
        let len: f64 = out.iter().map(|s| s.arclen(1e-9)).sum();
        assert!((len - 2.0 * core::f64::consts::PI).abs() < 1e-3);
    }
}
