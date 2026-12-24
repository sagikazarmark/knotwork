//! Structured Explain facts for the UI.
//!
//! Facts carry integers, [`Half`]s, ids and enums only — never pre-formatted
//! text — so translations own number formatting. [`Fact::id`] is the Fluent
//! message id; [`Fact::detail`] gives the formula and citation for "show the maths".

use alloc::vec;
use alloc::vec::Vec;

use crate::design::PivotKind;
use crate::scaffold::UnionFind;
use crate::weave::{CrossingId, Knot, StrandId, Validity};
use crate::{
    Axis, Break, Design, EdgeRef, EdgeState, Error, GridSource, Half, Hand, LatticeExtent, LatticeKind, Pivot, Source,
    SymmetryOp, Wrap, gcd,
};

/// A strand-count theorem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Theorem {
    /// Plait `p × q`: `gcd(p, q)` (Fisher & Mellor Thm 1).
    PlaitGcd,
    /// Annulus: `gcd(2p, q)` (F&M Thm 2).
    AnnulusGcd,
    /// Frame of width `n`: `2·gcd(|p − q|, n)` (F&M Thm 3).
    FrameGcd,
    /// L-shape of width `n`: `gcd(|p − q|, n)` (F&M Thm 4).
    LShapeGcd,
    /// Triangle with `p` vertices per side: `⌊(p + 1)/2⌋` (Mercat).
    TriangleCount,
}

/// Where a fact's mathematics comes from (rendered by `source-*` messages).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Citation {
    /// Fisher & Mellor 2004, theorem number.
    FisherMellor2004 {
        /// Theorem.
        theorem: u8,
    },
    /// Gross & Tucker, item.
    GrossTucker {
        /// Item, e.g. "Prop. 4.1".
        item: &'static str,
    },
    /// Jablan 2001.
    Jablan2001,
    /// Mercat.
    Mercat,
    /// Bain 1951.
    Bain1951,
    /// Derived by Knotwork.
    Derived,
}

/// "Show the maths" detail of a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactDetail {
    /// Formula in plain notation.
    pub formula: &'static str,
    /// Citation.
    pub source: Citation,
}

/// The diagonal a Pass runs along on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diagonal {
    /// Top-left to bottom-right.
    Backslash,
    /// Bottom-left to top-right.
    Slash,
}

/// A recognised small knot or link (fixture-sized cases only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownKnot {
    /// The 4²₁ link.
    SolomonsKnot,
    /// 3₁.
    Trefoil,
    /// 6³₂.
    BorromeanRings,
    /// 7₄ (the 2 × 3 plait).
    SevenFour,
}

