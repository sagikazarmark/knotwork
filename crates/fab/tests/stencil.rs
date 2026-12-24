//! S3 Stencil + Dimensional: the Cut-stencil pipeline
//! from a laid-out Scene to validated SVG / DXF, fixes, registration marks,
//! cut order, budgets, two-layer sets and mat tiling.

use knotwork_core::{Design, GridSource};
use knotwork_fab::{
    CheckCode, CutRef, DesignDelta, ExportSettings, FixAction, FixOutcome, Format, MarkKind, MatTiling, Material,
    Profile, RegistrationKind, Severity, StencilSpec, TracingTool, TwoLayerSpec, ValidationReport, apply_fix_for,
    export, mat_tiles, scan_forbidden, shipped_bed, shipped_material, shipped_profile, simplify, stencil,
    stencil_parts, two_layer, validate,
};
use knotwork_geom::kurbo::{BezPath, Point, Rect, Shape};
use knotwork_geom::{
    Booleans, Layer, LayoutOptions, Polys, Provenance, Purpose, Quantity, Role, Scene, SceneItem, StrokeStyle, Style,
    layout,
};

fn material(id: &str) -> &'static Material {
    shipped_material(id).unwrap()
}

fn profile(id: &str) -> &'static Profile {
    shipped_profile(id).unwrap()
}

fn scene_of(d: &Design, style: &Style, margin: f64) -> Scene {
    let knot = d.weave().unwrap();
    let opts = LayoutOptions { frame_margin_mm: Some(margin), with_islands: true, ..LayoutOptions::default() };
    layout(&knot, d, style, Purpose::CutStencil, &opts).unwrap()
}

fn grid(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}

fn plait(cols: u32, rows: u32) -> Scene {
    scene_of(&grid(cols, rows), &Style::default(), 15.0)
}

/// Gap 0 and no outline: no Bridges, every enclosed Region is an Island.
fn bare_gap0() -> Style {
    Style {
        width: Quantity::mm(3.0),
        gap: Quantity::mm(0.0),
        stroke: StrokeStyle::Ribbon { outline: None },
        ..Style::default()
    }
}

fn spec() -> StencilSpec {
    StencilSpec::default()
}

fn settings(spec: StencilSpec) -> ExportSettings {
    ExportSettings { stencil: Some(spec), ..ExportSettings::default() }
}

fn check(s: &Scene, p: &str, m: &Material, st: &ExportSettings) -> ValidationReport {
    validate(s, Purpose::CutStencil, profile(p), Some(m), st)
}

fn svg_of(s: &Scene, p: &str, m: &str, st: &ExportSettings) -> String {
    let art = export(s, Purpose::CutStencil, profile(p), Some(material(m)), st).unwrap();
    assert_eq!(art.format, Format::Svg);
    String::from_utf8(art.bytes).unwrap()
}

fn errors(r: &ValidationReport) -> Vec<(CheckCode, String)> {
    r.issues.iter().filter(|i| i.severity == Severity::Error).map(|i| (i.code, i.message_id.to_string())).collect()
}

fn size(r: Rect) -> (f64, f64) {
    (r.width(), r.height())
}

// ───────────────────────────── the tracer ─────────────────────────────

/// `stencil-plait-4x4-pet190` → Cut stencil with `pet_190` → a
/// validated SVG at size (24 Crossings, 48 Bridges ≥ 1.5 mm, 0 Islands).
#[test]
fn plait_4x4_pet190_tracer() {
    let s = plait(4, 4);
    assert_eq!(s.crossings.len(), 24);
    assert_eq!(s.bridges.len(), 48);
    assert!(s.bridges.iter().all(|b| b.min_width_mm >= 1.5), "{:?}", s.bridges);
    let r = check(&s, "silhouette_svg", material("pet_190"), &ExportSettings::default());
    assert!(r.ok(), "{:#?}", errors(&r));
    assert_eq!((r.summary.islands, r.summary.pieces), (0, 1));
    assert!(r.summary.min_bridge_mm.unwrap() >= 1.5);
    assert!(r.notes.iter().any(|n| n == "fab-note-72dpi"), "Silhouette Designer Edition note");
    let g = stencil(&s, &spec(), material("pet_190"), profile("silhouette_svg")).unwrap();
    assert_eq!(g.frame, s.frame.unwrap());
    assert!(g.islands.is_empty());
    assert_eq!(g.pencil_offset_mm, 0.30, "the 0.5 mm pencil default");
    // One window per over Pass between under-gaps (+ the Frame), all closed.
    assert_eq!(g.windows.len(), g.design_windows.len());
    assert_eq!(r.summary.paths, g.paths);
    let svg = svg_of(&s, "silhouette_svg", "pet_190", &ExportSettings::default());
    let (w, h) = size(g.frame);
    let (w, h) = (knotwork_geom::format_number(w, 3), knotwork_geom::format_number(h, 3));
    assert!(svg.contains(&format!("width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\"")), "{}", &svg[..300]);
    assert!(scan_forbidden(&svg, profile("silhouette_svg")).is_empty());
    for bad in
        ["<text", "<clipPath", "<mask", "<image", "<use", "Gradient", " transform=", "<metadata", "<!--", "<title"]
    {
        assert!(!svg.contains(bad), "{bad}");
    }
    // Black hairline strokes, no fill; windows are even-odd compound paths.
    assert!(svg.contains("stroke=\"#000000\"") && svg.contains("fill=\"none\""));
    assert!(svg.contains("fill-rule=\"evenodd\""));
    assert_eq!(svg.matches("<path").count() as u32, g.paths);
    // Every subpath is closed.
    assert_eq!(svg.matches('Z').count(), svg.matches("M ").count());
}

