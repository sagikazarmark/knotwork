//! S3 tests of the Transfer sheet.
#![cfg(feature = "pdf")]

mod common;

use common::*;
use knotwork_fab::{
    CheckCode, Labels, LineWeight, PrintSpec, TransferLines, TransferSheetSpec, stop_cut_ticks, transfer_content,
    transfer_pdf, validate_transfer,
};
use knotwork_geom::kurbo::{ParamCurve, ParamCurveDeriv, ParamCurveNearest, PathSeg};
use knotwork_geom::{GeometryMode, Purpose, Role};

#[test]
fn no_fill_operator_in_any_page_stream() {
    let s = transfer_scene(&breaks_5x7());
    for lines in [TransferLines::EdgesOnly, TransferLines::CentrelineOnly, TransferLines::Both] {
        for w in LineWeight::ALL {
            let spec = TransferSheetSpec { lines, line_mm: w, ..TransferSheetSpec::default() };
            let a = transfer_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
            assert!(a.report.ok(), "{:?}", a.report.issues);
            let pdf = Pdf::load(&a.bytes);
            for page in 0..pdf.page_ids().len() {
                let ops = pdf.ops(page);
                assert!(!ops.is_empty());
                for op in &ops {
                    assert!(!FILL_OPS.contains(&op.operator.as_str()), "fill operator {} in page {page}", op.operator);
                }
                // The line weight appears as a `w` operand in mm user space.
                assert!(ops.iter().any(|o| o.operator == "w" && (num(&o.operands[0]) - w.mm()).abs() < 1e-6));
            }
        }
    }
}

#[test]
fn line_weights_are_exact_and_unfilled() {
    let s = transfer_scene(&breaks_5x7());
    for w in LineWeight::ALL {
        let spec = TransferSheetSpec { line_mm: w, lines: TransferLines::Both, ..TransferSheetSpec::default() };
        let c = transfer_content(&s, &spec).unwrap();
        assert!(!c.items.is_empty());
        for it in &c.items {
            assert!(it.paint.fill.is_none());
            assert_eq!(it.paint.stroke_width, w.mm());
            assert_eq!(it.paint.linecap, knotwork_render::LineCap::Butt);
        }
    }
    let r = validate_transfer(&s, &TransferSheetSpec::default());
    assert!(r.with_code(CheckCode::T01).next().is_none());
    assert_eq!(r.purpose, Purpose::TransferSheet);
}

/// Scene-space endpoints of a path.
fn endpoints(p: &knotwork_geom::kurbo::BezPath) -> (knotwork_geom::kurbo::Point, knotwork_geom::kurbo::Point) {
    let segs: Vec<PathSeg> = p.segments().collect();
    (segs[0].eval(0.0), segs.last().unwrap().eval(1.0))
}

#[test]
fn transfer_ticks_meet_visible_ribbon_edges() {
    for design in [plait(2, 2), breaks_5x7()] {
        let s = transfer_scene(&design);
        let content = transfer_content(&s, &TransferSheetSpec::default()).unwrap();
        assert!(!content.items.is_empty());
        // A tick closes the visible ribbon, including narrow sections near a
        // turn. Separate, fixed-width marks leave these contours open.
        for item in &content.items {
            assert!(
                matches!(item.path.elements().last(), Some(knotwork_geom::kurbo::PathEl::ClosePath)),
                "ribbon edges and stop-cut ticks must form continuous closed contours"
            );
        }
        let cuts: Vec<_> = s.items.iter().filter(|i| i.role == Role::GapCut).collect();
        assert!(!cuts.is_empty());
        for cut in cuts {
            let (a, b) = endpoints(&cut.path);
            for end in [a, b] {
                let distance = content
                    .items
                    .iter()
                    .flat_map(|i| i.path.segments())
                    .map(|seg| seg.nearest(end, 1e-6).distance_sq.sqrt())
                    .fold(f64::INFINITY, f64::min);
                assert!(distance < 0.02, "stop-cut end {end:?} is {distance} mm from the visible contour");
            }
        }
    }
}