/// One Explain fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fact {
    /// `fact-grid-size`.
    GridSize {
        /// Columns.
        cols: u32,
        /// Rows.
        rows: Half,
        /// `(cols + 1)(rows + 1)`.
        primary: u32,
        /// `cols · rows`.
        secondary: u32,
        /// `2·cols·rows − cols − rows`.
        pivots: u32,
    },
    /// `fact-strands-plait`, `-frame`, `-lshape`, …
    StrandCountTheorem {
        /// Which theorem.
        theorem: Theorem,
        /// `p` (cols).
        p: u32,
        /// `q` (rows).
        q: u32,
        /// Width `n` (frame, L-shape).
        n: Option<Half>,
        /// The predicted (and observed) count.
        value: u32,
    },
    /// `fact-strands-observed`.
    StrandCountObserved {
        /// Strands.
        value: u32,
        /// Breaks.
        breaks: u32,
        /// The plait's count without Breaks, when that theorem would apply.
        plait: Option<u32>,
    },
    /// `fact-crossings` (Grid).
    CrossingCount {
        /// Cols.
        p: u32,
        /// Rows.
        q: u32,
        /// Active Breaks.
        breaks: u32,
        /// Crossings.
        value: u32,
    },
    /// `fact-crossings-observed`.
    CrossingCountObserved {
        /// Crossings.
        value: u32,
    },
    /// `fact-regions`.
    RegionCount {
        /// Regions.
        value: u32,
        /// Around cell centres (vertex Regions).
        at_centres: u32,
        /// Around corner dots (face Regions).
        at_corners: u32,
    },
    /// `fact-parity-holds` / `fact-parity-na`.
    Parity {
        /// True when every Break is Wall-across, so the ±1 law applies.
        applies: bool,
        /// Strands.
        strands: u32,
        /// `gcd(cols, rows)`.
        gcd: u32,
        /// Breaks.
        breaks: u32,
        /// `strands ≡ gcd + breaks (mod 2)`.
        holds: bool,
    },
    /// `fact-max-strands`.
    MaxStrands {
        /// Cols.
        p: u32,
        /// Rows.
        q: u32,
        /// `p·q`.
        value: u32,
    },
    /// `fact-monolinear-budget`.
    MonolinearBudget {
        /// The plait's strand count.
        k: u32,
        /// `k − 1`.
        min: u32,
        /// `2pq − p − q`.
        max: u32,
    },
    /// `fact-alternation-theorem`.
    AlternationTheorem,
    /// `fact-pass-over-grid`.
    PassOverGrid {
        /// The Crossing.
        crossing: CrossingId,
        /// True when the Pivot's column (doubled x) is even.
        even: bool,
        /// The over diagonal.
        diag: Diagonal,
    },
    /// `fact-pass-over-region`.
    PassOverRegion {
        /// The Crossing.
        crossing: CrossingId,
        /// The over Strand.
        strand: StrandId,
    },
    /// `fact-pass-over-global-flip`.
    PassOverGlobalFlip,
    /// `fact-pass-flipped`.
    PassFlipped {
        /// The Crossing.
        crossing: CrossingId,
    },
    /// `fact-break-mapping`.
    BreakMapping {
        /// Pivot.
        pivot: Pivot,
        /// The Break.
        brk: Break,
        /// The Edge state it maps to.
        state: EdgeState,
        /// True when the edge runs horizontally (between horizontally adjacent cells).
        edge_horizontal: bool,
    },
    /// `fact-break-merge` / `-split` / `-none`: what the Break at `pivot` does, compared
    /// with no Break there.
    BreakEffect {
        /// Pivot.
        pivot: Pivot,
        /// −1, 0 or +1.
        delta: i8,
    },
    /// `fact-break-predict`.
    BreakPrediction {
        /// Pivot.
        pivot: Pivot,
        /// The Break that would be placed.
        brk: Break,
        /// Predicted change.
        delta: i8,
    },
    /// `fact-validity-alternating`.
    ValidityAlternating,
    /// `fact-validity-flip`.
    ValidityFlip {
        /// Flipped Crossings in failing components.
        crossings: Vec<CrossingId>,
    },
    /// `fact-validity-free`.
    ValidityFree {
        /// Offending Crossings.
        crossings: Vec<CrossingId>,
    },
    /// `fact-validity-open`.
    ValidityOpen {
        /// Open Strands.
        strands: Vec<StrandId>,
    },
    /// `fact-validity-termination-parity`.
    TerminationParity {
        /// The Strand.
        strand: StrandId,
        /// Passes between its ends (odd).
        passes: u32,
    },
    /// `fact-symmetry-reversing` / `-preserving`.
    SymmetryStatement {
        /// The op.
        op: SymmetryOp,
        /// True for mirrors.
        reversing: bool,
    },
    /// `fact-known-knot`.
    KnownKnot {
        /// Which.
        name: KnownKnot,
    },
    /// `fact-strand-detail`.
    StrandDetail {
        /// The Strand.
        strand: StrandId,
        /// Passes.
        passes: u32,
        /// Over Passes.
        over: u32,
        /// Under Passes.
        under: u32,
        /// Closed.
        closed: bool,
    },
}