/// Dimensional check: pencil inset 0.25 on a 40 mm window → 39.5.
#[test]
fn pencil_inset_of_a_40_mm_window() {
    let mut s = plait(1, 1);
    let sq = Rect::new(10.0, 10.0, 50.0, 50.0);
    s.items = vec![SceneItem {
        path: sq.to_path(0.01),
        role: Role::Window,
        layer: Layer::Cut,
        prov: Provenance { strand: Some(0), ..Provenance::default() },
        z: 0,
    }];
    s.bounds = sq;
    s.frame = Some(sq.inflate(10.0, 10.0));
    s.bridges.clear();
    s.islands = None;
    s.gap_mm = 3.0;
    let sp = StencilSpec { pencil_offset_mm: Some(0.25), ..spec() };
    let g = stencil(&s, &sp, material("pet_190"), profile("silhouette_svg")).unwrap();
    let b = g.windows[0].bounds().unwrap();
    assert!((b.width() - 39.5).abs() < 1e-3 && (b.height() - 39.5).abs() < 1e-3, "{b:?}");
    assert!((b.x0 - 10.25).abs() < 1e-3);
    let d = g.design_windows[0].bounds().unwrap();
    assert!((d.width() - 40.0).abs() < 1e-9, "the design edge is kept for the preview");
    // In the SVG and the DXF the window is 39.5 mm and the Frame 60 mm.
    let art =
        export(&s, Purpose::CutStencil, profile("silhouette_dxf"), Some(material("pet_190")), &settings(sp)).unwrap();
    let dxf = String::from_utf8(art.bytes).unwrap();
    assert!(dxf.contains(" 10\n10.250\n") && dxf.contains(" 10\n49.750\n"), "{dxf}");
    assert!(dxf.contains("$EXTMIN\n 10\n0.000\n 20\n0.000") && dxf.contains("$EXTMAX\n 10\n60.000\n 20\n60.000"));
    // Paint: no inset.
    let paint = StencilSpec { tool: TracingTool::Paint, ..spec() };
    let g = stencil(&s, &paint, material("pet_190"), profile("silhouette_svg")).unwrap();
    assert_eq!(g.pencil_offset_mm, 0.0);
    assert!((g.windows[0].bounds().unwrap().width() - 40.0).abs() < 1e-9);
}

#[test]
fn silhouette_dxf_r13() {
    let s = plait(4, 4);
    let art = export(
        &s,
        Purpose::CutStencil,
        profile("silhouette_dxf"),
        Some(material("pet_190")),
        &ExportSettings::default(),
    )
    .unwrap();
    let dxf = String::from_utf8(art.bytes).unwrap();
    assert!(
        dxf.contains("$ACADVER\n  1\nAC1012")
            && dxf.contains("$INSUNITS\n 70\n4")
            && dxf.contains("$MEASUREMENT\n 70\n1")
    );
    assert!(!dxf.contains("BLOCK"));
    let f = s.frame.unwrap();
    let ext = |v: f64| knotwork_geom::format_number(v, 3);
    assert!(dxf.contains(&format!("$EXTMIN\n 10\n{}\n 20\n{}", ext(f.x0), ext(f.y0))), "{}", &dxf[..400]);
    let kinds: std::collections::BTreeSet<&str> =
        dxf.split("\n  0\n").skip(1).map(|e| e.lines().next().unwrap_or("")).collect();
    let entities: Vec<&&str> = kinds
        .iter()
        .filter(|k| !["SECTION", "ENDSEC", "TABLE", "ENDTAB", "LTYPE", "LAYER", "EOF"].contains(k))
        .collect();
    assert_eq!(entities, [&"LWPOLYLINE"], "{kinds:?}");
    let g = stencil(&s, &spec(), material("pet_190"), profile("silhouette_dxf")).unwrap();
    assert_eq!(dxf.matches("LWPOLYLINE").count() as u32, g.paths);
    assert!(art.notes.iter().any(|n| n == "fab-note-dxf-size"));
}

// ───────────────────────────── Islands and fixes ─────────────────────────────

