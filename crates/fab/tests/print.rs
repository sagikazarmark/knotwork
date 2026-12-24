//! S3 dimensional tests of the Print pipeline.
#![cfg(feature = "pdf")]

mod common;

use common::*;
use knotwork_fab::{
    CheckCode, FixAction, Labels, PT_PER_MM, PageRole, Paper, PrintSpec, Severity, TilingSpec, plan_print, print_pdf,
    registration_points, scale_bar_mm, tile, tile_area, validate_print,
};
use knotwork_geom::kurbo::{Point, Rect};

const A4_W_PT: f64 = 595.276;
const A4_H_PT: f64 = 841.890;

#[test]
fn a4_media_box_is_exact() {
    let s = print_scene(&plait(5, 7));
    let a = print_pdf(&s, &Default::default(), &PrintSpec::default(), &Labels::default()).unwrap();
    assert_eq!(a.mime, "application/pdf");
    assert_eq!(a.pages, Some(1));
    let pdf = Pdf::load(&a.bytes);
    let mb = pdf.media_box(0);
    assert_eq!(mb.len(), 4);
    assert!(mb[0].abs() < 1e-9 && mb[1].abs() < 1e-9);
    assert!((mb[2] - A4_W_PT).abs() < 1e-3, "MediaBox width {}", mb[2]);
    assert!((mb[3] - A4_H_PT).abs() < 1e-3, "MediaBox height {}", mb[3]);
    let size = Paper::a4().size_pt();
    assert!((size.width - 210.0 * 72.0 / 25.4).abs() < 1e-12);
    // No UserUnit anywhere.
    assert!(!a.bytes.windows(8).any(|w| w == b"UserUnit"));
}

#[test]
fn scale_bar_is_100_mm_in_device_space() {
    let s = print_scene(&plait(5, 7));
    let a = print_pdf(&s, &Default::default(), &PrintSpec::default(), &Labels::default()).unwrap();
    let pdf = Pdf::load(&a.bytes);
    let lines = device_lines(&pdf.ops(0));
    let bar = 100.0 * 72.0 / 25.4;
    let found = lines.iter().filter(|(p, q)| (p.1 - q.1).abs() < 1e-3 && ((q.0 - p.0).abs() - bar).abs() < 1e-3);
    assert_eq!(found.count(), 1, "exactly one horizontal 283.465 pt line (the bar)");
    assert!((bar - 283.465).abs() < 1e-3);
    // Ticks every 10 mm: 11 vertical lines spaced 28.3465 pt.
    let mut ticks: Vec<f64> = lines
        .iter()
        .filter(|(p, q)| (p.0 - q.0).abs() < 1e-3 && ((p.1 - q.1).abs() - 2.0 * PT_PER_MM).abs() < 1e-2)
        .map(|(p, _)| p.0)
        .collect();
    ticks.sort_by(f64::total_cmp);
    assert_eq!(ticks.len(), 9, "inner 2 mm ticks");
    for w in ticks.windows(2) {
        assert!((w[1] - w[0] - 10.0 * PT_PER_MM).abs() < 1e-3);
    }
}

#[test]
fn narrow_pages_get_a_50_mm_bar() {
    assert_eq!(scale_bar_mm(200.0), 100.0);
    assert_eq!(scale_bar_mm(109.9), 50.0);
    let spec = PrintSpec { paper: Paper::custom(100.0, 150.0), ..PrintSpec::default() };
    let plan = plan_print(Rect::new(0.0, 0.0, 20.0, 20.0), &spec, &Labels::default());
    let bar = plan.pages[0].marks.iter().find(|m| m.d.starts_with("M 5 ")).expect("bar from the left margin");
    assert!(bar.d.contains("L 55 "), "{}", bar.d);
}

