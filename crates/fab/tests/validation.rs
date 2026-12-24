//! S3: the Validation engine over hand-made inputs.
//!
//! `Scene.bridges` / `Scene.islands` are filled by `knotwork-geom`; these
//! tests set them by hand so the stencil checks are exercised now.

use knotwork_core::{Design, GridSource};
use knotwork_fab::{
    BedFit, CheckCode, CncSpec, ExportSettings, FixAction, LaserSpec, Location, Material, Profile, Severity,
    StencilSpec, TracingTool, ValidationReport, bed_fit, check_svg, export, shipped_bed, shipped_material,
    shipped_profile, validate, vbit_depth,
};
use knotwork_geom::kurbo::{BezPath, Point, Rect, Shape};
use knotwork_geom::{
    BridgeMetric, GeometryMode, IslandGraph, LayoutOptions, MaterialPiece, Provenance, Purpose, Role, Scene, SceneItem,
    Style, layout,
};

fn scene_with(d: &Design, purpose: Purpose, style: &Style, margin: Option<f64>) -> Scene {
    let knot = d.weave().unwrap();
    let opts = LayoutOptions { frame_margin_mm: margin, with_islands: true, ..LayoutOptions::default() };
    layout(&knot, d, style, purpose, &opts).unwrap()
}

fn stencil_scene(cols: u32, rows: u32) -> Scene {
    scene_with(&Design::grid(GridSource::new(cols, rows)), Purpose::CutStencil, &Style::default(), Some(15.0))
}

fn piece(component: usize, area: f64, at: (f64, f64), touches_frame: bool) -> MaterialPiece {
    let centroid = Point::new(at.0, at.1);
    MaterialPiece {
        polygon_idx: 0,
        area_mm2: area,
        centroid,
        touches_frame,
        nearest_material: Point::new(at.0 + 1.0, at.1),
        borders_frame: touches_frame,
        component,
    }
}

fn bridge(crossing: u32, w: f64, len: f64) -> BridgeMetric {
    BridgeMetric { crossing, min_width_mm: w, length_mm: len, polygon_idx: 0 }
}

fn profile(id: &str) -> &'static Profile {
    shipped_profile(id).unwrap()
}

fn material(id: &str) -> &'static Material {
    shipped_material(id).unwrap()
}

fn check(scene: &Scene, purpose: Purpose, p: &str, m: Option<&str>, s: &ExportSettings) -> ValidationReport {
    validate(scene, purpose, profile(p), m.map(material), s)
}

fn codes(r: &ValidationReport, sev: Severity) -> Vec<(CheckCode, String)> {
    r.issues.iter().filter(|i| i.severity == sev).map(|i| (i.code, i.message_id.to_string())).collect()
}

fn has(r: &ValidationReport, id: &str) -> bool {
    r.issues
        .iter()
        .any(|i| i.message_id == id || i.params.get("note").is_some_and(|n| *n == knotwork_fab::Param::Text(id.into())))
}

