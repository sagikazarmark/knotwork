//! S4: the TikZ `celtic` importer and exporter.
#![cfg(feature = "import")]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use knotwork_core::{Border, Break, Cell, Design, GridSource, Pivot, Source};
use knotwork_format::export;
use knotwork_format::import::{ImportError, Loss, tikz_celtic};
use knotwork_geom::{LayoutOptions, Purpose, Style, layout};
use proptest::prelude::*;

fn grid(d: &Design) -> &GridSource {
    d.as_grid().unwrap()
}

fn breaks(d: &Design) -> Vec<(i32, i32, Break)> {
    grid(d).breaks.iter().map(|(p, b)| (p.x, p.y, *b)).collect()
}

// ───────────────────────────── a port of the library's tracer ─────────────────────────────

/// The over Pass of every crossing as the library draws it: TikZ point → `dx·dy` of
/// the over direction (y up; `+1` is `/`), and the number of traced components.
/// A line-by-line port of `\CelticDrawPath`, `\celtic_generate_path:nnn` and
/// `\celtic_next_crossing:` from `celtic.dtx` 1.1 (drawing code omitted).
fn trace(
    w: i64,
    h: i64,
    walls: &BTreeMap<(i64, i64), bool>,
    ignored: &BTreeSet<(i64, i64)>,
    flip: bool,
) -> (BTreeMap<(i64, i64), i64>, usize) {
    let mut used: BTreeSet<(i64, i64)> = ignored.clone();
    let mut over = BTreeMap::new();
    let mut components = 0;
    for y in 1..h {
        let mut x = 1 + y % 2;
        while x < w {
            if !walls.contains_key(&(x, y)) && !used.contains(&(x, y)) {
                used.insert((x, y));
                components += 1;
                let (ox, oy) = (x, y);
                let (mut cx, mut cy) = (x, y);
                let mut dx = if flip { -1 } else { 1 } * (2 * (x % 2) - 1);
                let mut dy = 1;
                let mut steps = 0;
                loop {
                    steps += 1;
                    assert!(steps < 100_000, "tracer did not close");
                    // \celtic_next_crossing:
                    let mut crossing = None;
                    let mut cross = 0;
                    while cross <= 1 {
                        cx += dx;
                        cy += dy;
                        let mut bounce = false;
                        if let Some(&vertical) = walls.get(&(cx, cy)) {
                            if vertical {
                                dx = -dx
                            } else {
                                dy = -dy
                            }
                            bounce = true;
                        }
                        if cx == 0 || cx == w {
                            dx = -dx;
                            bounce = true;
                        }
                        if cy == 0 || cy == h {
                            dy = -dy;
                            bounce = true;
                        }
                        if !bounce {
                            if crossing.is_none() {
                                crossing = Some((cx, cy));
                                over.insert((cx, cy), dx * dy);
                            } else {
                                used.insert((cx, cy));
                            }
                            cross += 1;
                        }
                    }
                    if (cx, cy) == (ox, oy) {
                        break;
                    }
                }
            }
            x += 2;
        }
    }
    (over, components)
}

/// Our over Pass per crossing, as drawn: TikZ point → `dx·dy` of the over tangent
/// with y up.
fn drawn(d: &Design) -> BTreeMap<(i64, i64), i64> {
    let g = grid(d);
    let h = 2 * i64::from(g.rows.ceil());
    let style = Style::default();
    let knot = d.weave().unwrap();
    let scene = layout(&knot, d, &style, Purpose::Screen, &LayoutOptions::default()).unwrap();
    let cell = 10.0;
    scene
        .crossings
        .iter()
        .map(|c| {
            let (x, y) = ((c.at.x / cell * 2.0).round() as i64, (c.at.y / cell * 2.0).round() as i64);
            let s = c.over_tangent.x * -c.over_tangent.y;
            ((x, h - y), if s > 0.0 { 1 } else { -1 })
        })
        .collect()
}