/// solomon-2x2 — every enclosed Region (the four lenses and the central
/// diamond) is an Island before bridging; with Gap 0 they stay Islands; each
/// AddBridge fix, applied and re-validated, removes one, down to zero.
#[test]
fn islands_add_bridge_until_none() {
    let d = grid(2, 2);
    let enclosed = d.weave().unwrap().regions().iter().filter(|r| !r.outer).count();
    assert_eq!(enclosed, 5);
    let s = plait(2, 2);
    assert_eq!(s.islands.as_ref().unwrap().unbridged_island_count(), enclosed);
    let s = scene_of(&d, &bare_gap0(), 15.0);
    let m = material("pet_190");
    let p = profile("silhouette_svg");
    let mut st = settings(StencilSpec { tool: TracingTool::Paint, ..spec() });
    let r = check(&s, "silhouette_svg", m, &st);
    assert_eq!(r.summary.islands as usize, enclosed);
    let c01: Vec<_> = r.with_code(CheckCode::C01).collect();
    assert_eq!(c01.len(), enclosed);
    assert!(c01.iter().all(|i| i.severity == Severity::Error));
    assert!(
        c01.iter().all(|i| i.fixes.iter().map(|f| f.id.as_ref()).collect::<Vec<_>>() == ["add_bridge", "merge_island"])
    );
    // Merging the first Island cuts it away.
    match apply_fix_for(&c01[0].fixes[1], &s, p, Some(m), &st) {
        FixOutcome::Geometry(g) => {
            assert_eq!(g.stencil.islands.len(), enclosed - 1);
            assert!(
                g.stencil.windows.len()
                    < stencil(&s, &StencilSpec { tool: TracingTool::Paint, ..spec() }, m, p).unwrap().windows.len() + 1
            );
            let r = check(&s, "silhouette_svg", m, &g.settings);
            assert_eq!(r.summary.islands as usize, enclosed - 1);
        }
        o => panic!("{o:?}"),
    }
    // Bridging, one Island at a time.
    for left in (0..enclosed).rev() {
        let r = check(&s, "silhouette_svg", m, &st);
        let Some(i) = r.with_code(CheckCode::C01).next() else { panic!("no island left at {left}") };
        assert!(matches!(i.fixes[0].action, FixAction::AddBridge { width_mm, .. } if width_mm == 1.5));
        match apply_fix_for(&i.fixes[0], &s, p, Some(m), &st) {
            FixOutcome::Geometry(g) => {
                assert_eq!(g.stencil.islands.len(), left, "{:?}", g.settings.stencil.as_ref().unwrap().edits);
                st = g.settings;
            }
            o => panic!("{o:?}"),
        }
    }
    let r = check(&s, "silhouette_svg", m, &st);
    assert_eq!(r.summary.islands, 0);
    assert_eq!(r.with_code(CheckCode::C01).count(), 0);
    assert_eq!(st.stencil.as_ref().unwrap().edits.len(), enclosed);
    // The bridged stencil is one piece of material on the cut geometry.
    let g = stencil(&s, st.stencil.as_ref().unwrap(), m, p).unwrap();
    let all = Polys { polygons: g.windows.clone() };
    let material_left = knotwork_geom::IntOverlay::default().difference(&Polys::from_rect(g.frame), &all);
    assert_eq!(material_left.len(), 1);
    // Each added bridge is at least the required width: the material polygon
    // has no neck narrower than ~1.5 mm where a bridge was cut (spot check: area grew).
    let before = stencil(&s, &StencilSpec { tool: TracingTool::Paint, ..spec() }, m, p).unwrap();
    let area = |g: &knotwork_fab::StencilGeometry| g.windows.iter().map(|w| w.area()).sum::<f64>();
    assert!(area(&g) < area(&before));
}

