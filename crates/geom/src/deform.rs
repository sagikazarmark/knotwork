//! Deformation: a warp `W: Point → Point` applied to the
//! Centrelines **before** Ribbon construction, so the Ribbons keep their Width
//! in the deformed frame; tangents (port directions, end frames) are mapped by
//! the warp's Jacobian.
//!
//! Built-in warps are defined on the undeformed drawing's frame (the
//! Scaffold's bounding box inflated by half a cell) in normalised coordinates
//! `(u, v) ∈ [0, 1]²`, `u` left → right, `v` top → bottom, so a preset works on
//! any Design. Any other warp plugs in through the [`Warp`] trait
//! ([`crate::LayoutBuilder::with_warp`]).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

use kurbo::{BezPath, CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathSeg, Point, Rect, Vec2};

use crate::centre::{Centreline, EndFrame, XPos};
use crate::path::{Pos, Seg, SegPath};

/// A deformation of the plane. `jacobian` returns the images of
/// the unit vectors `(∂W/∂x, ∂W/∂y)`; a tangent `t` maps to
/// `jx·t.x + jy·t.y`. Implementations must be deterministic.
pub trait Warp: Send + Sync {
    /// The image of a point.
    fn map(&self, p: Point) -> Point;
    /// The Jacobian at a point, by columns.
    fn jacobian(&self, p: Point) -> [Vec2; 2] {
        // Central differences (implementations override with the exact form).
        let h = 1e-4;
        let dx = (self.map(p + Vec2::new(h, 0.0)) - self.map(p - Vec2::new(h, 0.0))) / (2.0 * h);
        let dy = (self.map(p + Vec2::new(0.0, h)) - self.map(p - Vec2::new(0.0, h))) / (2.0 * h);
        [dx, dy]
    }
    /// A tangent mapped by the Jacobian.
    fn map_vec(&self, p: Point, v: Vec2) -> Vec2 {
        let [jx, jy] = self.jacobian(p);
        jx * v.x + jy * v.y
    }
}

/// An envelope: the frame mapped onto the Coons patch bounded by four cubic
/// curves, all in normalised frame coordinates. The corners are
/// top-left, top-right, bottom-right, bottom-left; `top` and `bottom` hold the
/// inner control points from left to right, `left` and `right` from top to
/// bottom. [`Envelope::identity`] maps the frame onto itself.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Envelope {
    /// Corners: top-left, top-right, bottom-right, bottom-left.
    pub corners: [[f64; 2]; 4],
    /// Inner control points of the top edge, left to right.
    pub top: [[f64; 2]; 2],
    /// Inner control points of the right edge, top to bottom.
    pub right: [[f64; 2]; 2],
    /// Inner control points of the bottom edge, left to right.
    pub bottom: [[f64; 2]; 2],
    /// Inner control points of the left edge, top to bottom.
    pub left: [[f64; 2]; 2],
}

impl Envelope {
    /// Corners and control points in one list.
    pub fn points(&self) -> [[f64; 2]; 12] {
        let (c, t, r, b, l) = (self.corners, self.top, self.right, self.bottom, self.left);
        [c[0], c[1], c[2], c[3], t[0], t[1], r[0], r[1], b[0], b[1], l[0], l[1]]
    }

