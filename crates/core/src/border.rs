//! Borders: a Grid strip — the **Unit** — repeated
//! along a path, with **Corner units** at sharp path corners and its ends turned
//! back, terminated, or joined to themselves on a closed path.
//!
//! **Units.** Path coordinates are in cells (one Border unit = one cell; +y down).
//! A Unit is a [`GridSource`] whose `cols` is its repeat length and whose `rows`
//! is the Border's width `n` in cells (its own Breaks and Masks; its `border` is
//! ignored: west and east are ports, north and south are closed).
//!
//! **The strip.** The Scaffold is the Units and Corner units laid end to end in
//! one *strip* of `n` rows: block `b` occupies strip columns `x0 .. x0 + cols`, a
//! cell `(u, v)` of the block is the strip [`Cell`] `(x0 + u, v)` and its edges are
//! addressed by strip [`Pivot`]s (local Pivot + `(2·x0, 0)`), so Flips and
//! Terminations work exactly as on a Grid. Strip row 0 is on the **left** of the
//! direction of travel. Consecutive blocks are joined by one edge in state Cross
//! per row, addressed at the in-face Pivot
//! `(2·x0, 2r + 1)` of the later block; a closed path's closing joint is at
//! `(0, 2r + 1)`. An open path's ends either turn back (no edge) or carry stubs at
//! `(0, 2r + 1)` and `(2·W, 2r + 1)` (`W` = strip columns) ending in the given
//! [`TerminationKind`].
//!
//! **Corners.** A path vertex whose turning angle is at least [`CORNER_TURN_DEG`]
//! is a corner (every vertex of a [`BorderPath::Rectangle`]) unless the
//! [`CornerStyle`] is [`CornerStyle::Bend`]. A Corner unit is an `n × n` block
//! whose in-face is its west side and whose out-face is its south side (a right,
//! clockwise turn) or its north side (a left turn; its Breaks are mirrored top to
//! bottom). It is drawn on the quadrilateral between the two runs' end
//! cross-sections and the outer mitre point, so the band keeps its width.
//!
//! **Geometry** lives here because the Scaffold's faces need planar positions:
//! vertex positions are the strip mapped along the path ([`BorderLayout::point`]),
//! in doubled units like a Grid's (two per cell), which `knotwork-geom` scales by
//! `cell_mm / 2`. Runs between corners are mapped by arc length onto the band's
//! mitred offset polygon (a straight run is a translation per repeat, a bend keeps
//! the joins continuous); Units are stretched along the path by the fit.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::f64::consts::PI;

use crate::design::{Cell, GridSource, Pivot, TerminationKind};
use crate::fit::{FitCandidate, FitPolicy, fit_border};
use crate::scaffold::{Builder, EdgeLookup, NONE, Origin, break_state};
use crate::{Break, Design, EdgeRef, EdgeState, Error};

/// The smallest turning angle (degrees) at which a path vertex becomes a corner.
pub const CORNER_TURN_DEG: f64 = 75.0;

/// The largest number of cells a Border strip may have.
pub const MAX_BORDER_CELLS: u64 = 4_000_000;

/// The geometric path of a Border, in cells (+y down). The path is the band's
/// **centre line**.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BorderPath {
    /// A straight band from `(0, 0)` along +x.
    Straight {
        /// Length in cells.
        length_units: f64,
    },
    /// A closed rectangle `w × h` (centre line), from its top-left corner
    /// clockwise on screen; all four vertices are corners.
    Rectangle {
        /// Width in cells.
        w: f64,
        /// Height in cells.
        h: f64,
    },
    /// An open polyline.
    Polyline(Vec<[f64; 2]>),
    /// A closed polygon (e.g. an imported outline); the last point joins the first.
    Closed(Vec<[f64; 2]>),
}

impl BorderPath {
    /// The path's vertices and whether it is closed (consecutive duplicates and a
    /// repeated closing point removed).
    pub fn points(&self) -> (Vec<[f64; 2]>, bool) {
        let (raw, closed) = match self {
            BorderPath::Straight { length_units } => (vec![[0.0, 0.0], [*length_units, 0.0]], false),
            BorderPath::Rectangle { w, h } => (vec![[0.0, 0.0], [*w, 0.0], [*w, *h], [0.0, *h]], true),
            BorderPath::Polyline(p) => (p.clone(), false),
            BorderPath::Closed(p) => (p.clone(), true),
        };
        let mut pts: Vec<[f64; 2]> = Vec::with_capacity(raw.len());
        for p in raw {
            if pts.last().is_none_or(|q| dist(*q, p) > 1e-9) {
                pts.push(p);
            }
        }
        if closed && pts.len() > 1 && dist(pts[0], pts[pts.len() - 1]) <= 1e-9 {
            pts.pop();
        }
        (pts, closed)
    }

    /// True for closed paths.
    pub fn is_closed(&self) -> bool {
        matches!(self, BorderPath::Rectangle { .. } | BorderPath::Closed(_))
    }

    /// Length of the centre line in cells.
    pub fn length(&self) -> f64 {
        let (p, closed) = self.points();
        let n = p.len();
        let m = if closed { n } else { n.saturating_sub(1) };
        (0..m).map(|i| dist(p[i], p[(i + 1) % n])).sum()
    }

    /// The path's kind as used in Documents: `"straight"`, `"rectangle"`, `"polyline"`, `"closed"`.
    pub fn kind_name(&self) -> &'static str {
        match self {
            BorderPath::Straight { .. } => "straight",
            BorderPath::Rectangle { .. } => "rectangle",
            BorderPath::Polyline(_) => "polyline",
            BorderPath::Closed(_) => "closed",
        }
    }
}

