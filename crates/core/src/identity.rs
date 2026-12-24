//! Stable Strand identity across edits.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::weave::{Knot, StrandId};

fn corner_keys(knot: &Knot) -> Vec<Vec<(u64, u8)>> {
    let sc = knot.scaffold();
    knot.strands()
        .iter()
        .map(|s| {
            if let Some(v) = s.around {
                return Vec::from([(sc.vertex_origin(v).key(), 2)]);
            }
            s.route
                .iter()
                .map(|h| {
                    let c = sc.corner_of(*h);
                    (sc.edge_origin(c.edge()).key(), (c.0 & 1) as u8)
                })
                .collect()
        })
        .collect()
}

/// Pairs the Strands of `old` with those of `new` by the number of shared strand
/// pieces (corners, addressed by stable Pivot/edge origins), greedily from the
/// largest overlap; ties go to the longer route, then the lower ids. Strands whose
/// route is unchanged always map to themselves.
pub fn strand_identity_match(old: &Knot, new: &Knot) -> BTreeMap<StrandId, StrandId> {
    fast_match(old, new).unwrap_or_else(|| slow_match(old, new))
}

fn slow_match(old: &Knot, new: &Knot) -> BTreeMap<StrandId, StrandId> {
    let old_keys = corner_keys(old);
    let new_keys = corner_keys(new);
    let mut owner: BTreeMap<(u64, u8), u32> = BTreeMap::new();
    for (i, ks) in old_keys.iter().enumerate() {
        for k in ks {
            owner.insert(*k, i as u32);
        }
    }
    let mut counts: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for (j, ks) in new_keys.iter().enumerate() {
        for k in ks {
            if let Some(i) = owner.get(k) {
                *counts.entry((*i, j as u32)).or_default() += 1;
            }
        }
    }
    let mut cands: Vec<(u32, u32, u32)> = counts.into_iter().map(|((i, j), c)| (c, i, j)).collect();
    cands.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| new_keys[b.2 as usize].len().cmp(&new_keys[a.2 as usize].len()))
            .then_with(|| (a.1, a.2).cmp(&(b.1, b.2)))
    });
    let mut used_old = alloc::vec![false; old_keys.len()];
    let mut used_new = alloc::vec![false; new_keys.len()];
    let mut out = BTreeMap::new();
    for (_, i, j) in cands {
        if !used_old[i as usize] && !used_new[j as usize] {
            used_old[i as usize] = true;
            used_new[j as usize] = true;
            out.insert(StrandId(i), StrandId(j));
        }
    }
    out
}

/// A Break toggle keeps dart keys. Resizing a Grid renumbers them, but the
/// Pivot and dart end still identify the same corner as in `corner_keys`.
fn fast_match(old: &Knot, new: &Knot) -> Option<BTreeMap<StrandId, StrandId>> {
    let (a, b) = (old.scaffold(), new.scaffold());
    if a.has_terminations()
        || b.has_terminations()
        || old.strands().iter().chain(new.strands()).any(|s| s.around.is_some())
    {
        return None;
    }
    let same_keys = a.dart_count() == b.dart_count()
        && a.vertex_count() == b.vertex_count()
        && a.edges().all(|e| a.edge_origin(e) == b.edge_origin(e));
    if !same_keys && !(a.has_grid_lookup() && b.has_grid_lookup()) {
        return None;
    }
    // (count, old, new) candidates, accumulated per new Strand.
    let mut cands: Vec<(u32, u32, u32)> = Vec::new();
    // One long Strand can overlap hundreds of old Strands after a resize.
    // Clear only the counters touched by this route.
    let mut counts = alloc::vec![0u32; old.strands().len()];
    let mut touched = Vec::new();
    for (j, s) in new.strands().iter().enumerate() {
        for h in &s.route {
            let corner = b.corner_of(*h);
            let old_corner = if same_keys {
                corner
            } else {
                let Some(edge) = a.edge_at(b.edge_ref(corner.edge())) else { continue };
                edge.dart(corner.end())
            };
            let (owner, _) = old.corner_at[old_corner.0 as usize];
            let count = &mut counts[owner as usize];
            if *count == 0 {
                touched.push(owner);
            }
            *count += 1;
        }
        for owner in touched.drain(..) {
            cands.push((core::mem::take(&mut counts[owner as usize]), owner, j as u32));
        }
    }
    let new_len = |j: u32| new.strands()[j as usize].route.len();
    cands.sort_unstable_by(|x, y| {
        y.0.cmp(&x.0).then_with(|| new_len(y.2).cmp(&new_len(x.2))).then_with(|| (x.1, x.2).cmp(&(y.1, y.2)))
    });
    let mut used_old = alloc::vec![false; old.strands().len()];
    let mut used_new = alloc::vec![false; new.strands().len()];
    let mut out = BTreeMap::new();
    for (_, i, j) in cands {
        if !used_old[i as usize] && !used_new[j as usize] {
            used_old[i as usize] = true;
            used_new[j as usize] = true;
            out.insert(StrandId(i), StrandId(j));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Break, Design, GridSource};

    #[test]
    fn resizing_preserves_origin_overlap_and_ties() {
        for (cols, rows) in [(2, 3), (6, 6), (7, 5), (31, 32)] {
            let mut d = Design::grid(GridSource::new(cols, rows));
            d.set_break(crate::Pivot::new(2, 1), Break::Horizontal).unwrap();
            let edited = d.weave().unwrap();
            for (w, h) in [(cols + 1, rows), (rows, cols), (cols, rows + 2)] {
                let resized = Design::grid(GridSource::new(w, h)).weave().unwrap();
                for (a, b) in [(&edited, &resized), (&resized, &edited)] {
                    assert_eq!(fast_match(a, b).unwrap(), slow_match(a, b), "{cols}×{rows} ↔ {w}×{h}");
                }
            }
        }
    }

    #[test]
    fn fast_path_equals_slow_path() {
        let mut d = Design::grid(GridSource::new(7, 5));
        for (i, p) in d.as_grid().unwrap().user_pivots().collect::<Vec<_>>().into_iter().enumerate() {
            if i % 5 == 0 {
                d.set_break(p, if i % 2 == 0 { Break::Horizontal } else { Break::Vertical }).unwrap();
            }
        }
        let k1 = d.weave().unwrap();
        for p in d.as_grid().unwrap().user_pivots().collect::<Vec<_>>() {
            for b in [Break::None, Break::Horizontal, Break::Vertical] {
                let mut d2 = d.clone();
                d2.set_break(p, b).unwrap();
                let k2 = d2.weave().unwrap();
                assert_eq!(fast_match(&k1, &k2).unwrap(), slow_match(&k1, &k2), "{p:?} {b:?}");
            }
        }
    }
}
