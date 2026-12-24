use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::border::BorderSource;
use crate::capsule::{Capsule, CapsulePlacement};
use crate::lattice::{LatticeSource, PolarSource, relative_state};
use crate::scaffold::{Scaffold, break_state};
use crate::weave::{Knot, StrandFingerprint};
use crate::{EdgeState, Error, Half};

/// Maximum Grid side in cells.
pub const MAX_GRID: u32 = 1024;

/// A crossing site of a Grid in doubled coordinates: `x + y` is odd.
///
/// Polar, tilted, wrapped, triangular and hexagonal Sources address their Pivots
/// with the same type in their own doubled coordinates (see [`crate::PolarSource`]
/// and the `lattice` module docs).
///
/// Primary dots (cell corners) are at (even, even), secondary dots (cell centres)
/// at (odd, odd). Ordered by `(y, x)` (row-major), which is the order Documents
/// and the Compact code use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Pivot {
    /// Doubled x coordinate.
    pub x: i32,
    /// Doubled y coordinate (grows downwards).
    pub y: i32,
}

impl Pivot {
    /// A pivot at doubled coordinates `(x, y)`.
    pub const fn new(x: i32, y: i32) -> Pivot {
        Pivot { x, y }
    }

    /// True when `x + y` is odd.
    pub const fn has_pivot_parity(self) -> bool {
        (self.x + self.y).rem_euclid(2) == 1
    }

    /// True when the pivot lies on a vertical cell side, i.e. it joins two
    /// horizontally adjacent cells (`x` even).
    pub const fn joins_horizontal_neighbours(self) -> bool {
        self.x.rem_euclid(2) == 0
    }
}

impl Ord for Pivot {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.y, self.x).cmp(&(other.y, other.x))
    }
}

impl PartialOrd for Pivot {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A Grid cell; its centre (secondary dot) is at doubled `(2·col + 1, 2·row + 1)`.
/// Ordered by `(row, col)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cell {
    /// Column, from the left.
    pub col: u32,
    /// Row, from the top.
    pub row: u32,
}

impl Cell {
    /// The cell at `(col, row)`.
    pub const fn new(col: u32, row: u32) -> Cell {
        Cell { col, row }
    }

    /// The cell centre in doubled coordinates.
    pub const fn centre(self) -> (i32, i32) {
        (2 * self.col as i32 + 1, 2 * self.row as i32 + 1)
    }

    /// The four pivots on the cell's sides in the order E, N, W, S.
    pub const fn pivots(self) -> [Pivot; 4] {
        let (x, y) = self.centre();
        [Pivot::new(x + 1, y), Pivot::new(x, y - 1), Pivot::new(x - 1, y), Pivot::new(x, y + 1)]
    }
}

impl Ord for Cell {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.row, self.col).cmp(&(other.row, other.col))
    }
}

impl PartialOrd for Cell {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The user-level operation on a Grid Pivot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Break {
    /// No Break: a normal crossing.
    #[default]
    None,
    /// A horizontal Break line through the Pivot.
    Horizontal,
    /// A vertical Break line through the Pivot.
    Vertical,
}

impl Break {
    /// The Break turned through 90° (`Horizontal ↔ Vertical`).
    pub const fn rotated(self) -> Break {
        match self {
            Break::None => Break::None,
            Break::Horizontal => Break::Vertical,
            Break::Vertical => Break::Horizontal,
        }
    }

    /// The next state in the editor's tap cycle `None → Horizontal → Vertical → None`.
    pub const fn cycle(self) -> Break {
        match self {
            Break::None => Break::Horizontal,
            Break::Horizontal => Break::Vertical,
            Break::Vertical => Break::None,
        }
    }
}

/// A side of a rectangular Grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Side {
    /// Top.
    N,
    /// Right.
    E,
    /// Bottom.
    S,
    /// Left.
    W,
}

impl Side {
    /// All sides in the order N, E, S, W.
    pub const ALL: [Side; 4] = [Side::N, Side::E, Side::S, Side::W];

    const fn bit(self) -> u8 {
        match self {
            Side::N => 1,
            Side::E => 2,
            Side::S => 4,
            Side::W => 8,
        }
    }
}