#[test]
fn tiling_formulas() {
    let paper = Paper::a4();
    let t = TilingSpec::on();
    let trim = tile_area(&paper);
    let (pw, ph) = (trim.width(), trim.height());
    // A4 portrait, margin 5: printable 200 × 287; trim = 184 × 259.
    assert!((pw - 184.0).abs() < 1e-9 && (ph - 259.0).abs() < 1e-9);
    let o = 10.0;
    let expect = |d: f64, p: f64| (((d - o) / (p - o)).ceil() as u32).max(1);
    for (w, h) in [(600.0, 400.0), (100.0, 100.0), (184.0, 259.0), (185.0, 260.0), (358.0, 508.0), (359.0, 509.0)] {
        let tl = tile(Rect::new(-3.0, 7.0, -3.0 + w, 7.0 + h), &paper, &t);
        assert_eq!(tl.cols, expect(w, pw), "cols for {w}");
        assert_eq!(tl.rows, expect(h, ph), "rows for {h}");
        assert_eq!(tl.tiles.len() as u32, tl.cols * tl.rows);
        assert!((tl.overlap_mm - o).abs() < 1e-12);
    }
    // Example: 600 × 400 on A4 → 4 × 2.
    let tl = tile(Rect::new(0.0, 0.0, 600.0, 400.0), &paper, &t);
    assert_eq!((tl.cols, tl.rows), (4, 2));
    // Neighbours share an o-wide strip; tiles are never shrunk.
    for r in 0..tl.rows {
        for c in 0..tl.cols {
            let a = tl.get(r, c).unwrap();
            assert!((a.scene_rect.width() - pw).abs() < 1e-9 && (a.scene_rect.height() - ph).abs() < 1e-9);
            assert_eq!(a.index, r * tl.cols + c + 1);
            if let Some(b) = tl.get(r, c + 1) {
                assert!((a.scene_rect.x1 - b.scene_rect.x0 - o).abs() < 1e-9);
            }
            if let Some(b) = tl.get(r + 1, c) {
                assert!((a.scene_rect.y1 - b.scene_rect.y0 - o).abs() < 1e-9);
            }
        }
    }
    // Tiles cover the design.
    let last = tl.tiles.last().unwrap();
    assert!(last.scene_rect.x1 >= 600.0 && last.scene_rect.y1 >= 400.0);
    // Plan: page map + 8 tiles.
    let plan = plan_print(
        Rect::new(0.0, 0.0, 600.0, 400.0),
        &PrintSpec { tiling: t, ..PrintSpec::default() },
        &Labels::default(),
    );
    assert_eq!(plan.pages.len(), 9);
    assert!(matches!(plan.pages[0].role, PageRole::PageMap));
}

#[test]
fn registration_marks_coincide_across_neighbours() {
    let paper = Paper::a4();
    let tl = tile(Rect::new(0.0, 0.0, 600.0, 400.0), &paper, &TilingSpec::on());
    let mut shared = 0;
    for a in &tl.tiles {
        for b in &tl.tiles {
            let adjacent = (a.row == b.row && a.col + 1 == b.col) || (a.col == b.col && a.row + 1 == b.row);
            if !adjacent {
                continue;
            }
            // Where each tile prints its crosses, mapped back to Scene mm.
            let back = |t: &knotwork_fab::Tile| -> Vec<Point> {
                let to_page = t.to_page();
                let inv = to_page.inverse();
                registration_points(t, &tl).into_iter().map(|p| inv * (to_page * p)).collect()
            };
            let (pa, pb) = (back(a), back(b));
            let common: Vec<&Point> = pa.iter().filter(|p| pb.iter().any(|q| (**p - *q).hypot() < 1e-3)).collect();
            assert_eq!(common.len(), 2, "two shared crosses on the seam {:?} / {:?}", (a.row, a.col), (b.row, b.col));
            for p in common {
                // The shared cross lies inside both trims and in the overlap strip.
                for t in [a, b] {
                    let q = t.to_page() * *p;
                    assert!(t.trim.contains(q));
                }
                shared += 1;
            }
        }
    }
    // 4 × 2: 6 vertical + 4 horizontal seams.
    assert_eq!(shared, 2 * 10);
}

