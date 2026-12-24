//! Bead modes and word charts.
//!
//! Beads are charted on their own grid ([`crate::chart`] samples the Knot at
//! every bead centre with the same band rule as stitches):
//!
//! * **Peyote** — holes horizontal, beads in columns; odd columns sit half a
//!   bead lower ([`CellLayout::ColumnOffset`]); a worked row zig-zags.
//! * **Brick** — holes vertical, beads in rows; odd rows sit half a bead to
//!   the right ([`CellLayout::RowOffset`]).
//! * **Loom** — holes horizontal on the weft; rows and columns aligned.
//!
//! The default bead is a Delica 11/0 cylinder, 1.6 mm across and 1.3 mm along
//! its hole (confidence U): a bead lying with its hole horizontal
//! (peyote, loom) takes 1.3 × 1.6 mm, standing (brick) 1.6 × 1.3 mm.
//!
//! **Word charts** list every row as runs of key letters, `Row 1: 3 A, 2 B, …`,
//! in working order: beads top row first, odd rows left to right and even
//! rows right to left for peyote and brick (worked back and forth), every row
//! left to right on a loom; knitting from the bottom row, right-side (odd)
//! rows right to left and wrong-side rows left to right. Cross
//! stitch rows read top down, left to right, `-` for unstitched fabric.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::chart::{CellLayout, ChartMode, ChartModel, legend_lines};

/// The bead stitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BeadKind {
    /// Flat even-count peyote.
    Peyote,
    /// Brick stitch.
    Brick,
    /// Loom weaving.
    Loom,
}

impl BeadKind {
    /// The sample layout of this stitch.
    pub const fn layout(self) -> CellLayout {
        match self {
            BeadKind::Peyote => CellLayout::ColumnOffset,
            BeadKind::Brick => CellLayout::RowOffset,
            BeadKind::Loom => CellLayout::Grid,
        }
    }

    /// `peyote`, `brick`, `loom`.
    pub const fn name(self) -> &'static str {
        match self {
            BeadKind::Peyote => "peyote",
            BeadKind::Brick => "brick",
            BeadKind::Loom => "loom",
        }
    }
}

/// A bead stitch and bead size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeadSpec {
    /// Peyote, brick or loom.
    pub kind: BeadKind,
    /// Bead diameter, mm (Delica 11/0: 1.6, U).
    pub diameter_mm: f64,
    /// Bead length along the hole, mm (Delica 11/0: 1.3, U).
    pub length_mm: f64,
}

impl BeadSpec {
    /// Delica 11/0 cylinder beads in `kind`.
    pub const fn delica(kind: BeadKind) -> BeadSpec {
        BeadSpec { kind, diameter_mm: 1.6, length_mm: 1.3 }
    }

    /// Bead pitch `[across, down]` in mm for the stitch's bead orientation.
    pub fn pitch_mm(&self) -> [f64; 2] {
        match self.kind {
            BeadKind::Peyote | BeadKind::Loom => [self.length_mm, self.diameter_mm],
            BeadKind::Brick => [self.diameter_mm, self.length_mm],
        }
    }
}

/// The order rows are worked in: `(model row, right to left)` for word-chart
/// rows 1, 2, … (module docs).
pub fn word_rows(model: &ChartModel) -> Vec<(u32, bool)> {
    let n = model.rows_st;
    match &model.mode {
        ChartMode::Knit(_) => (0..n).map(|i| (n - 1 - i, i % 2 == 0)).collect(),
        ChartMode::Bead(b) if b.kind != BeadKind::Loom => (0..n).map(|i| (i, i % 2 == 1)).collect(),
        _ => (0..n).map(|i| (i, false)).collect(),
    }
}

/// The key letter at a sample (`-` for unstitched fabric).
fn key_at(model: &ChartModel, col: u32, row: u32) -> char {
    model.cell(col, row).map_or('-', |k| model.legend[k as usize].key)
}