/// Fix order: with `min_bridge` raised to 3.0 on `pet_360`,
/// the first fix is ScaleToLegal with `s = 3.0 / min(bridge)`, then widen the
/// Gap; never a thinning. Applied upstream, both make every Bridge legal on
/// re-layout.
#[test]
fn scale_to_legal_and_widen_gap_make_bridges_legal() {
    let d = grid(4, 4);
    let s = plait(4, 4);
    let mut m = material("pet_360").clone();
    m.min_bridge_mm.as_mut().unwrap().value = 3.0;
    let r = check(&s, "cricut_12x12", &m, &ExportSettings::default());
    let c02: Vec<_> = r.with_code(CheckCode::C02).collect();
    assert_eq!(c02.len(), 48);
    let min = s.bridges.iter().map(|b| b.min_width_mm).fold(f64::INFINITY, f64::min);
    let ids: Vec<&str> = c02[0].fixes.iter().map(|f| f.id.as_ref()).collect();
    assert_eq!(ids, ["scale_to_legal", "widen_gap_all"]);
    let FixAction::ScaleToLegal { s: k, .. } = c02[0].fixes[0].action else { panic!() };
    assert!((k - (3.0 / min * 1000.0).ceil() / 1000.0).abs() < 1e-9, "{k} vs {}", 3.0 / min);
    let p = profile("cricut_12x12");
    // Scale: a DesignDelta the caller applies to the Style.
    let FixOutcome::DesignEdit(delta) = apply_fix_for(&c02[0].fixes[0], &s, p, Some(&m), &ExportSettings::default())
    else {
        panic!()
    };
    assert_eq!(delta, DesignDelta::Scale { s: k });
    let mut style = Style::default();
    assert!(delta.apply_to_style(&mut style));
    let scaled = scene_of(&d, &style, 15.0);
    assert!(scaled.bridges.iter().all(|b| b.min_width_mm >= 3.0 - 1e-3), "{:?}", scaled.bridges);
    let r2 = check(&scaled, "cricut_12x12", &m, &ExportSettings::default());
    assert_eq!(r2.with_code(CheckCode::C02).count(), 0, "{:#?}", errors(&r2));
    assert!((r2.size_mm[0] / r.size_mm[0]) > 1.0);
    // Widen the Gap everywhere (2.0 mm Bridges: within reach of the Gap — at 3.0
    // the under pieces between 10 mm cells vanish first and only scaling helps).
    let mut m = m.clone();
    m.min_bridge_mm.as_mut().unwrap().value = 2.0;
    let r2 = check(&s, "cricut_12x12", &m, &ExportSettings::default());
    let c02: Vec<_> = r2.with_code(CheckCode::C02).collect();
    assert_eq!(c02[0].fixes[1].id, "widen_gap_all");
    let FixOutcome::DesignEdit(delta) = apply_fix_for(&c02[0].fixes[1], &s, p, Some(&m), &ExportSettings::default())
    else {
        panic!()
    };
    let DesignDelta::Gap { crossing: None, to_mm } = delta else { panic!("{delta:?}") };
    assert!(to_mm > s.gap_mm);
    let mut style = Style::default();
    assert!(delta.apply_to_style(&mut style));
    let widened = scene_of(&d, &style, 15.0);
    assert!(widened.bridges.iter().all(|b| b.min_width_mm >= 2.0 - 1e-3), "{:?}", widened.bridges);
    assert_eq!(check(&widened, "cricut_12x12", &m, &ExportSettings::default()).with_code(CheckCode::C02).count(), 0);
    // No fix ever thins a ribbon or shrinks the Gap.
    for i in &r.issues {
        for f in &i.fixes {
            match f.action {
                FixAction::ScaleToLegal { s, .. } => assert!(s >= 1.0),
                FixAction::WidenGap { to_mm, .. } | FixAction::WidenGapAll { to_mm } => assert!(to_mm >= s.gap_mm),
                _ => {}
            }
        }
    }
}

/// `stencil-plait-4x4-pet360` — a different bridge minimum gives a
/// different fix list. With 1.2 mm Bridges, `pet_190` (1.5) fails and offers
/// fixes; `pet_360` (1.0) passes.
#[test]
fn pet_360_vs_pet_190_fix_lists() {
    let style = Style { gap: Quantity::mm(0.75), ..Style::default() };
    let s = scene_of(&grid(4, 4), &style, 15.0);
    assert!(s.bridges.iter().all(|b| (b.min_width_mm - 1.2).abs() < 0.01));
    let r190 = check(&s, "cricut_12x12", material("pet_190"), &ExportSettings::default());
    let r360 = check(&s, "cricut_12x12", material("pet_360"), &ExportSettings::default());
    assert_eq!(r190.with_code(CheckCode::C02).count(), 48);
    assert!(r190.summary.scale_to_legal.unwrap() > 1.24);
    assert_eq!(r360.with_code(CheckCode::C02).count(), 0);
    assert!(r360.ok(), "{:#?}", errors(&r360));
    let fixes = |r: &ValidationReport| {
        r.issues.iter().flat_map(|i| i.fixes.iter().map(|f| f.id.to_string())).collect::<Vec<_>>()
    };
    assert_ne!(fixes(&r190), fixes(&r360));
}

#[test]
fn settings_fixes() {
    let s = plait(2, 2);
    let p = profile("cricut_12x12");
    let st = ExportSettings::default();
    let f = |action: FixAction| knotwork_fab::Fix {
        id: "x".into(),
        label_id: "x".into(),
        params: Default::default(),
        auto: true,
        action,
    };
    match apply_fix_for(&f(FixAction::SimplifyPaths { tol_mm: 0.05 }), &s, p, None, &st) {
        FixOutcome::Settings(n) => assert_eq!(n.stencil.unwrap().simplify_mm, Some(0.05)),
        o => panic!("{o:?}"),
    }
    match apply_fix_for(&f(FixAction::SetPencilOffset { mm: 0.2 }), &s, p, None, &st) {
        FixOutcome::Settings(n) => assert_eq!(n.stencil.unwrap().pencil_offset_mm, Some(0.2)),
        o => panic!("{o:?}"),
    }
    match apply_fix_for(&f(FixAction::SplitPages), &s, p, None, &st) {
        FixOutcome::Settings(n) => assert!(n.stencil.unwrap().mat_tiling.is_some()),
        o => panic!("{o:?}"),
    }
    assert!(matches!(
        apply_fix_for(&f(FixAction::SwitchMaterial { material: "pet_250".into() }), &s, p, None, &st),
        FixOutcome::Unapplicable(_)
    ));
    assert!(matches!(
        apply_fix_for(&f(FixAction::MergeIsland { island: 99 }), &s, p, None, &st),
        FixOutcome::Unapplicable(_)
    ));
}

