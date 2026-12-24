//! Medial traversal, over/under, Regions, Validity.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;

use crate::scaffold::{NONE, UnionFind};
use crate::{DartKey, EdgeKey, EdgeState, FaceId, Hand, Scaffold, VertexKey};

/// Index of a Strand within its Knot (canonical order, see [`Knot::strands`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StrandId(pub u32);
/// Index of a Crossing within its Knot (Scaffold edge order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CrossingId(pub u32);
/// Index of a Region within its Knot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionId(pub u32);

/// A position of a Strand: in the corner beside `dart` on `hand`, travelling
/// away from the dart's vertex towards the midpoint of its edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HalfPass {
    /// The dart being travelled along.
    pub dart: DartKey,
    /// Which side of the dart the strand is on.
    pub hand: Hand,
}

impl HalfPass {
    pub(crate) fn code(self) -> u32 {
        2 * self.dart.0 + u32::from(self.hand == Hand::Right)
    }
    pub(crate) fn from_code(c: u32) -> HalfPass {
        HalfPass { dart: DartKey(c / 2), hand: if c.is_multiple_of(2) { Hand::Left } else { Hand::Right } }
    }
}

impl Scaffold {
    /// The next half-pass along a Strand: pass the midpoint of the
    /// dart's edge according to its state, then turn the corner at the far vertex.
    pub fn next_half_pass(&self, h: HalfPass) -> HalfPass {
        HalfPass::from_code(self.next_code(h.code()))
    }

    /// The same strand piece travelled the other way.
    pub fn reverse_half_pass(&self, h: HalfPass) -> HalfPass {
        HalfPass::from_code(self.reverse_code(h.code()))
    }

    /// The corner (named by the dart whose counter-clockwise side it is) a half-pass lies in.
    pub fn corner_of(&self, h: HalfPass) -> DartKey {
        DartKey(self.corner_code(h.code()))
    }

    pub(crate) fn next_code(&self, s: u32) -> u32 {
        let d = s / 2;
        let left = s.is_multiple_of(2);
        let (x, left2) = match self.raw_state(d) {
            EdgeState::Cross | EdgeState::Flip => (d ^ 1, !left),
            EdgeState::WallAlong => (d ^ 1, left),
            EdgeState::WallAcross => (d, left),
        };
        let d2 = if left2 { self.raw_cw(x) } else { self.raw_ccw(x) };
        2 * d2 + u32::from(!left2)
    }

    pub(crate) fn reverse_code(&self, s: u32) -> u32 {
        let d = s / 2;
        if s.is_multiple_of(2) { 2 * self.raw_ccw(d) + 1 } else { 2 * self.raw_cw(d) }
    }

    pub(crate) fn corner_code(&self, s: u32) -> u32 {
        let d = s / 2;
        if s.is_multiple_of(2) { d } else { self.raw_cw(d) }
    }
}

/// One traversal of a Strand through a Crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pass {
    /// The Crossing.
    pub crossing: CrossingId,
    /// True when this Pass is over.
    pub over: bool,
    /// The dart along which the Strand enters the Crossing.
    pub entering: DartKey,
    /// The diagonal class of the Pass: the two Passes of a Crossing have
    /// different hands; the hand does not depend on the direction of travel.
    pub hand: Hand,
    /// Index of the half-pass in [`Strand::route`] that carries this Pass.
    pub route_index: u32,
}

/// A Pass addressed by Strand and index into [`Strand::passes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PassRef {
    /// The Strand.
    pub strand: StrandId,
    /// Index into its passes.
    pub index: u32,
}

/// A stable hash of a Strand's canonical crossing sequence. Displays as
/// `"{crossings}:{hash:016x}"`, the form Documents store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StrandFingerprint {
    /// Number of Passes.
    pub crossings: u32,
    /// FNV-1a 64 of the canonical sequence.
    pub hash: u64,
}

impl fmt::Display for StrandFingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{:016x}", self.crossings, self.hash)
    }
}

impl FromStr for StrandFingerprint {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        let (c, h) = s.split_once(':').ok_or(())?;
        if h.len() != 16 {
            return Err(());
        }
        Ok(StrandFingerprint {
            crossings: c.parse().map_err(|_| ())?,
            hash: u64::from_str_radix(h, 16).map_err(|_| ())?,
        })
    }
}

