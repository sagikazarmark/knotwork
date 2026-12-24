//! S4: importers and exporters.
#![cfg(feature = "import")]

use knotwork_core::{Break, Cell, Design, GridSource, Pivot};
use knotwork_format::export;
use knotwork_format::import::{ImportError, Loss, ascii, celtic_knot_maker_url};
use proptest::prelude::*;

fn breaks(d: &Design) -> Vec<(i32, i32, Break)> {
    d.as_grid().unwrap().breaks.iter().map(|(p, b)| (p.x, p.y, *b)).collect()
}

#[test]
fn celtic_knot_maker_links() {
    // 3×3: 12 inner crossings → 4 letters; j = 9 → trits (1, 0, 0), b = 1 → (0, 0, 1).
    let url = "https://example.org/celtic/#cols=3&rows=3&k=jaab&style=2";
    let imp = celtic_knot_maker_url(url).unwrap();
    let g = imp.document.design.as_grid().unwrap();
    assert_eq!((g.cols, g.rows.floor()), (3, 3));
    assert_eq!(breaks(&imp.document.design), vec![(2, 1, Break::Horizontal), (4, 5, Break::Horizontal)]);
    assert!(!imp.document.design.global_flip);
    assert_eq!(imp.report.source, "celtic-knot-maker");
    assert!(matches!(imp.report.losses[0], Loss::Style(_)));
    assert_eq!(imp.report.losses[1], Loss::Ignored("parameter \"style\"".into()));
    assert!(imp.document.meta.notes.as_deref().unwrap().contains(url));
    // `_` is 26 = (2, 2, 2); the query form works too.
    let imp = celtic_knot_maker_url("?cols=2&rows=2&k=__").unwrap();
    assert_eq!(
        breaks(&imp.document.design),
        vec![(2, 1, Break::Vertical), (1, 2, Break::Vertical), (3, 2, Break::Vertical), (2, 3, Break::Vertical)]
    );
    assert_eq!(celtic_knot_maker_url("#cols=3&rows=3&k=aaa"), Err(ImportError::Length { expected: 4, found: 3 }));
    assert!(matches!(celtic_knot_maker_url("#cols=3&rows=3&k=aaA!"), Err(ImportError::Syntax { col: 3, .. })));
    assert_eq!(celtic_knot_maker_url("#rows=3&k=aaaa"), Err(ImportError::Missing("cols")));
    assert!(matches!(celtic_knot_maker_url("#cols=0&rows=3&k="), Err(ImportError::Dimensions(_))));
    // Plain 5×7 matches the Document's Compact code path.
    let n = 2 * 35 - 12;
    let imp = celtic_knot_maker_url(&format!("#cols=5&rows=7&k={}", "a".repeat((n as usize).div_ceil(3)))).unwrap();
    assert_eq!(imp.document.design, Design::grid(GridSource::new(5, 7)));
}

#[test]
fn ascii_map_golden() {
    let mut d = Design::grid(GridSource::new(3, 2));
    d.set_break(Pivot::new(2, 1), Break::Vertical).unwrap();
    d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
    d.set_break(Pivot::new(5, 2), Break::Horizontal).unwrap();
    let (text, losses) = export::ascii(&d).unwrap();
    assert_eq!(text, "3 2\nx x x x\n  |\nx x-x-x\n\nx x x x\n");
    assert!(losses.is_empty());
    let imp = ascii(&text).unwrap();
    assert_eq!(imp.document.design, d);
    assert!(imp.report.losses.is_empty());
}

#[test]
fn ascii_import_rules() {
    // Boundary Breaks are redundant and reported; `.`, `o`, `X` and short lines are fine.
    let imp = ascii("2 1\nX-o.x\n| . |\nx\n").unwrap();
    assert!(breaks(&imp.document.design).is_empty());
    assert_eq!(imp.report.losses.len(), 3);
    assert!(matches!(ascii("2 1\nx x x\n  x\nx x x\n"), Err(ImportError::Syntax { line: 3, col: 3, .. })));
    assert!(ascii("2 1\nx-x-x\n").is_ok(), "missing lines are blank");
    assert!(matches!(ascii("2 1\nx x x\n\nx x x\nx\n"), Err(ImportError::Dimensions(_))));
    assert!(matches!(ascii("2 1\nx x x x\n"), Err(ImportError::Dimensions(_))));
    assert!(matches!(ascii("2\n"), Err(ImportError::Syntax { line: 1, .. })));
    assert!(matches!(ascii(""), Err(ImportError::Missing(_))));
}

#[test]
fn ascii_export_losses() {
    let mut d = Design::grid(GridSource::new(3, 3));
    d.set_mask(Cell::new(1, 1), true).unwrap();
    d.global_flip = true;
    let (_, losses) = export::ascii(&d).unwrap();
    assert_eq!(losses.len(), 2);
    assert!(export::ascii(&Design::free(knotwork_core::FreeSource::polygon(3, 1.0))).is_err());
}

proptest! {
    #[test]
    fn ascii_round_trip(cols in 1..=24u32, rows in 1..=24u32, picks in proptest::collection::vec(0..5u8, 1200)) {
        let mut g = GridSource::new(cols, rows);
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        for (p, k) in pivots.iter().zip(picks) {
            match k {
                0 => { g.breaks.insert(*p, Break::Horizontal); }
                1 => { g.breaks.insert(*p, Break::Vertical); }
                _ => {}
            }
        }
        let d = Design::grid(g);
        let (text, losses) = export::ascii(&d).unwrap();
        prop_assert!(losses.is_empty());
        let imp = ascii(&text).unwrap();
        prop_assert_eq!(imp.document.design, d);
    }
}