/// A Unit or Corner unit: an inline Grid, or a Grid Capsule of the Design's
/// [`Design::capsule_library`] by id (its Breaks and Masks are used; its ports
/// are implied by the strip).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnitRef {
    /// An inline Grid (`rows` = Border width).
    Grid(GridSource),
    /// A Capsule id; the Capsule's Design must be a Grid.
    Capsule(String),
}

impl UnitRef {
    /// The Grid this Unit stands for.
    pub fn resolve<'a>(&'a self, design: &'a Design) -> Result<&'a GridSource, Error> {
        match self {
            UnitRef::Grid(g) => Ok(g),
            UnitRef::Capsule(id) => {
                let c = design.capsule(id).ok_or_else(|| Error::UnknownCapsule(id.clone()))?;
                c.design.as_grid().ok_or(Error::Unsupported("a Border Unit Capsule must be a Grid"))
            }
        }
    }
}

/// How a Border turns a corner.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CornerStyle {
    /// No Corner units: the band bends through every vertex (mitred).
    Bend,
    /// Fisher & Mellor's constant-width frame: an unbroken `n × n` plait square,
    /// where the corner behaves like an edge bounce. A closed rectangle of these
    /// is the masked Grid frame of F&M Theorem 3 (`2·gcd(|p − q|, n)` Strands).
    #[default]
    Plait,
    /// The plait square with Wall-across Breaks on the east side of each cell on
    /// its diagonal (from the inner to the outer corner, the last excepted): the
    /// strands fold along the mitre line instead of running round the corner.
    Mitre,
    /// A dedicated `n × n` Corner unit (drawn for a right turn: in-face west,
    /// out-face south).
    Unit(UnitRef),
}

/// A Border Source.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BorderSource {
    /// The path (centre line, in cells).
    pub path: BorderPath,
    /// The repeating Unit (`rows` = Border width in cells).
    pub unit: UnitRef,
    /// How corners are turned.
    pub corner: CornerStyle,
    /// How the Units are fitted to the path.
    pub fit: FitPolicy,
    /// An explicit repeat count; `None` takes the best [`fit_border`] candidate.
    pub repeats: Option<u32>,
    /// What ends an open path's start and end: `None` turns the strands back,
    /// `Some(kind)` lets them run off into Terminations of that kind (Point,
    /// Loop or Zoomorph; Merge is not allowed). Ignored on closed paths.
    pub terminations: (Option<TerminationKind>, Option<TerminationKind>),
}

impl BorderSource {
    /// A Border of `unit` along `path` with Plait corners, the default fit and
    /// turned-back ends.
    pub fn new(path: BorderPath, unit: GridSource) -> BorderSource {
        BorderSource {
            path,
            unit: UnitRef::Grid(unit),
            corner: CornerStyle::Plait,
            fit: FitPolicy::default(),
            repeats: None,
            terminations: (None, None),
        }
    }

    /// A straight Border of `repeats` Units exactly.
    pub fn straight(unit: GridSource, repeats: u32) -> BorderSource {
        let len = f64::from(repeats) * f64::from(unit.cols);
        BorderSource { repeats: Some(repeats), ..BorderSource::new(BorderPath::Straight { length_units: len }, unit) }
    }

    /// The fit candidates for this Border (model units): the path's
    /// runs against the Unit's length, with the corners' share of the path.
    pub fn fit_candidates(&self, design: &Design) -> Result<Vec<FitCandidate>, Error> {
        let unit = self.unit.resolve(design)?;
        let geo = PathGeometry::new(self, unit)?;
        Ok(geo.candidates(self, unit))
    }

    /// The path's corners that carry Corner units (empty for [`CornerStyle::Bend`]),
    /// with the path length each takes; independent of the repeat count.
    pub fn corners(&self, design: &Design) -> Result<Vec<BorderCorner>, Error> {
        let unit = self.unit.resolve(design)?;
        Ok(PathGeometry::new(self, unit)?.corners)
    }

