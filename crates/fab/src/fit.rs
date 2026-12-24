//! Fit-to-length and fit-to-field: the millimetre layer over `knotwork-core`'s
//! integer candidates.
//!
//! Both functions are pure arithmetic over Source parameters: no Scene, no
//! Design. Values are exact; [`LengthFit::rounded`] and [`FieldFit::rounded`]
//! give the 0.1 mm figures a UI shows.

use alloc::string::String;
use alloc::vec::Vec;

use knotwork_core::FitCandidate;
use knotwork_geom::Quantity;
use knotwork_geom::kurbo::Size;

/// The default stretch tolerance of [`fit_to_length`] in percent (±5 %).
pub const DEFAULT_STRETCH_PCT: f64 = 5.0;

/// Rounds to 0.1 mm (display precision).
pub fn round_tenth(mm: f64) -> f64 {
    libm::round(mm * 10.0) / 10.0
}

/// A length of the target that the knotwork must not cover (a buckle, holes).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Exclusion {
    /// What it is (`"buckle"`); informational.
    pub label: String,
    /// Its length along the target, mm.
    pub length_mm: f64,
}

/// The repeating element of a Border in cells and its nominal size.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UnitRepeat {
    /// Cells per Unit along the path (≥ 1).
    pub cells_per_repeat: u32,
    /// The Unit's nominal length, mm (`cells_per_repeat × nominal cell`).
    pub repeat_nominal_mm: f64,
    /// Cells per Corner unit along the path (0 without Corner units).
    pub corner_cells: u32,
}

impl UnitRepeat {
    /// The nominal cell pitch, mm.
    pub fn nominal_cell_mm(&self) -> f64 {
        self.repeat_nominal_mm / f64::from(self.cells_per_repeat.max(1))
    }
}

/// One way to fill a target length.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LengthFit {
    /// Number of Units.
    pub repeats: u32,
    /// Corner units (from the candidate).
    pub corner_count: u32,
    /// The cell pitch that realises this fit, mm.
    pub cell_mm: f64,
    /// Length of the knotwork itself (Units and Corner units, without the
    /// spacer and the exclusions), mm.
    pub resulting_mm: f64,
    /// Cell stretch against the nominal cell, percent (0 for spacer fits).
    pub stretch_pct: f64,
    /// The spacer left at the end when the cell keeps its nominal pitch.
    pub spacer_mm: Option<f64>,
    /// `|knotwork − usable length|`: 0 for stretch fits, the spacer otherwise.
    pub closes_within_mm: f64,
}

impl LengthFit {
    /// The same fit with every length rounded to 0.1 mm and the stretch to
    /// 0.1 %, for display.
    pub fn rounded(&self) -> LengthFit {
        LengthFit {
            cell_mm: round_tenth(self.cell_mm),
            resulting_mm: round_tenth(self.resulting_mm),
            stretch_pct: round_tenth(self.stretch_pct),
            spacer_mm: self.spacer_mm.map(round_tenth),
            closes_within_mm: round_tenth(self.closes_within_mm),
            ..*self
        }
    }
}

