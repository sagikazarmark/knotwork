//! Symmetry classification: the dihedral class of a
//! Grid panel's Break set, what each of its symmetries does to the weave, and
//! the one-sided frieze group of a Border Unit's Break set.
//!
//! **Panels.** A Grid of `w × h` doubled units is tested against the seven
//! non-identity elements of D4 about its centre (only the four of D2 when it is
//! not square; only the left–right mirror when its last row is a half row). An
//! element *fixes the Break set* when it maps the panel to itself — Masks onto
//! Masks, open sides onto open sides — and every Pivot's effective Break (an
//! inactive Break next to a Mask counts as none) onto the same Break at the
//! image, turned through 90° where the element turns the grid (quarter-turns
//! and diagonal mirrors swap Horizontal and Vertical). The fixing elements form
//! a subgroup, named by [`DihedralClass`].
//!
//! **Weave.** By the chequerboard argument
//! an orientation-preserving element (a rotation) carries the weave onto itself
//! exactly, and an orientation-reversing one (a mirror) onto the *turned-over*
//! weave — provided the per-Crossing Flips are themselves invariant. A Flip set
//! that is not makes the element a symmetry of the Breaks only.
//!
//! **Friezes.** A Border's Unit repeated along a straight band is a one-sided
//! frieze. Its Break set (and Masks) on the infinite strip is tested for the
//! shortest whole-cell translation `T`, mirrors across lines perpendicular to
//! the band, the mirror along the band's centre line, the glide (that mirror
//! with a translation by `T/2`) and half-turns; the combination names one of the
//! seven frieze groups ([`FriezeClass`]). Over/under is not part of it: the
//! two-sided (Cromwell) classification of the knot is later work.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::design::{Border, Cell, GridSource, Pivot, Side};
use crate::{Break, Design, EdgeRef, Source, WeaveMode};

/// A non-identity element of the panel's dihedral group, about its centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PanelOp {
    /// Quarter-turn `(x, y) → (w − y, x)` (square panels).
    Rot90,
    /// Half-turn.
    Rot180,
    /// Three-quarter turn (square panels).
    Rot270,
    /// Mirror left ↔ right (the editor's Mirror H).
    MirrorH,
    /// Mirror top ↔ bottom (the editor's Mirror V).
    MirrorV,
    /// Mirror in the diagonal through the top-left corner (square panels).
    MirrorDiag,
    /// Mirror in the other diagonal (square panels).
    MirrorAntiDiag,
}

impl PanelOp {
    /// All seven, in this order.
    pub const ALL: [PanelOp; 7] = [
        PanelOp::Rot90,
        PanelOp::Rot180,
        PanelOp::Rot270,
        PanelOp::MirrorH,
        PanelOp::MirrorV,
        PanelOp::MirrorDiag,
        PanelOp::MirrorAntiDiag,
    ];

    /// True for the mirrors (orientation-reversing).
    pub const fn is_reversing(self) -> bool {
        matches!(self, PanelOp::MirrorH | PanelOp::MirrorV | PanelOp::MirrorDiag | PanelOp::MirrorAntiDiag)
    }

    /// True when the element turns the grid through 90° (Horizontal ↔ Vertical).
    pub const fn swaps_orientation(self) -> bool {
        matches!(self, PanelOp::Rot90 | PanelOp::Rot270 | PanelOp::MirrorDiag | PanelOp::MirrorAntiDiag)
    }

    /// snake_case name.
    pub const fn as_str(self) -> &'static str {
        match self {
            PanelOp::Rot90 => "rot90",
            PanelOp::Rot180 => "rot180",
            PanelOp::Rot270 => "rot270",
            PanelOp::MirrorH => "mirror_h",
            PanelOp::MirrorV => "mirror_v",
            PanelOp::MirrorDiag => "mirror_diag",
            PanelOp::MirrorAntiDiag => "mirror_anti_diag",
        }
    }

    /// The image of the doubled point `(x, y)` on a `w × h` panel.
    fn image(self, w: i32, h: i32, x: i32, y: i32) -> (i32, i32) {
        match self {
            PanelOp::Rot90 => (w - y, x),
            PanelOp::Rot180 => (w - x, h - y),
            PanelOp::Rot270 => (y, w - x),
            PanelOp::MirrorH => (w - x, y),
            PanelOp::MirrorV => (x, h - y),
            PanelOp::MirrorDiag => (y, x),
            PanelOp::MirrorAntiDiag => (h - y, w - x),
        }
    }
}

