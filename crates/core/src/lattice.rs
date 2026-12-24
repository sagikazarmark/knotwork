//! Polar and lattice Sources: annulus, disc and rosette rings;
//! triangular, hexagonal and tilted lattices; cylinder and torus wraps.
//!
//! **Coordinates.** Every Source here addresses its Pivots by a [`Pivot`] in
//! doubled coordinates, so Breaks, Flips ([`crate::EdgeRef::Pivot`]) and
//! Terminations work exactly as on a Grid:
//!
//! * *Polar*: `x` is the doubled sector coordinate (`0 ≤ x < 2·sectors`, wrapping),
//!   `y` the doubled ring coordinate (ring 0 innermost). A cell `(sector, ring)` is a
//!   [`Cell`] `{ col: sector, row: ring }` centred at `(2s + 1, 2r + 1)`. A Pivot with
//!   even `x` joins two sector neighbours (a crossing on a radial cell side), one with
//!   even `y` two ring neighbours. [`Break::Horizontal`] is a **tangential** Break
//!   (along the ring, JSON `"t"`), [`Break::Vertical`] a **radial** one (`"r"`); as on a
//!   Grid, a Break parallel to the edge is Wall-along, perpendicular Wall-across.
//! * *Tilted* and *Wrapped* (square lattice): exactly a Grid's coordinates. Seam
//!   Pivots of a wrap are `(0, y)` (left/right glued) and `(x, 0)` (top/bottom glued).
//! * *Tri* / *Hex*: axial coordinates `(i, j)` of the triangular lattice (directions
//!   `(1, 0)` at 0°, `(0, 1)` at 60°), a [`Cell`] `{ col: i, row: j }`. Tri vertices are
//!   these points; Hex vertices are the triangles between them, and a Hex *cell* is
//!   the hexagon around a point. A Pivot is the midpoint of a triangular-lattice
//!   edge in doubled axial coordinates (`(2i + 1, 2j)`, `(2i, 2j + 1)` or
//!   `(2i + 1, 2j − 1)`). Breaks are relative to the Scaffold edge, as if it were
//!   horizontal: [`Break::Horizontal`] = Wall-along (JSON `"a"`), [`Break::Vertical`]
//!   = Wall-across (`"x"`).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::f64::consts::PI;

use crate::design::MAX_GRID;
use crate::scaffold::{
    Builder, EdgeLookup, NONE, OuterRule, break_state, grid_builder, rotations_by_angle, screen_angle,
};
use crate::weave::{CrossingId, HalfPass, Knot, StrandId};
use crate::{
    Break, Cell, Design, EdgeEnd, EdgeKey, EdgeRef, EdgeState, Error, GridSource, Half, Origin, Pivot, Scaffold, Source,
};

/// Maximum number of sectors, rings or lattice vertices per side.
pub const MAX_LATTICE: u32 = MAX_GRID;

const SQRT3: f64 = 1.732_050_807_568_877_2;

// ───────────────────────────── Polar ─────────────────────────────

/// How the innermost ring of a [`PolarSource`] is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PolarKind {
    /// Rings around a hole. With half-integer `rings` the outermost ring is a half
    /// ring whose cells merge into one hub vertex at infinity, so the outer turning
    /// points sit half a sector from the inner ones and an odd number of Strand
    /// segments cross every radial line (F&M Thm 2).
    #[default]
    Annulus,
    /// Ring 0 collapses to one centre vertex of degree `sectors` (Glassner's
    /// circular net); topologically an annulus of `rings − ½`.
    Disc,
    /// Ring 0 collapses to a `k`-gon (`k ≥ 3`, `k | sectors`); corner `i` joins the
    /// `sectors/k` cells of ring 1 in sectors `i·sectors/k ..`.
    Rosette {
        /// Corners of the central polygon.
        k: u32,
    },
}

/// The doubled polar address of a Pivot: `x` = doubled sector, `y` = doubled ring.
pub type PolarPivot = Pivot;
/// A Polar cell: `col` = sector (counter-clockwise from the +x axis), `row` = ring
/// (0 innermost).
pub type PolarCell = Cell;

/// The Polar Source: `sectors × rings` cells in rings around a centre.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PolarSource {
    /// Number of sectors, ≥ 3.
    pub sectors: u32,
    /// Number of rings in half steps, ≥ ½ (Annulus) or a whole number ≥ 1 (Disc, Rosette).
    pub rings: Half,
    /// Annulus, Disc or Rosette.
    pub kind: PolarKind,
    /// Breaks by doubled polar Pivot (`Horizontal` = tangential, `Vertical` = radial).
    pub breaks: BTreeMap<Pivot, Break>,
    /// Cells switched off (cells of merged rings cannot be masked).
    pub masks: BTreeSet<Cell>,
}

impl PolarSource {
    /// An unbroken annulus of `sectors × rings`.
    pub fn annulus(sectors: u32, rings: Half) -> PolarSource {
        PolarSource { sectors, rings, kind: PolarKind::Annulus, breaks: BTreeMap::new(), masks: BTreeSet::new() }
    }

    /// An unbroken disc: a centre vertex plus `rings − 1` full rings.
    pub fn disc(sectors: u32, rings: u32) -> PolarSource {
        PolarSource { kind: PolarKind::Disc, ..PolarSource::annulus(sectors, Half::int(rings)) }
    }

    /// An unbroken rosette: a central `k`-gon plus `rings − 1` full rings.
    pub fn rosette(sectors: u32, rings: u32, k: u32) -> PolarSource {
        PolarSource { kind: PolarKind::Rosette { k }, ..PolarSource::annulus(sectors, Half::int(rings)) }
    }

    /// Number of cell rings built (`⌈rings⌉`, the half ring included).
    pub fn cell_rings(&self) -> u32 {
        self.rings.ceil()
    }

    /// True for an Annulus with a half-integer ring count (outer hub at infinity).
    pub fn has_outer_hub(&self) -> bool {
        self.kind == PolarKind::Annulus && !self.rings.is_integer()
    }

    /// The `p` of Fisher & Mellor's annulus theorem `gcd(2p, q)`: the ring count of
    /// an Annulus, `rings − ½` for a Disc (its centre is a collapsed half ring);
    /// `None` for a Rosette.
    pub fn annulus_rings(&self) -> Option<Half> {
        match self.kind {
            PolarKind::Annulus => Some(self.rings),
            PolarKind::Disc => self.rings.0.checked_sub(1).map(Half),
            PolarKind::Rosette { .. } => None,
        }
    }

