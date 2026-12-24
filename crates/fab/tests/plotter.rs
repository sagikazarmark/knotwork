//! S3: Plotter export.
#![cfg(feature = "dxf")]

mod common;

use knotwork_core::Design;
use knotwork_fab::{
    ExportSettings, Format, PathOrder, PenGap, PlotterMode, PlotterSpec, export, linemerge_noop, plotter_layers,
    plotter_paths, scan_forbidden, shipped_profile,
};
use knotwork_geom::kurbo::{ParamCurve, PathEl, Shape};
use knotwork_geom::{GeometryMode, Purpose, Scene};

fn scene(d: &Design) -> Scene {
    common::scene(d, Purpose::Plotter, Some(GeometryMode::True))
}

fn pen(under_gap: PenGap) -> PlotterSpec {
    PlotterSpec { mode: PlotterMode::Draw, under_gap, ..PlotterSpec::default() }
}

fn export_bytes(s: &Scene, profile: &str, format: Format, spec: PlotterSpec) -> Vec<u8> {
    let settings = ExportSettings { format: Some(format), plotter: Some(spec), ..ExportSettings::default() };
    export(s, Purpose::Plotter, shipped_profile(profile).unwrap(), None, &settings)
        .unwrap_or_else(|e| panic!("{profile}: {e}"))
        .bytes
}

fn sub_paths(p: &knotwork_geom::kurbo::BezPath) -> usize {
    p.elements().iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count()
}

fn designs() -> Vec<(&'static str, Design)> {
    vec![
        ("plait-2x3", common::plait(2, 3)),
        ("plait-4x4", common::plait(4, 4)),
        ("plait-6x4", common::plait(6, 4)),
        ("breaks-5x7", common::breaks_5x7()),
    ]
}

/// With `--under-gap none` the path count equals the Strand count
/// and `vpype linemerge` is a no-op.
#[test]
fn path_count_equals_strand_count() {
    for (name, d) in designs() {
        let s = scene(&d);
        let strands = d.weave().unwrap().strands().len();
        let paths = plotter_paths(&s, PenGap::None, PathOrder::Strand);
        assert_eq!(paths.len(), strands, "{name}");
        assert!(paths.iter().all(|p| sub_paths(p) == 1), "{name}: one continuous path each");
        assert!(linemerge_noop(&paths, 0.05), "{name}");
        for profile in ["generic_plotter", "cricut_12x12"] {
            let svg = String::from_utf8(export_bytes(&s, profile, Format::Svg, pen(PenGap::None))).unwrap();
            assert_eq!(svg.matches("<path").count(), strands, "{name} {profile}");
            assert!(svg.contains("mm\" height=") && svg.contains("viewBox=\"0 0 "), "mm units");
            assert!(scan_forbidden(&svg, shipped_profile(profile).unwrap()).is_empty());
        }
    }
}

/// `--under-gap <mm>`: the under line stops `d` short of the over Centreline,
/// one sub-path per piece, still one path per Strand.
#[test]
fn under_gap_breaks_at_every_under_crossing() {
    for (name, d) in designs() {
        let s = scene(&d);
        let gap = 1.0;
        let paths = plotter_paths(&s, PenGap::Mm(gap), PathOrder::Strand);
        assert_eq!(paths.len(), s.strands.len(), "{name}");
        // Every Crossing has one under Pass; closed Strands give one piece per under Pass.
        let pieces: usize = paths.iter().map(sub_paths).sum();
        assert_eq!(pieces, s.crossings.len(), "{name}");
        assert!(linemerge_noop(&paths, 0.05), "{name}");
        // Piece ends sit `gap / sin φ` (90° here) of arc length from a Crossing.
        for p in &paths {
            let mut start = None;
            for el in p.elements() {
                if let PathEl::MoveTo(q) = el {
                    start = Some(*q);
                    let d = s.crossings.iter().map(|c| (c.at - *q).hypot()).fold(f64::INFINITY, f64::min);
                    assert!((d - gap).abs() < 1e-3, "{name}: piece starts {d} mm from its Crossing");
                }
            }
            assert!(start.is_some());
        }
    }
}

/// Pen output keeps curves (no flattening) and order is a permutation.
#[test]
fn path_order() {
    let s = scene(&common::breaks_5x7());
    let by_strand = plotter_paths(&s, PenGap::None, PathOrder::Strand);
    let inner = plotter_paths(&s, PenGap::None, PathOrder::InnerFirst);
    let layer = plotter_paths(&s, PenGap::None, PathOrder::Layer);
    assert_eq!(by_strand, layer);
    assert_eq!(inner.len(), by_strand.len());
    for p in &inner {
        assert!(by_strand.contains(p));
    }
    // Inner first: no later path's box lies inside an earlier path's box.
    let boxes: Vec<_> = inner.iter().map(|p| p.bounding_box()).collect();
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            let (a, b) = (boxes[i], boxes[j]);
            let b_inside_a = a.x0 <= b.x0 && a.y0 <= b.y0 && a.x1 >= b.x1 && a.y1 >= b.y1 && a != b;
            assert!(!b_inside_a, "path {j} lies inside the earlier path {i}");
        }
    }
    assert!(by_strand.iter().any(|p| p.elements().iter().any(|e| matches!(e, PathEl::CurveTo(..)))), "curves kept");
    assert_eq!(PathOrder::parse("inner-first"), Some(PathOrder::InnerFirst));
    assert_eq!(PathOrder::parse("strand"), Some(PathOrder::Strand));
    assert_eq!(PathOrder::parse("x"), None);
}

