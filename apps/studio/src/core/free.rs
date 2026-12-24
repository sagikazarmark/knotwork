//! Free-graph editing: hit-testing in mm, the
//! planarity guard (knotwork-core *assumes* a planar drawing, so the editor
//! refuses an edge or a move that would cross an existing edge), the
//! commands every tool commits, and a deterministic relaxation. Pure.
//!
//! Free-graph positions are millimetres in Scene coordinates (knotwork-geom
//! embeds Free graphs at scale 1); the canvas adds the DisplayList offset.

use std::collections::BTreeMap;

use knotwork_core::{
    Design, EdgeRef, EdgeState, FreeEdge, FreeEdgeId, FreeSource, FreeVertex, FreeVertexId, Source, Termination,
};

use super::geometry::{P2, RectMm};
use super::ops::{EdgeEdit, FlipEdit, Op, VertexEdit};

/// The drawing area of a new Free graph (scene mm): the editor pins the
/// Scene's bounds to it so that the first vertices do not move the view.
pub const ARTBOARD: RectMm = RectMm { x0: 0.0, y0: 0.0, x1: 200.0, y1: 140.0 };
/// Room an artboard fitted to a drawing leaves around it (mm).
pub const ARTBOARD_MARGIN_MM: f64 = 20.0;
/// An artboard fitted to a drawing has its edges on this lattice (mm).
const ARTBOARD_STEP_MM: f64 = 10.0;
/// Snapping step for placed and dragged vertices.
pub const SNAP_MM: f64 = 5.0;
/// Two vertices closer than this are refused (a zero-length edge cannot be embedded).
pub const MIN_VERTEX_GAP_MM: f64 = 2.0;
/// A vertex closer than this to an edge lies on it.
pub const ON_EDGE_MM: f64 = 0.5;
/// Samples of a bent edge's quadratic curve.
const EDGE_SAMPLES: usize = 16;

/// The Free graph of a Design, if it has one.
pub fn free(design: &Design) -> Option<&FreeSource> {
    match &design.source {
        Source::Free(g) => Some(g),
        _ => None,
    }
}

/// True for a Free-graph Design.
pub fn is_free(design: &Design) -> bool {
    free(design).is_some()
}

/// The artboard of a Free-graph Design: the default [`ARTBOARD`] while the
/// drawing is empty or lies inside it (a graph drawn in the editor), else a
/// box fitted to the vertices with [`ARTBOARD_MARGIN_MM`] around them on a
/// 10 mm lattice — a Template, an import or a fill laid out around the origin
/// is framed where it is instead of hanging off the default box's corner.
/// `None` for other Sources.
pub fn artboard(design: &Design) -> Option<RectMm> {
    let g = free(design)?;
    let mut it = g.vertices.values().map(|v| P2::new(v.pos[0], v.pos[1]));
    let Some(first) = it.next() else { return Some(ARTBOARD) };
    let bb = it.fold(RectMm { x0: first.x, y0: first.y, x1: first.x, y1: first.y }, |r, p| RectMm {
        x0: r.x0.min(p.x),
        y0: r.y0.min(p.y),
        x1: r.x1.max(p.x),
        y1: r.y1.max(p.y),
    });
    let inside = |r: &RectMm| bb.x0 >= r.x0 && bb.y0 >= r.y0 && bb.x1 <= r.x1 && bb.y1 <= r.y1;
    if inside(&ARTBOARD) {
        return Some(ARTBOARD);
    }
    let (m, s) = (ARTBOARD_MARGIN_MM, ARTBOARD_STEP_MM);
    Some(RectMm {
        x0: ((bb.x0 - m) / s).floor() * s,
        y0: ((bb.y0 - m) / s).floor() * s,
        x1: ((bb.x1 + m) / s).ceil() * s,
        y1: ((bb.y1 + m) / s).ceil() * s,
    })
}

/// A new, empty Free-graph Document (Document ▸ New ▸ Free graph).
pub fn new_document() -> knotwork_format::Document {
    knotwork_format::Document::new(Design::free(FreeSource::new()), knotwork_geom::Style::default())
}

/// `p` rounded to the [`SNAP_MM`] lattice when `on`.
pub fn snap(p: P2, on: bool) -> P2 {
    if on { P2::new((p.x / SNAP_MM).round() * SNAP_MM, (p.y / SNAP_MM).round() * SNAP_MM) } else { p }
}

/// A vertex position.
pub fn pos(g: &FreeSource, id: FreeVertexId) -> Option<P2> {
    g.vertices.get(&id).map(|v| P2::new(v.pos[0], v.pos[1]))
}

/// The control point of an edge `a → b` with `bend` (the one knotwork-core sorts
/// darts by and knotwork-geom draws through).
pub fn control(pa: P2, pb: P2, bend: i8) -> P2 {
    let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
    let k = f64::from(bend.clamp(-1, 1)) / 4.0;
    P2::new((pa.x + pb.x) / 2.0 - dy * k, (pa.y + pb.y) / 2.0 + dx * k)
}

fn quad(pa: P2, c: P2, pb: P2, t: f64) -> P2 {
    let u = 1.0 - t;
    P2::new(u * u * pa.x + 2.0 * t * u * c.x + t * t * pb.x, u * u * pa.y + 2.0 * t * u * c.y + t * t * pb.y)
}

