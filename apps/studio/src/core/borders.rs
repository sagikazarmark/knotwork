//! Border Sources in the editor: what Document ▸
//! New ▸ Border makes, how the canvas's strip Pivots map onto the **Unit**
//! (and a dedicated **Corner unit**) so that a Break written through any
//! repeat edits the Unit and every repeat follows, the Border settings as
//! one-undo-step [`Op`]s, the fit candidates in millimetres, and the path
//! drawn point by point on the canvas. Pure.
//!
//! **Where Breaks live.** A Border's Breaks and Masks live in its Unit (a
//! small inline Grid, or a library Capsule's Grid) and its Corner unit; the
//! strip Pivots of the Scaffold are a view of them. [`strip_map`] lists every
//! strip Pivot that edits something — a Unit Pivot in each repeat, a Corner
//! unit Pivot (mirrored top to bottom at a left turn) — and the editor writes
//! through it with [`Op::UnitBreaks`]. The joints between blocks, the turned
//! back ends and the Plait and Mitre corners are not editable.

use std::collections::BTreeMap;

use knotwork_core::{
    Anchor, BlockKind, BorderPath, BorderSource, Break, Cell, CornerStyle, Design, Error, FitPolicy, GridSource, Half,
    Pivot, Source, TerminationKind, UnitRef, fit_border,
};
use knotwork_fab::{Exclusion, LengthFit, UnitRepeat};
use knotwork_format::Document;
use knotwork_geom::Style;

use super::ops::{BreakEdit, MaskEdit, Op};

/// Largest Unit side the editor offers (cells).
pub const MAX_UNIT: u32 = 24;
/// Longest path the New dialog accepts (cells).
pub const MAX_PATH: f64 = 4000.0;

/// Which Grid of a Border an edit goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitPart {
    /// The repeating Unit.
    Unit,
    /// The dedicated Corner unit ([`CornerStyle::Unit`]).
    Corner,
}

/// Strip Pivot → the Grid and **stored** local Pivot it edits.
pub type StripMap = BTreeMap<Pivot, (UnitPart, Pivot)>;

/// True for a Border Design.
pub fn is_border(design: &Design) -> bool {
    matches!(design.source, Source::Border(_))
}

fn part_ref(b: &BorderSource, part: UnitPart) -> Option<&UnitRef> {
    match part {
        UnitPart::Unit => Some(&b.unit),
        UnitPart::Corner => match &b.corner {
            CornerStyle::Unit(u) => Some(u),
            _ => None,
        },
    }
}

/// The Grid of a part (resolving a Capsule Unit through the library).
pub fn part_grid(design: &Design, part: UnitPart) -> Option<&GridSource> {
    let b = design.as_border()?;
    part_ref(b, part)?.resolve(design).ok()
}

/// The library Capsule a part refers to, if any.
pub fn part_capsule(design: &Design, part: UnitPart) -> Option<&str> {
    match part_ref(design.as_border()?, part)? {
        UnitRef::Capsule(id) => Some(id.as_str()),
        UnitRef::Grid(_) => None,
    }
}

/// The Grid of a part, writable (a Capsule Unit is edited in the library).
pub fn part_grid_mut(design: &mut Design, part: UnitPart) -> Result<&mut GridSource, Error> {
    let Design { source, capsule_library, .. } = design;
    let Source::Border(b) = source else { return Err(Error::Unsupported("a Unit edit needs a Border")) };
    let r = match part {
        UnitPart::Unit => &mut b.unit,
        UnitPart::Corner => match &mut b.corner {
            CornerStyle::Unit(u) => u,
            _ => return Err(Error::Unsupported("this Corner style has no Corner unit")),
        },
    };
    match r {
        UnitRef::Grid(g) => Ok(g),
        UnitRef::Capsule(id) => capsule_library
            .iter_mut()
            .find(|c| c.id == *id)
            .ok_or_else(|| Error::UnknownCapsule(id.clone()))?
            .design
            .as_grid_mut()
            .ok_or(Error::Unsupported("a Border Unit Capsule must be a Grid")),
    }
}

/// Every editable strip Pivot of a Border (strip coordinates).
pub fn strip_map(design: &Design) -> Result<StripMap, Error> {
    let b = design.as_border().ok_or(Error::Unsupported("not a Border"))?;
    let l = b.layout(design)?;
    let n = l.width as i32;
    let unit = b.unit.resolve(design)?;
    let corner = match &b.corner {
        CornerStyle::Unit(u) => Some(u.resolve(design)?),
        _ => None,
    };
    let mut map = StripMap::new();
    for block in &l.blocks {
        let (part, g, mirror) = match block.kind {
            BlockKind::Unit { .. } => (UnitPart::Unit, unit, false),
            BlockKind::Corner { corner: k } => match corner {
                Some(g) => (UnitPart::Corner, g, l.corners[k].turn < 0.0),
                None => continue,
            },
        };
        let x0 = 2 * block.x0 as i32;
        for q in g.user_pivots() {
            let local = if mirror { Pivot::new(q.x, 2 * n - q.y) } else { q };
            map.insert(Pivot::new(local.x + x0, local.y), (part, q));
        }
    }
    Ok(map)
}

/// The Break a strip Pivot shows.
pub fn strip_break(design: &Design, map: &StripMap, p: Pivot) -> Break {
    map.get(&p).and_then(|(part, q)| part_grid(design, *part).map(|g| g.break_at(*q))).unwrap_or_default()
}

/// The Breaks of every mapped strip Pivot (what the canvas draws).
pub fn strip_breaks(design: &Design, map: &StripMap) -> Vec<(Pivot, Break)> {
    let unit = part_grid(design, UnitPart::Unit);
    let corner = part_grid(design, UnitPart::Corner);
    map.iter()
        .filter_map(|(p, (part, q))| {
            let g = if *part == UnitPart::Unit { unit } else { corner }?;
            let b = g.break_at(*q);
            (b != Break::None).then_some((*p, b))
        })
        .collect()
}

fn normalise(edits: Vec<BreakEdit>) -> Vec<BreakEdit> {
    let mut out: Vec<BreakEdit> = Vec::with_capacity(edits.len());
    for e in edits {
        match out.iter_mut().find(|p| p.pivot == e.pivot) {
            Some(prev) => prev.after = e.after,
            None => out.push(e),
        }
    }
    out.retain(|e| e.before != e.after);
    out
}

/// Breaks written at **local** Pivots of one part (the inline Unit editor).
pub fn unit_breaks_op(design: &Design, part: UnitPart, writes: &[(Pivot, Break)]) -> Result<Op, Error> {
    let g = part_grid(design, part).ok_or(Error::Unsupported("no such Unit"))?;
    let edits = writes
        .iter()
        .filter(|(p, b)| *b == Break::None || g.check_pivot(*p).is_ok())
        .map(|(p, b)| BreakEdit { pivot: *p, before: g.break_at(*p), after: *b })
        .collect();
    Ok(Op::UnitBreaks { part, edits: normalise(edits) })
}

