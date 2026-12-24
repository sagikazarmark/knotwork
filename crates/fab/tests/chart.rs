//! S3 tests of the Chart pipeline.

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use common::*;
use knotwork_core::{Design, GridSource, Knot, StitchParams};
use knotwork_fab::{
    CellLayout, ChartModel, ChartSpec, Error, SYMBOL_COUNT, chart, chart_issues, chart_svg, glyph, shipped_material,
    split_pages,
};
use serde_json::Value;

fn fixture_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures/1.0.0/chart-14ct-bookmark")
}

fn bookmark() -> (GridSource, Knot) {
    let bytes = std::fs::read(fixture_dir().join("fixture.knot")).unwrap();
    let doc = knotwork_format::parse(&bytes).unwrap().document;
    let design = doc.design().unwrap().clone();
    let g = design.as_grid().unwrap().clone();
    (g, design.weave().unwrap())
}

fn aida(n: u32) -> &'static knotwork_fab::Material {
    shipped_material(&format!("aida_{n}")).unwrap()
}

fn build(g: &GridSource, k: &Knot) -> ChartModel {
    chart(g, k, &ChartSpec::for_grid(g), Some(aida(14))).unwrap()
}

fn grid_with(cols: u32, rows: u32, cell: u32, width: u32, gap: u32) -> (GridSource, Knot) {
    let mut g = GridSource::new(cols, rows);
    g.stitch = Some(StitchParams { cell_stitches: cell, width_stitches: width, gap_stitches: gap });
    let k = Design::grid(g.clone()).weave().unwrap();
    (g, k)
}

#[test]
fn bookmark_fixture_matches_its_expectations() {
    let expect: Value =
        serde_json::from_slice(&std::fs::read(fixture_dir().join("fixture.chart.json")).unwrap()).unwrap();
    let (g, k) = bookmark();
    let m = build(&g, &k);
    assert_eq!(m.cols_st, 18);
    assert_eq!(u64::from(m.cols_st), expect["cols_st"].as_u64().unwrap());
    assert_eq!(u64::from(m.rows_st), expect["rows_st"].as_u64().unwrap());
    assert_eq!(m.count_per_in, Some(14.0));
    let r3 = |v: f64| (v * 1000.0).round() / 1000.0;
    for i in 0..2 {
        assert_eq!(r3(m.finished_mm[i]), expect["finished_mm"][i].as_f64().unwrap());
        assert_eq!(r3(m.fabric_cut_mm[i]), expect["fabric_cut_mm"][i].as_f64().unwrap());
    }
    // 3.3 × 13.1 cm at 14 count.
    let cm = format!("{:.1} × {:.1}", m.finished_mm[0] / 10.0, m.finished_mm[1] / 10.0);
    assert_eq!(cm, expect["finished_cm"].as_str().unwrap());
    assert_eq!(m.legend.len() as u64, expect["legend_rows"].as_u64().unwrap());
    assert_eq!(m.pages.len() as u64, expect["pages"].as_u64().unwrap());
    assert_eq!(u64::from(m.bold_every), expect["bold_every"].as_u64().unwrap());
    assert_eq!([m.cols_st / 2, m.rows_st / 2], [9, 36]);
    // Fabric table for 11/14/16/18 with 3 in margins.
    let counts: Vec<u32> = m.fabric_table.iter().map(|r| r.count).collect();
    assert_eq!(counts, [11, 14, 16, 18]);
    for r in &m.fabric_table {
        assert!((r.cut_mm[0] - r.finished_mm[0] - 152.4).abs() < 1e-9);
    }
    assert!(chart_issues(&m).is_empty(), "{:?}", chart_issues(&m));
}

#[test]
fn symbol_counts_equal_legend_counts_and_every_strand_shows() {
    for (c, r) in [(3, 12), (4, 4), (5, 3), (6, 6)] {
        let (g, k) = grid_with(c, r, 6, 2, 1);
        let m = build(&g, &k);
        let counts = m.counts();
        for (row, n) in m.legend.iter().zip(&counts) {
            assert_eq!(row.count, *n);
            assert!(*n > 0, "{c}×{r}: legend row {} unused", row.key);
            assert!(row.skeins.unwrap() >= 1);
        }
        let strands: BTreeSet<u32> = m.strand_at.iter().flatten().copied().collect();
        assert_eq!(strands.len(), k.strands().len(), "{c}×{r}");
    }
}