/// A set of Grid sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SideSet(pub u8);

impl SideSet {
    /// No side.
    pub const NONE: SideSet = SideSet(0);
    /// All four sides.
    pub const ALL: SideSet = SideSet(15);

    /// A set from a list of sides.
    pub fn of(sides: &[Side]) -> SideSet {
        SideSet(sides.iter().fold(0, |acc, s| acc | s.bit()))
    }

    /// Membership test.
    pub const fn contains(self, side: Side) -> bool {
        self.0 & side.bit() != 0
    }

    /// Adds a side.
    pub fn insert(&mut self, side: Side) {
        self.0 |= side.bit();
    }

    /// True when empty.
    pub const fn is_empty(self) -> bool {
        self.0 & 15 == 0
    }

    /// The sides in N, E, S, W order.
    pub fn iter(self) -> impl Iterator<Item = Side> {
        Side::ALL.into_iter().filter(move |s| self.contains(*s))
    }
}

/// Whether strands turn back at the Grid's perimeter or run off it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Border {
    /// Strands turn back at every perimeter Pivot.
    #[default]
    Closed,
    /// Strands run off the Grid on the listed sides and end in Terminations.
    Open {
        /// The open sides.
        sides: SideSet,
    },
}

impl Border {
    /// The open sides (empty for `Closed`).
    pub fn open_sides(self) -> SideSet {
        match self {
            Border::Closed => SideSet::NONE,
            Border::Open { sides } => sides,
        }
    }
}

/// Integer stitch parameters carried for the Chart Purpose; topology ignores them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StitchParams {
    /// Stitches per cell.
    pub cell_stitches: u32,
    /// Ribbon width in stitches.
    pub width_stitches: u32,
    /// Gap in stitches.
    pub gap_stitches: u32,
}

/// The rectangular Source: `cols × rows` cells with Breaks, Masks and a Border.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GridSource {
    /// Number of columns, ≥ 1.
    pub cols: u32,
    /// Number of rows in half steps, ≥ ½. A half-integer count staggers the bottom
    /// perimeter.
    pub rows: Half,
    /// Closed or open perimeter.
    pub border: Border,
    /// Breaks by Pivot; absent means [`Break::None`].
    pub breaks: BTreeMap<Pivot, Break>,
    /// Cells switched off.
    pub masks: BTreeSet<Cell>,
    /// Chart-mode stitch parameters.
    pub stitch: Option<StitchParams>,
}

/// What a Pivot is on a given Grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PivotKind {
    /// Between two cells (`a` west/north of `b`).
    Interior { a: Cell, b: Cell },
    /// On the perimeter next to `cell`, on side `side`.
    Perimeter { cell: Cell, side: Side },
    /// Not a pivot of this grid.
    Outside,
}

impl GridSource {
    /// A closed `cols × rows` Plait (no Breaks, no Masks).
    pub fn new(cols: u32, rows: u32) -> GridSource {
        GridSource::with_rows(cols, Half::int(rows))
    }

    /// A closed Plait with a possibly half-integer row count.
    pub fn with_rows(cols: u32, rows: Half) -> GridSource {
        GridSource { cols, rows, border: Border::Closed, breaks: BTreeMap::new(), masks: BTreeSet::new(), stitch: None }
    }

    /// Number of cell rows actually built (`⌈rows⌉`).
    pub fn cell_rows(&self) -> u32 {
        self.rows.ceil()
    }

    /// True when `cell` lies inside the grid.
    pub fn contains(&self, cell: Cell) -> bool {
        cell.col < self.cols && cell.row < self.cell_rows()
    }

    /// True when `cell` is inside the grid and not masked.
    pub fn is_live(&self, cell: Cell) -> bool {
        self.contains(cell) && !self.masks.contains(&cell)
    }