/// Breaks written at **strip** Pivots (the canvas): each goes to the part and
/// local Pivot [`strip_map`] gives; unmapped Pivots are skipped. One part →
/// one [`Op::UnitBreaks`], both parts → a Batch.
pub fn strip_breaks_op(design: &Design, map: &StripMap, writes: &[(Pivot, Break)]) -> Op {
    let mut ops = Vec::new();
    for part in [UnitPart::Unit, UnitPart::Corner] {
        let local: Vec<(Pivot, Break)> = writes
            .iter()
            .filter_map(|(p, b)| map.get(p).filter(|(pp, _)| *pp == part).map(|(_, q)| (*q, *b)))
            .collect();
        if !local.is_empty()
            && let Ok(op) = unit_breaks_op(design, part, &local)
            && !op.is_noop()
        {
            ops.push(op);
        }
    }
    match ops.len() {
        0 => Op::UnitBreaks { part: UnitPart::Unit, edits: Vec::new() },
        1 => ops.remove(0),
        _ => Op::Batch(ops),
    }
}

/// Masks of one part set to `on`.
pub fn unit_masks_op(design: &Design, part: UnitPart, cells: &[Cell], on: bool) -> Result<Op, Error> {
    let g = part_grid(design, part).ok_or(Error::Unsupported("no such Unit"))?;
    let mut edits: Vec<MaskEdit> = Vec::new();
    for c in cells {
        if !g.contains(*c) {
            return Err(Error::InvalidCell(*c));
        }
        let before = g.masks.contains(c);
        if before != on && !edits.iter().any(|e| e.cell == *c) {
            edits.push(MaskEdit { cell: *c, before, after: on });
        }
    }
    Ok(Op::UnitMasks { part, cells: edits })
}

/// Clears every Break and Mask of a part (`None` when it has none).
pub fn clear_unit_op(design: &Design, part: UnitPart) -> Option<Op> {
    let g = part_grid(design, part)?;
    let writes: Vec<(Pivot, Break)> = g.breaks.keys().map(|p| (*p, Break::None)).collect();
    let cells: Vec<Cell> = g.masks.iter().copied().collect();
    let mut ops = Vec::new();
    if let Ok(op) = unit_breaks_op(design, part, &writes)
        && !op.is_noop()
    {
        ops.push(op);
    }
    if let Ok(op) = unit_masks_op(design, part, &cells, false)
        && !op.is_noop()
    {
        ops.push(op);
    }
    (!ops.is_empty()).then_some(Op::Batch(ops))
}

/// Why a Border setting is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BorderError {
    /// A size outside the offered range.
    Range,
    /// A drawn path needs at least two points (three when closed).
    FewPoints,
    /// The core refused it.
    Core(String),
}

impl BorderError {
    /// The message id shown inline.
    pub fn message_id(&self) -> &'static str {
        match self {
            BorderError::Range => "border-err-range",
            BorderError::FewPoints => "border-err-points",
            BorderError::Core(_) => "border-err-core",
        }
    }
}

/// Checks that a Border lays out and weaves inside `design`.
pub fn check(design: &Design, b: &BorderSource) -> Result<(), BorderError> {
    let mut d = design.clone();
    d.source = Source::Border(b.clone());
    d.weave().map(|_| ()).map_err(|e| BorderError::Core(e.to_string()))
}

/// The one-undo-step command replacing a Border's settings with `after`,
/// validated first.
pub fn source_op(design: &Design, after: BorderSource) -> Result<Op, BorderError> {
    check(design, &after)?;
    Ok(Op::SetSource { before: Box::new(design.source.clone()), after: Box::new(Source::Border(after)) })
}

/// Resizes a Grid keeping its Breaks and Masks at the top left.
pub fn resized(g: &GridSource, cols: u32, rows: u32) -> Result<GridSource, Error> {
    let mut d = Design::grid(g.clone());
    d.resize_grid(cols, Half::int(rows), Anchor::TopLeft)?;
    d.as_grid().cloned().ok_or(Error::EmptySource)
}

/// The Border with an inline Unit of `cols × rows` (the Corner unit follows
/// the width).
pub fn with_unit_size(design: &Design, b: &BorderSource, cols: u32, rows: u32) -> Result<BorderSource, BorderError> {
    if !(1..=MAX_UNIT).contains(&cols) || !(1..=MAX_UNIT).contains(&rows) {
        return Err(BorderError::Range);
    }
    let core = |e: Error| BorderError::Core(e.to_string());
    let mut out = b.clone();
    let unit = b.unit.resolve(design).map_err(core)?;
    out.unit = UnitRef::Grid(resized(unit, cols, rows).map_err(core)?);
    if let CornerStyle::Unit(UnitRef::Grid(g)) = &b.corner {
        out.corner = CornerStyle::Unit(UnitRef::Grid(resized(g, rows, rows).map_err(core)?));
    }
    Ok(out)
}

/// The Corner styles the picker offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerChoice {
    /// An unbroken `n × n` plait square.
    Plait,
    /// Strands fold along the mitre line.
    Mitre,
    /// No Corner units: the band bends.
    Bend,
    /// A dedicated Corner unit, edited like the Unit.
    Unit,
}

impl CornerChoice {
    /// All, in picker order.
    pub const ALL: [CornerChoice; 4] =
        [CornerChoice::Plait, CornerChoice::Mitre, CornerChoice::Bend, CornerChoice::Unit];

    /// The choice a style is.
    pub fn of(c: &CornerStyle) -> CornerChoice {
        match c {
            CornerStyle::Plait => CornerChoice::Plait,
            CornerStyle::Mitre => CornerChoice::Mitre,
            CornerStyle::Bend => CornerChoice::Bend,
            CornerStyle::Unit(_) => CornerChoice::Unit,
        }
    }

    /// Stable key (form values, e2e).
    pub fn key(self) -> &'static str {
        match self {
            CornerChoice::Plait => "plait",
            CornerChoice::Mitre => "mitre",
            CornerChoice::Bend => "bend",
            CornerChoice::Unit => "unit",
        }
    }

    /// The label id.
    pub fn label_id(self) -> &'static str {
        match self {
            CornerChoice::Plait => "border-corner-plait",
            CornerChoice::Mitre => "border-corner-mitre",
            CornerChoice::Bend => "border-corner-bend",
            CornerChoice::Unit => "border-corner-unit",
        }
    }

    /// The style for a Border of width `n`; a dedicated Corner unit starts as
    /// an `n × n` plait (or keeps `keep` when it has the right size).
    pub fn style(self, n: u32, keep: Option<&CornerStyle>) -> CornerStyle {
        match self {
            CornerChoice::Plait => CornerStyle::Plait,
            CornerChoice::Mitre => CornerStyle::Mitre,
            CornerChoice::Bend => CornerStyle::Bend,
            CornerChoice::Unit => match keep {
                Some(c @ CornerStyle::Unit(_)) => c.clone(),
                _ => CornerStyle::Unit(UnitRef::Grid(GridSource::new(n, n))),
            },
        }
    }
}

/// The path kinds of a Border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    /// A straight band.
    Straight,
    /// A rectangle `w × h` (centre line).
    Rectangle,
    /// An open polyline drawn on the canvas.
    Polyline,
    /// A closed polygon drawn on the canvas.
    Closed,
}

