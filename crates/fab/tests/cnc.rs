//! S3: CNC.
#![cfg(feature = "dxf")]

mod common;

use knotwork_fab::{
    CheckCode, CncSpec, Error, ExportSettings, Format, InlaySpec, Severity, cnc_centrelines, cnc_dxf, cnc_inlay,
    cnc_layers, cnc_outlines, cnc_svg, depth_table, export, mirror_x, outline_polys, scan_forbidden, shipped_profile,
    stop_half_length, validate, vbit_depth,
};
use knotwork_geom::kurbo::{BezPath, ParamCurve, ParamCurveArclen, PathEl, Point, Shape};
use knotwork_geom::{GeometryMode, Polys, Purpose, Role, Scene};

fn cnc_scene(d: &knotwork_core::Design) -> Scene {
    common::scene(d, Purpose::Cnc, Some(GeometryMode::True))
}

fn len(p: &BezPath) -> f64 {
    p.segments().map(|s| s.arclen(1e-7)).sum()
}

fn closed(p: &BezPath) -> bool {
    matches!(p.elements().last(), Some(PathEl::ClosePath))
}

/// `vbit_depth(w, 90) = 0.5·w`, `(w, 60) = 0.8660·w`, `(w, 30) =
/// 1.8660·w` to 4 decimals; the table lists 90°, 60°, 30° widest first and
/// marks the selected bit; `fits_stock` flips between `depth + 0.99` and
/// `depth + 1.01`.
#[test]
fn vbit_depth_table() {
    let w = 6.0;
    let spec = CncSpec { bit_deg: 60.0, ..CncSpec::default() };
    let t = depth_table(&[w], &spec, None);
    let got: Vec<(f64, f64, bool)> = t.iter().map(|r| (r.bit_deg, r.depth_mm / w, r.selected)).collect();
    assert_eq!(got.len(), 3);
    for ((bit, k, sel), (eb, ek)) in got.iter().zip([(90.0, 0.5), (60.0, 0.8660), (30.0, 1.8660)]) {
        assert_eq!(*bit, eb);
        assert!((k - ek).abs() < 5e-5, "{bit}°: {k}");
        assert_eq!(*sel, eb == 60.0);
    }
    // 90° bit, 6 mm ribbon → 3.0 mm.
    assert!((vbit_depth(6.0, 90.0) - 3.0).abs() < 1e-12);
    let d60 = vbit_depth(w, 60.0);
    let row = |stock: f64| depth_table(&[w], &spec, Some(stock)).into_iter().find(|r| r.selected).unwrap();
    assert_eq!(row(d60 + 0.99).fits_stock, Some(false));
    assert_eq!(row(d60 + 1.01).fits_stock, Some(true));
    // A non-standard bit is added to the table.
    let t = depth_table(&[w, 3.0], &CncSpec { bit_deg: 45.0, ..CncSpec::default() }, None);
    assert_eq!(t.len(), 8);
    assert!(t.iter().any(|r| r.bit_deg == 45.0 && r.selected));
}

/// N01 through `validate`: a Warning at `stock = depth + 0.99`, none at
/// `depth + 1.01`, with a ReduceDepth fix to the next wider bit.
#[test]
fn n01_stock_warning_and_fix() {
    let s = cnc_scene(&common::plait(3, 3));
    let d = vbit_depth(s.width_mm, 60.0);
    let run = |stock: f64| {
        let st = ExportSettings {
            cnc: Some(CncSpec { bit_deg: 60.0, stock_mm: Some(stock), ..CncSpec::default() }),
            ..ExportSettings::default()
        };
        validate(&s, Purpose::Cnc, shipped_profile("carbide_create").unwrap(), None, &st)
    };
    let warn = run(d + 0.99);
    let i = warn.issues.iter().find(|i| i.message_id == "fab-n01-depth-stock").expect("warning");
    assert_eq!(i.severity, Severity::Warning);
    assert!(matches!(i.fixes[0].action, knotwork_fab::FixAction::ReduceDepth { bit_deg } if bit_deg == 90.0));
    assert!(!run(d + 1.01).issues.iter().any(|i| i.message_id == "fab-n01-depth-stock"));
}