    /// Resolves repeats, runs, corners and blocks.
    pub fn layout(&self, design: &Design) -> Result<BorderLayout, Error> {
        let unit = self.unit.resolve(design)?;
        validate_unit(unit)?;
        let n = unit.cell_rows();
        let corner_grid = match &self.corner {
            CornerStyle::Unit(u) => {
                let g = u.resolve(design)?;
                validate_unit(g)?;
                if g.cols != n || g.cell_rows() != n {
                    return Err(Error::InvalidSource("a Corner unit must be n × n cells (n = the Border width)"));
                }
                Some(g.clone())
            }
            _ => None,
        };
        if let (Some(TerminationKind::Merge { .. }), _) | (_, Some(TerminationKind::Merge { .. })) = &self.terminations
        {
            return Err(Error::InvalidSource("a Border end cannot be a Merge Termination"));
        }
        let geo = PathGeometry::new(self, unit)?;
        let repeats = match self.repeats {
            Some(0) => return Err(Error::InvalidSource("a Border needs at least one repeat")),
            Some(r) => (r, None),
            None => {
                let c = geo.candidates(self, unit);
                let best = c.first().copied().ok_or(Error::InvalidSource("no repeat count fits the Border path"))?;
                (best.repeats, Some(best))
            }
        };
        let runs = geo.distribute(self, unit, repeats.0)?;
        let repeats = (runs.iter().map(|r| r.repeats).sum::<u32>(), repeats.1);
        let total_cells = u64::from(repeats.0) * u64::from(unit.cols) * u64::from(n)
            + geo.corners.len() as u64 * u64::from(n) * u64::from(n);
        if total_cells > MAX_BORDER_CELLS {
            return Err(Error::SizeLimit { what: "border cells", max: MAX_BORDER_CELLS });
        }
        // Blocks in strip order.
        let mut blocks = Vec::new();
        let mut x0 = 0u32;
        let m = geo.corners.len();
        let push_run = |blocks: &mut Vec<BorderBlock>, x0: &mut u32, k: usize, runs: &[BorderRun]| {
            for i in 0..runs[k].repeats {
                blocks.push(BorderBlock { kind: BlockKind::Unit { run: k, index: i }, x0: *x0, cols: unit.cols });
                *x0 += unit.cols;
            }
        };
        for k in 0..runs.len() {
            push_run(&mut blocks, &mut x0, k, &runs);
            // The corner after run k: open paths have corners 0..m between runs;
            // closed paths end each run k at corner (k + 1) mod m.
            let corner = if geo.closed { (m > 0).then(|| (k + 1) % m) } else { (k < m).then_some(k) };
            if let Some(c) = corner {
                blocks.push(BorderBlock { kind: BlockKind::Corner { corner: c }, x0, cols: n });
                x0 += n;
            }
        }
        let mut run_x0 = vec![0u32; runs.len()];
        for b in &blocks {
            if let BlockKind::Unit { run, index: 0 } = b.kind {
                run_x0[run] = b.x0;
            }
        }
        let run_cum = runs.iter().map(run_cumulative).collect();
        Ok(BorderLayout {
            width: n,
            unit_cols: unit.cols,
            closed: geo.closed,
            path_length: geo.length,
            corners: geo.corners,
            runs,
            run_x0,
            repeats: repeats.0,
            fit: repeats.1,
            blocks,
            strip_cols: x0,
            unit: unit.clone(),
            corner_grid: match &self.corner {
                CornerStyle::Bend => None,
                CornerStyle::Plait => Some(GridSource::new(n, n)),
                CornerStyle::Mitre => Some(mitre_corner(n)),
                CornerStyle::Unit(_) => corner_grid,
            },
            terminations: if geo.closed { (None, None) } else { self.terminations.clone() },
            run_cum,
        })
    }
}

fn validate_unit(g: &GridSource) -> Result<(), Error> {
    g.validate()?;
    if !g.rows.is_integer() {
        return Err(Error::InvalidSource("a Border Unit needs a whole number of rows"));
    }
    Ok(())
}

/// The Mitre Corner unit: an `n × n` plait with a Vertical Break (Wall-across) on
/// the east side of every diagonal cell `(k, n − 1 − k)`, `k < n − 1`.
fn mitre_corner(n: u32) -> GridSource {
    let mut g = GridSource::new(n, n);
    let n = n as i32;
    for k in 0..n - 1 {
        g.breaks.insert(Pivot::new(2 * k + 2, 2 * (n - 1 - k) + 1), Break::Vertical);
    }
    g
}

/// A path corner that carries a Corner unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderCorner {
    /// Index of the path vertex.
    pub vertex: usize,
    /// The vertex (cells).
    pub at: [f64; 2],
    /// Turning angle in radians: positive for a right (clockwise on screen) turn.
    pub turn: f64,
    /// Path length the Corner unit takes (`n · tan(|turn| / 2)`, cells).
    pub length: f64,
}

/// A stretch of the path between corners (or path ends) filled with Units.
#[derive(Clone, Debug, PartialEq)]
pub struct BorderRun {
    /// Centre-line length in cells.
    pub length: f64,
    /// Units in this run.
    pub repeats: u32,
    /// Per-Unit stretch ratio along the path (`0.02` = 2 % longer than nominal).
    pub stretch: f64,
    /// Path left empty at the run's end (FitPolicy::Spacer on an open path), cells.
    pub spacer: f64,
    /// The run's polyline (cells), its first and last points on the end
    /// cross-sections.
    pub points: Vec<[f64; 2]>,
    /// True for the single cyclic run of a closed path without corners.
    pub cyclic: bool,
}

/// What a block of the strip is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// Unit `index` of run `run`.
    Unit {
        /// The run.
        run: usize,
        /// Index within the run.
        index: u32,
    },
    /// The Corner unit at corner `corner` (index into [`BorderLayout::corners`]).
    Corner {
        /// The corner.
        corner: usize,
    },
}

/// One Unit or Corner unit in the strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BorderBlock {
    /// What it is.
    pub kind: BlockKind,
    /// First strip column.
    pub x0: u32,
    /// Columns.
    pub cols: u32,
}

/// A Border resolved for building and drawing ([`BorderSource::layout`]).
#[derive(Clone, Debug, PartialEq)]
pub struct BorderLayout {
    /// Border width `n` in cells (the Unit's rows).
    pub width: u32,
    /// Unit length in cells (the Unit's columns).
    pub unit_cols: u32,
    /// True for a closed path.
    pub closed: bool,
    /// Centre-line length of the whole path, cells.
    pub path_length: f64,
    /// The corners carrying Corner units, in path order.
    pub corners: Vec<BorderCorner>,
    /// The runs, in strip order.
    pub runs: Vec<BorderRun>,
    /// First strip column of each run.
    pub run_x0: Vec<u32>,
    /// Total Units.
    pub repeats: u32,
    /// The fit candidate used (`None` for an explicit repeat count).
    pub fit: Option<FitCandidate>,
    /// The blocks in strip order.
    pub blocks: Vec<BorderBlock>,
    /// Strip columns `W`.
    pub strip_cols: u32,
    unit: GridSource,
    corner_grid: Option<GridSource>,
    terminations: (Option<TerminationKind>, Option<TerminationKind>),
    /// Per run, the arc length at the start of each segment and after the
    /// last (`segments + 1` entries), for [`run_point`].
    run_cum: Vec<Vec<f64>>,
}

