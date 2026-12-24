//! Copy, cut and paste of Design fragments: the
//! selected Pivots' Breaks and the selected cells' Masks, relative to the
//! selection's even-aligned corner, as a small JSON fragment that goes to the
//! internal clipboard (kept across Documents) and to the platform clipboard
//! as text. Pasting adds an **even** offset in doubled coordinates, so every
//! Pivot keeps its parity (a horizontal-edge Pivot stays one) — on the
//! Grid, Polar, tilted and wrapped Sources (square family) and on the
//! triangular and honeycomb lattices (triangular family), never across the
//! two. Pure.

use std::collections::{BTreeMap, BTreeSet};

use knotwork_core::{Break, Cell, Design, Pivot};
use serde_json::{Value, json};

use super::ops::{Op, source_masks};
use super::sites::Family;

/// The fragment's format tag.
pub const TAG: &str = "knot-fragment";

/// A copied piece of a Design.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fragment {
    /// The coordinate family it was copied from.
    pub family: Family,
    /// Breaks relative to the fragment's corner (doubled; `None` overwrites).
    pub breaks: BTreeMap<Pivot, Break>,
    /// Masks relative to the corner (cells; `false` unmasks).
    pub cells: BTreeMap<Cell, bool>,
}

/// Why a paste did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasteError {
    /// Nothing selected / an empty fragment.
    Empty,
    /// Copied on a triangular lattice, pasted on a square one, or back.
    Family,
    /// Not one Pivot or cell of the fragment lands on the Design.
    Outside,
    /// The Design has no Pivots (a Free graph).
    NoPivots,
}

fn even_floor(v: i32) -> i32 {
    2 * v.div_euclid(2)
}

impl Fragment {
    /// Copies the selected Pivots (with their Breaks, `None` included) and
    /// cells (with their Masks) of `design`. `None` when nothing is selected
    /// or the Design has no Pivots.
    pub fn copy(design: &Design, pivots: &BTreeSet<Pivot>, cells: &BTreeSet<Cell>) -> Option<Fragment> {
        let breaks = design.source.breaks()?;
        if pivots.is_empty() && cells.is_empty() {
            return None;
        }
        let masks = source_masks(design);
        let xs = pivots.iter().map(|p| p.x).chain(cells.iter().map(|c| 2 * c.col as i32));
        let ys = pivots.iter().map(|p| p.y).chain(cells.iter().map(|c| 2 * c.row as i32));
        let ox = even_floor(xs.min()?);
        let oy = even_floor(ys.min()?);
        Some(Fragment {
            family: Family::of(&design.source),
            breaks: pivots
                .iter()
                .map(|p| (Pivot::new(p.x - ox, p.y - oy), breaks.get(p).copied().unwrap_or_default()))
                .collect(),
            cells: cells
                .iter()
                .map(|c| {
                    let on = masks.is_some_and(|m| m.contains(c));
                    (Cell::new(c.col - (ox / 2) as u32, c.row - (oy / 2) as u32), on)
                })
                .collect(),
        })
    }

    /// The Breaks and Masks a paste with its corner at the doubled point
    /// `at` (rounded down to even coordinates) writes, keeping only Pivots
    /// that can carry a Break and cells that exist.
    pub fn placed(&self, design: &Design, at: (i32, i32)) -> (Vec<(Pivot, Break)>, Vec<(Cell, bool)>) {
        let (ox, oy) = (even_floor(at.0), even_floor(at.1));
        let src = &design.source;
        let breaks = self
            .breaks
            .iter()
            .map(|(p, b)| (Pivot::new(p.x + ox, p.y + oy), *b))
            .filter(|(p, _)| src.check_pivot(*p).is_ok())
            .collect();
        let cells = self
            .cells
            .iter()
            .filter_map(|(c, on)| {
                let col = c.col as i64 + i64::from(ox / 2);
                let row = c.row as i64 + i64::from(oy / 2);
                let cell = Cell::new(u32::try_from(col).ok()?, u32::try_from(row).ok()?);
                src.check_cell(cell).is_ok().then_some((cell, *on))
            })
            .collect();
        (breaks, cells)
    }

