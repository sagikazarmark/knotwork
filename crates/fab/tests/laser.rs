//! S3: Laser export.
#![cfg(feature = "dxf")]

mod common;

use knotwork_fab::{
    BedFit, CheckCode, CutOrder, Error, ExportSettings, Format, KerfMode, LaserSpec, LayerSelection, Layered,
    RegionParity, ScoreLines, bake_kerf, export, laser_layers, layered_bed_fit, order_cut, scan_forbidden, shipped_bed,
    shipped_material, shipped_profile,
};
use knotwork_geom::kurbo::{BezPath, ParamCurve, Rect, Shape};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Scene, Style, layout};

fn laser_scene(d: &knotwork_core::Design) -> Scene {
    common::scene(d, Purpose::Laser, Some(GeometryMode::True))
}

fn settings(format: Format, laser: LaserSpec) -> ExportSettings {
    ExportSettings { format: Some(format), laser: Some(laser), ..ExportSettings::default() }
}

fn coaster() -> LaserSpec {
    LaserSpec { engrave_regions: true, ..LaserSpec::default() }
}

fn svg_of(scene: &Scene, profile: &str, material: Option<&str>, spec: LaserSpec) -> String {
    let art = export(
        scene,
        Purpose::Laser,
        shipped_profile(profile).unwrap(),
        material.map(|m| shipped_material(m).unwrap()),
        &settings(Format::Svg, spec),
    )
    .unwrap_or_else(|e| panic!("{profile}: {e}"));
    assert_eq!(art.format, Format::Svg);
    String::from_utf8(art.bytes).unwrap()
}

const INKSCAPE: &str = "http://www.inkscape.org/namespaces/inkscape";

/// `(id, label, stroke, fill, path d's)` of every layer group.
fn layers(svg: &str) -> Vec<(String, Option<String>, Option<String>, Option<String>, Vec<String>)> {
    let doc = roxmltree::Document::parse(svg).unwrap();
    let root = doc.root_element();
    root.children()
        .filter(|n| n.has_tag_name("g"))
        .map(|g| {
            let attr = |k: &str| {
                g.attribute(k).map(str::to_string).or_else(|| {
                    // Hoisted paint may sit on the paths when a layer has one path.
                    g.descendants().filter(|n| n.has_tag_name("path")).find_map(|p| p.attribute(k).map(str::to_string))
                })
            };
            let fill = attr("fill").filter(|f| f != "none");
            let ds = g.descendants().filter(|n| n.has_tag_name("path")).map(|p| p.attribute("d").unwrap().to_string());
            (
                g.attribute("id").unwrap_or_default().to_string(),
                g.attribute((INKSCAPE, "label")).map(str::to_string),
                attr("stroke"),
                fill,
                ds.collect(),
            )
        })
        .collect()
}

fn svg_mm(svg: &str, attr: &str) -> f64 {
    let key = format!("{attr}=\"");
    let i = svg.find(&key).unwrap() + key.len();
    svg[i..].split("mm\"").next().unwrap().parse().unwrap()
}

/// LightBurn — exactly three operation layers with the palette
/// hexes and LightBurn's labels, closed cuts, no duplicates, mm units.
#[test]
fn lightburn_three_layers_with_the_palette() {
    let s = laser_scene(&common::breaks_5x7());
    let svg = svg_of(&s, "lightburn", Some("ply_3"), coaster());
    let ls = layers(&svg);
    let summary: Vec<(&str, Option<&str>, Option<&str>, Option<&str>)> =
        ls.iter().map(|(id, l, s, f, _)| (id.as_str(), l.as_deref(), s.as_deref(), f.as_deref())).collect();
    assert_eq!(
        summary,
        [
            ("layer-cut", Some("C02"), Some("#ff0000"), None),
            ("layer-score", Some("C01"), Some("#0000ff"), None),
            ("layer-engrave", Some("C00"), None, Some("#000000")),
        ],
        "{svg}"
    );
    // All cut paths closed.
    for d in &ls[0].4 {
        assert!(d.trim_end().ends_with('Z'), "open cut path {d}");
    }
    // mm root with a matching viewBox.
    let (w, h) = (svg_mm(&svg, "width"), svg_mm(&svg, "height"));
    assert!(svg.contains(&format!(
        "viewBox=\"0 0 {} {}\"",
        knotwork_geom::format_number(w, 3),
        knotwork_geom::format_number(h, 3)
    )));
    assert!(w > 40.0 && h > 60.0, "{w} × {h}");
    // Hairline strokes.
    assert!(svg.contains("stroke-width=\"0.1\""));
    // No forbidden constructs (C08) at all.
    assert!(scan_forbidden(&svg, shipped_profile("lightburn").unwrap()).is_empty());
    for bad in
        ["<text", "<clipPath", "<mask", "<pattern", "<image", "Gradient", "<use", "<filter", " transform=", "<style"]
    {
        assert!(!svg.contains(bad), "{bad}");
    }
    // Engrave fills are one compound even-odd path.
    assert_eq!(ls[2].4.len(), 1);
    assert!(svg.contains("fill-rule=\"evenodd\""));
}

