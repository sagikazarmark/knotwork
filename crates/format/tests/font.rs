//! S4: font-tile importers — KNOTS Zoo ligatures / PUA and the ClanBadge keymap.
#![cfg(feature = "import")]

use knotwork_core::{Border, Break, Cell, Design, GridSource, Pivot, SideSet};
use knotwork_format::import::{ImportError, Keymap, Loss, font_tiles};
use proptest::prelude::*;

fn zoo(s: &str) -> Result<knotwork_format::import::Imported, ImportError> {
    font_tiles(s, Keymap::KnotsZoo)
}

fn badge(s: &str) -> Result<knotwork_format::import::Imported, ImportError> {
    font_tiles(s, Keymap::ClanBadge)
}

fn grid(d: &Design) -> &GridSource {
    d.as_grid().unwrap()
}

fn breaks(d: &Design) -> Vec<(i32, i32, Break)> {
    grid(d).breaks.iter().map(|(p, b)| (p.x, p.y, *b)).collect()
}

/// The generator's `E000` encoding of a ligature (`cell.py`, `cut.py`).
fn pua(lig: &str) -> char {
    let v = |c: char| match c {
        'O' => 0,
        'X' => 1,
        'I' => 2,
        'H' => 3,
        'B' => 4,
        _ => unreachable!(),
    };
    let c: Vec<u32> = lig.chars().map(v).collect();
    char::from_u32(0xE100 + 125 * c[0] + 25 * c[1] + 5 * c[2] + c[3]).unwrap()
}

#[test]
fn knots_zoo_golden() {
    // A(0,0) OIXO, B(1,0) OOOI, C(0,1) XOOO, D(1,1) OOOO (empty → masked).
    let text = "OIXOOOOI\nXOOOOOOO\n";
    let imp = zoo(text).unwrap();
    let d = &imp.document.design;
    let mut want = GridSource::new(2, 2);
    want.breaks.insert(Pivot::new(2, 1), Break::Horizontal); // I across a vertical side
    want.masks.insert(Cell::new(1, 1));
    assert_eq!(grid(d), &want);
    assert!(!d.global_flip);
    assert!(imp.report.losses.is_empty(), "{:?}", imp.report.losses);
    assert_eq!(imp.report.source, "knots-zoo");
    assert!(imp.report.assumptions.iter().any(|a| a.contains("OOOO")));
    // Lower case, separators and the PUA encoding give the same Grid.
    assert_eq!(zoo("oixo oooi\n\nxooo  oooo").unwrap().document.design, *d);
    let p: String = [pua("OIXO"), pua("OOOI"), '\n', pua("XOOO"), pua("OOOO")].iter().collect();
    assert_eq!(p.chars().next(), Some('\u{e137}'));
    let imp = zoo(&p).unwrap();
    assert_eq!(imp.document.design, *d);
    assert!(imp.report.assumptions.iter().any(|a| a.contains("U+E100")));
}

#[test]
fn knots_zoo_sides() {
    // O along the side (Wall-across), I across it (Wall-along), X a crossing.
    let two = |a: &str, b: &str| zoo(&format!("{a}{b}")).unwrap();
    assert!(breaks(&two("OXOO", "OOOX").document.design).is_empty());
    assert_eq!(breaks(&two("OIOO", "OOOI").document.design), vec![(2, 1, Break::Horizontal)]);
    let imp = zoo("XOXO\nXOXO").unwrap(); // a vertical 1×2 twist: shared side X.
    assert!(breaks(&imp.document.design).is_empty());
    let imp = zoo("OOIO\nIOOO").unwrap(); // shared horizontal side I → Vertical Break.
    assert_eq!(breaks(&imp.document.design), vec![(1, 2, Break::Vertical)]);
    let imp = zoo("XIOO OOOI").unwrap(); // N perimeter X on one cell of two → closed, reported.
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Approximate(m) if m.contains("perimeter"))));
}

#[test]
fn knots_zoo_zoomorphs_mismatches_and_borders() {
    // A head facing a beak across the shared side: closed turn-back, reported.
    let imp = zoo("OHOO OOOB").unwrap();
    assert_eq!(breaks(&imp.document.design), vec![(2, 1, Break::Vertical)]);
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Unsupported(m) if m.contains("zoomorph"))));
    // Disagreeing neighbours: the west cell wins.
    let imp = zoo("OXOO OOOI").unwrap();
    assert!(breaks(&imp.document.design).is_empty());
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Approximate(m) if m.contains("(2, 1)"))));
    // Twisted on every perimeter side → open border on all sides.
    let imp = zoo("XXXX").unwrap();
    assert_eq!(grid(&imp.document.design).border, Border::Open { sides: SideSet::ALL });
    // Short rows are padded with masked cells.
    let imp = zoo("OXOOOOOX\nOOOO").unwrap();
    assert!(grid(&imp.document.design).masks.contains(&Cell::new(1, 1)));
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Approximate(m) if m.contains("padded"))));
}

