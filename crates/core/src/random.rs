//! Seeded random generation with the Antonsen & Taalman filters.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::ops::RangeInclusive;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;

use crate::design::GridSource;
use crate::join::{JoinPolicy, join_strands};
use crate::symmetry::{Orbit, OrbitMember, orbits};
use crate::{Border, Break, Cell, Design, Error, Half, Pivot, Source, SymmetryOp};

/// Which configurations random generation rejects. All on by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Filters {
    /// Three or four Breaks around one square (a strand doubles back on itself).
    pub tails: bool,
    /// Four Breaks around one square (encloses a one-cell Region).
    pub donuts: bool,
    /// Exactly three Breaks around one square.
    pub twists: bool,
    /// Two Breaks on adjacent sides of a square, one along the side and one across it.
    pub sinks: bool,
    /// A straight line of Breaks spanning the Grid (splits the design).
    pub ladders: bool,
}

impl Default for Filters {
    fn default() -> Filters {
        Filters { tails: true, donuts: true, twists: true, sinks: true, ladders: true }
    }
}

impl Filters {
    /// No filter.
    pub const NONE: Filters = Filters { tails: false, donuts: false, twists: false, sinks: false, ladders: false };

    fn any(&self) -> bool {
        self.tails || self.donuts || self.twists || self.sinks || self.ladders
    }
}

/// Parameters of [`random`].
#[derive(Clone, Debug, PartialEq)]
pub struct RandomSpec {
    /// Columns.
    pub cols: u32,
    /// Rows.
    pub rows: u32,
    /// 0..1; the number of Breaks placed is `round(density · pivots / 10)` (celtic-knot-maker scaling).
    pub density: f32,
    /// Length range of each straight run of Breaks.
    pub wall_len: RangeInclusive<u8>,
    /// Symmetry applied to every placement.
    pub symmetry: Option<SymmetryOp>,
    /// Rejected configurations.
    pub filters: Filters,
    /// Join to a single Strand afterwards.
    pub single_strand: bool,
    /// Cells to mask.
    pub mask: Option<BTreeSet<Cell>>,
    /// Border.
    pub border: Border,
}

impl RandomSpec {
    /// Defaults for a `cols × rows` Grid: density 0.3, runs of 1–3, all filters.
    pub fn new(cols: u32, rows: u32) -> RandomSpec {
        RandomSpec {
            cols,
            rows,
            density: 0.3,
            wall_len: 1..=3,
            symmetry: None,
            filters: Filters::default(),
            single_strand: false,
            mask: None,
            border: Border::Closed,
        }
    }
}

/// A uniform integer in `0..n` by rejection (deterministic across targets).
pub(crate) fn below<R: RngCore>(rng: &mut R, n: u32) -> u32 {
    assert!(n > 0);
    let threshold = n.wrapping_neg() % n;
    loop {
        let v = rng.next_u32();
        if v >= threshold {
            return v % n;
        }
    }
}

/// The four Pivots around a dot `(x, y)` in E, N, W, S order, and for each whether a
/// Break *along* the square's side is Vertical (E/W) or Horizontal (N/S).
fn square(x: i32, y: i32) -> [(Pivot, Break); 4] {
    [
        (Pivot::new(x + 1, y), Break::Vertical),
        (Pivot::new(x, y - 1), Break::Horizontal),
        (Pivot::new(x - 1, y), Break::Vertical),
        (Pivot::new(x, y + 1), Break::Horizontal),
    ]
}

fn square_violation(g: &GridSource, f: &Filters, x: i32, y: i32) -> Option<&'static str> {
    let sq = square(x, y);
    let present: Vec<(usize, bool)> = sq
        .iter()
        .enumerate()
        .filter_map(|(i, (p, along))| {
            let b = g.break_at(*p);
            (b != Break::None).then_some((i, b == *along))
        })
        .collect();
    match present.len() {
        4 if f.donuts || f.tails => Some("donut"),
        3 if f.twists || f.tails => Some("twist"),
        2 if f.sinks => {
            let ((i, a), (j, b)) = (present[0], present[1]);
            let adjacent = (i + 1) % 4 == j || (j + 1) % 4 == i;
            (adjacent && a != b).then_some("sink")
        }
        _ => None,
    }
}

fn line_is_ladder(g: &GridSource, start: Pivot, step: (i32, i32)) -> bool {
    let mut p = start;
    let mut n = 0;
    while g.pivot_kind_is_interior(p) {
        if g.break_at(p) == Break::None {
            return false;
        }
        n += 1;
        p = Pivot::new(p.x + step.0, p.y + step.1);
    }
    n > 0
}

impl GridSource {
    fn pivot_kind_is_interior(&self, p: Pivot) -> bool {
        matches!(self.pivot_kind(p), crate::design::PivotKind::Interior { .. })
    }
}