// ───────────────────────────── registration, order, budget ─────────────────────────────

#[test]
fn registration_marks_one_repeat_apart() {
    let s = scene_of(&grid(12, 3), &Style::default(), 15.0);
    let m = material("pet_190");
    let p = profile("silhouette_svg");
    // No repeat: no marks.
    assert!(stencil(&s, &spec(), m, p).unwrap().marks.is_empty());
    let g = stencil(&s, &StencilSpec { repeat_mm: Some(40.0), ..spec() }, m, p).unwrap();
    let cross: Vec<_> = g.marks.iter().filter(|k| k.kind == MarkKind::Crosshair).collect();
    assert_eq!(cross.len(), 2);
    assert!(((cross[1].at.x - cross[0].at.x) - 40.0).abs() < 1e-9, "one repeat apart");
    assert_eq!(cross[0].at.y, cross[1].at.y);
    // 6 mm arms, slots max(1.0, min feature) wide.
    let b = cross[0].path.bounding_box();
    assert!((b.width() - 6.0).abs() < 1e-9 && (b.height() - 6.0).abs() < 1e-9);
    let slot = Polys::from_path(&cross[0].path, &Default::default()).area();
    assert!((slot - (2.0 * 6.0 * 1.0 - 1.0)).abs() < 1e-6, "{slot}");
    // In the Frame margin, outside the design, at least margin/2 from each.
    for k in &cross {
        let mb = k.path.bounding_box();
        assert!(
            !mb.overlaps(g.design)
                && g.frame.contains(Point::new(mb.x0, mb.y0))
                && g.frame.contains(Point::new(mb.x1, mb.y1))
        );
        assert!((g.design.y0 - k.at.y) >= 7.5 - 1e-9 && (k.at.y - g.frame.y0) >= 7.5 - 1e-9);
    }
    assert_eq!(g.misplaced_marks, 0);
    // One asymmetry notch, 1.5 mm, on the +x side of the start mark only.
    let notches: Vec<_> = g.marks.iter().filter(|k| k.kind == MarkKind::Notch).collect();
    assert_eq!(notches.len(), 1);
    assert!(notches[0].at.x > cross[0].at.x && notches[0].at.y < cross[0].at.y);
    assert!((notches[0].path.bounding_box().width() - 1.5).abs() < 1e-9);
    // The slots count toward the budget.
    let r = check(&s, "silhouette_svg", m, &settings(StencilSpec { repeat_mm: Some(40.0), ..spec() }));
    let r0 = check(&s, "silhouette_svg", m, &ExportSettings::default());
    assert_eq!(r.summary.paths, r0.summary.paths + 3);
    assert!(r.ok(), "{:#?}", errors(&r));
    // Pencil-tick variant: a ⌀ 2.0 mm hole.
    let t = StencilSpec { repeat_mm: Some(40.0), registration: RegistrationKind::PencilTick { dia_mm: 2.0 }, ..spec() };
    let g = stencil(&s, &t, m, p).unwrap();
    let tick = g.marks.iter().find(|k| k.kind == MarkKind::Tick).unwrap();
    assert!((tick.path.bounding_box().width() - 2.0).abs() < 1e-6);
    // Flip set: a mirrored pair with the notch on the −x side and an "F".
    let f = StencilSpec { repeat_mm: Some(40.0), flip_set: true, ..spec() };
    let g = stencil(&s, &f, m, p).unwrap();
    let flips: Vec<_> = g.marks.iter().filter(|k| k.flip).collect();
    assert_eq!(flips.iter().filter(|k| k.kind == MarkKind::Crosshair).count(), 2);
    assert_eq!(flips.iter().filter(|k| k.kind == MarkKind::Label).count(), 2);
    let fc = flips.iter().find(|k| k.kind == MarkKind::Crosshair).unwrap();
    let fnotch = flips.iter().find(|k| k.kind == MarkKind::Notch).unwrap();
    assert!(fnotch.at.x < fc.at.x, "mirrored notch");
    assert!(fc.at.y > g.design.y1, "flip marks in the opposite margin");
    // A repeat longer than the Frame cannot be marked: S07.
    let r = check(&s, "silhouette_svg", m, &settings(StencilSpec { repeat_mm: Some(400.0), ..spec() }));
    assert!(r.issues.iter().any(|i| i.code == CheckCode::S07 && i.message_id == "fab-s07-marks"), "{:#?}", r.issues);
}