#[test]
fn transfer_tick_toggle_and_both_lines() {
    let s = transfer_scene(&plait(2, 2));
    let open = transfer_content(&s, &TransferSheetSpec { stop_cut_ticks: false, ..Default::default() }).unwrap();
    let edges: Vec<_> = s.items.iter().filter(|i| i.role == Role::RibbonEdge).map(|i| &i.path).collect();
    assert_eq!(open.items.iter().map(|i| &i.path).collect::<Vec<_>>(), edges);

    let closed = transfer_content(&s, &TransferSheetSpec::default()).unwrap();
    let both = transfer_content(&s, &TransferSheetSpec { lines: TransferLines::Both, ..Default::default() }).unwrap();
    assert_eq!(&both.items[..closed.items.len()], closed.items.as_slice());
    let centres: Vec<_> =
        s.items.iter().filter(|i| matches!(i.role, Role::OverSegment | Role::UnderPiece)).map(|i| &i.path).collect();
    assert_eq!(both.items[closed.items.len()..].iter().map(|i| &i.path).collect::<Vec<_>>(), centres);
}

/// On a True Scene a stop-cut tick is the cut itself: it joins the two edge
/// ends of the visible under piece at that Gap boundary, so the lines meet,
/// and it passes (within the gap's straight-vs-traced difference) through the
/// hidden Centreline's end. A boundary without a cut (the gap reaches the
/// piece's end beside a turn-back: nothing of that side is visible within
/// the piece) keeps the perpendicular tick.
#[test]
fn two_stop_cut_ticks_per_crossing_join_the_edge_ends() {
    let s = transfer_scene(&breaks_5x7());
    let ticks = stop_cut_ticks(&s, 2.0);
    assert_eq!(ticks.len(), 2 * s.crossings.len());
    let cuts: Vec<_> = s.items.iter().filter(|i| i.role == Role::GapCut).collect();
    assert!(cuts.len() >= 2 * s.crossings.len() - 2, "{} cuts for {} Crossings", cuts.len(), s.crossings.len());
    let edge_ends: Vec<_> = s
        .items
        .iter()
        .filter(|i| i.role == Role::RibbonEdge)
        .flat_map(|i| {
            let (a, b) = endpoints(&i.path);
            [a, b]
        })
        .collect();
    // Every cut point is a vertex of the trimmed body it closes.
    let body_vertices: Vec<knotwork_geom::kurbo::Point> = s
        .items
        .iter()
        .filter(|i| i.role == Role::RibbonBody)
        .flat_map(|i| i.path.elements().iter().filter_map(|e| e.end_point()).collect::<Vec<_>>())
        .collect();
    let near = |set: &[knotwork_geom::kurbo::Point], p: knotwork_geom::kurbo::Point| {
        set.iter().any(|e| (*e - p).hypot() < 1e-6)
    };
    let hidden: Vec<_> = s.items.iter().filter(|i| i.role == Role::UnderHidden).collect();
    let (mut from_cuts, mut on_edges) = (0, 0);
    for (k, it) in hidden.iter().enumerate() {
        let (h0, h1) = endpoints(&it.path);
        for (tick, h) in [(&ticks[2 * k], h0), (&ticks[2 * k + 1], h1)] {
            let (a, b) = endpoints(tick);
            if cuts.iter().any(|c| c.path == *tick) {
                from_cuts += 1;
                assert!(
                    near(&body_vertices, a) && near(&body_vertices, b),
                    "the tick ends on the trimmed body's corners"
                );
                // … which are the edges' ends — except beside a turn-back, where the
                // visible stretch within the piece is a sliver (< 0.3 mm) whose lone
                // edge geom leaves out and whose cut runs to the piece's end line.
                on_edges += usize::from(near(&edge_ends, a) && near(&edge_ends, b));
                // Spans the ribbon: about the Width (the cut is oblique to the edges where they curve).
                let span = (b - a).hypot();
                assert!(span > 0.9 * s.width_mm && span < 1.6 * s.width_mm, "span {span}");
                // Through the hidden Centreline's end, give or take the traced gap.
                let d = tick.segments().map(|sg| sg.nearest(h, 1e-6).distance_sq.sqrt()).fold(f64::INFINITY, f64::min);
                assert!(d < 0.6, "tick passes {d} mm from the gap boundary on the Centreline");
            } else {
                assert!(((b - a).hypot() - 2.0).abs() < 1e-9 && (a.midpoint(b) - h).hypot() < 1e-9, "fallback tick");
            }
        }
    }
    assert_eq!(from_cuts, cuts.len());
    assert!(on_edges * 10 >= from_cuts * 7, "{on_edges} of {from_cuts} ticks join two edge ends");
}