/// The arc length at the start of each segment of a run and after the last,
/// accumulated segment by segment (so that a sum here is the sum
/// [`run_point`] once formed on the way).
fn run_cumulative(r: &BorderRun) -> Vec<f64> {
    let p = &r.points;
    let n = p.len();
    let segs = if r.cyclic { n } else { n.saturating_sub(1) };
    let mut cum = Vec::with_capacity(segs + 1);
    let mut acc = 0.0;
    cum.push(acc);
    for i in 0..segs {
        acc += dist(p[i % n], p[(i + 1) % n]);
        cum.push(acc);
    }
    cum
}

impl BorderLayout {
    /// The block containing strip column `x` (cells; clamped to the strip).
    fn block_at(&self, x: f64) -> &BorderBlock {
        let i = self.blocks.partition_point(|b| f64::from(b.x0) <= x);
        &self.blocks[i.saturating_sub(1).min(self.blocks.len() - 1)]
    }

    /// The point (cells, +y down) of strip coordinates `(x, y)`: `x` along the
    /// strip in cells, `y` across it from the left edge (`0 ..= n`). Outside the
    /// strip the end runs are extended straight.
    pub fn point(&self, x: f64, y: f64) -> [f64; 2] {
        let n = f64::from(self.width);
        let b = self.block_at(x);
        match b.kind {
            BlockKind::Unit { run, .. } => {
                let r = &self.runs[run];
                let scale = (r.length - r.spacer) / f64::from(r.repeats * self.unit_cols).max(1e-9);
                let s = (x - f64::from(self.run_x0[run])) * scale;
                run_point(r, &self.run_cum[run], 0.5 * n, s, y - 0.5 * n)
            }
            BlockKind::Corner { corner } => {
                let q = self.corner_quad(corner);
                let (a, c) = ((x - f64::from(b.x0)) / n, y / n);
                let lerp = |p: [f64; 2], q: [f64; 2], t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                let top = lerp(q[0], q[1], a);
                let bottom = lerp(q[3], q[2], a);
                lerp(top, bottom, c)
            }
        }
    }

    /// The path length (cells) one strip column takes at strip column `x`: the
    /// run's `1 + stretch` for a Unit (1 with a spacer), 1 in a Corner unit.
    /// A cell there is this long along the path and one cell across it.
    pub fn cell_length(&self, x: f64) -> f64 {
        let b = self.block_at(x);
        match b.kind {
            BlockKind::Unit { run, .. } => {
                let r = &self.runs[run];
                (r.length - r.spacer) / f64::from(r.repeats * self.unit_cols).max(1e-9)
            }
            BlockKind::Corner { .. } => 1.0,
        }
    }

    /// The corner quadrilateral in local block order: `(0, 0)`, `(n, 0)`,
    /// `(n, n)`, `(0, n)`.
    fn corner_quad(&self, k: usize) -> [[f64; 2]; 4] {
        let n = f64::from(self.width);
        let c = &self.corners[k];
        // The runs before and after this corner.
        let (rin, rout) = self.runs_at_corner(k);
        let pin = &self.runs[rin].points;
        let pout = &self.runs[rout].points;
        let end_in = pin[pin.len() - 1];
        let tin = unit(sub(end_in, pin[pin.len() - 2]));
        let start_out = pout[0];
        let tout = unit(sub(pout[1], start_out));
        let (nin, nout) = (right(tin), right(tout));
        let h = 0.5 * n;
        let in_l = add(end_in, mul(nin, -h));
        let in_r = add(end_in, mul(nin, h));
        let out_l = add(start_out, mul(nout, -h));
        let out_r = add(start_out, mul(nout, h));
        let m = mitre(nin, nout);
        if c.turn >= 0.0 {
            let o = add(c.at, mul(m, -h));
            [in_l, o, out_l, in_r]
        } else {
            let o = add(c.at, mul(m, h));
            [in_l, out_r, o, in_r]
        }
    }

    fn runs_at_corner(&self, k: usize) -> (usize, usize) {
        let r = self.runs.len();
        if self.closed { ((k + r - 1) % r, k % r) } else { (k, k + 1) }
    }

    /// The Corner unit's Grid at corner `k`, as built (mirrored top to bottom for
    /// a left turn).
    pub fn corner_grid(&self, k: usize) -> Option<GridSource> {
        let g = self.corner_grid.as_ref()?;
        if self.corners[k].turn >= 0.0 {
            return Some(g.clone());
        }
        let h = 2 * g.cell_rows() as i32;
        let mut m = GridSource::new(g.cols, g.cell_rows());
        m.breaks = g.breaks.iter().map(|(p, b)| (Pivot::new(p.x, h - p.y), *b)).collect();
        m.masks = g.masks.iter().map(|c| Cell::new(c.col, g.cell_rows() - 1 - c.row)).collect();
        Some(m)
    }