/// The subgroup of D4 (square panel) or D2 (rectangle) fixing a Break set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DihedralClass {
    /// Only the identity.
    Trivial,
    /// The left–right mirror.
    MirrorH,
    /// The top–bottom mirror.
    MirrorV,
    /// Both mirrors and the half-turn (D2; the most a non-square rectangle can have).
    MirrorHV,
    /// The half-turn only.
    Rot2,
    /// The quarter-turns (C4), no mirror.
    Rot4,
    /// One or both diagonal mirrors (with the half-turn when both); see
    /// [`SymmetryReport::ops`] for which.
    Diag,
    /// All of D4 (square panels).
    Full,
}

impl DihedralClass {
    /// snake_case name.
    pub const fn as_str(self) -> &'static str {
        match self {
            DihedralClass::Trivial => "trivial",
            DihedralClass::MirrorH => "mirror_h",
            DihedralClass::MirrorV => "mirror_v",
            DihedralClass::MirrorHV => "mirror_hv",
            DihedralClass::Rot2 => "rot2",
            DihedralClass::Rot4 => "rot4",
            DihedralClass::Diag => "diag",
            DihedralClass::Full => "full",
        }
    }

    /// Names the subgroup formed by `ops` (non-identity elements).
    fn of(ops: &[PanelOp]) -> DihedralClass {
        let has = |o| ops.contains(&o);
        if ops.len() == 7 {
            DihedralClass::Full
        } else if has(PanelOp::Rot90) {
            DihedralClass::Rot4
        } else if has(PanelOp::MirrorH) && has(PanelOp::MirrorV) {
            DihedralClass::MirrorHV
        } else if has(PanelOp::MirrorDiag) || has(PanelOp::MirrorAntiDiag) {
            DihedralClass::Diag
        } else if has(PanelOp::MirrorH) {
            DihedralClass::MirrorH
        } else if has(PanelOp::MirrorV) {
            DihedralClass::MirrorV
        } else if has(PanelOp::Rot180) {
            DihedralClass::Rot2
        } else {
            DihedralClass::Trivial
        }
    }
}

/// What a symmetry of the Break set does to the weave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WeaveSymmetry {
    /// The weave maps onto itself (rotations).
    Exact,
    /// The weave maps onto its turned-over self (mirrors): the paths are
    /// symmetric, every Crossing's over/under is swapped.
    TurnedOver,
    /// The Flips are not invariant: a symmetry of the Breaks only.
    Broken,
    /// Not checked: the Design has Terminations or a non-plain weave mode.
    Unchecked,
}

impl WeaveSymmetry {
    /// snake_case name.
    pub const fn as_str(self) -> &'static str {
        match self {
            WeaveSymmetry::Exact => "exact",
            WeaveSymmetry::TurnedOver => "turned_over",
            WeaveSymmetry::Broken => "broken",
            WeaveSymmetry::Unchecked => "unchecked",
        }
    }
}

/// The seven one-sided frieze groups (IUC names; Conway's in [`FriezeClass::conway`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FriezeClass {
    /// Translations only.
    P1,
    /// A glide reflection along the band.
    P11g,
    /// Mirrors across the band.
    P1m1,
    /// Half-turns.
    P2,
    /// Mirrors across the band and a glide (with half-turns).
    P2mg,
    /// The mirror along the band.
    P11m,
    /// Mirrors along and across the band (with half-turns).
    P2mm,
}

impl FriezeClass {
    /// All seven.
    pub const ALL: [FriezeClass; 7] = [
        FriezeClass::P1,
        FriezeClass::P11g,
        FriezeClass::P1m1,
        FriezeClass::P2,
        FriezeClass::P2mg,
        FriezeClass::P11m,
        FriezeClass::P2mm,
    ];

    /// The IUC symbol (`p1`, `p11g`, `p1m1`, `p2`, `p2mg`, `p11m`, `p2mm`).
    pub const fn iuc(self) -> &'static str {
        match self {
            FriezeClass::P1 => "p1",
            FriezeClass::P11g => "p11g",
            FriezeClass::P1m1 => "p1m1",
            FriezeClass::P2 => "p2",
            FriezeClass::P2mg => "p2mg",
            FriezeClass::P11m => "p11m",
            FriezeClass::P2mm => "p2mm",
        }
    }

    /// Conway's name (hop, step, sidle, spinning hop, spinning sidle, jump, spinning jump).
    pub const fn conway(self) -> &'static str {
        match self {
            FriezeClass::P1 => "hop",
            FriezeClass::P11g => "step",
            FriezeClass::P1m1 => "sidle",
            FriezeClass::P2 => "spinning hop",
            FriezeClass::P2mg => "spinning sidle",
            FriezeClass::P11m => "jump",
            FriezeClass::P2mm => "spinning jump",
        }
    }
}