    fn runs(&self) -> Vec<(u32, u32, u32)> {
        let q = self.sectors;
        let mut runs = Vec::new();
        match self.kind {
            PolarKind::Annulus => {}
            PolarKind::Disc => runs.push((0, 0, q)),
            PolarKind::Rosette { k } => {
                let len = q / k.max(1);
                for i in 0..k {
                    runs.push((0, i * len, len));
                }
            }
        }
        if self.has_outer_hub() {
            runs.push((self.cell_rings() - 1, 0, q));
        }
        runs
    }

    pub(crate) fn array(&self) -> CellArray<'_> {
        CellArray {
            cols: self.sectors,
            rows: self.cell_rings(),
            wrap_x: true,
            wrap_y: false,
            runs: self.runs(),
            masks: &self.masks,
            breaks: &self.breaks,
        }
    }

    /// True when `cell` lies inside the rings.
    pub fn contains(&self, cell: Cell) -> bool {
        cell.col < self.sectors && cell.row < self.cell_rings()
    }

    /// True when `cell` may be masked: inside, and not part of a merged ring
    /// (disc centre, rosette polygon, half-ring hub).
    pub fn can_mask(&self, cell: Cell) -> bool {
        self.contains(cell) && self.array().run_of(cell).is_none()
    }

    /// Checks parameters, Masks and Breaks.
    pub fn validate(&self) -> Result<(), Error> {
        if self.rings.0 == 0 {
            return Err(Error::EmptySource);
        }
        if self.sectors < 3 {
            return Err(Error::InvalidSource("a Polar source needs at least 3 sectors"));
        }
        if self.sectors > MAX_LATTICE || self.cell_rings() > MAX_LATTICE {
            return Err(Error::SizeLimit { what: "polar side", max: u64::from(MAX_LATTICE) });
        }
        match self.kind {
            PolarKind::Annulus => {}
            PolarKind::Disc | PolarKind::Rosette { .. } if !self.rings.is_integer() => {
                return Err(Error::InvalidSource("a Disc or Rosette needs a whole number of rings"));
            }
            PolarKind::Disc => {}
            PolarKind::Rosette { k } => {
                if k < 3 || !self.sectors.is_multiple_of(k) {
                    return Err(Error::InvalidSource("a Rosette needs k ≥ 3 corners dividing the sectors"));
                }
            }
        }
        for c in &self.masks {
            if !self.can_mask(*c) {
                return Err(Error::InvalidCell(*c));
            }
        }
        let a = self.array();
        for (p, b) in &self.breaks {
            if *b != Break::None {
                a.check_pivot(*p)?;
            }
        }
        Ok(())
    }

    /// Radius (abstract units: one ring is 2 units, like a doubled Grid cell) of
    /// the doubled ring coordinate `y`. An Annulus's hole is chosen so that the
    /// innermost ring's cells are square (arc length 2 at their centre), at least
    /// half a ring; a Disc's centre ring reaches out to where ring 1's cells are square.
    pub fn radius(&self, y: f64) -> f64 {
        let q = f64::from(self.sectors);
        match self.kind {
            PolarKind::Annulus => (q / PI - 1.0).max(1.0) + y,
            PolarKind::Disc | PolarKind::Rosette { .. } => {
                let r1 = (q / PI - 1.0).max(2.0);
                if y <= 2.0 { 0.5 * y * r1 } else { r1 + y - 2.0 }
            }
        }
    }

    /// Screen angle (radians, counter-clockwise on screen from +x) of the doubled
    /// sector coordinate `x`: sector `s` is centred at `2π(s + ½)/sectors`.
    pub fn angle(&self, x: f64) -> f64 {
        PI * x / f64::from(self.sectors)
    }

    /// The abstract position (+y down) of the doubled polar point `(x, y)`.
    pub fn point(&self, x: f64, y: f64) -> [f64; 2] {
        let (r, t) = (self.radius(y), self.angle(x));
        [r * libm::cos(t), -r * libm::sin(t)]
    }

    /// Outermost over innermost arc length of a full ring's cells (warn
    /// above 2, when a Width in cell units no longer fits every ring).
    pub fn ring_ratio(&self) -> f64 {
        let first = if matches!(self.kind, PolarKind::Annulus) { 0 } else { 1 };
        let last = if self.has_outer_hub() { self.cell_rings().saturating_sub(2) } else { self.cell_rings() - 1 };
        if last < first {
            return 1.0;
        }
        self.radius(f64::from(2 * last + 1)) / self.radius(f64::from(2 * first + 1)).max(1e-9)
    }
}

// ───────────────────────────── Lattices ─────────────────────────────

/// A coordinate axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Axis {
    /// Horizontal.
    X,
    /// Vertical.
    Y,
}

/// An identification of opposite borders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Wrap {
    /// One pair glued: the cylinder's `axis` stays open. `Axis::Y` glues the left
    /// and right borders (a horizontal band bent into a ring, e.g. a bangle);
    /// `Axis::X` glues top and bottom.
    Cylinder {
        /// The cylinder's axis.
        axis: Axis,
    },
    /// Both pairs glued.
    Torus,
}

impl Wrap {
    /// True when the left and right borders are glued (`x` wraps).
    pub const fn wraps_x(self) -> bool {
        matches!(self, Wrap::Torus | Wrap::Cylinder { axis: Axis::Y })
    }
    /// True when the top and bottom borders are glued (`y` wraps).
    pub const fn wraps_y(self) -> bool {
        matches!(self, Wrap::Torus | Wrap::Cylinder { axis: Axis::X })
    }
}

/// The lattice of a [`LatticeSource`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum LatticeKind {
    /// The square lattice of a Grid (a closed Grid; useful as a `Wrapped` base).
    Square,
    /// Triangular lattice: vertices on the lattice, six edges each; the medial is
    /// the kagome (triaxial) weave.
    Tri,
    /// Honeycomb lattice: three edges per vertex, a hexagon per lattice point.
    Hex,
    /// A Grid drawn at 45° (Jo Edkins' tilted knots): the same Scaffold as a closed
    /// Grid; only the embedding differs.
    Tilted,
    /// `base` with opposite borders identified. Supported base: `Square`.
    Wrapped {
        /// The lattice that is wrapped.
        base: Box<LatticeKind>,
        /// Which borders are glued.
        wrap: Wrap,
    },
}