    /// The paste command (one undo entry): Masks first, then Breaks.
    pub fn paste_op(&self, design: &Design, at: (i32, i32)) -> Result<(Op, usize), PasteError> {
        if design.source.breaks().is_none() {
            return Err(PasteError::NoPivots);
        }
        if self.breaks.is_empty() && self.cells.is_empty() {
            return Err(PasteError::Empty);
        }
        if self.family != Family::of(&design.source) {
            return Err(PasteError::Family);
        }
        let (breaks, cells) = self.placed(design, at);
        if breaks.is_empty() && cells.is_empty() {
            return Err(PasteError::Outside);
        }
        let n = breaks.len() + cells.len();
        let mut ops = Vec::new();
        for on in [true, false] {
            let group: Vec<Cell> = cells.iter().filter(|(_, v)| *v == on).map(|(c, _)| *c).collect();
            if let Ok(op) = Op::set_masks(design, group, on) {
                ops.push(op);
            }
        }
        let mut after = design.clone();
        for op in &ops {
            if let Op::SetMasks { cells, .. } = op {
                for e in cells {
                    let _ = after.set_mask(e.cell, e.after);
                }
            }
        }
        if let Ok(op) = Op::set_breaks(&after, breaks) {
            ops.push(op);
        }
        ops.retain(|o| !o.is_noop());
        Ok((Op::Batch(ops), n))
    }

    /// The command that clears what [`Fragment::copy`] took (Cut): the
    /// selected Breaks to `None`, the selected cells unmasked.
    pub fn cut_op(design: &Design, pivots: &BTreeSet<Pivot>, cells: &BTreeSet<Cell>) -> Option<Op> {
        let mut ops = Vec::new();
        if !cells.is_empty() {
            ops.push(Op::set_masks(design, cells.iter().copied(), false).ok()?);
        }
        ops.push(Op::set_breaks(design, pivots.iter().map(|p| (*p, Break::None))).ok()?);
        ops.retain(|o| !o.is_noop());
        Some(Op::Batch(ops))
    }

    /// The fragment as clipboard text (a small JSON object).
    pub fn to_text(&self) -> String {
        let b = |b: Break| match b {
            Break::None => "n",
            Break::Horizontal => "h",
            Break::Vertical => "v",
        };
        json!({
            "format": TAG,
            "version": 1,
            "lattice": self.family.key(),
            "breaks": self.breaks.iter().map(|(p, v)| json!([p.x, p.y, b(*v)])).collect::<Vec<_>>(),
            "masks": self.cells.iter().map(|(c, on)| json!([c.col, c.row, u8::from(*on)])).collect::<Vec<_>>(),
        })
        .to_string()
    }

