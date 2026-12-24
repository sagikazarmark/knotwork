//! Box wrap and depth annotations on Print and Transfer sheets.

mod common;

use common::*;
use knotwork_fab::{
    BoxLayout, BoxSide, BoxWrap, CORNER_MARK_MM, DEPTH_STROKE_MM, DepthAnnotations, DepthPer, FixAction, Labels, Paper,
    PrintSpec, Severity, TransferSheetSpec, band_rect, depth_labels, depth_text, plan_box_wrap, print_content,
    transfer_content, validate_print, validate_transfer, vbit_depth,
};
use knotwork_geom::kurbo::Point;

fn approx(a: Point, b: Point) -> bool {
    (a - b).hypot() < 1e-6
}

/// A 2-row Border 40 cells long at 10 mm: exactly 400 mm, the perimeter of a
/// 120 × 80 mm box.
fn border() -> knotwork_geom::Scene {
    print_scene(&plait(40, 2))
}

#[test]
fn net_places_each_side_against_the_lid() {
    let s = border();
    let band = band_rect(&s, s.bounds);
    assert!((band.width() - 400.0).abs() < 1e-6 && (band.height() - 20.0).abs() < 1e-6, "{band:?}");
    let wrap = BoxWrap::new(120.0, 80.0, 30.0);
    let spec = PrintSpec { box_wrap: Some(wrap.clone()), paper: Paper::preset("a3").unwrap(), ..PrintSpec::default() };
    let plan = plan_box_wrap(band, &spec, &wrap, &Labels::default());
    assert!(plan.fits);
    assert_eq!(plan.pages.len(), 1);
    assert_eq!((plan.needed.width, plan.needed.height), (180.0, 140.0));
    let page = &plan.pages[0];
    let lid = page.lid.unwrap();
    assert_eq!((lid.width(), lid.height()), (120.0, 80.0));
    let mid = band.center().y;
    for p in &page.placements {
        assert_eq!(p.scale, 1.0);
        // Rotations only: the determinant is +1 (never mirrored).
        let c = p.content.as_coeffs();
        assert!((c[0] * c[3] - c[1] * c[2] - 1.0).abs() < 1e-12);
        let (s0, len) = p.side.span(&wrap);
        let start = p.content * Point::new(band.x0 + s0, mid);
        let end = p.content * Point::new(band.x0 + s0 + len, mid);
        // The band's start and end of this side lie on the panel's ends, half
        // way up the side; its top edge is the fold against the lid.
        let top = p.content * Point::new(band.x0 + s0 + 0.5 * len, mid - 15.0);
        match p.side {
            BoxSide::Front => {
                assert_eq!((p.panel.width(), p.panel.height()), (120.0, 30.0));
                assert!(approx(start, Point::new(p.panel.x0, p.panel.center().y)));
                assert!(approx(end, Point::new(p.panel.x1, p.panel.center().y)));
                assert!((top.y - lid.y1).abs() < 1e-6);
            }
            BoxSide::Right => {
                assert_eq!((p.panel.width(), p.panel.height()), (30.0, 80.0));
                // From the front (bottom) to the back (top).
                assert!(approx(start, Point::new(p.panel.center().x, p.panel.y1)));
                assert!(approx(end, Point::new(p.panel.center().x, p.panel.y0)));
                assert!((top.x - lid.x1).abs() < 1e-6);
            }
            BoxSide::Back => {
                assert!(approx(start, Point::new(p.panel.x1, p.panel.center().y)));
                assert!((top.y - lid.y0).abs() < 1e-6);
            }
            BoxSide::Left => {
                assert!(approx(start, Point::new(p.panel.center().x, p.panel.y0)));
                assert!(approx(end, Point::new(p.panel.center().x, p.panel.y1)));
                assert!((top.x - lid.x0).abs() < 1e-6);
            }
        }
    }
    // Fold lines dashed, the cut outline solid.
    let dashed = page.marks.iter().filter(|m| m.paint.dash.is_some()).count();
    assert_eq!(dashed, 1);
    let report = validate_print(&s, &knotwork_geom::Style::default(), &spec);
    assert!(report.ok(), "{:?}", report.issues);
    assert!(report.notes.iter().any(|n| n == "fab-note-box-wrap"));
}