impl Fact {
    /// The Fluent message id.
    pub fn id(&self) -> &'static str {
        match self {
            Fact::GridSize { .. } => "fact-grid-size",
            Fact::StrandCountTheorem { theorem, n, .. } => match theorem {
                Theorem::PlaitGcd => "fact-strands-plait",
                Theorem::AnnulusGcd => "fact-strands-annulus",
                Theorem::FrameGcd if n.is_some_and(|n| !n.is_integer()) => "fact-strands-frame-half",
                Theorem::FrameGcd => "fact-strands-frame",
                Theorem::LShapeGcd => "fact-strands-lshape",
                Theorem::TriangleCount => "fact-strands-triangle",
            },
            Fact::StrandCountObserved { .. } => "fact-strands-observed",
            Fact::CrossingCount { .. } => "fact-crossings",
            Fact::CrossingCountObserved { .. } => "fact-crossings-observed",
            Fact::RegionCount { .. } => "fact-regions",
            Fact::Parity { applies: true, .. } => "fact-parity-holds",
            Fact::Parity { applies: false, .. } => "fact-parity-na",
            Fact::MaxStrands { .. } => "fact-max-strands",
            Fact::MonolinearBudget { .. } => "fact-monolinear-budget",
            Fact::AlternationTheorem => "fact-alternation-theorem",
            Fact::PassOverGrid { .. } => "fact-pass-over-grid",
            Fact::PassOverRegion { .. } => "fact-pass-over-region",
            Fact::PassOverGlobalFlip => "fact-pass-over-global-flip",
            Fact::PassFlipped { .. } => "fact-pass-flipped",
            Fact::BreakMapping { .. } => "fact-break-mapping",
            Fact::BreakEffect { delta, .. } => match delta {
                d if *d < 0 => "fact-break-merge",
                d if *d > 0 => "fact-break-split",
                _ => "fact-break-none",
            },
            Fact::BreakPrediction { .. } => "fact-break-predict",
            Fact::ValidityAlternating => "fact-validity-alternating",
            Fact::ValidityFlip { .. } => "fact-validity-flip",
            Fact::ValidityFree { .. } => "fact-validity-free",
            Fact::ValidityOpen { .. } => "fact-validity-open",
            Fact::TerminationParity { .. } => "fact-validity-termination-parity",
            Fact::SymmetryStatement { reversing: true, .. } => "fact-symmetry-reversing",
            Fact::SymmetryStatement { reversing: false, .. } => "fact-symmetry-preserving",
            Fact::KnownKnot { .. } => "fact-known-knot",
            Fact::StrandDetail { .. } => "fact-strand-detail",
        }
    }

    /// Formula and citation, for "show the maths".
    pub fn detail(&self) -> Option<FactDetail> {
        let d = |formula, source| Some(FactDetail { formula, source });
        match self {
            Fact::StrandCountTheorem { theorem, .. } => match theorem {
                Theorem::PlaitGcd => d("strands = gcd(p, q)", Citation::FisherMellor2004 { theorem: 1 }),
                Theorem::AnnulusGcd => d("strands = gcd(2p, q)", Citation::FisherMellor2004 { theorem: 2 }),
                Theorem::FrameGcd => d("strands = 2·gcd(|p − q|, n)", Citation::FisherMellor2004 { theorem: 3 }),
                Theorem::LShapeGcd => d("strands = gcd(|p − q|, n)", Citation::FisherMellor2004 { theorem: 4 }),
                Theorem::TriangleCount => d("strands = ⌊(p + 1)/2⌋", Citation::Mercat),
            },
            Fact::CrossingCount { .. } => {
                d("crossings = 2pq − p − q − breaks", Citation::GrossTucker { item: "Prop. 4.1" })
            }
            Fact::Parity { .. } => d("strands ≡ gcd(p, q) + breaks (mod 2)", Citation::Derived),
            Fact::RegionCount { .. } => d("regions = crossings + 2 (connected, closed)", Citation::Derived),
            Fact::MaxStrands { .. } => d("max strands = p·q", Citation::Derived),
            Fact::MonolinearBudget { .. } => d("k − 1 ≤ breaks ≤ 2pq − p − q", Citation::Jablan2001),
            Fact::PassOverGrid { .. } => d("even x ⇒ '\\' over", Citation::Bain1951),
            Fact::BreakMapping { .. } => {
                d("perpendicular ⇒ Wall-across; parallel ⇒ Wall-along", Citation::GrossTucker { item: "Thm 3.6" })
            }
            _ => None,
        }
    }
}

