//! The Random dialog's model: form fields
//! mapping one-to-one onto [`RandomSpec`], seed parsing and formatting, and the
//! deterministic generation that the dialog commits as one `ReplaceDesign`
//! undo entry labelled with the seed. Pure.

use std::collections::BTreeSet;

use knotwork_core::{
    Border, Cell, ChaCha8Rng, Design, Filters, GridSource, RandomSpec, SeedableRng, SideSet, SymmetryOp,
};

use crate::i18n::Msg;

/// The symmetry choices of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RandomSymmetry {
    /// None.
    #[default]
    None,
    /// Mirror left ↔ right.
    MirrorH,
    /// Mirror top ↔ bottom.
    MirrorV,
    /// Both mirrors.
    FourFold,
    /// Half-turn.
    Rot2,
    /// Quarter-turn (square Grids).
    Rot4,
}

impl RandomSymmetry {
    /// All choices.
    pub const ALL: [RandomSymmetry; 6] = [
        RandomSymmetry::None,
        RandomSymmetry::MirrorH,
        RandomSymmetry::MirrorV,
        RandomSymmetry::FourFold,
        RandomSymmetry::Rot2,
        RandomSymmetry::Rot4,
    ];

    /// The core op.
    pub fn op(self) -> Option<SymmetryOp> {
        match self {
            RandomSymmetry::None => None,
            RandomSymmetry::MirrorH => Some(SymmetryOp::MirrorH),
            RandomSymmetry::MirrorV => Some(SymmetryOp::MirrorV),
            RandomSymmetry::FourFold => Some(SymmetryOp::MirrorHV),
            RandomSymmetry::Rot2 => Some(SymmetryOp::Rot2),
            RandomSymmetry::Rot4 => Some(SymmetryOp::Rot4),
        }
    }

    /// Message id of the label.
    pub fn label_id(self) -> &'static str {
        match self {
            RandomSymmetry::None => "random-sym-none",
            RandomSymmetry::MirrorH => "sym-mirror-h",
            RandomSymmetry::MirrorV => "sym-mirror-v",
            RandomSymmetry::FourFold => "random-sym-four-fold",
            RandomSymmetry::Rot2 => "sym-rot2",
            RandomSymmetry::Rot4 => "sym-rot4",
        }
    }

    /// A stable `<select>` key.
    pub fn key(self) -> &'static str {
        match self {
            RandomSymmetry::None => "none",
            RandomSymmetry::MirrorH => "mirror-h",
            RandomSymmetry::MirrorV => "mirror-v",
            RandomSymmetry::FourFold => "four-fold",
            RandomSymmetry::Rot2 => "rot2",
            RandomSymmetry::Rot4 => "rot4",
        }
    }

    /// From a `<select>` key.
    pub fn from_key(k: &str) -> RandomSymmetry {
        RandomSymmetry::ALL.into_iter().find(|s| s.key() == k).unwrap_or_default()
    }

    /// The choice matching the editor's symmetry toggles (Mirror H + Mirror V
    /// → Four-fold; otherwise the first toggle; none → None).
    pub fn from_toggles(ops: &BTreeSet<SymmetryOp>) -> RandomSymmetry {
        let h = ops.contains(&SymmetryOp::MirrorH);
        let v = ops.contains(&SymmetryOp::MirrorV);
        if (h && v) || ops.contains(&SymmetryOp::MirrorHV) {
            RandomSymmetry::FourFold
        } else if ops.contains(&SymmetryOp::Rot4) {
            RandomSymmetry::Rot4
        } else if ops.contains(&SymmetryOp::Rot2) {
            RandomSymmetry::Rot2
        } else if h {
            RandomSymmetry::MirrorH
        } else if v {
            RandomSymmetry::MirrorV
        } else {
            RandomSymmetry::None
        }
    }
}