    pub(crate) fn pivot_kind(&self, p: Pivot) -> PivotKind {
        if !p.has_pivot_parity() {
            return PivotKind::Outside;
        }
        let w = 2 * self.cols as i32;
        let h = 2 * self.cell_rows() as i32;
        if p.x < 0 || p.y < 0 || p.x > w || p.y > h {
            return PivotKind::Outside;
        }
        let cell = |x: i32, y: i32| Cell::new(((x - 1) / 2) as u32, ((y - 1) / 2) as u32);
        if p.joins_horizontal_neighbours() {
            // vertical cell side at x, row centre at y
            if p.x == 0 {
                PivotKind::Perimeter { cell: cell(1, p.y), side: Side::W }
            } else if p.x == w {
                PivotKind::Perimeter { cell: cell(w - 1, p.y), side: Side::E }
            } else {
                PivotKind::Interior { a: cell(p.x - 1, p.y), b: cell(p.x + 1, p.y) }
            }
        } else if p.y == 0 {
            PivotKind::Perimeter { cell: cell(p.x, 1), side: Side::N }
        } else if p.y == h {
            PivotKind::Perimeter { cell: cell(p.x, h - 1), side: Side::S }
        } else {
            PivotKind::Interior { a: cell(p.x, p.y - 1), b: cell(p.x, p.y + 1) }
        }
    }

    /// True when `p` lies in the fixed half row of a half-integer Grid: its state is
    /// set by the constructor and cannot carry a user Break.
    pub fn is_fixed_pivot(&self, p: Pivot) -> bool {
        !self.rows.is_integer() && p.joins_horizontal_neighbours() && p.y == 2 * self.cell_rows() as i32 - 1
    }

    /// True when `p` is an editable interior Pivot: not fixed, and at least one of its
    /// two cells is live (a Pivot next to exactly one masked cell edits
    /// normally; its Break is stored but has no effect until the cell is unmasked).
    pub fn is_user_pivot(&self, p: Pivot) -> bool {
        match self.pivot_kind(p) {
            PivotKind::Interior { a, b } => (self.is_live(a) || self.is_live(b)) && !self.is_fixed_pivot(p),
            _ => false,
        }
    }

    /// True when `p` is an interior Pivot between two live cells, i.e. a Scaffold
    /// edge exists there and a Break changes the Knot.
    pub fn is_active_pivot(&self, p: Pivot) -> bool {
        match self.pivot_kind(p) {
            PivotKind::Interior { a, b } => self.is_live(a) && self.is_live(b) && !self.is_fixed_pivot(p),
            _ => false,
        }
    }

    /// Checks that a Break may be stored at `p`: any interior Pivot that is not fixed
    /// by a half row. Breaks next to (or inside) masked cells are kept but inactive.
    pub fn check_pivot(&self, p: Pivot) -> Result<(), Error> {
        match self.pivot_kind(p) {
            PivotKind::Interior { .. } if !self.is_fixed_pivot(p) => Ok(()),
            _ => Err(Error::InvalidPivot(p)),
        }
    }

    /// All editable Pivots ([`GridSource::is_user_pivot`]), in row-major `(y, x)` order.
    pub fn user_pivots(&self) -> impl Iterator<Item = Pivot> + '_ {
        self.interior_pivots().filter(|p| self.is_user_pivot(*p))
    }

    /// All active Pivots ([`GridSource::is_active_pivot`]), in row-major `(y, x)` order.
    pub fn active_pivots(&self) -> impl Iterator<Item = Pivot> + '_ {
        self.interior_pivots().filter(|p| self.is_active_pivot(*p))
    }

    /// All interior Pivots of the unmasked rectangle (`2·cols·rows − cols − rows`
    /// for integer rows), regardless of Masks, in `(y, x)` order. This is the
    /// enumeration the Compact code uses.
    pub fn interior_pivots(&self) -> impl Iterator<Item = Pivot> + '_ {
        let w = 2 * self.cols as i32;
        let h = 2 * self.cell_rows() as i32;
        (1..h).flat_map(move |y| {
            (1..w).filter_map(move |x| {
                let p = Pivot::new(x, y);
                (p.has_pivot_parity() && !self.is_fixed_pivot(p)).then_some(p)
            })
        })
    }

    /// The Break at `p` (`None` when absent).
    pub fn break_at(&self, p: Pivot) -> Break {
        self.breaks.get(&p).copied().unwrap_or_default()
    }

    /// Validates sizes, Breaks and Masks.
    pub fn validate(&self) -> Result<(), Error> {
        if self.cols == 0 || self.rows.0 == 0 {
            return Err(Error::EmptySource);
        }
        if self.cols > MAX_GRID || self.rows.ceil() > MAX_GRID {
            return Err(Error::SizeLimit { what: "grid side", max: u64::from(MAX_GRID) });
        }
        for c in &self.masks {
            if !self.contains(*c) {
                return Err(Error::InvalidCell(*c));
            }
        }
        for (p, b) in &self.breaks {
            if *b != Break::None {
                self.check_pivot(*p)?;
            }
        }
        Ok(())
    }
}