#[test]
fn lightburn_report_is_clean_and_notes_the_cam_kerf() {
    let s = laser_scene(&common::breaks_5x7());
    let art = export(
        &s,
        Purpose::Laser,
        shipped_profile("lightburn").unwrap(),
        Some(shipped_material("ply_3").unwrap()),
        &settings(Format::Svg, LaserSpec { kerf_mm: Some(0.15), ..coaster() }),
    )
    .unwrap();
    assert_eq!(art.report.summary.errors, 0, "{:#?}", art.report.issues);
    assert_eq!(art.report.summary.duplicate_segments, 0);
    assert_eq!(art.report.summary.open_paths, 0);
    assert!(art.notes.iter().any(|n| n == "fab-note-kerf-cam"), "{:?}", art.notes);
}

/// xTool uses LightBurn's palette.
#[test]
fn xtool_uses_the_lightburn_palette() {
    let s = laser_scene(&common::plait(3, 3));
    let lb = layers(&svg_of(&s, "lightburn", None, coaster()));
    let xt = layers(&svg_of(&s, "xtool", None, coaster()));
    let paint = |v: &[(String, Option<String>, Option<String>, Option<String>, Vec<String>)]| {
        v.iter().map(|(id, l, s, f, _)| (id.clone(), l.clone(), s.clone(), f.clone())).collect::<Vec<_>>()
    };
    assert_eq!(paint(&lb), paint(&xt));
}

/// Glowforge — strokes cut, fills engrave, one colour per
/// operation, Plain SVG with no text.
#[test]
fn glowforge_one_colour_per_operation() {
    let s = laser_scene(&common::breaks_5x7());
    let svg = svg_of(&s, "glowforge", Some("ply_3"), coaster());
    assert!(!svg.contains("inkscape"), "Plain SVG");
    assert!(!svg.contains("<text") && !svg.contains("<title"));
    let ls = layers(&svg);
    assert_eq!(ls.len(), 3);
    let mut colours: Vec<(Option<String>, Option<String>)> = Vec::new();
    for (id, _, stroke, fill, ds) in &ls {
        assert!(!ds.is_empty());
        match id.as_str() {
            "layer-cut" | "layer-score" => assert!(stroke.is_some() && fill.is_none(), "{id}: strokes cut/score"),
            "layer-engrave" => assert!(stroke.is_none() && fill.is_some(), "{id}: fills engrave"),
            other => panic!("unexpected layer {other}"),
        }
        assert!(!colours.contains(&(stroke.clone(), fill.clone())), "colour reused by {id}");
        colours.push((stroke.clone(), fill.clone()));
    }
    // Every path of a layer inherits the layer's one colour.
    let doc = roxmltree::Document::parse(&svg).unwrap();
    for p in doc.descendants().filter(|n| n.has_tag_name("path")) {
        assert!(p.attribute("stroke").is_none() || p.parent().unwrap().attribute("stroke").is_none());
    }
}