    /// The frame itself.
    pub fn identity() -> Envelope {
        let t = 1.0 / 3.0;
        Envelope {
            corners: [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            top: [[t, 0.0], [2.0 * t, 0.0]],
            right: [[1.0, t], [1.0, 2.0 * t]],
            bottom: [[t, 1.0], [2.0 * t, 1.0]],
            left: [[0.0, t], [0.0, 2.0 * t]],
        }
    }

    /// Top and bottom bowed up by `amount` (a fraction of the height; negative
    /// bows down): the band arches.
    pub fn arch(amount: f64) -> Envelope {
        let mut e = Envelope::identity();
        let d = 4.0 / 3.0 * amount;
        for p in e.top.iter_mut().chain(e.bottom.iter_mut()) {
            p[1] -= d;
        }
        e
    }

    /// Top bowed up and bottom bowed down by `amount` (negative pinches the
    /// middle): the design swells.
    pub fn bulge(amount: f64) -> Envelope {
        let mut e = Envelope::identity();
        let d = 4.0 / 3.0 * amount;
        for p in &mut e.top {
            p[1] -= d;
        }
        for p in &mut e.bottom {
            p[1] += d;
        }
        e
    }

    /// The top edge narrowed by `amount` of the width at each side (negative
    /// narrows the bottom): a trapezoid, as a band seen in perspective.
    pub fn taper(amount: f64) -> Envelope {
        let mut e = Envelope::identity();
        let (a, b) = (amount.max(0.0), (-amount).max(0.0));
        e.corners = [[a, 0.0], [1.0 - a, 0.0], [1.0 - b, 1.0], [b, 1.0]];
        let lerp = |p: [f64; 2], q: [f64; 2], t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        let c = e.corners;
        e.top = [lerp(c[0], c[1], 1.0 / 3.0), lerp(c[0], c[1], 2.0 / 3.0)];
        e.right = [lerp(c[1], c[2], 1.0 / 3.0), lerp(c[1], c[2], 2.0 / 3.0)];
        e.bottom = [lerp(c[3], c[2], 1.0 / 3.0), lerp(c[3], c[2], 2.0 / 3.0)];
        e.left = [lerp(c[0], c[3], 1.0 / 3.0), lerp(c[0], c[3], 2.0 / 3.0)];
        e
    }
}

/// A flow field: displacements in mm at a `cols × rows` grid of nodes spread
/// evenly over the frame (row-major, top row first), interpolated with
/// Catmull–Rom splines so the warp and its Jacobian are continuous (flow-field
/// warp as data; any other field implements [`Warp`]).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FlowField {
    /// Nodes across (≥ 2).
    pub cols: u32,
    /// Nodes down (≥ 2).
    pub rows: u32,
    /// Displacement per node in mm.
    pub displacement_mm: Vec<[f64; 2]>,
}

impl FlowField {
    /// A sideways wave: `waves` periods down the frame, each node displaced
    /// horizontally by `amplitude_mm · sin(2π · waves · v)`, on a 9 × 17 grid.
    pub fn wave(amplitude_mm: f64, waves: f64) -> FlowField {
        let (cols, rows) = (9u32, 17u32);
        let mut d = Vec::with_capacity((cols * rows) as usize);
        for r in 0..rows {
            let v = f64::from(r) / f64::from(rows - 1);
            for _ in 0..cols {
                d.push([amplitude_mm * libm::sin(core::f64::consts::TAU * waves * v), 0.0]);
            }
        }
        FlowField { cols, rows, displacement_mm: d }
    }

    /// True when the grid is well formed.
    pub fn is_valid(&self) -> bool {
        self.cols >= 2
            && self.rows >= 2
            && self.displacement_mm.len() == (self.cols * self.rows) as usize
            && self.displacement_mm.iter().all(|d| d[0].is_finite() && d[1].is_finite())
    }
}

/// A Design-level deformation, carried by [`crate::Style::deformation`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Deformation {
    /// Coons-patch envelope.
    Envelope(Envelope),
    /// The frame bent into an annular sector (a cone's development: a straight
    /// band becomes a curved one): its horizontal centre line becomes an arc of
    /// the same length turning through `bend_deg` (positive arches up).
    Arc {
        /// Total turn of the centre line in degrees (−300..=300).
        bend_deg: f64,
    },
    /// A displacement field.
    Flow(FlowField),
}

impl Deformation {
    /// The warp of this deformation on a frame (mm).
    pub fn warp(&self, frame: Rect) -> FrameWarp {
        FrameWarp { def: self.clone(), frame }
    }

    /// True when it leaves every point where it is.
    pub fn is_identity(&self) -> bool {
        match self {
            Deformation::Envelope(e) => {
                // Within the 6 decimals a file keeps.
                let (a, b) = (e.points(), Envelope::identity().points());
                a.iter().zip(&b).all(|(p, q)| (p[0] - q[0]).abs() <= 1e-6 && (p[1] - q[1]).abs() <= 1e-6)
            }
            Deformation::Arc { bend_deg } => bend_deg.abs() < 1e-9,
            Deformation::Flow(f) => f.displacement_mm.iter().all(|d| d[0] == 0.0 && d[1] == 0.0),
        }
    }
}