/// One connected component of the Knot.
#[derive(Clone, Debug, PartialEq)]
pub struct Strand {
    /// Canonical index.
    pub id: StrandId,
    /// Passes in route order.
    pub passes: Vec<Pass>,
    /// False when the Strand ends in Terminations.
    pub closed: bool,
    /// Stable hash of the crossing sequence.
    pub fingerprint: StrandFingerprint,
    /// The half-passes in travel order. For an open Strand the first half-pass
    /// starts at a Termination and [`Strand::end`] is the half-pass where it stops.
    pub route: Vec<HalfPass>,
    /// For an open Strand: the half-pass (in a terminated corner) it arrives in.
    pub end: Option<HalfPass>,
    /// For the circle around an isolated vertex: that vertex (the route is empty).
    pub around: Option<VertexKey>,
}

/// The place where two Passes meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crossing {
    /// Canonical index.
    pub id: CrossingId,
    /// The Scaffold edge whose midpoint this is.
    pub edge: EdgeKey,
    /// The over Pass.
    pub over: PassRef,
    /// The under Pass.
    pub under: PassRef,
    /// True when the edge is in state Flip.
    pub flipped: bool,
}

/// An area bounded by ribbons. `vertex == true` for Regions around Scaffold
/// vertices, `false` for Regions in Scaffold faces; the two classes form the
/// chequerboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// Canonical index.
    pub id: RegionId,
    /// Chequerboard colour: true for vertex Regions.
    pub vertex: bool,
    /// True for the unbounded Region.
    pub outer: bool,
}

/// A reported property of a Knot (never enforced).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Validity {
    /// Every Strand alternates over/under.
    Alternating,
    /// At least one consecutive pair of Passes does not alternate.
    NonAlternating {
        /// The second Crossing of each offending pair.
        violations: Vec<CrossingId>,
    },
    /// Alternating, but some Strands end in Terminations.
    Open {
        /// The open Strands.
        strands: Vec<StrandId>,
    },
    /// Both non-alternating and open: a Crossing breaks alternation, or an open
    /// Strand breaks the Termination parity rule ([`Knot::termination_parity`];
    /// then `violations` may be empty).
    NonAlternatingOpen {
        /// The second Crossing of each offending pair (may be empty, see above).
        violations: Vec<CrossingId>,
        /// The open Strands.
        strands: Vec<StrandId>,
    },
}

impl Validity {
    /// True for `Alternating` and `Open`.
    pub fn is_alternating(&self) -> bool {
        matches!(self, Validity::Alternating | Validity::Open { .. })
    }
    /// True when every Strand is closed.
    pub fn is_closed(&self) -> bool {
        matches!(self, Validity::Alternating | Validity::NonAlternating { .. })
    }
}

/// Counts reported for a Knot.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Stats {
    /// Number of Strands.
    pub strands: usize,
    /// Number of open Strands.
    pub open_strands: usize,
    /// Number of Crossings.
    pub crossings: usize,
    /// Number of Regions.
    pub regions: usize,
    /// Connected components of the knot shadow (Strands joined by Crossings).
    pub shadow_components: usize,
    /// Passes per Strand.
    pub passes_per_strand: Vec<u32>,
    /// Route length (half-passes) per Strand.
    pub route_len: Vec<u32>,
}

/// The topology derived from a Scaffold. Immutable.
#[derive(Clone, Debug)]
pub struct Knot {
    scaffold: Arc<Scaffold>,
    strands: Vec<Strand>,
    crossings: Vec<Crossing>,
    crossing_of_edge: Vec<u32>,
    regions: Vec<Region>,
    region_of_vertex: Vec<u32>,
    region_of_face: Vec<u32>,
    validity: Validity,
    stats: Stats,
    /// For each corner (dart key): (strand, route index), or NONE for terminated corners.
    pub(crate) corner_at: Vec<(u32, u32)>,
}

impl Knot {
    /// Traces the Knot of a Scaffold. Never fails; an empty Scaffold gives an empty Knot.
    pub fn from_scaffold(scaffold: Arc<Scaffold>) -> Knot {
        KnotBuilder::new(scaffold).finish()
    }