/// Stable identifier of a Free-graph vertex within its Document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FreeVertexId(pub u32);

/// Stable identifier of a Free-graph edge within its Document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FreeEdgeId(pub u32);

/// A hand-placed vertex of a Free graph.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FreeVertex {
    /// Position in abstract units, +y down.
    pub pos: [f64; 2],
    /// Pinned against relaxation.
    pub pinned: bool,
}

/// A hand-drawn edge of a Free graph.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FreeEdge {
    /// One end.
    pub a: FreeVertexId,
    /// The other end (equal to `a` for a loop).
    pub b: FreeVertexId,
    /// What happens at the edge's midpoint.
    pub state: crate::EdgeState,
    /// −1, 0 or +1: bends the edge to disambiguate parallel edges.
    pub bend: i8,
}

/// A Source that is a Scaffold edited directly.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FreeSource {
    /// Vertices by id.
    pub vertices: BTreeMap<FreeVertexId, FreeVertex>,
    /// Edges by id.
    pub edges: BTreeMap<FreeEdgeId, FreeEdge>,
}

impl FreeSource {
    /// An empty Free graph.
    pub fn new() -> FreeSource {
        FreeSource::default()
    }

    /// Adds a vertex at `pos` and returns its id.
    pub fn add_vertex(&mut self, pos: [f64; 2]) -> FreeVertexId {
        let id = FreeVertexId(self.vertices.keys().next_back().map_or(0, |k| k.0 + 1));
        self.vertices.insert(id, FreeVertex { pos, pinned: false });
        id
    }

    /// Adds an edge in state `Cross` and returns its id.
    pub fn add_edge(&mut self, a: FreeVertexId, b: FreeVertexId) -> FreeEdgeId {
        let id = FreeEdgeId(self.edges.keys().next_back().map_or(0, |k| k.0 + 1));
        self.edges.insert(id, FreeEdge { a, b, state: crate::EdgeState::Cross, bend: 0 });
        id
    }

    /// A closed polygon with `n` vertices on a circle of radius `r`.
    pub fn polygon(n: u32, r: f64) -> FreeSource {
        let mut g = FreeSource::new();
        let ids: Vec<_> = (0..n)
            .map(|i| {
                let t = core::f64::consts::TAU * f64::from(i) / f64::from(n) - core::f64::consts::FRAC_PI_2;
                g.add_vertex([r * libm::cos(t), r * libm::sin(t)])
            })
            .collect();
        for i in 0..ids.len() {
            g.add_edge(ids[i], ids[(i + 1) % ids.len()]);
        }
        g
    }
}

/// The constructor from which a Scaffold is derived.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Source {
    /// The rectangular Source.
    Grid(GridSource),
    /// A Scaffold edited directly.
    Free(FreeSource),
    /// Rings and sectors: annulus, disc or rosette.
    Polar(PolarSource),
    /// A triangular, hexagonal, tilted or wrapped lattice.
    Lattice(LatticeSource),
    /// A Unit strip repeated along a path.
    Border(BorderSource),
}