/// An edge as a polyline: its chord, or its bent curve sampled.
pub fn polyline(pa: P2, pb: P2, bend: i8) -> Vec<P2> {
    if bend == 0 {
        return vec![pa, pb];
    }
    let c = control(pa, pb, bend);
    (0..=EDGE_SAMPLES).map(|i| quad(pa, c, pb, i as f64 / EDGE_SAMPLES as f64)).collect()
}

/// The midpoint of an edge (on its curve): where the Edge state glyph sits.
pub fn midpoint(pa: P2, pb: P2, bend: i8) -> P2 {
    quad(pa, control(pa, pb, bend), pb, 0.5)
}

/// An edge's polyline, when both ends exist.
pub fn edge_polyline(g: &FreeSource, e: &FreeEdge) -> Option<Vec<P2>> {
    Some(polyline(pos(g, e.a)?, pos(g, e.b)?, e.bend))
}

fn dist_to_segment(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    if len2 <= 0.0 {
        return p.dist(a);
    }
    let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0);
    p.dist(P2::new(a.x + t * dx, a.y + t * dy))
}

/// Distance from a point to a polyline.
pub fn dist_to_polyline(p: P2, pts: &[P2]) -> f64 {
    pts.windows(2).map(|w| dist_to_segment(p, w[0], w[1])).fold(f64::INFINITY, f64::min)
}

fn orient(a: P2, b: P2, c: P2) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Segments `ab` and `cd` cross properly, or overlap along a common line.
/// Touching at an end (two edges meeting at a vertex) is not a conflict.
fn segs_conflict(a: P2, b: P2, c: P2, d: P2) -> bool {
    let scale = (a.dist(b) * c.dist(d)).max(1e-12);
    let eps = 1e-9 * scale;
    let (o1, o2, o3, o4) = (orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b));
    if ((o1 > eps && o2 < -eps) || (o1 < -eps && o2 > eps)) && ((o3 > eps && o4 < -eps) || (o3 < -eps && o4 > eps)) {
        return true;
    }
    if o1.abs() <= eps && o2.abs() <= eps {
        // Collinear: overlapping by more than a point?
        let (ux, uy) = (b.x - a.x, b.y - a.y);
        let len = (ux * ux + uy * uy).sqrt();
        if len <= 0.0 {
            return false;
        }
        let proj = |p: P2| ((p.x - a.x) * ux + (p.y - a.y) * uy) / len;
        let (s0, s1) = (0.0, len);
        let (t0, t1) = {
            let (x, y) = (proj(c), proj(d));
            (x.min(y), x.max(y))
        };
        return t1.min(s1) - t0.max(s0) > 1e-6;
    }
    false
}

/// Two polylines cross or overlap (meeting at shared ends is allowed).
pub fn polylines_conflict(p: &[P2], q: &[P2]) -> bool {
    p.windows(2).any(|s| q.windows(2).any(|t| segs_conflict(s[0], s[1], t[0], t[1])))
}

/// Why the editor refused an edit (shown as a notice and announced).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The new or moved edge would cross an existing edge.
    Crosses,
    /// The edge would pass through a vertex, or the vertex would sit on an edge.
    ThroughVertex,
    /// Two vertices would (nearly) coincide.
    TooClose,
    /// An edge from a vertex to itself.
    Loop,
    /// Three edges already join these two vertices.
    Parallel,
    /// The vertex or edge does not exist (or the Design is not a Free graph).
    Missing,
    /// Relaxing would cross edges or change the drawing's rotation system.
    RelaxBlocked,
}

impl Refusal {
    /// The Fluent id of the notice.
    pub fn message_id(self) -> &'static str {
        match self {
            Refusal::Crosses => "free-refuse-crosses",
            Refusal::ThroughVertex => "free-refuse-through-vertex",
            Refusal::TooClose => "free-refuse-too-close",
            Refusal::Loop => "free-refuse-loop",
            Refusal::Parallel => "free-refuse-parallel",
            Refusal::Missing => "free-refuse-missing",
            Refusal::RelaxBlocked => "free-refuse-relax",
        }
    }
}

/// Whether an edge `a – b` with `bend` may be drawn into `g` (ignoring the
/// edge `skip`, e.g. the edge itself when it moves).
pub fn edge_conflict(
    g: &FreeSource,
    a: FreeVertexId,
    b: FreeVertexId,
    bend: i8,
    skip: Option<FreeEdgeId>,
) -> Option<Refusal> {
    let (Some(pa), Some(pb)) = (pos(g, a), pos(g, b)) else { return Some(Refusal::Missing) };
    let poly = polyline(pa, pb, bend);
    for (id, v) in &g.vertices {
        if *id != a && *id != b && dist_to_polyline(P2::new(v.pos[0], v.pos[1]), &poly) < ON_EDGE_MM {
            return Some(Refusal::ThroughVertex);
        }
    }
    for (id, e) in &g.edges {
        if Some(*id) == skip {
            continue;
        }
        if let Some(q) = edge_polyline(g, e)
            && polylines_conflict(&poly, &q)
        {
            return Some(Refusal::Crosses);
        }
    }
    None
}

