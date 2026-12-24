//! Single-strand join.

use alloc::vec::Vec;

use rand_core::RngCore;

use crate::random::below;
use crate::scaffold::UnionFind;
use crate::symmetry::{Orbit, OrbitMember, orbits};
use crate::{Break, Design, EdgeRef, Error, Knot, Pivot, SymmetryOp};

/// How [`join_strands`] searches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoinPolicy {
    /// Jablan's constructive join: a Break at a Crossing between two different
    /// Strands merges them; `k` Strands need exactly `k − 1` Breaks. Breaks symmetry.
    Minimal,
    /// celtic-knot-maker's orbit search: try the other Break states on whole
    /// symmetry orbits (in random order) and keep those that reduce the count; first
    /// with `ops`, then without symmetry.
    Symmetric {
        /// The active symmetry.
        ops: Vec<SymmetryOp>,
        /// Passes over all orbits (default 4).
        passes: u32,
    },
}

/// What [`join_strands`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinOutcome {
    /// Strands before.
    pub before: usize,
    /// Strands after.
    pub after: usize,
    /// Every Pivot written, in order.
    pub edits: Vec<(Pivot, Break)>,
}

/// Reduces the Strand count of a Grid Design towards one. `knot` must be
/// the current Knot of `design`.
pub fn join_strands<R: RngCore>(
    design: &mut Design,
    knot: &Knot,
    policy: &JoinPolicy,
    rng: &mut R,
) -> Result<JoinOutcome, Error> {
    let before = knot.strands().len();
    let mut edits = Vec::new();
    match policy {
        JoinPolicy::Minimal => minimal(design, knot, &mut edits)?,
        JoinPolicy::Symmetric { ops, passes } => {
            let mut count = before;
            for stage_ops in [ops.clone(), Vec::new()] {
                if count <= 1 {
                    break;
                }
                count = symmetric(design, &stage_ops, *passes, count, rng, &mut edits)?;
            }
        }
    }
    let after = design.weave()?.strands().len();
    Ok(JoinOutcome { before, after, edits })
}

fn minimal(design: &mut Design, knot: &Knot, edits: &mut Vec<(Pivot, Break)>) -> Result<(), Error> {
    let g = design.as_grid().ok_or(Error::Unsupported("join on a non-grid source"))?.clone();
    let sc = knot.scaffold();
    let mut uf = UnionFind::new(knot.strands().len());
    for c in knot.crossings() {
        let (a, b) = (c.over.strand, c.under.strand);
        if !knot.strand(a).closed || !knot.strand(b).closed {
            continue;
        }
        let EdgeRef::Pivot(p) = sc.edge_ref(c.edge) else { continue };
        if !g.is_user_pivot(p) || g.break_at(p) != Break::None {
            continue;
        }
        if uf.union(a.0 as usize, b.0 as usize) {
            design.set_break(p, Break::Horizontal)?;
            edits.push((p, Break::Horizontal));
        }
    }
    Ok(())
}

fn write_orbit(design: &mut Design, orbit: &Orbit, b: Break) -> Result<(), Error> {
    for OrbitMember { pivot, rotated } in &orbit.0 {
        design.set_break(*pivot, if *rotated { b.rotated() } else { b })?;
    }
    Ok(())
}

fn symmetric<R: RngCore>(
    design: &mut Design,
    ops: &[SymmetryOp],
    passes: u32,
    mut count: usize,
    rng: &mut R,
    edits: &mut Vec<(Pivot, Break)>,
) -> Result<usize, Error> {
    let mut list = orbits(&design.source, ops);
    for _ in 0..passes.max(1) {
        // Fisher–Yates with the injected generator.
        for i in (1..list.len()).rev() {
            let j = below(rng, i as u32 + 1) as usize;
            list.swap(i, j);
        }
        for orbit in &list {
            if count <= 1 {
                return Ok(count);
            }
            let g = design.as_grid().unwrap();
            let rep = orbit.0[0].pivot;
            let old = g.break_at(rep);
            let saved: Vec<(Pivot, Break)> = orbit.0.iter().map(|m| (m.pivot, g.break_at(m.pivot))).collect();
            for cand in [old.cycle(), old.cycle().cycle()] {
                write_orbit(design, orbit, cand)?;
                let n = design.weave()?.strands().len();
                if n < count {
                    count = n;
                    for m in &orbit.0 {
                        edits.push((m.pivot, if m.rotated { cand.rotated() } else { cand }));
                    }
                    break;
                }
                for (p, b) in &saved {
                    design.set_break(*p, *b)?;
                }
            }
        }
    }
    Ok(count)
}