impl Source {
    /// The Source's kind as used in Documents: `"grid"`, `"free"`, `"polar"`, `"lattice"`, `"border"`.
    pub fn kind_name(&self) -> &'static str {
        match self {
            Source::Grid(_) => "grid",
            Source::Free(_) => "free",
            Source::Polar(_) => "polar",
            Source::Lattice(_) => "lattice",
            Source::Border(_) => "border",
        }
    }

    /// Checks that a Break may be stored at `p` (every Source with Pivots; Free
    /// graphs edit Edge states instead).
    pub fn check_pivot(&self, p: Pivot) -> Result<(), Error> {
        match self {
            Source::Grid(g) => g.check_pivot(p),
            Source::Polar(s) => s.array().check_pivot(p),
            Source::Lattice(l) => l.check_pivot(p),
            Source::Free(_) => Err(Error::Unsupported("Breaks on a Free graph (set Edge states instead)")),
            Source::Border(_) => Err(Error::Unsupported("Breaks of a Border live in its Unit")),
        }
    }

    /// True when `p` is editable (valid, next to at least one live cell).
    pub fn is_user_pivot(&self, p: Pivot) -> bool {
        match self {
            Source::Grid(g) => g.is_user_pivot(p),
            Source::Polar(s) => s.array().is_user_pivot(p),
            Source::Lattice(l) => l.is_user_pivot(p),
            Source::Free(_) | Source::Border(_) => false,
        }
    }

    /// True when a Scaffold edge exists at `p`, so a Break there changes the Knot.
    pub fn is_active_pivot(&self, p: Pivot) -> bool {
        match self {
            Source::Grid(g) => g.is_active_pivot(p),
            Source::Polar(s) => s.array().is_active_pivot(p),
            Source::Lattice(l) => l.is_active_pivot(p),
            Source::Free(_) | Source::Border(_) => false,
        }
    }

    /// Every editable Pivot in `(y, x)` order.
    pub fn user_pivots(&self) -> Vec<Pivot> {
        match self {
            Source::Grid(g) => g.user_pivots().collect(),
            Source::Polar(s) => {
                let a = s.array();
                a.pivots().into_iter().filter(|p| a.is_user_pivot(*p)).collect()
            }
            Source::Lattice(l) => l.pivots().into_iter().filter(|p| l.is_user_pivot(*p)).collect(),
            Source::Free(_) | Source::Border(_) => Vec::new(),
        }
    }

    /// The Breaks, for Sources that have them.
    pub fn breaks(&self) -> Option<&BTreeMap<Pivot, Break>> {
        match self {
            Source::Grid(g) => Some(&g.breaks),
            Source::Polar(s) => Some(&s.breaks),
            Source::Lattice(l) => Some(&l.breaks),
            Source::Free(_) | Source::Border(_) => None,
        }
    }

    pub(crate) fn breaks_mut(&mut self) -> Option<&mut BTreeMap<Pivot, Break>> {
        match self {
            Source::Grid(g) => Some(&mut g.breaks),
            Source::Polar(s) => Some(&mut s.breaks),
            Source::Lattice(l) => Some(&mut l.breaks),
            Source::Free(_) | Source::Border(_) => None,
        }
    }

    /// The Break at `p` (`None` when absent or for a Free graph).
    pub fn break_at(&self, p: Pivot) -> Break {
        self.breaks().and_then(|b| b.get(&p).copied()).unwrap_or_default()
    }

    /// The Edge state a Break at `p` maps to: a Break parallel to the edge is
    /// Wall-along, perpendicular Wall-across (Grid, Polar, tilted and wrapped
    /// lattices); on triangular and hexagonal lattices `Horizontal` means along and
    /// `Vertical` across.
    pub fn break_state(&self, p: Pivot, b: Break) -> EdgeState {
        match self {
            Source::Lattice(l) if l.has_relative_breaks() => relative_state(b),
            _ => break_state(p, b),
        }
    }

    /// Checks that `cell` may be masked.
    pub fn check_cell(&self, cell: Cell) -> Result<(), Error> {
        let ok = match self {
            Source::Grid(g) => g.contains(cell),
            Source::Polar(s) => s.can_mask(cell),
            Source::Lattice(l) => l.contains(cell),
            Source::Free(_) => return Err(Error::Unsupported("Masks on a Free graph")),
            Source::Border(_) => return Err(Error::Unsupported("Masks of a Border live in its Unit")),
        };
        if ok { Ok(()) } else { Err(Error::InvalidCell(cell)) }
    }

    pub(crate) fn masks_mut(&mut self) -> Option<&mut BTreeSet<Cell>> {
        match self {
            Source::Grid(g) => Some(&mut g.masks),
            Source::Polar(s) => Some(&mut s.masks),
            Source::Lattice(l) => Some(&mut l.masks),
            Source::Free(_) | Source::Border(_) => None,
        }
    }
}