/// A [`Deformation`] on a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameWarp {
    def: Deformation,
    frame: Rect,
}

fn cubic(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2], p3: [f64; 2]) -> CubicBez {
    CubicBez::new((p0[0], p0[1]), (p1[0], p1[1]), (p2[0], p2[1]), (p3[0], p3[1]))
}

/// Catmull–Rom weights and their derivatives at `t ∈ [0, 1]` for nodes −1..2.
fn cr(t: f64) -> ([f64; 4], [f64; 4]) {
    let (t2, t3) = (t * t, t * t * t);
    let w = [
        0.5 * (-t3 + 2.0 * t2 - t),
        0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
        0.5 * (-3.0 * t3 + 4.0 * t2 + t),
        0.5 * (t3 - t2),
    ];
    let d = [
        0.5 * (-3.0 * t2 + 4.0 * t - 1.0),
        0.5 * (9.0 * t2 - 10.0 * t),
        0.5 * (-9.0 * t2 + 8.0 * t + 1.0),
        0.5 * (3.0 * t2 - 2.0 * t),
    ];
    (w, d)
}

impl FrameWarp {
    fn norm(&self, p: Point) -> (f64, f64) {
        let f = self.frame;
        ((p.x - f.x0) / f.width().max(1e-9), (p.y - f.y0) / f.height().max(1e-9))
    }

    /// (position, ∂/∂u, ∂/∂v) in normalised coordinates of the envelope.
    fn coons(e: &Envelope, u: f64, v: f64) -> (Point, Vec2, Vec2) {
        let c = e.corners;
        let top = cubic(c[0], e.top[0], e.top[1], c[1]);
        let bottom = cubic(c[3], e.bottom[0], e.bottom[1], c[2]);
        let left = cubic(c[0], e.left[0], e.left[1], c[3]);
        let right = cubic(c[1], e.right[0], e.right[1], c[2]);
        let pt = |q: [f64; 2]| Vec2::new(q[0], q[1]);
        let (p00, p10, p11, p01) = (pt(c[0]), pt(c[1]), pt(c[2]), pt(c[3]));
        let (t, b, l, r) =
            (top.eval(u).to_vec2(), bottom.eval(u).to_vec2(), left.eval(v).to_vec2(), right.eval(v).to_vec2());
        let (dt, db) = (top.deriv().eval(u).to_vec2(), bottom.deriv().eval(u).to_vec2());
        let (dl, dr) = (left.deriv().eval(v).to_vec2(), right.deriv().eval(v).to_vec2());
        let bil = p00 * ((1.0 - u) * (1.0 - v)) + p10 * (u * (1.0 - v)) + p01 * ((1.0 - u) * v) + p11 * (u * v);
        let s = t * (1.0 - v) + b * v + l * (1.0 - u) + r * u - bil;
        let du = dt * (1.0 - v) + db * v - l + r - ((p10 - p00) * (1.0 - v) + (p11 - p01) * v);
        let dv = b - t + dl * (1.0 - u) + dr * u - ((p01 - p00) * (1.0 - u) + (p11 - p10) * u);
        (s.to_point(), du, dv)
    }

    /// Displacement and its derivatives (per normalised unit) of a flow field.
    fn flow(f: &FlowField, u: f64, v: f64) -> (Vec2, Vec2, Vec2) {
        if !f.is_valid() {
            return (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO);
        }
        let (cols, rows) = (f.cols as i64, f.rows as i64);
        let (x, y) = (u.clamp(0.0, 1.0) * (cols - 1) as f64, v.clamp(0.0, 1.0) * (rows - 1) as f64);
        let (i, j) = ((libm::floor(x) as i64).min(cols - 2), (libm::floor(y) as i64).min(rows - 2));
        let (wx, dx) = cr(x - i as f64);
        let (wy, dy) = cr(y - j as f64);
        let node = |a: i64, b: i64| {
            let d = f.displacement_mm[(b.clamp(0, rows - 1) * cols + a.clamp(0, cols - 1)) as usize];
            Vec2::new(d[0], d[1])
        };
        let (mut s, mut su, mut sv) = (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO);
        for (b, (wyb, dyb)) in wy.iter().zip(dy.iter()).enumerate() {
            for (a, (wxa, dxa)) in wx.iter().zip(dx.iter()).enumerate() {
                let n = node(i + a as i64 - 1, j + b as i64 - 1);
                s += n * (wxa * wyb);
                su += n * (dxa * wyb * (cols - 1) as f64);
                sv += n * (wxa * dyb * (rows - 1) as f64);
            }
        }
        (s, su, sv)
    }
}