#[test]
fn mirror_flips_the_design_not_the_marks() {
    let drawn = Rect::new(10.0, 20.0, 60.0, 90.0);
    let labels = Labels::default();
    let plain = plan_print(drawn, &PrintSpec::default(), &labels);
    let mirrored = plan_print(drawn, &PrintSpec { mirror: true, ..PrintSpec::default() }, &labels);
    assert_eq!(plain.pages[0].marks, mirrored.pages[0].marks);
    let cx = knotwork_fab::single_area(&Paper::a4(), true).center().x;
    for p in [Point::new(10.0, 20.0), Point::new(60.0, 33.0), Point::new(42.5, 90.0)] {
        let (a, b) = (plain.pages[0].content * p, mirrored.pages[0].content * p);
        assert!((a.x + b.x - 2.0 * cx).abs() < 1e-9, "x mirrored about the page's design centre");
        assert!((a.y - b.y).abs() < 1e-12);
    }
    // Tiled: every page's marks are identical too.
    let big = Rect::new(0.0, 0.0, 400.0, 300.0);
    let t = PrintSpec { tiling: TilingSpec::on(), ..PrintSpec::default() };
    let a = plan_print(big, &t, &labels);
    let b = plan_print(big, &PrintSpec { mirror: true, ..t }, &labels);
    assert_eq!(a.pages.len(), b.pages.len());
    for (pa, pb) in a.pages.iter().zip(&b.pages) {
        if matches!(pa.role, PageRole::Tile(_)) {
            assert_eq!(pa.marks, pb.marks);
        }
    }
    // In the PDF the mark paths are byte-identical as well.
    let s = print_scene(&plait(5, 7));
    let pa = print_pdf(&s, &Default::default(), &PrintSpec::default(), &labels).unwrap();
    let pb = print_pdf(&s, &Default::default(), &PrintSpec { mirror: true, ..PrintSpec::default() }, &labels).unwrap();
    assert_ne!(pa.bytes, pb.bytes);
    assert!(pb.notes.iter().any(|n| n == "fab-note-mirrored"));
    let tail = |ops: Vec<lopdf::content::Operation>| -> Vec<String> {
        let ops: Vec<String> = ops.iter().map(|o| format!("{o:?}")).collect();
        ops[ops.len() - 40..].to_vec()
    };
    assert_eq!(tail(Pdf::load(&pa.bytes).ops(0)), tail(Pdf::load(&pb.bytes).ops(0)));
}

#[test]
fn oversize_untiled_is_c05_and_refused_unless_forced() {
    // 30 × 22 cells at 10 mm ≈ 303 × 223 mm: not on A4, fits Tabloid landscape (smaller than A3).
    let style = Default::default();
    let s = print_scene(&plait(30, 22));
    let report = validate_print(&s, &style, &PrintSpec::default());
    let c05: Vec<_> = report.with_code(CheckCode::C05).collect();
    assert_eq!(c05.len(), 1);
    assert_eq!(c05[0].severity, Severity::Error);
    assert_eq!(c05[0].message_id, "fab-c05-page-fit");
    let actions: Vec<&FixAction> = c05[0].fixes.iter().map(|f| &f.action).collect();
    assert_eq!(actions[0], &FixAction::EnableTiling);
    assert!(
        actions.iter().any(|a| matches!(a, FixAction::ChoosePaper { paper, .. } if paper == "tabloid")),
        "{actions:?}"
    );
    assert!(!report.ok());
    match print_pdf(&s, &style, &PrintSpec::default(), &Labels::default()) {
        Err(knotwork_fab::Error::Blocked(r)) => assert_eq!(*r, report),
        other => panic!("expected Blocked, got {:?}", other.map(|a| a.pages)),
    }
    let forced = print_pdf(&s, &style, &PrintSpec { force: true, ..PrintSpec::default() }, &Labels::default()).unwrap();
    assert!(forced.notes.iter().any(|n| n == "fab-note-forced"));
    assert_eq!(forced.pages, Some(1));
    assert!(!forced.report.ok());
    // 40 × 30 (≈ 403 × 303 mm) fits no shipped paper: only tiling is offered.
    let s = print_scene(&plait(40, 30));
    let report = validate_print(&s, &style, &PrintSpec::default());
    let c05 = report.with_code(CheckCode::C05).next().unwrap();
    assert_eq!(c05.fixes.len(), 1);
    // Tiling on: no error, page map + 6 tiles.
    let tiled = PrintSpec { tiling: TilingSpec::on(), ..PrintSpec::default() };
    let r = validate_print(&s, &style, &tiled);
    assert!(r.ok(), "{:?}", r.issues);
    let a = print_pdf(&s, &style, &tiled, &Labels::default()).unwrap();
    assert_eq!(a.pages, Some(7));
    assert_eq!(Pdf::load(&a.bytes).page_ids().len(), 7);
}