/// The region of a lattice that is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LatticeExtent {
    /// `cols × rows` cells (Square, Tilted, Wrapped).
    Rect {
        /// Columns.
        cols: u32,
        /// Rows.
        rows: u32,
    },
    /// An equilateral triangle with `side` lattice points per side (Tri, Hex):
    /// points `(i, j)` with `i, j ≥ 0`, `i + j < side`.
    Triangle {
        /// Points per side, ≥ 1.
        side: u32,
    },
    /// A parallelogram of `a × b` lattice points `0 ≤ i < a`, `0 ≤ j < b` (Tri, Hex).
    Parallelogram {
        /// Points along `(1, 0)`.
        a: u32,
        /// Points along `(0, 1)`.
        b: u32,
    },
    /// A hexagon of lattice points within hex distance `radius` of `(radius, radius)`
    /// (Tri, Hex; radius 0 is one point — for Hex, one hexagon).
    Hexagon {
        /// Radius.
        radius: u32,
    },
}

/// A triangular, hexagonal, tilted or wrapped lattice Source.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LatticeSource {
    /// The lattice.
    pub lattice: LatticeKind,
    /// The region built.
    pub extent: LatticeExtent,
    /// Breaks by Pivot (see the module docs for the coordinates and orientations).
    pub breaks: BTreeMap<Pivot, Break>,
    /// Cells switched off (Grid cells; Tri points; Hex hexagons).
    pub masks: BTreeSet<Cell>,
}

/// What a lattice Source is, resolved from kind and extent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// Square lattice `cols × rows`, drawn tilted or not.
    Square { cols: u32, rows: u32, tilted: bool },
    /// Square lattice with a wrap.
    Wrapped { cols: u32, rows: u32, wrap: Wrap },
    /// Triangular lattice.
    Tri(LatticeExtent),
    /// Honeycomb.
    Hex(LatticeExtent),
}

impl LatticeSource {
    /// An unbroken lattice.
    pub fn new(lattice: LatticeKind, extent: LatticeExtent) -> LatticeSource {
        LatticeSource { lattice, extent, breaks: BTreeMap::new(), masks: BTreeSet::new() }
    }

    /// A triangle of the triangular lattice with `side` points per side.
    pub fn triangle(side: u32) -> LatticeSource {
        LatticeSource::new(LatticeKind::Tri, LatticeExtent::Triangle { side })
    }

    /// A hexagonal honeycomb region of `radius`.
    pub fn hexagon(radius: u32) -> LatticeSource {
        LatticeSource::new(LatticeKind::Hex, LatticeExtent::Hexagon { radius })
    }

    /// A `cols × rows` Grid drawn at 45°.
    pub fn tilted(cols: u32, rows: u32) -> LatticeSource {
        LatticeSource::new(LatticeKind::Tilted, LatticeExtent::Rect { cols, rows })
    }

    /// A `cols × rows` square lattice with a wrap.
    pub fn wrapped(cols: u32, rows: u32, wrap: Wrap) -> LatticeSource {
        LatticeSource::new(
            LatticeKind::Wrapped { base: Box::new(LatticeKind::Square), wrap },
            LatticeExtent::Rect { cols, rows },
        )
    }

    /// True for a cylinder or torus wrap.
    pub fn is_wrapped(&self) -> bool {
        matches!(self.lattice, LatticeKind::Wrapped { .. })
    }

    /// The wrap, if any.
    pub fn wrap(&self) -> Option<Wrap> {
        match &self.lattice {
            LatticeKind::Wrapped { wrap, .. } => Some(*wrap),
            _ => None,
        }
    }

    /// True for the triangular and honeycomb lattices, whose Breaks are relative
    /// to the edge (`Horizontal` = along, `Vertical` = across).
    pub fn has_relative_breaks(&self) -> bool {
        matches!(self.lattice, LatticeKind::Tri | LatticeKind::Hex)
    }

    pub(crate) fn shape(&self) -> Result<Shape, Error> {
        let bad = Error::InvalidSource("this lattice does not support this extent");
        Ok(match (&self.lattice, self.extent) {
            (LatticeKind::Square, LatticeExtent::Rect { cols, rows }) => Shape::Square { cols, rows, tilted: false },
            (LatticeKind::Tilted, LatticeExtent::Rect { cols, rows }) => Shape::Square { cols, rows, tilted: true },
            (LatticeKind::Wrapped { base, wrap }, LatticeExtent::Rect { cols, rows }) => match **base {
                LatticeKind::Square => Shape::Wrapped { cols, rows, wrap: *wrap },
                _ => return Err(Error::Unsupported("wrapping a lattice other than Square")),
            },
            (LatticeKind::Tri, e @ (LatticeExtent::Triangle { .. } | LatticeExtent::Parallelogram { .. })) => {
                Shape::Tri(e)
            }
            (LatticeKind::Tri, e @ LatticeExtent::Hexagon { .. }) => Shape::Tri(e),
            (LatticeKind::Hex, e @ (LatticeExtent::Triangle { .. } | LatticeExtent::Parallelogram { .. })) => {
                Shape::Hex(e)
            }
            (LatticeKind::Hex, e @ LatticeExtent::Hexagon { .. }) => Shape::Hex(e),
            _ => return Err(bad),
        })
    }

    /// The equivalent closed Grid of a Square or Tilted lattice.
    pub(crate) fn as_grid(&self, cols: u32, rows: u32) -> GridSource {
        let mut g = GridSource::new(cols, rows);
        g.breaks = self.breaks.clone();
        g.masks = self.masks.clone();
        g
    }

