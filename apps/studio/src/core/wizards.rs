//! The wizards: fit-to-field and
//! fit-to-length over `knotwork-core`'s candidates and `knotwork-fab`'s millimetre
//! layer, each applied as one undo step; the pencil-offset calibration and
//! the tear-test record that store a calibrated user Material. Pure.

use knotwork_core::{Anchor, Half};
use knotwork_fab::{
    CellRule, FieldFit, GradedField, Material, MaterialPatch, Protocol, TearBridge, TearOutcome, TearRecord, TestedBy,
};
use knotwork_format::Document;
use knotwork_geom::kurbo::Size;
use knotwork_geom::{Quantity, UnitContext, resolve};

use super::ops::Op;
use super::quantity::{NumLocale, parse_number};
use crate::i18n::Msg;

/// The cell pitch of a Document in mm, if it resolves.
pub fn cell_mm(doc: &Document) -> Option<f64> {
    resolve(doc.style.cell, &UnitContext::default()).ok().filter(|c| c.is_finite() && *c > 0.0)
}

// ───────────────────────────── fit to field ─────────────────────────────

/// What the fit-to-field wizard asks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldInput {
    /// Field width, mm.
    pub w_mm: f64,
    /// Field height, mm.
    pub h_mm: f64,
    /// Margin on every side, mm.
    pub margin_mm: f64,
    /// Keep the current cell pitch (only the cell counts change).
    pub keep_cell: bool,
}

/// `(cols, rows)` candidates near the current Grid and the field's aspect:
/// the current counts, and for column counts around the current one the row
/// counts on either side of the aspect ratio.
pub fn field_candidates(cols: u32, rows: u32, input: &FieldInput) -> Vec<(u32, u32)> {
    let aw = input.w_mm - 2.0 * input.margin_mm;
    let ah = input.h_mm - 2.0 * input.margin_mm;
    let mut out = vec![(cols, rows)];
    if aw > 0.0 && ah > 0.0 {
        let lo = cols.saturating_sub(4).max(1);
        for c in lo..=(cols + 4).min(200) {
            let r = f64::from(c) * ah / aw;
            for r in [r.floor(), r.ceil()] {
                if (1.0..=200.0).contains(&r) {
                    out.push((c, r as u32));
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The fits of a field: with `keep_cell` the
/// largest Grid of the current cell that fits; otherwise every candidate
/// with the largest cell that fits. Best first, at most `max`.
pub fn fit_field(doc: &Document, input: &FieldInput, max: usize) -> Vec<FieldFit> {
    let Some(g) = doc.design.as_grid() else { return Vec::new() };
    let field = Size::new(input.w_mm, input.h_mm);
    let cell = cell_mm(doc).unwrap_or(10.0);
    let (rule, cands) = if input.keep_cell {
        let (c, r) = knotwork_fab::max_cells(field, input.margin_mm, cell);
        let mut cands = vec![(c.min(200), r.min(200))];
        cands.retain(|(c, r)| *c > 0 && *r > 0);
        (CellRule::Fixed { cell_mm: cell }, cands)
    } else {
        (CellRule::Fill, field_candidates(g.cols, g.cell_rows(), input))
    };
    let mut fits = knotwork_fab::fit_to_field(field, input.margin_mm, rule, &cands);
    fits.truncate(max);
    fits
}

/// The one undo step of a fit: Resize (keeping Breaks, at `anchor`) and the
/// cell pitch.
pub fn fit_op(doc: &Document, cols: u32, rows: Half, cell: f64, anchor: Anchor) -> Option<Op> {
    let g = doc.design.as_grid()?;
    let mut ops = Vec::new();
    if (g.cols, g.rows) != (cols, rows) {
        ops.push(Op::resize(&doc.design, cols, rows, anchor).ok()?);
    }
    let mut style = doc.style.clone();
    style.cell = Quantity::mm((cell * 1e6).round() / 1e6);
    if style != doc.style {
        ops.push(Op::SetStyle { before: Box::new(doc.style.clone()), after: Box::new(style) });
    }
    (!ops.is_empty()).then_some(Op::Batch(ops))
}

/// The undo step of a field fit, and its history label.
pub fn field_fit_op(doc: &Document, fit: &FieldFit, anchor: Anchor) -> Option<(Op, Msg)> {
    let op = fit_op(doc, fit.cols, Half::int(fit.rows), fit.cell_mm, anchor)?;
    let label = Msg::new("history-fit-field").arg("cols", fit.cols).arg("rows", fit.rows);
    Some((op, label))
}

// Fit to length works on Border Sources: `super::borders::fit_length`.

// ───────────────────────────── calibration ─────────────────────────────

/// Nominal side of the calibration square, mm.
pub const SQUARE_MM: f64 = 20.0;

/// Parses measurements typed in the UI locale, separated by spaces,
/// semicolons or new lines (and commas in a point locale).
pub fn parse_readings(text: &str, loc: NumLocale) -> Result<Vec<f64>, String> {
    let seps: &[char] = if loc == NumLocale::Point { &[' ', ';', '\n', '\t', ','] } else { &[' ', ';', '\n', '\t'] };
    text.split(seps)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let s = s.trim_end_matches("mm").trim();
            parse_number(s, loc).filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| s.to_string())
        })
        .collect()
}

/// Why a calibration produced nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum CalError {
    /// Fewer than three readings.
    TooFew,
    /// A reading did not parse (the text).
    Unreadable(String),
    /// The readings disagree by more than 0.2 mm.
    Spread,
    /// No Bridge survived the tear test.
    NoSurvivor,
}

impl CalError {
    /// The message id.
    pub fn message_id(&self) -> &'static str {
        match self {
            CalError::TooFew => "cal-err-too-few",
            CalError::Unreadable(_) => "cal-err-unreadable",
            CalError::Spread => "cal-err-spread",
            CalError::NoSurvivor => "cal-err-no-survivor",
        }
    }
}

