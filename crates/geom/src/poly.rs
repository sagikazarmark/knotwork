//! Polygons and polygon Booleans at a fixed integer scale.
//!
//! [`Polys`] is a multi-polygon with holes in millimetres. Every Boolean goes
//! through the [`Booleans`] trait; the shipped backend, [`IntOverlay`], rounds
//! coordinates to an integer grid of `Tolerances::boolean_scale` (1 µm) and runs
//! `i_overlay` on `i32` coordinates, so results are exact on that grid and
//! identical on every platform. Coordinates must stay within ±1 000 m.
//!
//! **Orientation.** Results are normalised: every outer contour has a positive
//! shoelace area `½·Σ(xᵢ·yᵢ₊₁ − xᵢ₊₁·yᵢ)` in the stored coordinates (counter-
//! clockwise in the mathematical sense, i.e. *clockwise on screen* with +y
//! down) and every hole a negative one. Contours are implicitly closed: the
//! first point is not repeated at the end.

use alloc::vec::Vec;

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay::Overlay;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::i_float::int::angle::Angle;
use i_overlay::i_float::int::point::IntPoint;
use i_overlay::mesh::int::arc::ArcOptions;
use i_overlay::mesh::int::outline::offset::IntOutlineOffset;
use i_overlay::mesh::int::stroke::offset::IntStrokeOffset;
use i_overlay::mesh::int::style::{IntLineCap, IntLineJoin, IntOutlineStyle, IntStrokeStyle};
use kurbo::{BezPath, PathEl, Point, Rect};

use crate::Tolerances;
use crate::grid::BoxGrid;

/// One polygon: an outer contour and its holes, in mm (see the module docs for
/// orientation and closure).
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Polygon {
    /// Outer contour (positive shoelace area).
    pub outer: Vec<Point>,
    /// Holes (negative shoelace area each).
    pub holes: Vec<Vec<Point>>,
}

/// A multi-polygon with holes in mm — the operand of every Boolean.
///
/// After any Boolean the polygons are disjoint and each one is connected (two
/// polygons may touch at isolated points only).
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Polys {
    /// The polygons.
    pub polygons: Vec<Polygon>,
}

/// Signed shoelace area of a closed contour (first point not repeated).
pub(crate) fn contour_area(c: &[Point]) -> f64 {
    let n = c.len();
    if n < 3 {
        return 0.0;
    }
    let o = c[0];
    let mut a = 0.0;
    for i in 1..n - 1 {
        a += (c[i] - o).cross(c[i + 1] - o);
    }
    0.5 * a
}

/// Area moment (Σ of signed triangle area × centroid) of a contour, about `o`.
fn contour_moment(c: &[Point], o: Point) -> (f64, kurbo::Vec2) {
    let n = c.len();
    let mut a = 0.0;
    let mut m = kurbo::Vec2::ZERO;
    if n < 3 {
        return (0.0, m);
    }
    for i in 0..n {
        let (p, q) = (c[i] - o, c[(i + 1) % n] - o);
        let t = 0.5 * p.cross(q);
        a += t;
        m += (p + q) * (t / 3.0);
    }
    (a, m)
}

