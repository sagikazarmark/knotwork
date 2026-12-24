//! Terminations library helpers: moving a Termination along
//! its strand piece by one Pass, and the canonical *Move Termination by one Pass*
//! fix for the parity rule.

use alloc::vec::Vec;

use crate::weave::{HalfPass, Knot, StrandId};
use crate::{DartKey, DartRef, Design, Error, Hand, Termination};

/// Which way along the Strand a Termination is moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassStep {
    /// In the direction of the corner's left-hand half-pass (leaving along its dart).
    Forward,
    /// The other way.
    Back,
}

/// The stable reference of a corner (the Left hand of its dart).
pub fn corner_ref(knot: &Knot, corner: DartKey) -> DartRef {
    let sc = knot.scaffold();
    DartRef { edge: sc.edge_ref(corner.edge()), end: corner.end(), hand: Hand::Left }
}

/// The corner reached from `corner` by walking along the strand piece through
/// exactly one Crossing (Merges followed), `step` deciding the direction; `None`
/// when no Crossing is met (a crossing-free loop).
pub fn corner_one_pass_along(knot: &Knot, corner: DartKey, step: PassStep) -> Option<DartKey> {
    let sc = knot.scaffold();
    let forward = HalfPass { dart: corner, hand: Hand::Left };
    let mut h = match step {
        PassStep::Forward => forward,
        PassStep::Back => sc.reverse_half_pass(forward),
    };
    for _ in 0..=2 * sc.dart_count() {
        let crossed = sc.edge_state(h.dart.edge()).is_crossing();
        h = sc.walk_next_half_pass(h);
        if crossed {
            return Some(sc.corner_of(h));
        }
    }
    None
}

/// Moves Termination `index` of `design` (whose Knot is `knot`) one Pass along
/// its strand piece and returns the edited Design. Fails when the
/// index is out of range, the Termination's corner does not exist, no Crossing
/// is met, or the target corner is already cut or merged.
pub fn move_termination_by_one_pass(
    design: &Design,
    knot: &Knot,
    index: usize,
    step: PassStep,
) -> Result<Design, Error> {
    let t = design.terminations.get(index).ok_or(Error::Unsupported("no Termination with that index"))?;
    let sc = knot.scaffold();
    let from = corner_of_ref(knot, t.at).ok_or(Error::InvalidTermination(t.at))?;
    let to = corner_one_pass_along(knot, from, step).ok_or(Error::InvalidTermination(t.at))?;
    let busy = sc.termination_at(to).is_some_and(|_| !sc.is_run_off(to))
        || sc.merges().any(|(a, b)| a == to || b == to)
        || design.terminations.iter().any(|u| corner_of_ref(knot, u.at) == Some(to));
    if busy || to == from {
        return Err(Error::InvalidTermination(t.at));
    }
    let mut out = design.clone();
    out.terminations[index] = Termination { at: corner_ref(knot, to), kind: t.kind.clone() };
    Ok(out)
}

/// The corner a stored reference names in `knot`'s Scaffold.
pub fn corner_of_ref(knot: &Knot, r: DartRef) -> Option<DartKey> {
    let sc = knot.scaffold();
    let d = sc.edge_at(r.edge)?.dart(r.end);
    Some(match r.hand {
        Hand::Left => d,
        Hand::Right => sc.cw(d),
    })
}

/// *Move Termination by one Pass*: re-places one of the Design's
/// Terminations at an end of `strand` one Pass along (forward or back), trying
/// the end and start Terminations in turn, and returns the first Design whose
/// Knot has fewer Strands breaking the parity rule. `None` when no move helps or
/// neither end of the Strand is a Termination of the Design.
pub fn fix_termination_parity(design: &Design, knot: &Knot, strand: StrandId) -> Option<Design> {
    let s = knot.strands().get(strand.0 as usize)?;
    let sc = knot.scaffold();
    let ends = [s.end.map(|h| sc.corner_of(h)), s.route.first().map(|h| sc.corner_of(*h))];
    let before = knot.termination_parity().len();
    let mut tried = Vec::new();
    for corner in ends.into_iter().flatten() {
        let Some(i) = design.terminations.iter().position(|t| corner_of_ref(knot, t.at) == Some(corner)) else {
            continue;
        };
        for step in [PassStep::Forward, PassStep::Back] {
            if tried.contains(&(i, step)) {
                continue;
            }
            tried.push((i, step));
            let Ok(next) = move_termination_by_one_pass(design, knot, i, step) else { continue };
            if let Ok(k) = next.weave()
                && k.termination_parity().len() < before
            {
                return Some(next);
            }
        }
    }
    None
}