/// Score under-gaps: broken centrelines vs whole ones vs edges.
#[test]
fn score_layer_options() {
    let d = common::plait(2, 2);
    let s = laser_scene(&d);
    let lb = shipped_profile("lightburn").unwrap();
    let whole = laser_layers(&s, &LaserSpec { score_under_gaps: false, ..LaserSpec::default() }, lb, None).unwrap();
    assert_eq!(whole.score.len(), s.strands.len(), "one closed Centreline per Strand");
    assert!(whole.score.iter().all(|p| p.elements().last() == Some(&knotwork_geom::kurbo::PathEl::ClosePath)));
    let broken = laser_layers(&s, &LaserSpec::default(), lb, None).unwrap();
    // Every Crossing has one under Pass: a closed Strand with k under-passes gives k pieces.
    assert_eq!(broken.score.len(), s.crossings.len());
    // The pieces stop where the under Ribbon ends: (w/2 + g + o)/sin φ of arc
    // length from the Crossing (chord ≤ arc length).
    let o: f64 = s.outline_mm.iter().sum();
    let h = 0.5 * s.width_mm + s.gap_mm + o;
    for p in &broken.score {
        let segs: Vec<_> = p.segments().collect();
        for end in [segs[0].start(), segs[segs.len() - 1].end()] {
            let d = s.crossings.iter().map(|c| (c.at - end).hypot()).fold(f64::INFINITY, f64::min);
            assert!(d <= h + 1e-3 && d > 0.9 * h, "piece end {d} mm from its Crossing, h = {h}");
        }
    }
    let edges = laser_layers(&s, &LaserSpec { score: ScoreLines::Edges, ..LaserSpec::default() }, lb, None).unwrap();
    assert!(!edges.score.is_empty());
    let raw = s.items.iter().filter(|i| i.role == knotwork_geom::Role::RibbonEdge).count();
    assert!(edges.score.len() < raw, "edges are chained ({} of {raw})", edges.score.len());
    let none = laser_layers(&s, &LaserSpec { score: ScoreLines::None, ..LaserSpec::default() }, lb, None).unwrap();
    assert!(none.score.is_empty());
}

/// Engrave Regions by chequerboard parity.
#[test]
fn engrave_regions_by_parity() {
    let s = laser_scene(&common::plait(2, 2));
    let lb = shipped_profile("lightburn").unwrap();
    let count = |parity| {
        let spec = LaserSpec { engrave_regions: true, engrave_parity: parity, ..LaserSpec::default() };
        laser_layers(&s, &spec, lb, None).unwrap().engrave.len()
    };
    // 2×2 plait: four corner lenses (parity A) and the central diamond (B).
    assert_eq!((count(RegionParity::A), count(RegionParity::B), count(RegionParity::Both)), (4, 1, 5));
    let ribbons = LaserSpec { engrave_ribbons: true, ..LaserSpec::default() };
    let l = laser_layers(&s, &ribbons, lb, None).unwrap();
    assert!(!l.engrave.is_empty());
}

/// An Ornament ring is engraved with the ribbon bodies and cut
/// with them; a plain Laser job without a Frame keeps it.
#[test]
fn an_ornament_ring_is_engraved_and_cut_with_the_ribbons() {
    use knotwork_geom::{Ornament, Ring, Role};
    let d = common::plait(2, 2);
    let style = Style { ornament: Some(Ornament::Ring(Ring::default())), ..Style::default() };
    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..Default::default() };
    let s = layout(&d.weave().unwrap(), &d, &style, Purpose::Laser, &opts).unwrap();
    let ring = s.items.iter().find(|i| i.role == Role::Ornament).expect("the ring");
    let r_out = 0.5 * ring.path.bounding_box().width();
    let plain = laser_scene(&d);
    let lb = shipped_profile("lightburn").unwrap();
    let spec = LaserSpec { engrave_ribbons: true, ..LaserSpec::default() };
    let with = laser_layers(&s, &spec, lb, None).unwrap();
    let without = laser_layers(&plain, &spec, lb, None).unwrap();
    // One more engrave polygon (the band; a hole inside it), reaching the ring's extent.
    assert_eq!(with.engrave.len(), without.engrave.len() + 1);
    assert!(with.engrave.iter().any(|p| (0.5 * p.bounding_box().width() - r_out).abs() < 0.1));
    // The Cut layer has the ring's two circles more than the plain job.
    assert_eq!(with.cut.len(), without.cut.len() + 2);
}

