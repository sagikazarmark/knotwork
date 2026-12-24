//! Pen-plotter centrelines and the
//! Centreline-cutting helpers the laser Score layer shares.
//!
//! **Pen mode** draws one path per Strand: its Centreline, closed for a
//! closed Strand, so the path count equals the Strand count and `vpype
//! linemerge` has nothing to merge (no two paths end within its 0.05 mm
//! tolerance of each other). With [`PenGap::Mm`] the under Pass of every
//! Crossing is interrupted: the under line stops `d` mm short of the over
//! Centreline on both sides, i.e. the interval `|s − s_c| < d / |sin φ|` of
//! arc length around the Crossing is removed (the Centreline analogue of
//! geom's trim interval `(w/2 + g + o) / |sin φ|`). The pieces of
//! one Strand stay one path (sub-paths), as in render's Skeleton `Break`.
//!
//! Pieces are cut out of the Scene's own Centreline segments with
//! `subsegment`, so curves stay curves (cubics stay cubics) and DXF output
//! still gets arcs from `to_arc_polyline`.

use alloc::vec::Vec;

use knotwork_geom::kurbo::{
    BezPath, ParamCurve, ParamCurveArclen, ParamCurveNearest, PathEl, PathSeg, Point, Rect, Shape, Vec2,
};
use knotwork_geom::{CrossingInfo, GeometryMode, Layer, Role, Scene};

use crate::Error;
use crate::laser::{LayerSelection, kerf_free_cut, layered_scene, render_svg, svg_options};
use crate::material::Material;
use crate::prepare::Layered;
use crate::profile::Profile;
use crate::settings::{PlotterMode, PlotterSpec};

/// Path order of pen output (`--order`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PathOrder {
    /// By Strand index (the Knot's Strand ids).
    #[default]
    Strand,
    /// Scene item order (layer, then Strand, then piece).
    Layer,
    /// Strands nested inside others first (bounding-box containment depth
    /// descending, then area ascending), so a pen never drags across fresh ink
    /// of an enclosing Strand last.
    InnerFirst,
}

impl PathOrder {
    /// Parses the CLI spelling (`strand`, `layer`, `inner-first`).
    pub fn parse(s: &str) -> Option<PathOrder> {
        match s {
            "strand" => Some(PathOrder::Strand),
            "layer" => Some(PathOrder::Layer),
            "inner-first" | "inner_first" => Some(PathOrder::InnerFirst),
            _ => None,
        }
    }
}

/// Whether pen Centrelines break at under-crossings (`--under-gap none|<mm>`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum PenGap {
    /// One continuous path per Strand.
    #[default]
    None,
    /// The under line stops this many mm short of the over Centreline.
    Mm(f64),
}

/// Arc-length accuracy of the cutting (mm).
const ACCURACY: f64 = 1e-6;
/// How close a Crossing must lie to a Centreline to be on it (mm).
const ON_LINE: f64 = 0.01;

/// The segments of a path's first sub-path with their cumulative arc length.
struct Line {
    segs: Vec<PathSeg>,
    /// `starts[i]` = arc length at the start of `segs[i]`; one extra entry = total.
    starts: Vec<f64>,
    closed: bool,
}

impl Line {
    fn new(path: &BezPath) -> Line {
        let segs: Vec<PathSeg> = path.segments().collect();
        let mut starts = Vec::with_capacity(segs.len() + 1);
        let mut s = 0.0;
        for seg in &segs {
            starts.push(s);
            s += seg.arclen(ACCURACY);
        }
        starts.push(s);
        let closed = path.elements().iter().any(|e| matches!(e, PathEl::ClosePath));
        Line { segs, starts, closed }
    }

    fn len(&self) -> f64 {
        self.starts.last().copied().unwrap_or(0.0)
    }