fn violations_near(g: &GridSource, f: &Filters, pivots: &[Pivot]) -> Option<&'static str> {
    for p in pivots {
        for (q, _) in square(p.x, p.y) {
            // q is a dot next to p; check the square around it
            if let Some(v) = square_violation(g, f, q.x, q.y) {
                return Some(v);
            }
        }
        if f.ladders {
            let h = 2 * g.cell_rows() as i32;
            let w = 2 * g.cols as i32;
            let top = Pivot::new(p.x, if p.x.rem_euclid(2) == 0 { 1 } else { 2 });
            let left = Pivot::new(if p.y.rem_euclid(2) == 0 { 1 } else { 2 }, p.y);
            if (top.y < h && line_is_ladder(g, top, (0, 2))) || (left.x < w && line_is_ladder(g, left, (2, 0))) {
                return Some("ladder");
            }
        }
    }
    None
}

/// Every filtered configuration in a Grid, as `(kind, location)`; the location is
/// the dot at the square's centre for square filters and the first Pivot of the
/// line for ladders. Implemented independently of the generator's local checks.
pub fn filter_violations(grid: &GridSource, filters: &Filters) -> Vec<(&'static str, Pivot)> {
    let mut out = Vec::new();
    let w = 2 * grid.cols as i32;
    let h = 2 * grid.cell_rows() as i32;
    for y in 0..=h {
        for x in 0..=w {
            if (x + y) % 2 == 0
                && let Some(v) = square_violation(grid, filters, x, y)
            {
                out.push((v, Pivot::new(x, y)));
            }
        }
    }
    if filters.ladders {
        for x in 1..w {
            let start = Pivot::new(x, if x % 2 == 0 { 1 } else { 2 });
            if start.y < h && line_is_ladder(grid, start, (0, 2)) {
                out.push(("ladder", start));
            }
        }
        for y in 1..h {
            let start = Pivot::new(if y % 2 == 0 { 1 } else { 2 }, y);
            if start.x < w && line_is_ladder(grid, start, (2, 0)) {
                out.push(("ladder", start));
            }
        }
    }
    out
}

/// Seeded random generation. The caller seeds the generator
/// (`ChaCha8Rng::seed_from_u64(seed)`); the same seed gives a byte-identical Design
/// on every target.
pub fn random(spec: &RandomSpec, rng: &mut ChaCha8Rng) -> Result<Design, Error> {
    let mut g = GridSource::with_rows(spec.cols, Half::int(spec.rows));
    g.border = spec.border;
    if let Some(m) = &spec.mask {
        g.masks = m.clone();
    }
    g.validate()?;
    let mut design = Design::grid(g);
    let ops: Vec<SymmetryOp> = spec.symmetry.into_iter().collect();
    let orbit_list: Vec<Orbit> = orbits(&design.source, &ops);
    let interior = design.as_grid().unwrap().active_pivots().count();
    let n_walls = libm::round(f64::from(spec.density.clamp(0.0, 1.0)) * interior as f64 / 10.0) as usize;
    let (lo, hi) = (*spec.wall_len.start().max(&1), *spec.wall_len.end().max(spec.wall_len.start()).max(&1));
    let mut placed = 0usize;
    let mut attempts = 0usize;
    while placed < n_walls && attempts < 50 * n_walls && !orbit_list.is_empty() {
        attempts += 1;
        let orbit = &orbit_list[below(rng, orbit_list.len() as u32) as usize];
        let brk = if below(rng, 2) == 0 { Break::Horizontal } else { Break::Vertical };
        let len = u32::from(lo) + below(rng, u32::from(hi - lo) + 1);
        let step = if brk == Break::Horizontal { (2, 0) } else { (0, 2) };
        let g = design.as_grid().unwrap();
        let start = orbit.0[0].pivot;
        let candidate: Vec<Pivot> =
            (0..len as i32).map(|i| Pivot::new(start.x + step.0 * i, start.y + step.1 * i)).collect();
        if candidate.iter().any(|p| !g.is_active_pivot(*p) || g.break_at(*p) != Break::None) {
            continue;
        }
        // Write every candidate Pivot to its whole orbit.
        let mut writes: Vec<(Pivot, Break)> = Vec::new();
        for p in &candidate {
            let o = crate::symmetry::orbits_of_pivot(&design.source, &ops, *p);
            for OrbitMember { pivot, rotated } in o.0 {
                writes.push((pivot, if rotated { brk.rotated() } else { brk }));
            }
        }
        if writes.iter().any(|(p, _)| g.break_at(*p) != Break::None) {
            continue;
        }
        for (p, b) in &writes {
            design.set_break(*p, *b)?;
        }
        let touched: Vec<Pivot> = writes.iter().map(|w| w.0).collect();
        if spec.filters.any() && violations_near(design.as_grid().unwrap(), &spec.filters, &touched).is_some() {
            for (p, _) in &writes {
                design.set_break(*p, Break::None)?;
            }
            continue;
        }
        placed += candidate.len();
    }
    if spec.single_strand {
        let knot = design.weave()?;
        if knot.strands().len() > 1 {
            join_strands(&mut design, &knot, &JoinPolicy::Symmetric { ops: ops.clone(), passes: 4 }, rng)?;
            let knot = design.weave()?;
            if knot.strands().len() > 1 {
                join_strands(&mut design, &knot, &JoinPolicy::Minimal, rng)?;
            }
        }
    }
    debug_assert!(matches!(design.source, Source::Grid(_)));
    Ok(design)
}