#[test]
fn stencil_without_geom_analysis_warns() {
    // Frame but no stencil analysis (`with_islands: false`): raw RibbonBody pieces, joined here.
    let d = Design::grid(GridSource::new(4, 4));
    let knot = d.weave().unwrap();
    let opts = LayoutOptions { frame_margin_mm: Some(15.0), ..LayoutOptions::default() };
    let s = layout(&knot, &d, &Style::default(), Purpose::CutStencil, &opts).unwrap();
    assert!(s.islands.is_none() && s.bridges.is_empty());
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    assert!(has(&r, "fab-c01-not-computed"), "{r:#?}");
    assert!(has(&r, "fab-c02-not-measured"));
    // The joined contours are closed, have no duplicates and fit the mat.
    assert_eq!(r.summary.open_paths, 0);
    assert_eq!(r.summary.duplicate_segments, 0);
    assert!(r.summary.bed_fit);
    assert!(r.ok(), "{:#?}", codes(&r, Severity::Error));
    // Path count: one contour per window plus the Frame, fewer than the raw pieces.
    let pieces = s.items.iter().filter(|i| i.role == Role::RibbonBody).count() as u32;
    assert!(r.summary.paths > 1 && r.summary.paths < pieces + 1, "{} vs {pieces}", r.summary.paths);
    assert_eq!(r.size_mm, [round3(s.frame.unwrap().width()), round3(s.frame.unwrap().height())]);
    // S12: plotter film → weed negatives.
    assert!(r.notes.iter().any(|n| n == "fab-note-weed-negatives"));
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

#[test]
fn c01_islands_are_errors_with_locations() {
    let mut s = stencil_scene(2, 2);
    s.islands = Some(IslandGraph {
        nodes: vec![
            piece(0, 2000.0, (0.0, 0.0), true),
            piece(1, 12.5, (10.0, 10.0), false),
            piece(2, 3.0, (5.0, 15.0), false),
            piece(1, 7.5, (20.0, 10.0), false),
        ],
        edges: vec![],
    });
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let islands: Vec<_> = r.with_code(CheckCode::C01).collect();
    assert_eq!(islands.len(), 2);
    assert!(islands.iter().all(|i| i.severity == Severity::Error));
    // Nodes 1 and 3 are one physical piece (same component): one Island, area-weighted centroid.
    assert_eq!(islands[0].location, Location::Island { id: 1, at: [13.75, 10.0] });
    // Fix order for an Island: add bridge, then merge (never thin).
    let ids: Vec<&str> = islands[0].fixes.iter().map(|f| f.id.as_ref()).collect();
    assert_eq!(ids, ["add_bridge", "merge_island"]);
    match &islands[0].fixes[0].action {
        FixAction::AddBridge { island, width_mm, at } => assert_eq!((*island, *width_mm, *at), (1, 1.5, [11.0, 10.0])),
        a => panic!("{a:?}"),
    }
    assert_eq!((r.summary.pieces, r.summary.islands), (3, 2));
    let island_ids: Vec<u32> = islands
        .iter()
        .map(|i| match i.location {
            Location::Island { id, .. } => id,
            _ => 99,
        })
        .collect();
    assert_eq!(island_ids, [1, 2]);
    assert!(!r.ok());
    // Laser: islands only matter for a through-cut stencil.
    let mut l = scene_with(&Design::grid(GridSource::new(2, 2)), Purpose::Laser, &Style::default(), Some(15.0));
    l.islands = s.islands.clone();
    let plain = check(&l, Purpose::Laser, "lightburn", Some("ply_3"), &ExportSettings::default());
    assert_eq!(plain.with_code(CheckCode::C01).count(), 0);
    // …but C04 warns about small free parts (6 mm).
    assert_eq!(plain.with_code(CheckCode::C04).count(), 2, "{:#?}", plain.issues);
    let stencil = ExportSettings {
        laser: Some(LaserSpec { stencil: true, ..LaserSpec::default() }),
        ..ExportSettings::default()
    };
    let r = check(&l, Purpose::Laser, "lightburn", Some("ply_3"), &stencil);
    assert_eq!(r.with_code(CheckCode::C01).count(), 2);
    assert!(r.notes.iter().any(|n| n == "fab-note-tabs"), "LightBurn tabs are not bridges");
}

#[test]
fn c02_fix_order_enlarge_dont_thin() {
    let mut s = stencil_scene(4, 4);
    assert_eq!(s.crossings.len(), 24);
    s.islands = Some(IslandGraph { nodes: vec![piece(0, 5000.0, (0.0, 0.0), true)], edges: vec![] });
    // 48 bridge metrics, two per crossing; a few narrow ones.
    s.bridges = (0..24u32).flat_map(|c| [bridge(c, 1.6, 4.0), bridge(c, if c < 3 { 1.2 } else { 1.8 }, 4.0)]).collect();
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let c02: Vec<_> = r.with_code(CheckCode::C02).collect();
    assert_eq!(c02.len(), 3);
    let i = c02[0];
    assert_eq!(i.severity, Severity::Error);
    assert!(matches!(i.location, Location::Bridge { crossing: 0, .. }));
    assert_eq!(i.measured.as_ref().unwrap().value, 1.2);
    assert_eq!(i.limit.as_ref().unwrap().value, 1.5, "max(min_bridge 1.5, 0.25 × 3 mm)");
    // Scale first, then widen the Gap; never thin.
    let ids: Vec<&str> = i.fixes.iter().map(|f| f.id.as_ref()).collect();
    assert_eq!(ids, ["scale_to_legal", "widen_gap"]);
    match &i.fixes[0].action {
        FixAction::ScaleToLegal { s: k, new_size_mm } => {
            assert_eq!(*k, 1.25);
            assert!((new_size_mm[0] - r.size_mm[0] * 1.25).abs() < 0.01);
        }
        a => panic!("{a:?}"),
    }
    match &i.fixes[1].action {
        FixAction::WidenGap { crossing, to_mm } => {
            assert_eq!(*crossing, 0);
            assert!(*to_mm > s.gap_mm, "widen, never shrink");
        }
        a => panic!("{a:?}"),
    }
    // S09 note and summary.
    assert_eq!(r.summary.scale_to_legal, Some(1.25));
    assert_eq!(r.summary.min_bridge_mm, Some(1.2));
    assert_eq!(r.with_code(CheckCode::S09).count(), 1);
    // pet_360 (min bridge 1.0): the same Scene passes C02 (preset change re-validates).
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_360"), &ExportSettings::default());
    assert_eq!(r.with_code(CheckCode::C02).count(), 0);
    // When more than a quarter fail, widen everywhere.
    s.bridges.iter_mut().take(30).for_each(|b| b.min_width_mm = 1.0);
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let i = r.with_code(CheckCode::C02).next().unwrap();
    assert_eq!(i.fixes[1].id, "widen_gap_all");
    // No fix anywhere ever thins a ribbon or shrinks the Gap.
    for i in &r.issues {
        for f in &i.fixes {
            match f.action {
                FixAction::WidenGap { to_mm, .. } | FixAction::WidenGapAll { to_mm } => assert!(to_mm >= s.gap_mm),
                FixAction::ScaleToLegal { s, .. } => assert!(s >= 1.0),
                _ => {}
            }
        }
    }
}

#[test]
fn s03_bridge_length_off_by_default() {
    let mut s = stencil_scene(2, 2);
    s.bridges = vec![bridge(0, 2.0, 50.0)];
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    assert_eq!(r.with_code(CheckCode::S03).count(), 0);
    let on = ExportSettings {
        stencil: Some(StencilSpec { max_bridge_length_mm: Some(40.0), ..StencilSpec::default() }),
        ..ExportSettings::default()
    };
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &on);
    let i = r.with_code(CheckCode::S03).next().unwrap();
    assert_eq!(i.severity, Severity::Warning);
}