#[test]
fn symbols_are_pairwise_distinct_shapes() {
    let mut seen = Vec::new();
    for s in 0..SYMBOL_COUNT {
        let g = glyph(s);
        assert!(!g.fills.is_empty() || !g.strokes.is_empty());
        let key = format!("{:?}", (&g.fills, &g.strokes));
        assert!(!seen.contains(&key), "symbol {s} repeats a shape");
        seen.push(key);
    }
    let (g, k) = grid_with(6, 6, 6, 2, 1);
    let m = build(&g, &k);
    let syms: BTreeSet<u8> = m.legend.iter().filter_map(|r| r.symbol).collect();
    assert_eq!(syms.len(), m.legend.len());
}

/// Ribbons are `ribbon_st` stitches wide in every row of a diagonal run:
/// in a Plait's interior most horizontal runs of one Strand are exactly the
/// ribbon width (the rest are Gap-cut ends or a Strand meeting itself).
#[test]
fn diagonal_ribbons_are_ribbon_width_per_row() {
    for w in [1u32, 2, 3] {
        let (g, k) = grid_with(4, 4, 8, w, 1);
        let m = build(&g, &k);
        let mut widths = std::collections::BTreeMap::new();
        for row in 4..m.rows_st - 4 {
            let mut col = 4;
            while col < m.cols_st - 4 {
                let s = m.strand_at[(row * m.cols_st + col) as usize];
                let mut end = col;
                while end < m.cols_st - 4 && m.strand_at[(row * m.cols_st + end) as usize] == s {
                    end += 1;
                }
                if s.is_some() && col > 4 && end < m.cols_st - 4 {
                    *widths.entry(end - col).or_insert(0u32) += 1;
                }
                col = end;
            }
        }
        // Most runs are exactly `w` wide; shorter ones are Gap-cut ends.
        let total: u32 = widths.values().sum();
        let exact = widths.get(&w).copied().unwrap_or(0);
        assert!(f64::from(exact) >= 0.6 * f64::from(total), "ribbon {w}: run widths {widths:?}");
        assert!(widths.keys().all(|x| *x <= 2 * w + 2), "ribbon {w}: run widths {widths:?}");
    }
}

#[test]
fn under_passes_stop_short_of_the_over_ribbon() {
    for gap in [0u32, 1, 2] {
        let (g, k) = grid_with(4, 5, 6, 2, gap);
        let m = build(&g, &k);
        let sc = k.scaffold();
        for c in k.crossings() {
            let (a, b) = sc.edge_endpoints(c.edge);
            let (pa, pb) = (sc.vertex_pos(a), sc.vertex_pos(b));
            // The Pivot in stitch coordinates (cell = 6 stitches, doubled coordinates).
            let p = [(pa[0] + pb[0]) / 4.0 * 6.0, (pa[1] + pb[1]) / 4.0 * 6.0];
            let (over, under) = (c.over.strand.0, c.under.strand.0);
            let mut saw_over = false;
            for dy in -1i32..1 {
                for dx in -1i32..1 {
                    let (x, y) = (p[0] as i32 + dx, p[1] as i32 + dy);
                    let s = m.strand_at[(y as u32 * m.cols_st + x as u32) as usize];
                    saw_over |= s == Some(over);
                    if over != under {
                        assert_ne!(s, Some(under), "gap {gap}: under Strand at the Crossing {:?}", c.id);
                    }
                }
            }
            assert!(saw_over, "gap {gap}: over Strand missing at {:?}", c.id);
        }
    }
}