impl Warp for FrameWarp {
    fn map(&self, p: Point) -> Point {
        let f = self.frame;
        match &self.def {
            Deformation::Envelope(e) => {
                let (u, v) = self.norm(p);
                let (s, _, _) = FrameWarp::coons(e, u, v);
                Point::new(f.x0 + s.x * f.width(), f.y0 + s.y * f.height())
            }
            Deformation::Arc { bend_deg } => {
                let phi = bend_deg.clamp(-300.0, 300.0).to_radians();
                if phi.abs() < 1e-9 {
                    return p;
                }
                let c = f.center();
                let r0 = f.width() / phi;
                let th = (p.x - c.x) / r0;
                let r = r0 + (c.y - p.y);
                Point::new(c.x + r * libm::sin(th), c.y + r0 - r * libm::cos(th))
            }
            Deformation::Flow(ff) => {
                let (u, v) = self.norm(p);
                let (d, _, _) = FrameWarp::flow(ff, u, v);
                p + d
            }
        }
    }

    fn jacobian(&self, p: Point) -> [Vec2; 2] {
        let f = self.frame;
        let (w, h) = (f.width().max(1e-9), f.height().max(1e-9));
        match &self.def {
            Deformation::Envelope(e) => {
                let (u, v) = self.norm(p);
                let (_, du, dv) = FrameWarp::coons(e, u, v);
                // d/dx = d/du / w, then scaled back to mm by (w, h).
                [Vec2::new(du.x, du.y * h / w), Vec2::new(dv.x * w / h, dv.y)]
            }
            Deformation::Arc { bend_deg } => {
                let phi = bend_deg.clamp(-300.0, 300.0).to_radians();
                if phi.abs() < 1e-9 {
                    return [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)];
                }
                let c = f.center();
                let r0 = f.width() / phi;
                let th = (p.x - c.x) / r0;
                let r = r0 + (c.y - p.y);
                let (s, co) = (libm::sin(th), libm::cos(th));
                [Vec2::new(co, s) * (r / r0), Vec2::new(-s, co)]
            }
            Deformation::Flow(ff) => {
                let (u, v) = self.norm(p);
                let (_, du, dv) = FrameWarp::flow(ff, u, v);
                [Vec2::new(1.0, 0.0) + du / w, Vec2::new(0.0, 1.0) + dv / h]
            }
        }
    }
}

/// A shared warp, as the layout holds it.
#[derive(Clone)]
pub(crate) struct SharedWarp(pub Arc<dyn Warp>);

impl fmt::Debug for SharedWarp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Warp")
    }
}

/// Longest centreline stretch mapped by one cubic (mm).
const WARP_STEP_MM: f64 = 1.5;

/// The cubic of a warped sub-segment `seg(t0..t1)`: Hermite with the
/// Jacobian-mapped derivatives.
fn warp_piece(w: &dyn Warp, seg: &PathSeg, t0: f64, t1: f64) -> PathSeg {
    let d = |t: f64| match seg {
        PathSeg::Line(l) => l.p1 - l.p0,
        PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
        PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
    };
    let (a, b) = (seg.eval(t0), seg.eval(t1));
    let (wa, wb) = (w.map(a), w.map(b));
    let k = (t1 - t0) / 3.0;
    let (ta, tb) = (w.map_vec(a, d(t0)) * k, w.map_vec(b, d(t1)) * k);
    PathSeg::Cubic(CubicBez::new(wa, wa + ta, wb - tb, wb))
}