#[test]
fn c03_min_feature_and_scale() {
    // 3 mm cells → 0.9 mm ribbons, minus 2 × 0.30 pencil inset = 0.3 mm windows.
    let style = Style { cell: knotwork_geom::Quantity::mm(3.0), ..Style::default() };
    let s = scene_with(&Design::grid(GridSource::new(3, 3)), Purpose::CutStencil, &style, Some(15.0));
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let i = r.with_code(CheckCode::C03).next().expect("C03");
    assert_eq!(i.severity, Severity::Error);
    assert!((i.measured.as_ref().unwrap().value - 0.3).abs() < 1e-6, "{i:?}");
    assert_eq!(i.fixes[0].id, "scale_to_legal");
    assert!(r.summary.scale_to_legal.unwrap() >= 3.3);
    // C12: 0.30 mm is ≥ half of the 0.9 mm ribbon? No (0.45) — but a 0.5 mm offset is.
    let big = ExportSettings {
        stencil: Some(StencilSpec { pencil_offset_mm: Some(0.5), ..StencilSpec::default() }),
        ..ExportSettings::default()
    };
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &big);
    let i = r.with_code(CheckCode::C12).next().expect("C12");
    assert_eq!(i.severity, Severity::Error);
    match i.fixes[0].action {
        FixAction::SetPencilOffset { mm } => assert!(mm < 0.5 * s.gap_mm.min(s.width_mm)),
        ref a => panic!("{a:?}"),
    }
}

#[test]
fn c12_paint_warning() {
    let s = stencil_scene(2, 2);
    let paint = ExportSettings {
        stencil: Some(StencilSpec { tool: TracingTool::Paint, pencil_offset_mm: Some(0.2), ..StencilSpec::default() }),
        ..ExportSettings::default()
    };
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &paint);
    assert_eq!(codes(&r, Severity::Warning).iter().filter(|(c, _)| *c == CheckCode::C12).count(), 1);
    let none = ExportSettings {
        stencil: Some(StencilSpec { tool: TracingTool::Paint, ..StencilSpec::default() }),
        ..ExportSettings::default()
    };
    assert_eq!(
        check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &none).with_code(CheckCode::C12).count(),
        0
    );
}