    /// Arc-length positions where the line passes `at` with a tangent not
    /// parallel to `not_along` (the under Pass at a Crossing).
    fn passes(&self, at: Point, not_along: Vec2) -> Vec<f64> {
        let mut out: Vec<f64> = Vec::new();
        for (i, seg) in self.segs.iter().enumerate() {
            let n = seg.nearest(at, ACCURACY);
            if n.distance_sq > ON_LINE * ON_LINE {
                continue;
            }
            let (t0, t1) = ((n.t - 1e-4).max(0.0), (n.t + 1e-4).min(1.0));
            let tangent = seg.eval(t1) - seg.eval(t0);
            let len = tangent.hypot();
            let along = not_along.hypot();
            if len < 1e-12 || along < 1e-12 || (tangent.cross(not_along) / (len * along)).abs() < 0.2 {
                continue;
            }
            let s = self.starts[i] + seg.subsegment(0.0..n.t).arclen(ACCURACY);
            if !out.iter().any(|o| (o - s).abs() < 1e-3 || (self.closed && (self.len() - (o - s).abs()) < 1e-3)) {
                out.push(s);
            }
        }
        out
    }

    /// The part of the line between arc lengths `a < b` (within `0..len`).
    fn piece(&self, a: f64, b: f64, out: &mut BezPath) {
        let mut started = false;
        for (i, seg) in self.segs.iter().enumerate() {
            let (s0, s1) = (self.starts[i], self.starts[i + 1]);
            if s1 <= a || s0 >= b || s1 - s0 <= 0.0 {
                continue;
            }
            let t0 = if a > s0 { seg.inv_arclen(a - s0, ACCURACY) } else { 0.0 };
            let t1 = if b < s1 { seg.inv_arclen(b - s0, ACCURACY) } else { 1.0 };
            if t1 <= t0 {
                continue;
            }
            let sub = seg.subsegment(t0..t1);
            if !started {
                out.move_to(sub.start());
                started = true;
            }
            push_seg(out, sub);
        }
    }
}

pub(crate) fn push_seg(path: &mut BezPath, s: PathSeg) {
    match s {
        PathSeg::Line(l) => path.line_to(l.p1),
        PathSeg::Quad(q) => path.quad_to(q.p1, q.p2),
        PathSeg::Cubic(c) => path.curve_to(c.p1, c.p2, c.p3),
    }
}

/// The Centreline item of every Strand, in Strand order (`None` when a Strand
/// has none).
fn centrelines(scene: &Scene) -> Vec<Option<&BezPath>> {
    let mut out: Vec<Option<&BezPath>> = (0..scene.strands.len()).map(|_| None).collect();
    for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
        if let Some(slot) = it.prov.strand.and_then(|s| out.get_mut(s as usize))
            && slot.is_none()
        {
            *slot = Some(&it.path);
        }
    }
    out
}

pub(crate) fn sin_of(c: &CrossingInfo) -> f64 {
    libm::sin(c.angle_deg.to_radians()).abs().max(0.05)
}

