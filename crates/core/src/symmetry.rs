//! Symmetry orbits and symmetric writes.

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec::Vec;

use crate::lattice::{PolarSource, Shape};
use crate::{Break, Design, Error, Pivot, Source};

/// A mapping applied to Breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SymmetryOp {
    /// Mirror across the vertical centre line (left ↔ right). On a Polar Source:
    /// across the radial line between the last sector and sector 0.
    MirrorH,
    /// Mirror across the horizontal centre line (top ↔ bottom).
    MirrorV,
    /// Both mirrors (and hence the half-turn).
    MirrorHV,
    /// Half-turn about the centre.
    Rot2,
    /// Quarter-turn about the centre (square Grids only).
    Rot4,
    /// Rotation of a Polar Source by `sectors / k` sectors (`k`-fold; `k` must
    /// divide the sector count).
    PolarRot(u32),
    /// Translation by whole cells (on a Polar Source: `dx_cells` sectors round).
    Translate {
        /// Cells to the right.
        dx_cells: i32,
        /// Cells down.
        dy_cells: i32,
    },
}

impl SymmetryOp {
    /// True for orientation-reversing operations (mirrors).
    pub const fn is_reversing(self) -> bool {
        matches!(self, SymmetryOp::MirrorH | SymmetryOp::MirrorV | SymmetryOp::MirrorHV)
    }
}

/// True for rotations and translations; false for mirrors, whose images are the
/// *turned-over* weave.
pub const fn symmetry_preserves_weave(op: SymmetryOp) -> bool {
    !op.is_reversing()
}

/// One image of a Pivot under a symmetry group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrbitMember {
    /// The image Pivot.
    pub pivot: Pivot,
    /// True when the Break orientation swaps (`Horizontal ↔ Vertical`) at this image.
    pub rotated: bool,
}

/// The images of a Pivot; the first member is the Pivot itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orbit(pub Vec<OrbitMember>);

/// The result of [`Design::apply_symmetric`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymmetricWrite {
    /// Every Pivot written with the Break written there.
    pub written: Vec<(Pivot, Break)>,
    /// True when any op reverses orientation: the UI should explain the turned-over
    /// weave and offer Global flip.
    pub reversing: bool,
}

fn generators(ops: &[SymmetryOp]) -> Vec<SymmetryOp> {
    let mut out = Vec::new();
    for op in ops {
        match op {
            SymmetryOp::MirrorHV => out.extend([SymmetryOp::MirrorH, SymmetryOp::MirrorV]),
            o => out.push(*o),
        }
    }
    out
}

/// The image of `p` under `op` on a `w × h` (doubled) rectangle.
fn rect_image(w: i32, h: i32, op: SymmetryOp, p: Pivot) -> Option<(Pivot, bool)> {
    Some(match op {
        SymmetryOp::MirrorH => (Pivot::new(w - p.x, p.y), false),
        SymmetryOp::MirrorV => (Pivot::new(p.x, h - p.y), false),
        SymmetryOp::MirrorHV | SymmetryOp::Rot2 => (Pivot::new(w - p.x, h - p.y), false),
        SymmetryOp::Rot4 => {
            if w != h {
                return None;
            }
            (Pivot::new(w - p.y, p.x), true)
        }
        SymmetryOp::Translate { dx_cells, dy_cells } => (Pivot::new(p.x + 2 * dx_cells, p.y + 2 * dy_cells), false),
        SymmetryOp::PolarRot(_) => return None,
    })
}

fn polar_image(s: &PolarSource, op: SymmetryOp, p: Pivot) -> Option<(Pivot, bool)> {
    let q = s.sectors as i32;
    let turn = |dx: i32| Some((Pivot::new((p.x + dx).rem_euclid(2 * q), p.y), false));
    match op {
        SymmetryOp::PolarRot(k) if k >= 1 && s.sectors.is_multiple_of(k) => turn(2 * q / k as i32),
        SymmetryOp::Rot2 if q % 2 == 0 => turn(q),
        SymmetryOp::Translate { dx_cells, dy_cells: 0 } => turn(2 * dx_cells),
        // Tangential and radial Breaks keep their orientation under both.
        SymmetryOp::MirrorH => Some((Pivot::new((2 * q - p.x).rem_euclid(2 * q), p.y), false)),
        _ => None,
    }
}