/// Even-odd point-in-contour test.
pub(crate) fn in_contour(c: &[Point], p: Point) -> bool {
    let n = c.len();
    let mut inside = false;
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (c[i], c[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Even-odd point-in-contour test on a closed contour (first point not
/// repeated) — the one test render and fab share, so that a point is inside
/// the same contours everywhere.
pub fn contour_contains(c: &[Point], p: Point) -> bool {
    in_contour(c, p)
}

/// Containment depth of every probe among the contours: `depth[i]` is the
/// number of contours other than the `i`-th that contain `probes[i]` (even-odd,
/// [`contour_contains`]). A probe is tested against a contour's edges only when
/// it lies within the contour's bounding box (a point outside the box is
/// outside the contour), so nested windows cost their count squared in box
/// tests, not in edge tests.
///
/// `contours` and `probes` have the same length; a probe for an empty contour
/// is still counted against the others.
pub fn nesting_depths(contours: &[&[Point]], probes: &[Point]) -> Vec<usize> {
    debug_assert_eq!(contours.len(), probes.len());
    let boxes: Vec<Option<Rect>> = contours.iter().map(|c| contour_bounds(c)).collect();
    probes
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            boxes
                .iter()
                .enumerate()
                .filter(|&(j, b)| j != i && b.is_some_and(|b| b.contains(p)) && in_contour(contours[j], p))
                .count()
        })
        .collect()
}

pub(crate) fn contour_bounds(c: &[Point]) -> Option<Rect> {
    let first = *c.first()?;
    Some(c.iter().fold(Rect::from_points(first, first), |r, p| r.union_pt(*p)))
}

/// True when `p` is inside the polygon's outer contour and outside every hole,
/// the holes looked up on `holes` (a [`BoxGrid`] of their bounds) rather than
/// each tested — [`Polygon::contains`] for a polygon with thousands of holes.
pub(crate) fn polygon_contains_indexed(g: &Polygon, holes: &BoxGrid, p: Point) -> bool {
    in_contour(&g.outer, p) && !holes.at(p).into_iter().any(|h| in_contour(&g.holes[h], p))
}

impl Polygon {
    /// A rectangle (outer contour only).
    pub fn from_rect(r: Rect) -> Polygon {
        let r = r.abs();
        Polygon {
            outer: alloc::vec![
                Point::new(r.x0, r.y0),
                Point::new(r.x1, r.y0),
                Point::new(r.x1, r.y1),
                Point::new(r.x0, r.y1)
            ],
            holes: Vec::new(),
        }
    }

    /// Area in mm² (outer minus holes; orientation-independent).
    pub fn area(&self) -> f64 {
        contour_area(&self.outer).abs() - self.holes.iter().map(|h| contour_area(h).abs()).sum::<f64>()
    }

    /// Area centroid (may lie outside a non-convex polygon); the outer
    /// contour's first point when the area is zero.
    pub fn centroid(&self) -> Point {
        let Some(&o) = self.outer.first() else { return Point::ZERO };
        let sign = |c: &[Point]| if contour_area(c) < 0.0 { -1.0 } else { 1.0 };
        let (mut a, mut m) = contour_moment(&self.outer, o);
        let s = sign(&self.outer);
        a *= s;
        m *= s;
        for h in &self.holes {
            let (ha, hm) = contour_moment(h, o);
            let s = sign(h);
            a -= ha * s;
            m -= hm * s;
        }
        if a.abs() < 1e-18 { o } else { o + m / a }
    }

    /// True when `p` is inside the outer contour and outside every hole.
    pub fn contains(&self, p: Point) -> bool {
        in_contour(&self.outer, p) && !self.holes.iter().any(|h| in_contour(h, p))
    }

    /// Bounding box of the outer contour (`None` when empty).
    pub fn bounds(&self) -> Option<Rect> {
        contour_bounds(&self.outer)
    }

    /// All contours, outer first.
    pub fn contours(&self) -> impl Iterator<Item = &Vec<Point>> {
        core::iter::once(&self.outer).chain(&self.holes)
    }

    /// Closed polyline sub-paths, outer contour first, then holes.
    pub fn to_bezpath(&self) -> BezPath {
        let mut p = BezPath::new();
        for c in self.contours() {
            push_contour(&mut p, c);
        }
        p
    }
}

fn push_contour(p: &mut BezPath, c: &[Point]) {
    if c.len() < 3 {
        return;
    }
    p.move_to(c[0]);
    for q in &c[1..] {
        p.line_to(*q);
    }
    p.close_path();
}

impl Polys {
    /// No polygons.
    pub fn new() -> Polys {
        Polys::default()
    }

    /// One rectangle.
    pub fn from_rect(r: Rect) -> Polys {
        Polys { polygons: alloc::vec![Polygon::from_rect(r)] }
    }

    /// The area a path encloses under the non-zero fill rule (each sub-path is
    /// a closed contour), flattened within `tol.flatten_mm` and normalised
    /// through [`IntOverlay`].
    pub fn from_path(path: &BezPath, tol: &Tolerances) -> Polys {
        IntOverlay::new(tol).normalise(&path_contours(path, tol.flatten_mm))
    }

    /// The area enclosed by closed contours under the non-zero fill rule,
    /// normalised through [`IntOverlay`].
    pub fn from_contours(contours: &[Vec<Point>], tol: &Tolerances) -> Polys {
        IntOverlay::new(tol).normalise(contours)
    }

    /// True when there is no polygon.
    pub fn is_empty(&self) -> bool {
        self.polygons.is_empty()
    }

    /// Number of polygons.
    pub fn len(&self) -> usize {
        self.polygons.len()
    }

    /// Total area in mm².
    pub fn area(&self) -> f64 {
        self.polygons.iter().map(Polygon::area).sum()
    }

    /// Bounding box (`None` when empty).
    pub fn bounds(&self) -> Option<Rect> {
        self.polygons.iter().filter_map(Polygon::bounds).reduce(|a, b| a.union(b))
    }

    /// True when `p` is inside one of the polygons.
    pub fn contains(&self, p: Point) -> bool {
        self.polygons.iter().any(|g| g.contains(p))
    }

    /// Number of holes over all polygons.
    pub fn hole_count(&self) -> usize {
        self.polygons.iter().map(|g| g.holes.len()).sum()
    }

    /// All polygons as one compound path of closed polylines (fill with either
    /// rule: holes are oriented against their outer contours).
    pub fn to_bezpath(&self) -> BezPath {
        let mut p = BezPath::new();
        for g in &self.polygons {
            for c in g.contours() {
                push_contour(&mut p, c);
            }
        }
        p
    }

    /// `self ∪ other` with the default backend.
    pub fn union(&self, other: &Polys) -> Polys {
        IntOverlay::default().union(self, other)
    }

    /// `self ∖ other` with the default backend.
    pub fn difference(&self, other: &Polys) -> Polys {
        IntOverlay::default().difference(self, other)
    }

    /// `self ∩ other` with the default backend.
    pub fn intersection(&self, other: &Polys) -> Polys {
        IntOverlay::default().intersection(self, other)
    }

    /// Round-joined offset by `d_mm` (positive grows) with the default backend.
    pub fn buffer(&self, d_mm: f64) -> Polys {
        IntOverlay::default().buffer(self, d_mm)
    }
}

impl From<Polygon> for Polys {
    fn from(p: Polygon) -> Polys {
        Polys { polygons: alloc::vec![p] }
    }
}

/// Flattened closed contours of every sub-path (closing point dropped).
pub(crate) fn path_contours(path: &BezPath, tol: f64) -> Vec<Vec<Point>> {
    let mut out: Vec<Vec<Point>> = Vec::new();
    let mut cur: Vec<Point> = Vec::new();
    kurbo::flatten(path.iter(), tol.max(1e-6), |el| match el {
        PathEl::MoveTo(p) => {
            if cur.len() >= 3 {
                out.push(core::mem::take(&mut cur));
            }
            cur.clear();
            cur.push(p);
        }
        PathEl::LineTo(p) => cur.push(p),
        PathEl::ClosePath => {
            if cur.len() >= 3 {
                out.push(core::mem::take(&mut cur));
            }
            cur.clear();
        }
        _ => {}
    });
    if cur.len() >= 3 {
        out.push(cur);
    }
    for c in &mut out {
        if c.len() > 1 && c.first() == c.last() {
            c.pop();
        }
    }
    out
}

/// Polygon Booleans and buffers. Implementations must be
/// deterministic and return normalised [`Polys`] (see the module docs).
pub trait Booleans {
    /// `a ∪ b`.
    fn union(&self, a: &Polys, b: &Polys) -> Polys;
    /// `a ∖ b`.
    fn difference(&self, a: &Polys, b: &Polys) -> Polys;
    /// `a ∩ b`.
    fn intersection(&self, a: &Polys, b: &Polys) -> Polys;
    /// Offset by `d_mm` with round joins: positive grows outer contours and
    /// shrinks holes, negative the reverse.
    fn buffer(&self, p: &Polys, d_mm: f64) -> Polys;
    /// The union of many operands (the default folds [`Self::union`]).
    fn union_all(&self, parts: &[Polys]) -> Polys {
        parts.iter().fold(Polys::new(), |acc, p| self.union(&acc, p))
    }
}

/// The `i_overlay` backend of [`Booleans`]: `i32` coordinates on a grid of
/// `scale_mm` (default 1 µm), round joins flattened within `flatten_mm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntOverlay {
    /// Grid step in mm (`Tolerances::boolean_scale`).
    pub scale_mm: f64,
    /// Chord tolerance of round joins in mm (`Tolerances::flatten_mm`).
    pub flatten_mm: f64,
}

impl Default for IntOverlay {
    fn default() -> Self {
        IntOverlay::new(&Tolerances::default())
    }
}

type IContour = Vec<IntPoint<i32>>;
type IShape = Vec<IContour>;

/// Largest |coordinate| on the integer grid (i_overlay's i32 safe range is 2³⁰).
const INT_LIMIT: f64 = (1u32 << 29) as f64;

impl IntOverlay {
    /// The backend for a set of tolerances.
    pub fn new(tol: &Tolerances) -> IntOverlay {
        let scale_mm = if tol.boolean_scale.is_finite() && tol.boolean_scale > 0.0 { tol.boolean_scale } else { 1e-3 };
        let flatten_mm = if tol.flatten_mm.is_finite() && tol.flatten_mm > 0.0 { tol.flatten_mm } else { 0.02 };
        IntOverlay { scale_mm, flatten_mm }
    }

    fn grid(&self, v: f64) -> i32 {
        let q = libm::round(v / self.scale_mm);
        if q.is_nan() { 0 } else { q.clamp(-INT_LIMIT, INT_LIMIT) as i32 }
    }

    fn contour_int(&self, c: &[Point]) -> IContour {
        let mut out: IContour = Vec::with_capacity(c.len());
        for p in c {
            let q = IntPoint::new(self.grid(p.x), self.grid(p.y));
            if out.last() != Some(&q) {
                out.push(q);
            }
        }
        while out.len() > 1 && out.first() == out.last() {
            out.pop();
        }
        out
    }

    fn polys_int(&self, p: &Polys) -> Vec<IShape> {
        p.polygons
            .iter()
            .map(|g| g.contours().map(|c| self.contour_int(c)).filter(|c| c.len() >= 3).collect::<IShape>())
            .filter(|s| !s.is_empty())
            .collect()
    }

    fn polys_of(&self, shapes: Vec<IShape>) -> Polys {
        let k = self.scale_mm;
        let pt = |q: &IntPoint<i32>| Point::new(f64::from(q.x) * k, f64::from(q.y) * k);
        let polygons = shapes
            .into_iter()
            .filter_map(|s| {
                let mut it = s.into_iter();
                let outer: Vec<Point> = it.next()?.iter().map(pt).collect();
                let holes = it.map(|h| h.iter().map(pt).collect()).collect();
                Some(Polygon { outer, holes })
            })
            .filter(|g| g.outer.len() >= 3)
            .collect();
        Polys { polygons }
    }

    /// The non-zero area of arbitrary closed contours, normalised.
    pub fn normalise(&self, contours: &[Vec<Point>]) -> Polys {
        let ic: Vec<IContour> = contours.iter().map(|c| self.contour_int(c)).filter(|c| c.len() >= 3).collect();
        if ic.is_empty() {
            return Polys::new();
        }
        let out = Overlay::from_subj(&ic).overlay(OverlayRule::Subject, FillRule::NonZero);
        self.polys_of(out)
    }

    /// [`Self::normalise`] under the even-odd rule (Zoomorph glyphs, whose
    /// details are holes whatever their orientation).
    pub(crate) fn normalise_even_odd(&self, contours: &[Vec<Point>]) -> Polys {
        let ic: Vec<IContour> = contours.iter().map(|c| self.contour_int(c)).filter(|c| c.len() >= 3).collect();
        if ic.is_empty() {
            return Polys::new();
        }
        let out = Overlay::from_subj(&ic).overlay(OverlayRule::Subject, FillRule::EvenOdd);
        self.polys_of(out)
    }

    fn binary(&self, a: &Polys, b: &Polys, rule: OverlayRule) -> Polys {
        let (ia, ib) = (self.polys_int(a), self.polys_int(b));
        if ia.is_empty() && ib.is_empty() {
            return Polys::new();
        }
        let out = Overlay::from_subj_and_clip(&ia, &ib).overlay(rule, FillRule::NonZero);
        self.polys_of(out)
    }

    /// Round-join arc step for radius `r_mm` within `tol`.
    fn arc(&self, r_mm: f64, tol: f64) -> ArcOptions {
        let r = r_mm.abs().max(1e-9);
        let c = (1.0 - tol / r).clamp(-1.0, 1.0);
        let step = 2.0 * libm::acos(c);
        let bits = (step / core::f64::consts::TAU * 4_294_967_296.0).clamp(1.0, 4_294_967_295.0) as u32;
        ArcOptions { max_step: Angle::from_bits(bits), ..ArcOptions::default() }
    }

    /// A butt-capped, round-joined stroke of an open polyline with half-width
    /// `r_mm` (the shape of a Painted halo); joins within
    /// `flatten_mm / 10`, so strokes of nearby widths nest.
    pub fn stroke(&self, polyline: &[Point], r_mm: f64) -> Polys {
        let ic = self.contour_int(polyline);
        let rr = self.grid(r_mm.abs());
        if ic.len() < 2 || rr < 1 {
            return Polys::new();
        }
        let style = IntStrokeStyle::new(2 * rr)
            .line_join(IntLineJoin::Round(self.arc(r_mm, 0.1 * self.flatten_mm)))
            .start_cap(IntLineCap::Butt)
            .end_cap(IntLineCap::Butt);
        match ic.stroke(&style, false) {
            Ok(s) => self.polys_of(s),
            Err(_) => Polys::new(),
        }
    }
}

impl Booleans for IntOverlay {
    fn union(&self, a: &Polys, b: &Polys) -> Polys {
        self.binary(a, b, OverlayRule::Union)
    }

    fn difference(&self, a: &Polys, b: &Polys) -> Polys {
        if a.is_empty() {
            return Polys::new();
        }
        self.binary(a, b, OverlayRule::Difference)
    }

    fn intersection(&self, a: &Polys, b: &Polys) -> Polys {
        if a.is_empty() || b.is_empty() {
            return Polys::new();
        }
        self.binary(a, b, OverlayRule::Intersect)
    }

    fn buffer(&self, p: &Polys, d_mm: f64) -> Polys {
        let ip = self.polys_int(p);
        if ip.is_empty() || !d_mm.is_finite() {
            return Polys::new();
        }
        let style =
            IntOutlineStyle::new(self.grid(d_mm)).line_join(IntLineJoin::Round(self.arc(d_mm, self.flatten_mm)));
        match ip.outline(&style) {
            Ok(s) => self.polys_of(s),
            Err(_) => Polys::new(),
        }
    }

    fn union_all(&self, parts: &[Polys]) -> Polys {
        let shapes: Vec<IShape> = parts.iter().flat_map(|p| self.polys_int(p)).collect();
        if shapes.is_empty() {
            return Polys::new();
        }
        let out = Overlay::from_subj(&shapes).overlay(OverlayRule::Subject, FillRule::NonZero);
        self.polys_of(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sq(x: f64, y: f64, s: f64) -> Polys {
        Polys::from_rect(Rect::new(x, y, x + s, y + s))
    }

    #[test]
    fn nesting_depths_match_the_unfiltered_count() {
        // Squares nested three deep, a neighbour, a degenerate contour and an
        // empty one; probes at first vertices (on boundaries) and inside.
        let ring = |x: f64, y: f64, s: f64| Polygon::from_rect(Rect::new(x, y, x + s, y + s)).outer;
        let contours: Vec<Vec<Point>> = alloc::vec![
            ring(0.0, 0.0, 30.0),
            ring(5.0, 5.0, 20.0),
            ring(10.0, 10.0, 10.0),
            ring(40.0, 0.0, 10.0),
            alloc::vec![Point::new(12.0, 12.0), Point::new(12.0, 12.0)],
            Vec::new(),
        ];
        let probes: Vec<Point> = alloc::vec![
            Point::new(0.0, 0.0),
            Point::new(5.0, 5.0),
            Point::new(10.0, 10.0),
            Point::new(40.0, 0.0),
            Point::new(12.0, 12.0),
            Point::new(f64::NAN, f64::NAN),
        ];
        let slices: Vec<&[Point]> = contours.iter().map(Vec::as_slice).collect();
        let reference: Vec<usize> = (0..contours.len())
            .map(|i| (0..contours.len()).filter(|&j| j != i && in_contour(&contours[j], probes[i])).count())
            .collect();
        assert_eq!(nesting_depths(&slices, &probes), reference);
        assert_eq!(reference, [0, 1, 2, 0, 3, 0]);
        assert!(contour_contains(&contours[0], Point::new(1.0, 1.0)));
        assert!(!contour_contains(&contours[0], Point::new(31.0, 1.0)));
    }

    #[test]
    fn booleans_on_squares() {
        let b = IntOverlay::default();
        let a = sq(0.0, 0.0, 10.0);
        let c = sq(5.0, 5.0, 10.0);
        assert!((b.union(&a, &c).area() - 175.0).abs() < 1e-9);
        assert!((b.intersection(&a, &c).area() - 25.0).abs() < 1e-9);
        assert!((b.difference(&a, &c).area() - 75.0).abs() < 1e-9);
        let ring = b.difference(&sq(0.0, 0.0, 10.0), &sq(2.0, 2.0, 6.0));
        assert_eq!(ring.len(), 1);
        assert_eq!(ring.polygons[0].holes.len(), 1);
        assert!(contour_area(&ring.polygons[0].outer) > 0.0);
        assert!(contour_area(&ring.polygons[0].holes[0]) < 0.0);
        assert!((ring.polygons[0].centroid() - Point::new(5.0, 5.0)).hypot() < 1e-9);
        assert!(ring.contains(Point::new(1.0, 1.0)) && !ring.contains(Point::new(5.0, 5.0)));
        assert!((b.union_all(&[a.clone(), c.clone(), sq(20.0, 0.0, 1.0)]).area() - 176.0).abs() < 1e-9);
    }

    #[test]
    fn from_path_normalises_orientation() {
        // A clockwise-on-screen square and a counter-clockwise one both fill.
        let mut p = BezPath::new();
        p.move_to((0.0, 0.0));
        p.line_to((0.0, 4.0));
        p.line_to((4.0, 4.0));
        p.line_to((4.0, 0.0));
        p.close_path();
        let q = Polys::from_path(&p, &Tolerances::default());
        assert!((q.area() - 16.0).abs() < 1e-9);
        assert!(contour_area(&q.polygons[0].outer) > 0.0);
    }

    #[test]
    fn buffer_rounds_outer_corners() {
        let b = IntOverlay::default();
        let g = b.buffer(&sq(0.0, 0.0, 10.0), 1.0);
        let r = g.bounds().unwrap();
        assert!((r.width() - 12.0).abs() < 1e-9);
        // 100 + 4·10 + π (round corners), within the flattening tolerance.
        assert!((g.area() - (140.0 + core::f64::consts::PI)).abs() < 0.1, "{}", g.area());
        let s = b.buffer(&sq(0.0, 0.0, 10.0), -1.0);
        assert!((s.area() - 64.0).abs() < 1e-9);
        let line = b.stroke(&[Point::new(0.0, 0.0), Point::new(10.0, 0.0)], 1.0);
        assert!((line.area() - 20.0).abs() < 1e-6, "{}", line.area());
    }
}