#[test]
fn s06_cutter_gates() {
    let s = stencil_scene(2, 2);
    let d = ExportSettings::default();
    // Plywood with Cricut → laser only.
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("ply_3"), &d);
    assert!(has(&r, "fab-s06-laser-only"), "{:#?}", r.issues);
    let i = r.issues.iter().find(|i| i.message_id == "fab-s06-laser-only").unwrap();
    assert!(
        i.fixes.iter().any(|f| matches!(&f.action, FixAction::SwitchProfile { profile } if profile == "lightburn"))
    );
    // ply_3 is also thicker than the Fine-Point Blade's 0.4 mm.
    assert!(has(&r, "fab-s06-thickness"));
    // Vinyl on any laser → never.
    let l = scene_with(&Design::grid(GridSource::new(2, 2)), Purpose::Laser, &Style::default(), None);
    let r = check(&l, Purpose::Laser, "lightburn", Some("vinyl_adhesive"), &d);
    assert!(has(&r, "fab-s06-never-laser"));
    // PET on a laser → note "cut one sheet at a time" (S12), no error.
    let r = check(&l, Purpose::Laser, "glowforge", Some("pet_190"), &d);
    assert!(r.notes.iter().any(|n| n == "fab-note-one-sheet"));
    assert_eq!(r.with_code(CheckCode::S06).count(), 0);
    // Knife Blade with 3.2 mm LLDPE → thickness; laser-only too.
    let r = check(&s, Purpose::CutStencil, "cricut_knife", Some("lldpe_3200"), &d);
    let i = r.issues.iter().find(|i| i.message_id == "fab-s06-thickness").unwrap();
    assert_eq!((i.measured.as_ref().unwrap().value, i.limit.as_ref().unwrap().value), (3.2, 2.4));
    assert!(r.notes.iter().any(|n| n == "fab-note-knife-tape"), "F22");
    // Silhouette: 1 mm blade exposure vs 1.6 mm LLDPE.
    let r = check(&s, Purpose::CutStencil, "silhouette_svg", Some("lldpe_1600"), &d);
    assert!(has(&r, "fab-s06-blade-exposure"));
    // Hidden pp_sheet warns.
    let r = check(&s, Purpose::CutStencil, "silhouette_svg", Some("pp_sheet"), &d);
    assert!(has(&r, "fab-s06-untested-material"));
}

#[test]
fn s05_knife_waste_pieces() {
    let s = stencil_scene(2, 2);
    let r = check(&s, Purpose::CutStencil, "cricut_knife", Some("card_diode"), &ExportSettings::default());
    let i = r.with_code(CheckCode::S05).next().expect("small windows on a 20 mm knot");
    assert_eq!(i.severity, Severity::Warning);
    assert_eq!(i.limit.as_ref().unwrap().value, 19.0);
    assert!(matches!(i.location, Location::Path { .. }));
}

#[test]
fn s07_frame() {
    let mut s = stencil_scene(2, 2);
    s.frame = None;
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    assert!(has(&r, "fab-s07-no-frame"));
    let mut s = stencil_scene(2, 2);
    s.frame = Some(s.bounds.inflate(5.0, 5.0));
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let i = r.issues.iter().find(|i| i.message_id == "fab-s07-margin").unwrap();
    assert!((i.measured.as_ref().unwrap().value - 5.0).abs() < 1e-6);
    assert!(matches!(i.fixes[0].action, FixAction::SetFrameMargin { mm } if mm == 15.0));
}

#[test]
fn c05_bed_fit() {
    let glow = shipped_bed("glowforge_perf").unwrap();
    assert_eq!(bed_fit(200.0, 400.0, glow), BedFit::Fits);
    assert_eq!(bed_fit(400.0, 200.0, glow), BedFit::FitsRotated);
    assert!(matches!(bed_fit(600.0, 200.0, glow), BedFit::Exceeds { .. }));
    // A 400 × 200 mm laser job on the Glowforge: rotate.
    let style = Style { cell: knotwork_geom::Quantity::mm(50.0), ..Style::default() };
    let s = scene_with(&Design::grid(GridSource::new(8, 4)), Purpose::Laser, &style, None);
    let r = check(&s, Purpose::Laser, "glowforge", Some("ply_3"), &ExportSettings::default());
    let i = r.with_code(CheckCode::C05).next().expect("C05");
    assert_eq!(i.severity, Severity::Error);
    assert_eq!(i.fixes[0].id, "rotate_to_fit");
    assert!(!r.summary.bed_fit);
    // Kerf counts when baked.
    // A stencil larger than the 12 × 12 mat suggests the 12 × 24 Profile.
    let style = Style { cell: knotwork_geom::Quantity::mm(40.0), ..Style::default() };
    let s = scene_with(&Design::grid(GridSource::new(8, 3)), Purpose::CutStencil, &style, Some(15.0));
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let i = r.with_code(CheckCode::C05).next().expect("C05");
    assert!(
        i.fixes.iter().any(|f| matches!(&f.action, FixAction::SwitchProfile { profile } if profile == "cricut_12x24")),
        "{i:#?}"
    );
    // CNC job size is a Warning.
    let style = Style { cell: knotwork_geom::Quantity::mm(100.0), ..Style::default() };
    let s = scene_with(&Design::grid(GridSource::new(7, 2)), Purpose::Cnc, &style, None);
    let r = check(&s, Purpose::Cnc, "vcarve", None, &ExportSettings::default());
    assert_eq!(r.with_code(CheckCode::C05).next().unwrap().severity, Severity::Warning);
}