/// Explain facts in context order.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Explain {
    /// The facts.
    pub facts: Vec<Fact>,
}

fn active_breaks(g: &GridSource) -> u32 {
    g.breaks.iter().filter(|(p, b)| **b != Break::None && g.is_active_pivot(**p)).count() as u32
}

fn plain_rect(g: &GridSource, design: &Design) -> bool {
    g.rows.is_integer() && g.border.open_sides().is_empty() && design.flips.is_empty() && design.terminations.is_empty()
}

/// The annulus theorem for an unbroken Polar annulus or disc, or a cylinder.
fn annulus_theorem(design: &Design) -> Option<Fact> {
    if !design.flips.is_empty() || !design.terminations.is_empty() {
        return None;
    }
    let unbroken = |b: &alloc::collections::BTreeMap<Pivot, Break>| b.values().all(|b| *b == Break::None);
    let (rings, sectors) = match &design.source {
        Source::Polar(s) if s.masks.is_empty() && unbroken(&s.breaks) => (s.annulus_rings()?, s.sectors),
        Source::Lattice(l) if l.masks.is_empty() && unbroken(&l.breaks) => match (l.wrap()?, l.extent) {
            (Wrap::Cylinder { axis: Axis::Y }, LatticeExtent::Rect { cols, rows }) => (Half::int(rows), cols),
            (Wrap::Cylinder { axis: Axis::X }, LatticeExtent::Rect { cols, rows }) => (Half::int(cols), rows),
            _ => return None,
        },
        _ => return None,
    };
    if rings.0 == 0 {
        return None;
    }
    Some(Fact::StrandCountTheorem {
        theorem: Theorem::AnnulusGcd,
        p: rings.floor(),
        q: sectors,
        n: Some(rings),
        value: gcd(u64::from(rings.0), u64::from(sectors)) as u32,
    })
}

/// Mercat's count for an unbroken triangle of the triangular lattice.
fn triangle_theorem(design: &Design) -> Option<Fact> {
    let l = design.as_lattice()?;
    let LatticeExtent::Triangle { side } = l.extent else { return None };
    let plain = l.lattice == LatticeKind::Tri
        && l.masks.is_empty()
        && l.breaks.values().all(|b| *b == Break::None)
        && design.flips.is_empty()
        && design.terminations.is_empty();
    plain.then_some(Fact::StrandCountTheorem {
        theorem: Theorem::TriangleCount,
        p: side,
        q: side,
        n: None,
        value: side.div_ceil(2),
    })
}