/// One symmetry of the Break set and its effect on the weave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OpSymmetry {
    /// The element.
    pub op: PanelOp,
    /// What it does to the weave.
    pub weave: WeaveSymmetry,
}

/// The frieze classification of a Border Unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Frieze {
    /// The frieze group of the Unit's Break set.
    pub class: FriezeClass,
    /// The shortest translation in cells (divides the Unit's repeat length).
    pub period_cells: u32,
}

/// The symmetry report of a Design.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymmetryReport {
    /// The dihedral class of a Grid's Break set; `None` for other Sources.
    pub break_set: Option<DihedralClass>,
    /// The non-identity elements fixing the Break set, in [`PanelOp::ALL`] order.
    pub ops: Vec<PanelOp>,
    /// Per element, its effect on the weave.
    pub knot: Vec<OpSymmetry>,
    /// A Border's frieze group; `None` for other Sources.
    pub frieze: Option<Frieze>,
}

/// Classifies the symmetry of a Design: the dihedral class of a Grid's Break
/// set with the weave effect of each element, or the frieze group of a Border's
/// Unit. Other Sources report nothing.
pub fn classify_symmetry(design: &Design) -> SymmetryReport {
    match &design.source {
        Source::Grid(g) => {
            let ops = panel_ops(g);
            let knot = ops.iter().map(|op| OpSymmetry { op: *op, weave: weave_effect(design, g, *op) }).collect();
            SymmetryReport { break_set: Some(DihedralClass::of(&ops)), ops, knot, frieze: None }
        }
        Source::Border(b) => SymmetryReport {
            break_set: None,
            ops: Vec::new(),
            knot: Vec::new(),
            frieze: b.unit.resolve(design).ok().and_then(frieze_of_unit),
        },
        _ => SymmetryReport { break_set: None, ops: Vec::new(), knot: Vec::new(), frieze: None },
    }
}

/// The effective Break at an interior Pivot: an inactive one counts as none.
fn effective(g: &GridSource, p: Pivot) -> Break {
    if g.is_active_pivot(p) { g.break_at(p) } else { Break::None }
}

fn side_of(w: i32, h: i32, (x, y): (i32, i32)) -> Option<Side> {
    match (x, y) {
        (0, _) => Some(Side::W),
        (_, 0) => Some(Side::N),
        (x, _) if x == w => Some(Side::E),
        (_, y) if y == h => Some(Side::S),
        _ => None,
    }
}

/// Does `op` map the panel (shape, Masks, open sides) and its Break set onto itself?
fn fixes(g: &GridSource, op: PanelOp) -> bool {
    let w = 2 * g.cols as i32;
    let h = 2 * g.cell_rows() as i32;
    if op.swaps_orientation() && w != h {
        return false;
    }
    if !g.rows.is_integer() && op != PanelOp::MirrorH {
        return false; // the staggered half row is at the bottom
    }
    // Masks.
    for r in 0..g.cell_rows() {
        for c in 0..g.cols {
            let (x, y) = op.image(w, h, 2 * c as i32 + 1, 2 * r as i32 + 1);
            let image = Cell::new(((x - 1) / 2) as u32, ((y - 1) / 2) as u32);
            if g.masks.contains(&Cell::new(c, r)) != g.masks.contains(&image) {
                return false;
            }
        }
    }
    // Open sides.
    let open = match g.border {
        Border::Closed => Default::default(),
        Border::Open { sides } => sides,
    };
    for side in Side::ALL {
        let mid = match side {
            Side::N => (w / 2, 0),
            Side::S => (w / 2, h),
            Side::W => (0, h / 2),
            Side::E => (w, h / 2),
        };
        let Some(to) = side_of(w, h, op.image(w, h, mid.0, mid.1)) else { return false };
        if open.contains(side) != open.contains(to) {
            return false;
        }
    }
    // Breaks.
    g.interior_pivots().all(|p| {
        let (x, y) = op.image(w, h, p.x, p.y);
        let q = Pivot::new(x, y);
        let b = effective(g, p);
        let want = if op.swaps_orientation() { b.rotated() } else { b };
        g.check_pivot(q).is_ok() && effective(g, q) == want
    })
}

