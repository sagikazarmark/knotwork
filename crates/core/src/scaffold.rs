//! The Scaffold: a planar graph with a rotation system and an Edge state per edge.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use crate::border::border_builder;
use crate::capsule::place_capsules;
use crate::design::{FreeSource, GridSource, PivotKind, Source};
use crate::lattice::{lattice_builder, polar_builder};
use crate::{
    Break, Cell, DartRef, Design, EdgeEnd, EdgeRef, Error, FreeEdgeId, FreeVertexId, Hand, Pivot, Side, Termination,
    TerminationKind, WeaveMode,
};

pub(crate) const NONE: u32 = u32::MAX;

/// What happens at an edge's midpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EdgeState {
    /// A normal crossing.
    #[default]
    Cross,
    /// A crossing with over/under inverted.
    Flip,
    /// No crossing; strands run along the edge on either side (edge contraction).
    WallAlong,
    /// No crossing; strands turn back across the edge's line (edge deletion).
    WallAcross,
}

impl EdgeState {
    /// True for `Cross` and `Flip`.
    pub const fn is_crossing(self) -> bool {
        matches!(self, EdgeState::Cross | EdgeState::Flip)
    }
}

/// Key of a Scaffold vertex (dense index, stable for a given Source shape).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexKey(pub u32);
/// Key of a Scaffold edge. Grid edges are numbered in Pivot `(y, x)` order, so a
/// Break toggle keeps every key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeKey(pub u32);
/// Key of a dart (half-edge): edge `e` owns darts `2e` (leaving end A) and `2e + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DartKey(pub u32);
/// Index of a Scaffold face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FaceId(pub u32);

impl DartKey {
    /// The edge this dart belongs to.
    pub const fn edge(self) -> EdgeKey {
        EdgeKey(self.0 / 2)
    }
    /// The opposite dart of the same edge.
    pub const fn twin(self) -> DartKey {
        DartKey(self.0 ^ 1)
    }
    /// Which end of its edge the dart leaves from.
    pub const fn end(self) -> EdgeEnd {
        if self.0.is_multiple_of(2) { EdgeEnd::A } else { EdgeEnd::B }
    }
}

impl EdgeKey {
    /// The dart leaving `end`.
    pub const fn dart(self, end: EdgeEnd) -> DartKey {
        match end {
            EdgeEnd::A => DartKey(2 * self.0),
            EdgeEnd::B => DartKey(2 * self.0 + 1),
        }
    }
}

/// Where a Scaffold element came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// A Grid cell (vertex).
    Cell(Cell),
    /// A Grid Pivot (edge).
    Pivot(Pivot),
    /// The outside end of an open-border stub at this perimeter Pivot (vertex).
    Stub(Pivot),
    /// A Free-graph vertex.
    FreeVertex(FreeVertexId),
    /// A Free-graph edge.
    FreeEdge(FreeEdgeId),
    /// Several cells of one ring merged into one vertex (a Polar disc centre,
    /// rosette polygon corner or half-ring hub), named by its first cell.
    Hub(Cell),
    /// A honeycomb vertex: the triangle of the triangular lattice whose centre it
    /// is, in tripled axial coordinates (`(3i + 1, 3j + 1)` up, `(3i + 2, 3j + 2)` down).
    Triangle {
        /// Tripled first axial coordinate.
        x: i32,
        /// Tripled second axial coordinate.
        y: i32,
    },
}