/// The Centreline of Strand `strand` with the under Pass of every Crossing
/// cut out: the interval of half-length `clearance(c) / |sin φ|` around each
/// under Pass is removed. One sub-path per piece; the whole (closed)
/// Centreline when nothing is removed.
pub(crate) fn cut_centreline(
    scene: &Scene,
    strand: u32,
    path: &BezPath,
    clearance: &dyn Fn(&CrossingInfo) -> f64,
) -> BezPath {
    let line = Line::new(path);
    let total = line.len();
    let mut cuts: Vec<(f64, f64)> = Vec::new();
    for c in scene.crossings.iter().filter(|c| c.under == strand) {
        let h = clearance(c) / sin_of(c);
        if !(h.is_finite() && h > 0.0) {
            continue;
        }
        // The under Pass is the one not running along the over tangent (a
        // self-crossing Strand passes the point twice).
        for s in line.passes(c.at, c.over_tangent) {
            cuts.push((s - h, s + h));
        }
    }
    if cuts.is_empty() || total <= 0.0 {
        return path.clone();
    }
    // Kept intervals: the complement of the cuts, circular on a closed line.
    let mut cuts: Vec<(f64, f64)> = if line.closed {
        let mut v = Vec::new();
        for (a, b) in cuts {
            if b - a >= total {
                v.push((0.0, total));
                continue;
            }
            let (a, b) = (crate::rem_euclid(a, total), crate::rem_euclid(b, total));
            if a <= b {
                v.push((a, b));
            } else {
                v.push((a, total));
                v.push((0.0, b));
            }
        }
        v
    } else {
        cuts.into_iter().map(|(a, b)| (a.max(0.0), b.min(total))).filter(|(a, b)| b > a).collect()
    };
    cuts.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (a, b) in cuts {
        match merged.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    let mut keep: Vec<(f64, f64)> = Vec::new();
    let mut at = 0.0;
    for (a, b) in &merged {
        if *a > at {
            keep.push((at, *a));
        }
        at = at.max(*b);
    }
    if at < total {
        keep.push((at, total));
    }
    let mut out = BezPath::new();
    if line.closed && keep.len() >= 2 {
        // The piece across the start: (last.a .. total) ++ (0 .. first.b).
        let first = keep[0];
        let last = keep[keep.len() - 1];
        if first.0 <= 0.0 && last.1 >= total {
            let mut joined = BezPath::new();
            line.piece(last.0, total, &mut joined);
            let mut head = BezPath::new();
            line.piece(0.0, first.1, &mut head);
            for el in head.elements().iter().skip(1) {
                joined.push(*el);
            }
            for el in joined.elements() {
                out.push(*el);
            }
            for &(a, b) in &keep[1..keep.len() - 1] {
                line.piece(a, b, &mut out);
            }
            return out;
        }
    }
    for (a, b) in keep {
        if b - a > 1e-9 {
            line.piece(a, b, &mut out);
        }
    }
    out
}

fn depth_order(paths: &[(u32, BezPath)]) -> Vec<usize> {
    let boxes: Vec<Rect> = paths.iter().map(|(_, p)| p.bounding_box()).collect();
    let contains = |a: Rect, b: Rect| {
        a.x0 <= b.x0 + 1e-9 && a.y0 <= b.y0 + 1e-9 && a.x1 >= b.x1 - 1e-9 && a.y1 >= b.y1 - 1e-9 && a != b
    };
    let depth: Vec<usize> = (0..boxes.len())
        .map(|i| (0..boxes.len()).filter(|&j| j != i && contains(boxes[j], boxes[i])).count())
        .collect();
    let mut idx: Vec<usize> = (0..paths.len()).collect();
    idx.sort_by(|&a, &b| {
        depth[b].cmp(&depth[a]).then(boxes[a].area().total_cmp(&boxes[b].area())).then(paths[a].0.cmp(&paths[b].0))
    });
    idx
}

/// The pen paths of a Scene: one path per
/// Strand — its Centreline, cut at under-crossings with [`PenGap::Mm`] —
/// in `order`. Strands without a Centreline are skipped.
pub fn plotter_paths(scene: &Scene, under_gap: PenGap, order: PathOrder) -> Vec<BezPath> {
    let mut paths: Vec<(u32, BezPath)> = Vec::new();
    for (s, path) in centrelines(scene).into_iter().enumerate() {
        let Some(path) = path else { continue };
        let s = u32::try_from(s).unwrap_or(u32::MAX);
        let p = match under_gap {
            PenGap::Mm(d) if d.is_finite() && d > 0.0 => cut_centreline(scene, s, path, &|_| d),
            _ => path.clone(),
        };
        if !p.elements().is_empty() {
            paths.push((s, p));
        }
    }
    let idx: Vec<usize> = match order {
        // Centreline items are emitted in Strand order (canonical order).
        PathOrder::Strand | PathOrder::Layer => (0..paths.len()).collect(),
        PathOrder::InnerFirst => depth_order(&paths),
    };
    let mut slots: Vec<Option<BezPath>> = paths.into_iter().map(|(_, p)| Some(p)).collect();
    let mut out: Vec<BezPath> = idx.into_iter().filter_map(|i| slots[i].take()).collect();
    // The Ornament ring's two edges last: the outermost lines.
    out.extend(scene.items.iter().filter(|i| i.role == Role::Ornament).map(|i| i.path.clone()));
    out
}

/// The operation layers of a Plotter export: in
/// [`PlotterMode::Draw`] the pen paths of [`plotter_paths`] on the Score
/// layer (the Profile's "draw" layer); in [`PlotterMode::Cut`] the ribbon
/// outlines on the Cut layer (as `laser_layers` with no kerf). Registration
/// marks follow the Profile's `registration_output`.
pub fn plotter_layers(
    scene: &Scene,
    spec: &PlotterSpec,
    profile: &Profile,
    _material: Option<&Material>,
) -> Result<Layered, Error> {
    crate::require_full_scene(scene)?;
    if scene.mode != GeometryMode::True && spec.mode == PlotterMode::Cut {
        return Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode });
    }
    let mut l = match spec.mode {
        PlotterMode::Draw => Layered { score: plotter_paths(scene, spec.under_gap, spec.order), ..Layered::default() },
        PlotterMode::Cut => kerf_free_cut(scene, profile, LayerSelection::ALL)?,
    };
    if spec.mode == PlotterMode::Draw && profile.registration_output != crate::profile::RegOutput::Omit {
        l.registration =
            scene.items.iter().filter(|i| i.layer == Layer::Registration).map(|i| i.path.clone()).collect();
    }
    Ok(l.with_bounds())
}