/// Whether the whole drawing is a valid planar Free graph: vertices apart,
/// no vertex on an edge, no two edges crossing.
pub fn layout_conflict(g: &FreeSource) -> Option<Refusal> {
    let vs: Vec<(FreeVertexId, P2)> = g.vertices.iter().map(|(k, v)| (*k, P2::new(v.pos[0], v.pos[1]))).collect();
    for (i, (_, p)) in vs.iter().enumerate() {
        if vs[i + 1..].iter().any(|(_, q)| p.dist(*q) < MIN_VERTEX_GAP_MM / 2.0) {
            return Some(Refusal::TooClose);
        }
    }
    let es: Vec<(FreeEdgeId, &FreeEdge, Vec<P2>)> =
        g.edges.iter().filter_map(|(k, e)| edge_polyline(g, e).map(|p| (*k, e, p))).collect();
    for (i, (_, e, p)) in es.iter().enumerate() {
        for (id, q) in &vs {
            if *id != e.a && *id != e.b && dist_to_polyline(*q, p) < ON_EDGE_MM {
                return Some(Refusal::ThroughVertex);
            }
        }
        if es[i + 1..].iter().any(|(_, _, q)| polylines_conflict(p, q)) {
            return Some(Refusal::Crosses);
        }
    }
    None
}

/// Whether moving vertex `id` to `to` keeps the drawing planar.
pub fn move_conflict(g: &FreeSource, id: FreeVertexId, to: P2) -> Option<Refusal> {
    MoveGuard::new(g, id).check(to)
}

/// Geometry shared by the samples of one vertex drag. Borrows the Source so
/// cached edges cannot outlive an edit. Only incident polylines change at each
/// sample; the predicates and refusal order are the same as [`edge_conflict`].
pub struct MoveGuard<'a> {
    graph: &'a FreeSource,
    vertex: FreeVertexId,
    edges: Vec<(&'a FreeEdge, Option<Vec<P2>>)>,
    incident: Vec<usize>,
}

impl<'a> MoveGuard<'a> {
    /// Prepare a move without changing or copying the Source.
    pub fn new(graph: &'a FreeSource, vertex: FreeVertexId) -> Self {
        let mut incident = Vec::new();
        let edges = graph
            .edges
            .values()
            .enumerate()
            .map(|(i, e)| {
                let points = if e.a == vertex || e.b == vertex {
                    incident.push(i);
                    None
                } else {
                    edge_polyline(graph, e)
                };
                (e, points)
            })
            .collect();
        Self { graph, vertex, edges, incident }
    }

    /// Check a candidate position, preserving missing endpoints, proximity,
    /// bent/parallel edges and loops exactly as the uncached move guard does.
    pub fn check(&mut self, to: P2) -> Option<Refusal> {
        let g = self.graph;
        let id = self.vertex;
        if !g.vertices.contains_key(&id) {
            return Some(Refusal::Missing);
        }
        for (k, v) in &g.vertices {
            if *k != id && to.dist(P2::new(v.pos[0], v.pos[1])) < MIN_VERTEX_GAP_MM {
                return Some(Refusal::TooClose);
            }
        }
        let moved_pos = |k| if k == id { Some(to) } else { pos(g, k) };
        for &i in &self.incident {
            let (e, points) = &mut self.edges[i];
            *points = moved_pos(e.a).zip(moved_pos(e.b)).map(|(a, b)| polyline(a, b, e.bend));
        }
        // Keep the original order: landing on any unchanged edge is checked
        // before incident edges, each of which checks vertices then crossings.
        for (e, points) in &self.edges {
            if e.a != id
                && e.b != id
                && let Some(p) = points
                && dist_to_polyline(to, p) < ON_EDGE_MM
            {
                return Some(Refusal::ThroughVertex);
            }
        }
        for &i in &self.incident {
            let (e, points) = &self.edges[i];
            let Some(p) = points else { return Some(Refusal::Missing) };
            for (k, v) in &g.vertices {
                if *k != e.a && *k != e.b && dist_to_polyline(P2::new(v.pos[0], v.pos[1]), p) < ON_EDGE_MM {
                    return Some(Refusal::ThroughVertex);
                }
            }
            for (j, (_, points)) in self.edges.iter().enumerate() {
                if i != j
                    && let Some(q) = points
                    && polylines_conflict(p, q)
                {
                    return Some(Refusal::Crosses);
                }
            }
        }
        None
    }
}

fn next_vertex_id(g: &FreeSource) -> FreeVertexId {
    FreeVertexId(g.vertices.keys().next_back().map_or(0, |k| k.0 + 1))
}

fn next_edge_id(g: &FreeSource) -> FreeEdgeId {
    FreeEdgeId(g.edges.keys().next_back().map_or(0, |k| k.0 + 1))
}

/// `AddVertex` at `at` (scene mm): refused on top of a vertex or an edge.
pub fn add_vertex(design: &Design, at: P2) -> Result<(Op, FreeVertexId), Refusal> {
    let g = free(design).ok_or(Refusal::Missing)?;
    if !(at.x.is_finite() && at.y.is_finite()) {
        return Err(Refusal::Missing);
    }
    if g.vertices.values().any(|v| at.dist(P2::new(v.pos[0], v.pos[1])) < MIN_VERTEX_GAP_MM) {
        return Err(Refusal::TooClose);
    }
    if g.edges.values().filter_map(|e| edge_polyline(g, e)).any(|p| dist_to_polyline(at, &p) < ON_EDGE_MM) {
        return Err(Refusal::ThroughVertex);
    }
    let id = next_vertex_id(g);
    let v = FreeVertex { pos: [at.x, at.y], pinned: false };
    Ok((Op::FreeVertices(vec![VertexEdit { id, before: None, after: Some(v) }]), id))
}

