//! Knitting gauge and bead modes with word charts.

use knotwork_core::{Design, GridSource, Knot, StitchParams};
use knotwork_fab::{
    BeadKind, BeadSpec, CellLayout, ChartMode, ChartModel, ChartSpec, Gauge, chart, parse_word_chart, word_chart,
    word_rows,
};

fn plait(cols: u32, rows: u32, cell: u32) -> (GridSource, Knot) {
    let mut g = GridSource::new(cols, rows);
    g.stitch = Some(StitchParams { cell_stitches: cell, width_stitches: 2, gap_stitches: 1 });
    let k = Design::grid(g.clone()).weave().unwrap();
    (g, k)
}

fn build(g: &GridSource, k: &Knot, mode: ChartMode) -> ChartModel {
    chart(g, k, &ChartSpec { mode, ..ChartSpec::for_grid(g) }, None).unwrap()
}

const MODES: [fn() -> ChartMode; 4] = [
    || ChartMode::Knit(Gauge::new(22.0, 30.0)),
    || ChartMode::Bead(BeadSpec::delica(BeadKind::Peyote)),
    || ChartMode::Bead(BeadSpec::delica(BeadKind::Brick)),
    || ChartMode::Bead(BeadSpec::delica(BeadKind::Loom)),
];

#[test]
fn gauge_scales_rows_to_keep_cells_square() {
    let (g, k) = plait(3, 4, 6);
    let m = build(&g, &k, ChartMode::Knit(Gauge::new(22.0, 30.0)));
    assert_eq!(m.cols_st, 18);
    // 4 cells × 6 stitches × (30 / 22) rows per stitch = 32.7 → 33 rows.
    assert_eq!(m.rows_st, 33);
    assert!((m.pitch_mm[0] - 100.0 / 22.0).abs() < 1e-12 && (m.pitch_mm[1] - 100.0 / 30.0).abs() < 1e-12);
    assert!((m.finished_mm[0] - 18.0 * 100.0 / 22.0).abs() < 1e-9);
    assert!((m.finished_mm[1] - 33.0 * 100.0 / 30.0).abs() < 1e-9);
    // Drawn cells keep the stitch's aspect (4:5-ish knitting graph paper).
    assert!((m.draw_mm[1] / m.draw_mm[0] - 22.0 / 30.0).abs() < 1e-12);
    // A square gauge gives the cross-stitch grid.
    let sq = build(&g, &k, ChartMode::Knit(Gauge::new(20.0, 20.0)));
    assert_eq!((sq.cols_st, sq.rows_st), (18, 24));
    // Every stitch is worked: background is the main colour, key A.
    assert!(m.cells.iter().all(Option::is_some));
    assert!(m.legend[0].background && m.legend[0].key == 'A' && m.legend[0].symbol.is_none());
    // Knitting charts count from the bottom-right corner.
    assert_eq!(m.row_label(m.rows_st), 0);
    assert_eq!(m.col_label(0), m.cols_st);
    assert!(m.backstitch.is_empty());
    assert!(m.fabric_table.is_empty());
}

#[test]
fn bead_layouts_and_sizes() {
    let (g, k) = plait(3, 4, 6);
    let p = build(&g, &k, ChartMode::Bead(BeadSpec::delica(BeadKind::Peyote)));
    assert_eq!(p.layout, CellLayout::ColumnOffset);
    assert_eq!(p.pitch_mm, [1.3, 1.6]);
    // 4 cells of 6 × 1.3 mm = 31.2 mm high at 1.6 mm per bead → 20 rows (19.5).
    assert_eq!((p.cols_st, p.rows_st), (18, 20));
    assert!((p.finished_mm[1] - 20.5 * 1.6).abs() < 1e-9);
    assert!((p.centre_mm(1, 0)[1] - 1.6).abs() < 1e-12 && (p.centre_mm(0, 0)[1] - 0.8).abs() < 1e-12);
    let b = build(&g, &k, ChartMode::Bead(BeadSpec::delica(BeadKind::Brick)));
    assert_eq!(b.layout, CellLayout::RowOffset);
    assert_eq!(b.pitch_mm, [1.6, 1.3]);
    assert!((b.finished_mm[0] - 18.5 * 1.6).abs() < 1e-9);
    assert!((b.centre_mm(0, 1)[0] - 1.6).abs() < 1e-12);
    let l = build(&g, &k, ChartMode::Bead(BeadSpec::delica(BeadKind::Loom)));
    assert_eq!(l.layout, CellLayout::Grid);
    for m in [&p, &b, &l] {
        assert!(m.cells.iter().all(Option::is_some));
        assert_eq!(m.counts().iter().sum::<u32>(), m.cols_st * m.rows_st);
        for (row, n) in m.legend.iter().zip(m.counts()) {
            assert_eq!(row.count, n);
            assert!(n > 0);
        }
    }
}