/// Pieces a segment is split into for warping.
fn pieces_of(seg: &Seg) -> usize {
    (libm::ceil(seg.len / WARP_STEP_MM) as usize).clamp(1, 512)
}

/// Warps a path (e.g. an underlay or a glyph): every segment is split into
/// stretches of at most 1.5 mm mapped as Hermite cubics with Jacobian-mapped
/// derivatives.
pub fn warp_path(path: &BezPath, w: &dyn Warp) -> BezPath {
    let mut res = BezPath::new();
    let mut start = Point::ZERO;
    let mut cur = Point::ZERO;
    for el in path.elements() {
        let seg = match *el {
            kurbo::PathEl::MoveTo(p) => {
                res.move_to(w.map(p));
                (start, cur) = (p, p);
                continue;
            }
            kurbo::PathEl::ClosePath => {
                if (cur - start).hypot() > 1e-12 {
                    let l = PathSeg::Line(kurbo::Line::new(cur, start));
                    push_warped(&mut res, w, &l);
                }
                res.close_path();
                cur = start;
                continue;
            }
            kurbo::PathEl::LineTo(p) => PathSeg::Line(kurbo::Line::new(cur, p)),
            kurbo::PathEl::QuadTo(a, p) => PathSeg::Quad(kurbo::QuadBez::new(cur, a, p)),
            kurbo::PathEl::CurveTo(a, b, p) => PathSeg::Cubic(CubicBez::new(cur, a, b, p)),
        };
        push_warped(&mut res, w, &seg);
        cur = seg.end();
    }
    res
}

fn push_warped(out: &mut BezPath, w: &dyn Warp, seg: &PathSeg) {
    let n = pieces_of(&Seg::new(*seg, None));
    for k in 0..n {
        if let PathSeg::Cubic(c) = warp_piece(w, seg, k as f64 / n as f64, (k + 1) as f64 / n as f64) {
            out.curve_to(c.p1, c.p2, c.p3);
        }
    }
}

/// A Centreline mapped through a warp: segments split and mapped as
/// cubics, crossing positions, directions and end frames carried over.
#[cfg(test)]
pub(crate) fn warp_centreline(cl: Centreline, w: &dyn Warp) -> Centreline {
    let path = &cl.path;
    // New segments, and per old segment the first new index and piece count.
    let mut segs = Vec::new();
    let mut first = Vec::with_capacity(path.n());
    for sg in &path.segs {
        let n = pieces_of(sg);
        first.push((segs.len(), n));
        for k in 0..n {
            let ps = warp_piece(w, &sg.seg, k as f64 / n as f64, (k + 1) as f64 / n as f64);
            segs.push(Seg::new(ps, sg.cusp));
        }
    }
    let new = SegPath::new(segs, path.closed);
    let map_pos = |p: Pos| -> Pos {
        let sg = &path.segs[p.seg];
        let t = sg.param(p.off);
        let (f, n) = first[p.seg];
        let x = t * n as f64;
        let k = (libm::floor(x) as usize).min(n - 1);
        let lt = (x - k as f64).clamp(0.0, 1.0);
        let ns = &new.segs[f + k];
        let off = if lt <= 0.0 {
            0.0
        } else if lt >= 1.0 {
            ns.len
        } else {
            ns.seg.subsegment(0.0..lt).arclen(1e-6)
        };
        Pos { seg: f + k, off }
    };
    let crossings = cl
        .crossings
        .iter()
        .map(|x| {
            let pos = map_pos(x.pos);
            let dir = w.map_vec(x.at, x.dir);
            let l = dir.hypot();
            XPos { pos, at: new.point(pos), dir: if l > 1e-12 { dir / l } else { x.dir }, ..*x }
        })
        .collect();
    let ends = cl.ends.map(|e| {
        e.map(|e| {
            let out = w.map_vec(e.at, e.out);
            let l = out.hypot();
            EndFrame { at: w.map(e.at), out: if l > 1e-12 { out / l } else { e.out }, kind: e.kind }
        })
    });
    Centreline { path: new, crossings, caps: cl.caps, ends }
}