fn panel_ops(g: &GridSource) -> Vec<PanelOp> {
    PanelOp::ALL.into_iter().filter(|op| fixes(g, *op)).collect()
}

fn weave_effect(design: &Design, g: &GridSource, op: PanelOp) -> WeaveSymmetry {
    if !design.terminations.is_empty() || matches!(design.weave, WeaveMode::Twill { .. }) {
        return WeaveSymmetry::Unchecked;
    }
    let w = 2 * g.cols as i32;
    let h = 2 * g.cell_rows() as i32;
    let flips: BTreeSet<Pivot> =
        design.flips.iter().filter_map(|e| if let EdgeRef::Pivot(p) = e { Some(*p) } else { None }).collect();
    let invariant = flips.iter().all(|p| {
        let (x, y) = op.image(w, h, p.x, p.y);
        flips.contains(&Pivot::new(x, y))
    });
    match (invariant, op.is_reversing()) {
        (false, _) => WeaveSymmetry::Broken,
        (true, false) => WeaveSymmetry::Exact,
        (true, true) => WeaveSymmetry::TurnedOver,
    }
}

// ───────────────────────────── friezes ─────────────────────────────

/// The value of a doubled point of the infinite strip of `unit`: a Pivot's
/// effective Break (`0` none, `1` H, `2` V; the joints between repeats carry no
/// Break), a cell centre's Mask (`3` masked, `4` live), anything else `0`.
fn strip_value(unit: &GridSource, x: i32, y: i32) -> u8 {
    let period = 2 * unit.cols as i32;
    let lx = x.rem_euclid(period);
    if x.rem_euclid(2) == 1 && y.rem_euclid(2) == 1 {
        let cell = Cell::new(((lx - 1) / 2) as u32, ((y - 1) / 2) as u32);
        return if unit.masks.contains(&cell) { 3 } else { 4 };
    }
    if (x + y).rem_euclid(2) == 1 && lx != 0 {
        return match effective(unit, Pivot::new(lx, y)) {
            Break::None => 0,
            Break::Horizontal => 1,
            Break::Vertical => 2,
        };
    }
    0
}

/// True when `f` maps the strip pattern onto itself (checked over one Unit).
fn strip_invariant(unit: &GridSource, f: impl Fn(i32, i32) -> (i32, i32)) -> bool {
    let period = 2 * unit.cols as i32;
    let h = 2 * unit.cell_rows() as i32;
    (0..period).all(|x| {
        (0..=h).all(|y| {
            let (u, v) = f(x, y);
            (u + v - x - y).rem_euclid(2) == 0 && strip_value(unit, x, y) == strip_value(unit, u, v)
        })
    })
}

/// The frieze group of a Unit's Break set (and Masks) on the infinite strip.
fn frieze_of_unit(unit: &GridSource) -> Option<Frieze> {
    if !unit.rows.is_integer() || unit.cols == 0 {
        return None;
    }
    let period = 2 * unit.cols as i32;
    let h = 2 * unit.cell_rows() as i32;
    let t = (1..=unit.cols as i32)
        .map(|c| 2 * c)
        .find(|t| period % t == 0 && strip_invariant(unit, |x, y| (x + t, y)))
        .unwrap_or(period);
    let across = (0..t).step_by(2).any(|c| strip_invariant(unit, |x, y| (c - x, y)));
    let along = strip_invariant(unit, |x, y| (x, h - y));
    let glide = !along && t % 4 == 0 && strip_invariant(unit, |x, y| (x + t / 2, h - y));
    let turn = (0..t).step_by(2).any(|c| strip_invariant(unit, |x, y| (c - x, h - y)));
    let class = match (along, across, glide, turn) {
        (true, true, ..) => FriezeClass::P2mm,
        (true, false, ..) => FriezeClass::P11m,
        (false, true, _, true) => FriezeClass::P2mg,
        (false, true, _, false) => FriezeClass::P1m1,
        (false, false, true, _) => FriezeClass::P11g,
        (false, false, false, true) => FriezeClass::P2,
        (false, false, false, false) => FriezeClass::P1,
    };
    Some(Frieze { class, period_cells: (t / 2) as u32 })
}