fn tikz_walls(d: &Design) -> BTreeMap<(i64, i64), bool> {
    let g = grid(d);
    let h = 2 * i64::from(g.rows.ceil());
    g.breaks.iter().map(|(p, b)| ((i64::from(p.x), h - i64::from(p.y)), *b == Break::Vertical)).collect()
}

#[test]
fn chirality_and_strands_match_the_library_tracer() {
    // Plaits and walled grids, both flip states: every crossing's over diagonal and
    // the Strand count equal the ported tracer's.
    for (cols, rows, walls, flip) in [
        (2, 2, "", false),
        (3, 2, "", true),
        (4, 4, "1,2,-; 2,1,|; 4,3,-; 3,4,|", false),
        (5, 3, "2,1,|; 4,3,-; 7,2,|; 3,4,-", true),
        (10, 5, "4,1,|; 4,3,|; 10,1,|; 5,4,-; 8,3,-", false),
    ] {
        let (w, h) = (2 * cols, 2 * rows);
        let src =
            format!("\\CelticDrawPath{{size={{{w},{h}}}, crossings={{{walls}}}{}}}", if flip { ", flip" } else { "" });
        let d = tikz_celtic(&src).unwrap().document.design;
        let (over, components) = trace(w, h, &tikz_walls(&d), &BTreeSet::new(), flip);
        let ours = drawn(&d);
        assert_eq!(ours, over, "{src}");
        let knot = d.weave().unwrap();
        let with_crossings = knot.strands().iter().filter(|s| !s.passes.is_empty()).count();
        assert_eq!(with_crossings, components, "{src}");
    }
}

#[test]
fn masks_hide_what_the_library_hides() {
    // The exporter's walls + ignore crossings make the tracer draw exactly the
    // crossings of the masked Design.
    let mut d = Design::grid(GridSource::new(8, 8));
    for c in 2..6 {
        for r in 2..6 {
            d.set_mask(Cell::new(c, r), true).unwrap();
        }
    }
    d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
    let (text, _) = export::tikz_celtic(&d).unwrap();
    let back = tikz_celtic(&text).unwrap().document.design;
    assert_eq!(back, d);
    let g = grid(&d);
    let mut walls = tikz_walls(&d);
    let mut ignored = BTreeSet::new();
    for c in &g.masks {
        let (x, y) = c.centre();
        for (p, n) in c.pivots().into_iter().zip([(x + 2, y), (x, y - 2), (x - 2, y), (x, y + 2)]) {
            ignored.insert((i64::from(p.x), 16 - i64::from(p.y)));
            let n = Cell::new(((n.0 - 1) / 2) as u32, ((n.1 - 1) / 2) as u32);
            if !g.masks.contains(&n) {
                walls.insert((i64::from(p.x), 16 - i64::from(p.y)), p.joins_horizontal_neighbours());
            }
        }
    }
    let (over, components) = trace(16, 16, &walls, &ignored, !d.global_flip);
    let ours = drawn(&d);
    assert_eq!(ours, over);
    assert_eq!(ours.len(), d.weave().unwrap().crossings().len());
    assert_eq!(components, d.weave().unwrap().strands().len());
}

// ───────────────────────────── golden and upstream examples ─────────────────────────────

#[test]
fn export_golden() {
    let mut d = Design::grid(GridSource::new(3, 2));
    d.set_break(Pivot::new(2, 1), Break::Vertical).unwrap();
    d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
    let (text, losses) = export::tikz_celtic(&d).unwrap();
    assert_eq!(
        text,
        "% TikZ `celtic` library: \\usetikzlibrary{celtic}\n\\begin{tikzpicture}\n\\CelticDrawPath{\n  \
         size={6,4},\n  crossings={\n    3,2,-;\n    2,3,|;\n  },\n  flip\n}\n\\end{tikzpicture}\n"
    );
    assert!(losses.is_empty());
    let imp = tikz_celtic(&text).unwrap();
    assert_eq!(imp.document.design, d);
    assert!(imp.report.losses.is_empty(), "{:?}", imp.report.losses);
    assert_eq!(imp.report.source, "tikz-celtic");
    // Global flip on ⇒ no `flip` key.
    d.global_flip = true;
    let (text, _) = export::tikz_celtic(&d).unwrap();
    assert!(!text.contains("flip"));
    assert_eq!(tikz_celtic(&text).unwrap().document.design, d);
}