    pub(crate) fn array(&self) -> Option<CellArray<'_>> {
        match self.shape().ok()? {
            Shape::Wrapped { cols, rows, wrap } => Some(CellArray {
                cols,
                rows,
                wrap_x: wrap.wraps_x(),
                wrap_y: wrap.wraps_y(),
                runs: Vec::new(),
                masks: &self.masks,
                breaks: &self.breaks,
            }),
            _ => None,
        }
    }

    /// True when `cell` lies inside the extent.
    pub fn contains(&self, cell: Cell) -> bool {
        match self.shape() {
            Ok(Shape::Square { cols, rows, .. } | Shape::Wrapped { cols, rows, .. }) => {
                cell.col < cols && cell.row < rows
            }
            Ok(Shape::Tri(e) | Shape::Hex(e)) => in_extent(e, cell.col as i64, cell.row as i64),
            Err(_) => false,
        }
    }

    /// Checks parameters, Masks and Breaks.
    pub fn validate(&self) -> Result<(), Error> {
        let shape = self.shape()?;
        match shape {
            Shape::Square { cols, rows, .. } | Shape::Wrapped { cols, rows, .. } => {
                if cols == 0 || rows == 0 {
                    return Err(Error::EmptySource);
                }
                if cols > MAX_LATTICE || rows > MAX_LATTICE {
                    return Err(Error::SizeLimit { what: "lattice side", max: u64::from(MAX_LATTICE) });
                }
            }
            Shape::Tri(e) | Shape::Hex(e) => {
                let side = match e {
                    LatticeExtent::Triangle { side } => side,
                    LatticeExtent::Parallelogram { a, b } if a == 0 || b == 0 => 0,
                    LatticeExtent::Parallelogram { a, b } => a.max(b),
                    LatticeExtent::Hexagon { radius } => radius.saturating_mul(2).saturating_add(1),
                    LatticeExtent::Rect { .. } => 0,
                };
                if side == 0 {
                    return Err(Error::EmptySource);
                }
                if side > MAX_LATTICE {
                    return Err(Error::SizeLimit { what: "lattice side", max: u64::from(MAX_LATTICE) });
                }
            }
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

    /// Checks that a Break may be stored at `p` (an edge of the unmasked extent;
    /// a seam Pivot of a wrap counts).
    pub fn check_pivot(&self, p: Pivot) -> Result<(), Error> {
        let ok = match self.shape()? {
            Shape::Square { cols, rows, .. } => self.as_grid(cols, rows).check_pivot(p).is_ok(),
            Shape::Wrapped { .. } => self.array().is_some_and(|a| a.check_pivot(p).is_ok()),
            Shape::Tri(e) => tri_edge(p).is_some_and(|(v, w)| in_extent_v(e, v) && in_extent_v(e, w)),
            Shape::Hex(e) => tri_edge(p).is_some_and(|(v, w)| in_extent_v(e, v) || in_extent_v(e, w)),
        };
        if ok { Ok(()) } else { Err(Error::InvalidPivot(p)) }
    }

    fn live_v(&self, e: LatticeExtent, v: (i64, i64)) -> bool {
        in_extent_v(e, v) && !self.masks.contains(&Cell::new(v.0 as u32, v.1 as u32))
    }

    /// True when `p` is editable: valid and next to at least one live cell.
    pub fn is_user_pivot(&self, p: Pivot) -> bool {
        match self.shape() {
            Ok(Shape::Square { cols, rows, .. }) => self.as_grid(cols, rows).is_user_pivot(p),
            Ok(Shape::Wrapped { .. }) => self.array().is_some_and(|a| a.is_user_pivot(p)),
            Ok(Shape::Tri(e) | Shape::Hex(e)) => {
                self.check_pivot(p).is_ok() && tri_edge(p).is_some_and(|(v, w)| self.live_v(e, v) || self.live_v(e, w))
            }
            Err(_) => false,
        }
    }

    /// True when a Scaffold edge exists at `p`, so a Break there changes the Knot.
    pub fn is_active_pivot(&self, p: Pivot) -> bool {
        match self.shape() {
            Ok(Shape::Square { cols, rows, .. }) => self.as_grid(cols, rows).is_active_pivot(p),
            Ok(Shape::Wrapped { .. }) => self.array().is_some_and(|a| a.is_active_pivot(p)),
            Ok(Shape::Tri(e)) => tri_edge(p).is_some_and(|(v, w)| self.live_v(e, v) && self.live_v(e, w)),
            Ok(Shape::Hex(e)) => {
                self.check_pivot(p).is_ok() && tri_edge(p).is_some_and(|(v, w)| self.live_v(e, v) || self.live_v(e, w))
            }
            Err(_) => false,
        }
    }

    /// Every Pivot that may carry a Break, Masks ignored, in `(y, x)` order.
    pub fn pivots(&self) -> Vec<Pivot> {
        match self.shape() {
            Ok(Shape::Square { cols, rows, .. }) => self.as_grid(cols, rows).interior_pivots().collect(),
            Ok(Shape::Wrapped { .. }) => self.array().map(|a| a.pivots()).unwrap_or_default(),
            Ok(Shape::Tri(e) | Shape::Hex(e)) => {
                let mut out: Vec<Pivot> = tri_points(e)
                    .flat_map(|v| FORWARD.iter().map(move |f| tri_pivot(v, *f)))
                    .filter(|p| self.check_pivot(*p).is_ok())
                    .collect();
                // Hex edges on the region's boundary come from outside points too.
                if matches!(self.lattice, LatticeKind::Hex) {
                    for v in tri_points(e) {
                        for f in FORWARD {
                            let u = (v.0 - f.0, v.1 - f.1);
                            let p = tri_pivot(u, f);
                            if self.check_pivot(p).is_ok() {
                                out.push(p);
                            }
                        }
                    }
                }
                out.sort();
                out.dedup();
                out
            }
            Err(_) => Vec::new(),
        }
    }
}

// ───────────────────────────── Cell arrays (Polar, Wrapped) ─────────────────────────────

/// A rectangular array of cells with optional wraps and merged runs: the shared
/// combinatorics of Polar and Wrapped Sources (one vertex per cell or merged run,
/// one edge per Pivot between two different vertices).
pub(crate) struct CellArray<'a> {
    pub cols: u32,
    pub rows: u32,
    pub wrap_x: bool,
    pub wrap_y: bool,
    /// Runs of cells merged into one vertex: `(row, first col, len)`; `len == cols`
    /// is a whole ring.
    pub runs: Vec<(u32, u32, u32)>,
    pub masks: &'a BTreeSet<Cell>,
    pub breaks: &'a BTreeMap<Pivot, Break>,
}

/// The four sides of a cell, counter-clockwise on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side4 {
    E,
    N,
    W,
    S,
}