    /// The Scaffold this Knot was traced from.
    pub fn scaffold(&self) -> &Arc<Scaffold> {
        &self.scaffold
    }
    /// The Strands in canonical order: open Strands first (by their first
    /// Termination), then closed Strands by their lowest corner, then circles around
    /// isolated vertices.
    pub fn strands(&self) -> &[Strand] {
        &self.strands
    }
    /// A Strand by id.
    pub fn strand(&self, id: StrandId) -> &Strand {
        &self.strands[id.0 as usize]
    }
    /// The Crossings, one per edge in state Cross or Flip, in edge order.
    pub fn crossings(&self) -> &[Crossing] {
        &self.crossings
    }
    /// A Crossing by id.
    pub fn crossing(&self, id: CrossingId) -> &Crossing {
        &self.crossings[id.0 as usize]
    }
    /// The Crossing at an edge, if the edge is in state Cross or Flip.
    pub fn crossing_at(&self, e: EdgeKey) -> Option<CrossingId> {
        let c = self.crossing_of_edge[e.0 as usize];
        (c != NONE).then_some(CrossingId(c))
    }
    /// The Pass referred to.
    pub fn pass(&self, r: PassRef) -> &Pass {
        &self.strands[r.strand.0 as usize].passes[r.index as usize]
    }
    /// The Regions.
    pub fn regions(&self) -> &[Region] {
        &self.regions
    }
    /// The Region around a vertex.
    pub fn region_of_vertex(&self, v: VertexKey) -> RegionId {
        RegionId(self.region_of_vertex[v.0 as usize])
    }
    /// The Region containing a Scaffold face.
    pub fn region_of_face(&self, f: FaceId) -> RegionId {
        RegionId(self.region_of_face[f.0 as usize])
    }
    /// The vertices whose Regions merged into `r` (empty for face Regions).
    pub fn region_vertices(&self, r: RegionId) -> Vec<VertexKey> {
        (0..self.region_of_vertex.len() as u32)
            .filter(|v| self.region_of_vertex[*v as usize] == r.0)
            .map(VertexKey)
            .collect()
    }
    /// The faces whose Regions merged into `r` (empty for vertex Regions).
    pub fn region_faces(&self, r: RegionId) -> Vec<FaceId> {
        (0..self.region_of_face.len() as u32).filter(|f| self.region_of_face[*f as usize] == r.0).map(FaceId).collect()
    }
    /// The Validity report.
    pub fn validity(&self) -> &Validity {
        &self.validity
    }
    /// Counts.
    pub fn counts(&self) -> &Stats {
        &self.stats
    }
    /// The Strand that owns a corner, with the route index, when the corner is
    /// not cut by a Termination.
    pub fn strand_at_corner(&self, corner: DartKey) -> Option<(StrandId, u32)> {
        let (s, i) = *self.corner_at.get(corner.0 as usize)?;
        (s != NONE).then_some((StrandId(s), i))
    }
}

/// Progress of an incremental build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Units of work done.
    pub done: usize,
    /// Total units of work.
    pub total: usize,
}

impl Progress {
    /// True when nothing is left to do.
    pub fn is_finished(&self) -> bool {
        self.done >= self.total
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Open,
    Closed,
    Done,
}

#[derive(Clone, Debug)]
struct Tracing {
    start: u32,
    cur: u32,
    route: Vec<u32>,
    closed_phase: bool,
}

/// Incremental form of [`Knot::from_scaffold`]: `step` visits at most
/// `budget` half-passes; the result of [`KnotBuilder::finish`] is identical to a
/// one-shot build.
#[derive(Clone, Debug)]
pub struct KnotBuilder {
    sc: Arc<Scaffold>,
    phase: Phase,
    terminated: Vec<u32>,
    cursor: usize,
    sub: u8,
    visited: Vec<bool>,
    start_used: alloc::collections::BTreeSet<u32>,
    current: Option<Tracing>,
    routes: Vec<(Vec<u32>, Option<u32>)>,
    done: usize,
}

impl KnotBuilder {
    /// Starts an incremental build.
    pub fn new(scaffold: Arc<Scaffold>) -> KnotBuilder {
        let nd = scaffold.dart_count();
        let terminated: Vec<u32> = scaffold.terminations().map(|(d, _)| d.0).collect();
        // Visited half-pass codes (two per dart): a traced code and the code its
        // reverse walk takes (σ∘rev) are marked together.
        let mut visited = vec![false; 2 * nd];
        for c in &terminated {
            visited[(2 * c) as usize] = true;
            visited[scaffold.reverse_code(2 * c) as usize] = true;
        }
        KnotBuilder {
            sc: scaffold,
            phase: Phase::Open,
            terminated,
            cursor: 0,
            sub: 0,
            visited,
            start_used: alloc::collections::BTreeSet::new(),
            current: None,
            routes: Vec::new(),
            done: 0,
        }
    }