#[test]
fn celtic_doc_title_example() {
    // celtic_doc.tex, title figure: four symmetric walls on 8×8 crossings.
    let src = r"\begin{tikzpicture}[scale=.5, celtic path/.style={draw, double=gray!40, red}]
\CelticDrawPath{
  symmetric crossings={
    1,2,-;
    2,1,|;
    4,3,-;
    3,4,|;
  },
  size={8,8},
}
\end{tikzpicture}";
    let imp = tikz_celtic(src).unwrap();
    let d = &imp.document.design;
    assert_eq!((grid(d).cols, grid(d).rows.floor()), (4, 4));
    assert!(d.global_flip);
    // (x, y) and its reflections, y flipped (8 − y).
    let mut want: Vec<(i32, i32, Break)> = Vec::new();
    for (x, y, b) in
        [(1, 2, Break::Horizontal), (2, 1, Break::Vertical), (4, 3, Break::Horizontal), (3, 4, Break::Vertical)]
    {
        for (x, y) in [(x, y), (8 - x, y), (x, 8 - y), (8 - x, 8 - y)] {
            want.push((x, 8 - y, b));
        }
    }
    want.sort_by_key(|(x, y, _)| (*y, *x));
    want.dedup();
    assert_eq!(breaks(d), want);
    assert!(imp.report.losses.is_empty(), "{:?}", imp.report.losses);
    assert!(imp.document.meta.notes.as_deref().unwrap().contains("TikZ"));
}

#[test]
fn celtic_doc_frame_example() {
    // celtic_doc.tex, second example: a wall rectangle whose inside is ignored.
    let src = r"\CelticDrawPath{
  size={20,10},
  symmetric crossings={
    3,4:5,|;
    4:16,3,-
  },
  ignore symmetric crossings={
    4:10,5;
    5:10,4
  },
  max steps=50
}";
    let imp = tikz_celtic(src).unwrap();
    let g = grid(&imp.document.design);
    assert_eq!((g.cols, g.rows.floor()), (10, 5));
    // The six cells inside the wall rectangle (centre row y = 5, x = 5‥15) are masked.
    let masked: Vec<(u32, u32)> = g.masks.iter().map(|c| (c.col, c.row)).collect();
    assert_eq!(masked, (2..8).map(|c| (c, 2)).collect::<Vec<_>>());
    // Ranges step by 2: `3,4:5` is (3, 4) only; `4:16,3` is x = 4, 6, …, 16.
    assert!(g.breaks.contains_key(&Pivot::new(3, 6)) && !g.breaks.contains_key(&Pivot::new(3, 5)));
    assert_eq!(g.breaks.values().filter(|b| **b == Break::Horizontal).count(), 14);
    assert!(imp.report.losses.contains(&Loss::Ignored("key \"max steps\"".into())));
    // The walls run through cell centres, not along the masked cells' sides.
    assert!(imp.report.losses.iter().any(|l| matches!(l, Loss::Approximate(m) if m.contains("not walls"))));
}