/// The bend a new edge `a → b` takes: straight, else the first free side
/// (parallel edges are told apart by bent midpoints).
fn free_bend(g: &FreeSource, a: FreeVertexId, b: FreeVertexId) -> Option<i8> {
    let used: Vec<i8> = g
        .edges
        .values()
        .filter_map(|e| {
            if e.a == a && e.b == b {
                Some(e.bend)
            } else if e.a == b && e.b == a {
                Some(-e.bend)
            } else {
                None
            }
        })
        .collect();
    [0i8, 1, -1].into_iter().find(|k| !used.contains(k))
}

/// `AddEdge` from `a` to `b` in state Cross: refused for loops, a fourth
/// parallel edge and anything that would cross the drawing.
pub fn add_edge(design: &Design, a: FreeVertexId, b: FreeVertexId) -> Result<(Op, FreeEdgeId), Refusal> {
    let g = free(design).ok_or(Refusal::Missing)?;
    if !g.vertices.contains_key(&a) || !g.vertices.contains_key(&b) {
        return Err(Refusal::Missing);
    }
    if a == b {
        return Err(Refusal::Loop);
    }
    let bend = free_bend(g, a, b).ok_or(Refusal::Parallel)?;
    if let Some(r) = edge_conflict(g, a, b, bend, None) {
        return Err(r);
    }
    let id = next_edge_id(g);
    let e = FreeEdge { a, b, state: EdgeState::Cross, bend };
    Ok((Op::FreeEdges(vec![EdgeEdit { id, before: None, after: Some(e) }]), id))
}

/// A new vertex at `at` joined to `from` (an Edge-chain click on empty space):
/// one command.
pub fn add_vertex_and_edge(design: &Design, from: FreeVertexId, at: P2) -> Result<(Op, FreeVertexId), Refusal> {
    let (op_v, id) = add_vertex(design, at)?;
    let mut doc = knotwork_format::Document::new(design.clone(), knotwork_geom::Style::default());
    op_v.apply(&mut doc).map_err(|_| Refusal::Missing)?;
    let (op_e, _) = add_edge(&doc.design, from, id)?;
    Ok((Op::Batch(vec![op_v, op_e]), id))
}

/// Terminations and Flips that refer to the edges in `gone` (removed with them).
fn cleanups(design: &Design, gone: &[FreeEdgeId]) -> Vec<Op> {
    let refs: Vec<EdgeRef> = gone.iter().map(|e| EdgeRef::Free(*e)).collect();
    let mut ops = Vec::new();
    let kept: Vec<Termination> = design.terminations.iter().filter(|t| !refs.contains(&t.at.edge)).cloned().collect();
    if kept.len() != design.terminations.len() {
        ops.push(Op::SetTerminations { before: design.terminations.clone(), after: kept });
    }
    let flips: Vec<FlipEdit> = refs
        .iter()
        .filter(|r| design.flips.contains(r))
        .map(|r| FlipEdit { edge: *r, before: true, after: false })
        .collect();
    if !flips.is_empty() {
        ops.push(Op::SetFlips(flips));
    }
    ops
}

/// Deletes an edge (and the Flips and Terminations on it).
pub fn delete_edge(design: &Design, id: FreeEdgeId) -> Option<Op> {
    let g = free(design)?;
    let e = *g.edges.get(&id)?;
    let mut ops = cleanups(design, &[id]);
    ops.push(Op::FreeEdges(vec![EdgeEdit { id, before: Some(e), after: None }]));
    Some(Op::Batch(ops))
}

/// Deletes a vertex with its edges (and their Flips and Terminations).
pub fn delete_vertex(design: &Design, id: FreeVertexId) -> Option<Op> {
    let g = free(design)?;
    let v = *g.vertices.get(&id)?;
    let incident: Vec<(FreeEdgeId, FreeEdge)> =
        g.edges.iter().filter(|(_, e)| e.a == id || e.b == id).map(|(k, e)| (*k, *e)).collect();
    let ids: Vec<FreeEdgeId> = incident.iter().map(|(k, _)| *k).collect();
    let mut ops = cleanups(design, &ids);
    if !incident.is_empty() {
        ops.push(Op::FreeEdges(
            incident.iter().map(|(k, e)| EdgeEdit { id: *k, before: Some(*e), after: None }).collect(),
        ));
    }
    ops.push(Op::FreeVertices(vec![VertexEdit { id, before: Some(v), after: None }]));
    Some(Op::Batch(ops))
}