/// The weave rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WeaveMode {
    /// Alternating over/under from the checkerboard rule.
    #[default]
    Plain,
    /// Periodic twill (not yet supported).
    Twill {
        /// Passes over.
        over: u8,
        /// Passes under.
        under: u8,
    },
    /// No automatic rule beyond explicit Flips (treated as Plain plus Flips).
    Free,
}

/// A reference to a Scaffold edge that survives rebuilds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EdgeRef {
    /// The Grid edge whose midpoint is this Pivot (interior or perimeter).
    Pivot(Pivot),
    /// A Free-graph edge.
    Free(FreeEdgeId),
}

/// Which end of an edge a dart leaves from. For Grid edges `A` is the west or
/// north cell (the panel cell for perimeter stubs); for Free edges `A` is `edge.a`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EdgeEnd {
    /// The first end.
    A,
    /// The second end.
    B,
}

/// The side of a dart, looking along it away from its vertex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Hand {
    /// The counter-clockwise side.
    Left,
    /// The clockwise side.
    Right,
}

impl Hand {
    /// The other hand.
    pub const fn other(self) -> Hand {
        match self {
            Hand::Left => Hand::Right,
            Hand::Right => Hand::Left,
        }
    }
}

/// A corner of the Scaffold addressed stably: the strand piece beside the dart
/// leaving `end` of `edge`, on `hand`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DartRef {
    /// The edge.
    pub edge: EdgeRef,
    /// Which end the dart leaves from.
    pub end: EdgeEnd,
    /// Which side of the dart.
    pub hand: Hand,
}

/// How a Termination ends a Strand.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TerminationKind {
    /// A clean pointed end.
    Point,
    /// A small closed loop.
    Loop,
    /// The end flows into another end.
    Merge {
        /// The other end.
        with: DartRef,
    },
    /// A Zoomorph head, tail or limb, drawn by geom with the glyph fitted at
    /// the end's neck port.
    Zoomorph {
        /// Glyph reference: `<id>[;mirror][;rotate=<degrees>]`, e.g.
        /// `knot.heads.hound;mirror` (`knotwork_geom::GlyphRef`).
        glyph: String,
    },
}

/// A model object that cuts the strand piece at `at` into two legal ends.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Termination {
    /// The strand piece that is cut.
    pub at: DartRef,
    /// The kind of end.
    pub kind: TerminationKind,
}

/// Per-strand data carried for format and geometry; opaque to the core.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StrandOverride {
    /// RGBA colour.
    pub colour: Option<[u8; 4]>,
}

/// The user's editable description of a knot: a Source plus per-element overrides.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Design {
    /// The constructor.
    pub source: Source,
    /// Inverts every Crossing's over/under.
    pub global_flip: bool,
    /// The weave rule.
    pub weave: WeaveMode,
    /// Explicit per-crossing Flip overrides.
    pub flips: BTreeSet<EdgeRef>,
    /// Terminations.
    pub terminations: Vec<Termination>,
    /// Capsules placed into this Design, in build order (target: 1000×1000 < 1 s native).
    pub capsules: Vec<CapsulePlacement>,
    /// The Capsules this Design defines inline, by id: what [`Design::capsules`]
    /// and a Border's Capsule Units refer to.
    pub capsule_library: Vec<Capsule>,
    /// Per-strand overrides keyed by fingerprint.
    pub strand_overrides: BTreeMap<StrandFingerprint, StrandOverride>,
}

/// How [`Design::resize_grid`] keeps existing content in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Anchor {
    /// Keep the top-left corner fixed.
    #[default]
    TopLeft,
    /// Keep the top edge fixed, centred horizontally.
    Top,
    /// Keep the top-right corner fixed.
    TopRight,
    /// Keep the left edge fixed, centred vertically.
    Left,
    /// Keep the content centred (shifts by whole cells).
    Centre,
    /// Keep the right edge fixed, centred vertically.
    Right,
    /// Keep the bottom-left corner fixed.
    BottomLeft,
    /// Keep the bottom edge fixed, centred horizontally.
    Bottom,
    /// Keep the bottom-right corner fixed.
    BottomRight,
}