    /// The Grid of block `b`.
    pub fn block_grid(&self, b: &BorderBlock) -> GridSource {
        match b.kind {
            BlockKind::Unit { .. } => self.unit.clone(),
            BlockKind::Corner { corner } => {
                self.corner_grid(corner).unwrap_or_else(|| GridSource::new(self.width, self.width))
            }
        }
    }

    /// The overall per-Unit stretch: the runs' Unit-weighted mean.
    pub fn mean_stretch(&self) -> f64 {
        let total: f64 = self.runs.iter().map(|r| f64::from(r.repeats)).sum();
        if total <= 0.0 {
            return 0.0;
        }
        self.runs.iter().map(|r| r.stretch * f64::from(r.repeats)).sum::<f64>() / total
    }
}

// ───────────────────────────── path geometry ─────────────────────────────

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    libm::hypot(b[0] - a[0], b[1] - a[1])
}
fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}
fn unit(a: [f64; 2]) -> [f64; 2] {
    let l = libm::hypot(a[0], a[1]);
    if l > 0.0 { [a[0] / l, a[1] / l] } else { [1.0, 0.0] }
}
/// The right-hand normal on screen (+y down): east → south.
fn right(t: [f64; 2]) -> [f64; 2] {
    [-t[1], t[0]]
}
/// The mitre offset vector of two right normals (length `1/cos(θ/2)`, capped at 3).
fn mitre(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let d = 1.0 + a[0] * b[0] + a[1] * b[1];
    if d < 1.0 / 4.5 {
        let m = unit(add(a, b));
        return mul(m, 3.0);
    }
    mul(add(a, b), 1.0 / d)
}
/// Signed turning angle from direction `a` to `b`: positive turns right on screen.
fn turn(a: [f64; 2], b: [f64; 2]) -> f64 {
    libm::atan2(a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1])
}

/// The point at arc length `s` along a run, offset `t` cells to the right;
/// `cum` is the run's [`run_cumulative`].
///
/// Cross-sections are perpendicular to the path, except within a blend distance
/// of a bend vertex where they swing to the mitre line so that consecutive
/// segments meet exactly (no overlap on the inside, no wedge outside).
fn run_point(r: &BorderRun, cum: &[f64], half_width: f64, s: f64, t: f64) -> [f64; 2] {
    let p = &r.points;
    let n = p.len();
    let segs = if r.cyclic { n } else { n - 1 };
    let pt = |i: usize| p[i % n];
    let seg_t = |i: usize| unit(sub(pt(i + 1), pt(i)));
    // tan(θ/2) of the turn at vertex i (0 at open ends), capped.
    let half_tan = |i: usize| -> f64 {
        if !r.cyclic && (i == 0 || i >= n - 1) {
            return 0.0;
        }
        let th = turn(seg_t((i + segs - 1) % segs), seg_t(i % segs));
        libm::tan(0.5 * th).clamp(-3.0, 3.0)
    };
    let mut s = s;
    if r.cyclic && r.length > 0.0 {
        s -= libm::floor(s / r.length) * r.length;
    }
    if segs == 0 {
        return p[0];
    }
    // The first segment whose end `s` has not passed (the last when none — or
    // when `s` is NaN, as the scan this replaces did — the first for a
    // negative `s`): `cum[i + 1]` is the end of segment `i`.
    let passed = |end: &f64| s.partial_cmp(end).is_none_or(|o| o.is_gt());
    let i = if s < 0.0 { 0 } else { cum[1..=segs].partition_point(passed).min(segs - 1) };
    let acc = cum[i];
    let l = dist(pt(i), pt(i + 1));
    let x = s - acc;
    let (tq, nq) = (seg_t(i), right(seg_t(i)));
    let (h0, h1) = (half_tan(i), half_tan(i + 1));
    // Blend lengths: long enough that the shift never folds the strip.
    let blend = |h: f64| (1.5 * half_width * h.abs() + 0.25).min(0.5 * l).max(1e-9);
    let (d0, d1) = (blend(h0), blend(h1));
    let w = |x: f64, d: f64| (1.0 - x / d).clamp(0.0, 1.0);
    let shift = t * h0 * w(x, d0) - t * h1 * w(l - x, d1);
    add(pt(i), add(mul(tq, x + shift), mul(nq, t)))
}

/// The path split into corners and runs.
struct PathGeometry {
    closed: bool,
    length: f64,
    corners: Vec<BorderCorner>,
    /// Run polylines and lengths, in strip order.
    runs: Vec<(Vec<[f64; 2]>, f64, bool)>,
}

