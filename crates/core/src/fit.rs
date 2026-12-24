//! Border fitting at the model level: integer
//! repeat counts of a Unit along a path, in abstract units. `knotwork-fab` turns
//! the candidates into millimetres (`fit_to_length`).

use alloc::vec::Vec;

/// The default stretch tolerance of [`FitPolicy::Stretch`]: ±5 %.
pub const DEFAULT_FIT_TOLERANCE: f64 = 0.05;

/// Most candidates [`fit_border`] enumerates (a guard against absurd ratios).
pub const MAX_FIT_CANDIDATES: usize = 4096;

/// How a Border is fitted to its path. Serialised as
/// `{ "kind": "stretch", "tolerance": 0.05 } | { "kind": "spacer" } | { "kind": "exact" }`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum FitPolicy {
    /// Stretch or squeeze every Unit by the same ratio; accept repeat counts
    /// whose per-unit stretch `|s| ≤ tolerance` (a ratio: `0.05` = ±5 %).
    Stretch {
        /// Largest accepted `|stretch|`, a ratio (clamped to `0..=0.99`).
        tolerance: f64,
    },
    /// Keep the Unit's nominal length and leave a spacer (the remainder) at
    /// the end: the largest repeat count that fits.
    Spacer,
    /// Only repeat counts that fill the path exactly.
    Exact,
}

impl Default for FitPolicy {
    fn default() -> FitPolicy {
        FitPolicy::Stretch { tolerance: DEFAULT_FIT_TOLERANCE }
    }
}

/// One way to fill a path with Units.
///
/// Invariant: `repeats · unit_len · (1 + stretch) + spacer_units +
/// corner_count · corner_len = path_len` (to rounding).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FitCandidate {
    /// Number of Units `n ≥ 1`.
    pub repeats: u32,
    /// Per-unit stretch ratio: `0.02` = each Unit 2 % longer than nominal.
    pub stretch: f64,
    /// Remainder left as a spacer, in the path's units (0 unless
    /// [`FitPolicy::Spacer`]).
    pub spacer_units: f64,
    /// Corner units on the path (as passed to [`fit_border`]).
    pub corner_count: u32,
}