/// The pencil offset from the readings (`(mean − 20) / 2`).
pub fn pencil_offset(text: &str, loc: NumLocale) -> Result<f64, CalError> {
    let r = parse_readings(text, loc).map_err(CalError::Unreadable)?;
    if r.len() < 3 {
        return Err(CalError::TooFew);
    }
    knotwork_fab::calibrate_pencil_offset(&r, SQUARE_MM).ok_or(CalError::Spread)
}

/// The id of a user copy of a Material (`user.pet_190`); user ids stay.
pub fn user_id(base: &str) -> String {
    if base.contains('.') { base.to_string() } else { format!("user.{base}") }
}

/// The user copy of `base` carrying a test record (`merge_material` for the
/// id and name, `record_test` for each value).
pub fn user_copy(base: &Material, records: &[(GradedField, f64)], tested_by: &TestedBy) -> Material {
    let patch = MaterialPatch {
        id: Some(user_id(&base.id)),
        label: Some(if base.id.contains('.') {
            base.label.to_string()
        } else {
            format!("{} ({})", base.label, tested_by.who)
        }),
        ..MaterialPatch::default()
    };
    let mut m = knotwork_fab::merge_material(base, &patch);
    for (field, value) in records {
        knotwork_fab::record_test(&mut m, *field, *value, tested_by.clone());
    }
    m
}

/// A test record for today.
pub fn tested_by(who: &str, date: &str, tool: &str, method: Protocol) -> TestedBy {
    TestedBy {
        who: if who.trim().is_empty() { "me".into() } else { who.trim().into() },
        date: date.into(),
        tool: tool.trim().into(),
        method,
        notes: String::new(),
    }
}

/// The pencil calibration stored on a user copy of `base`.
pub fn calibrate_pencil(base: &Material, offset_mm: f64, tb: &TestedBy) -> Material {
    user_copy(base, &[(GradedField::PencilOffset, (offset_mm * 1000.0).round() / 1000.0)], tb)
}