/// The strand-count theorem whose hypothesis the Design meets, if any.
///
/// For [`Theorem::AnnulusGcd`] (a Polar annulus or disc, or a cylinder) `n` carries
/// the exact ring count `p` (a disc counts as `rings − ½`: its centre is a
/// collapsed half ring) and `p` its whole part; `q` is the sector count.
pub fn applicable_theorem(design: &Design) -> Option<Fact> {
    match &design.source {
        Source::Grid(_) => {}
        Source::Polar(_) => return annulus_theorem(design),
        Source::Lattice(_) => return annulus_theorem(design).or_else(|| triangle_theorem(design)),
        Source::Border(b) => return border_theorem(design, b),
        _ => return None,
    }
    let g = design.as_grid()?;
    if !plain_rect(g, design) || active_breaks(g) != 0 {
        return None;
    }
    let (p, q) = (g.cols, g.rows.floor());
    let fact = |theorem, n: Option<u32>, value: u64| Fact::StrandCountTheorem {
        theorem,
        p,
        q,
        n: n.map(Half::int),
        value: value as u32,
    };
    if g.masks.is_empty() {
        return Some(fact(Theorem::PlaitGcd, None, gcd(p.into(), q.into())));
    }
    let rect = |c0: u32, c1: u32, r0: u32, r1: u32| -> bool {
        g.masks.len() as u64 == u64::from(c1.saturating_sub(c0)) * u64::from(r1.saturating_sub(r0))
            && g.masks.iter().all(|c| (c0..c1).contains(&c.col) && (r0..r1).contains(&c.row))
    };
    let diff = u64::from(p.abs_diff(q));
    // Frame: a centred hole leaving a band of constant width n.
    let n = g.masks.iter().map(|c| c.col).min()?;
    if n >= 1 && 2 * n < p && 2 * n < q && rect(n, p - n, n, q - n) {
        return Some(fact(Theorem::FrameGcd, Some(n), 2 * gcd(diff, n.into())));
    }
    // L-shape: one corner block removed leaving two arms of width n.
    for n in 1..p.min(q) {
        if rect(n, p, n, q) || rect(0, p - n, n, q) || rect(n, p, 0, q - n) || rect(0, p - n, 0, q - n) {
            return Some(fact(Theorem::LShapeGcd, Some(n), gcd(diff, n.into())));
        }
    }
    None
}

impl Design {
    /// The same Design with every Break removed (the underlying plait).
    pub fn without_breaks(&self) -> Design {
        let mut d = self.clone();
        if let Some(g) = d.as_grid_mut() {
            g.breaks.clear();
        }
        d
    }
}

fn pass_direction(knot: &Knot, entering: crate::DartKey, hand: Hand) -> [f64; 2] {
    let sc = knot.scaffold();
    let pu = sc.vertex_pos(sc.dart_vertex(entering));
    let pv = sc.vertex_pos(sc.dart_vertex(entering.twin()));
    let t = [pv[0] - pu[0], pv[1] - pu[1]];
    let left = [t[1], -t[0]];
    let s = if hand == Hand::Left { 1.0 } else { -1.0 };
    [t[0] - s * left[0], t[1] - s * left[1]]
}

/// The sign of a Crossing from its two Passes, combinatorially (no positions, so
/// it holds on every Source): with `t` the over Pass's entering dart, a Pass runs
/// along `t − s·left(t)` (`s = +1` on the Left hand), and the under Pass along `±t`;
/// the cross product of the two directions is `−ε·(s_over − s_under)·|t|²`.
fn crossing_sign(o: &crate::weave::Pass, u: &crate::weave::Pass) -> i32 {
    let s = |p: &crate::weave::Pass| if p.hand == Hand::Left { 1i32 } else { -1 };
    let eps = if o.entering == u.entering { 1 } else { -1 };
    -eps * (s(o) - s(u)).signum()
}