impl CellArray<'_> {
    fn w(&self) -> i32 {
        2 * self.cols as i32
    }
    fn h(&self) -> i32 {
        2 * self.rows as i32
    }

    pub(crate) fn run_of(&self, c: Cell) -> Option<usize> {
        self.runs.iter().position(|&(r, a, len)| r == c.row && (c.col + self.cols - a) % self.cols < len)
    }

    fn live(&self, c: Cell) -> bool {
        c.col < self.cols && c.row < self.rows && !self.masks.contains(&c)
    }

    /// The two cells a Pivot joins (west/north first), with wraps.
    fn pivot_cells(&self, p: Pivot) -> Option<(Cell, Cell)> {
        let (w, h) = (self.w(), self.h());
        if !p.has_pivot_parity() || p.x < 0 || p.y < 0 || p.x > w || p.y > h {
            return None;
        }
        if p.joins_horizontal_neighbours() {
            if p.y >= h {
                return None;
            }
            let row = ((p.y - 1) / 2) as u32;
            if p.x == 0 {
                return self.wrap_x.then(|| (Cell::new(self.cols - 1, row), Cell::new(0, row)));
            }
            if p.x >= w {
                return None;
            }
            Some((Cell::new((p.x / 2 - 1) as u32, row), Cell::new((p.x / 2) as u32, row)))
        } else {
            if p.x >= w {
                return None;
            }
            let col = ((p.x - 1) / 2) as u32;
            if p.y == 0 {
                return self.wrap_y.then(|| (Cell::new(col, self.rows - 1), Cell::new(col, 0)));
            }
            if p.y >= h {
                return None;
            }
            Some((Cell::new(col, (p.y / 2 - 1) as u32), Cell::new(col, (p.y / 2) as u32)))
        }
    }

    fn contracted(&self, a: Cell, b: Cell) -> bool {
        let r = self.run_of(a);
        r.is_some() && r == self.run_of(b)
    }

    pub(crate) fn check_pivot(&self, p: Pivot) -> Result<(), Error> {
        match self.pivot_cells(p) {
            Some((a, b)) if !self.contracted(a, b) => Ok(()),
            _ => Err(Error::InvalidPivot(p)),
        }
    }

    pub(crate) fn is_user_pivot(&self, p: Pivot) -> bool {
        match self.pivot_cells(p) {
            Some((a, b)) => !self.contracted(a, b) && (self.live(a) || self.live(b)),
            None => false,
        }
    }

    pub(crate) fn is_active_pivot(&self, p: Pivot) -> bool {
        match self.pivot_cells(p) {
            Some((a, b)) => !self.contracted(a, b) && self.live(a) && self.live(b),
            None => false,
        }
    }

    pub(crate) fn pivots(&self) -> Vec<Pivot> {
        let (w, h) = (self.w(), self.h());
        let mut out = Vec::new();
        for y in 0..=h {
            for x in 0..=w {
                let p = Pivot::new(x, y);
                if self.check_pivot(p).is_ok() {
                    out.push(p);
                }
            }
        }
        out
    }

    /// The Pivot on `side` of `c`, as stored (seams at 0 unless `cut`).
    fn side_pivot(&self, c: Cell, side: Side4, cut: bool) -> (i32, i32) {
        let (x, y) = c.centre();
        let (mut px, mut py) = match side {
            Side4::E => (x + 1, y),
            Side4::N => (x, y - 1),
            Side4::W => (x - 1, y),
            Side4::S => (x, y + 1),
        };
        if !cut {
            if self.wrap_x && px == self.w() {
                px = 0;
            }
            if self.wrap_y && py == self.h() {
                py = 0;
            }
        }
        (px, py)
    }

    /// Builds the Scaffold. `pos` places a cell (or, for a run, its index);
    /// `state` maps a Break at a Pivot to an Edge state; `cut` opens wrap seams
    /// into stubs (unrolled drawing).
    pub(crate) fn build(
        &self,
        design: &Design,
        cell_pos: &dyn Fn(Cell) -> [f64; 2],
        run_pos: &dyn Fn(usize) -> [f64; 2],
        cut: bool,
    ) -> (Builder, EdgeLookup, Vec<u32>) {
        let (w, h) = (self.w(), self.h());
        let mut b = Builder::new();
        let cols = self.cols as usize;
        let mut cell_vertex = vec![NONE; cols * self.rows as usize];
        let mut run_vertex = vec![NONE; self.runs.len()];
        for row in 0..self.rows {
            for col in 0..self.cols {
                let c = Cell::new(col, row);
                if !self.live(c) {
                    continue;
                }
                let v = match self.run_of(c) {
                    Some(r) => {
                        if run_vertex[r] == NONE {
                            let (rr, a, _) = self.runs[r];
                            run_vertex[r] = b.vertex(Origin::Hub(Cell::new(a, rr)), run_pos(r));
                        }
                        run_vertex[r]
                    }
                    None => b.vertex(Origin::Cell(c), cell_pos(c)),
                };
                cell_vertex[row as usize * cols + col as usize] = v;
            }
        }
        let vid = |c: Cell| cell_vertex[c.row as usize * cols + c.col as usize];
        let mut idx = vec![NONE; ((w + 1) * (h + 1)) as usize];
        let mut stubs = Vec::new();
        let at = |x: i32, y: i32| (y * (w + 1) + x) as usize;
        for y in 0..=h {
            for x in 0..=w {
                let p = Pivot::new(x, y);
                let Some((ca, cb)) = self.pivot_cells(p) else { continue };
                if self.contracted(ca, cb) || !self.live(ca) || !self.live(cb) {
                    continue;
                }
                let flip = design.flips.contains(&EdgeRef::Pivot(p));
                let state = match break_state(p, self.breaks.get(&p).copied().unwrap_or_default()) {
                    EdgeState::Cross if flip => EdgeState::Flip,
                    s => s,
                };
                let seam = (p.joins_horizontal_neighbours() && x == 0) || (!p.joins_horizontal_neighbours() && y == 0);
                if seam && cut {
                    if state == EdgeState::WallAcross {
                        continue;
                    }
                    // The copy at the far side, from the last cell; the seam Pivot itself from cell 0.
                    let (copy, d_far, d_near) =
                        if x == 0 { (Pivot::new(w, y), (1, 0), (-1, 0)) } else { (Pivot::new(x, h), (0, 1), (0, -1)) };
                    let s_far =
                        b.vertex(Origin::Stub(copy), [f64::from(copy.x + d_far.0), f64::from(copy.y + d_far.1)]);
                    let e_far = b.edge(vid(ca), s_far, state, Origin::Pivot(copy), true);
                    idx[at(copy.x, copy.y)] = e_far;
                    stubs.push((s_far, e_far));
                    let s_near = b.vertex(Origin::Stub(p), [f64::from(x + d_near.0), f64::from(y + d_near.1)]);
                    let e_near = b.edge(vid(cb), s_near, state, Origin::Pivot(p), true);
                    idx[at(x, y)] = e_near;
                    stubs.push((s_near, e_near));
                    continue;
                }
                idx[at(x, y)] = b.edge(vid(ca), vid(cb), state, Origin::Pivot(p), false);
            }
        }
        // Rotations.
        let dart_of = |b: &Builder, c: Cell, side: Side4| -> Option<u32> {
            let (px, py) = self.side_pivot(c, side, cut);
            if px < 0 || py < 0 || px > w || py > h {
                return None;
            }
            let e = idx[at(px, py)];
            if e == NONE {
                return None;
            }
            let own_a = b.edges[e as usize].stub || matches!(side, Side4::E | Side4::S);
            Some(if own_a { 2 * e } else { 2 * e + 1 })
        };
        for row in 0..self.rows {
            for col in 0..self.cols {
                let c = Cell::new(col, row);
                if !self.live(c) || self.run_of(c).is_some() {
                    continue;
                }
                let ds: Vec<u32> =
                    [Side4::E, Side4::N, Side4::W, Side4::S].iter().filter_map(|s| dart_of(&b, c, *s)).collect();
                b.rotation(vid(c), &ds);
            }
        }
        for (r, &(row, a, len)) in self.runs.iter().enumerate() {
            if run_vertex[r] == NONE {
                continue;
            }
            let full = len == self.cols;
            let cell = |k: u32| Cell::new((a + k) % self.cols, row);
            let mut ds = Vec::new();
            if !full {
                ds.extend(dart_of(&b, cell(len - 1), Side4::E));
            }
            for k in (0..len).rev() {
                ds.extend(dart_of(&b, cell(k), Side4::N));
            }
            if !full {
                ds.extend(dart_of(&b, cell(0), Side4::W));
            }
            for k in 0..len {
                ds.extend(dart_of(&b, cell(k), Side4::S));
            }
            b.rotation(run_vertex[r], &ds);
        }
        for (s, e) in stubs {
            b.rotation(s, &[2 * e + 1]);
        }
        (b, EdgeLookup::Grid { w, h, idx }, run_vertex)
    }

    /// The dart whose face is the one beyond `side` of the first live singleton
    /// cell on that border (`N`: row 0; `W`: column 0).
    fn border_dart(&self, b: &Builder, cell_vertex: impl Fn(Cell) -> u32, side: Side4) -> Option<u32> {
        let cells: Vec<Cell> = match side {
            Side4::N => (0..self.cols).map(|c| Cell::new(c, 0)).collect(),
            _ => (0..self.rows).map(|r| Cell::new(0, r)).collect(),
        };
        let c = cells.into_iter().find(|c| self.live(*c) && self.run_of(*c).is_none())?;
        let v = cell_vertex(c);
        let first = b.vertices[v as usize].first;
        if first == NONE {
            return None;
        }
        // The corner facing `side` lies after the last present dart that precedes it
        // in the cyclic order E, N, W, S.
        let before: [Side4; 3] = match side {
            Side4::N => [Side4::E, Side4::S, Side4::W],
            _ => [Side4::N, Side4::E, Side4::S],
        };
        for s in before {
            let (px, py) = self.side_pivot(c, s, false);
            let ok = px >= 0 && py >= 0 && px <= self.w() && py <= self.h();
            if !ok {
                continue;
            }
            // Find the dart of v on that side by scanning its rotation.
            let mut d = first;
            for _ in 0..b.vertices[v as usize].degree {
                let e = d / 2;
                if let Origin::Pivot(q) = b.edges[e as usize].origin
                    && (q.x, q.y) == (px, py)
                {
                    return Some(d);
                }
                d = b.darts[d as usize].ccw;
            }
        }
        None
    }
}