/// The tear test's coupon: Bridge widths × lengths, mm.
pub const COUPON_WIDTHS: [f64; 8] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0];
/// Bridge lengths of the coupon, mm.
pub const COUPON_LENGTHS: [f64; 4] = [5.0, 10.0, 20.0, 40.0];

/// The tear test record of a coupon grid (`survived[w][l]`).
pub fn tear_record(survived: &[[bool; 4]; 8]) -> TearRecord {
    let mut bridges = Vec::new();
    for (i, w) in COUPON_WIDTHS.iter().enumerate() {
        for (j, l) in COUPON_LENGTHS.iter().enumerate() {
            bridges.push(TearBridge { width_mm: *w, length_mm: *l, survived: survived[i][j] });
        }
    }
    TearRecord { bridges }
}

/// The tear test stored on a user copy of `base`: the minimum Bridge and the
/// maximum Bridge length (`tear_test_result`).
pub fn calibrate_tear(
    base: &Material,
    record: &TearRecord,
    tb: &TestedBy,
) -> Result<(Material, TearOutcome), CalError> {
    let out = knotwork_fab::tear_test_result(record).ok_or(CalError::NoSurvivor)?;
    let m = user_copy(
        base,
        &[(GradedField::MinBridge, out.min_bridge_mm), (GradedField::MaxBridgeLength, out.max_bridge_length_mm)],
        tb,
    );
    Ok((m, out))
}

/// The calibration square to cut: a 20.00 mm window in a 50 mm
/// frame, hairline red, 1 user unit = 1 mm.
pub fn test_square_svg() -> String {
    let w = 50.0;
    let a = (w - SQUARE_MM) / 2.0;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{w}mm\" viewBox=\"0 0 {w} {w}\">\
<path d=\"M0 0H{w}V{w}H0Z M{a} {a}H{b}V{b}H{a}Z\" fill=\"none\" stroke=\"#FF0000\" stroke-width=\"0.1\"/></svg>\n",
        b = a + SQUARE_MM
    )
}