/// The image of `p` under `op` on `source`, with whether the Break orientation
/// swaps there; `None` when `op` does not map the Source to itself.
fn image(source: &Source, op: SymmetryOp, p: Pivot) -> Option<(Pivot, bool)> {
    match source {
        Source::Grid(g) => rect_image(2 * g.cols as i32, 2 * g.cell_rows() as i32, op, p),
        Source::Polar(s) => polar_image(s, op, p),
        Source::Lattice(l) => match l.shape().ok()? {
            Shape::Square { cols, rows, .. } => rect_image(2 * cols as i32, 2 * rows as i32, op, p),
            Shape::Wrapped { cols, rows, wrap } => {
                let (w, h) = (2 * cols as i32, 2 * rows as i32);
                let (r, rot) = rect_image(w, h, op, p)?;
                let x = if wrap.wraps_x() { r.x.rem_euclid(w) } else { r.x };
                let y = if wrap.wraps_y() { r.y.rem_euclid(h) } else { r.y };
                Some((Pivot::new(x, y), rot))
            }
            Shape::Tri(_) | Shape::Hex(_) => None,
        },
        _ => None,
    }
}

fn orbit_of(source: &Source, gens: &[SymmetryOp], p: Pivot) -> Orbit {
    let mut seen: BTreeMap<Pivot, bool> = BTreeMap::new();
    let mut order = Vec::new();
    let mut queue = VecDeque::from([(p, false)]);
    seen.insert(p, false);
    order.push(OrbitMember { pivot: p, rotated: false });
    while let Some((q, rot)) = queue.pop_front() {
        for op in gens {
            if let Some((r, rr)) = image(source, *op, q) {
                if seen.contains_key(&r) || !source.is_user_pivot(r) {
                    continue;
                }
                let flag = rot ^ rr;
                seen.insert(r, flag);
                order.push(OrbitMember { pivot: r, rotated: flag });
                queue.push_back((r, flag));
            }
        }
    }
    Orbit(order)
}

/// The orbit of one Pivot under the group generated by `ops`.
pub(crate) fn orbits_of_pivot(source: &Source, ops: &[SymmetryOp], p: Pivot) -> Orbit {
    match source {
        Source::Free(_) => Orbit(Vec::from([OrbitMember { pivot: p, rotated: false }])),
        s => orbit_of(s, &generators(ops), p),
    }
}

/// Partitions the editable Pivots of a Source into orbits of the group generated
/// by `ops`: Grid, Polar (`PolarRot(k)`, `Rot2`, radial `MirrorH`,
/// `Translate` by sectors) and square, tilted or wrapped lattices; an op that does
/// not map the Source to itself contributes no images. Orbits are in order of
/// their smallest Pivot; empty for Free graphs.
pub fn orbits(source: &Source, ops: &[SymmetryOp]) -> Vec<Orbit> {
    if matches!(source, Source::Free(_)) {
        return Vec::new();
    }
    let gens = generators(ops);
    let mut done = BTreeSet::new();
    let mut out = Vec::new();
    for p in source.user_pivots() {
        if done.contains(&p) {
            continue;
        }
        let o = orbit_of(source, &gens, p);
        for m in &o.0 {
            done.insert(m.pivot);
        }
        out.push(o);
    }
    out
}

impl Design {
    /// Writes `brk` to every Pivot in the orbit of `pivot` under `ops`, rotating the
    /// Break orientation where the image is turned through 90°.
    pub fn apply_symmetric(&mut self, ops: &[SymmetryOp], pivot: Pivot, brk: Break) -> Result<SymmetricWrite, Error> {
        self.source.check_pivot(pivot)?;
        let orbit = orbit_of(&self.source, &generators(ops), pivot);
        let mut written = Vec::new();
        for m in orbit.0 {
            let b = if m.rotated { brk.rotated() } else { brk };
            self.set_break(m.pivot, b)?;
            written.push((m.pivot, b));
        }
        Ok(SymmetricWrite { written, reversing: ops.iter().any(|o| o.is_reversing()) })
    }
}
