//! The Compact model of a Grid Design (the text codec lives in `knotwork-format`).

use alloc::vec::Vec;

use crate::{Border, Break, Cell, Design, Error, GridSource, Half, Pivot, Source};

/// The lossy, Grid-only content of a Compact code: size, Breaks and border,
/// optionally Masks and Global flip. Never Style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactModel {
    /// Columns.
    pub cols: u32,
    /// Rows (whole rows only).
    pub rows: u32,
    /// Border.
    pub border: Border,
    /// Global flip.
    pub global_flip: bool,
    /// Non-None Breaks in `(y, x)` order.
    pub breaks: Vec<(Pivot, Break)>,
    /// Masked cells in `(row, col)` order.
    pub masks: Vec<Cell>,
}

impl Design {
    /// The Compact model, for Grid Designs with whole rows; `None` otherwise.
    pub fn compact_model(&self) -> Option<CompactModel> {
        let Source::Grid(g) = &self.source else { return None };
        if !g.rows.is_integer() {
            return None;
        }
        Some(CompactModel {
            cols: g.cols,
            rows: g.rows.floor(),
            border: g.border,
            global_flip: self.global_flip,
            breaks: g.breaks.iter().filter(|(_, b)| **b != Break::None).map(|(p, b)| (*p, *b)).collect(),
            masks: g.masks.iter().copied().collect(),
        })
    }

    /// What a Compact code would drop from this Design.
    pub fn compact_losses(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        match &self.source {
            Source::Grid(g) => {
                if !g.rows.is_integer() {
                    out.push("half-integer rows");
                }
                if g.stitch.is_some() {
                    out.push("stitch parameters");
                }
            }
            _ => out.push("non-grid source"),
        }
        if !self.flips.is_empty() {
            out.push("per-crossing flips");
        }
        if !self.terminations.is_empty() {
            out.push("terminations");
        }
        if !self.capsules.is_empty() || !self.capsule_library.is_empty() {
            out.push("capsules");
        }
        if !self.strand_overrides.is_empty() {
            out.push("strand overrides");
        }
        out
    }

    /// Rebuilds a Grid Design from a Compact model (validating Pivots and Masks).
    pub fn from_compact(m: &CompactModel) -> Result<Design, Error> {
        let mut g = GridSource::with_rows(m.cols, Half::int(m.rows));
        g.border = m.border;
        g.masks = m.masks.iter().copied().collect();
        for (p, b) in &m.breaks {
            if *b != Break::None {
                g.breaks.insert(*p, *b);
            }
        }
        g.validate()?;
        let mut d = Design::grid(g);
        d.global_flip = m.global_flip;
        Ok(d)
    }
}