#[test]
fn celtic_knots_examples_parse() {
    // celtic_knots.tex: comments, ranges in both coordinates, `at`.
    let a = tikz_celtic(
        r"\CelticDrawPath{
  symmetric crossings={
    8,1:3,|;
    14,1,|;
    9,4,-;
    12,3,-;
    4,1,|;
    4,3,|;
%    10,5,-;
  },
  size={28,10},
  max steps=70
}",
    )
    .unwrap();
    let g = grid(&a.document.design);
    assert_eq!((g.cols, g.rows.floor()), (14, 5));
    assert!(!g.breaks.contains_key(&Pivot::new(10, 5)), "the commented-out wall is not read");
    let b = tikz_celtic(r"\CelticDrawPath{ size={12,12}, symmetric crossings={ 2:10,3:9,- }, at={(1,1)} }").unwrap();
    let g = grid(&b.document.design);
    // x ∈ {2,…,10}, y ∈ {3,5,7,9}: 20 points, closed under both reflections.
    assert_eq!(g.breaks.len(), 20);
    assert!(g.breaks.values().all(|b| *b == Break::Horizontal));
    assert!(b.report.losses.contains(&Loss::Ignored("key \"at\"".into())));
}

#[test]
fn tolerant_forms_and_errors() {
    // Bare key list, the spec's [keys] form, width/height, expressions, `max~steps`.
    let bare = tikz_celtic("width=4, height=2*2, crossings={2,1,|}, flip").unwrap();
    let opt = tikz_celtic("\\CelticDrawPath[size={4,4}, crossings={2,1,|}, flip]{}").unwrap();
    assert_eq!(bare.document.design, opt.document.design);
    assert_eq!(breaks(&bare.document.design), vec![(2, 3, Break::Vertical)]);
    assert!(!bare.document.design.global_flip);
    // An empty type ignores the point; other types are horizontal, as in the library.
    let t = tikz_celtic("size={4,4}, crossings={1,2,x; 2,1,}").unwrap();
    assert_eq!(breaks(&t.document.design), vec![(1, 2, Break::Horizontal)]);
    assert!(t.report.losses.iter().any(|l| matches!(l, Loss::Approximate(_))));
    // Boundary, even-parity and outside walls are dropped and reported.
    let t = tikz_celtic("size={4,4}, crossings={0,1,|; 2,2,-; 9,9,-}, style={red}, colour=red").unwrap();
    assert!(breaks(&t.document.design).is_empty());
    assert!(t.report.losses.contains(&Loss::Style("style={…} (TikZ styles are not imported)".into())));
    assert!(t.report.losses.contains(&Loss::Ignored("unknown key \"colour\"".into())));
    // Further commands are reported.
    let two = tikz_celtic("\\CelticDrawPath{size={2,2}}\n\\CelticDrawPath{size={4,4}}").unwrap();
    assert_eq!(grid(&two.document.design).cols, 1);
    assert!(two.report.losses.iter().any(|l| matches!(l, Loss::Ignored(m) if m.contains("further"))));

    assert_eq!(tikz_celtic("size={5,4}").unwrap_err(), ImportError::OddSize { width: 5, height: 4 });
    assert_eq!(tikz_celtic("crossings={1,2,-}").unwrap_err(), ImportError::Missing("size"));
    assert!(matches!(tikz_celtic("size={0,4}"), Err(ImportError::Dimensions(_))));
    assert!(matches!(tikz_celtic("size={4096,4}"), Err(ImportError::Dimensions(_))));
    assert!(matches!(tikz_celtic("size={4,4}, crossings={1,a,-}"), Err(ImportError::Syntax { .. })));
    assert!(matches!(tikz_celtic("size={4,4}, ignore crossings={1,2,3}"), Err(ImportError::Syntax { .. })));
    assert!(matches!(tikz_celtic("\\CelticDrawPath{size={4,4}"), Err(ImportError::Syntax { .. })));
    assert!(matches!(tikz_celtic("\\CelticDrawPath x"), Err(ImportError::Syntax { .. })));
    assert!(matches!(tikz_celtic("size={4}"), Err(ImportError::Syntax { .. })));
    // Ranges are clipped to the rectangle, and their total expansion is bounded.
    let t = tikz_celtic("size={4,4}, crossings={-99999:99999,2,-}").unwrap();
    assert_eq!(breaks(&t.document.design), vec![(1, 2, Break::Horizontal), (3, 2, Break::Horizontal)]);
    let huge = format!("size={{2048,2048}}, symmetric crossings={{{}}}", "0:2048,0:2048,-;".repeat(9));
    assert!(matches!(tikz_celtic(&huge), Err(ImportError::Dimensions(_))));
}