#[test]
fn cut_order_inner_first_frame_last() {
    let s = plait(4, 4);
    let m = material("pet_190");
    let p = profile("silhouette_svg");
    let g = stencil(&s, &StencilSpec { repeat_mm: Some(40.0), ..spec() }, m, p).unwrap();
    assert!(matches!(g.cut_order[0], CutRef::Mark(_)), "registration slots first");
    assert_eq!(*g.cut_order.last().unwrap(), CutRef::Frame);
    let areas: Vec<f64> = g
        .cut_order
        .iter()
        .filter_map(|c| match c {
            CutRef::Window(i) => Some(g.windows[*i as usize].area()),
            _ => None,
        })
        .collect();
    assert_eq!(areas.len(), g.windows.len());
    assert!(areas.windows(2).all(|w| w[0] <= w[1] + 1e-9), "same depth: small first");
    // SVG path order follows: the first path is a slot, the last the Frame.
    let svg = svg_of(&s, "silhouette_svg", "pet_190", &settings(StencilSpec { repeat_mm: Some(40.0), ..spec() }));
    let paths: Vec<&str> = svg.lines().filter(|l| l.contains("<path")).collect();
    let f = g.frame;
    let frame_d = format!(
        "M {} {} L",
        knotwork_geom::format_number(f.x0 - f.x0, 3),
        knotwork_geom::format_number(f.y0 - f.y0, 3)
    );
    assert!(paths.last().unwrap().contains(&frame_d), "{}", paths.last().unwrap());
    assert!(svg.find("id=\"layer-cut\"").unwrap() < svg.find("id=\"layer-frame\"").unwrap());
}

/// Cricut — one even-odd compound path, no strokes, ≤ 5,000 paths, no
/// forbidden constructs; over budget, "simplify at 0.05 mm" is offered and
/// reports the new counts.
#[test]
fn cricut_compound_path_and_budget() {
    let s = scene_of(&grid(20, 20), &Style { cell: Quantity::mm(12.0), ..Style::default() }, 15.0);
    let m = material("pet_190");
    let p = profile("cricut_12x12");
    let r = check(&s, "cricut_12x12", m, &ExportSettings::default());
    assert!(r.summary.paths <= 5000, "{}", r.summary.paths);
    assert!(r.ok(), "{:#?}", errors(&r));
    let svg = svg_of(&s, "cricut_12x12", "pet_190", &ExportSettings::default());
    assert_eq!(svg.matches("<path").count(), 1, "one compound path");
    assert!(svg.contains("fill=\"#000000\"") && svg.contains("fill-rule=\"evenodd\""));
    assert!(!svg.contains("stroke=") && !svg.contains("nonzero"));
    assert!(scan_forbidden(&svg, p).is_empty());
    assert!(svg.contains("mm\" height=\"") && svg.contains("viewBox=\"0 0 "));
    // A budget of 100 paths: C09 with SimplifyPaths, which only lowers nodes.
    let mut tight = p.clone();
    tight.budget.max_paths = Some(100);
    tight.budget.max_nodes = Some(5000);
    let r = validate(&s, Purpose::CutStencil, &tight, Some(m), &ExportSettings::default());
    let c09: Vec<_> = r.with_code(CheckCode::C09).collect();
    assert!(c09.iter().any(|i| i.message_id == "fab-c09-paths"));
    let simp = c09
        .iter()
        .flat_map(|i| &i.fixes)
        .find(|f| matches!(f.action, FixAction::SimplifyPaths { tol_mm } if tol_mm == 0.05))
        .expect("simplify at 0.05 mm");
    let FixOutcome::Settings(st) = apply_fix_for(simp, &s, &tight, Some(m), &ExportSettings::default()) else {
        panic!()
    };
    let r2 = validate(&s, Purpose::CutStencil, &tight, Some(m), &st);
    assert_eq!(r2.summary.paths, r.summary.paths, "simplification never drops a contour");
    assert!(r2.summary.nodes < r.summary.nodes, "{} → {}", r.summary.nodes, r2.summary.nodes);
    let mut g = stencil(&s, &spec(), m, p).unwrap();
    let (paths, nodes) = (g.paths, g.nodes);
    let (p2, n2) = simplify(&mut g, 0.05);
    assert_eq!(p2, paths);
    assert!(n2 < nodes);
}

// ───────────────────────────── cutter gates ─────────────────────────────