impl PathKind {
    /// All, in dialog order.
    pub const ALL: [PathKind; 4] = [PathKind::Straight, PathKind::Rectangle, PathKind::Polyline, PathKind::Closed];

    /// The kind of a path.
    pub fn of(p: &BorderPath) -> PathKind {
        match p {
            BorderPath::Straight { .. } => PathKind::Straight,
            BorderPath::Rectangle { .. } => PathKind::Rectangle,
            BorderPath::Polyline(_) => PathKind::Polyline,
            BorderPath::Closed(_) => PathKind::Closed,
        }
    }

    /// The label id.
    pub fn label_id(self) -> &'static str {
        match self {
            PathKind::Straight => "border-path-straight",
            PathKind::Rectangle => "border-path-rectangle",
            PathKind::Polyline => "border-path-polyline",
            PathKind::Closed => "border-path-closed",
        }
    }

    /// Stable key (form values, e2e).
    pub fn key(self) -> &'static str {
        match self {
            PathKind::Straight => "straight",
            PathKind::Rectangle => "rectangle",
            PathKind::Polyline => "polyline",
            PathKind::Closed => "closed",
        }
    }

    /// True for the kinds drawn on the canvas.
    pub fn drawn(self) -> bool {
        matches!(self, PathKind::Polyline | PathKind::Closed)
    }
}

/// The starting path of a drawn kind (replaced by the points the user
/// clicks): an L for a polyline, a triangle for a closed path.
pub fn default_points(closed: bool) -> Vec<[f64; 2]> {
    if closed { vec![[0.0, 12.0], [8.0, 0.0], [16.0, 12.0]] } else { vec![[0.0, 0.0], [12.0, 0.0], [12.0, 8.0]] }
}

/// What Document ▸ New ▸ Border asks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderSpec {
    /// Path kind.
    pub kind: PathKind,
    /// Straight length, cells.
    pub length: f64,
    /// Rectangle width (centre line), cells.
    pub w: f64,
    /// Rectangle height (centre line), cells.
    pub h: f64,
    /// Unit length (repeat), cells.
    pub unit_cols: u32,
    /// Border width (the Unit's rows), cells.
    pub width: u32,
    /// Corner style.
    pub corner: CornerChoice,
}

impl Default for BorderSpec {
    fn default() -> Self {
        BorderSpec {
            kind: PathKind::Rectangle,
            length: 24.0,
            w: 16.0,
            h: 10.0,
            unit_cols: 2,
            width: 2,
            corner: CornerChoice::Plait,
        }
    }
}

impl BorderSpec {
    /// The Border Source, validated.
    pub fn source(&self) -> Result<BorderSource, BorderError> {
        let unit_ok = (1..=MAX_UNIT).contains(&self.unit_cols) && (1..=MAX_UNIT).contains(&self.width);
        let len_ok = |v: f64| v.is_finite() && v > 0.0 && v <= MAX_PATH;
        let path = match self.kind {
            PathKind::Straight if len_ok(self.length) => BorderPath::Straight { length_units: self.length },
            PathKind::Rectangle if len_ok(self.w) && len_ok(self.h) => BorderPath::Rectangle { w: self.w, h: self.h },
            PathKind::Polyline => BorderPath::Polyline(default_points(false)),
            PathKind::Closed => BorderPath::Closed(default_points(true)),
            _ => return Err(BorderError::Range),
        };
        if !unit_ok {
            return Err(BorderError::Range);
        }
        let mut b = BorderSource::new(path, GridSource::new(self.unit_cols, self.width));
        b.corner = self.corner.style(self.width, None);
        check(&Design::border(b.clone()), &b)?;
        Ok(b)
    }

    /// The Design.
    pub fn design(&self) -> Result<Design, BorderError> {
        Ok(Design::border(self.source()?))
    }

    /// A new Untitled Document with the default Style.
    pub fn document(&self) -> Result<Document, BorderError> {
        Ok(Document::new(self.design()?, Style::default()))
    }
}

// ───────────────────────────── drawing a path ─────────────────────────────

/// A path being drawn on the canvas (cells, +y down).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PathDraw {
    /// Closed when finished.
    pub closed: bool,
    /// The points so far.
    pub points: Vec<[f64; 2]>,
}

/// Snaps a point in cells to the half-cell lattice.
pub fn snap_cells(p: [f64; 2]) -> [f64; 2] {
    [(p[0] * 2.0).round() / 2.0, (p[1] * 2.0).round() / 2.0]
}

impl PathDraw {
    /// Adds a point; refuses one within half a cell of the last.
    pub fn add(&mut self, p: [f64; 2]) -> bool {
        if !(p[0].is_finite() && p[1].is_finite()) {
            return false;
        }
        if self.points.last().is_some_and(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.5) {
            return false;
        }
        self.points.push(p);
        true
    }

    /// True when `p` closes the path (near its first point, with at least three).
    pub fn closes_at(&self, p: [f64; 2]) -> bool {
        self.closed
            && self.points.len() >= 3
            && self.points.first().is_some_and(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.75)
    }

    /// The finished path.
    pub fn path(&self) -> Result<BorderPath, BorderError> {
        let need = if self.closed { 3 } else { 2 };
        if self.points.len() < need {
            return Err(BorderError::FewPoints);
        }
        Ok(if self.closed {
            BorderPath::Closed(self.points.clone())
        } else {
            BorderPath::Polyline(self.points.clone())
        })
    }
}

/// A path scaled about its first point so its centre line is `len` cells.
pub fn scaled_path(p: &BorderPath, len: f64) -> Option<BorderPath> {
    let cur = p.length();
    if !(cur > 1e-9 && len.is_finite() && len > 0.0) {
        return None;
    }
    let f = len / cur;
    let scale = |v: &[[f64; 2]]| -> Vec<[f64; 2]> {
        let o = v.first().copied().unwrap_or([0.0, 0.0]);
        v.iter().map(|q| [o[0] + (q[0] - o[0]) * f, o[1] + (q[1] - o[1]) * f]).collect()
    };
    Some(match p {
        BorderPath::Straight { .. } => BorderPath::Straight { length_units: len },
        BorderPath::Rectangle { w, h } => BorderPath::Rectangle { w: w * f, h: h * f },
        BorderPath::Polyline(v) => BorderPath::Polyline(scale(v)),
        BorderPath::Closed(v) => BorderPath::Closed(scale(v)),
    })
}

// ───────────────────────────── fit (mm) ─────────────────────────────

/// One fit candidate of the Border panel: `BorderSource::fit_candidates`
/// (model units) with millimetres from `knotwork_fab::fit_to_length` at the
/// Style's cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitRow {
    /// Units.
    pub repeats: u32,
    /// Per-Unit stretch, percent.
    pub stretch_pct: f64,
    /// One Unit along the path, mm.
    pub unit_mm: f64,
    /// Spacer left at the end, mm.
    pub spacer_mm: Option<f64>,
    /// The path's centre line, mm.
    pub length_mm: f64,
}