#[test]
fn export_losses_and_limits() {
    assert!(export::tikz_celtic(&Design::free(knotwork_core::FreeSource::polygon(3, 1.0))).is_err());
    assert!(export::tikz_celtic(&Design::grid(GridSource::with_rows(4, knotwork_core::Half(3)))).is_err());
    // A big plait raises `max steps` above the library's default 20.
    let (text, _) = export::tikz_celtic(&Design::grid(GridSource::new(12, 8))).unwrap();
    assert!(text.contains(&format!("max steps={}", 2 * 12 * 8 - 12 - 8 + 1)));
    let (text, _) = export::tikz_celtic(&Design::grid(GridSource::new(2, 3))).unwrap();
    assert!(!text.contains("max steps"));
    // A live cell walled in by masks is reported.
    let mut d = Design::grid(GridSource::new(3, 3));
    for c in [(1, 0), (0, 1), (2, 1), (1, 2)] {
        d.set_mask(Cell::new(c.0, c.1), true).unwrap();
    }
    let (_, losses) = export::tikz_celtic(&d).unwrap();
    assert!(losses.iter().any(|l| matches!(l, Loss::Unsupported(m) if m.contains("enclosed"))));
}

// ───────────────────────────── round trips ─────────────────────────────

/// Import losses other than the exporter's own `max steps` (a tracer limit).
fn significant(losses: &[Loss]) -> Vec<&Loss> {
    losses.iter().filter(|l| **l != Loss::Ignored("key \"max steps\"".into())).collect()
}

/// What survives a TikZ round trip: the Grid with a closed border, no stitch
/// parameters and no Breaks on the edge of a masked region; the Global flip.
fn expected(d: &Design) -> (GridSource, bool) {
    let mut g = grid(d).clone();
    g.border = Border::Closed;
    g.stitch = None;
    let masks = g.masks.clone();
    let w = 2 * g.cols as i32;
    let h = 2 * g.rows.ceil() as i32;
    g.breaks.retain(|p, _| {
        let cells = if p.joins_horizontal_neighbours() {
            [((p.x - 1) / 2, (p.y - 1) / 2), ((p.x + 1) / 2, (p.y - 1) / 2)]
        } else {
            [((p.x - 1) / 2, (p.y - 1) / 2), ((p.x - 1) / 2, (p.y + 1) / 2)]
        };
        let m = cells
            .map(|(c, r)| c >= 0 && r >= 0 && c < w / 2 && r < h / 2 && masks.contains(&Cell::new(c as u32, r as u32)));
        m[0] == m[1]
    });
    (g, d.global_flip)
}