/// The Edge-state cycle of the Edge state tool: Cross → Flip →
/// Wall-along → Wall-across with the sandbox on; Flip is skipped otherwise
/// (it breaks alternation).
pub fn next_state(s: EdgeState, reverse: bool, sandbox: bool) -> EdgeState {
    let order: &[EdgeState] = if sandbox {
        &[EdgeState::Cross, EdgeState::Flip, EdgeState::WallAlong, EdgeState::WallAcross]
    } else {
        &[EdgeState::Cross, EdgeState::WallAlong, EdgeState::WallAcross]
    };
    let n = order.len();
    match order.iter().position(|x| *x == s) {
        Some(i) => order[if reverse { (i + n - 1) % n } else { (i + 1) % n }],
        // Flip without the sandbox: on to Wall-along (back to Cross in reverse).
        None if reverse => EdgeState::Cross,
        None => EdgeState::WallAlong,
    }
}

/// `SetEdgeState`: cycles one edge's state.
pub fn cycle_state(design: &Design, id: FreeEdgeId, reverse: bool, sandbox: bool) -> Option<(Op, EdgeState)> {
    let e = *free(design)?.edges.get(&id)?;
    let state = next_state(e.state, reverse, sandbox);
    let after = FreeEdge { state, ..e };
    Some((Op::FreeEdges(vec![EdgeEdit { id, before: Some(e), after: Some(after) }]), state))
}

/// Pins or unpins a vertex against relaxation.
pub fn set_pin(design: &Design, id: FreeVertexId, pinned: bool) -> Option<Op> {
    let v = *free(design)?.vertices.get(&id)?;
    Some(Op::FreeVertices(vec![VertexEdit { id, before: Some(v), after: Some(FreeVertex { pinned, ..v }) }]))
}

/// `MoveVertex` from wherever it is to `to`, refused when the drawing would
/// stop being planar.
pub fn move_vertex(design: &Design, id: FreeVertexId, to: P2) -> Result<Op, Refusal> {
    let g = free(design).ok_or(Refusal::Missing)?;
    let v = *g.vertices.get(&id).ok_or(Refusal::Missing)?;
    if let Some(r) = move_conflict(g, id, to) {
        return Err(r);
    }
    Ok(Op::FreeVertices(vec![VertexEdit { id, before: Some(v), after: Some(FreeVertex { pos: [to.x, to.y], ..v }) }]))
}

/// The cyclic order of edges around every vertex (by the direction towards
/// each edge's control point, as knotwork-core sorts darts), up to rotation.
fn rotation_system(g: &FreeSource) -> BTreeMap<FreeVertexId, Vec<(FreeEdgeId, bool)>> {
    let mut around: BTreeMap<FreeVertexId, Vec<(f64, FreeEdgeId, bool)>> = BTreeMap::new();
    for (id, e) in &g.edges {
        let (Some(pa), Some(pb)) = (pos(g, e.a), pos(g, e.b)) else { continue };
        let c = control(pa, pb, e.bend);
        let ang = |from: P2, to: P2| (-(to.y - from.y)).atan2(to.x - from.x);
        around.entry(e.a).or_default().push((ang(pa, if e.bend == 0 { pb } else { c }), *id, true));
        around.entry(e.b).or_default().push((ang(pb, if e.bend == 0 { pa } else { c }), *id, false));
    }
    around
        .into_iter()
        .map(|(v, mut ds)| {
            ds.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            let mut seq: Vec<(FreeEdgeId, bool)> = ds.into_iter().map(|d| (d.1, d.2)).collect();
            // Canonical rotation: start at the smallest dart.
            if let Some(i) = seq.iter().enumerate().min_by_key(|(_, d)| **d).map(|(i, _)| i) {
                seq.rotate_left(i);
            }
            (v, seq)
        })
        .collect()
}

/// A Fruchterman–Reingold relaxation of the unpinned vertices, `iters`
/// rounds with linear cooling, ideal length = the median edge length.
/// Deterministic: vertices and edges in id order, no randomness. Without
/// pinned vertices the centroid stays put.
pub fn relax_positions(g: &FreeSource, iters: usize) -> BTreeMap<FreeVertexId, P2> {
    let ids: Vec<FreeVertexId> = g.vertices.keys().copied().collect();
    let index: BTreeMap<FreeVertexId, usize> = ids.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let mut p: Vec<P2> = g.vertices.values().map(|v| P2::new(v.pos[0], v.pos[1])).collect();
    let pinned: Vec<bool> = g.vertices.values().map(|v| v.pinned).collect();
    let n = p.len();
    let mut lens: Vec<f64> =
        g.edges.values().filter(|e| e.a != e.b).filter_map(|e| Some(pos(g, e.a)?.dist(pos(g, e.b)?))).collect();
    lens.sort_by(f64::total_cmp);
    let l = lens.get(lens.len() / 2).copied().filter(|x| *x > 1.0).unwrap_or(30.0);
    let centroid = |p: &[P2]| {
        let k = p.len().max(1) as f64;
        P2::new(p.iter().map(|q| q.x).sum::<f64>() / k, p.iter().map(|q| q.y).sum::<f64>() / k)
    };
    let c0 = centroid(&p);
    for it in 0..iters {
        let t = 0.1 * l * (1.0 - it as f64 / iters as f64);
        let mut disp = vec![P2::default(); n];
        for i in 0..n {
            for j in i + 1..n {
                let (dx, dy) = (p[i].x - p[j].x, p[i].y - p[j].y);
                let d = (dx * dx + dy * dy).sqrt().max(0.01);
                let f = l * l / d / d;
                disp[i].x += dx * f;
                disp[i].y += dy * f;
                disp[j].x -= dx * f;
                disp[j].y -= dy * f;
            }
        }
        for e in g.edges.values() {
            let (Some(&a), Some(&b)) = (index.get(&e.a), index.get(&e.b)) else { continue };
            if a == b {
                continue;
            }
            let (dx, dy) = (p[a].x - p[b].x, p[a].y - p[b].y);
            let d = (dx * dx + dy * dy).sqrt().max(0.01);
            let f = d / l;
            disp[a].x -= dx * f;
            disp[a].y -= dy * f;
            disp[b].x += dx * f;
            disp[b].y += dy * f;
        }
        for i in 0..n {
            if pinned[i] {
                continue;
            }
            let m = disp[i].x.hypot(disp[i].y);
            if m > 1e-12 {
                let s = m.min(t) / m;
                p[i].x += disp[i].x * s;
                p[i].y += disp[i].y * s;
            }
        }
    }
    if !pinned.iter().any(|b| *b) {
        let c1 = centroid(&p);
        for q in &mut p {
            q.x += c0.x - c1.x;
            q.y += c0.y - c1.y;
        }
    }
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    ids.into_iter().zip(p).map(|(k, q)| (k, P2::new(round(q.x), round(q.y)))).collect()
}