/// The Border's Corner units and their mean length (cells).
fn corner_cells(design: &Design, b: &BorderSource) -> (u32, f64) {
    let c = b.corners(design).unwrap_or_default();
    let n = c.len() as u32;
    (n, if n == 0 { 0.0 } else { c.iter().map(|k| k.length).sum::<f64>() / f64::from(n) })
}

/// The fit candidates of a Border Document in mm (the first is what an
/// automatic repeat count uses).
pub fn fit_rows(doc: &Document) -> Vec<FitRow> {
    let design = &doc.design;
    let Some(b) = design.as_border() else { return Vec::new() };
    let (Ok(cands), Ok(unit), Some(cell)) =
        (b.fit_candidates(design), b.unit.resolve(design), super::wizards::cell_mm(doc))
    else {
        return Vec::new();
    };
    let (_, corner_len) = corner_cells(design, b);
    let length_mm = b.path.length() * cell;
    let tol = match b.fit {
        FitPolicy::Stretch { tolerance } => tolerance * 100.0,
        _ => 0.0,
    };
    let repeat = UnitRepeat {
        cells_per_repeat: unit.cols,
        repeat_nominal_mm: f64::from(unit.cols) * cell,
        corner_cells: corner_len.round() as u32,
    };
    let mm: Vec<LengthFit> = knotwork_fab::fit_to_length(length_mm, &[], &repeat, &cands, tol);
    cands
        .iter()
        .map(|c| {
            let exact = mm.iter().find(|f| f.repeats == c.repeats && f.spacer_mm.is_none());
            let unit_mm = match exact {
                Some(f) if c.spacer_units <= 1e-9 => f.cell_mm * f64::from(unit.cols),
                _ => f64::from(unit.cols) * cell * (1.0 + c.stretch),
            };
            FitRow {
                repeats: c.repeats,
                stretch_pct: c.stretch * 100.0,
                unit_mm,
                spacer_mm: (c.spacer_units > 1e-9).then_some(c.spacer_units * cell),
                length_mm,
            }
        })
        .collect()
}

/// What the fit-to-length wizard asks of a Border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LengthInput {
    /// Target length, mm.
    pub target_mm: f64,
    /// Excluded length (buckle, holes), mm.
    pub excluded_mm: f64,
    /// Accepted stretch, percent.
    pub stretch_pct: f64,
}

/// The fits of a target length for a Border Document:
/// `knotwork_core::fit_border` over the Border's Unit and Corner units at the
/// Style's cell, converted by `knotwork_fab::fit_to_length`.
pub fn fit_length(doc: &Document, input: &LengthInput) -> Vec<LengthFit> {
    let design = &doc.design;
    let (Some(b), Some(cell)) = (design.as_border(), super::wizards::cell_mm(doc)) else { return Vec::new() };
    let Ok(unit) = b.unit.resolve(design) else { return Vec::new() };
    let (corners, corner_len) = corner_cells(design, b);
    let usable = input.target_mm - input.excluded_mm.max(0.0);
    if !(usable.is_finite() && usable > 0.0) {
        return Vec::new();
    }
    let tol = (input.stretch_pct / 100.0).abs();
    let cands =
        fit_border(usable / cell, f64::from(unit.cols), corner_len, corners, FitPolicy::Stretch { tolerance: tol });
    let repeat = UnitRepeat {
        cells_per_repeat: unit.cols,
        repeat_nominal_mm: f64::from(unit.cols) * cell,
        corner_cells: corner_len.round() as u32,
    };
    let excl = [Exclusion { label: "excluded".into(), length_mm: input.excluded_mm.max(0.0) }];
    knotwork_fab::fit_to_length(input.target_mm, &excl, &repeat, &cands, input.stretch_pct)
        .into_iter()
        .filter(|f| f.repeats >= 1 && u64::from(f.repeats) * u64::from(unit.cols) <= 20_000)
        .collect()
}

/// The undo step of a length fit: the path is scaled to the usable length
/// at the Style's cell (Units keep their nominal pitch; the core stretches
/// them by the fit) and the repeat count is fixed; a spacer fit switches the
/// policy to Spacer.
pub fn length_fit_op(doc: &Document, fit: &LengthFit, input: &LengthInput) -> Option<Op> {
    let design = &doc.design;
    let b = design.as_border()?;
    let cell = super::wizards::cell_mm(doc)?;
    let usable = input.target_mm - input.excluded_mm.max(0.0);
    let mut after = b.clone();
    after.path = scaled_path(&b.path, usable / cell)?;
    after.repeats = Some(fit.repeats);
    if fit.spacer_mm.is_some() {
        after.fit = FitPolicy::Spacer;
    }
    source_op(design, after).ok()
}

/// A short description of a Border (`Rectangle border, 22 Units, 4 corners`).
pub fn summary(design: &Design) -> Option<(PathKind, u32, usize, f64)> {
    let b = design.as_border()?;
    let l = b.layout(design).ok()?;
    Some((PathKind::of(&b.path), l.repeats, l.corners.len(), l.mean_stretch()))
}

/// The open-path end Terminations offered (Merge is refused by the core).
pub fn end_kinds() -> [(&'static str, Option<TerminationKind>); 4] {
    [
        ("none", None),
        ("point", Some(TerminationKind::Point)),
        ("loop", Some(TerminationKind::Loop)),
        ("zoomorph", Some(TerminationKind::Zoomorph { glyph: crate::core::packs::DEFAULT_GLYPH.to_owned() })),
    ]
}

/// The label id of an end Termination's form key.
pub fn end_label_id(key: &str) -> &'static str {
    match key {
        "point" => "termination-point",
        "loop" => "termination-loop",
        "merge" => "termination-merge",
        "zoomorph" => "termination-zoomorph",
        _ => "termination-none",
    }
}

/// The form key of an end Termination.
pub fn end_key(k: &Option<TerminationKind>) -> &'static str {
    match k {
        None => "none",
        Some(TerminationKind::Point) => "point",
        Some(TerminationKind::Loop) => "loop",
        Some(TerminationKind::Merge { .. }) => "merge",
        Some(TerminationKind::Zoomorph { .. }) => "zoomorph",
    }
}

// ───────────────────────────── the session ─────────────────────────────

/// Border commands of the Design panel and the canvas (each Document edit
/// one undo entry).
#[derive(Clone, Debug, PartialEq)]
pub enum BorderAction {
    /// A new path (Straight length, Rectangle sizes typed in the panel).
    Path(BorderPath),
    /// The inline Unit's size: repeat length × Border width (cells).
    UnitSize(u32, u32),
    /// The Unit is an inline Grid (`None`, a copy of the current one) or a
    /// library Capsule.
    UnitSource(Option<String>),
    /// The Corner style.
    Corner(CornerChoice),
    /// The fit policy.
    Fit(FitPolicy),
    /// A fixed repeat count (`None`: the best fit candidate).
    Repeats(Option<u32>),
    /// The Termination ending an open path's start (`false`) or end (`true`).
    End(bool, Option<TerminationKind>),
    /// Cycle a Break of the Unit or Corner unit at a local Pivot.
    UnitBreak(UnitPart, Pivot, bool),
    /// Toggle a Mask of the Unit or Corner unit.
    UnitMask(UnitPart, Cell),
    /// Clear the Breaks and Masks of a part.
    ClearUnit(UnitPart),
    /// Start drawing a polyline (`false`) or closed (`true`) path on the canvas.
    DrawPath(bool),
    /// Finish the drawn path (one undo entry).
    FinishPath,
    /// Abandon the drawn path.
    CancelPath,
    /// Remove the last drawn point.
    UndoPoint,
}