/// True when no Crossing is nugatory: the Tait graph (Wall-along contracted,
/// Wall-across deleted) has no loop and no bridge among its crossing edges.
fn is_reduced(knot: &Knot) -> bool {
    let sc = knot.scaffold();
    let nv = sc.vertex_count();
    let mut uf = UnionFind::new(nv);
    for e in sc.edges() {
        if sc.edge_state(e) == EdgeState::WallAlong {
            let (a, b) = sc.edge_endpoints(e);
            uf.union(a.0 as usize, b.0 as usize);
        }
    }
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); nv];
    for (i, c) in knot.crossings().iter().enumerate() {
        let (a, b) = sc.edge_endpoints(c.edge);
        let (a, b) = (uf.find(a.0 as usize), uf.find(b.0 as usize));
        if a == b {
            return false;
        }
        adj[a].push((b, i));
        adj[b].push((a, i));
    }
    // Iterative Tarjan bridge search on the multigraph.
    let mut disc = vec![u32::MAX; nv];
    let mut low = vec![0u32; nv];
    let mut timer = 0;
    for root in 0..nv {
        if disc[root] != u32::MAX || adj[root].is_empty() {
            continue;
        }
        let mut stack: Vec<(usize, usize, usize)> = vec![(root, usize::MAX, 0)];
        disc[root] = timer;
        low[root] = timer;
        timer += 1;
        while let Some(&mut (v, parent_edge, ref mut it)) = stack.last_mut() {
            if *it < adj[v].len() {
                let (w, e) = adj[v][*it];
                *it += 1;
                if e == parent_edge {
                    continue;
                }
                if disc[w] == u32::MAX {
                    disc[w] = timer;
                    low[w] = timer;
                    timer += 1;
                    stack.push((w, e, 0));
                } else {
                    low[v] = low[v].min(disc[w]);
                }
            } else {
                stack.pop();
                if let Some(&(u, _, _)) = stack.last() {
                    low[u] = low[u].min(low[v]);
                    if low[v] > disc[u] {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// Recognises Solomon's knot, the trefoil, the Borromean rings and 7₄ on reduced,
/// closed, alternating diagrams (a small lookup, never a guess).
pub fn known_knot(knot: &Knot, design: &Design) -> Option<KnownKnot> {
    if *knot.validity() != Validity::Alternating || !is_reduced(knot) {
        return None;
    }
    let (s, c) = (knot.strands().len(), knot.crossings().len());
    match (s, c) {
        (1, 3) => Some(KnownKnot::Trefoil),
        (2, 4) => Some(KnownKnot::SolomonsKnot),
        (1, 7) => {
            let g = design.as_grid()?;
            let plait = applicable_theorem(design)
                .is_some_and(|f| matches!(f, Fact::StrandCountTheorem { theorem: Theorem::PlaitGcd, .. }));
            (plait && ((g.cols, g.rows) == (2, Half::int(3)) || (g.cols, g.rows) == (3, Half::int(2))))
                .then_some(KnownKnot::SevenFour)
        }
        (3, 6) => {
            // The Borromean rings are the 3-component, 6-crossing alternating link whose
            // pairwise linking numbers all vanish.
            let mut lk = [[0i32; 3]; 3];
            for cr in knot.crossings() {
                let (o, u) = (knot.pass(cr.over), knot.pass(cr.under));
                let (a, b) = (cr.over.strand.0 as usize, cr.under.strand.0 as usize);
                if a == b {
                    continue;
                }
                let sign = crossing_sign(o, u);
                lk[a][b] += sign;
                lk[b][a] += sign;
            }
            (lk[0][1] == 0 && lk[0][2] == 0 && lk[1][2] == 0).then_some(KnownKnot::BorromeanRings)
        }
        _ => None,
    }
}

impl Knot {
    /// Context facts in display order (no selection). `design` must be the
    /// Design this Knot was woven from.
    pub fn explain(&self, design: &Design) -> Explain {
        let mut facts = Vec::new();
        let strands = self.strands().len() as u32;
        let grid = design.as_grid();
        if let Some(g) = grid {
            let rows_full = g.cell_rows();
            facts.push(Fact::GridSize {
                cols: g.cols,
                rows: g.rows,
                primary: (g.cols + 1) * (rows_full + 1),
                secondary: g.cols * rows_full,
                pivots: g.interior_pivots().count() as u32,
            });
        }
        let plait_gcd = grid
            .filter(|g| plain_rect(g, design) && g.masks.is_empty())
            .map(|g| gcd(g.cols.into(), g.rows.floor().into()) as u32);
        match applicable_theorem(design) {
            Some(f) => facts.push(f),
            None => facts.push(Fact::StrandCountObserved {
                value: strands,
                breaks: grid.map_or(0, active_breaks),
                plait: plait_gcd,
            }),
        }
        match grid {
            Some(g) if plain_rect(g, design) && g.masks.is_empty() => facts.push(Fact::CrossingCount {
                p: g.cols,
                q: g.rows.floor(),
                breaks: active_breaks(g),
                value: self.crossings().len() as u32,
            }),
            _ => facts.push(Fact::CrossingCountObserved { value: self.crossings().len() as u32 }),
        }
        let at_centres = self.regions().iter().filter(|r| r.vertex).count() as u32;
        facts.push(Fact::RegionCount {
            value: self.regions().len() as u32,
            at_centres,
            at_corners: self.regions().len() as u32 - at_centres,
        });
        if let (Some(g), Some(k)) = (grid, plait_gcd) {
            let applies = g
                .breaks
                .iter()
                .all(|(p, b)| *b == Break::None || crate::scaffold::break_state(*p, *b) == EdgeState::WallAcross);
            let breaks = active_breaks(g);
            facts.push(Fact::Parity { applies, strands, gcd: k, breaks, holds: strands % 2 == (k + breaks) % 2 });
        }
        facts.extend(self.validity_facts(design));
        if let Some(name) = known_knot(self, design) {
            facts.push(Fact::KnownKnot { name });
        }
        if *self.validity() == Validity::Alternating {
            facts.push(Fact::AlternationTheorem);
        }
        if let (Some(g), Some(k)) = (grid, plait_gcd) {
            let (p, q) = (g.cols, g.rows.floor());
            facts.push(Fact::MaxStrands { p, q, value: p * q });
            facts.push(Fact::MonolinearBudget { k, min: k.saturating_sub(1), max: 2 * p * q - p - q });
        }
        Explain { facts }
    }

    /// The Validity badge's reason facts.
    pub fn validity_facts(&self, design: &Design) -> Vec<Fact> {
        let mut out = Vec::new();
        let (violations, open): (&[CrossingId], &[StrandId]) = match self.validity() {
            Validity::Alternating => {
                out.push(Fact::ValidityAlternating);
                return out;
            }
            Validity::NonAlternating { violations } => (violations, &[]),
            Validity::Open { strands } => (&[], strands),
            Validity::NonAlternatingOpen { violations, strands } => (violations, strands),
        };
        if !violations.is_empty() {
            let flipped: Vec<CrossingId> = violations.iter().copied().filter(|c| self.crossing(*c).flipped).collect();
            if !flipped.is_empty() {
                out.push(Fact::ValidityFlip { crossings: flipped });
            } else {
                let _ = design;
                out.push(Fact::ValidityFree { crossings: violations.to_vec() });
            }
        }
        if !open.is_empty() {
            out.push(Fact::ValidityOpen { strands: open.to_vec() });
            for (strand, passes) in self.termination_parity() {
                out.push(Fact::TerminationParity { strand, passes });
            }
        }
        out
    }

    /// Facts for a hovered or selected Crossing.
    pub fn explain_pass(&self, crossing: CrossingId, design: &Design) -> Vec<Fact> {
        let c = self.crossing(crossing);
        let mut out = Vec::new();
        let over = self.pass(c.over);
        if let EdgeRef::Pivot(p) = self.scaffold().edge_ref(c.edge)
            && design.as_grid().is_some()
        {
            let d = pass_direction(self, over.entering, over.hand);
            let diag = if d[0] * d[1] > 0.0 { Diagonal::Backslash } else { Diagonal::Slash };
            out.push(Fact::PassOverGrid { crossing, even: p.x.rem_euclid(2) == 0, diag });
        }
        out.push(Fact::PassOverRegion { crossing, strand: c.over.strand });
        if design.global_flip {
            out.push(Fact::PassOverGlobalFlip);
        }
        if c.flipped {
            out.push(Fact::PassFlipped { crossing });
        }
        out
    }

    /// Facts for a selected Strand.
    pub fn explain_strand(&self, strand: StrandId) -> Fact {
        let s = self.strand(strand);
        let over = s.passes.iter().filter(|p| p.over).count() as u32;
        Fact::StrandDetail {
            strand,
            passes: s.passes.len() as u32,
            over,
            under: s.passes.len() as u32 - over,
            closed: s.closed,
        }
    }
}

/// Facts for a hovered Pivot: the mapping and effect of the
/// Break there, or two predictions for an empty Pivot.
pub fn explain_break(design: &Design, knot: &Knot, pivot: Pivot) -> Result<Vec<Fact>, Error> {
    let g = design.as_grid().ok_or(Error::Unsupported("explain_break on a non-grid source"))?;
    g.check_pivot(pivot)?;
    let mut out = Vec::new();
    match g.break_at(pivot) {
        Break::None => {
            for brk in [Break::Horizontal, Break::Vertical] {
                let delta = if g.is_active_pivot(pivot) { design.toggle_break(knot, pivot, brk)?.delta } else { 0 };
                out.push(Fact::BreakPrediction { pivot, brk, delta });
            }
        }
        brk => {
            let edge_horizontal =
                matches!(g.pivot_kind(pivot), PivotKind::Interior { .. }) && pivot.joins_horizontal_neighbours();
            out.push(Fact::BreakMapping {
                pivot,
                brk,
                state: crate::scaffold::break_state(pivot, brk),
                edge_horizontal,
            });
            let delta =
                if g.is_active_pivot(pivot) { -design.toggle_break(knot, pivot, Break::None)?.delta } else { 0 };
            out.push(Fact::BreakEffect { pivot, delta });
        }
    }
    Ok(out)
}

/// The symmetry statement for an active op.
pub fn symmetry_fact(op: SymmetryOp) -> Fact {
    Fact::SymmetryStatement { op, reversing: op.is_reversing() }
}

/// The theorem an unbroken Border meets: a straight band with turned-back
/// ends is a Plait `L × n`; a closed band without Corner units an annulus of `n`
/// rings and `L` sectors (`gcd(2n, L)`); a rectangle with Plait corners whose
/// opposite runs match is F&M's frame (`2·gcd(|p − q|, n)`).
fn border_theorem(design: &Design, b: &crate::BorderSource) -> Option<Fact> {
    use crate::{BorderPath, CornerStyle};
    let unit = b.unit.resolve(design).ok()?;
    let plain = unit.masks.is_empty()
        && unit.breaks.values().all(|x| *x == Break::None)
        && design.flips.is_empty()
        && design.terminations.is_empty()
        && design.capsules.is_empty();
    if !plain {
        return None;
    }
    let lay = b.layout(design).ok()?;
    let n = lay.width;
    let cells = |r: &crate::BorderRun| r.repeats * lay.unit_cols;
    let fact = |theorem, p: u32, q: u32, m: Option<Half>, value: u64| {
        Some(Fact::StrandCountTheorem { theorem, p, q, n: m, value: value as u32 })
    };
    match (&b.path, lay.corners.len(), lay.closed) {
        (_, 0, false) if b.terminations == (None, None) && lay.runs.len() == 1 => {
            let l = cells(&lay.runs[0]);
            fact(Theorem::PlaitGcd, l, n, None, gcd(l.into(), n.into()))
        }
        (_, 0, true) => {
            let l = cells(&lay.runs[0]);
            fact(Theorem::AnnulusGcd, n, l, Some(Half::int(n)), gcd(2 * u64::from(n), l.into()))
        }
        (BorderPath::Rectangle { .. }, 4, true) if b.corner == CornerStyle::Plait => {
            let r = &lay.runs;
            if cells(&r[0]) != cells(&r[2]) || cells(&r[1]) != cells(&r[3]) {
                return None;
            }
            let (p, q) = (cells(&r[0]) + 2 * n, cells(&r[1]) + 2 * n);
            fact(Theorem::FrameGcd, p, q, Some(Half::int(n)), 2 * gcd(u64::from(p.abs_diff(q)), n.into()))
        }
        _ => None,
    }
}