/// Relax: the longest relaxation (60, 30, … 1 rounds) that keeps the drawing
/// planar with the same rotation system, as one command. `Ok(None)` when
/// nothing would move.
pub fn relax(design: &Design) -> Result<Option<Op>, Refusal> {
    let g = free(design).ok_or(Refusal::Missing)?;
    if g.vertices.values().all(|v| v.pinned) {
        return Ok(None);
    }
    let rot = rotation_system(g);
    let mut iters = 60;
    while iters >= 1 {
        let to = relax_positions(g, iters);
        let mut moved = g.clone();
        for (k, q) in &to {
            if let Some(v) = moved.vertices.get_mut(k) {
                v.pos = [q.x, q.y];
            }
        }
        if layout_conflict(&moved).is_none() && rotation_system(&moved) == rot {
            let edits: Vec<VertexEdit> = g
                .vertices
                .iter()
                .filter_map(|(k, v)| {
                    let after = moved.vertices.get(k)?;
                    (after != v).then_some(VertexEdit { id: *k, before: Some(*v), after: Some(*after) })
                })
                .collect();
            return Ok((!edits.is_empty()).then_some(Op::FreeVertices(edits)));
        }
        iters /= 2;
    }
    Err(Refusal::RelaxBlocked)
}

/// What the pointer is over in a Free graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FreeHit {
    /// A vertex.
    Vertex(FreeVertexId),
    /// An edge.
    Edge(FreeEdgeId),
}

/// The vertex within `vertex_r` of `at` (nearest), else the edge within
/// `edge_r` (nearest). Scene mm.
pub fn hit(g: &FreeSource, at: P2, vertex_r: f64, edge_r: f64) -> Option<FreeHit> {
    let v = g
        .vertices
        .iter()
        .map(|(k, v)| (at.dist(P2::new(v.pos[0], v.pos[1])), *k))
        .filter(|(d, _)| *d <= vertex_r)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, k)) = v {
        return Some(FreeHit::Vertex(k));
    }
    g.edges
        .iter()
        .filter_map(|(k, e)| Some((dist_to_polyline(at, &edge_polyline(g, e)?), *k)))
        .filter(|(d, _)| *d <= edge_r)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, k)| FreeHit::Edge(k))
}

/// Every vertex and edge in focus order (vertices by id, then edges by id),
/// for the keyboard's next/previous element.
pub fn focus_order(g: &FreeSource) -> Vec<FreeHit> {
    g.vertices.keys().map(|k| FreeHit::Vertex(*k)).chain(g.edges.keys().map(|k| FreeHit::Edge(*k))).collect()
}

