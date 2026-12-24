//! Prepare: Scene items → operation layers, shared by validation and the DXF emitter.
//!
//! A True-mode Scene draws each Strand as several closed `RibbonBody` pieces
//! that meet along straight joins. Cutting the pieces as they are would cut
//! the joins too, so the Cut layer is rebuilt as contours: segments shared by
//! two pieces of the same Strand are joins and are dropped, every other
//! segment shared by two items is a duplicate (C07), and the remaining
//! segments are chained into loops. This is exact topology on coincident
//! segments (1 µm keys), not a polygon boolean; offsets, kerf and window unions
//! with frames are `knotwork-geom`'s job and come from there.

use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, ParamCurve, PathEl, PathSeg, Point, Rect, Shape};
use knotwork_geom::{GeometryMode, Layer, Purpose, Role, Scene};

/// Paths per operation, in Scene mm (+y down) — what an emitter writes.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Layered {
    /// Closed cut contours (ribbon outlines or stencil windows, then the Frame).
    pub cut: Vec<BezPath>,
    /// Scored lines (Centrelines; V-carve centrelines for CNC).
    pub score: Vec<BezPath>,
    /// Engraved fills (Region fills).
    pub engrave: Vec<BezPath>,
    /// Registration marks.
    pub registration: Vec<BezPath>,
    /// Extent of everything above (DXF `$EXTMIN`/`$EXTMAX`).
    pub bounds: Rect,
}

impl Layered {
    /// The paths of an operation layer.
    pub fn layer(&self, op: Layer) -> &[BezPath] {
        match op {
            Layer::Cut => &self.cut,
            Layer::Score => &self.score,
            Layer::Engrave => &self.engrave,
            Layer::Registration => &self.registration,
            _ => &[],
        }
    }

    /// Recomputes [`Layered::bounds`] from the paths.
    pub fn with_bounds(mut self) -> Layered {
        let mut b: Option<Rect> = None;
        for p in self.cut.iter().chain(&self.score).chain(&self.engrave).chain(&self.registration) {
            if p.elements().is_empty() {
                continue;
            }
            let r = p.bounding_box();
            b = Some(b.map_or(r, |b| b.union(r)));
        }
        self.bounds = b.unwrap_or(Rect::ZERO);
        self
    }
}

/// One output path of the prepared geometry.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FabPath {
    pub op: Layer,
    pub path: BezPath,
    pub closed: bool,
}

/// Two coincident segments that are not a join.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Duplicate {
    /// Index into `Prepared::paths` of the contour that keeps the segment.
    pub path: u32,
    /// Midpoint of the segment.
    pub at: Point,
}

/// The prepared geometry.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Prepared {
    pub paths: Vec<FabPath>,
    pub duplicates: Vec<Duplicate>,
    /// True when the Cut layer holds only stroked lines (Painted Scene).
    pub stroke_only_cut: bool,
}

/// How Scene items map to operations for a Purpose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OpRules {
    /// Laser: score the centreline broken at under-crossings (over segments
    /// and under pieces) instead of whole Centrelines.
    pub score_under_gaps: bool,
    /// Laser: engrave Region fills.
    pub engrave_regions: bool,
    /// Plotter pen mode: centrelines are the (only) cut/draw lines.
    pub draw: bool,
    /// Add the Scene's Frame to the Cut layer.
    pub frame: bool,
}

/// The closed bodies a cutter removes as one piece: ribbon bodies, Zoomorph
/// glyphs and the Ornament ring. Not the stencil's own windows.
pub(crate) fn is_cut_body(role: Role) -> bool {
    matches!(role, Role::RibbonBody | Role::Glyph | Role::Ornament)
}