impl Anchor {
    /// All nine anchors, row by row.
    pub const ALL: [Anchor; 9] = [
        Anchor::TopLeft,
        Anchor::Top,
        Anchor::TopRight,
        Anchor::Left,
        Anchor::Centre,
        Anchor::Right,
        Anchor::BottomLeft,
        Anchor::Bottom,
        Anchor::BottomRight,
    ];

    /// Horizontal and vertical alignment: 0 = start, 1 = middle, 2 = end.
    pub const fn alignment(self) -> (u8, u8) {
        match self {
            Anchor::TopLeft => (0, 0),
            Anchor::Top => (1, 0),
            Anchor::TopRight => (2, 0),
            Anchor::Left => (0, 1),
            Anchor::Centre => (1, 1),
            Anchor::Right => (2, 1),
            Anchor::BottomLeft => (0, 2),
            Anchor::Bottom => (1, 2),
            Anchor::BottomRight => (2, 2),
        }
    }
}

impl Design {
    /// A Design with the given Source and default overrides.
    pub fn new(source: Source) -> Design {
        Design {
            source,
            global_flip: false,
            weave: WeaveMode::Plain,
            flips: BTreeSet::new(),
            terminations: Vec::new(),
            capsules: Vec::new(),
            capsule_library: Vec::new(),
            strand_overrides: BTreeMap::new(),
        }
    }

    /// A Design on a Border Source.
    pub fn border(border: BorderSource) -> Design {
        Design::new(Source::Border(border))
    }

    /// The Border Source, if this is a Border Design.
    pub fn as_border(&self) -> Option<&BorderSource> {
        match &self.source {
            Source::Border(b) => Some(b),
            _ => None,
        }
    }

    /// A Design on a Grid Source.
    pub fn grid(grid: GridSource) -> Design {
        Design::new(Source::Grid(grid))
    }

    /// A Design on a Free graph Source.
    pub fn free(graph: FreeSource) -> Design {
        Design::new(Source::Free(graph))
    }

    /// A Design on a Polar Source.
    pub fn polar(polar: PolarSource) -> Design {
        Design::new(Source::Polar(polar))
    }

    /// A Design on a lattice Source.
    pub fn lattice(lattice: LatticeSource) -> Design {
        Design::new(Source::Lattice(lattice))
    }

    /// The Grid Source, if this is a Grid Design.
    pub fn as_grid(&self) -> Option<&GridSource> {
        match &self.source {
            Source::Grid(g) => Some(g),
            _ => None,
        }
    }

    /// Mutable access to the Grid Source.
    pub fn as_grid_mut(&mut self) -> Option<&mut GridSource> {
        match &mut self.source {
            Source::Grid(g) => Some(g),
            _ => None,
        }
    }

    /// The Polar Source, if this is a Polar Design.
    pub fn as_polar(&self) -> Option<&PolarSource> {
        match &self.source {
            Source::Polar(p) => Some(p),
            _ => None,
        }
    }

    /// The lattice Source, if this is a lattice Design.
    pub fn as_lattice(&self) -> Option<&LatticeSource> {
        match &self.source {
            Source::Lattice(l) => Some(l),
            _ => None,
        }
    }

    /// Builds the Scaffold of a wrapped Source cut open along its seams (for
    /// drawing the unrolled strip); equals [`Design::scaffold`] for other Sources.
    pub fn unrolled_scaffold(&self) -> Result<Scaffold, Error> {
        Scaffold::build_unrolled(self)
    }

    /// Builds the Scaffold. Deterministic; O(V + E).
    pub fn scaffold(&self) -> Result<Scaffold, Error> {
        Scaffold::build(self)
    }

    /// Builds the Scaffold and weaves the Knot.
    pub fn weave(&self) -> Result<Knot, Error> {
        Ok(Knot::from_scaffold(Arc::new(self.scaffold()?)))
    }