    /// Parses clipboard text written by [`Fragment::to_text`] (`None` for
    /// anything else, e.g. a Compact code or plain text).
    pub fn from_text(s: &str) -> Option<Fragment> {
        let v: Value = serde_json::from_str(s.trim()).ok()?;
        if v.get("format")?.as_str()? != TAG || v.get("version")?.as_u64()? != 1 {
            return None;
        }
        let family = match v.get("lattice")?.as_str()? {
            "square" => Family::Square,
            "triangular" => Family::Triangular,
            _ => return None,
        };
        let mut breaks = BTreeMap::new();
        for e in v.get("breaks")?.as_array()? {
            let a = e.as_array()?;
            let (x, y) = (i32::try_from(a.first()?.as_i64()?).ok()?, i32::try_from(a.get(1)?.as_i64()?).ok()?);
            let b = match a.get(2)?.as_str()? {
                "n" => Break::None,
                "h" => Break::Horizontal,
                "v" => Break::Vertical,
                _ => return None,
            };
            breaks.insert(Pivot::new(x, y), b);
        }
        let mut cells = BTreeMap::new();
        for e in v.get("masks")?.as_array()? {
            let a = e.as_array()?;
            let c = Cell::new(u32::try_from(a.first()?.as_u64()?).ok()?, u32::try_from(a.get(1)?.as_u64()?).ok()?);
            cells.insert(c, a.get(2)?.as_u64()? != 0);
        }
        Some(Fragment { family, breaks, cells })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{GridSource, Half, LatticeSource, PolarSource};
    use knotwork_format::Document;

    fn grid(cols: u32, rows: u32) -> Design {
        Design::grid(GridSource::new(cols, rows))
    }

    #[test]
    fn copy_paste_keeps_parity_and_round_trips_text() {
        let mut d = grid(8, 8);
        d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
        d.set_break(Pivot::new(4, 3), Break::Vertical).unwrap();
        d.set_mask(Cell::new(1, 1), true).unwrap();
        let pivots: BTreeSet<Pivot> = [Pivot::new(3, 2), Pivot::new(4, 3), Pivot::new(5, 2)].into();
        let cells: BTreeSet<Cell> = [Cell::new(1, 1), Cell::new(2, 1)].into();
        let f = Fragment::copy(&d, &pivots, &cells).unwrap();
        // Relative to the even corner (2, 2).
        assert_eq!(f.breaks.get(&Pivot::new(1, 0)), Some(&Break::Horizontal));
        assert_eq!(f.breaks.get(&Pivot::new(2, 1)), Some(&Break::Vertical));
        assert_eq!(f.breaks.get(&Pivot::new(3, 0)), Some(&Break::None));
        assert_eq!(f.cells.get(&Cell::new(0, 0)), Some(&true));
        assert_eq!(f.cells.get(&Cell::new(1, 0)), Some(&false));
        assert_eq!(Fragment::from_text(&f.to_text()), Some(f.clone()));
        assert_eq!(Fragment::from_text("1x1-abc"), None);
        // Paste at an odd point: rounded down to even, parity kept.
        let mut doc = Document::new(d.clone(), knotwork_geom::Style::default());
        let (op, n) = f.paste_op(&doc.design, (9, 7)).unwrap();
        assert_eq!(n, 5);
        op.apply(&mut doc).unwrap();
        let g = doc.design.as_grid().unwrap();
        assert_eq!(g.break_at(Pivot::new(9, 6)), Break::Horizontal);
        assert_eq!(g.break_at(Pivot::new(10, 7)), Break::Vertical);
        assert!(g.masks.contains(&Cell::new(4, 3)));
        for p in g.breaks.keys() {
            assert!(p.has_pivot_parity());
        }
        // One undo entry restores everything.
        op.invert().apply(&mut doc).unwrap();
        assert_eq!(doc.design, d);
    }

    #[test]
    fn paste_clips_to_the_design_and_refuses_other_families() {
        let mut d = grid(4, 4);
        d.set_break(Pivot::new(2, 1), Break::Vertical).unwrap();
        let f = Fragment::copy(&d, &[Pivot::new(2, 1), Pivot::new(4, 1)].into(), &BTreeSet::new()).unwrap();
        // Near the right edge only (6, 1) is still interior; (8, 1) is the border.
        let (b, _) = f.placed(&d, (6, 0));
        assert_eq!(b, vec![(Pivot::new(6, 1), Break::Vertical)]);
        assert_eq!(f.paste_op(&d, (40, 40)).unwrap_err(), PasteError::Outside);
        let tri = Design::lattice(LatticeSource::triangle(5));
        assert_eq!(f.paste_op(&tri, (0, 0)).unwrap_err(), PasteError::Family);
        // Across Sources of one family (Grid → Polar) it works.
        let polar = Design::polar(PolarSource::annulus(8, Half::int(3)));
        let (op, _) = f.paste_op(&polar, (2, 2)).unwrap();
        let mut doc = Document::new(polar, knotwork_geom::Style::default());
        op.apply(&mut doc).unwrap();
        assert_eq!(doc.design.source.break_at(Pivot::new(2, 3)), Break::Vertical);
    }

    #[test]
    fn cut_clears_the_selection_in_one_command() {
        let mut d = grid(4, 4);
        d.set_break(Pivot::new(2, 1), Break::Vertical).unwrap();
        d.set_mask(Cell::new(3, 3), true).unwrap();
        let mut doc = Document::new(d.clone(), knotwork_geom::Style::default());
        let op = Fragment::cut_op(&d, &[Pivot::new(2, 1)].into(), &[Cell::new(3, 3)].into()).unwrap();
        op.apply(&mut doc).unwrap();
        assert_eq!(doc.design, grid(4, 4));
        op.invert().apply(&mut doc).unwrap();
        assert_eq!(doc.design, d);
    }
}