fn op_of(role: Role, layer: Layer, purpose: Purpose, rules: OpRules) -> Option<Layer> {
    if layer == Layer::Registration {
        return Some(Layer::Registration);
    }
    match (purpose, role) {
        (_, Role::Frame) => Some(Layer::Cut),
        // A pen draws the Ornament ring's two edges with the centrelines.
        (Purpose::Plotter, Role::Centreline | Role::Ornament) if rules.draw => Some(Layer::Cut),
        (Purpose::Plotter, _) if rules.draw => None,
        (_, Role::Window) => Some(Layer::Cut),
        (_, r) if is_cut_body(r) => Some(Layer::Cut),
        // Scoring the broken centreline (over segments + trimmed under
        // pieces) keeps the weave readable; otherwise whole Centrelines.
        (Purpose::Laser, Role::OverSegment | Role::UnderPiece) if rules.score_under_gaps => Some(Layer::Score),
        (Purpose::Laser, Role::Centreline) if !rules.score_under_gaps => Some(Layer::Score),
        (Purpose::Cnc, Role::Centreline) => Some(Layer::Score),
        (Purpose::Laser, Role::RegionFill) if rules.engrave_regions => Some(Layer::Engrave),
        _ => None,
    }
}

fn is_closed(p: &BezPath) -> bool {
    matches!(p.elements().last(), Some(PathEl::ClosePath))
}

/// µm grid key of a point.
type Key = (i64, i64);

fn key(p: Point) -> Key {
    // Saturating float → int casts: NaN → 0, ±∞ → MIN/MAX; never panics.
    (libm::round(p.x * 1000.0) as i64, libm::round(p.y * 1000.0) as i64)
}

fn seg_points(s: &PathSeg) -> Vec<Key> {
    match s {
        PathSeg::Line(l) => vec![key(l.p0), key(l.p1)],
        PathSeg::Quad(q) => vec![key(q.p0), key(q.p1), key(q.p2)],
        PathSeg::Cubic(c) => vec![key(c.p0), key(c.p1), key(c.p2), key(c.p3)],
    }
}

/// Direction-independent key of a segment.
fn seg_key(s: &PathSeg) -> Vec<Key> {
    let f = seg_points(s);
    let mut r = f.clone();
    r.reverse();
    if r < f { r } else { f }
}

fn reverse(s: PathSeg) -> PathSeg {
    s.reverse()
}

struct Seg {
    seg: PathSeg,
    item: usize,
    strand: Option<u32>,
    alive: bool,
}

/// Joins closed pieces into contours, dropping same-Strand joins and
/// recording duplicates.
fn join(pieces: &[(usize, Option<u32>, &BezPath)], op: Layer, out: &mut Prepared) {
    let mut segs: Vec<Seg> = Vec::new();
    for (item, strand, path) in pieces {
        for seg in path.segments() {
            let degenerate = seg_points(&seg).windows(2).all(|w| w[0] == w[1]);
            if !degenerate {
                segs.push(Seg { seg, item: *item, strand: *strand, alive: true });
            }
        }
    }
    let mut order: Vec<(Vec<Key>, usize)> = segs.iter().enumerate().map(|(i, s)| (seg_key(&s.seg), i)).collect();
    order.sort();
    let mut dups: Vec<(usize, Point)> = Vec::new();
    let mut i = 0;
    while i < order.len() {
        let mut j = i + 1;
        while j < order.len() && order[j].0 == order[i].0 {
            j += 1;
        }
        if j - i > 1 {
            let group: Vec<usize> = order[i..j].iter().map(|(_, k)| *k).collect();
            let first = &segs[group[0]];
            let join = group.len() == 2
                && first.strand.is_some()
                && group[1..].iter().all(|&k| segs[k].strand == first.strand && segs[k].item != first.item);
            if join {
                for &k in &group {
                    segs[k].alive = false;
                }
            } else {
                for &k in &group[1..] {
                    segs[k].alive = false;
                    dups.push((group[0], segs[k].seg.eval(0.5)));
                }
            }
        }
        i = j;
    }

    // Chain the surviving segments into loops.
    let mut ends: Vec<(Key, usize, bool)> = Vec::new();
    for (i, s) in segs.iter().enumerate().filter(|(_, s)| s.alive) {
        ends.push((key(s.seg.start()), i, true));
        ends.push((key(s.seg.end()), i, false));
    }
    ends.sort();
    let mut used = vec![false; segs.len()];
    let mut seg_path = vec![usize::MAX; segs.len()];
    for start in 0..segs.len() {
        if !segs[start].alive || used[start] {
            continue;
        }
        used[start] = true;
        let first = segs[start].seg;
        let origin = key(first.start());
        let mut path = BezPath::new();
        path.move_to(first.start());
        push_seg(&mut path, first);
        let path_idx = out.paths.len();
        seg_path[start] = path_idx;
        let mut at = key(first.end());
        let mut closed = at == origin;
        while !closed {
            let lo = ends.partition_point(|e| e.0 < at);
            let next = ends[lo..].iter().take_while(|e| e.0 == at).find(|e| !used[e.1]).copied();
            let Some((_, k, is_start)) = next else { break };
            used[k] = true;
            seg_path[k] = path_idx;
            let s = if is_start { segs[k].seg } else { reverse(segs[k].seg) };
            push_seg(&mut path, s);
            at = key(s.end());
            closed = at == origin;
        }
        if closed {
            path.close_path();
        }
        out.paths.push(FabPath { op, path, closed });
    }
    for (keep, at) in dups {
        out.duplicates.push(Duplicate { path: u32::try_from(seg_path[keep]).unwrap_or(u32::MAX), at });
    }
}