/// One open piece per under-pass on a closed Strand, the
/// removed intervals `2·((w/2 + g + o)/|sin φ| + w/2)` long (arc length), and
/// the over Pass continuous.
#[test]
fn stopped_centrelines_count_and_gaps() {
    for d in [common::plait(3, 3), common::breaks_5x7()] {
        let s = cnc_scene(&d);
        let spec = CncSpec::default();
        let pieces = cnc_centrelines(&s, &spec);
        let mut expected = 0usize;
        let mut removed = 0.0;
        for st in &s.strands {
            let unders: Vec<_> = s.crossings.iter().filter(|c| c.under == st.index).collect();
            expected += match (st.closed, unders.len()) {
                (true, 0) => 1,
                (true, k) => k,
                (false, k) => k + 1,
            };
            removed += unders.iter().map(|c| 2.0 * stop_half_length(&s, &spec, c)).sum::<f64>();
        }
        assert_eq!(pieces.len(), expected, "one piece per under-pass");
        assert!(pieces.iter().all(|p| !closed(p)), "every piece is open (each Strand passes under)");
        let total: f64 = s.items.iter().filter(|i| i.role == Role::Centreline).map(|i| len(&i.path)).sum();
        let kept: f64 = pieces.iter().map(len).sum();
        assert!((total - kept - removed).abs() < 1e-3 * s.crossings.len() as f64, "{total} − {kept} ≠ {removed}");
        // The two pieces around every Crossing end `h = (w/2 + g + o)/|sin φ|`
        // from it along the under line (with `stop = 0`); the arc is exactly
        // h (the length identity above), the chord on a curving stretch a
        // little shorter.
        let spec0 = CncSpec { stop_mm: Some(0.0), ..CncSpec::default() };
        let pieces = cnc_centrelines(&s, &spec0);
        let o: f64 = s.outline_mm.iter().sum();
        for c in &s.crossings {
            let h = stop_half_length(&s, &spec0, c);
            assert!(h >= 0.5 * s.width_mm + s.gap_mm + o - 1e-9);
            let near: Vec<f64> = pieces
                .iter()
                .flat_map(|p| [p.segments().next().unwrap().start(), p.segments().last().unwrap().end()])
                .map(|e| e.distance(c.at))
                .filter(|d| *d < 2.0 * h)
                .collect();
            let both = near.iter().filter(|d| **d <= h + 1e-3 && **d >= 0.95 * h).count();
            assert!(both >= 2, "crossing {} has its two piece ends at {h} mm: {near:?}", c.index);
        }
    }
}

/// `stop_mm` is the configurable part: 0 stops the line at the Gap boundary.
#[test]
fn stop_distance_is_configurable() {
    let s = cnc_scene(&common::plait(3, 3));
    let kept = |stop: Option<f64>| -> f64 {
        cnc_centrelines(&s, &CncSpec { stop_mm: stop, ..CncSpec::default() }).iter().map(len).sum()
    };
    let n = s.crossings.len() as f64;
    let (d0, dw, d2) = (kept(Some(0.0)), kept(None), kept(Some(2.0)));
    assert!((d0 - dw - n * s.width_mm).abs() < 1e-3, "default stop = w/2 each side");
    assert!((d0 - d2 - n * 4.0).abs() < 1e-3);
}

fn seg_keys(paths: &[BezPath]) -> Vec<Vec<(i64, i64)>> {
    let k = |p: Point| ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64);
    let mut out = Vec::new();
    for p in paths {
        for s in p.segments() {
            let mut a = vec![k(s.start()), k(s.eval(0.5)), k(s.end())];
            let mut b = a.clone();
            b.reverse();
            if b < a {
                a = b;
            }
            out.push(a);
        }
    }
    out
}

