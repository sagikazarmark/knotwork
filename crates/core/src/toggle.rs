//! Toggle prediction without re-tracing.

use crate::scaffold::NONE;
use crate::weave::{HalfPass, Knot, StrandId, Validity};
use crate::{Break, Design, EdgeKey, EdgeRef, EdgeState, Error, Pivot, WeaveMode};

/// The predicted effect of changing one Break.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleEffect {
    /// Change in the Strand count: −1, 0 or +1 (larger magnitudes only in fallbacks).
    pub delta: i8,
    /// True when the prediction came from the local rule rather than a re-trace.
    pub exact: bool,
    /// The two Strands that merge, when `delta == −1`.
    pub merged: Option<(StrandId, StrandId)>,
    /// The Strand that splits, when `delta == +1`.
    pub split: Option<StrandId>,
    /// Validity after the change.
    pub new_validity: Validity,
}

/// What the medial graph's two links at an edge become: index of the pairing of
/// the four corners `[A-left, A-right, B-left, B-right]`.
fn pairing(state: EdgeState) -> [(usize, usize); 2] {
    match state {
        EdgeState::Cross | EdgeState::Flip => [(0, 2), (1, 3)],
        EdgeState::WallAlong => [(0, 3), (1, 2)],
        EdgeState::WallAcross => [(0, 1), (2, 3)],
    }
}

/// Local prediction of the Strand-count change of setting edge `e` to `new`.
/// `None` when the local rule does not apply (Terminations or degenerate corners).
pub(crate) fn predict(
    knot: &Knot,
    e: EdgeKey,
    new: EdgeState,
) -> Option<(i8, Option<(StrandId, StrandId)>, Option<StrandId>)> {
    let sc = knot.scaffold();
    let old = sc.edge_state(e);
    if pairing(old) == pairing(new) {
        return Some((0, None, None));
    }
    let a = 2 * e.0;
    let b = a + 1;
    let corners = [a, sc.raw_cw(a), b, sc.raw_cw(b)];
    if sc.has_merges() || corners.iter().any(|c| sc.is_terminated(*c)) {
        return None;
    }
    // The two links at e start at the route states whose dart is a or b; the port a
    // link enters e by is fixed by that state: (a,L)=0, (a,R)=1, (b,L)=2, (b,R)=3.
    let mut links = [(0u32, 0u32, 0usize); 2];
    let mut n = 0;
    for (port, s) in [2 * a, 2 * a + 1, 2 * b, 2 * b + 1].into_iter().enumerate() {
        let (strand, idx) = knot.corner_at[sc.corner_code(s) as usize];
        if strand == NONE {
            return None;
        }
        let st = knot.strand(StrandId(strand));
        if !st.closed {
            return None;
        }
        if st.route[idx as usize] == HalfPass::from_code(s) {
            if n == 2 {
                return None;
            }
            links[n] = (strand, idx, port);
            n += 1;
        }
    }
    if n != 2 {
        return None;
    }
    let partner = |pairs: [(usize, usize); 2], c: usize| {
        pairs
            .iter()
            .find_map(|(x, y)| {
                if *x == c {
                    Some(*y)
                } else if *y == c {
                    Some(*x)
                } else {
                    None
                }
            })
            .unwrap()
    };
    let (old_p, new_p) = (pairing(old), pairing(new));
    let [(s1, i1, p1), (s2, i2, p2)] = links;
    // Removing the two links leaves arcs between ports; reconnect with the new pairing.
    let (arcs, before) = if s1 != s2 {
        ([(partner(old_p, p1), p1), (partner(old_p, p2), p2)], 2)
    } else {
        let ((_, lo), (_, hi)) = if i1 < i2 { ((i1, p1), (i2, p2)) } else { ((i2, p2), (i1, p1)) };
        ([(partner(old_p, lo), hi), (partner(old_p, hi), lo)], 1)
    };
    let mut uf = crate::scaffold::UnionFind::new(4);
    let mut cycles = 4;
    for (x, y) in arcs.into_iter().chain(new_p) {
        if uf.union(x, y) {
            cycles -= 1;
        }
    }
    let delta = cycles as i8 - before;
    match delta {
        -1 => Some((-1, Some((StrandId(s1.min(s2)), StrandId(s1.max(s2)))), None)),
        1 => Some((1, None, Some(StrandId(s1)))),
        d => Some((d, None, None)),
    }
}

impl Design {
    /// Predicts the effect of setting `pivot` to `to` on `knot` (which must be the
    /// Knot of this Design), without re-tracing when the local rule applies.
    pub fn toggle_break(&self, knot: &Knot, pivot: Pivot, to: Break) -> Result<ToggleEffect, Error> {
        self.source.check_pivot(pivot)?;
        let sc = knot.scaffold();
        let e = sc.edge_at(EdgeRef::Pivot(pivot)).ok_or(Error::InvalidPivot(pivot))?;
        let mut next = self.clone();
        next.set_break(pivot, to)?;
        let new_state = {
            let flip = self.flips.contains(&EdgeRef::Pivot(pivot));
            match self.source.break_state(pivot, to) {
                EdgeState::Cross if flip => EdgeState::Flip,
                s => s,
            }
        };
        let local = predict(knot, e, new_state);
        let simple = matches!(self.weave, WeaveMode::Plain)
            && self.flips.is_empty()
            && !sc.has_terminations()
            && *knot.validity() == Validity::Alternating;
        match local {
            Some((delta, merged, split)) => {
                let new_validity = if simple { Validity::Alternating } else { next.weave()?.validity().clone() };
                Ok(ToggleEffect { delta, exact: true, merged, split, new_validity })
            }
            None => {
                let k = next.weave()?;
                let delta = k.strands().len() as i64 - knot.strands().len() as i64;
                Ok(ToggleEffect {
                    delta: delta.clamp(-128, 127) as i8,
                    exact: false,
                    merged: None,
                    split: None,
                    new_validity: k.validity().clone(),
                })
            }
        }
    }
}