#[test]
fn word_charts_parse_back_to_the_chart() {
    let (g, k) = plait(4, 3, 6);
    for mode in MODES {
        let m = build(&g, &k, mode());
        let text = word_chart(&m);
        let rows = parse_word_chart(&text).unwrap();
        assert_eq!(rows.len() as u32, m.rows_st, "{}", m.mode.name());
        let order = word_rows(&m);
        for (n, keys) in rows {
            let (row, rev) = order[(n - 1) as usize];
            let mut keys = keys;
            if rev {
                keys.reverse();
            }
            let want: Vec<char> = (0..m.cols_st).map(|c| m.legend[m.cell(c, row).unwrap() as usize].key).collect();
            assert_eq!(keys, want, "{} row {n}", m.mode.name());
        }
        // Runs are written as `N K`, comma separated.
        let first = text.lines().find(|l| l.starts_with("Row 1")).unwrap();
        assert!(first.contains(": ") && first.split(": ").nth(1).unwrap().split(", ").all(|r| r.contains(' ')));
    }
    // Knitting rows are RS/WS from the bottom; peyote alternates direction; loom does not.
    let knit = build(&g, &k, MODES[0]());
    assert_eq!(word_rows(&knit)[0], (knit.rows_st - 1, true));
    assert!(word_chart(&knit).contains("Row 2 (WS): "));
    let pey = build(&g, &k, MODES[1]());
    assert_eq!(word_rows(&pey)[1], (1, true));
    let loom = build(&g, &k, MODES[3]());
    assert!(word_rows(&loom).iter().all(|(_, rev)| !rev));
}

#[test]
fn parse_errors_name_the_line() {
    assert_eq!(parse_word_chart("Row 1: 3 A, 2 B\nRow 2 3 A").unwrap_err().line, 2);
    assert_eq!(parse_word_chart("Row x: 3 A").unwrap_err().line, 1);
    assert_eq!(parse_word_chart("Row 1: 3 AB").unwrap_err().line, 1);
    assert_eq!(parse_word_chart("Key:\nRow 1: 2 A").unwrap(), vec![(1, vec!['A', 'A'])]);
}

#[test]
fn deterministic() {
    let (g, k) = plait(5, 3, 6);
    for mode in MODES {
        let a = build(&g, &k, mode());
        let b = build(&g, &k, mode());
        assert_eq!(a, b);
        assert_eq!(word_chart(&a), word_chart(&b));
        assert_eq!(knotwork_fab::chart_svg(&a), knotwork_fab::chart_svg(&b));
    }
}

#[cfg(feature = "pdf")]
#[test]
fn bead_and_knit_pdfs() {
    let (g, k) = plait(3, 4, 6);
    for mode in MODES {
        let m = build(&g, &k, mode());
        let a = knotwork_fab::chart_pdf(&m, None).unwrap();
        assert_eq!(a.pages, Some(1 + m.pages.len() as u32));
        assert!(a.report.ok(), "{:?}", a.report.issues);
    }
}

#[test]
fn bad_gauge_and_bead_size_are_refused() {
    let (g, k) = plait(2, 2, 6);
    let bad = ChartSpec { mode: ChartMode::Knit(Gauge::new(0.0, 30.0)), ..ChartSpec::for_grid(&g) };
    assert!(matches!(chart(&g, &k, &bad, None), Err(knotwork_fab::Error::InvalidSetting(_))));
    let bad = ChartSpec {
        mode: ChartMode::Bead(BeadSpec { diameter_mm: -1.0, ..BeadSpec::delica(BeadKind::Loom) }),
        ..ChartSpec::for_grid(&g)
    };
    assert!(matches!(chart(&g, &k, &bad, None), Err(knotwork_fab::Error::InvalidSetting(_))));
}