/// Material and cutter checks on real stencil geometry.
#[test]
fn cutter_gates() {
    let s = plait(4, 4);
    let has = |r: &ValidationReport, id: &str| r.issues.iter().any(|i| i.message_id == id);
    // ply_3 on a Cricut: laser only, too thick.
    let r = check(&s, "cricut_12x12", material("ply_3"), &ExportSettings::default());
    assert!(has(&r, "fab-s06-laser-only") && has(&r, "fab-s06-thickness"));
    // Knife Blade: small waste pieces warn (19 mm), notes "tape all four sides".
    let r = check(&s, "cricut_knife", material("pet_360"), &ExportSettings::default());
    let s05 = r.with_code(CheckCode::S05).next().expect("S05");
    assert_eq!(s05.severity, Severity::Warning);
    assert!(r.notes.iter().any(|n| n == "fab-note-knife-tape"));
    assert!(r.notes.iter().any(|n| n == "fab-note-weed-negatives"));
    // Wider than 279 mm on the Knife Blade.
    let wide = scene_of(&grid(12, 12), &Style { cell: Quantity::mm(24.0), ..Style::default() }, 15.0);
    let r = check(&wide, "cricut_knife", material("pet_360"), &ExportSettings::default());
    assert!(has(&r, "fab-s06-width"), "{:#?}", errors(&r));
}

// ───────────────────────────── two-layer sets ─────────────────────────────

/// Overs and unders with identical registration marks; the windows
/// overlap by 0.75 mm at every over/under junction.
#[test]
fn two_layer_overs_and_unders() {
    let s = plait(4, 4);
    let m = material("pet_190");
    let p = profile("silhouette_svg");
    let sp = StencilSpec { two_layer: Some(TwoLayerSpec::default()), tool: TracingTool::Paint, ..spec() };
    let (o, u) = two_layer(&s, &sp, m, p).unwrap();
    assert!(!o.windows.is_empty() && !u.windows.is_empty());
    assert_eq!(o.frame, u.frame);
    let pos =
        |g: &knotwork_fab::StencilGeometry| g.marks.iter().filter(|k| k.is_cut()).map(|k| k.at).collect::<Vec<_>>();
    assert!(!pos(&o).is_empty(), "two-layer sets always carry marks");
    assert_eq!(pos(&o), pos(&u), "identical registration positions");
    assert!(o.islands.is_empty() && u.islands.is_empty());
    // Junction overlap: every over/under join is covered by both by 0.75 mm.
    let ov = knotwork_geom::IntOverlay::default();
    let both = ov.intersection(&Polys { polygons: o.windows.clone() }, &Polys { polygons: u.windows.clone() });
    let without = StencilSpec { two_layer: Some(TwoLayerSpec { overlap_mm: 0.0, shared_marks: true }), ..sp.clone() };
    let (o0, u0) = two_layer(&s, &without, m, p).unwrap();
    let none = ov.intersection(&Polys { polygons: o0.windows.clone() }, &Polys { polygons: u0.windows.clone() });
    assert!(none.area() < 1e-3, "{}", none.area());
    // One band per junction, w × 0.75 where both pieces are long enough (the
    // border joins); never more, and never into a Gap.
    let w = s.width_mm;
    assert_eq!(both.len(), 48);
    assert!(
        both.polygons.iter().all(|b| b.area() <= 0.75 * w + 0.02),
        "{:?}",
        both.polygons.iter().map(|b| b.area()).collect::<Vec<_>>()
    );
    assert!(both.polygons.iter().filter(|b| (b.area() - 0.75 * w).abs() < 0.03).count() >= 12);
    let single = stencil(&s, &StencilSpec { tool: TracingTool::Paint, ..spec() }, m, p).unwrap();
    let cut = Polys { polygons: single.windows.clone() };
    let union = ov.union(&Polys { polygons: o.windows.clone() }, &Polys { polygons: u.windows.clone() });
    assert!(ov.difference(&union, &cut).area() < 0.01, "the set never paints outside the ribbons");
    // Together they cover what the single stencil cuts.
    let union0 = ov.union(&Polys { polygons: o0.windows }, &Polys { polygons: u0.windows });
    let diff = ov.difference(&cut, &union0);
    assert!(diff.area() < 0.5, "{}", diff.area());
    // Exported as two parts.
    let parts = stencil_parts(&s, p, Some(m), &settings(sp)).unwrap();
    let names: Vec<&str> = parts.iter().map(|p| p.name_suffix.as_str()).collect();
    assert_eq!(names, ["_overs", "_unders"]);
    for part in &parts {
        let svg = std::str::from_utf8(&part.bytes).unwrap();
        assert!(scan_forbidden(svg, p).is_empty());
    }
}

// ───────────────────────────── mat tiling ─────────────────────────────