/// The plotter SVG: [`plotter_layers`] drawn through
/// render's fabrication mode with the Profile's layer map; in pen mode the
/// pen layer is stroked at `pen_width_mm`.
pub fn plotter_svg(
    scene: &Scene,
    spec: &PlotterSpec,
    profile: &Profile,
    material: Option<&Material>,
) -> Result<alloc::string::String, Error> {
    let layered = plotter_layers(scene, spec, profile, material)?;
    let fab = layered_scene(scene, &layered, profile);
    let mut opts = svg_options(profile);
    if spec.mode == PlotterMode::Draw
        && let Some(map) = opts.layer_colours.as_mut()
        && let Some(p) = map.entries.get_mut(&Layer::Score)
        && spec.pen_width_mm.is_finite()
        && spec.pen_width_mm > 0.0
    {
        p.stroke_width_mm = spec.pen_width_mm;
    }
    render_svg(&fab, profile, &opts)
}

/// True when `vpype linemerge --tolerance tol_mm` would leave the paths as
/// they are: no two distinct lines (sub-paths, which vpype splits into
/// separate lines) have end points within `tol_mm` of each other. Closed
/// sub-paths have no free ends.
pub fn linemerge_noop(paths: &[BezPath], tol_mm: f64) -> bool {
    let mut ends: Vec<(usize, Point)> = Vec::new();
    let mut line = 0usize;
    for p in paths {
        for (a, b, closed) in sub_paths(p) {
            if !closed {
                ends.push((line, a));
                ends.push((line, b));
            }
            line += 1;
        }
    }
    for (k, (i, a)) in ends.iter().enumerate() {
        for (j, b) in &ends[k + 1..] {
            if i != j && (*a - *b).hypot() <= tol_mm {
                return false;
            }
        }
    }
    true
}

/// `(start, end, closed)` of every sub-path.
fn sub_paths(p: &BezPath) -> Vec<(Point, Point, bool)> {
    let mut out = Vec::new();
    let mut start: Option<Point> = None;
    let mut last = Point::ZERO;
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(q) => {
                if let Some(s) = start {
                    out.push((s, last, false));
                }
                start = Some(q);
                last = q;
            }
            PathEl::LineTo(q) | PathEl::QuadTo(_, q) | PathEl::CurveTo(_, _, q) => last = q,
            PathEl::ClosePath => {
                if let Some(s) = start.take() {
                    out.push((s, s, true));
                }
            }
        }
    }
    if let Some(s) = start {
        out.push((s, last, false));
    }
    out
}