/// A True-mode Scene made of the given closed or open `RibbonBody` paths.
fn custom_scene(purpose: Purpose, bodies: Vec<(BezPath, u32, u32)>) -> Scene {
    let mut s = scene_with(&Design::grid(GridSource::new(1, 1)), purpose, &Style::default(), None);
    s.items = bodies
        .into_iter()
        .map(|(path, strand, piece)| SceneItem {
            path,
            role: Role::RibbonBody,
            layer: knotwork_geom::Layer::Strands,
            prov: Provenance { strand: Some(strand), crossing: None, pass: None, piece },
            z: 0,
        })
        .collect();
    s.bounds = Rect::new(0.0, 0.0, 100.0, 100.0);
    s
}

fn square(x: f64, y: f64, w: f64) -> BezPath {
    Rect::new(x, y, x + w, y + w).to_path(0.1)
}

#[test]
fn c06_c07_open_and_duplicate() {
    let mut open = BezPath::new();
    open.move_to((0.0, 0.0));
    open.line_to((10.0, 0.0));
    open.line_to((10.0, 10.0));
    let s = custom_scene(
        Purpose::Laser,
        vec![(square(0.0, 0.0, 10.0), 0, 0), (square(0.0, 0.0, 10.0), 1, 0), (open, 2, 0)],
    );
    let r = check(&s, Purpose::Laser, "lightburn", Some("ply_3"), &ExportSettings::default());
    let c06 = r.with_code(CheckCode::C06).next().expect("C06");
    assert_eq!(c06.measured.as_ref().unwrap().value, 1.0);
    assert!(matches!(c06.fixes[0].action, FixAction::AutoClose { .. }));
    // The second square duplicates all four sides of the first.
    assert_eq!(r.with_code(CheckCode::C07).count(), 4);
    assert_eq!(r.summary.duplicate_segments, 4);
    // Two pieces of the same Strand sharing an edge are a join, not a duplicate:
    // they become one contour.
    let s = custom_scene(Purpose::Laser, vec![(square(0.0, 0.0, 10.0), 0, 0), (square(10.0, 0.0, 10.0), 0, 1)]);
    let r = check(&s, Purpose::Laser, "lightburn", Some("ply_3"), &ExportSettings::default());
    assert_eq!(r.with_code(CheckCode::C07).count(), 0);
    assert_eq!((r.summary.paths, r.summary.open_paths), (1, 0));
    let layered = knotwork_fab::layered(&s, Purpose::Laser, &ExportSettings::default()).unwrap();
    assert_eq!(layered.cut.len(), 1);
    let b = layered.cut[0].bounding_box();
    assert_eq!((b.width(), b.height()), (20.0, 10.0));
}

#[test]
fn c09_path_budget() {
    // 5,001 separate 1 mm squares on a Cricut.
    let bodies = (0..5001u32).map(|i| (square(f64::from(i % 71) * 2.0, f64::from(i / 71) * 2.0, 1.0), i, 0)).collect();
    let s = custom_scene(Purpose::CutStencil, bodies);
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", None, &ExportSettings::default());
    let i = r.with_code(CheckCode::C09).next().expect("C09");
    assert_eq!(i.measured.as_ref().unwrap().value, 5001.0);
    assert_eq!(i.limit.as_ref().unwrap().value, 5000.0);
    assert!(i.fixes.iter().any(|f| matches!(f.action, FixAction::SimplifyPaths { tol_mm } if tol_mm == 0.05)));
    // Ponoko counts nodes (3,000).
    let bodies = (0..800u32).map(|i| (square(f64::from(i % 30) * 2.0, f64::from(i / 30) * 2.0, 1.0), i, 0)).collect();
    let s = custom_scene(Purpose::Laser, bodies);
    let r = check(&s, Purpose::Laser, "ponoko", None, &ExportSettings::default());
    assert!(r.issues.iter().any(|i| i.message_id == "fab-c09-nodes"), "{:?}", r.summary);
}