    /// Sets the Break at a Pivot (validating it), on every Source with Pivots
    /// (Grid, Polar, lattices). Breaks next to masked cells are stored but inactive.
    pub fn set_break(&mut self, pivot: Pivot, b: Break) -> Result<(), Error> {
        if b != Break::None {
            self.source.check_pivot(pivot)?;
        }
        let breaks = self.source.breaks_mut().ok_or(Error::Unsupported("set_break on a Free graph"))?;
        if b == Break::None {
            breaks.remove(&pivot);
        } else {
            breaks.insert(pivot, b);
        }
        Ok(())
    }

    /// Switches a cell off (`on == true`) or back on (`on == false`). Breaks on its
    /// sides are kept (inactive while masked) and apply again when unmasked.
    pub fn set_mask(&mut self, cell: Cell, on: bool) -> Result<(), Error> {
        self.source.check_cell(cell)?;
        let masks = self.source.masks_mut().ok_or(Error::Unsupported("set_mask on a Free graph"))?;
        if on {
            masks.insert(cell);
        } else {
            masks.remove(&cell);
        }
        Ok(())
    }

    /// Flood-fills the Mask state of `from` onto its 4-connected region; when
    /// `bounded_by_breaks`, the fill does not cross a Break lying along a cell side.
    /// Returns the cells changed.
    pub fn flood_mask(&mut self, from: Cell, on: bool, bounded_by_breaks: bool) -> Result<Vec<Cell>, Error> {
        let g = self.as_grid().ok_or(Error::Unsupported("flood_mask on a non-grid source"))?;
        if !g.contains(from) {
            return Err(Error::InvalidCell(from));
        }
        let target = g.masks.contains(&from);
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::from([from]);
        seen.insert(from);
        while let Some(c) = queue.pop_front() {
            let (x, y) = c.centre();
            let steps = [
                (2, 0, Break::Vertical),
                (0, -2, Break::Horizontal),
                (-2, 0, Break::Vertical),
                (0, 2, Break::Horizontal),
            ];
            for (dx, dy, along_side) in steps {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 {
                    continue;
                }
                let n = Cell::new(((nx - 1) / 2) as u32, ((ny - 1) / 2) as u32);
                if !g.contains(n) || seen.contains(&n) || g.masks.contains(&n) != target {
                    continue;
                }
                let p = Pivot::new(x + dx / 2, y + dy / 2);
                if bounded_by_breaks && g.break_at(p) == along_side {
                    continue;
                }
                seen.insert(n);
                queue.push_back(n);
            }
        }
        let changed: Vec<Cell> = if target == on { Vec::new() } else { seen.into_iter().collect() };
        for c in &changed {
            self.set_mask(*c, on)?;
        }
        Ok(changed)
    }

    /// Resizes a Grid, keeping Breaks and Masks that still fit. Content is shifted
    /// by whole cells (an even number of half-cells) so Pivot parity is preserved.
    pub fn resize_grid(&mut self, cols: u32, rows: Half, anchor: Anchor) -> Result<(), Error> {
        let g = self.as_grid().ok_or(Error::Unsupported("resize_grid on a non-grid source"))?;
        let mut next = GridSource { cols, rows, ..g.clone() };
        next.breaks.clear();
        next.masks.clear();
        let shift = |align: u8, old: u32, new: u32| -> i32 {
            let d = new as i32 - old as i32;
            match align {
                0 => 0,
                1 => d.div_euclid(2),
                _ => d,
            }
        };
        let (ax, ay) = anchor.alignment();
        let dx = shift(ax, g.cols, cols);
        let dy = shift(ay, g.cell_rows(), next.cell_rows());
        for c in &g.masks {
            let (col, row) = (c.col as i32 + dx, c.row as i32 + dy);
            if col >= 0 && row >= 0 {
                let n = Cell::new(col as u32, row as u32);
                if next.contains(n) {
                    next.masks.insert(n);
                }
            }
        }
        for (p, b) in &g.breaks {
            let n = Pivot::new(p.x + 2 * dx, p.y + 2 * dy);
            if *b != Break::None && next.check_pivot(n).is_ok() {
                next.breaks.insert(n, *b);
            }
        }
        next.validate()?;
        self.source = Source::Grid(next);
        Ok(())
    }
}