/// The dialog's fields.
#[derive(Clone, Debug, PartialEq)]
pub struct RandomForm {
    /// Columns (1–64).
    pub cols: u32,
    /// Rows (1–64).
    pub rows: u32,
    /// Density 0–100 % (default 30).
    pub density_pct: u32,
    /// Shortest run of Breaks (1–3).
    pub wall_min: u8,
    /// Longest run of Breaks (1–3).
    pub wall_max: u8,
    /// Symmetry.
    pub symmetry: RandomSymmetry,
    /// Filters (all on by default).
    pub filters: Filters,
    /// Join to one Strand afterwards.
    pub single_strand: bool,
    /// Keep the current Masks.
    pub use_masks: bool,
    /// Open border on all sides.
    pub border_open: bool,
    /// The seed.
    pub seed: u64,
}

/// Largest Grid side the dialog offers.
pub const MAX_SIDE: u32 = 64;

impl RandomForm {
    /// Defaults from `RandomSpec::new` for the current Grid size, the editor's
    /// symmetry toggles and a seed.
    pub fn new(grid: Option<&GridSource>, toggles: &BTreeSet<SymmetryOp>, seed: u64) -> RandomForm {
        let (cols, rows) = grid.map_or((8, 8), |g| (g.cols, g.cell_rows()));
        let (cols, rows) = (cols.clamp(1, MAX_SIDE), rows.clamp(1, MAX_SIDE));
        let spec = RandomSpec::new(cols, rows);
        let mut symmetry = RandomSymmetry::from_toggles(toggles);
        if symmetry == RandomSymmetry::Rot4 && cols != rows {
            symmetry = RandomSymmetry::None;
        }
        RandomForm {
            cols,
            rows,
            density_pct: (spec.density * 100.0).round() as u32,
            wall_min: *spec.wall_len.start(),
            wall_max: *spec.wall_len.end(),
            symmetry,
            filters: spec.filters,
            single_strand: spec.single_strand,
            use_masks: false,
            border_open: spec.border != Border::Closed,
            seed,
        }
    }

    /// The spec. `masks` are the current Grid's Masks, used when
    /// [`Self::use_masks`] (cells outside the new size are dropped).
    pub fn spec(&self, masks: &BTreeSet<Cell>) -> RandomSpec {
        let cols = self.cols.clamp(1, MAX_SIDE);
        let rows = self.rows.clamp(1, MAX_SIDE);
        let mut spec = RandomSpec::new(cols, rows);
        spec.density = self.density_pct.min(100) as f32 / 100.0;
        let lo = self.wall_min.clamp(1, 3);
        let hi = self.wall_max.clamp(lo, 3);
        spec.wall_len = lo..=hi;
        spec.symmetry = match self.symmetry {
            RandomSymmetry::Rot4 if cols != rows => None,
            s => s.op(),
        };
        spec.filters = self.filters;
        spec.single_strand = self.single_strand;
        spec.mask = self
            .use_masks
            .then(|| masks.iter().copied().filter(|c| c.col < cols && c.row < rows).collect::<BTreeSet<_>>())
            .filter(|m| !m.is_empty());
        spec.border = if self.border_open { Border::Open { sides: SideSet::ALL } } else { Border::Closed };
        spec
    }

    /// The history label: `Random 12×8, seed 42`.
    pub fn label(&self) -> Msg {
        Msg::new("history-random").arg("cols", self.cols).arg("rows", self.rows).arg("seed", self.seed.to_string())
    }
}

/// A generated Design and what to report.
#[derive(Clone, Debug, PartialEq)]
pub struct Generated {
    /// The Design.
    pub design: Design,
    /// Strands it weaves into.
    pub strands: usize,
    /// "Single Strand" was asked for but more than one Strand remains.
    pub single_failed: bool,
}

/// Runs `knotwork_core::random` with `ChaCha8Rng::seed_from_u64(seed)`:
/// the same form gives the same Design on every target.
pub fn generate(form: &RandomForm, masks: &BTreeSet<Cell>) -> Result<Generated, String> {
    let spec = form.spec(masks);
    let mut rng = ChaCha8Rng::seed_from_u64(form.seed);
    let design = knotwork_core::random(&spec, &mut rng).map_err(|e| e.to_string())?;
    let strands = design.weave().map_err(|e| e.to_string())?.strands().len();
    Ok(Generated { single_failed: form.single_strand && strands > 1, design, strands })
}