impl PathGeometry {
    fn new(b: &BorderSource, unit: &GridSource) -> Result<PathGeometry, Error> {
        let (pts, closed) = b.path.points();
        if pts.iter().any(|p| !(p[0].is_finite() && p[1].is_finite())) {
            return Err(Error::InvalidSource("non-finite Border path point"));
        }
        if pts.len() < if closed { 3 } else { 2 } {
            return Err(Error::InvalidSource("a Border path needs two points (three when closed)"));
        }
        let n = f64::from(unit.cell_rows());
        let np = pts.len();
        let segs = if closed { np } else { np - 1 };
        let tan = |i: usize| unit_vec(pts[i % np], pts[(i + 1) % np]);
        let length: f64 = (0..segs).map(|i| dist(pts[i], pts[(i + 1) % np])).sum();
        // Corners: interior vertices (all, when closed) turning by ≥ CORNER_TURN_DEG.
        let mut corners = Vec::new();
        if !matches!(b.corner, CornerStyle::Bend) {
            let limit = CORNER_TURN_DEG.to_radians() - 1e-9;
            let range: Vec<usize> = if closed { (0..np).collect() } else { (1..np - 1).collect() };
            for v in range {
                let tin = tan((v + segs - 1) % segs);
                let tout = tan(v % segs);
                let th = turn(tin, tout);
                if th.abs() >= limit {
                    if th.abs() > PI - 1e-6 {
                        return Err(Error::InvalidSource("a Border path doubles back on itself"));
                    }
                    let d = 0.5 * n * libm::tan(0.5 * th.abs());
                    corners.push(BorderCorner { vertex: v, at: pts[v], turn: th, length: 2.0 * d });
                }
            }
        }
        let half = |c: &BorderCorner| 0.5 * c.length;
        let mut runs = Vec::new();
        if corners.is_empty() {
            runs.push((pts.clone(), length, closed));
        } else {
            // Run from corner a (or the path start) to corner b (or the path end).
            let mut make = |from: Option<&BorderCorner>, to: Option<&BorderCorner>| -> Result<(), Error> {
                let mut p = Vec::new();
                let (i0, start) = match from {
                    Some(c) => {
                        let t = tan(c.vertex % segs);
                        (c.vertex, add(pts[c.vertex], mul(t, half(c))))
                    }
                    None => (0, pts[0]),
                };
                let (i1, end) = match to {
                    Some(c) => {
                        let t = tan((c.vertex + segs - 1) % segs);
                        (c.vertex, add(pts[c.vertex], mul(t, -half(c))))
                    }
                    None => (np - 1, pts[np - 1]),
                };
                p.push(start);
                let mut i = (i0 + 1) % np;
                let stop = i1 % np;
                // Interior vertices strictly between i0 and i1 (cyclic when closed).
                let mut guard = 0;
                while i != stop && guard < np {
                    p.push(pts[i]);
                    i = (i + 1) % np;
                    guard += 1;
                }
                p.push(end);
                let len: f64 = (0..p.len() - 1).map(|j| dist(p[j], p[j + 1])).sum();
                // The run must go forwards: its shortened end segments may not flip.
                let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
                let last = p.len() - 1;
                let fwd = dot(sub(p[1], p[0]), tan(i0 % segs)) > 1e-9
                    && dot(sub(p[last], p[last - 1]), tan((i1 + segs - 1) % segs)) > 1e-9;
                if len <= 1e-9 || !fwd {
                    return Err(Error::InvalidSource("a Border path is too short for its corners"));
                }
                runs.push((p, len, false));
                Ok(())
            };
            if closed {
                for k in 0..corners.len() {
                    let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
                    make(Some(&a), Some(&b))?;
                }
            } else {
                make(None, Some(&corners[0]))?;
                for k in 0..corners.len() - 1 {
                    let (a, b) = (corners[k], corners[k + 1]);
                    make(Some(&a), Some(&b))?;
                }
                make(Some(&corners[corners.len() - 1]), None)?;
            }
        }
        Ok(PathGeometry { closed, length, corners, runs })
    }

    fn corner_len(&self) -> (f64, u32) {
        let m = self.corners.len() as u32;
        let total: f64 = self.corners.iter().map(|c| c.length).sum();
        (if m > 0 { total / f64::from(m) } else { 0.0 }, m)
    }

    fn candidates(&self, b: &BorderSource, unit: &GridSource) -> Vec<FitCandidate> {
        let (corner_len, m) = self.corner_len();
        let mut c = fit_border(self.length, f64::from(unit.cols), corner_len, m, b.fit);
        // Every run needs a Unit.
        c.retain(|c| c.repeats as usize >= self.runs.len());
        c
    }

    /// Splits `repeats` over the runs in proportion to their lengths and
    /// computes each run's stretch.
    fn distribute(&self, b: &BorderSource, unit: &GridSource, repeats: u32) -> Result<Vec<BorderRun>, Error> {
        let k = self.runs.len();
        if (repeats as usize) < k {
            return Err(Error::InvalidSource("a Border needs at least one Unit per run between corners"));
        }
        let ucols = f64::from(unit.cols);
        let total: f64 = self.runs.iter().map(|r| r.1).sum();
        let spacer_end = matches!(b.fit, FitPolicy::Spacer) && !self.closed && b.repeats.is_none();
        let counts: Vec<u32> = if spacer_end {
            // Runs before a corner are filled; the last keeps nominal Units.
            (0..k)
                .map(|i| {
                    let x = self.runs[i].1 / ucols;
                    let c = if i + 1 == k { libm::floor(x + 1e-9) } else { libm::round(x) };
                    (c as u32).max(1)
                })
                .collect()
        } else {
            let ideal: Vec<f64> = self.runs.iter().map(|r| f64::from(repeats) * r.1 / total).collect();
            let mut q: Vec<u32> = ideal.iter().map(|x| (libm::floor(*x) as u32).max(1)).collect();
            let mut sum: i64 = q.iter().map(|x| i64::from(*x)).sum();
            while sum != i64::from(repeats) {
                if sum < i64::from(repeats) {
                    let i = (0..k)
                        .max_by(|a, b| {
                            (ideal[*a] - f64::from(q[*a])).total_cmp(&(ideal[*b] - f64::from(q[*b]))).then(b.cmp(a))
                        })
                        .unwrap_or(0);
                    q[i] += 1;
                    sum += 1;
                } else {
                    let i = (0..k).filter(|i| q[*i] > 1).min_by(|a, b| {
                        (ideal[*a] - f64::from(q[*a])).total_cmp(&(ideal[*b] - f64::from(q[*b]))).then(a.cmp(b))
                    });
                    let Some(i) = i else { break };
                    q[i] -= 1;
                    sum -= 1;
                }
            }
            q
        };
        Ok(self
            .runs
            .iter()
            .zip(counts)
            .enumerate()
            .map(|(i, ((p, len, cyclic), q))| {
                let nominal = f64::from(q) * ucols;
                let last_open = !self.closed && i + 1 == k;
                let (stretch, spacer) = if matches!(b.fit, FitPolicy::Spacer) && last_open && nominal <= *len + 1e-9 {
                    (0.0, (len - nominal).max(0.0))
                } else {
                    (len / nominal - 1.0, 0.0)
                };
                let stretch = if stretch.abs() < 1e-12 { 0.0 } else { stretch };
                BorderRun { length: *len, repeats: q, stretch, spacer, points: p.clone(), cyclic: *cyclic }
            })
            .collect())
    }
}