#[test]
fn knots_zoo_readme_example() {
    // The README's sample output (7 × 7 cells with heads and beaks).
    let text = "OHXOOXOBOOOXOIXOOOBIOXIOOOHX
XIOOOXOIOXOXXOOXHOHOIOXOBOXO
OBIOOHOHOHOBOOXBBOHOXOXOXOOO
IXOOOOXXOXBOXXXXBOOXXXOOOOIX
OOXOXOXOHOBOXBOOOBOHOHOHIOOB
XOBOXOIOHOHOOXXOOXOXOIOXOOXI
HXOOIOOXBIOOXOOIOXOOOBOXXOOH";
    let imp = zoo(text).unwrap();
    let g = grid(&imp.document.design);
    assert_eq!((g.cols, g.rows.floor()), (7, 7));
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Unsupported(m) if m.contains("zoomorph"))));
    // Generator output is consistent: every shared side agrees and every head faces a
    // beak — which also confirms the clockwise-from-the-top side order.
    assert!(!imp.report.losses.iter().any(|l| matches!(l, Loss::Approximate(_))), "{:?}", imp.report.losses);
    knotwork_format::parse(&knotwork_format::write(&imp.document, knotwork_format::Layout::Pretty).unwrap()).unwrap();
}

#[test]
fn knots_zoo_errors() {
    assert_eq!(zoo("").unwrap_err(), ImportError::Missing("cells"));
    assert!(matches!(zoo("XOX"), Err(ImportError::Syntax { line: 1, col: 3, .. })));
    assert!(matches!(zoo("XO XO"), Err(ImportError::Syntax { line: 1, col: 3, .. })));
    assert!(matches!(zoo("XOXO\nXOXA"), Err(ImportError::Syntax { line: 2, col: 4, .. })));
    assert!(matches!(zoo("\u{e000}"), Err(ImportError::Unsupported(_))));
    assert!(matches!(zoo("\u{e371}"), Err(ImportError::Unsupported(_))));
    assert!(matches!(zoo("\u{253c}"), Err(ImportError::Unsupported(_))));
    assert!(matches!(zoo(&"XOXO".repeat(1025)), Err(ImportError::Dimensions(_))));
}

#[test]
fn clanbadge_golden() {
    // The 3×3 key block is a closed 3×3 Plait.
    let imp = badge("qwe\nasd\nzxc\n").unwrap();
    assert_eq!(imp.document.design, Design::grid(GridSource::new(3, 3)));
    assert!(imp.report.losses.is_empty(), "{:?}", imp.report.losses);
    assert_eq!(imp.report.source, "clanbadge");
    // An interior `d` is a vertical Break on its right side; an interior `e` adds a horizontal one above.
    let imp = badge("qwwe\nadse\nzxxc").unwrap();
    assert_eq!(breaks(&imp.document.design), vec![(7, 2, Break::Horizontal), (4, 3, Break::Vertical)]);
    // A space is an empty cell; sides facing it without a border piece are reported.
    let imp = badge("qwe\na d\nzxc").unwrap();
    let g = grid(&imp.document.design);
    assert_eq!(g.masks.iter().copied().collect::<Vec<_>>(), vec![Cell::new(1, 1)]);
    assert!(g.breaks.is_empty());
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Approximate(m) if m.starts_with("4 outer"))));
    // Other glyphs are plain cells, reported.
    let imp = badge("qWe\nasd\nzxc").unwrap();
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Unsupported(m) if m.contains("'W'"))));
    // Ragged rows: trailing spaces are empty cells anyway.
    let imp = badge("\nqwe\nzx\n\n").unwrap();
    assert_eq!(grid(&imp.document.design).masks.iter().copied().collect::<Vec<_>>(), vec![Cell::new(2, 1)]);
    assert_eq!(badge("  \n\n").unwrap_err(), ImportError::Missing("cells"));
}

proptest! {
    #[test]
    fn garbage_never_panics(s in "\\PC{0,300}") {
        let _ = zoo(&s);
        let _ = badge(&s);
    }

    #[test]
    fn letter_soup_never_panics(s in "[OIXHBoixhb qweasdzxc\\n\u{e100}-\u{e370}]{0,300}") {
        if let Ok(imp) = zoo(&s) {
            knotwork_format::parse(&knotwork_format::write(&imp.document, knotwork_format::Layout::Canonical).unwrap()).unwrap();
        }
        if let Ok(imp) = badge(&s) {
            knotwork_format::parse(&knotwork_format::write(&imp.document, knotwork_format::Layout::Canonical).unwrap()).unwrap();
        }
    }
}