/// The Edge state as a selector key (`cross`, `flip`, `wall-along`, `wall-across`).
pub fn state_key(s: EdgeState) -> &'static str {
    match s {
        EdgeState::Cross => "cross",
        EdgeState::Flip => "flip",
        EdgeState::WallAlong => "wall-along",
        EdgeState::WallAcross => "wall-across",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_format::Document;
    use knotwork_geom::Style;
    use proptest::prelude::*;

    // Frozen pre-optimization guard: compare the exact refusal, not just acceptance.
    fn reference_move_conflict(g: &FreeSource, id: FreeVertexId, to: P2) -> Option<Refusal> {
        if !g.vertices.contains_key(&id) {
            return Some(Refusal::Missing);
        }
        for (k, v) in &g.vertices {
            if *k != id && to.dist(P2::new(v.pos[0], v.pos[1])) < MIN_VERTEX_GAP_MM {
                return Some(Refusal::TooClose);
            }
        }
        let mut moved = g.clone();
        moved.vertices.get_mut(&id).unwrap().pos = [to.x, to.y];
        for e in moved.edges.values() {
            if e.a != id
                && e.b != id
                && let Some(p) = edge_polyline(&moved, e)
                && dist_to_polyline(to, &p) < ON_EDGE_MM
            {
                return Some(Refusal::ThroughVertex);
            }
        }
        for (eid, e) in &moved.edges {
            if (e.a == id || e.b == id)
                && let Some(r) = edge_conflict(&moved, e.a, e.b, e.bend, Some(*eid))
            {
                return Some(r);
            }
        }
        None
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]
        #[test]
        fn move_guard_matches_original(
            vertices in prop::collection::vec((-100i16..100, -100i16..100), 0..16),
            edges in prop::collection::vec((0u32..18, 0u32..18, any::<i8>()), 0..32),
            id in 0u32..18,
            targets in prop::collection::vec((-120i16..120, -120i16..120), 1..8),
        ) {
            let mut g = FreeSource::new();
            for (x, y) in vertices {
                g.add_vertex([f64::from(x) / 4.0, f64::from(y) / 4.0]);
            }
            // Deliberately include loops, parallel edges, missing ends and invalid
            // starting geometry: the optimization must not assume a valid Source.
            for (a, b, bend) in edges {
                let e = g.add_edge(FreeVertexId(a), FreeVertexId(b));
                g.edges.get_mut(&e).unwrap().bend = bend;
            }
            let mut guard = MoveGuard::new(&g, FreeVertexId(id));
            for (x, y) in targets {
                let to = P2::new(f64::from(x) / 4.0, f64::from(y) / 4.0);
                let expected = reference_move_conflict(&g, FreeVertexId(id), to);
                prop_assert_eq!(move_conflict(&g, FreeVertexId(id), to), expected);
                prop_assert_eq!(guard.check(to), expected);
            }
        }
    }

    #[test]
    fn cached_guard_matches_original_on_valid_parallel_graph_and_tolerances() {
        let (mut d, ids) = triangle();
        for _ in 0..2 {
            let (op, _) = add_edge(&d, ids[0], ids[1]).unwrap();
            d = apply(&d, &op);
        }
        let g = free(&d).unwrap();
        let mut guard = MoveGuard::new(g, ids[0]);
        let mut accepted = 0;
        let mut refused = 0;
        for y in 0..100 {
            for x in 0..100 {
                let to = P2::new(f64::from(x), f64::from(y));
                let expected = reference_move_conflict(g, ids[0], to);
                assert_eq!(guard.check(to), expected, "{to:?}");
                if expected.is_none() {
                    accepted += 1;
                } else {
                    refused += 1;
                }
            }
        }
        assert!(accepted > 100 && refused > 100);
        for delta in [-1e-9, 0.0, 1e-9] {
            for to in [P2::new(50.0, 70.0 + ON_EDGE_MM + delta), P2::new(20.0 - MIN_VERTEX_GAP_MM + delta, 70.0)] {
                assert_eq!(guard.check(to), reference_move_conflict(g, ids[0], to));
            }
        }
        // Isolated and loop vertices retain their old interpretation as well.
        let mut g = FreeSource::new();
        let a = g.add_vertex([0.0, 0.0]);
        let b = g.add_vertex([10.0, 0.0]);
        g.add_edge(a, a);
        g.add_edge(a, b);
        for to in [P2::new(0.0, 1.0), P2::new(10.0, 0.0), P2::new(f64::NAN, 1.0), P2::new(f64::INFINITY, 0.0)] {
            assert_eq!(MoveGuard::new(&g, a).check(to), reference_move_conflict(&g, a, to));
        }
    }

    fn apply(d: &Design, op: &Op) -> Design {
        let mut doc = Document::new(d.clone(), Style::default());
        op.apply(&mut doc).unwrap();
        doc.design
    }

    fn triangle() -> (Design, [FreeVertexId; 3]) {
        let mut d = Design::free(FreeSource::new());
        let mut ids = [FreeVertexId(0); 3];
        for (i, at) in [P2::new(50.0, 20.0), P2::new(80.0, 70.0), P2::new(20.0, 70.0)].into_iter().enumerate() {
            let (op, id) = add_vertex(&d, at).unwrap();
            d = apply(&d, &op);
            ids[i] = id;
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (op, _) = add_edge(&d, ids[a], ids[b]).unwrap();
            d = apply(&d, &op);
        }
        (d, ids)
    }

    #[test]
    fn triangle_is_a_trefoil() {
        let (d, _) = triangle();
        let k = d.weave().unwrap();
        assert_eq!((k.strands().len(), k.crossings().len()), (1, 3));
        assert_eq!(knotwork_core::known_knot(&k, &d), Some(knotwork_core::KnownKnot::Trefoil));
    }

    #[test]
    fn crossing_edges_loops_and_vertices_on_edges_are_refused() {
        let (mut d, ids) = triangle();
        // A fourth vertex outside, then an edge through the triangle is refused.
        let (op, v) = add_vertex(&d, P2::new(50.0, 100.0)).unwrap();
        d = apply(&d, &op);
        assert_eq!(add_edge(&d, v, ids[0]).err(), Some(Refusal::Crosses));
        assert_eq!(add_edge(&d, v, v).err(), Some(Refusal::Loop));
        // On an edge, or on a vertex.
        assert_eq!(add_vertex(&d, P2::new(50.0, 70.0)).err(), Some(Refusal::ThroughVertex));
        assert_eq!(add_vertex(&d, P2::new(50.5, 20.5)).err(), Some(Refusal::TooClose));
        // Edges meeting at a vertex are fine.
        assert!(add_edge(&d, v, ids[1]).is_ok());
        // An edge passing through a vertex is refused: (20,70)–(80,70) exists; a
        // vertex at (110, 70) joined to (20, 70) passes through (80, 70).
        let (op, w) = add_vertex(&d, P2::new(110.0, 70.0)).unwrap();
        d = apply(&d, &op);
        assert_eq!(add_edge(&d, w, ids[2]).err(), Some(Refusal::ThroughVertex));
    }

    #[test]
    fn parallel_edges_bend_apart_and_a_fourth_is_refused() {
        let (mut d, ids) = triangle();
        let (op, e1) = add_edge(&d, ids[1], ids[0]).unwrap();
        d = apply(&d, &op);
        let g = free(&d).unwrap();
        assert_eq!(g.edges[&e1].bend, 1, "the reverse of a straight edge bends to one side");
        let (op, e2) = add_edge(&d, ids[0], ids[1]).unwrap();
        d = apply(&d, &op);
        // e1 is stored b→a with bend 1, i.e. bend −1 seen from a→b: the new a→b edge takes +1.
        assert_eq!(free(&d).unwrap().edges[&e2].bend, 1);
        assert_eq!(add_edge(&d, ids[0], ids[1]).err(), Some(Refusal::Parallel));
        assert!(layout_conflict(free(&d).unwrap()).is_none());
        assert!(d.weave().is_ok());
    }

    #[test]
    fn moves_that_cross_are_refused() {
        let (d, ids) = triangle();
        let g = free(&d).unwrap();
        assert!(move_conflict(g, ids[0], P2::new(50.0, 30.0)).is_none());
        // Dragging the apex below the base flips the triangle through its base.
        assert!(move_conflict(g, ids[0], P2::new(50.0, 70.2)).is_some());
        assert_eq!(move_vertex(&d, ids[0], P2::new(20.5, 70.0)).err(), Some(Refusal::TooClose));
    }

    #[test]
    fn delete_and_undo_round_trip_with_flips_and_terminations() {
        let (mut d, ids) = triangle();
        d.flips.insert(EdgeRef::Free(FreeEdgeId(0)));
        d.terminations.push(Termination {
            at: knotwork_core::DartRef {
                edge: EdgeRef::Free(FreeEdgeId(1)),
                end: knotwork_core::EdgeEnd::A,
                hand: knotwork_core::Hand::Left,
            },
            kind: knotwork_core::TerminationKind::Point,
        });
        let op = delete_vertex(&d, ids[1]).unwrap();
        let after = apply(&d, &op);
        let g = free(&after).unwrap();
        assert_eq!((g.vertices.len(), g.edges.len()), (2, 1));
        assert!(after.flips.is_empty() && after.terminations.is_empty());
        assert_eq!(apply(&after, &op.invert()), d);
        let op = delete_edge(&d, FreeEdgeId(2)).unwrap();
        assert_eq!(apply(&apply(&d, &op), &op.invert()), d);
    }

    #[test]
    fn state_cycle_follows_07_13() {
        use EdgeState::*;
        let seq = |sandbox| {
            let mut s = Cross;
            let mut v = vec![s];
            for _ in 0..4 {
                s = next_state(s, false, sandbox);
                v.push(s);
            }
            v
        };
        assert_eq!(seq(true), vec![Cross, Flip, WallAlong, WallAcross, Cross]);
        assert_eq!(seq(false), vec![Cross, WallAlong, WallAcross, Cross, WallAlong]);
        assert_eq!(next_state(Cross, true, true), WallAcross);
        assert_eq!(next_state(Flip, false, false), WallAlong);
    }

    #[test]
    fn relax_is_deterministic_keeps_pins_and_planarity() {
        let (mut d, ids) = triangle();
        // Squash the triangle; relax should spread it again.
        d = apply(&d, &move_vertex(&d, ids[0], P2::new(50.0, 62.0)).unwrap());
        d = apply(&d, &set_pin(&d, ids[2], true).unwrap());
        let a = relax(&d).unwrap().unwrap();
        let b = relax(&d).unwrap().unwrap();
        assert_eq!(a, b, "deterministic");
        let r = apply(&d, &a);
        let g = free(&r).unwrap();
        assert_eq!(g.vertices[&ids[2]].pos, [20.0, 70.0], "pinned vertices stay");
        assert!(layout_conflict(g).is_none());
        let (p0, p1, p2) = (pos(g, ids[0]).unwrap(), pos(g, ids[1]).unwrap(), pos(g, ids[2]).unwrap());
        let area = (orient(p0, p1, p2) / 2.0).abs();
        assert!(area > 300.0, "the squashed triangle opened up: {area}");
        assert_eq!(r.weave().unwrap().crossings().len(), 3);
        assert_eq!(apply(&r, &a.invert()), d);
    }

    #[test]
    fn hits_prefer_vertices() {
        let (d, ids) = triangle();
        let g = free(&d).unwrap();
        assert_eq!(hit(g, P2::new(51.0, 21.0), 3.0, 2.0), Some(FreeHit::Vertex(ids[0])));
        assert_eq!(hit(g, P2::new(50.0, 71.0), 3.0, 2.0), Some(FreeHit::Edge(FreeEdgeId(1))));
        assert_eq!(hit(g, P2::new(50.0, 50.0), 3.0, 2.0), None);
    }
}