/// `--layers`: only the selected operation layers are written.
#[test]
fn layer_selection() {
    let s = laser_scene(&common::plait(3, 2));
    let only_cut = LaserSpec { layers: LayerSelection::parse("cut").unwrap(), ..coaster() };
    let ls = layers(&svg_of(&s, "lightburn", None, only_cut));
    assert_eq!(ls.iter().map(|l| l.0.as_str()).collect::<Vec<_>>(), ["layer-cut"]);
    assert_eq!(LayerSelection::parse("cut,score,engrave,registration"), Some(LayerSelection::ALL));
    assert_eq!(LayerSelection::parse("bogus"), None);
    assert_eq!(LayerSelection::parse(""), None);
}

fn square(x: f64, y: f64, w: f64) -> BezPath {
    Rect::new(x, y, x + w, y + w).to_path(0.1)
}

fn bbox(p: &BezPath) -> Rect {
    p.bounding_box()
}

/// Kerf dimensional tests: a 40 mm square window
/// in a 60 mm frame at kerf 0.20. Uncompensated (`Cam`) the drawing stays at
/// 40.000 and the beam (k/2 each side) would cut a 39.8 mm part / 40.2 mm
/// hole; `Baked` draws the part outline at 40.200 and the hole at 39.800 so
/// both come out at 40.0.
#[test]
fn kerf_baked_vs_cam_on_a_40mm_square() {
    // A lone 40 mm square is a part (depth 0): it grows.
    let part = Layered { cut: vec![square(10.0, 10.0, 40.0)], ..Layered::default() }.with_bounds();
    let baked = bake_kerf(&part, 0.2).unwrap();
    assert_eq!(baked.cut.len(), 1);
    let b = bbox(&baked.cut[0]);
    assert!((b.width() - 40.2).abs() < 2e-3 && (b.height() - 40.2).abs() < 2e-3, "{b:?}");
    // A 40 mm hole in a 60 mm frame (depth 1): it shrinks; the frame grows.
    let holed = Layered { cut: vec![square(0.0, 0.0, 60.0), square(10.0, 10.0, 40.0)], ..Layered::default() };
    let baked = bake_kerf(&holed.clone().with_bounds(), 0.2).unwrap();
    let mut sizes: Vec<f64> = baked.cut.iter().map(|p| bbox(p).width()).collect();
    sizes.sort_by(f64::total_cmp);
    assert!((sizes[0] - 39.8).abs() < 2e-3 && (sizes[1] - 60.2).abs() < 2e-3, "{sizes:?}");
    // Cam: geometry untouched (40.000).
    assert_eq!(bake_kerf(&holed, 0.0).unwrap(), holed);
    // Only Cut is baked.
    let with_score = Layered { score: vec![square(20.0, 20.0, 5.0)], ..holed.clone() };
    assert_eq!(bake_kerf(&with_score, 0.2).unwrap().score, with_score.score);
}