/// `YYYY-MM-DD` of a Unix timestamp in ms (UTC).
pub fn iso_date(ms: u64) -> String {
    let days = (ms / 86_400_000) as i64;
    // Civil-from-days (H. Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The preset file name of a user Material (`user.pet_190.material.json`).
pub fn preset_filename(m: &Material) -> String {
    format!("{}.material.json", m.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::doc::DocState;
    use crate::core::history::History;
    use knotwork_core::{Break, Design, GridSource, Pivot};
    use knotwork_geom::Style;

    fn doc(cols: u32, rows: u32) -> Document {
        let mut d = Design::grid(GridSource::new(cols, rows));
        d.set_break(Pivot::new(2, 1), Break::Horizontal).unwrap();
        Document::new(d, Style { cell: Quantity::mm(10.0), ..Style::default() })
    }

    #[test]
    fn fit_to_field_offers_grids_and_applies_as_one_undo_step() {
        let mut ds = DocState::new(doc(4, 4));
        let input = FieldInput { w_mm: 200.0, h_mm: 100.0, margin_mm: 10.0, keep_cell: false };
        let fits = fit_field(&ds.document, &input, 6);
        assert!(!fits.is_empty());
        for f in &fits {
            assert!(f.resulting.width <= 180.0 + 1e-9 && f.resulting.height <= 80.0 + 1e-9, "{f:?}");
        }
        // The best fit fills the aspect (2.25 : 1): slack is small.
        let best = fits[0];
        assert!(best.slack.width + best.slack.height < 20.0, "{best:?}");
        let (op, label) = field_fit_op(&ds.document, &best, Anchor::TopLeft).unwrap();
        assert_eq!(label.id, "history-fit-field");
        let before = ds.document.clone();
        let mut h = History::default();
        h.dispatch(&mut ds, op, label, None, 0.0).unwrap();
        let g = ds.document.design.as_grid().unwrap();
        assert_eq!((g.cols, g.cell_rows()), (best.cols, best.rows));
        assert_eq!(g.break_at(Pivot::new(2, 1)), Break::Horizontal, "Breaks are kept");
        assert!((cell_mm(&ds.document).unwrap() - best.cell_mm).abs() < 1e-6);
        assert_eq!(h.entries().len(), 1);
        h.undo(&mut ds).unwrap();
        assert_eq!(ds.document, before);
        // Keeping the cell: the largest Grid of 10 mm cells in 180 × 80.
        let keep = fit_field(&before, &FieldInput { keep_cell: true, ..input }, 6);
        assert_eq!((keep[0].cols, keep[0].rows, keep[0].cell_mm), (18, 8, 10.0));
    }

    #[test]
    fn pencil_calibration_and_tear_test_store_a_user_material() {
        let base = knotwork_fab::shipped_material("pet_190").unwrap();
        assert_eq!(parse_readings("20,6 20,58; 20,62", NumLocale::CommaSpace).unwrap(), vec![20.6, 20.58, 20.62]);
        assert_eq!(parse_readings("20.6, 20.58 20.62mm", NumLocale::Point).unwrap().len(), 3);
        let off = pencil_offset("20.6 20.58 20.62", NumLocale::Point).unwrap();
        assert!((off - 0.3).abs() < 1e-9, "{off}");
        assert_eq!(pencil_offset("20.6 20.6", NumLocale::Point), Err(CalError::TooFew));
        assert_eq!(pencil_offset("20.1 20.6 20.6", NumLocale::Point), Err(CalError::Spread));
        assert!(matches!(pencil_offset("20.1 x 20.6", NumLocale::Point), Err(CalError::Unreadable(_))));
        let tb = tested_by("Réka", "2026-10-26", "0.5 mm pencil", Protocol::PencilTrace);
        let m = calibrate_pencil(base, off, &tb);
        assert_eq!(m.id, "user.pet_190");
        let p = m.pencil_offset_mm.as_ref().unwrap();
        assert_eq!((p.value, p.confidence), (0.3, knotwork_fab::Confidence::Supported));
        assert_eq!(p.tested_by.as_ref().unwrap().method, Protocol::PencilTrace);
        // The preset file round-trips.
        let bytes = crate::core::fab_export::material_preset_bytes(&m).unwrap();
        assert_eq!(crate::core::fab_export::material_from_bytes(&bytes).unwrap(), m);
        assert_eq!(preset_filename(&m), "user.pet_190.material.json");
        // Tear test: everything ≥ 1.0 mm survived; at 1.0 only the 10 mm one.
        let mut grid = [[false; 4]; 8];
        for (i, row) in grid.iter_mut().enumerate().skip(2) {
            *row = [true; 4];
            if i == 2 {
                *row = [true, true, false, false];
            }
        }
        let tb = tested_by("Réka", "2026-10-26", "roller", Protocol::TearTest);
        let (m2, out) = calibrate_tear(&m, &tear_record(&grid), &tb).unwrap();
        assert_eq!(m2.id, "user.pet_190", "a user copy is updated in place");
        assert!((out.min_bridge_mm - 1.25).abs() < 1e-9 && out.max_bridge_length_mm == 10.0);
        assert_eq!(m2.min_bridge_mm.as_ref().unwrap().value, 1.25);
        assert_eq!(m2.pencil_offset_mm, m.pencil_offset_mm, "earlier calibration kept");
        assert_eq!(calibrate_tear(&m, &tear_record(&[[false; 4]; 8]), &tb), Err(CalError::NoSurvivor));
        assert!(test_square_svg().contains("H35V35H15Z"));
        assert_eq!(iso_date(1_793_000_000_000), "2026-10-26");
    }
}