fn unit_vec(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    unit(sub(b, a))
}

// ───────────────────────────── Scaffold ─────────────────────────────

/// The four sides of a cell, counter-clockwise on screen (rotation order).
#[derive(Clone, Copy)]
enum Slot {
    E = 0,
    N = 1,
    W = 2,
    S = 3,
}

pub(crate) fn border_builder(
    src: &BorderSource,
    design: &Design,
) -> Result<(Builder, EdgeLookup, BorderLayout), Error> {
    let lay = src.layout(design)?;
    let n = lay.width as i32;
    let w = lay.strip_cols as i32;
    let (sw, sh) = (2 * w, 2 * n);
    let mut b = Builder::new();
    // Per strip cell: vertex and its four dart slots.
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    let mut vid = vec![NONE; (w * n) as usize];
    let mut slots = vec![[NONE; 4]; (w * n) as usize];
    let mut lookup = vec![NONE; ((sw + 1) * (sh + 1)) as usize];
    let pivot_slot = |p: Pivot| (p.y * (sw + 1) + p.x) as usize;
    let flip = |p: Pivot, s: EdgeState| {
        if s == EdgeState::Cross && design.flips.contains(&EdgeRef::Pivot(p)) { EdgeState::Flip } else { s }
    };
    let grids: Vec<GridSource> = lay.blocks.iter().map(|bl| lay.block_grid(bl)).collect();
    for (bl, g) in lay.blocks.iter().zip(&grids) {
        let x0 = bl.x0 as i32;
        for v in 0..n {
            for u in 0..bl.cols as i32 {
                if !g.is_live(Cell::new(u as u32, v as u32)) {
                    continue;
                }
                let p = lay.point(f64::from(x0 + u) + 0.5, f64::from(v) + 0.5);
                vid[idx(x0 + u, v)] =
                    b.vertex(Origin::Cell(Cell::new((x0 + u) as u32, v as u32)), [2.0 * p[0], 2.0 * p[1]]);
            }
        }
        // Internal edges: local interior Pivots between two live cells.
        for py in 1..sh {
            for px in 1..2 * bl.cols as i32 {
                let lp = Pivot::new(px, py);
                if !lp.has_pivot_parity() {
                    continue;
                }
                let (a, c, sa, sc) = if lp.joins_horizontal_neighbours() {
                    let (row, col) = ((py - 1) / 2, px / 2);
                    ((col - 1, row), (col, row), Slot::E, Slot::W)
                } else {
                    let (row, col) = (py / 2, (px - 1) / 2);
                    ((col, row - 1), (col, row), Slot::S, Slot::N)
                };
                let (ia, ic) = (idx(x0 + a.0, a.1), idx(x0 + c.0, c.1));
                if vid[ia] == NONE || vid[ic] == NONE {
                    continue;
                }
                let gp = Pivot::new(2 * x0 + px, py);
                let state = flip(gp, break_state(lp, g.break_at(lp)));
                let e = b.edge(vid[ia], vid[ic], state, Origin::Pivot(gp), false);
                slots[ia][sa as usize] = 2 * e;
                slots[ic][sc as usize] = 2 * e + 1;
                lookup[pivot_slot(gp)] = e;
            }
        }
    }
    // Out-face cells of a block: (strip x, row, slot) for strip row r.
    let out_face = |bl: &BorderBlock, r: i32| -> (i32, i32, Slot) {
        let x0 = bl.x0 as i32;
        match bl.kind {
            BlockKind::Unit { .. } => (x0 + bl.cols as i32 - 1, r, Slot::E),
            BlockKind::Corner { corner } => {
                if lay.corners[corner].turn >= 0.0 {
                    (x0 + n - 1 - r, n - 1, Slot::S)
                } else {
                    (x0 + r, 0, Slot::N)
                }
            }
        }
    };
    let nb = lay.blocks.len();
    let joints = if lay.closed { nb } else { nb - 1 };
    for j in 0..joints {
        let (from, to) = (&lay.blocks[j], &lay.blocks[(j + 1) % nb]);
        for r in 0..n {
            let (ox, oy, os) = out_face(from, r);
            let (ia, ic) = (idx(ox, oy), idx(to.x0 as i32, r));
            if vid[ia] == NONE || vid[ic] == NONE {
                continue;
            }
            let gp = Pivot::new(2 * to.x0 as i32, 2 * r + 1);
            let e = b.edge(vid[ia], vid[ic], flip(gp, EdgeState::Cross), Origin::Pivot(gp), false);
            slots[ia][os as usize] = 2 * e;
            slots[ic][Slot::W as usize] = 2 * e + 1;
            lookup[pivot_slot(gp)] = e;
        }
    }
    // Open ends: stubs ending in the requested Terminations.
    let mut stubs = Vec::new();
    if !lay.closed {
        for (end, kind) in [(false, &lay.terminations.0), (true, &lay.terminations.1)] {
            let Some(kind) = kind else { continue };
            for r in 0..n {
                let (x, slot, gx, sx) =
                    if end { (w - 1, Slot::E, sw, f64::from(w) + 0.5) } else { (0, Slot::W, 0, -0.5) };
                let ic = idx(x, r);
                if vid[ic] == NONE {
                    continue;
                }
                let gp = Pivot::new(gx, 2 * r + 1);
                let q = lay.point(sx, f64::from(r) + 0.5);
                let s = b.vertex(Origin::Stub(gp), [2.0 * q[0], 2.0 * q[1]]);
                let e = b.edge(vid[ic], s, flip(gp, EdgeState::Cross), Origin::Pivot(gp), true);
                slots[ic][slot as usize] = 2 * e;
                lookup[pivot_slot(gp)] = e;
                stubs.push((s, 2 * e + 1));
                b.stub_kind.insert(e, kind.clone());
            }
        }
    }
    for (i, v) in vid.iter().enumerate() {
        if *v == NONE {
            continue;
        }
        let ds: Vec<u32> = slots[i].iter().copied().filter(|d| *d != NONE).collect();
        b.rotation(*v, &ds);
    }
    for (s, d) in stubs {
        b.rotation(s, &[d]);
    }
    Ok((b, EdgeLookup::Grid { w: sw, h: sh, idx: lookup }, lay))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `run_point` as it was before the cumulative lengths: the segments
    /// scanned from the start, summing as it goes.
    fn run_point_scanning(r: &BorderRun, half_width: f64, s: f64, t: f64) -> [f64; 2] {
        let p = &r.points;
        let n = p.len();
        let segs = if r.cyclic { n } else { n - 1 };
        let pt = |i: usize| p[i % n];
        let seg_t = |i: usize| unit(sub(pt(i + 1), pt(i)));
        let half_tan = |i: usize| -> f64 {
            if !r.cyclic && (i == 0 || i >= n - 1) {
                return 0.0;
            }
            let th = turn(seg_t((i + segs - 1) % segs), seg_t(i % segs));
            libm::tan(0.5 * th).clamp(-3.0, 3.0)
        };
        let mut s = s;
        if r.cyclic && r.length > 0.0 {
            s -= libm::floor(s / r.length) * r.length;
        }
        let mut acc = 0.0;
        for i in 0..segs {
            let l = dist(pt(i), pt(i + 1));
            let last = i + 1 == segs;
            if s <= acc + l || last || (i == 0 && s < 0.0) {
                let x = s - acc;
                let (tq, nq) = (seg_t(i), right(seg_t(i)));
                let (h0, h1) = (half_tan(i), half_tan(i + 1));
                let blend = |h: f64| (1.5 * half_width * h.abs() + 0.25).min(0.5 * l).max(1e-9);
                let (d0, d1) = (blend(h0), blend(h1));
                let w = |x: f64, d: f64| (1.0 - x / d).clamp(0.0, 1.0);
                let shift = t * h0 * w(x, d0) - t * h1 * w(l - x, d1);
                return add(pt(i), add(mul(tq, x + shift), mul(nq, t)));
            }
            acc += l;
        }
        p[0]
    }

    fn rng(s: &mut u64) -> f64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s % 10_000) as f64 / 100.0
    }

    #[test]
    fn run_point_with_cumulative_lengths_is_the_scan() {
        for seed in 1..40u64 {
            let mut st = seed | 1;
            let n = 2 + (seed as usize % 9);
            let cyclic = n >= 3 && seed % 3 == 0;
            let mut points = Vec::new();
            let mut x = 0.0;
            for _ in 0..n {
                // Mostly forwards, with bends; a cyclic run closes on itself.
                x += 1.0 + rng(&mut st) * 0.3;
                points.push([x, rng(&mut st) * 0.2 - 5.0]);
            }
            if cyclic {
                points.push([x, 20.0]);
                points.push([0.0, 20.0]);
            }
            let length: f64 = (0..if cyclic { points.len() } else { points.len() - 1 })
                .map(|i| dist(points[i], points[(i + 1) % points.len()]))
                .sum();
            let r = BorderRun { length, repeats: 3, stretch: 0.0, spacer: 0.0, points, cyclic };
            let cum = run_cumulative(&r);
            assert_eq!(cum.len(), if cyclic { r.points.len() + 1 } else { r.points.len() });
            // Inside, at the ends, before the start, past the end and round
            // the cycle; every vertex's arc length exactly.
            let mut ss: Vec<f64> = (-3..40).map(|k| f64::from(k) * length / 30.0).collect();
            ss.extend(cum.iter().copied());
            ss.extend(cum.iter().map(|c| c + 1e-12));
            ss.extend(cum.iter().map(|c| c - 1e-12));
            for s in ss {
                for t in [-1.0, -0.25, 0.0, 0.5, 1.0] {
                    for hw in [0.5, 1.0, 2.0] {
                        assert_eq!(
                            run_point(&r, &cum, hw, s, t),
                            run_point_scanning(&r, hw, s, t),
                            "seed {seed}, s {s}, t {t}, cyclic {cyclic}"
                        );
                    }
                }
            }
        }
    }
}