    fn total(&self) -> usize {
        self.sc.dart_count() + 1
    }

    /// Visits at most `budget` half-passes (at least one).
    pub fn step(&mut self, budget: usize) -> Progress {
        let mut left = budget.max(1);
        while left > 0 && self.phase != Phase::Done {
            if let Some(t) = self.current.as_mut() {
                // continue tracing
                let n = self.sc.walk_code(t.cur);
                let corner = self.sc.corner_code(n);
                if self.sc.is_terminated(corner) && (!t.closed_phase || n != t.start) {
                    let rev = self.sc.reverse_code(n);
                    self.start_used.insert(rev);
                    let t = self.current.take().unwrap();
                    self.routes.push((t.route, Some(n)));
                } else if n == t.start {
                    let t = self.current.take().unwrap();
                    self.routes.push((t.route, None));
                } else {
                    let r = self.sc.sigma(self.sc.reverse_code(n));
                    self.visited[n as usize] = true;
                    self.visited[r as usize] = true;
                    t.route.push(n);
                    t.cur = n;
                    self.done += 1;
                }
                left -= 1;
                continue;
            }
            match self.phase {
                Phase::Open => {
                    if self.cursor >= self.terminated.len() {
                        self.phase = Phase::Closed;
                        self.cursor = 0;
                        continue;
                    }
                    let c = self.terminated[self.cursor];
                    let s = if self.sub == 0 { 2 * c } else { 2 * self.sc.raw_ccw(c) + 1 };
                    if self.sub == 0 {
                        self.sub = 1;
                    } else {
                        self.sub = 0;
                        self.cursor += 1;
                    }
                    if self.start_used.contains(&s) {
                        continue;
                    }
                    self.start_used.insert(s);
                    self.current = Some(Tracing { start: s, cur: s, route: vec![s], closed_phase: false });
                    self.done += 1;
                    left -= 1;
                }
                Phase::Closed => {
                    // The next corner with an untraced orientation (its Left one first).
                    let nd = self.sc.dart_count();
                    let mut start = None;
                    while self.cursor < nd {
                        let a = 2 * self.cursor as u32;
                        let b = self.sc.reverse_code(a);
                        if !self.visited[a as usize] {
                            start = Some(a);
                            break;
                        }
                        if !self.visited[b as usize] {
                            start = Some(b);
                            break;
                        }
                        self.cursor += 1;
                    }
                    let Some(s) = start else {
                        self.phase = Phase::Done;
                        continue;
                    };
                    let r = self.sc.sigma(self.sc.reverse_code(s));
                    self.visited[s as usize] = true;
                    self.visited[r as usize] = true;
                    self.current = Some(Tracing { start: s, cur: s, route: vec![s], closed_phase: true });
                    self.done += 1;
                    left -= 1;
                }
                Phase::Done => {}
            }
        }
        let total = self.total();
        let done = if self.phase == Phase::Done { total } else { self.done.min(total - 1) };
        Progress { done, total }
    }