fn push_seg(path: &mut BezPath, s: PathSeg) {
    match s {
        PathSeg::Line(l) => path.line_to(l.p1),
        PathSeg::Quad(q) => path.quad_to(q.p1, q.p2),
        PathSeg::Cubic(c) => path.curve_to(c.p1, c.p2, c.p3),
    }
}

/// Maps a Scene to operation paths for a Purpose.
pub(crate) fn prepare(scene: &Scene, purpose: Purpose, rules: OpRules) -> Prepared {
    let mut out = Prepared::default();
    let mut cut: Vec<(usize, Option<u32>, &BezPath)> = Vec::new();
    let mut open_cut: Vec<&BezPath> = Vec::new();
    let has_windows = scene.items.iter().any(|i| i.role == Role::Window);
    let mut rest: Vec<(Layer, &BezPath)> = Vec::new();
    for (idx, item) in scene.items.iter().enumerate() {
        if has_windows && is_cut_body(item.role) {
            continue;
        }
        if item.role == Role::Frame && !rules.frame {
            continue;
        }
        let Some(op) = op_of(item.role, item.layer, purpose, rules) else { continue };
        if op == Layer::Cut && item.role != Role::Frame && item.role != Role::Centreline {
            if is_closed(&item.path) {
                cut.push((idx, item.prov.strand, &item.path));
            } else {
                open_cut.push(&item.path);
            }
        } else {
            rest.push((op, &item.path));
        }
    }
    join(&cut, Layer::Cut, &mut out);
    for p in open_cut {
        out.paths.push(FabPath { op: Layer::Cut, path: p.clone(), closed: false });
    }
    for (op, p) in rest {
        out.paths.push(FabPath { op, path: p.clone(), closed: is_closed(p) });
    }
    if rules.frame
        && let Some(f) = scene.frame
        && !scene.items.iter().any(|i| i.role == Role::Frame)
    {
        out.paths.push(FabPath { op: Layer::Cut, path: f.to_path(0.1), closed: true });
    }
    // A Painted Scene has no outlines: the Cut layer would be stroked
    // centrelines (C08 stroke-as-geometry).
    out.stroke_only_cut = scene.mode == GeometryMode::Painted
        || (matches!(purpose, Purpose::CutStencil | Purpose::Laser | Purpose::Plotter | Purpose::Cnc)
            && !rules.draw
            && !scene.items.iter().any(|i| matches!(i.role, Role::RibbonBody | Role::Window)));
    out
}

impl Prepared {
    /// The prepared paths as an emitter's [`Layered`].
    pub(crate) fn layered(&self) -> Layered {
        let mut l = Layered::default();
        for p in &self.paths {
            let v = match p.op {
                Layer::Cut => &mut l.cut,
                Layer::Score => &mut l.score,
                Layer::Engrave => &mut l.engrave,
                Layer::Registration => &mut l.registration,
                _ => continue,
            };
            v.push(p.path.clone());
        }
        l.with_bounds()
    }
}