// ───────────────────────────── Triangular lattice helpers ─────────────────────────────

/// The three forward directions of the triangular lattice; an edge `v → v + f`
/// leaves its A end at `v`.
const FORWARD: [(i64, i64); 3] = [(1, 0), (0, 1), (1, -1)];

fn tri_pivot(v: (i64, i64), f: (i64, i64)) -> Pivot {
    Pivot::new((2 * v.0 + f.0) as i32, (2 * v.1 + f.1) as i32)
}

/// The edge `(v, v + f)` whose midpoint is the doubled axial point `p`.
fn tri_edge(p: Pivot) -> Option<((i64, i64), (i64, i64))> {
    let (x, y) = (i64::from(p.x), i64::from(p.y));
    let f = match (x.rem_euclid(2), y.rem_euclid(2)) {
        (1, 0) => (1, 0),
        (0, 1) => (0, 1),
        (1, 1) => (1, -1),
        _ => return None,
    };
    let v = ((x - f.0) / 2, (y - f.1) / 2);
    Some((v, (v.0 + f.0, v.1 + f.1)))
}

fn in_extent(e: LatticeExtent, i: i64, j: i64) -> bool {
    match e {
        LatticeExtent::Triangle { side } => i >= 0 && j >= 0 && i + j < i64::from(side),
        LatticeExtent::Parallelogram { a, b } => (0..i64::from(a)).contains(&i) && (0..i64::from(b)).contains(&j),
        LatticeExtent::Hexagon { radius } => {
            let r = i64::from(radius);
            let (di, dj) = (i - r, j - r);
            di.abs().max(dj.abs()).max((di + dj).abs()) <= r
        }
        LatticeExtent::Rect { .. } => false,
    }
}

fn in_extent_v(e: LatticeExtent, v: (i64, i64)) -> bool {
    in_extent(e, v.0, v.1)
}

/// Every point of an extent, in `(j, i)` order.
fn tri_points(e: LatticeExtent) -> impl Iterator<Item = (i64, i64)> {
    let n = match e {
        LatticeExtent::Triangle { side } => i64::from(side),
        LatticeExtent::Parallelogram { a, b } => i64::from(a.max(b)),
        LatticeExtent::Hexagon { radius } => 2 * i64::from(radius) + 1,
        LatticeExtent::Rect { .. } => 0,
    };
    (0..n).flat_map(move |j| (0..n).map(move |i| (i, j))).filter(move |v| in_extent_v(e, *v))
}

