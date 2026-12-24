//! Dot-grid sheet and counts caption PDFs.
#![cfg(feature = "pdf")]

mod common;

use common::*;
use knotwork_fab::{
    CHECK_BAR_MM, DotGridLabels, DotGridSpec, Labels, Orientation, PT_PER_MM, Paper, PrintSpec, dot_grid, dot_grid_pdf,
    print_pdf, print_pdf_with_caption,
};

#[test]
fn dot_grid_page_size_check_bar_and_dot_count() {
    for (cols, rows, paper) in [(5, 7, Paper::a4()), (12, 8, Paper::a4().with_orientation(Orientation::Landscape))] {
        let spec = DotGridSpec { cols, rows, pitch_mm: 10.0, paper: paper.clone(), ..Default::default() };
        let a = dot_grid_pdf(&spec, &DotGridLabels::default()).unwrap();
        assert_eq!(a.pages, Some(1));
        let pdf = Pdf::load(&a.bytes);
        let mb = pdf.media_box(0);
        let size = paper.size_pt();
        assert!((mb[2] - size.width).abs() < 1e-3 && (mb[3] - size.height).abs() < 1e-3, "{mb:?}");
        let ops = pdf.ops(0);
        // Every dot is one fill; nothing else is filled.
        let fills = ops.iter().filter(|o| matches!(o.operator.as_str(), "f" | "f*" | "F")).count();
        assert_eq!(fills as u32, (cols + 1) * (rows + 1) + cols * rows, "{cols}×{rows}");
        // The check bar: exactly one horizontal 10 mm = 28.346 pt line.
        let bar = CHECK_BAR_MM * PT_PER_MM;
        assert!((bar - 28.346).abs() < 1e-3);
        let lines = device_lines(&ops);
        let found = lines.iter().filter(|(p, q)| (p.1 - q.1).abs() < 1e-3 && ((q.0 - p.0).abs() - bar).abs() < 1e-3);
        assert_eq!(found.count(), 1, "one 28.346 pt horizontal line");
        // True pitch: primary dots 10 mm apart.
        let sheet = dot_grid(&spec, &DotGridLabels::default()).unwrap();
        assert!((sheet.primary[1].x - sheet.primary[0].x - 10.0).abs() < 1e-12);
    }
}

#[test]
fn caption_adds_marks_and_empty_caption_is_print_pdf() {
    let s = print_scene(&plait(5, 7));
    let spec = PrintSpec::default();
    let plain = print_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    let same = print_pdf_with_caption(&s, &Default::default(), &spec, &Labels::default(), &[]).unwrap();
    assert_eq!(plain.bytes, same.bytes);
    let caption = ["5 × 7 cells".to_string(), "1 Strand, 58 Crossings, 37 Regions".to_string()];
    let with = print_pdf_with_caption(&s, &Default::default(), &spec, &Labels::default(), &caption).unwrap();
    assert_ne!(plain.bytes, with.bytes);
    let n = |b: &[u8]| device_lines(&Pdf::load(b).ops(0)).len();
    assert!(n(&with.bytes) > n(&plain.bytes) + 20, "caption strokes drawn");
}