#[test]
fn rotate_is_offered_when_landscape_fits() {
    // 250 × 150 mm: not portrait A4 (200 wide), fits landscape (287 × 180).
    let s = print_scene(&plait(25, 15));
    let r = validate_print(&s, &Default::default(), &PrintSpec::default());
    let c05 = r.with_code(CheckCode::C05).next().expect("C05");
    assert!(matches!(c05.fixes[0].action, FixAction::RotateToFit { .. }), "{:?}", c05.fixes);
}

#[test]
fn validity_note() {
    let mut g = knotwork_core::GridSource::new(4, 4);
    g.border = knotwork_core::Border::Open { sides: knotwork_core::SideSet::of(&[knotwork_core::Side::E]) };
    let s = print_scene(&knotwork_core::Design::grid(g));
    let r = validate_print(&s, &Default::default(), &PrintSpec::default());
    let n = r.with_code(CheckCode::S12).next().expect("S12 validity note");
    assert_eq!(n.severity, Severity::Note);
    assert!(r.ok());
    let s = print_scene(&plait(3, 3));
    assert!(validate_print(&s, &Default::default(), &PrintSpec::default()).issues.is_empty());
}

#[test]
fn deterministic_bytes() {
    let s = print_scene(&plait(20, 15));
    let spec = PrintSpec { tiling: TilingSpec::on(), paper: Paper::preset("a5").unwrap(), ..PrintSpec::default() };
    let a = print_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    let b = print_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    assert!(a.pages.unwrap() > 2);
    assert_eq!(a.bytes, b.bytes);
    // No timestamps.
    assert!(!a.bytes.windows(12).any(|w| w == b"CreationDate"));
}

#[test]
fn info_dictionary_has_title_and_generator() {
    let s = print_scene(&plait(5, 7));
    let spec =
        PrintSpec { title: Some("Plait".into()), generator: Some("Knotwork test".into()), ..PrintSpec::default() };
    let a = print_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    let pdf = Pdf::load(&a.bytes);
    assert_eq!(pdf.info(b"Title").as_deref(), Some("Plait"));
    assert_eq!(pdf.info(b"Creator").as_deref(), Some("Knotwork test"));
}

#[test]
fn construction_sheet_is_device_gray() {
    let s = print_scene(&breaks_5x7());
    let spec = PrintSpec { view: knotwork_render::View::construction(), ..PrintSpec::default() };
    let a = print_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    let ops = Pdf::load(&a.bytes).ops(0);
    let names: Vec<&str> = ops.iter().map(|o| o.operator.as_str()).collect();
    assert!(names.iter().any(|n| *n == "g" || *n == "G"), "DeviceGray operators present");
    assert!(!names.iter().any(|n| *n == "rg" || *n == "RG" || *n == "sc" || *n == "scn"), "no RGB anywhere");
    // 15 %K bands: grey level 217/255.
    let grey = ops
        .iter()
        .filter(|o| o.operator == "g" || o.operator == "G")
        .any(|o| (num(&o.operands[0]) - 217.0 / 255.0).abs() < 1e-3);
    assert!(grey);
}

#[test]
fn page_map_and_tiles_are_true_scale() {
    let drawn = Rect::new(0.0, 0.0, 400.0, 300.0);
    let plan = plan_print(drawn, &PrintSpec { tiling: TilingSpec::on(), ..PrintSpec::default() }, &Labels::default());
    for p in &plan.pages {
        match &p.role {
            PageRole::Tile(t) => {
                assert_eq!(p.content_scale, 1.0);
                // A translation: the tile's Scene rect lands on the trim exactly.
                let r = p.content.transform_rect_bbox(t.scene_rect);
                assert!((r.x0 - t.trim.x0).abs() < 1e-9 && (r.y1 - t.trim.y1).abs() < 1e-9);
                assert_eq!(p.clip, Some(t.trim));
            }
            PageRole::PageMap => assert!(p.content_scale < 1.0),
            PageRole::Single => panic!("tiled"),
        }
    }
}