/// Enumerates repeat counts `n` of a Unit of length `unit_len_units` that fill
/// a path of `path_len_units` carrying `corner_count` Corner units of
/// `corner_len_units` each. Corner units are never stretched.
///
/// * [`FitPolicy::Stretch`]: every `n` whose per-unit stretch
///   `(path − corners) / (n · unit) − 1` is within the tolerance;
/// * [`FitPolicy::Spacer`]: the largest `n` with `n · unit ≤ path − corners`,
///   the remainder as `spacer_units` (stretch 0);
/// * [`FitPolicy::Exact`]: the `n` that fills the path exactly, if any.
///
/// Candidates are sorted by `|stretch|`, then by `n`. Empty when the inputs
/// are not finite, `unit_len_units ≤ 0`, or the corners leave no room for a
/// Unit. The corner count is an explicit parameter because it cannot be
/// derived from the lengths.
///
/// ```
/// use knotwork_core::{FitPolicy, fit_border};
/// // A 300-unit straight Border of 25-unit Units: exactly 12 repeats.
/// let c = fit_border(300.0, 25.0, 0.0, 0, FitPolicy::default());
/// assert_eq!(c.len(), 1);
/// assert_eq!((c[0].repeats, c[0].stretch), (12, 0.0));
/// ```
pub fn fit_border(
    path_len_units: f64,
    unit_len_units: f64,
    corner_len_units: f64,
    corner_count: u32,
    policy: FitPolicy,
) -> Vec<FitCandidate> {
    let mut out = Vec::new();
    let corner_len = if corner_count == 0 { 0.0 } else { corner_len_units };
    if !(path_len_units.is_finite() && unit_len_units.is_finite() && corner_len.is_finite())
        || unit_len_units <= 0.0
        || corner_len < 0.0
    {
        return out;
    }
    let avail = path_len_units - f64::from(corner_count) * corner_len;
    if avail <= 0.0 {
        return out;
    }
    let ratio = avail / unit_len_units;
    // Relative slack for "exact" comparisons.
    let eps = 1e-9 * ratio.max(1.0);
    let candidate =
        |n: u32, stretch: f64, spacer: f64| FitCandidate { repeats: n, stretch, spacer_units: spacer, corner_count };
    match policy {
        FitPolicy::Exact => {
            let n = libm::round(ratio);
            if n >= 1.0 && n <= f64::from(u32::MAX) && (ratio - n).abs() <= eps {
                out.push(candidate(n as u32, 0.0, 0.0));
            }
        }
        FitPolicy::Spacer => {
            let n = libm::floor(ratio + eps);
            if n >= 1.0 && n <= f64::from(u32::MAX) {
                let spacer = (avail - n * unit_len_units).max(0.0);
                let spacer = if spacer <= eps * unit_len_units { 0.0 } else { spacer };
                out.push(candidate(n as u32, 0.0, spacer));
            }
        }
        FitPolicy::Stretch { tolerance } => {
            let tol = if tolerance.is_finite() { tolerance.clamp(0.0, 0.99) } else { DEFAULT_FIT_TOLERANCE };
            let lo = libm::floor(ratio / (1.0 + tol)).max(1.0);
            let hi = libm::ceil(ratio / (1.0 - tol)).min(f64::from(u32::MAX));
            if lo > hi {
                return out;
            }
            let mut n = lo;
            while n <= hi && out.len() < MAX_FIT_CANDIDATES {
                let stretch = ratio / n - 1.0;
                let stretch = if stretch.abs() <= 1e-12 { 0.0 } else { stretch };
                if stretch.abs() <= tol + 1e-12 {
                    out.push(candidate(n as u32, stretch, 0.0));
                }
                n += 1.0;
            }
            out.sort_by(|a, b| a.stretch.abs().total_cmp(&b.stretch.abs()).then(a.repeats.cmp(&b.repeats)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_twelve() {
        let c = fit_border(300.0, 25.0, 0.0, 0, FitPolicy::default());
        assert_eq!(c, [FitCandidate { repeats: 12, stretch: 0.0, spacer_units: 0.0, corner_count: 0 }]);
        assert_eq!(fit_border(300.0, 25.0, 0.0, 0, FitPolicy::Exact)[0].repeats, 12);
        assert_eq!(fit_border(300.0, 25.0, 0.0, 0, FitPolicy::Spacer)[0].spacer_units, 0.0);
    }

    #[test]
    fn stretch_window_sorted() {
        // 305 / 25 = 12.2: n = 12 (+1.67 %) only within ±5 %; ±10 % adds 13 (−6.2 %).
        let c = fit_border(305.0, 25.0, 0.0, 0, FitPolicy::default());
        assert_eq!(c.iter().map(|c| c.repeats).collect::<Vec<_>>(), [12]);
        let c = fit_border(305.0, 25.0, 0.0, 0, FitPolicy::Stretch { tolerance: 0.10 });
        assert_eq!(c.iter().map(|c| c.repeats).collect::<Vec<_>>(), [12, 13]);
        assert!(c[0].stretch > 0.0 && c[1].stretch < 0.0);
    }

    #[test]
    fn spacer_and_exact() {
        let c = fit_border(310.0, 25.0, 0.0, 0, FitPolicy::Spacer);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].repeats, 12);
        assert!((c[0].spacer_units - 10.0).abs() < 1e-9);
        assert!(fit_border(310.0, 25.0, 0.0, 0, FitPolicy::Exact).is_empty());
    }

    #[test]
    fn corners_take_their_share() {
        // A 4-corner frame: 4 × 30 of corners leaves 280 = 14 × 20.
        let c = fit_border(400.0, 20.0, 30.0, 4, FitPolicy::Exact);
        assert_eq!(c[0].repeats, 14);
        assert_eq!(c[0].corner_count, 4);
        assert!(fit_border(100.0, 20.0, 30.0, 4, FitPolicy::default()).is_empty());
    }

    #[test]
    fn degenerate_inputs() {
        assert!(fit_border(f64::NAN, 25.0, 0.0, 0, FitPolicy::default()).is_empty());
        assert!(fit_border(300.0, 0.0, 0.0, 0, FitPolicy::default()).is_empty());
        assert!(fit_border(10.0, 25.0, 0.0, 0, FitPolicy::Spacer).is_empty());
        // Short paths may still stretch a single Unit.
        assert_eq!(fit_border(24.0, 25.0, 0.0, 0, FitPolicy::default())[0].repeats, 1);
    }
}