#[test]
fn c08_c10_c11() {
    // A Painted Scene on a plotter: stroked centrelines are not outlines.
    let d = Design::grid(GridSource::new(2, 2));
    let mut painted = stencil_scene(2, 2);
    painted.mode = GeometryMode::Painted;
    painted.items.retain(|i| i.role != Role::RibbonBody);
    let r = check(&painted, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    assert!(has(&r, "fab-c08-stroke-as-geometry"), "{:#?}", r.issues);
    // Post-emit scan.
    let svg = r#"<svg width="10mm"><clipPath id="a"/><text>x</text><g transform="scale(2)"/></svg>"#;
    let found: Vec<String> =
        check_svg(svg, profile("cricut_12x12")).iter().map(|i| format!("{:?}", i.params["construct"])).collect();
    assert_eq!(found.len(), 3, "{found:?}");
    // C10: an empty Scene; a DXF Profile asked for SVG.
    let mut empty = stencil_scene(1, 1);
    empty.items.clear();
    empty.bounds = Rect::ZERO;
    let r = check(&empty, Purpose::Laser, "lightburn", None, &ExportSettings::default());
    assert!(has(&r, "fab-c10-empty"));
    let svg_on_dxf = ExportSettings { format: Some(knotwork_fab::Format::Svg), ..ExportSettings::default() };
    let s = stencil_scene(2, 2);
    let r = check(&s, Purpose::CutStencil, "silhouette_dxf", None, &svg_on_dxf);
    assert!(has(&r, "fab-c10-format-not-accepted"));
    let mut bad = profile("silhouette_dxf").clone();
    bad.units = knotwork_fab::UnitDecl::PdfPt;
    assert!(has(&validate(&s, Purpose::CutStencil, &bad, None, &ExportSettings::default()), "fab-c10-unit-decl"));
    // An alternative format is written with its own declaration.
    let dxf_on_lb = ExportSettings { format: Some(knotwork_fab::Format::Dxf), ..ExportSettings::default() };
    let l = scene_with(&Design::grid(GridSource::new(2, 2)), Purpose::Laser, &Style::default(), None);
    assert_eq!(check(&l, Purpose::Laser, "lightburn", None, &dxf_on_lb).with_code(CheckCode::C10).count(), 0);
    // C11: a Profile without a Score layer on a Laser that scores.
    let mut p = profile("lightburn").clone();
    p.layers = p.layers.iter().filter(|l| l.layer != knotwork_geom::Layer::Score).cloned().collect::<Vec<_>>().into();
    let l = scene_with(&d, Purpose::Laser, &Style::default(), None);
    let r = validate(&l, Purpose::Laser, &p, None, &ExportSettings::default());
    assert!(has(&r, "fab-c11-layer-missing"), "{:#?}", r.issues);
}

#[test]
fn n01_vbit_depth() {
    assert!((vbit_depth(2.0, 90.0) - 1.0).abs() < 1e-9);
    assert!((vbit_depth(2.0, 60.0) / 2.0 - 0.8660).abs() < 1e-4);
    assert!((vbit_depth(2.0, 30.0) / 2.0 - 1.8660).abs() < 1e-4);
    let s = scene_with(&Design::grid(GridSource::new(3, 3)), Purpose::Cnc, &Style::default(), None);
    let depth = vbit_depth(s.width_mm, 90.0);
    let at = |stock: f64| {
        let st = ExportSettings {
            cnc: Some(CncSpec { bit_deg: 90.0, stock_mm: Some(stock), ..CncSpec::default() }),
            ..ExportSettings::default()
        };
        let r = check(&s, Purpose::Cnc, "carbide_create", None, &st);
        assert!(has(&r, "fab-n01-depth"), "the report prints d");
        has(&r, "fab-n01-depth-stock")
    };
    assert!(at(depth + 0.99));
    assert!(!at(depth + 1.01));
}

#[test]
fn s12_notes_and_validity() {
    let l = scene_with(&Design::grid(GridSource::new(2, 2)), Purpose::Laser, &Style::default(), None);
    let st = ExportSettings {
        laser: Some(LaserSpec { kerf_mm: Some(0.15), ..LaserSpec::default() }),
        ..ExportSettings::default()
    };
    let r = check(&l, Purpose::Laser, "lightburn", Some("ply_3"), &st);
    let kerf =
        r.issues.iter().find(|i| i.params.get("note") == Some(&knotwork_fab::Param::Text("fab-note-kerf-cam".into())));
    assert!(kerf.is_some(), "F24: set kerf 0.15 in LightBurn");
    let s = stencil_scene(2, 2);
    let r = check(&s, Purpose::CutStencil, "silhouette_dxf", Some("pet_190"), &ExportSettings::default());
    assert!(r.notes.iter().any(|n| n == "fab-note-dxf-size"));
    // Open knot → validity note.
    let mut g = GridSource::new(3, 2);
    g.border = knotwork_core::Border::Open { sides: knotwork_core::SideSet::ALL };
    let open = scene_with(&Design::grid(g), Purpose::CutStencil, &Style::default(), Some(15.0));
    let r = check(&open, Purpose::CutStencil, "generic_svg", None, &ExportSettings::default());
    assert!(has(&r, "fab-s12-validity"), "{}", open.summary.validity);
}

#[test]
fn print_keeps_its_page_checks() {
    let d = Design::grid(GridSource::new(30, 22));
    let s = scene_with(&d, Purpose::Print, &Style::default(), None);
    let r = check(&s, Purpose::Print, "print", None, &ExportSettings::default());
    let old = knotwork_fab::validate_print(&s, &Style::default(), &knotwork_fab::PrintSpec::default());
    assert_eq!(r.with_code(CheckCode::C05).collect::<Vec<_>>(), old.with_code(CheckCode::C05).collect::<Vec<_>>());
    assert_eq!(r.profile, "print");
}

#[test]
fn export_gate() {
    let mut s = stencil_scene(2, 2);
    s.islands = Some(IslandGraph { nodes: vec![piece(0, 10.0, (5.0, 5.0), false)], edges: vec![] });
    let p = profile("silhouette_dxf");
    let m = Some(material("pet_190"));
    // Blocked without force; the report inside equals validate()'s.
    let blocked = export(&s, Purpose::CutStencil, p, m, &ExportSettings::default()).unwrap_err();
    let report = validate(&s, Purpose::CutStencil, p, m, &ExportSettings::default());
    match blocked {
        knotwork_fab::Error::Blocked(r) => assert_eq!(*r, report),
        e => panic!("{e:?}"),
    }
    // Forced: written, errors still listed, note added.
    let forced = ExportSettings { force: true, ..ExportSettings::default() };
    let art = export(&s, Purpose::CutStencil, p, m, &forced).unwrap();
    assert_eq!(art.format, knotwork_fab::Format::Dxf);
    assert!(art.report.has_errors());
    assert!(art.notes.iter().any(|n| n == "fab-note-forced"));
    assert!(String::from_utf8(art.bytes).unwrap().contains("AC1012"));
    // Clean: no forced note.
    let clean = stencil_scene(2, 2);
    let art = export(&clean, Purpose::CutStencil, p, m, &ExportSettings::default()).unwrap();
    assert!(!art.notes.iter().any(|n| n == "fab-note-forced"));
    assert!(art.notes.iter().any(|n| n == "fab-note-dxf-size"));
    // Preconditions.
    let painted = scene_with(&Design::grid(GridSource::new(2, 2)), Purpose::Print, &Style::default(), None);
    assert!(matches!(
        export(&painted, Purpose::CutStencil, p, m, &forced),
        Err(knotwork_fab::Error::WrongGeometryMode { .. })
    ));
    assert!(matches!(
        export(&clean, Purpose::Laser, p, m, &forced),
        Err(knotwork_fab::Error::UnsupportedPurpose { .. })
    ));
    // The Cricut Cut stencil is written (SVG, one even-odd compound path).
    let art = export(&clean, Purpose::CutStencil, profile("cricut_12x12"), m, &forced).unwrap();
    assert_eq!(art.format, knotwork_fab::Format::Svg);
    assert!(String::from_utf8(art.bytes).unwrap().contains("fill-rule=\"evenodd\""));
}

#[cfg(feature = "serde")]
#[test]
fn report_json_round_trip() {
    let mut s = stencil_scene(4, 4);
    s.islands = Some(IslandGraph { nodes: vec![piece(0, 10.0, (5.0, 5.0), false)], edges: vec![] });
    s.bridges = vec![bridge(0, 1.0, 3.0)];
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(v["purpose"], "cut_stencil");
    assert_eq!(v["material"], "pet_190");
    let c01 = v["issues"].as_array().unwrap().iter().find(|i| i["code"] == "C01").unwrap();
    assert_eq!(c01["location"]["kind"], "island");
    assert_eq!(c01["fixes"][0]["action"]["action"], "add_bridge");
    assert_eq!(v["summary"]["islands"], 1);
    let back: ValidationReport = serde_json::from_value(v).unwrap();
    assert_eq!(back, r);
}

mod property {
    use super::*;
    use knotwork_core::{Break, Pivot};
    use knotwork_fab::{shipped_materials, shipped_profiles};
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig { cases: 8, .. ProptestConfig::default() })]
        /// Any Scene, any Purpose/Profile/Material yields a report; export
        /// returns Ok or a typed Err.
        #[test]
        fn validation_never_panics(cols in 1u32..5, rows in 1u32..4, seed in any::<u64>(), cell in 1.0f64..60.0,
                                   margin in prop::option::of(0.0f64..30.0), force in any::<bool>()) {
            let mut d = Design::grid(GridSource::new(cols, rows));
            let mut k = seed;
            for y in 1..2 * rows as i32 {
                for x in 1..2 * cols as i32 {
                    if (x + y) % 2 == 1 {
                        k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                        let b = match k >> 62 { 0 => Break::Horizontal, 1 => Break::Vertical, _ => Break::None };
                        let _ = d.set_break(Pivot::new(x, y), b);
                    }
                }
            }
            let style = Style { cell: knotwork_geom::Quantity::mm(cell), ..Style::default() };
            let Ok(knot) = d.weave() else { return Ok(()) };
            for p in shipped_profiles() {
                for &purpose in p.purposes.iter() {
                    let opts = LayoutOptions { frame_margin_mm: margin, with_islands: true, ..LayoutOptions::default() };
                    let Ok(mut scene) = layout(&knot, &d, &style, purpose, &opts) else { continue };
                    if seed % 3 == 0 {
                        scene.bridges = vec![bridge(0, f64::NAN, -1.0), bridge(9999, 0.0, f64::INFINITY)];
                        scene.islands = Some(IslandGraph { nodes: vec![piece(7, f64::NAN, (f64::NAN, 0.0), false)], edges: vec![] });
                    }
                    for (i, m) in shipped_materials().iter().step_by(3).map(Some).chain([None]).enumerate() {
                        let s = ExportSettings { force, ..ExportSettings::default() };
                        let r = validate(&scene, purpose, p, m, &s);
                        prop_assert!(r.issues.windows(2).all(|w| w[0].severity <= w[1].severity));
                        // A Solid export meshes the whole knot (seconds in debug); one Material
                        // exercises the pipeline (the 3MF/OBJ writers have their own
                        // tests); the others are covered by `validate`.
                        if purpose != Purpose::Solid || (i == 0 && p.id == "mesh_stl") {
                            let _ = export(&scene, purpose, p, m, &s);
                        }
                    }
                }
            }
        }
    }
}