#[test]
fn strips_have_corner_marks_and_true_lengths() {
    let s = border();
    let band = band_rect(&s, s.bounds);
    let wrap = BoxWrap { layout: BoxLayout::Strips, ..BoxWrap::new(120.0, 80.0, 30.0) };
    let spec = PrintSpec { box_wrap: Some(wrap.clone()), ..PrintSpec::default() };
    let plan = plan_box_wrap(band, &spec, &wrap, &Labels::default());
    let placements: Vec<_> = plan.pages.iter().flat_map(|p| p.placements.iter()).collect();
    assert_eq!(placements.iter().map(|p| p.side).collect::<Vec<_>>(), BoxSide::ALL.to_vec());
    for p in &placements {
        let (s0, len) = p.side.span(&wrap);
        assert!((p.panel.width() - len).abs() < 1e-9 && (p.panel.height() - 30.0).abs() < 1e-9);
        // Unrotated: the band runs left to right.
        assert!(approx(
            p.content * Point::new(band.x0 + s0, band.center().y),
            Point::new(p.panel.x0, p.panel.center().y)
        ));
    }
    // Corner ticks stick out above and below every strip.
    for page in &plan.pages {
        for p in &page.placements {
            let reach = page.marks.iter().any(|m| {
                m.bbox.y0 <= p.panel.y0 - CORNER_MARK_MM + 0.3
                    && m.bbox.y1 >= p.panel.y1 + CORNER_MARK_MM - 0.3
                    && m.bbox.x0 <= p.panel.x0 + 0.3
                    && m.bbox.x1 >= p.panel.x1 - 0.3
            });
            assert!(reach, "{:?}", p.side);
        }
    }
    #[cfg(feature = "pdf")]
    {
        let a = knotwork_fab::print_pdf(&s, &knotwork_geom::Style::default(), &spec, &Labels::default()).unwrap();
        assert_eq!(a.pages, Some(plan.pages.len() as u32));
        assert_eq!(Pdf::load(&a.bytes).page_ids().len(), plan.pages.len());
    }
}

#[test]
fn length_height_and_page_fit_are_checked() {
    let s = border();
    let style = knotwork_geom::Style::default();
    // A 130 × 80 box: perimeter 420 ≠ 400 → Warning; scale_to_fit clears it.
    let wrap = BoxWrap::new(130.0, 80.0, 30.0);
    let spec = PrintSpec { box_wrap: Some(wrap.clone()), paper: Paper::preset("a3").unwrap(), ..PrintSpec::default() };
    let r = validate_print(&s, &style, &spec);
    let i = r.issues.iter().find(|i| i.message_id == "box-wrap-perimeter").unwrap();
    assert_eq!(i.severity, Severity::Warning);
    let fit = PrintSpec { box_wrap: Some(BoxWrap { scale_to_fit: true, ..wrap }), ..spec.clone() };
    let r = validate_print(&s, &style, &fit);
    assert!(!r.issues.iter().any(|i| i.message_id == "box-wrap-perimeter"), "{:?}", r.issues);
    assert!(r.notes.iter().any(|n| n == "fab-note-box-wrap-scaled"));
    // Sides lower than the band: Warning (the band is clipped).
    let low = PrintSpec { box_wrap: Some(BoxWrap::new(120.0, 80.0, 15.0)), ..spec.clone() };
    let r = validate_print(&s, &style, &low);
    assert!(r.issues.iter().any(|i| i.message_id == "box-wrap-height" && i.severity == Severity::Warning));
    // A net larger than A4: an Error with fixes, and print refuses.
    let big = PrintSpec { box_wrap: Some(BoxWrap::new(120.0, 80.0, 60.0)), ..PrintSpec::default() };
    let r = validate_print(&s, &style, &big);
    let i = r.issues.iter().find(|i| i.message_id == "box-wrap-page-fit").unwrap();
    assert_eq!(i.severity, Severity::Error);
    assert!(i.fixes.iter().any(|f| matches!(f.action, FixAction::ChoosePaper { .. } | FixAction::RotateToFit { .. })));
    #[cfg(feature = "pdf")]
    assert!(matches!(
        knotwork_fab::print_pdf(&s, &style, &big, &Labels::default()),
        Err(knotwork_fab::Error::Blocked(_))
    ));
    // Non-positive dimensions.
    let bad = PrintSpec { box_wrap: Some(BoxWrap::new(0.0, 80.0, 30.0)), ..PrintSpec::default() };
    assert!(validate_print(&s, &style, &bad).issues.iter().any(|i| i.message_id == "box-wrap-invalid"));
}