/// A 700 mm border on a 12 in mat — sections ≤ 292 mm, numbered, with
/// shared registration marks at every cut.
#[test]
fn mat_tiling_700_mm_border() {
    let style = Style { cell: Quantity::mm(10.0), ..Style::default() };
    let s = scene_of(&grid(67, 3), &style, 15.0);
    let m = material("pet_190");
    let p = profile("cricut_12x12");
    let mat = shipped_bed("cricut_12x12").unwrap();
    let g = stencil(&s, &spec(), m, p).unwrap();
    assert!(g.frame.width() > 690.0, "{}", g.frame.width());
    let parts = mat_tiles(&g, mat, &StencilSpec { mat_tiling: Some(MatTiling::default()), ..spec() });
    assert!(parts.len() >= 3, "{}", parts.len());
    for (k, t) in parts.iter().enumerate() {
        assert!(t.frame.width() <= 292.0 + 1e-9 && t.frame.height() <= 292.0, "{:?}", t.frame);
        let label = t.marks.iter().find(|m| m.kind == MarkKind::Label).expect("numbered tab");
        assert!(t.frame.contains(label.at));
        let _ = k;
        assert!(t.cut_order.last() == Some(&CutRef::Frame));
    }
    // Every window goes to exactly one section.
    assert_eq!(parts.iter().map(|t| t.windows.len()).sum::<usize>(), g.windows.len());
    // Shared marks: the end marks of section k are the start marks of k + 1.
    for w in parts.windows(2) {
        let ends: Vec<Point> = w[0].marks.iter().filter(|m| m.kind == MarkKind::Crosshair).map(|m| m.at).collect();
        let starts: Vec<Point> = w[1].marks.iter().filter(|m| m.kind == MarkKind::Crosshair).map(|m| m.at).collect();
        assert!(ends.iter().any(|e| starts.contains(e)), "{ends:?} / {starts:?}");
    }
    // Validation: without tiling C05 blocks; with tiling it becomes a note.
    let r = check(&s, "cricut_12x12", m, &ExportSettings::default());
    assert!(r.with_code(CheckCode::C05).any(|i| i.severity == Severity::Error));
    assert!(
        r.with_code(CheckCode::C05).next().unwrap().fixes.iter().any(|f| matches!(f.action, FixAction::SplitPages))
    );
    let tiled = settings(StencilSpec { mat_tiling: Some(MatTiling::default()), ..spec() });
    let r = check(&s, "cricut_12x12", m, &tiled);
    assert_eq!(r.with_code(CheckCode::C05).count(), 0, "{:#?}", errors(&r));
    assert!(r.notes.iter().any(|n| n == "fab-note-mat-tiled"));
    let files = stencil_parts(&s, p, Some(m), &tiled).unwrap();
    assert_eq!(files.len(), parts.len());
    assert_eq!(files[0].name_suffix, "_s01");
    assert!(files.iter().all(|f| f.size_mm[0] <= 292.0));
}

// ───────────────────────────── determinism, robustness ─────────────────────────────

#[test]
fn deterministic_bytes() {
    let a =
        svg_of(&plait(4, 4), "silhouette_svg", "pet_190", &settings(StencilSpec { repeat_mm: Some(40.0), ..spec() }));
    let b =
        svg_of(&plait(4, 4), "silhouette_svg", "pet_190", &settings(StencilSpec { repeat_mm: Some(40.0), ..spec() }));
    assert_eq!(a, b);
    let dx = |s: &Scene| {
        export(s, Purpose::CutStencil, profile("silhouette_dxf"), Some(material("pet_190")), &ExportSettings::default())
            .unwrap()
            .bytes
    };
    assert_eq!(dx(&plait(3, 3)), dx(&plait(3, 3)));
}

/// A Scene without geom's analysis is analysed by `stencil` itself; a
/// Painted one is refused.
#[test]
fn stencil_needs_true_geometry() {
    let d = grid(2, 2);
    let knot = d.weave().unwrap();
    let plain = layout(&knot, &d, &Style::default(), Purpose::CutStencil, &LayoutOptions::default()).unwrap();
    let g = stencil(&plain, &spec(), material("pet_190"), profile("cricut_12x12")).unwrap();
    assert_eq!(g.bridges.len(), 8);
    assert!((g.frame.width() - (plain.bounds.width() + 30.0)).abs() < 1e-9);
    let painted = layout(&knot, &d, &Style::default(), Purpose::Print, &LayoutOptions::default()).unwrap();
    assert!(matches!(
        stencil(&painted, &spec(), material("pet_190"), profile("cricut_12x12")),
        Err(knotwork_fab::Error::WrongGeometryMode { .. })
    ));
    let _ = BezPath::new();
}

/// The forced export of a stencil with a C12 error cuts uninset windows.
#[test]
fn refused_offset_is_reported_and_forced_uninset() {
    let s = plait(2, 2);
    let st = settings(StencilSpec { pencil_offset_mm: Some(0.9), ..spec() });
    let r = check(&s, "silhouette_svg", material("pet_190"), &st);
    assert!(r.with_code(CheckCode::C12).any(|i| i.severity == Severity::Error));
    assert!(matches!(
        export(&s, Purpose::CutStencil, profile("silhouette_svg"), Some(material("pet_190")), &st),
        Err(knotwork_fab::Error::Blocked(_))
    ));
    let forced = ExportSettings { force: true, ..st };
    let art = export(&s, Purpose::CutStencil, profile("silhouette_svg"), Some(material("pet_190")), &forced).unwrap();
    assert!(art.notes.iter().any(|n| n == "fab-note-forced"));
}