/// `bake_kerf` refuses when a hole narrower than the kerf would vanish.
#[test]
fn bake_kerf_refuses_a_vanishing_hole() {
    let slot = Rect::new(10.0, 10.0, 10.15, 30.0).to_path(0.1);
    let l = Layered { cut: vec![square(0.0, 0.0, 40.0), slot], ..Layered::default() }.with_bounds();
    match bake_kerf(&l, 0.2) {
        Err(Error::KerfTooLarge { kerf_mm, max_mm }) => {
            assert_eq!(kerf_mm, 0.2);
            assert!(max_mm < 0.15 && max_mm > 0.1, "{max_mm}");
        }
        other => panic!("{other:?}"),
    }
    assert!(bake_kerf(&l, 0.1).is_ok());
    assert!(matches!(bake_kerf(&l, -1.0), Err(Error::InvalidGeometry(_))));
    // Two parts 0.3 mm apart merge under a 0.4 mm kerf.
    let pair = Layered { cut: vec![square(0.0, 0.0, 10.0), square(10.3, 0.0, 10.0)], ..Layered::default() };
    match bake_kerf(&pair, 0.4) {
        Err(Error::KerfTooLarge { max_mm, .. }) => assert!((max_mm - 0.3).abs() < 0.01, "{max_mm}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(bake_kerf(&pair, 0.2).unwrap().cut.len(), 2);
}

/// On a real Scene, Baked grows the outer outlines by kerf/2 while Cam
/// leaves the outlines exactly as prepared.
#[test]
fn kerf_modes_on_a_knot() {
    let s = laser_scene(&common::plait(3, 3));
    let p = shipped_profile("generic_laser").unwrap();
    let cam = LaserSpec { kerf: Some(KerfMode::Cam), kerf_mm: Some(0.15), ..LaserSpec::default() };
    let baked = LaserSpec { kerf: Some(KerfMode::Baked), ..cam.clone() };
    let none = LaserSpec { kerf: Some(KerfMode::None), ..cam.clone() };
    let c = laser_layers(&s, &cam, p, None).unwrap();
    let b = laser_layers(&s, &baked, p, None).unwrap();
    let n = laser_layers(&s, &none, p, None).unwrap();
    assert_eq!(c.cut, n.cut, "Cam leaves geometry untouched");
    let cb = c.cut.iter().map(bbox).reduce(|a, b| a.union(b)).unwrap();
    let bb = b.cut.iter().map(bbox).reduce(|a, b| a.union(b)).unwrap();
    assert!((bb.width() - cb.width() - 0.15).abs() < 0.01, "{} vs {}", bb.width(), cb.width());
    assert_eq!(c.cut.len(), b.cut.len(), "no contour lost");
    // Material kerf is the default: ply_3 has 0.20.
    let ply = shipped_material("ply_3").unwrap();
    let m = laser_layers(&s, &LaserSpec { kerf: Some(KerfMode::Baked), ..LaserSpec::default() }, p, Some(ply)).unwrap();
    let mb = m.cut.iter().map(bbox).reduce(|a, b| a.union(b)).unwrap();
    assert!((mb.width() - cb.width() - 0.20).abs() < 0.01);
}

/// Cut order inner-first: holes before the material around them,
/// the enclosing frame last.
#[test]
fn cut_order_inner_first() {
    let frame = square(0.0, 0.0, 100.0);
    let big = square(10.0, 10.0, 30.0);
    let small = square(50.0, 50.0, 10.0);
    let inner = square(15.0, 15.0, 5.0);
    let ordered = order_cut(vec![frame.clone(), big.clone(), small.clone(), inner.clone()], CutOrder::InnerFirst);
    assert_eq!(ordered, [inner.clone(), small.clone(), big.clone(), frame.clone()]);
    let small_first = order_cut(vec![frame.clone(), big.clone(), small.clone(), inner.clone()], CutOrder::SmallFirst);
    assert_eq!(small_first, [inner, small, big, frame.clone()]);
    assert_eq!(order_cut(vec![frame.clone()], CutOrder::AsIs), [frame]);
}

/// A Laser through-cut stencil cuts the Frame last.
#[test]
fn laser_stencil_frame_is_cut_last() {
    let d = common::plait(3, 3);
    let knot = d.weave().unwrap();
    let opts = LayoutOptions { frame_margin_mm: Some(12.0), with_islands: true, ..LayoutOptions::default() };
    let s = layout(&knot, &d, &Style::default(), Purpose::Laser, &opts).unwrap();
    let spec = LaserSpec { stencil: true, ..LaserSpec::default() };
    let l = laser_layers(&s, &spec, shipped_profile("lightburn").unwrap(), None).unwrap();
    let last = bbox(l.cut.last().unwrap());
    let f = s.frame.unwrap();
    assert!((last.width() - f.width()).abs() < 1e-6 && (last.height() - f.height()).abs() < 1e-6);
}

/// Bed fit: Fits, FitsRotated, Exceeds — kerf and marks included.
#[test]
fn bed_fit_cases() {
    let bed = shipped_bed("glowforge_perf").unwrap(); // 279 × 495
    let l = |w: f64, h: f64| {
        Layered { cut: vec![Rect::new(0.0, 0.0, w, h).to_path(0.1)], ..Layered::default() }.with_bounds()
    };
    assert_eq!(layered_bed_fit(&l(200.0, 400.0), bed, 0.2), BedFit::Fits);
    assert_eq!(layered_bed_fit(&l(400.0, 200.0), bed, 0.2), BedFit::FitsRotated);
    assert!(matches!(layered_bed_fit(&l(300.0, 500.0), bed, 0.0), BedFit::Exceeds { .. }));
    // The kerf tips an exact fit over.
    assert_eq!(layered_bed_fit(&l(279.0, 495.0), bed, 0.0), BedFit::Fits);
    assert!(matches!(layered_bed_fit(&l(279.0, 495.0), bed, 0.2), BedFit::Exceeds { .. }));
    // Registration marks count.
    let mut marked = l(279.0, 400.0);
    marked.registration.push(Rect::new(280.0, 10.0, 284.0, 14.0).to_path(0.1));
    let marked = marked.with_bounds();
    assert!(matches!(layered_bed_fit(&marked, bed, 0.0), BedFit::Exceeds { .. } | BedFit::FitsRotated));
    // C05 on an export that is too big for the Glowforge: rotate.
    let style = Style { cell: knotwork_geom::Quantity::mm(50.0), ..Style::default() };
    let d = common::plait(8, 4);
    let knot = d.weave().unwrap();
    let s = layout(&knot, &d, &style, Purpose::Laser, &LayoutOptions::default()).unwrap();
    let r = export(
        &s,
        Purpose::Laser,
        shipped_profile("glowforge").unwrap(),
        None,
        &settings(Format::Svg, LaserSpec::default()),
    );
    let Err(Error::Blocked(r)) = r else { panic!("expected C05") };
    let c05 = r.with_code(CheckCode::C05).next().unwrap();
    assert_eq!(c05.fixes[0].id, "rotate_to_fit");
}

/// DXF entity types for Laser Profiles; T1 (no output) is not written.
#[test]
fn laser_dxf_entities_and_layers() {
    let s = laser_scene(&common::breaks_5x7());
    let p = shipped_profile("lightburn").unwrap();
    let art = export(&s, Purpose::Laser, p, None, &settings(Format::Dxf, coaster())).unwrap();
    let text = String::from_utf8(art.bytes).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let pairs: Vec<(i32, &str)> = lines.chunks(2).map(|c| (c[0].trim().parse().unwrap(), c[1])).collect();
    let start = pairs.iter().position(|p| *p == (2, "ENTITIES")).unwrap();
    let kinds: Vec<&str> = pairs[start..].iter().filter(|(c, _)| *c == 0).map(|(_, v)| *v).collect();
    assert!(kinds.iter().all(|k| ["LINE", "ARC", "LWPOLYLINE", "ENDSEC", "EOF"].contains(k)), "{kinds:?}");
    let layers: std::collections::BTreeSet<&str> =
        pairs[start..].iter().filter(|(c, _)| *c == 8).map(|(_, v)| *v).collect();
    assert_eq!(layers.into_iter().collect::<Vec<_>>(), ["CUT", "ENGRAVE", "SCORE"]);
    assert!(text.contains("AC1015") && !text.contains("\nREG\n"));
    // Baked kerf reaches the DXF too (generic_laser bakes; closed polylines).
    let g = shipped_profile("generic_laser").unwrap();
    let k = LaserSpec { kerf_mm: Some(0.2), ..LaserSpec::default() };
    let art = export(&s, Purpose::Laser, g, None, &settings(Format::Dxf, k)).unwrap();
    assert!(String::from_utf8(art.bytes).unwrap().contains("\n 70\n1\n"), "closed LWPOLYLINE flag");
    assert!(art.notes.iter().any(|n| n == "fab-note-kerf-baked"), "{:?}", art.notes);
}

/// Same inputs, same bytes.
#[test]
fn laser_export_is_deterministic() {
    let s = laser_scene(&common::breaks_5x7());
    for (profile, fmt) in [("lightburn", Format::Svg), ("glowforge", Format::Svg), ("lightburn", Format::Dxf)] {
        let p = shipped_profile(profile).unwrap();
        let a = export(&s, Purpose::Laser, p, None, &settings(fmt, coaster())).unwrap();
        let b = export(&s, Purpose::Laser, p, None, &settings(fmt, coaster())).unwrap();
        assert_eq!(a.bytes, b.bytes, "{profile}");
    }
}