/// Outlines: closed contours, one per ribbon piece between two
/// under-crossings (on a plait: one per Crossing), shared edges once.
#[test]
fn outlines_closed_counted_and_without_duplicates() {
    let s = cnc_scene(&common::plait(3, 3));
    let o = cnc_outlines(&s);
    assert_eq!(s.crossings.len(), 2 * 3 * 3 - 3 - 3);
    assert_eq!(o.len(), s.crossings.len(), "one contour per under-pass");
    assert!(o.iter().all(closed));
    let mut keys = seg_keys(&o);
    let n = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), n, "no segment is written twice");
    // The joins between the pieces of one Strand are gone: fewer contours
    // than RibbonBody items.
    let bodies = s.items.iter().filter(|i| i.role == Role::RibbonBody).count();
    assert!(o.len() < bodies, "{} contours from {bodies} bodies", o.len());
    // A Painted Scene has none.
    assert!(cnc_outlines(&common::scene(&common::plait(3, 3), Purpose::Screen, None)).is_empty());
}

fn perimeter(p: &Polys) -> f64 {
    p.polygons
        .iter()
        .flat_map(|g| g.contours())
        .map(|c| (0..c.len()).map(|i| c[i].distance(c[(i + 1) % c.len()])).sum::<f64>())
        .sum()
}

/// Inlay: the male is the female mirrored and inset by the
/// glue gap — area ≈ `A − P·g`, bounds narrower by `2g`; mirrored back and
/// grown by `g` it matches the female within 0.02 mm.
#[test]
fn inlay_male_is_mirrored_female_inset_by_the_glue_gap() {
    let s = cnc_scene(&common::breaks_5x7());
    for g in [0.05, 0.1] {
        let pair = cnc_inlay(&s, &InlaySpec::with_gap(g)).unwrap();
        let (fa, ma) = (pair.female.area(), pair.male.area());
        let p = perimeter(&pair.female);
        assert!(((fa - ma) - p * g).abs() < 0.02 * p * g + 0.5, "ΔA {} vs P·g {}", fa - ma, p * g);
        let (fb, mb) = (pair.female.bounds().unwrap(), pair.male.bounds().unwrap());
        assert!((fb.width() - mb.width() - 2.0 * g).abs() < 2e-3);
        assert!((fb.height() - mb.height() - 2.0 * g).abs() < 2e-3);
        // Mirror back, grow by g: the symmetric difference is a sliver no
        // wider than 0.02 mm on average along the outline.
        let back = mirror_x(&pair.male, pair.axis_x_mm).buffer(g);
        let sym = back.difference(&pair.female).area() + pair.female.difference(&back).area();
        assert!(sym / p < 0.02, "mean deviation {} mm", sym / p);
        // Not the same as the unmirrored inset (the design is not symmetric).
        let unmirrored = pair.male.buffer(g);
        let sym2 = unmirrored.difference(&pair.female).area() + pair.female.difference(&unmirrored).area();
        assert!(sym2 / p > 0.5, "the male is mirrored");
    }
    assert_eq!(pair_area(&s), outline_polys(&s).area());
    assert!(matches!(cnc_inlay(&s, &InlaySpec::with_gap(s.width_mm)), Err(Error::InvalidSetting(_))));
    assert!(matches!(cnc_inlay(&s, &InlaySpec::with_gap(-0.1)), Err(Error::InvalidSetting(_))));
}

fn pair_area(s: &Scene) -> f64 {
    cnc_inlay(s, &InlaySpec::default()).unwrap().female.area()
}

/// DXF group-code pairs.
fn pairs(dxf: &[u8]) -> Vec<(i32, String)> {
    let text = std::str::from_utf8(dxf).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    lines.chunks(2).map(|c| (c[0].trim().parse().unwrap(), c[1].to_string())).collect()
}

/// `(layer, closed)` of every LWPOLYLINE.
fn polylines(p: &[(i32, String)]) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < p.len() {
        if p[i] == (0, "LWPOLYLINE".into()) {
            let rec: Vec<_> = p[i + 1..].iter().take_while(|(c, _)| *c != 0).collect();
            let layer = rec.iter().find(|(c, _)| *c == 8).unwrap().1.clone();
            let flag = rec.iter().find(|(c, _)| *c == 70).unwrap().1 == "1";
            out.push((layer, flag));
        }
        i += 1;
    }
    out
}

