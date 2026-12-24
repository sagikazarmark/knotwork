//! `fit_border` properties.

use knotwork_core::{FitPolicy, fit_border};
use proptest::prelude::*;

proptest! {
    #[test]
    fn stretch_candidates_close_the_path(
        path in 1.0f64..5000.0,
        unit in 1.0f64..200.0,
        corner in 0.0f64..50.0,
        corners in 0u32..5,
        tol in 0.0f64..0.3,
    ) {
        let c = fit_border(path, unit, corner, corners, FitPolicy::Stretch { tolerance: tol });
        for f in &c {
            prop_assert!(f.repeats >= 1);
            prop_assert!(f.stretch.abs() <= tol + 1e-9, "{f:?} outside ±{tol}");
            prop_assert_eq!(f.spacer_units, 0.0);
            prop_assert_eq!(f.corner_count, corners);
            let closed = f64::from(f.repeats) * unit * (1.0 + f.stretch) + f64::from(corners) * corner;
            prop_assert!((closed - path).abs() <= 1e-6 * path.max(1.0), "{closed} != {path}");
        }
        // Sorted by |stretch|, then n.
        for w in c.windows(2) {
            let (a, b) = (w[0].stretch.abs(), w[1].stretch.abs());
            prop_assert!(a < b || (a == b && w[0].repeats < w[1].repeats));
        }
        // Every n within tolerance is listed.
        let avail = path - f64::from(corners) * corner;
        if avail > 0.0 {
            let n = (avail / unit).round().max(1.0);
            if (avail / (n * unit) - 1.0).abs() <= tol - 1e-9 {
                prop_assert!(c.iter().any(|f| f64::from(f.repeats) == n));
            }
        }
    }

    #[test]
    fn spacer_is_the_remainder(path in 1.0f64..5000.0, unit in 1.0f64..200.0) {
        let c = fit_border(path, unit, 0.0, 0, FitPolicy::Spacer);
        if path < unit {
            prop_assert!(c.is_empty());
        } else {
            prop_assert_eq!(c.len(), 1);
            let f = c[0];
            prop_assert!(f.spacer_units >= 0.0 && f.spacer_units < unit + 1e-9);
            prop_assert!((f64::from(f.repeats) * unit + f.spacer_units - path).abs() < 1e-6 * path);
        }
    }

    #[test]
    fn exact_divides(n in 1u32..500, unit in 1.0f64..100.0) {
        let path = f64::from(n) * unit;
        let c = fit_border(path, unit, 0.0, 0, FitPolicy::Exact);
        prop_assert_eq!(c.len(), 1);
        prop_assert_eq!(c[0].repeats, n);
    }
}