/// Abstract position (edge length 2, +y down) of an axial point.
fn tri_pos(v: (i64, i64), top: i64) -> [f64; 2] {
    [(2 * v.0 + v.1) as f64, SQRT3 * (top - v.1) as f64]
}

fn top_of(e: LatticeExtent) -> i64 {
    tri_points(e).map(|v| v.1).max().unwrap_or(0)
}

/// Edge state of a Break on a Tri/Hex edge (relative orientation).
pub(crate) fn relative_state(b: Break) -> EdgeState {
    match b {
        Break::None => EdgeState::Cross,
        Break::Horizontal => EdgeState::WallAlong,
        Break::Vertical => EdgeState::WallAcross,
    }
}

fn with_flip(design: &Design, p: Pivot, s: EdgeState) -> EdgeState {
    match s {
        EdgeState::Cross if design.flips.contains(&EdgeRef::Pivot(p)) => EdgeState::Flip,
        s => s,
    }
}

fn tri_builder(l: &LatticeSource, e: LatticeExtent, design: &Design) -> (Builder, EdgeLookup) {
    let top = top_of(e);
    let mut b = Builder::new();
    let mut vertex: BTreeMap<(i64, i64), u32> = BTreeMap::new();
    for v in tri_points(e) {
        if l.live_v(e, v) {
            vertex.insert(v, b.vertex(Origin::Cell(Cell::new(v.0 as u32, v.1 as u32)), tri_pos(v, top)));
        }
    }
    let mut edges: Vec<(Pivot, u32, u32)> = Vec::new();
    for (v, &a) in &vertex {
        for f in FORWARD {
            if let Some(&bb) = vertex.get(&(v.0 + f.0, v.1 + f.1)) {
                edges.push((tri_pivot(*v, f), a, bb));
            }
        }
    }
    edges.sort_by_key(|t| t.0);
    let mut lookup = BTreeMap::new();
    let mut around = Vec::new();
    for (p, a, bb) in edges {
        let state = with_flip(design, p, relative_state(l.breaks.get(&p).copied().unwrap_or_default()));
        let k = b.edge(a, bb, state, Origin::Pivot(p), false);
        lookup.insert(EdgeRef::Pivot(p), k);
        let (pa, pb) = (b.vertices[a as usize].pos, b.vertices[bb as usize].pos);
        around.push((a, screen_angle(pa, pb), 2 * k));
        around.push((bb, screen_angle(pb, pa), 2 * k + 1));
    }
    rotations_by_angle(&mut b, around);
    (b, EdgeLookup::Map(lookup))
}

fn hex_builder(l: &LatticeSource, e: LatticeExtent, design: &Design) -> (Builder, EdgeLookup) {
    let top = top_of(e);
    // Honeycomb edges: one per triangular-lattice edge next to a live hexagon,
    // joining the up and down triangles on either side of it.
    let mut edges: BTreeMap<Pivot, ((i64, i64), (i64, i64))> = BTreeMap::new();
    for v in tri_points(e) {
        if !l.live_v(e, v) {
            continue;
        }
        for f in FORWARD {
            for u in [v, (v.0 - f.0, v.1 - f.1)] {
                let (i, j) = u;
                let (up, down) = match f {
                    (1, 0) => ((i, j), (i, j - 1)),
                    (0, 1) => ((i, j), (i - 1, j)),
                    _ => ((i, j - 1), (i, j - 1)),
                };
                edges.insert(tri_pivot(u, f), (up, down));
            }
        }
    }
    let centre = |t: (i64, i64), up: bool| -> [f64; 2] {
        let corners =
            if up { [t, (t.0 + 1, t.1), (t.0, t.1 + 1)] } else { [(t.0 + 1, t.1), (t.0, t.1 + 1), (t.0 + 1, t.1 + 1)] };
        let ps = corners.map(|c| tri_pos(c, top));
        // Scaled by √3 so that a honeycomb edge (2/√3 between centroids) is 2 units: one cell.
        [SQRT3 * (ps[0][0] + ps[1][0] + ps[2][0]) / 3.0, SQRT3 * (ps[0][1] + ps[1][1] + ps[2][1]) / 3.0]
    };
    let mut b = Builder::new();
    let mut vertex: BTreeMap<(bool, i64, i64), u32> = BTreeMap::new();
    let key = |t: (i64, i64), up: bool| (up, t.1, t.0);
    let mut tris: BTreeSet<(i64, i64, bool)> = BTreeSet::new();
    for (up, down) in edges.values() {
        tris.insert((up.1, up.0, true));
        tris.insert((down.1, down.0, false));
    }
    for (j, i, up) in tris {
        let o = if up { 1 } else { 2 };
        let origin = Origin::Triangle { x: (3 * i + o) as i32, y: (3 * j + o) as i32 };
        vertex.insert(key((i, j), up), b.vertex(origin, centre((i, j), up)));
    }
    let mut lookup = BTreeMap::new();
    let mut around = Vec::new();
    for (p, (up, down)) in edges {
        let (a, bb) = (vertex[&key(up, true)], vertex[&key(down, false)]);
        let state = with_flip(design, p, relative_state(l.breaks.get(&p).copied().unwrap_or_default()));
        let k = b.edge(a, bb, state, Origin::Pivot(p), false);
        lookup.insert(EdgeRef::Pivot(p), k);
        let (pa, pb) = (b.vertices[a as usize].pos, b.vertices[bb as usize].pos);
        around.push((a, screen_angle(pa, pb), 2 * k));
        around.push((bb, screen_angle(pb, pa), 2 * k + 1));
    }
    rotations_by_angle(&mut b, around);
    (b, EdgeLookup::Map(lookup))
}

// ───────────────────────────── Builders ─────────────────────────────

pub(crate) fn polar_builder(p: &PolarSource, design: &Design) -> Result<(Builder, EdgeLookup), Error> {
    p.validate()?;
    let arr = p.array();
    let runs = arr.runs.clone();
    let cell_pos = |c: Cell| p.point(f64::from(2 * c.col + 1), f64::from(2 * c.row + 1));
    let run_pos = |r: usize| {
        let (row, a, len) = runs[r];
        if len == p.sectors { [0.0, 0.0] } else { p.point(f64::from(2 * a + len), f64::from(2 * row + 1)) }
    };
    let (mut b, lookup, run_vertex) = arr.build(design, &cell_pos, &run_pos, false);
    if p.has_outer_hub() {
        b.outer = OuterRule::Vertex(*run_vertex.last().unwrap_or(&NONE));
    }
    Ok((b, lookup))
}