/// Converts Border candidates to millimetres.
///
/// `L_u = target − Σ exclusions`. For each repeat count `n` (the candidates'
/// plus the nearest counts below and above nominal, so at least two come
/// back when any exist): `cell = L_u / (n·cells_per_repeat + corners·corner_cells)`
/// and `stretch = cell / nominal_cell − 1`. A fit with `|stretch| ≤
/// stretch_pct` is a stretch fit; otherwise, when the nominal cell leaves a
/// positive spacer shorter than one repeat, a spacer fit; else it is dropped.
/// Sorted: stretch fits by `|stretch|` then `n`, then spacer fits by spacer.
///
/// ```
/// use knotwork_core::{FitPolicy, fit_border};
/// use knotwork_fab::{UnitRepeat, fit_to_length};
/// let unit = UnitRepeat { cells_per_repeat: 2, repeat_nominal_mm: 25.0, corner_cells: 0 };
/// let c = fit_border(300.0, 25.0, 0.0, 0, FitPolicy::default());
/// let fits = fit_to_length(300.0, &[], &unit, &c, 5.0);
/// assert_eq!((fits[0].repeats, fits[0].cell_mm, fits[0].stretch_pct), (12, 12.5, 0.0));
/// ```
pub fn fit_to_length(
    target_mm: f64,
    exclusions: &[Exclusion],
    unit: &UnitRepeat,
    candidates: &[FitCandidate],
    stretch_pct: f64,
) -> Vec<LengthFit> {
    let mut out: Vec<LengthFit> = Vec::new();
    let excluded: f64 = exclusions.iter().map(|e| e.length_mm.max(0.0)).sum();
    let usable = target_mm - excluded;
    let nominal = unit.nominal_cell_mm();
    if !(usable.is_finite() && nominal.is_finite()) || usable <= 0.0 || nominal <= 0.0 || unit.cells_per_repeat == 0 {
        return out;
    }
    let tol = if stretch_pct.is_finite() { stretch_pct.abs() } else { DEFAULT_STRETCH_PCT };
    let corners = candidates.first().map_or(0, |c| c.corner_count);
    let corner_mm = f64::from(corners) * f64::from(unit.corner_cells) * nominal;
    let ratio = (usable - corner_mm) / unit.repeat_nominal_mm;
    let mut ns: Vec<(u32, u32)> = candidates.iter().map(|c| (c.repeats, c.corner_count)).collect();
    if ratio.is_finite() && ratio > 0.0 {
        for n in [libm::floor(ratio), libm::ceil(ratio)] {
            if n >= 1.0 && n <= f64::from(u32::MAX) {
                ns.push((n as u32, corners));
            }
        }
    }
    ns.sort_unstable();
    ns.dedup();
    for (n, k) in ns {
        if n == 0 {
            continue;
        }
        let cells = f64::from(n) * f64::from(unit.cells_per_repeat) + f64::from(k) * f64::from(unit.corner_cells);
        let cell = usable / cells;
        let stretch = (cell / nominal - 1.0) * 100.0;
        let stretch = if stretch.abs() < 1e-9 { 0.0 } else { stretch };
        if stretch.abs() <= tol + 1e-9 {
            out.push(LengthFit {
                repeats: n,
                corner_count: k,
                cell_mm: cell,
                resulting_mm: cells * cell,
                stretch_pct: stretch,
                spacer_mm: None,
                closes_within_mm: (cells * cell - usable).abs(),
            });
        } else {
            let knotwork = cells * nominal;
            let spacer = usable - knotwork;
            if spacer > 0.0 && spacer < unit.repeat_nominal_mm {
                out.push(LengthFit {
                    repeats: n,
                    corner_count: k,
                    cell_mm: nominal,
                    resulting_mm: knotwork,
                    stretch_pct: 0.0,
                    spacer_mm: Some(spacer),
                    closes_within_mm: spacer,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        a.spacer_mm
            .is_some()
            .cmp(&b.spacer_mm.is_some())
            .then(a.stretch_pct.abs().total_cmp(&b.stretch_pct.abs()))
            .then(a.spacer_mm.unwrap_or(0.0).total_cmp(&b.spacer_mm.unwrap_or(0.0)))
            .then(a.repeats.cmp(&b.repeats))
    });
    out
}

/// How the cell pitch of a field fit is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum CellRule {
    /// The cell is fixed: a Width in mm over the Style's cell ratio
    /// (`cell = width / ratio`), or a cell typed by the user.
    Fixed {
        /// Cell pitch, mm.
        cell_mm: f64,
    },
    /// The Width is absolute, so the cell is free: each candidate gets the
    /// largest cell that fits the field.
    Fill,
}

impl CellRule {
    /// The rule for a requested ribbon Width `width_mm` and the Style's
    /// Width quantity: a cell ratio `r` fixes `cell = width_mm / r`; any
    /// absolute Width leaves the cell free ([`CellRule::Fill`]).
    pub fn from_width(width_mm: f64, style_width: Quantity) -> CellRule {
        match style_width.unit {
            knotwork_geom::Unit::CellRatio if style_width.value > 0.0 => {
                CellRule::Fixed { cell_mm: width_mm / style_width.value }
            }
            _ => CellRule::Fill,
        }
    }
}

/// One Grid that fits a field.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FieldFit {
    /// Columns.
    pub cols: u32,
    /// Rows.
    pub rows: u32,
    /// Cell pitch, mm.
    pub cell_mm: f64,
    /// `(cols, rows) × cell`, mm.
    pub resulting: Size,
    /// Available area (field − 2·margin) minus `resulting`, mm (never negative).
    pub slack: Size,
}

impl FieldFit {
    /// The same fit with every length rounded to 0.1 mm.
    pub fn rounded(&self) -> FieldFit {
        FieldFit {
            cell_mm: round_tenth(self.cell_mm),
            resulting: Size::new(round_tenth(self.resulting.width), round_tenth(self.resulting.height)),
            slack: Size::new(round_tenth(self.slack.width), round_tenth(self.slack.height)),
            ..*self
        }
    }
}

/// Sizes Grid candidates `(cols, rows)` in a field:
/// `avail = field − 2·margin`; the cell per [`CellRule`]; `resulting = (cols,
/// rows) × cell`; candidates that overflow (negative slack) are dropped.
/// Sorted by total slack (least first), then by `cols`, `rows`. Changing the
/// margin later only rescales the cell; the Design is untouched.
pub fn fit_to_field(field: Size, margin_mm: f64, cell: CellRule, candidates: &[(u32, u32)]) -> Vec<FieldFit> {
    let mut out = Vec::new();
    let avail = Size::new(field.width - 2.0 * margin_mm, field.height - 2.0 * margin_mm);
    if !(avail.width.is_finite() && avail.height.is_finite()) || avail.width <= 0.0 || avail.height <= 0.0 {
        return out;
    }
    let eps = 1e-9;
    for &(cols, rows) in candidates {
        if cols == 0 || rows == 0 {
            continue;
        }
        let (c, r) = (f64::from(cols), f64::from(rows));
        let cell_mm = match cell {
            CellRule::Fixed { cell_mm } => cell_mm,
            CellRule::Fill => (avail.width / c).min(avail.height / r),
        };
        if !(cell_mm.is_finite() && cell_mm > 0.0) {
            continue;
        }
        let resulting = Size::new(c * cell_mm, r * cell_mm);
        let slack = Size::new(avail.width - resulting.width, avail.height - resulting.height);
        if slack.width < -eps || slack.height < -eps {
            continue;
        }
        let slack = Size::new(slack.width.max(0.0), slack.height.max(0.0));
        out.push(FieldFit { cols, rows, cell_mm, resulting, slack });
    }
    out.sort_by(|a, b| {
        (a.slack.width + a.slack.height)
            .total_cmp(&(b.slack.width + b.slack.height))
            .then(a.cols.cmp(&b.cols))
            .then(a.rows.cmp(&b.rows))
    });
    out
}

/// The largest Grid of `cell_mm` cells that fits a field inside the margin:
/// `(⌊avail.w / cell⌋, ⌊avail.h / cell⌋)`; `(0, 0)` when nothing fits.
pub fn max_cells(field: Size, margin_mm: f64, cell_mm: f64) -> (u32, u32) {
    let fit = |avail: f64| {
        let n = libm::floor(avail / cell_mm + 1e-9);
        if n.is_finite() && n >= 1.0 { n.min(f64::from(u32::MAX)) as u32 } else { 0 }
    };
    if !(cell_mm.is_finite() && cell_mm > 0.0) {
        return (0, 0);
    }
    (fit(field.width - 2.0 * margin_mm), fit(field.height - 2.0 * margin_mm))
}