/// Warps one sub-segment or Crossing per unit. Cumulative lengths keep the
/// reference's addition order; no whole-Strand pass is hidden in `finish`.
pub(crate) struct WarpBuild {
    cl: Centreline,
    path: SegPath,
    first: Vec<(usize, usize)>,
    crossings: Vec<XPos>,
    next: usize,
    piece: usize,
    mapping: bool,
}

impl WarpBuild {
    pub(crate) fn new(cl: Centreline) -> Self {
        Self {
            path: SegPath::new(Vec::new(), cl.path.closed),
            cl,
            first: Vec::new(),
            crossings: Vec::new(),
            next: 0,
            piece: 0,
            mapping: false,
        }
    }

    pub(crate) fn step(&mut self, w: &dyn Warp, budget: usize) -> bool {
        for _ in 0..budget.max(1) {
            if !self.mapping {
                let Some(sg) = self.cl.path.segs.get(self.next) else {
                    self.mapping = true;
                    self.next = 0;
                    continue;
                };
                let n = pieces_of(sg);
                if self.piece == 0 {
                    self.first.push((self.path.n(), n));
                }
                let k = self.piece;
                let ps = warp_piece(w, &sg.seg, k as f64 / n as f64, (k + 1) as f64 / n as f64);
                let seg = Seg::new(ps, sg.cusp);
                self.path.cum.push(self.path.len);
                self.path.len += seg.len;
                self.path.segs.push(seg);
                self.piece += 1;
                if self.piece == n {
                    self.next += 1;
                    self.piece = 0;
                }
            } else if let Some(x) = self.cl.crossings.get(self.next) {
                let sg = &self.cl.path.segs[x.pos.seg];
                let t = sg.param(x.pos.off);
                let (f, n) = self.first[x.pos.seg];
                let xx = t * n as f64;
                let k = (libm::floor(xx) as usize).min(n - 1);
                let lt = (xx - k as f64).clamp(0.0, 1.0);
                let ns = &self.path.segs[f + k];
                let off = if lt <= 0.0 {
                    0.0
                } else if lt >= 1.0 {
                    ns.len
                } else {
                    ns.seg.subsegment(0.0..lt).arclen(1e-6)
                };
                let pos = Pos { seg: f + k, off };
                let dir = w.map_vec(x.at, x.dir);
                let l = dir.hypot();
                self.crossings.push(XPos {
                    pos,
                    at: self.path.point(pos),
                    dir: if l > 1e-12 { dir / l } else { x.dir },
                    ..*x
                });
                self.next += 1;
            } else {
                return true;
            }
        }
        false
    }

    pub(crate) fn finish(self, w: &dyn Warp) -> Centreline {
        let ends = self.cl.ends.map(|e| {
            e.map(|e| {
                let out = w.map_vec(e.at, e.out);
                let l = out.hypot();
                EndFrame { at: w.map(e.at), out: if l > 1e-12 { out / l } else { e.out }, kind: e.kind }
            })
        });
        Centreline { path: self.path, crossings: self.crossings, caps: self.cl.caps, ends }
    }
}

/// The frame the built-in warps are defined on: the embedded Scaffold's
/// bounding box inflated by half a cell.
pub(crate) fn warp_frame(points: &[Point], cell_mm: f64) -> Rect {
    let mut r: Option<Rect> = None;
    for p in points {
        let q = Rect::from_points(*p, *p);
        r = Some(r.map_or(q, |r| r.union(q)));
    }
    let r = r.unwrap_or(Rect::ZERO);
    r.inflate(0.5 * cell_mm, 0.5 * cell_mm)
}

/// The number of probe points (on a 16 × 16 grid over `frame`) where the warp
/// folds (non-positive Jacobian determinant).
pub(crate) fn folds(w: &dyn Warp, frame: Rect) -> u32 {
    let mut n = 0;
    for j in 0..=16 {
        for i in 0..=16 {
            let p = Point::new(
                frame.x0 + frame.width() * f64::from(i) / 16.0,
                frame.y0 + frame.height() * f64::from(j) / 16.0,
            );
            let [a, b] = w.jacobian(p);
            if a.cross(b) <= 1e-9 {
                n += 1;
            }
        }
    }
    n
}