#[test]
fn fixtures_round_trip() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures/1.0.0");
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path().join("fixture.knot");
        let Ok(parsed) = knotwork_format::parse(&std::fs::read(&path).unwrap()) else { continue };
        let Ok(d) = parsed.document.design() else { continue };
        let Source::Grid(g) = &d.source else { continue };
        seen += 1;
        let (text, losses) = export::tikz_celtic(d).unwrap();
        let imp = tikz_celtic(&text).unwrap();
        let back = &imp.document.design;
        let (want, flip) = expected(d);
        assert_eq!(grid(back), &want, "{}", path.display());
        assert_eq!(back.global_flip, flip, "{}", path.display());
        // Every difference is a reported loss.
        let dropped_breaks = g.breaks.len() != want.breaks.len();
        let differs = g.border != Border::Closed
            || g.stitch.is_some()
            || !d.flips.is_empty()
            || !d.terminations.is_empty()
            || dropped_breaks;
        if differs {
            assert!(!losses.is_empty(), "{}", path.display());
        }
        if g.masks.is_empty() {
            assert!(significant(&imp.report.losses).is_empty(), "{}: {:?}", path.display(), imp.report.losses);
        }
        // The import is a valid Document.
        let bytes = knotwork_format::write(&imp.document, knotwork_format::Layout::Pretty).unwrap();
        knotwork_format::parse(&bytes).unwrap();
    }
    assert!(seen >= 12, "only {seen} grid fixtures");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn random_walls_match_the_library_tracer(
        cols in 1..=8u32,
        rows in 1..=8u32,
        picks in proptest::collection::vec(0..5u8, 120),
        flip in any::<bool>(),
    ) {
        let mut g = GridSource::new(cols, rows);
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        for (p, k) in pivots.iter().zip(picks) {
            match k {
                0 => { g.breaks.insert(*p, Break::Horizontal); }
                1 => { g.breaks.insert(*p, Break::Vertical); }
                _ => {}
            }
        }
        let mut d = Design::grid(g);
        d.global_flip = flip;
        let (text, _) = export::tikz_celtic(&d).unwrap();
        let back = tikz_celtic(&text).unwrap().document.design;
        prop_assert_eq!(&back, &d);
        let (w, h) = (2 * i64::from(cols), 2 * i64::from(rows));
        let (over, components) = trace(w, h, &tikz_walls(&d), &BTreeSet::new(), !flip);
        prop_assert_eq!(drawn(&d), over);
        let knot = d.weave().unwrap();
        prop_assert_eq!(knot.strands().iter().filter(|s| !s.passes.is_empty()).count(), components);
    }

    #[test]
    fn random_grids_round_trip(
        cols in 1..=12u32,
        rows in 1..=12u32,
        picks in proptest::collection::vec(0..6u8, 300),
        masks in proptest::collection::vec(any::<bool>(), 144),
        flip in any::<bool>(),
    ) {
        let mut g = GridSource::new(cols, rows);
        for (i, m) in masks.iter().enumerate().take((cols * rows) as usize) {
            if *m && i % 3 == 0 {
                g.masks.insert(Cell::new(i as u32 % cols, i as u32 / cols));
            }
        }
        let pivots: Vec<Pivot> = g.user_pivots().collect();
        for (p, k) in pivots.iter().zip(picks) {
            match k {
                0 => { g.breaks.insert(*p, Break::Horizontal); }
                1 => { g.breaks.insert(*p, Break::Vertical); }
                _ => {}
            }
        }
        let mut d = Design::grid(g);
        d.global_flip = flip;
        let (text, losses) = export::tikz_celtic(&d).unwrap();
        prop_assume!(!losses.iter().any(|l| matches!(l, Loss::Unsupported(_))));
        let imp = tikz_celtic(&text).unwrap();
        let (want, flip) = expected(&d);
        prop_assert_eq!(grid(&imp.document.design), &want);
        prop_assert_eq!(imp.document.design.global_flip, flip);
        prop_assert!(significant(&imp.report.losses).is_empty(), "{:?}", imp.report.losses);
    }

    #[test]
    fn garbage_never_panics(s in "\\PC{0,400}") {
        let _ = tikz_celtic(&s);
        let _ = tikz_celtic(&format!("\\CelticDrawPath{{size={{8,6}}, crossings={{{s}}}}}"));
        let _ = tikz_celtic(&format!("size={{8,6}}, ignore symmetric crossings={{{s}}}"));
    }

    #[test]
    fn structured_garbage_never_panics(
        parts in proptest::collection::vec(prop_oneof![
            Just("{"), Just("}"), Just(","), Just(";"), Just(":"), Just("="), Just("|"), Just("-"), Just("("),
            Just(")"), Just("*"), Just("/"), Just("size"), Just("crossings"), Just("ignore crossings"),
            Just("symmetric crossings"), Just("flip"), Just("\\CelticDrawPath"), Just("["), Just("]"), Just("%"),
            Just("\n"), Just("0"), Just("1"), Just("2"), Just("7"), Just("99999999999999"), Just("-3"),
        ], 0..80)
    ) {
        let _ = tikz_celtic(&parts.concat());
    }
}
