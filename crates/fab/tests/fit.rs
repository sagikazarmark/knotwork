//! Fit-to-length, fit-to-field and calibration.

use knotwork_core::{FitPolicy, fit_border};
use knotwork_fab::{
    CellRule, Exclusion, TearBridge, TearRecord, UnitRepeat, calibrate_pencil_offset, fit_to_field, fit_to_length,
    max_cells, tear_test_result,
};
use knotwork_geom::Quantity;
use knotwork_geom::kurbo::Size;
use proptest::prelude::*;

const UNIT: UnitRepeat = UnitRepeat { cells_per_repeat: 2, repeat_nominal_mm: 25.0, corner_cells: 0 };

#[test]
fn border_300_by_25_is_twelve_exact() {
    let c = fit_border(300.0, 25.0, 0.0, 0, FitPolicy::default());
    let fits = fit_to_length(300.0, &[], &UNIT, &c, 5.0);
    let best = fits[0];
    assert_eq!(best.repeats, 12);
    assert_eq!(best.stretch_pct, 0.0);
    assert_eq!(best.cell_mm, 12.5);
    assert_eq!(best.resulting_mm, 300.0);
    assert_eq!(best.spacer_mm, None);
    assert_eq!(best.closes_within_mm, 0.0);
}

#[test]
fn belt_with_buckle_gives_neighbours_and_a_spacer() {
    // 700 mm belt, 60 mm buckle: L_u = 640 = 25.6 repeats of 25 mm.
    let buckle = [Exclusion { label: "buckle".into(), length_mm: 60.0 }];
    let c = fit_border(640.0, 25.0, 0.0, 0, FitPolicy::default());
    let fits = fit_to_length(700.0, &buckle, &UNIT, &c, 5.0);
    let ns: Vec<u32> = fits.iter().map(|f| f.repeats).collect();
    assert!(ns.contains(&25) && ns.contains(&26), "{fits:?}");
    for f in fits.iter().filter(|f| f.spacer_mm.is_none()) {
        assert!(f.stretch_pct.abs() <= 5.0);
        assert!((f.resulting_mm - 640.0).abs() < 1e-9);
    }
    // ±1 % only: 26 squeezes 1.54 % (dropped), 25 stretches 2.4 % → spacer of 15 mm.
    let fits = fit_to_length(700.0, &buckle, &UNIT, &[], 1.0);
    assert_eq!(fits.len(), 1, "{fits:?}");
    assert_eq!(fits[0].repeats, 25);
    assert!((fits[0].spacer_mm.unwrap() - 15.0).abs() < 1e-9);
    assert_eq!(fits[0].cell_mm, 12.5);
    assert_eq!(fits[0].rounded().closes_within_mm, 15.0);
}

#[test]
fn field_fits_to_a_tenth() {
    // A4 with 10 mm margins, 3 mm Width at 0.3 cell → 10 mm cells.
    let a4 = size(210.0, 297.0);
    let rule = CellRule::from_width(3.0, Quantity::cell(0.3));
    let CellRule::Fixed { cell_mm } = rule else { panic!("{rule:?}") };
    assert!((cell_mm - 10.0).abs() < 1e-12);
    assert_eq!(max_cells(a4, 10.0, cell_mm), (19, 27));
    let fits = fit_to_field(a4, 10.0, rule, &[(19, 27), (20, 27), (12, 12)]);
    assert_eq!(fits.len(), 2, "20 columns overflow");
    let f = fits[0].rounded();
    assert_eq!((f.cols, f.rows), (19, 27));
    assert_eq!((f.resulting.width, f.resulting.height), (190.0, 270.0));
    assert_eq!((f.slack.width, f.slack.height), (0.0, 7.0));
    // An absolute Width leaves the cell free: the largest cell that fits.
    let fill = fit_to_field(a4, 10.0, CellRule::from_width(3.0, Quantity::mm(3.0)), &[(7, 9)]);
    let f = fill[0].rounded();
    assert_eq!(f.cell_mm, 27.1);
    assert_eq!((f.resulting.width, f.resulting.height), (190.0, 244.3));
}

#[test]
fn pencil_offset_is_half_the_excess() {
    let o = calibrate_pencil_offset(&[20.58, 20.62, 20.60], 20.0).unwrap();
    assert!((o - 0.30).abs() < 1e-12);
    assert!(calibrate_pencil_offset(&[20.6, 20.6], 20.0).is_none());
}

#[test]
fn tear_test_takes_the_smallest_survivor() {
    let b = |w, l, s| TearBridge { width_mm: w, length_mm: l, survived: s };
    let rec = TearRecord {
        bridges: vec![
            b(0.5, 5.0, false),
            b(1.0, 5.0, true),
            b(1.0, 20.0, true),
            b(1.0, 40.0, false),
            b(2.0, 40.0, true),
        ],
    };
    let out = tear_test_result(&rec).unwrap();
    assert_eq!(out.smallest_surviving_mm, 1.0);
    assert_eq!(out.min_bridge_mm, 1.25);
    assert_eq!(out.max_bridge_length_mm, 20.0);
    assert!(tear_test_result(&TearRecord { bridges: vec![b(1.0, 5.0, false)] }).is_none());
}

proptest! {
    #[test]
    fn length_fits_close_or_leave_a_short_spacer(
        target in 50.0f64..3000.0,
        repeat in 5.0f64..120.0,
        cells in 1u32..6,
        tol in 0.5f64..15.0,
    ) {
        let unit = UnitRepeat { cells_per_repeat: cells, repeat_nominal_mm: repeat, corner_cells: 0 };
        let c = fit_border(target, repeat, 0.0, 0, FitPolicy::Stretch { tolerance: tol / 100.0 });
        let fits = fit_to_length(target, &[], &unit, &c, tol);
        if target >= repeat * (1.0 - tol / 100.0) {
            prop_assert!(!fits.is_empty());
        }
        for f in &fits {
            let knotwork = f64::from(f.repeats * cells) * f.cell_mm;
            prop_assert!((knotwork - f.resulting_mm).abs() < 1e-6);
            match f.spacer_mm {
                None => {
                    prop_assert!(f.stretch_pct.abs() <= tol + 1e-6);
                    prop_assert!((f.resulting_mm - target).abs() < 1e-6 * target);
                }
                Some(s) => {
                    prop_assert!(s > 0.0 && s < repeat);
                    prop_assert!((f.resulting_mm + s - target).abs() < 1e-6 * target);
                }
            }
        }
        // Every stretch candidate from core survives the mm conversion.
        for cand in &c {
            prop_assert!(fits.iter().any(|f| f.repeats == cand.repeats && f.spacer_mm.is_none()));
        }
    }

    #[test]
    fn field_fits_never_overflow(w in 50.0f64..800.0, h in 50.0f64..800.0, m in 0.0f64..20.0,
                                 cols in 1u32..40, rows in 1u32..40, cell in 2.0f64..30.0) {
        for rule in [CellRule::Fixed { cell_mm: cell }, CellRule::Fill] {
            for f in fit_to_field(size(w, h), m, rule, &[(cols, rows)]) {
                prop_assert!(f.resulting.width <= w - 2.0 * m + 1e-6);
                prop_assert!(f.resulting.height <= h - 2.0 * m + 1e-6);
                prop_assert!(f.slack.width >= 0.0 && f.slack.height >= 0.0);
                prop_assert!((f.resulting.width + f.slack.width - (w - 2.0 * m)).abs() < 1e-6);
            }
        }
    }
}

fn size(w: f64, h: f64) -> Size {
    Size::new(w, h)
}