/// A worked row as `(count, key)` runs.
pub fn row_runs(model: &ChartModel, row: u32, reversed: bool) -> Vec<(u32, char)> {
    let mut keys: Vec<char> = (0..model.cols_st).map(|c| key_at(model, c, row)).collect();
    if reversed {
        keys.reverse();
    }
    let mut runs: Vec<(u32, char)> = Vec::new();
    for k in keys {
        match runs.last_mut() {
            Some((n, last)) if *last == k => *n += 1,
            _ => runs.push((1, k)),
        }
    }
    runs
}

fn mm1(v: f64) -> String {
    format!("{:.1}", libm::round(v * 10.0) / 10.0)
}

/// The word chart (module docs): a header with size, reading order and key,
/// then one `Row n: …` line per row.
pub fn word_chart(model: &ChartModel) -> String {
    let mut s = format!("{}\n", model.title);
    let size = format!("finished {} × {} mm", mm1(model.finished_mm[0]), mm1(model.finished_mm[1]));
    let (what, reading) = match &model.mode {
        ChartMode::Cross => (
            format!("Cross stitch, {} × {} stitches, {size}", model.cols_st, model.rows_st),
            "Rows read top down, left to right; - is unstitched fabric.",
        ),
        ChartMode::Knit(g) => (
            format!(
                "Knitting, {} stitches × {} rows at {} sts × {} rows per 10 cm, {size}",
                model.cols_st, model.rows_st, g.stitches_per_10cm, g.rows_per_10cm
            ),
            "Row 1 is the bottom row; right-side (odd) rows read right to left, wrong-side (even) rows left to right.",
        ),
        ChartMode::Bead(b) => (
            format!(
                "{} stitch, {} × {} beads ({} × {} mm beads), {size}",
                match b.kind {
                    BeadKind::Peyote => "Peyote",
                    BeadKind::Brick => "Brick",
                    BeadKind::Loom => "Loom",
                },
                model.cols_st,
                model.rows_st,
                b.diameter_mm,
                b.length_mm
            ),
            match b.kind {
                BeadKind::Loom => "Row 1 is the top row; every row reads left to right.",
                _ => "Row 1 is the top row; odd rows read left to right, even rows right to left.",
            },
        ),
    };
    s.push_str(&what);
    s.push('\n');
    s.push_str("Reading: ");
    s.push_str(reading);
    s.push_str("\nKey:\n");
    for l in legend_lines(model) {
        s.push_str("  ");
        s.push_str(&l);
        s.push('\n');
    }
    s.push('\n');
    let knit = matches!(model.mode, ChartMode::Knit(_));
    for (i, (row, rev)) in word_rows(model).into_iter().enumerate() {
        let runs: Vec<String> = row_runs(model, row, rev).into_iter().map(|(n, k)| format!("{n} {k}")).collect();
        let side = if knit { if i % 2 == 0 { " (RS)" } else { " (WS)" } } else { "" };
        s.push_str(&format!("Row {}{side}: {}\n", i + 1, runs.join(", ")));
    }
    s
}

/// A word-chart parse error: the line and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordChartError {
    /// 1-based line number.
    pub line: usize,
    /// What is wrong.
    pub what: &'static str,
}

/// Parses the `Row n: …` lines of a word chart back into rows of key
/// letters in working order (`(n, keys)`); other lines are ignored.
pub fn parse_word_chart(text: &str) -> Result<Vec<(u32, Vec<char>)>, WordChartError> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some(rest) = line.strip_prefix("Row ") else { continue };
        if !rest.starts_with(|c: char| c.is_ascii_alphanumeric()) {
            continue;
        }
        let err = |what| WordChartError { line: i + 1, what };
        let (head, body) = rest.split_once(':').ok_or(err("no ':'"))?;
        let num: String = head.chars().take_while(char::is_ascii_digit).collect();
        let n: u32 = num.parse().map_err(|_| err("bad row number"))?;
        let mut keys = Vec::new();
        for run in body.split(',') {
            let run = run.trim();
            let (count, key) = run.split_once(' ').ok_or(err("run is not `N K`"))?;
            let count: u32 = count.parse().map_err(|_| err("bad run count"))?;
            let mut k = key.chars();
            let (Some(key), None) = (k.next(), k.next()) else { return Err(err("key is not one letter")) };
            keys.extend(core::iter::repeat_n(key, count as usize));
        }
        out.push((n, keys));
    }
    Ok(out)
}
