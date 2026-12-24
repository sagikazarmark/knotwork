//! Pencil offset and kerf as polygon offsets.

use alloc::vec::Vec;

use crate::poly::{Booleans, IntOverlay, Polygon, Polys};
use crate::{Error, Tolerances};

/// What an offset of [`apply_offset`] is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OffsetKind {
    /// Shrink every **window** (cut-away area) by `δ`, so a pencil or marker
    /// tracing the cut edge draws the Ribbon at its intended Width. The input
    /// are the windows (e.g. [`crate::MaterialMap::windows`]); holes in a
    /// window (material inside it) grow.
    PencilInset,
    /// Kerf compensation (`KerfMode::Baked`): grow every outer
    /// contour by `δ = kerf/2` and shrink every hole by the same, so parts come
    /// out to size. The input are the **parts that are kept** — for a stencil
    /// the material (Frame ∖ windows), whose holes are the windows; a 40 mm
    /// square part becomes 40.2 mm and a 40 mm hole 39.8 mm at kerf 0.2.
    /// (Applying it to the windows themselves would enlarge them — wrong for a
    /// stencil.) `KerfMode::Cam` leaves the geometry untouched: do not call this.
    KerfOuter,
}

/// Offsets polygons by `delta_mm ≥ 0` with round joins at the 1 µm Boolean
/// scale: [`OffsetKind::PencilInset`] buffers by `−δ`,
/// [`OffsetKind::KerfOuter`] by `+δ`.
///
/// **Sanity**: refuses with [`Error::OffsetTooLarge`] when
/// the offset would close something the cutter must keep open — a window
/// (PencilInset) or a hole (KerfOuter) vanishing, splitting at a neck or
/// merging with a neighbour — i.e. when `δ ≥ ½ · narrowest width` of a
/// window or hole. Necks that are already closed at 2 µm (ribbons touching at a
/// point) do not count. The error carries the largest safe `δ` (to about
/// 1 µm). Use [`apply_offset_with_gap`] to also enforce `δ < ½ · gap`.
/// `δ = 0` returns the input unchanged; a negative or non-finite `δ` is
/// [`Error::InvalidOffset`].
pub fn apply_offset(polys: &Polys, delta_mm: f64, kind: OffsetKind) -> Result<Polys, Error> {
    offset(polys, delta_mm, kind, None)
}

/// [`apply_offset`] that also refuses `δ ≥ ½ · gap_mm` (the full rule
/// `δ ≥ ½ · min(gap, min window width)`; fab's check C12).
pub fn apply_offset_with_gap(polys: &Polys, delta_mm: f64, kind: OffsetKind, gap_mm: f64) -> Result<Polys, Error> {
    offset(polys, delta_mm, kind, Some(gap_mm))
}

fn offset(polys: &Polys, delta_mm: f64, kind: OffsetKind, gap_mm: Option<f64>) -> Result<Polys, Error> {
    if !delta_mm.is_finite() || delta_mm < 0.0 {
        return Err(Error::InvalidOffset { delta_mm });
    }
    let b = IntOverlay::new(&Tolerances::default());
    let grid = b.scale_mm;
    let gap_max = gap_mm.filter(|g| g.is_finite()).map(|g| (0.5 * g - grid).max(0.0));
    if delta_mm == 0.0 {
        return Ok(polys.clone());
    }
    // What must stay open: the windows themselves, or the holes as polygons.
    let open = match kind {
        OffsetKind::PencilInset => polys.clone(),
        OffsetKind::KerfOuter => Polys {
            polygons: polys
                .polygons
                .iter()
                .flat_map(|g| g.holes.iter())
                .map(|h| Polygon { outer: h.iter().rev().copied().collect(), holes: Vec::new() })
                .collect(),
        },
    };
    let eps = 2.0 * grid;
    let sig = |d: f64| {
        let r = b.buffer(&open, -d);
        (r.len(), r.hole_count())
    };
    if !open.is_empty() && delta_mm > eps {
        let base = sig(eps);
        if sig(delta_mm) != base {
            // Bisect for the largest δ that keeps the topology.
            let (mut lo, mut hi) = (eps, delta_mm);
            while hi - lo > 0.5 * grid {
                let mid = 0.5 * (lo + hi);
                if sig(mid) == base {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let lo = libm::floor(lo / grid) * grid;
            let max_mm = gap_max.map_or(lo, |g| g.min(lo));
            return Err(Error::OffsetTooLarge { delta_mm, max_mm });
        }
    }
    if let Some(g) = gap_max
        && delta_mm > g
    {
        return Err(Error::OffsetTooLarge { delta_mm, max_mm: g });
    }
    let d = match kind {
        OffsetKind::PencilInset => -delta_mm,
        OffsetKind::KerfOuter => delta_mm,
    };
    Ok(b.buffer(polys, d))
}