fn layer_table(p: &[(i32, String)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for i in 0..p.len() {
        if p[i] == (0, "LAYER".into()) {
            let rec: Vec<_> = p[i + 1..].iter().take_while(|(c, _)| *c != 0).collect();
            out.push((
                rec.iter().find(|(c, _)| *c == 2).unwrap().1.clone(),
                rec.iter().find(|(c, _)| *c == 62).unwrap().1.clone(),
            ));
        }
    }
    out
}

/// `cnc_dxf`: R2000 layered with `OUTLINE`/`VCARVE`/`INLAY_F`/`INLAY_M`
/// (ACI 7/5/1/3); outlines closed, centrelines open; with an inlay the
/// female replaces OUTLINE and the male sits beside it.
#[test]
fn dxf_layers() {
    let s = cnc_scene(&common::breaks_5x7());
    let plain = pairs(&cnc_dxf(&s, &CncSpec::default()).unwrap());
    assert!(plain.windows(2).any(|w| w[0] == (9, "$ACADVER".into()) && w[1] == (1, "AC1015".into())));
    assert!(plain.windows(2).any(|w| w[0] == (9, "$INSUNITS".into()) && w[1] == (70, "4".into())));
    let polys = polylines(&plain);
    let on = |l: &str| polys.iter().filter(|(n, _)| n == l).map(|(_, c)| *c).collect::<Vec<_>>();
    assert_eq!(on("OUTLINE").len(), cnc_outlines(&s).len());
    assert!(on("OUTLINE").iter().all(|c| *c), "outlines closed");
    assert_eq!(on("VCARVE").len(), cnc_centrelines(&s, &CncSpec::default()).len());
    assert!(on("VCARVE").iter().all(|c| !*c), "centrelines open");
    assert!(on("INLAY_F").is_empty() && on("INLAY_M").is_empty());

    let spec = CncSpec { inlay: Some(InlaySpec::default()), ..CncSpec::default() };
    let p = pairs(&cnc_dxf(&s, &spec).unwrap());
    let table = layer_table(&p);
    for (name, aci) in [("OUTLINE", "7"), ("VCARVE", "5"), ("INLAY_F", "1"), ("INLAY_M", "3")] {
        assert!(table.contains(&(name.into(), aci.into())), "{name} ACI {aci} in {table:?}");
    }
    let polys = polylines(&p);
    let on = |l: &str| polys.iter().filter(|(n, _)| n == l).count();
    assert_eq!(on("OUTLINE"), 0, "the female replaces the outline");
    assert_eq!(on("INLAY_F"), cnc_outlines(&s).len());
    assert!(on("INLAY_M") > 0);
    let layers = cnc_layers(&s, &spec).unwrap();
    let female = layers.inlay_f.iter().map(Shape::bounding_box).reduce(|a, b| a.union(b)).unwrap();
    let male = layers.inlay_m.iter().map(Shape::bounding_box).reduce(|a, b| a.union(b)).unwrap();
    assert!(male.x0 >= female.x1 + knotwork_fab::INLAY_SPACING_MM - 0.01, "male beside the female");
    assert!((layers.bounds.width() - (female.width() + 10.0 + male.width()) - 0.05 * 2.0).abs() < 0.2);
}

/// The CNC SVG through `export` for the SVG Profiles: mm root, one group per
/// layer named like the DXF layers, strokes only, nothing forbidden.
#[test]
fn svg_through_export() {
    let s = cnc_scene(&common::breaks_5x7());
    for id in ["carbide_create", "easel", "vcarve", "generic_cnc"] {
        let profile = shipped_profile(id).unwrap();
        let st = ExportSettings { format: Some(Format::Svg), ..ExportSettings::default() };
        let art = export(&s, Purpose::Cnc, profile, None, &st).unwrap_or_else(|e| panic!("{id}: {e}"));
        let svg = String::from_utf8(art.bytes).unwrap();
        assert!(scan_forbidden(&svg, profile).is_empty());
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let root = doc.root_element();
        assert!(root.attribute("width").unwrap().ends_with("mm"));
        assert!(root.attribute("viewBox").unwrap().starts_with("0 0 "));
        let groups: Vec<&str> =
            root.children().filter(|n| n.has_tag_name("g")).filter_map(|g| g.attribute("id")).collect();
        assert_eq!(groups, ["OUTLINE", "VCARVE"], "{id}");
        assert!(!svg.contains("fill=\"#"), "strokes only");
    }
    // DXF through export on the DXF-first Profile.
    let st = ExportSettings { format: Some(Format::Dxf), ..ExportSettings::default() };
    let art = export(&s, Purpose::Cnc, shipped_profile("vcarve").unwrap(), None, &st).unwrap();
    assert!(String::from_utf8(art.bytes).unwrap().contains("VCARVE"));
    // Deterministic.
    let a = cnc_svg(&cnc_layers(&s, &CncSpec::default()).unwrap(), None);
    let b = cnc_svg(&cnc_layers(&s, &CncSpec::default()).unwrap(), None);
    assert_eq!(a, b);
}

/// A job over 610 × 610 mm warns on VCarve (C05 Warning, the export
/// still runs); the job extent includes the inlay male; an impossible glue
/// gap blocks the export with N01.
#[test]
fn job_size_and_inlay_gate() {
    let style = knotwork_geom::Style { cell: knotwork_geom::Quantity::mm(80.0), ..Default::default() };
    let d = common::plait(8, 9);
    let knot = d.weave().unwrap();
    let opts = knotwork_geom::LayoutOptions { mode: Some(GeometryMode::True), ..Default::default() };
    let big = knotwork_geom::layout(&knot, &d, &style, Purpose::Cnc, &opts).unwrap();
    let vcarve = shipped_profile("vcarve").unwrap();
    let st = ExportSettings { format: Some(Format::Dxf), ..ExportSettings::default() };
    let r = validate(&big, Purpose::Cnc, vcarve, None, &st);
    let c05 = r.issues.iter().find(|i| i.code == CheckCode::C05).expect("job size");
    assert_eq!(c05.severity, Severity::Warning);
    assert_eq!(c05.message_id, "fab-c05-job-size");
    assert!(export(&big, Purpose::Cnc, vcarve, None, &st).is_ok(), "a warning does not block");

    let s = cnc_scene(&common::plait(3, 3));
    let inlay = ExportSettings {
        cnc: Some(CncSpec { inlay: Some(InlaySpec::default()), ..CncSpec::default() }),
        ..ExportSettings::default()
    };
    let r = validate(&s, Purpose::Cnc, vcarve, None, &inlay);
    let b = s.bounds;
    assert!(r.size_mm[0] > 2.0 * b.width(), "job includes the male: {:?}", r.size_mm);
    assert!(r.issues.iter().any(|i| i.message_id == "fab-n01-inlay"));
    let bad = ExportSettings {
        cnc: Some(CncSpec { inlay: Some(InlaySpec::with_gap(5.0)), ..CncSpec::default() }),
        ..ExportSettings::default()
    };
    match export(&s, Purpose::Cnc, vcarve, None, &bad) {
        Err(Error::Blocked(r)) => assert!(r.issues.iter().any(|i| i.message_id == "fab-n01-layers")),
        other => panic!("expected a block, got {:?}", other.map(|a| a.format)),
    }
    // A custom bed narrower than the job.
    let small = ExportSettings {
        cnc: Some(CncSpec {
            bed: Some(knotwork_fab::Bed {
                id: "tiny".into(),
                label: "tiny".into(),
                w_mm: 20.0,
                h_mm: 20.0,
                confidence: knotwork_fab::Confidence::Unverified,
            }),
            ..CncSpec::default()
        }),
        ..ExportSettings::default()
    };
    let r = validate(&s, Purpose::Cnc, shipped_profile("carbide_create").unwrap(), None, &small);
    assert!(r.issues.iter().any(|i| i.code == CheckCode::C05));
}