/// Without cuts (a Painted Scene) the tick is the perpendicular `tick_mm`
/// segment centred on the under Centreline at the Gap boundary.
#[test]
fn stop_cut_ticks_fall_back_to_perpendicular_segments_without_cuts() {
    let s = scene(&breaks_5x7(), Purpose::TransferSheet, Some(GeometryMode::Painted));
    assert!(s.items.iter().all(|i| i.role != Role::GapCut));
    let ticks = stop_cut_ticks(&s, 2.0);
    assert_eq!(ticks.len(), 2 * s.crossings.len());
    let hidden: Vec<_> = s.items.iter().filter(|i| i.role == Role::UnderHidden).collect();
    for (k, it) in hidden.iter().enumerate() {
        let segs: Vec<PathSeg> = it.path.segments().collect();
        let tangent = |seg: &PathSeg, t: f64| match seg {
            PathSeg::Line(l) => l.p1 - l.p0,
            PathSeg::Quad(q) => q.deriv().eval(t).to_vec2(),
            PathSeg::Cubic(c) => c.deriv().eval(t).to_vec2(),
        };
        let (t0, t1) = (tangent(&segs[0], 0.0), tangent(segs.last().unwrap(), 1.0));
        for (tick, t) in [(&ticks[2 * k], t0), (&ticks[2 * k + 1], t1)] {
            let (p0, p1) = endpoints(tick);
            let d = p1 - p0;
            assert!((d.hypot() - 2.0).abs() < 1e-9);
            let cos = d.dot(t) / (d.hypot() * t.hypot());
            assert!(cos.abs() < 1e-3, "tick ⟂ tangent, cos = {cos}");
        }
        // Centred on the gap boundary.
        let (p0, p1) = endpoints(&ticks[2 * k]);
        assert!((p0.midpoint(p1) - segs[0].eval(0.0)).hypot() < 1e-9);
    }
}

#[test]
fn edges_need_true_geometry() {
    let painted = scene(&plait(3, 3), Purpose::TransferSheet, Some(GeometryMode::Painted));
    let err = transfer_pdf(&painted, &Default::default(), &TransferSheetSpec::default(), &Labels::default());
    assert!(matches!(err, Err(knotwork_fab::Error::WrongGeometryMode { .. })));
    // Centrelines work in either mode.
    let spec = TransferSheetSpec { lines: TransferLines::CentrelineOnly, ..TransferSheetSpec::default() };
    assert!(transfer_pdf(&painted, &Default::default(), &spec, &Labels::default()).is_ok());
}

#[test]
fn transfer_mirror_and_determinism() {
    let s = transfer_scene(&plait(6, 4));
    let spec =
        TransferSheetSpec { print: PrintSpec { mirror: true, ..PrintSpec::default() }, ..TransferSheetSpec::default() };
    let a = transfer_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    let b = transfer_pdf(&s, &Default::default(), &spec, &Labels::default()).unwrap();
    assert_eq!(a.bytes, b.bytes);
    assert!(a.notes.iter().any(|n| n == "fab-note-mirrored"));
}