#[test]
fn backstitch_runs_on_ribbon_edges_only() {
    let (g, k) = bookmark();
    let m = build(&g, &k);
    assert!(!m.backstitch.is_empty());
    let at = |c: i64, r: i64| {
        if c < 0 || r < 0 || c >= i64::from(m.cols_st) || r >= i64::from(m.rows_st) {
            None
        } else {
            m.strand_at[(r as u32 * m.cols_st + c as u32) as usize]
        }
    };
    let mut units = 0;
    for s in &m.backstitch {
        assert!(s.a < s.b && (s.a[0] == s.b[0] || s.a[1] == s.b[1]));
        if s.a[1] == s.b[1] {
            let y = i64::from(s.a[1]);
            for x in s.a[0]..s.b[0] {
                let (u, d) = (at(i64::from(x), y - 1), at(i64::from(x), y));
                assert!(u != d && (u.is_some() || d.is_some()), "not an edge at {x},{y}");
                units += 1;
            }
        } else {
            let x = i64::from(s.a[0]);
            for y in s.a[1]..s.b[1] {
                let (l, r) = (at(x - 1, i64::from(y)), at(x, i64::from(y)));
                assert!(l != r && (l.is_some() || r.is_some()), "not an edge at {x},{y}");
                units += 1;
            }
        }
    }
    // Every edge of every stitched cell is covered: the outline is complete.
    let mut edges = 0;
    for r in 0..i64::from(m.rows_st) {
        for c in 0..i64::from(m.cols_st) {
            let s = at(c, r);
            if s.is_none() {
                continue;
            }
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = at(c + dc, r + dr);
                if n != s && (n.is_none() || (dc > 0 || dr > 0)) {
                    edges += 1;
                }
            }
        }
    }
    assert_eq!(units, edges);
    assert!(m.backstitch_m > 0.0);
}

#[test]
fn page_split_overlaps_one_row_and_covers_everything() {
    assert_eq!(split_pages(72, 70, 1), vec![0..70, 69..72]);
    let one = split_pages(18, 61, 1);
    assert_eq!((one.len(), one[0].clone()), (1, 0..18));
    // A 40 × 200 stitch chart on A4.
    let (g, k) = grid_with(4, 20, 10, 3, 1);
    let m = build(&g, &k);
    assert_eq!((m.cols_st, m.rows_st), (40, 200));
    assert!(m.pages.len() >= 3);
    assert_eq!(m.page_grid[0], 1);
    let mut covered = vec![0u32; m.rows_st as usize];
    for p in &m.pages {
        assert_eq!(p.cols, 0..40);
        for r in p.rows.clone() {
            covered[r as usize] += 1;
        }
    }
    assert!(covered.iter().all(|c| *c >= 1));
    for w in m.pages.windows(2) {
        assert_eq!(w[0].rows.end - w[1].rows.start, 1, "one row of overlap");
    }
    // Wide charts split across too.
    let (g, k) = grid_with(30, 3, 6, 2, 1);
    let m = build(&g, &k);
    assert!(m.page_grid[0] >= 3);
    for w in m.pages.windows(2) {
        if w[0].at[1] == w[1].at[1] {
            assert_eq!(w[0].cols.end - w[1].cols.start, 1);
        }
    }
}

#[test]
fn deterministic_and_svg_has_no_text() {
    let (g, k) = bookmark();
    let a = build(&g, &k);
    let b = build(&g, &k);
    assert_eq!(a, b);
    let svg = chart_svg(&a);
    assert_eq!(svg, chart_svg(&b));
    assert!(!svg.contains("<text"));
    assert!(svg.contains("width=\"") && svg.contains("mm\""));
}

#[test]
fn refused_inputs() {
    let (g, k) = grid_with(3, 3, 6, 2, 1);
    let bad = ChartSpec { ribbon_st: 0, ..ChartSpec::for_grid(&g) };
    assert!(matches!(chart(&g, &k, &bad, Some(aida(14))), Err(Error::InvalidSetting(_))));
    let bad = ChartSpec { cell_st: 3, ribbon_st: 2, ..ChartSpec::for_grid(&g) };
    assert!(matches!(chart(&g, &k, &bad, Some(aida(14))), Err(Error::InvalidSetting(_))));
    assert!(matches!(chart(&g, &k, &ChartSpec::for_grid(&g), None), Err(Error::MissingSetting(_))));
    let not_fabric = shipped_material("pet_190").unwrap();
    assert!(matches!(chart(&g, &k, &ChartSpec::for_grid(&g), Some(not_fabric)), Err(Error::MissingSetting(_))));
    let half = GridSource::with_rows(3, knotwork_core::Half(5));
    let hk = Design::grid(half.clone()).weave().unwrap();
    assert!(matches!(chart(&half, &hk, &ChartSpec::for_grid(&half), Some(aida(14))), Err(Error::InvalidSetting(_))));
}