impl Origin {
    /// A stable 64-bit key used by fingerprints and identity matching.
    pub fn key(self) -> u64 {
        let pack = |tag: u64, a: i32, b: i32| {
            (tag << 60) | ((a as u32 as u64 & 0x3FFF_FFFF) << 30) | (b as u32 as u64 & 0x3FFF_FFFF)
        };
        match self {
            Origin::Cell(c) => pack(1, c.row as i32, c.col as i32),
            Origin::Pivot(p) => pack(2, p.y, p.x),
            Origin::Stub(p) => pack(3, p.y, p.x),
            Origin::FreeVertex(v) => (4 << 60) | u64::from(v.0),
            Origin::FreeEdge(e) => (5 << 60) | u64::from(e.0),
            Origin::Hub(c) => pack(6, c.row as i32, c.col as i32),
            Origin::Triangle { x, y } => pack(7, y, x),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Vertex {
    pub(crate) first: u32,
    pub(crate) degree: u32,
    pub(crate) origin: Origin,
    pub(crate) pos: [f64; 2],
    component: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct Edge {
    state: EdgeState,
    pub(crate) origin: Origin,
    pub(crate) stub: bool,
}

impl Edge {
    pub(crate) fn set_state(&mut self, s: EdgeState) {
        self.state = s;
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Dart {
    pub(crate) vertex: u32,
    pub(crate) ccw: u32,
    cw: u32,
}

#[derive(Clone, Debug)]
struct Face {
    first: u32,
    len: u32,
    area: f64,
    outer: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum EdgeLookup {
    Grid { w: i32, h: i32, idx: Vec<u32> },
    Map(BTreeMap<EdgeRef, u32>),
}

/// Which face (or vertex) of a built Scaffold is the unbounded one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OuterRule {
    /// The face of smallest signed area per component (planar positions).
    MinArea,
    /// The face beside this dart is the outer face of its component; MinArea for the others.
    Face(u32),
    /// No outer face: the Region around this vertex is the unbounded one (a hub at infinity).
    Vertex(u32),
    /// No outer face at all (a torus).
    None,
}

/// A debug/test finding from [`Scaffold::check_invariants`].
#[derive(Clone, Debug, PartialEq)]
pub enum InvariantFailure {
    /// The rotation around a vertex is not a single consistent cycle.
    Rotation(VertexKey),
    /// `cw` is not the inverse of `ccw` at a dart.
    CwNotInverse(DartKey),
    /// A face orbit is inconsistent.
    Face(DartKey),
    /// `V − E + F ≠ 2` for a component (the rotation system is not planar; on a
    /// torus-wrapped Source `0` is accepted as well).
    Euler {
        /// The component.
        component: u32,
        /// The computed characteristic.
        chi: i64,
    },
}

/// The planar graph every algorithm operates on. Immutable after build.
#[derive(Clone, Debug)]
pub struct Scaffold {
    vertices: Vec<Vertex>,
    edges: Vec<Edge>,
    darts: Vec<Dart>,
    faces: Vec<Face>,
    face_of_dart: Vec<u32>,
    components: u32,
    terminated: BTreeMap<u32, TerminationKind>,
    /// Terminated corners that are synthetic run-offs (open-border stubs), not
    /// Terminations of the Design: exempt from the parity rule.
    run_off: BTreeSet<u32>,
    /// Merges: the swap involution σ on half-pass codes; a walk whose natural next
    /// half-pass is a key continues at the value.
    merge_in: BTreeMap<u32, u32>,
    /// Merged corner pairs.
    merges: Vec<(u32, u32)>,
    lookup: EdgeLookup,
    global_flip: bool,
    genus: u32,
    outer_vertex: Option<u32>,
}

pub(crate) struct Builder {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) edges: Vec<Edge>,
    pub(crate) darts: Vec<Dart>,
    /// 1 for a torus-wrapped Source, else 0.
    pub(crate) genus: u32,
    pub(crate) outer: OuterRule,
    /// Stub edges whose far corner ends in a Termination of the Design (Border
    /// ends) rather than a run-off.
    pub(crate) stub_kind: BTreeMap<u32, TerminationKind>,
}

impl Builder {
    pub(crate) fn new() -> Builder {
        Builder {
            vertices: Vec::new(),
            edges: Vec::new(),
            darts: Vec::new(),
            genus: 0,
            outer: OuterRule::MinArea,
            stub_kind: BTreeMap::new(),
        }
    }
    pub(crate) fn vertex(&mut self, origin: Origin, pos: [f64; 2]) -> u32 {
        self.vertices.push(Vertex { first: NONE, degree: 0, origin, pos, component: 0 });
        (self.vertices.len() - 1) as u32
    }
    pub(crate) fn edge(&mut self, a: u32, b: u32, state: EdgeState, origin: Origin, stub: bool) -> u32 {
        self.edges.push(Edge { state, origin, stub });
        self.darts.push(Dart { vertex: a, ccw: NONE, cw: NONE });
        self.darts.push(Dart { vertex: b, ccw: NONE, cw: NONE });
        (self.edges.len() - 1) as u32
    }
    /// Drops the vertices flagged in `dead` (which must have no darts left) and
    /// renumbers the others in order.
    pub(crate) fn remove_vertices(&mut self, dead: &[bool]) {
        if !dead.iter().any(|d| *d) {
            return;
        }
        let mut new_id = vec![NONE; self.vertices.len()];
        let mut kept = Vec::with_capacity(self.vertices.len());
        for (i, v) in self.vertices.drain(..).enumerate() {
            if !dead.get(i).copied().unwrap_or(false) {
                new_id[i] = kept.len() as u32;
                kept.push(v);
            }
        }
        self.vertices = kept;
        for d in &mut self.darts {
            d.vertex = new_id[d.vertex as usize];
        }
        self.outer = match self.outer {
            OuterRule::Vertex(v) => OuterRule::Vertex(new_id[v as usize]),
            o => o,
        };
    }

    /// Links the given darts (already in CCW order) around their vertex.
    pub(crate) fn rotation(&mut self, v: u32, darts: &[u32]) {
        let n = darts.len();
        self.vertices[v as usize].degree = n as u32;
        self.vertices[v as usize].first = darts.first().copied().unwrap_or(NONE);
        for i in 0..n {
            let d = darts[i] as usize;
            self.darts[d].ccw = darts[(i + 1) % n];
            self.darts[d].cw = darts[(i + n - 1) % n];
        }
    }
}

pub(crate) fn break_state(p: Pivot, b: Break) -> EdgeState {
    // A Break parallel to the edge joins the two cell centres (Wall-along); a Break
    // perpendicular to it joins the two primary dots (Wall-across).
    let edge_horizontal = p.joins_horizontal_neighbours();
    match (b, edge_horizontal) {
        (Break::None, _) => EdgeState::Cross,
        (Break::Horizontal, true) | (Break::Vertical, false) => EdgeState::WallAlong,
        (Break::Vertical, true) | (Break::Horizontal, false) => EdgeState::WallAcross,
    }
}

pub(crate) fn grid_builder(g: &GridSource, design: &Design) -> Result<(Builder, EdgeLookup), Error> {
    g.validate()?;
    let cols = g.cols as i32;
    let rows = g.cell_rows() as i32;
    let (w, h) = (2 * cols, 2 * rows);
    let mut b = Builder::new();
    let mut cell_vertex = vec![NONE; (cols * rows) as usize];
    for row in 0..rows {
        for col in 0..cols {
            let c = Cell::new(col as u32, row as u32);
            if g.is_live(c) {
                let (x, y) = c.centre();
                cell_vertex[(row * cols + col) as usize] = b.vertex(Origin::Cell(c), [f64::from(x), f64::from(y)]);
            }
        }
    }
    let vid = |c: Cell| cell_vertex[(c.row as i32 * cols + c.col as i32) as usize];
    let open = g.border.open_sides();
    let mut idx = vec![NONE; ((w + 1) * (h + 1)) as usize];
    let mut stubs = Vec::new();
    for y in 0..=h {
        for x in 0..=w {
            let p = Pivot::new(x, y);
            if !p.has_pivot_parity() {
                continue;
            }
            let flip = design.flips.contains(&EdgeRef::Pivot(p));
            let crossing = if flip { EdgeState::Flip } else { EdgeState::Cross };
            let e = match g.pivot_kind(p) {
                PivotKind::Interior { a, b: bb } => {
                    if !(g.is_live(a) && g.is_live(bb)) {
                        continue;
                    }
                    let state = if g.is_fixed_pivot(p) {
                        EdgeState::WallAlong
                    } else {
                        match break_state(p, g.break_at(p)) {
                            EdgeState::Cross => crossing,
                            s => s,
                        }
                    };
                    b.edge(vid(a), vid(bb), state, Origin::Pivot(p), false)
                }
                PivotKind::Perimeter { cell, side } => {
                    if !(open.contains(side) && g.is_live(cell)) {
                        continue;
                    }
                    let (dx, dy) = match side {
                        Side::N => (0, -1),
                        Side::E => (1, 0),
                        Side::S => (0, 1),
                        Side::W => (-1, 0),
                    };
                    let s = b.vertex(Origin::Stub(p), [f64::from(x + dx), f64::from(y + dy)]);
                    let e = b.edge(vid(cell), s, crossing, Origin::Pivot(p), true);
                    stubs.push((s, 2 * e + 1));
                    e
                }
                PivotKind::Outside => continue,
            };
            idx[(y * (w + 1) + x) as usize] = e;
        }
    }
    // Rotation: E, N, W, S is counter-clockwise on screen (+y down).
    for row in 0..rows {
        for col in 0..cols {
            let c = Cell::new(col as u32, row as u32);
            let v = vid(c);
            if v == NONE {
                continue;
            }
            let (x, y) = c.centre();
            let mut ds = [0u32; 4];
            let mut n = 0;
            for (px, py, own_end_a) in [(x + 1, y, true), (x, y - 1, false), (x - 1, y, false), (x, y + 1, true)] {
                let e = idx[(py * (w + 1) + px) as usize];
                if e != NONE {
                    // Interior edges: A is the west/north cell. Stubs: A is the cell.
                    let is_a = b.edges[e as usize].stub || own_end_a;
                    ds[n] = if is_a { 2 * e } else { 2 * e + 1 };
                    n += 1;
                }
            }
            b.rotation(v, &ds[..n]);
        }
    }
    for (s, d) in stubs {
        b.rotation(s, &[d]);
    }
    Ok((b, EdgeLookup::Grid { w, h, idx }))
}

fn free_builder(g: &FreeSource, design: &Design) -> Result<(Builder, EdgeLookup), Error> {
    if g.vertices.is_empty() {
        return Err(Error::EmptySource);
    }
    let mut b = Builder::new();
    let mut index = BTreeMap::new();
    for (id, v) in &g.vertices {
        if !(v.pos[0].is_finite() && v.pos[1].is_finite()) {
            return Err(Error::Unsupported("non-finite vertex position"));
        }
        index.insert(*id, b.vertex(Origin::FreeVertex(*id), v.pos));
    }
    let mut lookup = BTreeMap::new();
    // (vertex, quantised angle, dart)
    let mut around: Vec<(u32, i64, u32)> = Vec::new();
    for (id, e) in &g.edges {
        let va = *index.get(&e.a).ok_or(Error::MissingVertex(e.a.0))?;
        let vb = *index.get(&e.b).ok_or(Error::MissingVertex(e.b.0))?;
        let mut state = e.state;
        if design.flips.contains(&EdgeRef::Free(*id)) {
            state = match state {
                EdgeState::Cross => EdgeState::Flip,
                EdgeState::Flip => EdgeState::Cross,
                s => s,
            };
        }
        let k = b.edge(va, vb, state, Origin::FreeEdge(*id), false);
        lookup.insert(EdgeRef::Free(*id), k);
        let pa = b.vertices[va as usize].pos;
        let pb = b.vertices[vb as usize].pos;
        let bend = f64::from(e.bend.clamp(-1, 1));
        let (ca, cb) = if va != vb {
            let (dx, dy) = (pb[0] - pa[0], pb[1] - pa[1]);
            let len = libm::hypot(dx, dy);
            if len == 0.0 {
                return Err(Error::Unsupported("zero-length edge"));
            }
            let mid = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
            let ctrl = [mid[0] - dy / len * bend * len / 4.0, mid[1] + dx / len * bend * len / 4.0];
            (ctrl, ctrl)
        } else {
            // A loop: two control points on a nominal circle, `+` dart first.
            let base = bend * core::f64::consts::FRAC_PI_2;
            let c1 = [pa[0] + libm::cos(base + 0.4), pa[1] - libm::sin(base + 0.4)];
            let c2 = [pa[0] + libm::cos(base - 0.4), pa[1] - libm::sin(base - 0.4)];
            (c2, c1)
        };
        let angle = screen_angle;
        around.push((va, angle(pa, ca), 2 * k));
        around.push((vb, angle(pb, cb), 2 * k + 1));
    }
    rotations_by_angle(&mut b, around);
    Ok((b, EdgeLookup::Map(lookup)))
}

/// Links every vertex's darts in counter-clockwise order from `(vertex, quantised
/// angle, dart)` triples (ties by dart key).
pub(crate) fn rotations_by_angle(b: &mut Builder, mut around: Vec<(u32, i64, u32)>) {
    around.sort_unstable();
    let mut i = 0;
    while i < around.len() {
        let v = around[i].0;
        let mut j = i;
        while j < around.len() && around[j].0 == v {
            j += 1;
        }
        let ds: Vec<u32> = around[i..j].iter().map(|t| t.2).collect();
        b.rotation(v, &ds);
        i = j;
    }
}

/// Counter-clockwise screen angle (+y down) of `to − from`, quantised for sorting.
pub(crate) fn screen_angle(from: [f64; 2], to: [f64; 2]) -> i64 {
    let a = libm::atan2(-(to[1] - from[1]), to[0] - from[0]);
    libm::round(a * 1e9) as i64
}

impl Scaffold {
    pub(crate) fn build(design: &Design) -> Result<Scaffold, Error> {
        let (mut b, mut lookup) = match &design.source {
            Source::Grid(g) => grid_builder(g, design)?,
            Source::Free(g) => free_builder(g, design)?,
            Source::Polar(p) => polar_builder(p, design)?,
            Source::Lattice(l) => lattice_builder(l, design, false)?,
            Source::Border(s) => {
                let (b, l, _) = border_builder(s, design)?;
                (b, l)
            }
        };
        let placed = !design.capsules.is_empty();
        let mut extra = Vec::new();
        if placed {
            let (l, t) = place_capsules(&mut b, lookup, design)?;
            lookup = l;
            extra = t;
        }
        let sc = Scaffold::assemble(b, lookup, design, &extra)?;
        if placed && sc.check_invariants().iter().any(|f| matches!(f, InvariantFailure::Euler { .. })) {
            // Port links that cross each other: the rotation system is not planar.
            return Err(Error::NonPlanar);
        }
        Ok(sc)
    }

    /// The Scaffold of a cylinder- or torus-wrapped Source cut open along its seams,
    /// for drawing the unrolled strip: every seam edge in state Cross, Flip or
    /// Wall-along becomes two open-border stubs — one on each side of the strip, at
    /// the seam Pivot `(0, y)` and at its copy `(2·cols, y)` (resp. `(x, 0)` and
    /// `(x, 2·rows)`) — ending in `Point` Terminations, and a Wall-across seam edge
    /// is left out (strands turn back on both sides). For every other Source this
    /// equals [`Design::scaffold`]. Map its Knot back with [`crate::Knot::unrolled`].
    pub fn build_unrolled(design: &Design) -> Result<Scaffold, Error> {
        match &design.source {
            Source::Lattice(l) if l.is_wrapped() => {
                let (b, lookup) = lattice_builder(l, design, true)?;
                Scaffold::assemble(b, lookup, design, &[])
            }
            _ => Scaffold::build(design),
        }
    }

    fn assemble(mut b: Builder, lookup: EdgeLookup, design: &Design, extra: &[Termination]) -> Result<Scaffold, Error> {
        if let WeaveMode::Twill { .. } = design.weave {
            return Err(Error::Unsupported("twill weave (not yet supported)"));
        }
        let outer = b.outer;
        let mut sc = Scaffold {
            vertices: b.vertices,
            edges: b.edges,
            darts: b.darts,
            faces: Vec::new(),
            face_of_dart: Vec::new(),
            components: 0,
            terminated: BTreeMap::new(),
            run_off: BTreeSet::new(),
            merge_in: BTreeMap::new(),
            merges: Vec::new(),
            lookup,
            global_flip: design.global_flip,
            genus: b.genus,
            outer_vertex: match outer {
                OuterRule::Vertex(v) => Some(v),
                _ => None,
            },
        };
        for e in 0..sc.edges.len() {
            if sc.edges[e].stub {
                let corner = 2 * e as u32 + 1;
                match b.stub_kind.remove(&(e as u32)) {
                    // A Border end: a Termination of the requested kind.
                    Some(k) => {
                        sc.terminated.insert(corner, k);
                    }
                    // An open-border stub: a Point run-off; the strand leaves the panel.
                    None => {
                        sc.terminated.insert(corner, TerminationKind::Point);
                        sc.run_off.insert(corner);
                    }
                }
            }
        }
        let mut merges = Vec::new();
        for t in design.terminations.iter().chain(extra) {
            let corner = sc.corner_of_ref(t.at).ok_or(Error::InvalidTermination(t.at))?;
            match &t.kind {
                TerminationKind::Merge { with } => {
                    let other = sc.corner_of_ref(*with).ok_or(Error::InvalidTermination(*with))?;
                    merges.push((corner, other, t.at));
                }
                k => {
                    sc.terminated.insert(corner, k.clone());
                    sc.run_off.remove(&corner);
                }
            }
        }
        for (a, c, at) in merges {
            sc.add_merge(a, c, at)?;
        }
        sc.compute_components();
        sc.compute_faces(outer);
        Ok(sc)
    }

    /// Joins the strand pieces at corners `a` and `c` crosswise (a Merge):
    /// both pieces are cut and each cut end continues out of the other corner. Of
    /// the two ways to pair the four ends, the one whose connectors (entry edge of
    /// one corner to exit edge of the other) are shorter is taken.
    fn add_merge(&mut self, a: u32, c: u32, at: DartRef) -> Result<(), Error> {
        if a == c {
            return Err(Error::InvalidTermination(at));
        }
        if self.merges.iter().any(|m| *m == (a, c) || *m == (c, a)) {
            return Ok(());
        }
        for x in [a, c] {
            let used = self.merges.iter().any(|m| m.0 == x || m.1 == x);
            let cut = self.terminated.contains_key(&x) && !self.run_off.contains(&x);
            if used || cut {
                return Err(Error::InvalidTermination(at));
            }
            // A merged run-off is no longer an end.
            self.terminated.remove(&x);
            self.run_off.remove(&x);
        }
        let mid = |d: u32| {
            let e = (d / 2) as usize;
            let p = self.vertices[self.darts[2 * e].vertex as usize].pos;
            let q = self.vertices[self.darts[2 * e + 1].vertex as usize].pos;
            [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]
        };
        let d = |p: [f64; 2], q: [f64; 2]| libm::hypot(p[0] - q[0], p[1] - q[1]);
        let (ca, cc) = (self.darts[a as usize].ccw, self.darts[c as usize].ccw);
        // Half-passes in corner x: 2x leaves along x (entering from ccw(x)'s edge);
        // 2·ccw(x) + 1 leaves along ccw(x).
        let alpha = 2 * a;
        let straight = d(mid(ca), mid(c)) + d(mid(cc), mid(a));
        let crossed = d(mid(ca), mid(cc)) + d(mid(c), mid(a));
        let beta = if crossed < straight - 1e-9 { 2 * cc + 1 } else { 2 * c };
        // σ swaps α ↔ β and their reverses: a strand arriving at one corner leaves
        // through the other, and the reverse walk is σ∘rev-conjugate.
        let (ra, rb) = (self.reverse_code(alpha), self.reverse_code(beta));
        for (x, y) in [(alpha, beta), (ra, rb)] {
            self.merge_in.insert(x, y);
            self.merge_in.insert(y, x);
        }
        self.merges.push((a, c));
        Ok(())
    }

    /// The strand successor of half-pass code `s`, Merges included.
    pub(crate) fn walk_code(&self, s: u32) -> u32 {
        if self.merges.is_empty() {
            return self.next_code(s);
        }
        self.sigma(self.next_code(s))
    }

    /// The Merge swap σ (identity off merged corners).
    pub(crate) fn sigma(&self, s: u32) -> u32 {
        self.merge_in.get(&s).copied().unwrap_or(s)
    }

    /// The next half-pass along a Strand **with** Merges: equal to
    /// [`Scaffold::next_half_pass`] except where a Merge joins two corners.
    pub fn walk_next_half_pass(&self, h: crate::HalfPass) -> crate::HalfPass {
        crate::HalfPass::from_code(self.walk_code(h.code()))
    }

    /// The merged corner pairs (each corner named by the dart whose left side it is).
    pub fn merges(&self) -> impl Iterator<Item = (DartKey, DartKey)> + '_ {
        self.merges.iter().map(|(a, c)| (DartKey(*a), DartKey(*c)))
    }

    /// True when the terminated corner is a synthetic run-off (an open-border stub)
    /// rather than a Termination of the Design or a Border end.
    pub fn is_run_off(&self, corner: DartKey) -> bool {
        self.run_off.contains(&corner.0)
    }

    pub(crate) fn has_merges(&self) -> bool {
        !self.merges.is_empty()
    }

    fn corner_of_ref(&self, r: DartRef) -> Option<u32> {
        let e = self.edge_at(r.edge)?;
        let d = e.dart(r.end);
        Some(match r.hand {
            Hand::Left => d.0,
            Hand::Right => self.darts[d.0 as usize].cw,
        })
    }

    fn compute_components(&mut self) {
        let n = self.vertices.len();
        let mut uf = UnionFind::new(n);
        for e in 0..self.edges.len() {
            uf.union(self.darts[2 * e].vertex as usize, self.darts[2 * e + 1].vertex as usize);
        }
        let mut label = vec![NONE; n];
        let mut next = 0;
        for v in 0..n {
            let r = uf.find(v);
            if label[r] == NONE {
                label[r] = next;
                next += 1;
            }
            self.vertices[v].component = label[r];
        }
        self.components = next;
    }

    fn compute_faces(&mut self, rule: OuterRule) {
        let nd = self.darts.len();
        self.face_of_dart = vec![NONE; nd];
        let mut per_component_outer: Vec<(f64, u32)> = vec![(f64::INFINITY, NONE); self.components as usize];
        for start in 0..nd {
            if self.face_of_dart[start] != NONE {
                continue;
            }
            let f = self.faces.len() as u32;
            let mut d = start as u32;
            let mut len = 0;
            let mut area2 = 0.0;
            loop {
                self.face_of_dart[d as usize] = f;
                len += 1;
                let nd = self.face_next(d);
                let p = self.vertices[self.darts[d as usize].vertex as usize].pos;
                let q = self.vertices[self.darts[nd as usize].vertex as usize].pos;
                area2 += p[0] * q[1] - q[0] * p[1];
                d = nd;
                if d == start as u32 {
                    break;
                }
            }
            let area = area2 / 2.0;
            self.faces.push(Face { first: start as u32, len, area, outer: false });
            let comp = self.vertices[self.darts[start].vertex as usize].component as usize;
            if area < per_component_outer[comp].0 {
                per_component_outer[comp] = (area, f);
            }
        }
        match rule {
            OuterRule::None | OuterRule::Vertex(_) => return,
            OuterRule::Face(d) if (d as usize) < nd => {
                let f = self.face_of_dart[d as usize];
                let comp = self.vertices[self.darts[d as usize].vertex as usize].component as usize;
                per_component_outer[comp] = (f64::NEG_INFINITY, f);
            }
            _ => {}
        }
        for (_, f) in per_component_outer {
            if f != NONE {
                self.faces[f as usize].outer = true;
            }
        }
    }

    /// The face orbit successor: the corner beside `d` continues along `ccw(d)`.
    fn face_next(&self, d: u32) -> u32 {
        self.darts[d as usize].ccw ^ 1
    }

    // ---------- read-only accessors ----------

    /// Number of vertices.
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
    /// Number of edges.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
    /// Number of darts (`2 · edges`).
    pub fn dart_count(&self) -> usize {
        self.darts.len()
    }
    /// Number of faces (computed per connected component).
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }
    /// Number of connected components (isolated vertices count).
    pub fn component_count(&self) -> usize {
        self.components as usize
    }
    /// The Design's Global flip, baked in at build.
    pub fn global_flip(&self) -> bool {
        self.global_flip
    }
    /// The genus of the surface the rotation system is drawn on: 1 for a
    /// torus-wrapped Source, 0 otherwise (plane, annulus, cylinder).
    pub fn genus(&self) -> u32 {
        self.genus
    }
    /// The vertex whose Region is the unbounded one when no face is (the hub of a
    /// half-integer Polar ring lies at infinity).
    pub fn outer_vertex(&self) -> Option<VertexKey> {
        self.outer_vertex.map(VertexKey)
    }
    /// All vertex keys.
    pub fn vertices(&self) -> impl Iterator<Item = VertexKey> + '_ {
        (0..self.vertices.len() as u32).map(VertexKey)
    }
    /// All edge keys.
    pub fn edges(&self) -> impl Iterator<Item = EdgeKey> + '_ {
        (0..self.edges.len() as u32).map(EdgeKey)
    }
    /// Abstract position of a vertex (doubled Grid coordinates or Free-graph units; +y down).
    pub fn vertex_pos(&self, v: VertexKey) -> [f64; 2] {
        self.vertices[v.0 as usize].pos
    }
    /// Where a vertex came from.
    pub fn vertex_origin(&self, v: VertexKey) -> Origin {
        self.vertices[v.0 as usize].origin
    }
    /// Degree of a vertex.
    pub fn degree(&self, v: VertexKey) -> usize {
        self.vertices[v.0 as usize].degree as usize
    }
    /// Connected component of a vertex.
    pub fn component_of(&self, v: VertexKey) -> u32 {
        self.vertices[v.0 as usize].component
    }
    /// The darts leaving `v` in counter-clockwise order.
    pub fn darts_of_vertex(&self, v: VertexKey) -> impl Iterator<Item = DartKey> + '_ {
        let vx = &self.vertices[v.0 as usize];
        let mut d = vx.first;
        (0..vx.degree).map(move |_| {
            let k = DartKey(d);
            d = self.darts[d as usize].ccw;
            k
        })
    }
    /// The state of an edge.
    pub fn edge_state(&self, e: EdgeKey) -> EdgeState {
        self.edges[e.0 as usize].state
    }
    /// Where an edge came from (a Pivot for Grid edges and stubs).
    pub fn edge_origin(&self, e: EdgeKey) -> Origin {
        self.edges[e.0 as usize].origin
    }
    /// True for an open-border stub edge.
    pub fn is_stub(&self, e: EdgeKey) -> bool {
        self.edges[e.0 as usize].stub
    }
    /// The vertices at ends A and B of an edge.
    pub fn edge_endpoints(&self, e: EdgeKey) -> (VertexKey, VertexKey) {
        (VertexKey(self.darts[2 * e.0 as usize].vertex), VertexKey(self.darts[2 * e.0 as usize + 1].vertex))
    }
    /// The vertex a dart leaves.
    pub fn dart_vertex(&self, d: DartKey) -> VertexKey {
        VertexKey(self.darts[d.0 as usize].vertex)
    }
    /// Next dart counter-clockwise around the dart's vertex.
    pub fn ccw(&self, d: DartKey) -> DartKey {
        DartKey(self.darts[d.0 as usize].ccw)
    }
    /// Next dart clockwise around the dart's vertex.
    pub fn cw(&self, d: DartKey) -> DartKey {
        DartKey(self.darts[d.0 as usize].cw)
    }
    /// The face containing the corner between `d` and `ccw(d)`.
    pub fn face_of(&self, d: DartKey) -> FaceId {
        FaceId(self.face_of_dart[d.0 as usize])
    }
    /// The darts of a face, starting anywhere; each dart stands for the corner
    /// between it and its counter-clockwise successor.
    pub fn face_darts(&self, f: FaceId) -> impl Iterator<Item = DartKey> + '_ {
        let face = &self.faces[f.0 as usize];
        let mut d = face.first;
        (0..face.len).map(move |_| {
            let k = DartKey(d);
            d = self.face_next(d);
            k
        })
    }
    /// True for the outer face of a connected component.
    pub fn is_outer_face(&self, f: FaceId) -> bool {
        self.faces[f.0 as usize].outer
    }
    /// Signed area (positive for bounded faces, in abstract units²).
    pub fn face_area(&self, f: FaceId) -> f64 {
        self.faces[f.0 as usize].area
    }
    /// The component of a face.
    pub fn face_component(&self, f: FaceId) -> u32 {
        let d = self.faces[f.0 as usize].first;
        self.vertices[self.darts[d as usize].vertex as usize].component
    }
    /// Direct Pivot lookup, including after a change of Grid dimensions.
    pub(crate) fn has_grid_lookup(&self) -> bool {
        matches!(self.lookup, EdgeLookup::Grid { .. })
    }

    /// The edge at a stable reference, if it exists.
    pub fn edge_at(&self, r: EdgeRef) -> Option<EdgeKey> {
        match (&self.lookup, r) {
            (EdgeLookup::Grid { w, h, idx }, EdgeRef::Pivot(p)) => {
                if p.x < 0 || p.y < 0 || p.x > *w || p.y > *h {
                    return None;
                }
                let e = idx[(p.y * (w + 1) + p.x) as usize];
                (e != NONE).then_some(EdgeKey(e))
            }
            (EdgeLookup::Map(m), r) => m.get(&r).copied().map(EdgeKey),
            _ => None,
        }
    }
    /// The stable reference of an edge.
    pub fn edge_ref(&self, e: EdgeKey) -> EdgeRef {
        match self.edges[e.0 as usize].origin {
            Origin::FreeEdge(id) => EdgeRef::Free(id),
            Origin::Pivot(p) => EdgeRef::Pivot(p),
            o => unreachable!("edge with vertex origin {o:?}"),
        }
    }
    /// The Termination cutting the corner beside `d` (between `d` and `ccw(d)`), if any.
    pub fn termination_at(&self, corner: DartKey) -> Option<&TerminationKind> {
        self.terminated.get(&corner.0)
    }
    /// All terminated corners in key order.
    pub fn terminations(&self) -> impl Iterator<Item = (DartKey, &TerminationKind)> + '_ {
        self.terminated.iter().map(|(k, v)| (DartKey(*k), v))
    }
    pub(crate) fn is_terminated(&self, corner: u32) -> bool {
        !self.terminated.is_empty() && self.terminated.contains_key(&corner)
    }
    pub(crate) fn has_terminations(&self) -> bool {
        !self.terminated.is_empty() || !self.merges.is_empty()
    }
    pub(crate) fn raw_ccw(&self, d: u32) -> u32 {
        self.darts[d as usize].ccw
    }
    pub(crate) fn raw_cw(&self, d: u32) -> u32 {
        self.darts[d as usize].cw
    }
    pub(crate) fn raw_state(&self, d: u32) -> EdgeState {
        self.edges[(d / 2) as usize].state
    }

    /// Debug/test aid: twins, rotation cycles, face orbits and Euler's formula per
    /// component (`V − E + F = 2`, which holds exactly when the rotation system is planar;
    /// `0` is accepted as well on a torus-wrapped Source).
    pub fn check_invariants(&self) -> Vec<InvariantFailure> {
        let mut out = Vec::new();
        for (d, dart) in self.darts.iter().enumerate() {
            if self.darts[dart.ccw as usize].cw != d as u32 {
                out.push(InvariantFailure::CwNotInverse(DartKey(d as u32)));
            }
        }
        for (v, vx) in self.vertices.iter().enumerate() {
            let mut d = vx.first;
            for i in 0..vx.degree {
                if self.darts[d as usize].vertex != v as u32 || (i > 0 && d == vx.first) {
                    out.push(InvariantFailure::Rotation(VertexKey(v as u32)));
                    break;
                }
                d = self.darts[d as usize].ccw;
            }
            if vx.degree > 0 && d != vx.first {
                out.push(InvariantFailure::Rotation(VertexKey(v as u32)));
            }
        }
        let mut seen = vec![0u32; self.darts.len()];
        for f in 0..self.faces.len() {
            for d in self.face_darts(FaceId(f as u32)) {
                seen[d.0 as usize] += 1;
                if self.face_of_dart[d.0 as usize] != f as u32 {
                    out.push(InvariantFailure::Face(d));
                }
            }
        }
        if let Some(d) = seen.iter().position(|n| *n != 1) {
            out.push(InvariantFailure::Face(DartKey(d as u32)));
        }
        let mut chi = vec![0i64; self.components as usize];
        let mut has_edge = vec![false; self.components as usize];
        for v in &self.vertices {
            chi[v.component as usize] += 1;
        }
        for e in 0..self.edges.len() {
            let c = self.vertices[self.darts[2 * e].vertex as usize].component as usize;
            chi[c] -= 1;
            has_edge[c] = true;
        }
        for f in 0..self.faces.len() {
            chi[self.face_component(FaceId(f as u32)) as usize] += 1;
        }
        for (c, x) in chi.iter().enumerate() {
            // An isolated vertex has no face orbit, so its implicit outer face is missing.
            let expect = if has_edge[c] { 2 } else { 1 };
            // On a torus a component may wrap (χ = 0) or not (Masks may cut it to a planar piece).
            let torus_ok = self.genus == 1 && has_edge[c] && *x == 0;
            if *x != expect && !torus_ok {
                out.push(InvariantFailure::Euler { component: c as u32, chi: *x });
            }
        }
        out
    }
}

/// A plain union–find with path halving; the representative of a set is its
/// least member (unions hang the greater root under the lesser), so labels
/// taken from [`UnionFind::find`] are deterministic and order-independent.
#[derive(Clone, Debug)]
pub struct UnionFind {
    parent: Vec<u32>,
}

impl UnionFind {
    /// `n` singletons.
    pub fn new(n: usize) -> UnionFind {
        UnionFind { parent: (0..n as u32).collect() }
    }
    /// The representative of `x`'s set.
    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] as usize != x {
            let p = self.parent[x] as usize;
            self.parent[x] = self.parent[p];
            x = p;
        }
        x
    }
    /// Joins the sets of `a` and `b`; false when they were one already.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        let (lo, hi) = if ra < rb { (ra, rb) } else { (rb, ra) };
        self.parent[hi] = lo as u32;
        true
    }
}