/// Parses a typed seed: decimal digits, surrounding spaces and `_`/`,`/space
/// separators allowed.
pub fn parse_seed(text: &str) -> Option<u64> {
    let digits: String = text.trim().chars().filter(|c| !matches!(c, '_' | ',' | ' ')).collect();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(seed: u64) -> RandomForm {
        RandomForm::new(Some(&GridSource::new(12, 8)), &BTreeSet::new(), seed)
    }

    #[test]
    fn defaults_follow_random_spec_new() {
        let f = form(42);
        assert_eq!((f.cols, f.rows, f.density_pct, f.wall_min, f.wall_max), (12, 8, 30, 1, 3));
        assert_eq!(f.filters, Filters::default());
        assert!(!f.single_strand && !f.use_masks && !f.border_open);
        assert_eq!(f.spec(&BTreeSet::new()), RandomSpec::new(12, 8));
        assert_eq!(RandomForm::new(None, &BTreeSet::new(), 1).cols, 8);
    }

    #[test]
    fn deterministic_for_a_seed_and_matches_the_fixture() {
        let a = generate(&form(42), &BTreeSet::new()).unwrap();
        let b = generate(&form(42), &BTreeSet::new()).unwrap();
        assert_eq!(a, b);
        let c = generate(&form(43), &BTreeSet::new()).unwrap();
        assert_ne!(a.design, c.design);
        // The CLI fixture `random-seed-42-12x8`: same spec, same seed, same Design.
        let fixture = knotwork_format::parse(
            include_str!("../../../../docs/spec/fixtures/1.0.0/random-seed-42-12x8/fixture.knot").as_bytes(),
        )
        .unwrap()
        .document;
        assert_eq!(a.design, fixture.design);
        assert_eq!(a.strands, 2);
        assert!(!a.single_failed);
        assert_eq!(form(42).label().render(), "Random 12×8, seed 42");
    }

    #[test]
    fn symmetry_masks_border_and_single_strand() {
        let mut toggles = BTreeSet::new();
        toggles.insert(SymmetryOp::MirrorH);
        toggles.insert(SymmetryOp::MirrorV);
        let mut f = RandomForm::new(Some(&GridSource::new(8, 8)), &toggles, 7);
        assert_eq!(f.symmetry, RandomSymmetry::FourFold);
        assert_eq!(f.spec(&BTreeSet::new()).symmetry, Some(SymmetryOp::MirrorHV));
        f.symmetry = RandomSymmetry::Rot4;
        f.cols = 9;
        assert_eq!(f.spec(&BTreeSet::new()).symmetry, None, "Rot 4 needs a square Grid");
        let masks: BTreeSet<Cell> = [Cell::new(0, 0), Cell::new(20, 0)].into_iter().collect();
        f.use_masks = true;
        assert_eq!(f.spec(&masks).mask, Some([Cell::new(0, 0)].into_iter().collect()));
        f.use_masks = false;
        assert_eq!(f.spec(&masks).mask, None);
        f.border_open = true;
        assert!(matches!(f.spec(&masks).border, Border::Open { .. }));
        let mut s = form(42);
        s.single_strand = true;
        let g = generate(&s, &BTreeSet::new()).unwrap();
        assert_eq!(g.strands, 1);
        assert!(!g.single_failed);
        // Out-of-range fields clamp.
        let mut w = form(1);
        w.wall_min = 3;
        w.wall_max = 1;
        w.density_pct = 400;
        let spec = w.spec(&BTreeSet::new());
        assert_eq!(spec.wall_len, 3..=3);
        assert_eq!(spec.density, 1.0);
    }

    #[test]
    fn seeds() {
        assert_eq!(parse_seed(" 42 "), Some(42));
        assert_eq!(parse_seed("1_000_000"), Some(1_000_000));
        assert_eq!(parse_seed("18446744073709551615"), Some(u64::MAX));
        assert_eq!(parse_seed("18446744073709551616"), None);
        assert_eq!(parse_seed("-1"), None);
        assert_eq!(parse_seed(""), None);
        assert_eq!(RandomSymmetry::from_key("rot2"), RandomSymmetry::Rot2);
    }
}