#[test]
fn breaks_masks_and_open_borders_chart() {
    // Breaks (both Wall states) and a Mask: every strand still shows, no panic.
    let mut g = GridSource::new(6, 6);
    g.breaks.insert(knotwork_core::Pivot::new(3, 2), knotwork_core::Break::Horizontal);
    g.breaks.insert(knotwork_core::Pivot::new(6, 5), knotwork_core::Break::Vertical);
    g.breaks.insert(knotwork_core::Pivot::new(5, 6), knotwork_core::Break::Vertical);
    g.masks.insert(knotwork_core::Cell::new(5, 5));
    let k = Design::grid(g.clone()).weave().unwrap();
    let m = build(&g, &k);
    let strands: BTreeSet<u32> = m.strand_at.iter().flatten().copied().collect();
    assert_eq!(strands.len(), k.strands().len());
    // A masked cell stays unstitched.
    for r in 30..36 {
        for c in 30..36 {
            assert_eq!(m.cell(c, r), None);
        }
    }
    let mut g = GridSource::new(4, 4);
    g.border = knotwork_core::Border::Open { sides: knotwork_core::SideSet::of(&[knotwork_core::Side::E]) };
    let k = Design::grid(g.clone()).weave().unwrap();
    let m = build(&g, &k);
    assert!(m.notes.iter().any(|n| n == "fab-chart-note-open-ends"));
    assert_eq!(m.layout, CellLayout::Grid);
}

#[cfg(feature = "pdf")]
#[test]
fn pdf_has_a_key_page_then_chart_pages() {
    let (g, k) = bookmark();
    let m = build(&g, &k);
    let a = knotwork_fab::chart_pdf(&m, Some(aida(14))).unwrap();
    assert_eq!(a.pages, Some(2));
    let pdf = Pdf::load(&a.bytes);
    assert_eq!(pdf.page_ids().len(), 2);
    let mb = pdf.media_box(1);
    assert!((mb[2] - 595.276).abs() < 1e-3 && (mb[3] - 841.890).abs() < 1e-3);
    assert_eq!(a.bytes, knotwork_fab::chart_pdf(&m, Some(aida(14))).unwrap().bytes, "deterministic");
    assert!(a.report.ok());
    // 40 × 200: key page + chart pages.
    let (g, k) = grid_with(4, 20, 10, 3, 1);
    let m = build(&g, &k);
    let a = knotwork_fab::chart_pdf(&m, Some(aida(14))).unwrap();
    assert_eq!(a.pages, Some(1 + m.pages.len() as u32));
}

#[cfg(feature = "pdf")]
#[test]
fn export_dispatches_the_chart_purpose() {
    use knotwork_fab::{ExportSettings, Format, Purpose, export, shipped_profile};
    let (g, k) = bookmark();
    let design = Design::grid(g.clone());
    let s = scene(&design, Purpose::Chart, None);
    let profile = shipped_profile("chart_pdf").unwrap();
    assert_eq!(knotwork_fab::default_profile(Purpose::Chart).id, "chart_pdf");
    let missing = export(&s, Purpose::Chart, profile, Some(aida(14)), &ExportSettings::default());
    assert!(matches!(missing, Err(Error::MissingSetting(_))));
    let settings = ExportSettings { chart: Some(build(&g, &k)), ..ExportSettings::default() };
    let a = export(&s, Purpose::Chart, profile, Some(aida(14)), &settings).unwrap();
    assert_eq!(a.format, Format::Pdf);
    assert_eq!(a.report.size_mm, [32.657, 130.629]);
    let svg = export(
        &s,
        Purpose::Chart,
        profile,
        Some(aida(14)),
        &ExportSettings { format: Some(Format::Svg), ..settings.clone() },
    )
    .unwrap();
    assert!(String::from_utf8(svg.bytes).unwrap().starts_with("<svg"));
}