pub(crate) fn lattice_builder(l: &LatticeSource, design: &Design, cut: bool) -> Result<(Builder, EdgeLookup), Error> {
    l.validate()?;
    Ok(match l.shape()? {
        Shape::Square { cols, rows, tilted } => {
            let (mut b, lookup) = grid_builder(&l.as_grid(cols, rows), design)?;
            if tilted {
                // Rotate the abstract positions by 45° (counter-clockwise on screen)
                // about the panel centre: an isometry, so face areas are unchanged.
                let (cx, cy) = (f64::from(cols), f64::from(rows));
                let s = core::f64::consts::FRAC_1_SQRT_2;
                for v in &mut b.vertices {
                    let (dx, dy) = (v.pos[0] - cx, v.pos[1] - cy);
                    v.pos = [cx + s * (dx + dy), cy + s * (dy - dx)];
                }
            }
            (b, lookup)
        }
        Shape::Wrapped { wrap, .. } => {
            let arr = l.array().ok_or(Error::Unsupported("wrap"))?;
            let cell_pos = |c: Cell| {
                let (x, y) = c.centre();
                [f64::from(x), f64::from(y)]
            };
            let (mut b, lookup, _) = arr.build(design, &cell_pos, &|_| [0.0, 0.0], cut);
            if !cut {
                b.genus = u32::from(wrap == Wrap::Torus);
                b.outer = match wrap {
                    Wrap::Torus => OuterRule::None,
                    Wrap::Cylinder { axis } => {
                        let side = if axis == Axis::Y { Side4::N } else { Side4::W };
                        let cols = arr.cols as usize;
                        // Singleton cells are created in row-major order, one vertex each.
                        let mut ids = vec![NONE; cols * arr.rows as usize];
                        let mut n = 0;
                        for row in 0..arr.rows {
                            for col in 0..arr.cols {
                                if arr.live(Cell::new(col, row)) {
                                    ids[row as usize * cols + col as usize] = n;
                                    n += 1;
                                }
                            }
                        }
                        match arr.border_dart(&b, |c| ids[c.row as usize * cols + c.col as usize], side) {
                            Some(d) => OuterRule::Face(d),
                            None => OuterRule::MinArea,
                        }
                    }
                };
            }
            (b, lookup)
        }
        Shape::Tri(e) => tri_builder(l, e, design),
        Shape::Hex(e) => hex_builder(l, e, design),
    })
}

// ───────────────────────────── Unrolled drawing ─────────────────────────────

/// A wrapped Knot cut open along its seams for drawing (see
/// [`Scaffold::build_unrolled`]): the cut Knot plus the map back to the wrapped one.
#[derive(Clone, Debug)]
pub struct Unrolled {
    /// The Knot of the cut-open Scaffold: Strands that cross a seam are open there.
    pub knot: Knot,
    /// For each Strand of `knot`, the wrapped Knot's Strand it is a piece of.
    pub strand_of: Vec<StrandId>,
    /// For each Crossing of `knot`, the wrapped Knot's Crossing (a seam Crossing is
    /// drawn twice, once on each side of the strip).
    pub crossing_of: Vec<CrossingId>,
}

impl Knot {
    /// The unrolled drawing of a cylinder- or torus-wrapped Knot (`self` must be the
    /// Knot of `design`); `Ok(None)` for every other Source.
    pub fn unrolled(&self, design: &Design) -> Result<Option<Unrolled>, Error> {
        let Source::Lattice(l) = &design.source else { return Ok(None) };
        let Ok(Shape::Wrapped { cols, rows, wrap }) = l.shape() else { return Ok(None) };
        let (w, h) = (2 * cols as i32, 2 * rows as i32);
        let usc = Arc::new(Scaffold::build_unrolled(design)?);
        let uk = Knot::from_scaffold(usc.clone());
        let sc = self.scaffold();
        // A stub edge stands for its seam edge; the stub at the seam Pivot itself
        // leaves cell 0, which is the seam edge's B end.
        let map_edge = |e: EdgeKey| -> Option<(EdgeKey, bool)> {
            let EdgeRef::Pivot(p) = usc.edge_ref(e) else { return None };
            let (q, flip) = if !usc.is_stub(e) {
                (p, false)
            } else if p.joins_horizontal_neighbours() && wrap.wraps_x() {
                if p.x == w { (Pivot::new(0, p.y), false) } else { (p, true) }
            } else if !p.joins_horizontal_neighbours() && wrap.wraps_y() {
                if p.y == h { (Pivot::new(p.x, 0), false) } else { (p, true) }
            } else {
                (p, false)
            };
            Some((sc.edge_at(EdgeRef::Pivot(q))?, flip))
        };
        let mut crossing_of = Vec::with_capacity(uk.crossings().len());
        for c in uk.crossings() {
            let (e, _) = map_edge(c.edge).ok_or(Error::Unsupported("unrolled crossing without a wrapped edge"))?;
            crossing_of.push(self.crossing_at(e).ok_or(Error::Unsupported("unrolled crossing is no crossing"))?);
        }
        let mut strand_of = Vec::with_capacity(uk.strands().len());
        for s in uk.strands() {
            let mut found = None;
            if let Some(v) = s.around {
                let o = usc.vertex_origin(v);
                found =
                    self.strands().iter().find(|t| t.around.is_some_and(|tv| sc.vertex_origin(tv) == o)).map(|t| t.id);
            }
            for hp in &s.route {
                if found.is_some() {
                    break;
                }
                if matches!(usc.vertex_origin(usc.dart_vertex(hp.dart)), Origin::Stub(_)) {
                    continue;
                }
                let Some((e, flip)) = map_edge(hp.dart.edge()) else { continue };
                let end = match (hp.dart.end(), flip) {
                    (EdgeEnd::A, false) | (EdgeEnd::B, true) => EdgeEnd::A,
                    _ => EdgeEnd::B,
                };
                let corner = sc.corner_of(HalfPass { dart: e.dart(end), hand: hp.hand });
                found = self.strand_at_corner(corner).map(|(t, _)| t);
            }
            strand_of.push(found.ok_or(Error::Unsupported("unrolled strand without a wrapped strand"))?);
        }
        Ok(Some(Unrolled { knot: uk, strand_of, crossing_of }))
    }
}