#[test]
fn depth_values_follow_the_vbit_formula() {
    let w = 3.0;
    assert!((vbit_depth(w, 90.0) - 0.5 * w).abs() < 1e-12);
    assert!((vbit_depth(w, 60.0) - 0.8660 * w).abs() < 1e-4);
    assert_eq!(depth_text(&DepthAnnotations::new(90.0, DepthPer::Strand), w).0, "d = 1.50 mm");
    assert_eq!(depth_text(&DepthAnnotations::new(60.0, DepthPer::Strand), w).0, "d = 2.60 mm");
    let custom = DepthAnnotations { label: "mélység {d} mm".into(), ..DepthAnnotations::new(90.0, DepthPer::Strand) };
    assert_eq!(depth_text(&custom, 4.0).0, "mélység 2.00 mm");
}

#[test]
fn one_label_per_strand_or_crossing_clear_of_the_ribbons() {
    for (d, strands) in [(plait(2, 2), 2usize), (plait(4, 6), 2), (breaks_5x7(), 1)] {
        let s = print_scene(&d);
        assert_eq!(s.summary.strands, strands);
        let per_strand = depth_labels(&s, &DepthAnnotations::new(60.0, DepthPer::Strand));
        assert_eq!(per_strand.len(), strands);
        let mut of: Vec<u32> = per_strand.iter().map(|l| l.of).collect();
        of.dedup();
        assert_eq!(of.len(), strands);
        let per_crossing = depth_labels(&s, &DepthAnnotations::new(60.0, DepthPer::Crossing));
        assert_eq!(per_crossing.len(), s.crossings.len());
        for l in per_strand.iter().chain(&per_crossing) {
            assert!((l.depth_mm - vbit_depth(s.width_mm, 60.0)).abs() < 1e-12);
            assert!((l.bbox.height() - knotwork_fab::DEPTH_TEXT_MM).abs() < 1e-9);
        }
    }
    // Solomon's knot has room: the per-Strand labels sit beside their Ribbons,
    // outside every Ribbon.
    let s = print_scene(&plait(2, 2));
    for l in depth_labels(&s, &DepthAnnotations::new(90.0, DepthPer::Strand)) {
        let centre = l.bbox.center();
        for c in &s.crossings {
            assert!((c.at - centre).hypot() > 0.5 * s.width_mm, "{l:?}");
        }
    }
}

#[test]
fn annotations_join_print_and_transfer_content() {
    let d = breaks_5x7();
    let style = knotwork_geom::Style::default();
    let s = print_scene(&d);
    let plain = print_content(&s, &style, &PrintSpec::default()).unwrap();
    let spec =
        PrintSpec { depth_annotations: Some(DepthAnnotations::new(60.0, DepthPer::Crossing)), ..PrintSpec::default() };
    let with = print_content(&s, &style, &spec).unwrap();
    assert!(with.items.len() > plain.items.len());
    let extra = &with.items[plain.items.len()..];
    assert!(extra.iter().all(|i| i.layer == knotwork_geom::Layer::Marks && i.paint.stroke_width == DEPTH_STROKE_MM));
    assert!(with.drawn.contains(extra[0].bbox.center()));
    // The transfer sheet keeps T01: no fills, line weights in {0.25, 0.35, 0.5}.
    let t = transfer_scene(&d);
    let tspec = TransferSheetSpec { print: spec, ..TransferSheetSpec::default() };
    let c = transfer_content(&t, &tspec).unwrap();
    assert!(
        c.items
            .iter()
            .any(|i| i.layer == knotwork_geom::Layer::Marks && i.paint.linecap == knotwork_render::LineCap::Round)
    );
    let r = validate_transfer(&t, &tspec);
    assert!(r.ok(), "{:?}", r.issues);
    #[cfg(feature = "pdf")]
    {
        let a = knotwork_fab::transfer_pdf(&t, &style, &tspec, &Labels::default()).unwrap();
        let b = knotwork_fab::transfer_pdf(&t, &style, &tspec, &Labels::default()).unwrap();
        assert_eq!(a.bytes, b.bytes, "deterministic");
    }
}