/// The text of a refused Border setting.
pub fn error_text(e: &BorderError) -> String {
    match e {
        BorderError::Core(m) => crate::i18n::tf(e.message_id(), &[("msg", m.clone().into())]),
        _ => crate::i18n::t(e.message_id()),
    }
}

impl super::state::Session {
    fn border_map(&self) -> Option<std::borrow::Cow<'_, StripMap>> {
        let d = self.doc.design();
        if !is_border(d) {
            return None;
        }
        match self.editor.sites.as_deref().and_then(|s| s.strip.as_ref()) {
            Some(m) => Some(std::borrow::Cow::Borrowed(m)),
            None => strip_map(d).ok().map(std::borrow::Cow::Owned),
        }
    }

    /// The Break at a Pivot as the editor shows it (a Border's strip Pivot
    /// shows its Unit's Break).
    pub fn break_of(&self, p: Pivot) -> Break {
        let d = self.doc.design();
        match self.border_map() {
            Some(m) => strip_break(d, &m, p),
            None => d.source.break_at(p),
        }
    }

    /// True when the editor can write a Break at `p`.
    pub fn user_pivot(&self, p: Pivot) -> bool {
        match self.border_map() {
            Some(m) => m.contains_key(&p),
            None => self.doc.design().source.is_user_pivot(p),
        }
    }

    fn refuse_border(&mut self, e: &BorderError) {
        let msg = error_text(e);
        self.ui.notice = Some(msg.clone());
        self.announce(msg);
    }

    /// A Border command (Design panel, canvas path drawing).
    pub(super) fn border_action(&mut self, a: BorderAction, now_ms: f64) -> bool {
        use crate::i18n::{Msg, t, tf};
        let design = self.doc.design().clone();
        let Some(b) = design.as_border().cloned() else { return false };
        let n = b.unit.resolve(&design).map_or(1, GridSource::cell_rows);
        let set = |s: &mut Self, after: Result<BorderSource, BorderError>, label: Msg| -> bool {
            match after.and_then(|a| source_op(&design, a)) {
                Ok(op) if op.is_noop() => false,
                Ok(op) => s.commit(op, label, now_ms),
                Err(e) => {
                    s.refuse_border(&e);
                    false
                }
            }
        };
        let edit = |f: &dyn Fn(&mut BorderSource)| {
            let mut after = b.clone();
            f(&mut after);
            Ok(after)
        };
        match a {
            BorderAction::Path(p) => set(self, edit(&|x| x.path = p.clone()), Msg::new("history-border-path")),
            BorderAction::UnitSize(c, r) => set(
                self,
                with_unit_size(&design, &b, c, r),
                Msg::new("history-border-unit-size").arg("cols", c).arg("rows", r),
            ),
            BorderAction::UnitSource(id) => {
                let after = match id {
                    Some(id) => {
                        let Some(g) = design.capsule(&id).and_then(|c| c.design.as_grid()) else { return false };
                        let rows = g.cell_rows();
                        let mut x = b.clone();
                        x.unit = UnitRef::Capsule(id);
                        match &b.corner {
                            // A dedicated Corner unit follows the new width.
                            CornerStyle::Unit(UnitRef::Grid(c)) if c.cols != rows => match resized(c, rows, rows) {
                                Ok(c) => {
                                    x.corner = CornerStyle::Unit(UnitRef::Grid(c));
                                    Ok(x)
                                }
                                Err(e) => Err(BorderError::Core(e.to_string())),
                            },
                            _ => Ok(x),
                        }
                    }
                    None => match b.unit.resolve(&design) {
                        Ok(g) => {
                            let mut g = g.clone();
                            g.border = knotwork_core::Border::Closed;
                            edit(&|x| x.unit = UnitRef::Grid(g.clone()))
                        }
                        Err(e) => Err(BorderError::Core(e.to_string())),
                    },
                };
                set(self, after, Msg::new("history-border-unit-source"))
            }
            BorderAction::Corner(c) => set(
                self,
                edit(&|x| x.corner = c.style(n, Some(&b.corner))),
                Msg::new("history-border-corner").arg("corner", c.key()),
            ),
            BorderAction::Fit(f) => set(self, edit(&|x| x.fit = f), Msg::new("history-border-fit")),
            BorderAction::Repeats(r) => {
                if r == Some(0) {
                    self.refuse_border(&BorderError::Range);
                    return false;
                }
                set(self, edit(&|x| x.repeats = r), Msg::new("history-border-repeats").arg("n", r.unwrap_or(0)))
            }
            BorderAction::End(at_end, k) => set(
                self,
                edit(&|x| if at_end { x.terminations.1 = k.clone() } else { x.terminations.0 = k.clone() }),
                Msg::new("history-border-end"),
            ),
            BorderAction::UnitBreak(part, p, reverse) => {
                let Some(g) = part_grid(&design, part) else { return false };
                let next = super::grid_tool::cycle(g.break_at(p), reverse);
                let Ok(op) = unit_breaks_op(&design, part, &[(p, next)]) else { return false };
                !op.is_noop() && self.commit(op, Msg::new("history-border-unit"), now_ms)
            }
            BorderAction::UnitMask(part, c) => {
                let Some(g) = part_grid(&design, part) else { return false };
                let on = !g.masks.contains(&c);
                let Ok(op) = unit_masks_op(&design, part, &[c], on) else { return false };
                !op.is_noop() && self.commit(op, Msg::new("history-border-mask"), now_ms)
            }
            BorderAction::ClearUnit(part) => match clear_unit_op(&design, part) {
                Some(op) => self.commit(op, Msg::new("history-border-clear"), now_ms),
                None => false,
            },
            BorderAction::DrawPath(closed) => {
                self.editor.path_draw = Some(PathDraw { closed, points: Vec::new() });
                self.editor.context = None;
                self.announce(t("a11y-path-started"));
                false
            }
            BorderAction::FinishPath => self.finish_path(now_ms),
            BorderAction::CancelPath => {
                if self.editor.path_draw.take().is_some() {
                    self.announce(t("a11y-path-cancelled"));
                }
                false
            }
            BorderAction::UndoPoint => {
                if let Some(d) = self.editor.path_draw.as_mut()
                    && d.points.pop().is_some()
                {
                    let n = d.points.len();
                    self.announce(tf("a11y-path-point", &[("n", n.into())]));
                }
                false
            }
        }
    }

    /// The drawn path becomes the Border's (one undo entry; the repeat count
    /// goes back to the best fit).
    fn finish_path(&mut self, now_ms: f64) -> bool {
        let Some(draw) = self.editor.path_draw.clone() else { return false };
        let design = self.doc.design().clone();
        let Some(b) = design.as_border() else {
            self.editor.path_draw = None;
            return false;
        };
        let after = draw.path().map(|p| BorderSource { path: p, repeats: None, ..b.clone() });
        match after.and_then(|a| source_op(&design, a)) {
            Ok(op) => {
                self.editor.path_draw = None;
                self.commit(op, crate::i18n::Msg::new("history-border-path"), now_ms)
            }
            Err(e) => {
                self.refuse_border(&e);
                false
            }
        }
    }

    /// A canvas point (list mm) in Border cells.
    fn cells_of(&self, mm: super::geometry::P2) -> Option<[f64; 2]> {
        let cell =
            self.editor.sites.as_deref().map(|s| s.cell_mm).or_else(|| super::wizards::cell_mm(&self.doc.document))?;
        let o = self.editor.list_offset;
        Some([(mm.x - o.x) / cell, (mm.y - o.y) / cell])
    }

    /// The pointer while a path is drawn: a click adds a point (snapped to
    /// half cells; on the first point of a closed path it finishes), a
    /// right-click finishes; panning still works. `None` when not drawing.
    pub(super) fn path_input(&mut self, input: &super::grid_tool::Input, now_ms: f64) -> Option<bool> {
        use super::grid_tool::{Button, Input};
        self.editor.path_draw.as_ref()?;
        if matches!(self.editor.site_tool, super::sites::SiteTool::Panning { .. }) {
            return None;
        }
        match *input {
            Input::Move { mm, .. } => {
                self.editor.pointer_mm = Some(mm);
                Some(false)
            }
            Input::Down { button: Button::Middle, .. } => None,
            Input::Down { .. } if self.editor.space_held => None,
            Input::Down { button: Button::Secondary, .. } => Some(self.finish_path(now_ms)),
            Input::Down { mm, .. } => {
                let p = snap_cells(self.cells_of(mm)?);
                let draw = self.editor.path_draw.as_mut()?;
                if draw.closes_at(p) {
                    return Some(self.finish_path(now_ms));
                }
                if draw.add(p) {
                    let n = draw.points.len();
                    self.announce(crate::i18n::tf("a11y-path-point", &[("n", n.into())]));
                }
                Some(false)
            }
            Input::Leave => {
                self.editor.pointer_mm = None;
                Some(false)
            }
            Input::Up { .. } | Input::Cancel => Some(false),
        }
    }

    /// Keys while a path is drawn: Enter finishes, Escape abandons,
    /// Backspace/Delete removes the last point.
    pub(super) fn path_key(&mut self, key: super::state::KeyName, now_ms: f64) -> Option<bool> {
        use super::state::KeyName as K;
        self.editor.path_draw.as_ref()?;
        let a = match key {
            K::Enter => BorderAction::FinishPath,
            K::Escape => BorderAction::CancelPath,
            K::Backspace | K::Delete => BorderAction::UndoPoint,
            _ => return None,
        };
        self.border_action(a, now_ms);
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::doc::DocState;
    use crate::core::history::History;
    use crate::i18n::Msg;
    use knotwork_geom::Quantity;

    fn doc(spec: BorderSpec) -> Document {
        let mut d = spec.document().unwrap();
        d.style.cell = Quantity::mm(10.0);
        d
    }

    #[test]
    fn specs_build_every_path_kind_and_refuse_bad_sizes() {
        for kind in PathKind::ALL {
            for corner in CornerChoice::ALL {
                let s = BorderSpec { kind, corner, ..BorderSpec::default() };
                let d = s.design().unwrap_or_else(|e| panic!("{kind:?} {corner:?}: {e:?}"));
                assert!(!d.weave().unwrap().strands().is_empty());
            }
        }
        let bad = BorderSpec { unit_cols: 0, ..BorderSpec::default() };
        assert_eq!(bad.source().unwrap_err(), BorderError::Range);
        let bad = BorderSpec { kind: PathKind::Straight, length: -1.0, ..BorderSpec::default() };
        assert_eq!(bad.source().unwrap_err(), BorderError::Range);
        for e in [BorderError::Range, BorderError::FewPoints, BorderError::Core(String::new())] {
            assert!(e.message_id().starts_with("border-err-"));
        }
    }

    #[test]
    fn strip_map_reaches_every_repeat_and_unit_edits_propagate() {
        let mut ds = DocState::new(doc(BorderSpec { kind: PathKind::Straight, length: 12.0, ..BorderSpec::default() }));
        let map = strip_map(ds.design()).unwrap();
        // 6 Units of 2 × 2: each has 1 vertical-edge and 2 horizontal-edge interior Pivots... (x = 2, y odd; x odd, y = 2)
        let unit_pivots = GridSource::new(2, 2).user_pivots().count();
        assert_eq!(map.len(), 6 * unit_pivots);
        // The same local Pivot in repeat 0 and repeat 4.
        let (p0, p4) = (Pivot::new(2, 1), Pivot::new(2 + 16, 1));
        assert_eq!(map[&p0], map[&p4]);
        let before = ds.design().weave().unwrap().strands().len();
        let op = strip_breaks_op(ds.design(), &map, &[(p4, Break::Vertical)]);
        let mut h = History::default();
        h.dispatch(&mut ds, op, Msg::new("history-border-unit"), None, 0.0).unwrap();
        let after = ds.design().weave().unwrap();
        assert_eq!(strip_break(ds.design(), &map, p0), Break::Vertical, "every repeat shows it");
        assert_eq!(strip_breaks(ds.design(), &map).len(), 6);
        assert_ne!(after.strands().len(), before, "the Break changes the Strand count");
        h.undo(&mut ds).unwrap();
        assert_eq!(strip_break(ds.design(), &map, p0), Break::None);
        // Unmapped (joint) Pivots are skipped.
        assert!(strip_breaks_op(ds.design(), &map, &[(Pivot::new(4, 1), Break::Vertical)]).is_noop());
    }

    #[test]
    fn corner_units_map_mirrored_at_left_turns_and_masks_round_trip() {
        let spec = BorderSpec { corner: CornerChoice::Unit, ..BorderSpec::default() };
        let mut d = doc(spec);
        let map = strip_map(&d.design).unwrap();
        assert!(map.values().any(|(p, _)| *p == UnitPart::Corner));
        let local = Pivot::new(1, 2);
        let op = unit_breaks_op(&d.design, UnitPart::Corner, &[(local, Break::Vertical)]).unwrap();
        let orig = d.clone();
        op.apply(&mut d).unwrap();
        let shown: Vec<_> = strip_breaks(&d.design, &map);
        assert_eq!(shown.len(), 4, "four corners show the Corner unit's Break: {shown:?}");
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, orig);
        let m = unit_masks_op(&d.design, UnitPart::Unit, &[Cell::new(0, 0)], true).unwrap();
        m.apply(&mut d).unwrap();
        assert!(part_grid(&d.design, UnitPart::Unit).unwrap().masks.contains(&Cell::new(0, 0)));
        assert!(clear_unit_op(&d.design, UnitPart::Unit).is_some());
        m.invert().apply(&mut d).unwrap();
        assert_eq!(d, orig);
        // Left turns (a square drawn counter-clockwise on screen) mirror the
        // Corner unit top to bottom: its (2, 1) shows at strip y = 3.
        let ccw = Design::border(BorderSource {
            corner: CornerStyle::Unit(UnitRef::Grid(GridSource::new(2, 2))),
            ..BorderSource::new(
                BorderPath::Closed(vec![[0.0, 0.0], [0.0, 12.0], [12.0, 12.0], [12.0, 0.0]]),
                GridSource::new(2, 2),
            )
        });
        let m = strip_map(&ccw).unwrap();
        let corner_at: Vec<Pivot> =
            m.iter().filter(|(_, v)| **v == (UnitPart::Corner, Pivot::new(2, 1))).map(|(k, _)| *k).collect();
        assert_eq!(corner_at.len(), 4);
        assert!(corner_at.iter().all(|p| p.y == 3), "{corner_at:?}");
    }

    #[test]
    fn settings_ops_round_trip_and_capsule_units_edit_the_library() {
        let mut d = doc(BorderSpec::default());
        let orig = d.clone();
        let b = d.design.as_border().unwrap().clone();
        let bigger = with_unit_size(&d.design, &b, 3, 3).unwrap();
        let op = source_op(&d.design, bigger).unwrap();
        op.apply(&mut d).unwrap();
        assert_eq!(part_grid(&d.design, UnitPart::Unit).unwrap().cols, 3);
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, orig);
        assert_eq!(with_unit_size(&d.design, &b, 0, 2).unwrap_err(), BorderError::Range);
        // A Capsule Unit: the edit lands in the library.
        let mut c = d.clone();
        c.design.capsule_library.push(knotwork_core::Capsule::new("u", Design::grid(GridSource::new(2, 2))));
        let mut bb = b.clone();
        bb.unit = UnitRef::Capsule("u".into());
        source_op(&c.design, bb).unwrap().apply(&mut c).unwrap();
        assert_eq!(part_capsule(&c.design, UnitPart::Unit), Some("u"));
        unit_breaks_op(&c.design, UnitPart::Unit, &[(Pivot::new(2, 1), Break::Horizontal)])
            .unwrap()
            .apply(&mut c)
            .unwrap();
        assert_eq!(c.design.capsule_library[0].design.as_grid().unwrap().break_at(Pivot::new(2, 1)), Break::Horizontal);
    }

    #[test]
    fn fit_candidates_in_mm_and_fit_to_length() {
        let d = doc(BorderSpec { kind: PathKind::Straight, length: 25.0, ..BorderSpec::default() });
        let rows = fit_rows(&d);
        assert!(!rows.is_empty());
        // 25 cells of 2-cell Units: 12 (+4.2 %) and 13 (−3.8 %) within ±5 %; best first.
        assert_eq!(rows[0].repeats, 13);
        assert!(rows.iter().any(|r| r.repeats == 12));
        assert!((rows[0].length_mm - 250.0).abs() < 1e-9);
        assert!((rows[0].unit_mm - 250.0 / 13.0).abs() < 1e-6, "{:?}", rows[0]);
        // Fit to length: 305 mm with 5 mm excluded → 300 mm at 10 mm cells = 15 Units.
        let input = LengthInput { target_mm: 305.0, excluded_mm: 5.0, stretch_pct: 5.0 };
        let fits = fit_length(&d, &input);
        assert_eq!((fits[0].repeats, fits[0].stretch_pct), (15, 0.0));
        let op = length_fit_op(&d, &fits[0], &input).unwrap();
        let mut d2 = d.clone();
        op.apply(&mut d2).unwrap();
        let b = d2.design.as_border().unwrap();
        assert_eq!(b.repeats, Some(15));
        assert!((b.path.length() - 30.0).abs() < 1e-9);
        // A rectangle keeps its corners' share.
        let r = doc(BorderSpec::default());
        assert!(!fit_length(&r, &LengthInput { target_mm: 600.0, excluded_mm: 0.0, stretch_pct: 5.0 }).is_empty());
    }

    #[test]
    fn drawn_paths_snap_close_and_scale() {
        let mut p = PathDraw { closed: true, points: Vec::new() };
        assert!(p.add(snap_cells([0.2, 0.1])));
        assert!(!p.add([0.1, 0.0]), "too close to the last point");
        assert!(p.add([10.0, 0.0]));
        assert_eq!(p.path().unwrap_err(), BorderError::FewPoints);
        assert!(p.add([5.0, 8.0]));
        assert!(p.closes_at([0.3, 0.2]));
        assert!(matches!(p.path().unwrap(), BorderPath::Closed(v) if v.len() == 3));
        let s = scaled_path(&BorderPath::Rectangle { w: 10.0, h: 5.0 }, 60.0).unwrap();
        assert!((s.length() - 60.0).abs() < 1e-9);
        assert_eq!(snap_cells([1.26, -0.24]), [1.5, 0.0]);
    }

    use crate::core::edit_session::{Phase, PointerEv};
    use crate::core::geometry::{P2, RectMm};
    use crate::core::grid_tool::{Button, Mods, PointerKind};
    use crate::core::sites::Sites;
    use crate::core::state::{Action, KeyName, Session};

    /// A session on `d` with its sites published as the editor does after a
    /// derivation (10 mm cells, list offset 5 mm).
    fn session(d: Document) -> Session {
        let mut s = Session::new(d);
        refresh(&mut s);
        s.editor.viewport.size_px = P2::new(1000.0, 700.0);
        s.editor.viewport.fit(RectMm { x0: 0.0, y0: 0.0, x1: 300.0, y1: 200.0 });
        s
    }

    fn refresh(s: &mut Session) {
        let knot = s.doc.design().weave().unwrap();
        s.editor.list_offset = P2::new(5.0, 5.0);
        let sites = Sites::build(s.doc.design(), 10.0, P2::new(5.0, 5.0), Some(&knot));
        s.publish_sites(sites);
    }

    fn click(s: &mut Session, at: P2, button: Button, t: f64) -> bool {
        let px = s.editor.viewport.mm_to_px(at);
        let ev = |phase| PointerEv { id: 1, kind: PointerKind::Mouse, phase, px, mods: Mods::default(), t_ms: t };
        let a = s.pointer_event(ev(Phase::Down(button)), None, None, t).changed;
        let b = s.pointer_event(ev(Phase::Up), None, None, t + 30.0).changed;
        a || b
    }

    #[test]
    fn border_sites_sit_on_the_embedded_crossings() {
        for spec in [
            BorderSpec { kind: PathKind::Straight, ..BorderSpec::default() },
            BorderSpec::default(),
            BorderSpec { corner: CornerChoice::Unit, ..BorderSpec::default() },
            BorderSpec { kind: PathKind::Closed, corner: CornerChoice::Bend, ..BorderSpec::default() },
        ] {
            let d = spec.design().unwrap();
            let knot = d.weave().unwrap();
            let sites = Sites::build(&d, 10.0, P2::default(), Some(&knot)).unwrap();
            let emb = knotwork_geom::embed(&d, &knot, 10.0, 0.5).unwrap();
            let sc = knot.scaffold();
            let mut checked = 0;
            for e in sc.edges() {
                let knotwork_core::Origin::Pivot(q) = sc.edge_origin(e) else { continue };
                let Some(at) = sites.pos(q) else { continue };
                let m = emb.edge_mid[e.0 as usize];
                assert!(at.dist(P2::new(m.x, m.y)) < 1e-6, "{spec:?} {q:?}");
                checked += 1;
            }
            assert_eq!(checked, sites.sites.len(), "{spec:?}: every site is an edge's midpoint");
            // Without the Knot the sites lie on the strip mapped along the path.
            let rough = Sites::build(&d, 10.0, P2::default(), None).unwrap();
            for (a, b) in sites.sites.iter().zip(&rough.sites) {
                assert!(a.at.dist(b.at) < 6.0, "{spec:?}: {:?} {:?} {:?}", a.pivot, a.at, b.at);
            }
        }
    }

    #[test]
    fn a_canvas_tap_edits_the_unit_through_any_repeat() {
        let mut s = session(doc(BorderSpec { kind: PathKind::Straight, length: 12.0, ..BorderSpec::default() }));
        let p = Pivot::new(2 + 16, 1);
        let at = s.editor.sites.as_ref().unwrap().pos(p).unwrap();
        assert!(s.user_pivot(p) && !s.user_pivot(Pivot::new(4, 1)), "joints are not editable");
        assert!(click(&mut s, at, Button::Primary, 0.0));
        assert_eq!(s.break_of(p), Break::Horizontal);
        assert_eq!(s.break_of(Pivot::new(2, 1)), Break::Horizontal, "the first repeat follows");
        assert_eq!(part_grid(s.doc.design(), UnitPart::Unit).unwrap().break_at(Pivot::new(2, 1)), Break::Horizontal);
        assert_eq!(s.history.entries().len(), 1);
        // Keyboard: V at the cursor (moved onto another repeat's site).
        s.editor.cursor = crate::core::cursor::PivotCursor { pivot: Pivot::new(2 + 8, 3), goal_x: 10 };
        s.key(KeyName::Char('v'), Mods::default(), None, 100.0);
        assert_eq!(part_grid(s.doc.design(), UnitPart::Unit).unwrap().break_at(Pivot::new(2, 3)), Break::Vertical);
        // Right-click on a Pivot with a Break clears it.
        refresh(&mut s);
        assert!(click(&mut s, at, Button::Secondary, 200.0));
        assert_eq!(s.break_of(p), Break::None);
        // Clear Breaks clears the Unit; undo restores.
        assert!(s.act(Action::ClearBreaks, None, 300.0));
        assert!(part_grid(s.doc.design(), UnitPart::Unit).unwrap().breaks.is_empty());
        s.act(Action::Undo, None, 400.0);
        assert_eq!(part_grid(s.doc.design(), UnitPart::Unit).unwrap().breaks.len(), 1);
    }

    #[test]
    fn border_actions_are_one_undo_entry_each() {
        let mut s = session(doc(BorderSpec::default()));
        let start = s.doc.document.clone();
        let steps = [
            BorderAction::UnitSize(3, 2),
            BorderAction::Corner(CornerChoice::Unit),
            BorderAction::UnitBreak(UnitPart::Corner, Pivot::new(1, 2), false),
            BorderAction::UnitMask(UnitPart::Unit, Cell::new(0, 0)),
            BorderAction::Fit(FitPolicy::Spacer),
            BorderAction::Repeats(Some(20)),
            BorderAction::Path(BorderPath::Rectangle { w: 20.0, h: 12.0 }),
        ];
        for (i, a) in steps.iter().enumerate() {
            assert!(s.act(Action::Border(a.clone()), None, i as f64 * 1000.0), "{a:?}");
            assert_eq!(s.history.entries().len(), i + 1, "{a:?}");
        }
        let b = s.doc.design().as_border().unwrap().clone();
        assert_eq!((b.repeats, b.fit), (Some(20), FitPolicy::Spacer));
        assert!(matches!(b.corner, CornerStyle::Unit(_)));
        // Refused: no repeat, a too-large Unit; nothing recorded.
        assert!(!s.act(Action::Border(BorderAction::Repeats(Some(0))), None, 9000.0));
        assert!(!s.act(Action::Border(BorderAction::UnitSize(99, 2)), None, 9000.0));
        assert!(s.ui.notice.is_some());
        assert_eq!(s.history.entries().len(), steps.len());
        s.act(Action::Jump(0), None, 10_000.0);
        assert_eq!(s.doc.document, start);
        // Open-path ends.
        let mut s = session(doc(BorderSpec { kind: PathKind::Straight, ..BorderSpec::default() }));
        assert!(s.act(Action::Border(BorderAction::End(true, Some(TerminationKind::Loop))), None, 0.0));
        assert_eq!(s.doc.design().as_border().unwrap().terminations.1, Some(TerminationKind::Loop));
        assert!(!s.doc.design().weave().unwrap().validity().is_closed());
    }

    #[test]
    fn a_path_drawn_on_the_canvas_becomes_the_border_in_one_step() {
        let mut s = session(doc(BorderSpec { kind: PathKind::Closed, ..BorderSpec::default() }));
        s.act(Action::Border(BorderAction::DrawPath(true)), None, 0.0);
        // Points in cells → list mm: cell 10 mm, offset 5 mm.
        let mm = |x: f64, y: f64| P2::new(x * 10.0 + 5.0, y * 10.0 + 5.0);
        for (i, (x, y)) in [(0.0, 0.0), (20.2, 0.1), (20.0, 14.0), (0.0, 14.0)].into_iter().enumerate() {
            assert!(!click(&mut s, mm(x, y), Button::Primary, i as f64 * 100.0));
        }
        assert_eq!(s.editor.path_draw.as_ref().unwrap().points[1], [20.0, 0.0], "snapped to half cells");
        s.key(KeyName::Backspace, Mods::default(), None, 500.0);
        assert_eq!(s.editor.path_draw.as_ref().unwrap().points.len(), 3);
        assert!(!click(&mut s, mm(0.0, 14.0), Button::Primary, 600.0));
        // Clicking the first point closes the path: one undo entry.
        assert!(click(&mut s, mm(0.1, 0.1), Button::Primary, 700.0));
        assert!(s.editor.path_draw.is_none());
        let b = s.doc.design().as_border().unwrap();
        assert!(matches!(&b.path, BorderPath::Closed(v) if v.len() == 4));
        assert_eq!(s.history.entries().len(), 1);
        // Too few points: refused with a notice, still drawing; Esc abandons.
        s.act(Action::Border(BorderAction::DrawPath(false)), None, 800.0);
        click(&mut s, mm(1.0, 1.0), Button::Primary, 900.0);
        assert!(!s.key(KeyName::Enter, Mods::default(), None, 1000.0) || s.editor.path_draw.is_some());
        assert!(s.ui.notice.is_some());
        s.key(KeyName::Escape, Mods::default(), None, 1100.0);
        assert!(s.editor.path_draw.is_none());
        assert_eq!(s.history.entries().len(), 1);
    }
}