/// Island and bridge fixtures with geom's real analysis:
/// `stencil-plait-4x4-pet190` has 24 Crossings, 48 Bridge metrics, no
/// Islands at the default Gap and passes; with Gap 0 every enclosed Region is
/// an Island.
#[test]
fn stencil_plait_4x4_with_geom_analysis() {
    let s = stencil_scene(4, 4);
    assert_eq!(s.crossings.len(), 24);
    assert_eq!(s.bridges.len(), 48);
    let r = check(&s, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    assert_eq!(r.summary.islands, 0, "{:#?}", r.issues);
    assert!(r.summary.min_bridge_mm.unwrap() >= 1.5, "{:?}", r.summary);
    assert!(r.ok(), "{:#?}", codes(&r, Severity::Error));
    assert!(!has(&r, "fab-c01-not-computed") && !has(&r, "fab-c02-not-measured"));
    // Gap 0: the Bridges are only the outline kerb wide (g + o), so every one fails C02,
    // scale first.
    let style = Style { gap: knotwork_geom::Quantity::mm(0.0), ..Style::default() };
    let s0 = scene_with(&Design::grid(GridSource::new(4, 4)), Purpose::CutStencil, &style, Some(15.0));
    let r0 = check(&s0, Purpose::CutStencil, "cricut_12x12", Some("pet_190"), &ExportSettings::default());
    assert_eq!(r0.with_code(CheckCode::C02).count(), 48);
    assert!(
        r0.with_code(CheckCode::C02).all(|i| i.fixes[0].id == "scale_to_legal" && i.fixes[1].id == "widen_gap_all")
    );
    assert!(r0.summary.scale_to_legal.unwrap() > 1.0);
    assert!(!r0.ok());
}