/// The pen layer is stroked at the pen width; Cricut's pen layer is its
/// blue "draw" layer, Plain SVG without metadata or comments.
#[test]
fn pen_width_layer() {
    let s = scene(&common::plait(3, 3));
    let spec = PlotterSpec { pen_width_mm: 0.5, ..pen(PenGap::None) };
    let svg = String::from_utf8(export_bytes(&s, "generic_plotter", Format::Svg, spec.clone())).unwrap();
    assert!(svg.contains("stroke-width=\"0.5\""), "{svg}");
    assert!(svg.contains("id=\"layer-score\""), "pen paths on the draw layer");
    let cricut = String::from_utf8(export_bytes(&s, "cricut_12x12", Format::Svg, spec)).unwrap();
    assert!(cricut.contains("stroke=\"#0000ff\"") && !cricut.contains("inkscape") && !cricut.contains("<!--"));
    assert!(!cricut.contains("fill=\"#"), "pen lines are not filled");
}

/// An Ornament ring: the pen draws its two edges after the
/// Strands as one more path (two closed lines, nothing for linemerge); the
/// knife cuts it with the ribbon outlines.
#[test]
fn an_ornament_ring_is_drawn_last_and_cut_with_the_outlines() {
    use knotwork_geom::{LayoutOptions, Ornament, Ring, Style, layout};
    let d = common::plait(3, 3);
    let style = Style { ornament: Some(Ornament::Ring(Ring::default())), ..Style::default() };
    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..Default::default() };
    let s = layout(&d.weave().unwrap(), &d, &style, Purpose::Plotter, &opts).unwrap();
    let strands = d.weave().unwrap().strands().len();
    let paths = plotter_paths(&s, PenGap::None, PathOrder::Strand);
    assert_eq!(paths.len(), strands + 1);
    assert_eq!(sub_paths(&paths[strands]), 2, "the ring's two edges, last");
    assert!(linemerge_noop(&paths, 0.05));
    let spec = PlotterSpec { mode: PlotterMode::Cut, ..PlotterSpec::default() };
    let l = plotter_layers(&s, &spec, shipped_profile("generic_plotter").unwrap(), None).unwrap();
    let plain = plotter_layers(&scene(&d), &spec, shipped_profile("generic_plotter").unwrap(), None).unwrap();
    assert_eq!(l.cut.len(), plain.cut.len() + 2);
}

/// Knife mode cuts the ribbon outlines (closed contours, no kerf).
#[test]
fn knife_mode_cuts_outlines() {
    let s = scene(&common::plait(3, 3));
    let spec = PlotterSpec { mode: PlotterMode::Cut, ..PlotterSpec::default() };
    let l = plotter_layers(&s, &spec, shipped_profile("generic_plotter").unwrap(), None).unwrap();
    assert!(!l.cut.is_empty() && l.score.is_empty());
    assert!(l.cut.iter().all(|p| p.elements().last() == Some(&PathEl::ClosePath)));
    // Cricut fills its cut layer: one compound even-odd path.
    let svg = String::from_utf8(export_bytes(&s, "cricut_12x12", Format::Svg, spec)).unwrap();
    assert_eq!(svg.matches("<path").count(), 1);
    assert!(svg.contains("fill-rule=\"evenodd\"") && !svg.contains("stroke=\"#"));
}

/// Plotter DXF: one entity per piece, on the draw layer.
#[test]
fn plotter_dxf() {
    let s = scene(&common::plait(4, 4));
    let bytes = export_bytes(&s, "generic_plotter", Format::Dxf, pen(PenGap::None));
    let text = String::from_utf8(bytes).unwrap();
    let ents = text.matches("\nLWPOLYLINE\n").count() + text.matches("\n  0\nLINE\n").count();
    assert_eq!(ents, s.strands.len(), "{text}");
    assert!(text.contains("\n  8\nDRAW\n"));
}

#[test]
fn plotter_export_is_deterministic() {
    let s = scene(&common::breaks_5x7());
    let a = export_bytes(&s, "generic_plotter", Format::Svg, pen(PenGap::Mm(0.8)));
    let b = export_bytes(&s, "generic_plotter", Format::Svg, pen(PenGap::Mm(0.8)));
    assert_eq!(a, b);
    let p = plotter_paths(&s, PenGap::Mm(0.8), PathOrder::Strand);
    assert!(p.iter().all(|p| p.segments().all(|s| s.start().x.is_finite())));
}