    /// Completes the build and assembles the Knot.
    pub fn finish(mut self) -> Knot {
        while self.phase != Phase::Done {
            self.step(usize::MAX);
        }
        assemble(self.sc, self.routes)
    }
}

fn assemble(sc: Arc<Scaffold>, routes: Vec<(Vec<u32>, Option<u32>)>) -> Knot {
    let ne = sc.edge_count();
    let mut crossing_of_edge = vec![NONE; ne];
    let mut crossings = Vec::new();
    for e in sc.edges() {
        let st = sc.edge_state(e);
        if st.is_crossing() {
            crossing_of_edge[e.0 as usize] = crossings.len() as u32;
            let placeholder = PassRef { strand: StrandId(NONE), index: 0 };
            crossings.push(Crossing {
                id: CrossingId(crossings.len() as u32),
                edge: e,
                over: placeholder,
                under: placeholder,
                flipped: st == EdgeState::Flip,
            });
        }
    }
    let global_flip = sc.global_flip();
    let mut corner_at = vec![(NONE, NONE); sc.dart_count()];
    let mut strands = Vec::with_capacity(routes.len());
    for (sid, (route, end)) in routes.into_iter().enumerate() {
        let sid = sid as u32;
        let mut passes = Vec::new();
        for (i, s) in route.iter().enumerate() {
            let corner = sc.corner_code(*s);
            if !sc.is_terminated(corner) {
                corner_at[corner as usize] = (sid, i as u32);
            }
            let d = s / 2;
            let c = crossing_of_edge[(d / 2) as usize];
            if c != NONE {
                let hand = if s % 2 == 0 { Hand::Left } else { Hand::Right };
                let flipped = crossings[c as usize].flipped;
                // Default chirality: the Left-hand Pass is over (equals the grid
                // parity rule "even x ⇒ '\\' over").
                let over = (hand == Hand::Left) ^ flipped ^ global_flip;
                let r = PassRef { strand: StrandId(sid), index: passes.len() as u32 };
                if over {
                    crossings[c as usize].over = r;
                } else {
                    crossings[c as usize].under = r;
                }
                passes.push(Pass { crossing: CrossingId(c), over, entering: DartKey(d), hand, route_index: i as u32 });
            }
        }
        let closed = end.is_none();
        let fingerprint = if passes.is_empty() {
            // A crossing-free Strand is named by its sorted corners (stable origin keys).
            let mut keys: Vec<(u64, u8)> = route
                .iter()
                .map(|s| {
                    let c = sc.corner_code(*s);
                    (sc.edge_origin(EdgeKey(c / 2)).key(), (c & 1) as u8)
                })
                .collect();
            keys.sort_unstable();
            StrandFingerprint { crossings: 0, hash: fnv(&keys) }
        } else {
            fingerprint(&sc, &passes, closed)
        };
        strands.push(Strand {
            id: StrandId(sid),
            passes,
            closed,
            fingerprint,
            route: route.into_iter().map(HalfPass::from_code).collect(),
            end: end.map(HalfPass::from_code),
            around: None,
        });
    }
    for v in sc.vertices() {
        if sc.degree(v) == 0 {
            let sid = strands.len() as u32;
            strands.push(Strand {
                id: StrandId(sid),
                passes: Vec::new(),
                closed: true,
                fingerprint: StrandFingerprint { crossings: 0, hash: fnv(&[(sc.vertex_origin(v).key(), 2)]) },
                route: Vec::new(),
                end: None,
                around: Some(v),
            });
        }
    }

    // Validity: alternation is checked locally along every Strand; the Crossings
    // reported are the flipped ones of each failing shadow component (an
    // alternating diagram is unique up to a global flip per component), falling back
    // to the local offenders when nothing is flipped there.
    let mut shadow = UnionFind::new(strands.len());
    let mut components = strands.len();
    for c in &crossings {
        if shadow.union(c.over.strand.0 as usize, c.under.strand.0 as usize) {
            components -= 1;
        }
    }
    let mut local = Vec::new();
    let mut failing = vec![false; strands.len()];
    let mut open = Vec::new();
    for s in &strands {
        if !s.closed {
            open.push(s.id);
        }
        let n = s.passes.len();
        let before = local.len();
        for i in 1..n {
            if s.passes[i].over == s.passes[i - 1].over {
                local.push(s.passes[i].crossing);
            }
        }
        if s.closed && n > 1 && s.passes[0].over == s.passes[n - 1].over {
            local.push(s.passes[0].crossing);
        }
        if local.len() > before {
            failing[shadow.find(s.id.0 as usize)] = true;
        }
    }
    let mut violations: Vec<CrossingId> = crossings
        .iter()
        .filter(|c| c.flipped && failing[shadow.find(c.over.strand.0 as usize)])
        .map(|c| c.id)
        .collect();
    if violations.is_empty() {
        violations = local;
    }
    violations.sort();
    violations.dedup();
    // Termination parity: an open Strand whose two ends are both
    // Terminations (not open-border run-offs) and an odd number of Passes apart
    // cannot alternate once its ends are paired.
    let odd_parity = strands.iter().any(|s| parity_offender(&sc, s));
    let validity = match (violations.is_empty() && !odd_parity, open.is_empty()) {
        (true, true) => Validity::Alternating,
        (false, true) => Validity::NonAlternating { violations },
        (true, false) => Validity::Open { strands: open },
        (false, false) => Validity::NonAlternatingOpen { violations, strands: open },
    };

    let (regions, region_of_vertex, region_of_face) = regions(&sc);
    let stats = Stats {
        strands: strands.len(),
        open_strands: strands.iter().filter(|s| !s.closed).count(),
        crossings: crossings.len(),
        regions: regions.len(),
        shadow_components: components,
        passes_per_strand: strands.iter().map(|s| s.passes.len() as u32).collect(),
        route_len: strands.iter().map(|s| s.route.len() as u32).collect(),
    };
    Knot {
        scaffold: sc,
        strands,
        crossings,
        crossing_of_edge,
        regions,
        region_of_vertex,
        region_of_face,
        validity,
        stats,
        corner_at,
    }
}

/// True for an open Strand that breaks the Termination parity rule: both ends
/// are Terminations (not run-offs) and its Passes are odd in number.
fn parity_offender(sc: &Scaffold, s: &Strand) -> bool {
    if s.closed || s.passes.len().is_multiple_of(2) {
        return false;
    }
    let (Some(first), Some(end)) = (s.route.first(), s.end) else { return false };
    let real = |h: HalfPass| !sc.is_run_off(sc.corner_of(h));
    real(*first) && real(end)
}

impl Knot {
    /// The open Strands that break the Termination parity rule with
    /// their Pass counts: both ends are Terminations of the Design (or Border
    /// ends) — not open-border run-offs — and an odd number of Passes apart. They
    /// make the Validity `NonAlternatingOpen` (whose `violations` may then be
    /// empty: no Crossing itself breaks alternation).
    pub fn termination_parity(&self) -> Vec<(StrandId, u32)> {
        self.strands
            .iter()
            .filter(|s| parity_offender(&self.scaffold, s))
            .map(|s| (s.id, s.passes.len() as u32))
            .collect()
    }
}
fn fnv(seq: &[(u64, u8)]) -> u64 {
    let mut h = crate::Fnv1a::new();
    for (k, hand) in seq {
        h.write(&k.to_le_bytes());
        h.write(&[*hand]);
    }
    h.finish()
}

/// Index of the lexicographically least rotation (Booth's algorithm).
fn least_rotation<T: Ord>(s: &[T]) -> usize {
    let n = s.len();
    if n == 0 {
        return 0;
    }
    let at = |i: usize| &s[i % n];
    let mut f = vec![usize::MAX; 2 * n];
    let mut k = 0usize;
    for j in 1..2 * n {
        let mut i = f[j - k - 1];
        while i != usize::MAX && at(j) != at(k + i + 1) {
            if at(j) < at(k + i + 1) {
                k = j - i - 1;
            }
            i = f[i];
        }
        if i == usize::MAX && at(j) != at(k) {
            if at(j) < at(k) {
                k = j;
            }
            f[j - k] = usize::MAX;
        } else {
            f[j - k] = if i == usize::MAX { 0 } else { i + 1 };
        }
    }
    k % n
}

fn fingerprint(sc: &Scaffold, passes: &[Pass], closed: bool) -> StrandFingerprint {
    let fwd: Vec<(u64, u8)> =
        passes.iter().map(|p| (sc.edge_origin(p.entering.edge()).key(), u8::from(p.hand == Hand::Right))).collect();
    let mut rev = fwd.clone();
    rev.reverse();
    let canon = if closed {
        let rf = least_rotation(&fwd);
        let rr = least_rotation(&rev);
        let a: Vec<_> = fwd[rf..].iter().chain(&fwd[..rf]).copied().collect();
        let b: Vec<_> = rev[rr..].iter().chain(&rev[..rr]).copied().collect();
        if a <= b { a } else { b }
    } else if fwd <= rev {
        fwd
    } else {
        rev
    };
    StrandFingerprint { crossings: passes.len() as u32, hash: fnv(&canon) }
}

/// Regions of the knot shadow: vertex Regions merged across Wall-along
/// edges, face Regions merged across Wall-across edges, outer faces merged with
/// the face that encloses their component.
fn regions(sc: &Scaffold) -> (Vec<Region>, Vec<u32>, Vec<u32>) {
    let nv = sc.vertex_count();
    let nf = sc.face_count();
    let mut vuf = UnionFind::new(nv);
    let mut fuf = UnionFind::new(nf + 1); // index nf = the plane's outer region
    for e in sc.edges() {
        let (a, b) = sc.edge_endpoints(e);
        match sc.edge_state(e) {
            EdgeState::WallAlong => {
                vuf.union(a.0 as usize, b.0 as usize);
            }
            EdgeState::WallAcross => {
                let da = e.dart(crate::EdgeEnd::A);
                fuf.union(sc.face_of(da).0 as usize, sc.face_of(da.twin()).0 as usize);
            }
            _ => {}
        }
    }
    // Enclosure of components (only needed when there are several).
    let outer_faces: Vec<FaceId> = (0..nf as u32).map(FaceId).filter(|f| sc.is_outer_face(*f)).collect();
    if sc.component_count() <= 1 {
        for f in &outer_faces {
            fuf.union(f.0 as usize, nf);
        }
    } else {
        let bounded: Vec<(FaceId, Vec<[f64; 2]>, [f64; 4])> = (0..nf as u32)
            .map(FaceId)
            .filter(|f| !sc.is_outer_face(*f) && sc.face_area(*f) > 0.0)
            .map(|f| {
                let poly: Vec<[f64; 2]> = sc.face_darts(f).map(|d| sc.vertex_pos(sc.dart_vertex(d))).collect();
                let mut bb = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
                for p in &poly {
                    bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])];
                }
                (f, poly, bb)
            })
            .collect();
        for f in &outer_faces {
            let comp = sc.face_component(*f);
            let probe = sc.vertex_pos(sc.dart_vertex(sc.face_darts(*f).next().unwrap()));
            let mut best: Option<(f64, FaceId)> = None;
            for (g, poly, bb) in &bounded {
                if sc.face_component(*g) == comp
                    || probe[0] < bb[0]
                    || probe[0] > bb[2]
                    || probe[1] < bb[1]
                    || probe[1] > bb[3]
                {
                    continue;
                }
                if point_in_polygon(probe, poly) {
                    let a = sc.face_area(*g);
                    if best.is_none_or(|(ba, _)| a < ba) {
                        best = Some((a, *g));
                    }
                }
            }
            fuf.union(f.0 as usize, best.map_or(nf, |(_, g)| g.0 as usize));
        }
    }
    let mut regions = Vec::new();
    let mut label_v = vec![NONE; nv];
    let mut region_of_vertex = vec![NONE; nv];
    for v in 0..nv {
        let r = vuf.find(v);
        if label_v[r] == NONE {
            label_v[r] = regions.len() as u32;
            regions.push(Region { id: RegionId(regions.len() as u32), vertex: true, outer: false });
        }
        region_of_vertex[v] = label_v[r];
    }
    // A torus has no outer face, and a hub at infinity makes its own Region the
    // unbounded one: then there is no extra plane Region.
    let no_plane = sc.genus() > 0 || sc.outer_vertex().is_some();
    let mut label_f = vec![NONE; nf + 1];
    let mut region_of_face = vec![NONE; nf];
    for f in 0..=nf {
        if f == nf && no_plane {
            break;
        }
        let r = fuf.find(f);
        if label_f[r] == NONE {
            label_f[r] = regions.len() as u32;
            regions.push(Region { id: RegionId(regions.len() as u32), vertex: false, outer: false });
        }
        if f < nf {
            region_of_face[f] = label_f[r];
        }
    }
    if let Some(v) = sc.outer_vertex() {
        regions[region_of_vertex[v.0 as usize] as usize].outer = true;
    } else if !no_plane {
        let outer = label_f[fuf.find(nf)];
        regions[outer as usize].outer = true;
    }
    (regions, region_of_vertex, region_of_face)
}

fn point_in_polygon(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}
