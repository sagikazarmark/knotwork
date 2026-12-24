//! S3: the DXF writer.
#![cfg(feature = "dxf")]

use knotwork_core::{Design, GridSource};
use knotwork_fab::{
    DxfEntities, DxfFlavour, DxfLayer, ExportSettings, Layered, Purpose, laser_dxf, profile_dxf, shipped_profile,
    write_dxf,
};
use knotwork_geom::kurbo::{BezPath, Circle, Point, Rect, Shape};
use knotwork_geom::{LayoutOptions, Style, layout, to_arc_polyline};

/// A tiny DXF group-code reader: `(code, value)` pairs.
fn pairs(dxf: &[u8]) -> Vec<(i32, String)> {
    let text = std::str::from_utf8(dxf).expect("ASCII DXF");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len() % 2, 0, "group codes come in pairs");
    lines.chunks(2).map(|c| (c[0].trim().parse().expect("group code"), c[1].to_string())).collect()
}

/// Header variable → its value pairs.
fn header(p: &[(i32, String)], var: &str) -> Vec<(i32, String)> {
    let i = p.iter().position(|(c, v)| *c == 9 && v == var).unwrap_or_else(|| panic!("{var} missing"));
    p[i + 1..].iter().take_while(|(c, _)| *c != 9 && *c != 0).cloned().collect()
}

#[derive(Debug)]
struct Entity {
    kind: String,
    codes: Vec<(i32, String)>,
}

impl Entity {
    fn get(&self, code: i32) -> Option<&str> {
        self.codes.iter().find(|(c, _)| *c == code).map(|(_, v)| v.as_str())
    }
    fn f(&self, code: i32) -> f64 {
        self.get(code).unwrap().parse().unwrap()
    }
    /// LWPOLYLINE vertices with bulges.
    fn vertices(&self) -> Vec<(Point, f64)> {
        let mut out: Vec<(Point, f64)> = Vec::new();
        let mut x = None;
        for (c, v) in &self.codes {
            match c {
                10 => x = Some(v.parse::<f64>().unwrap()),
                20 => out.push((Point::new(x.take().unwrap(), v.parse().unwrap()), 0.0)),
                42 => out.last_mut().unwrap().1 = v.parse().unwrap(),
                _ => {}
            }
        }
        out
    }
}

fn entities(p: &[(i32, String)]) -> Vec<Entity> {
    let start = p.windows(2).position(|w| w[0] == (0, "SECTION".into()) && w[1] == (2, "ENTITIES".into())).unwrap() + 2;
    let mut out: Vec<Entity> = Vec::new();
    for (c, v) in &p[start..] {
        if *c == 0 {
            if v == "ENDSEC" {
                break;
            }
            out.push(Entity { kind: v.clone(), codes: Vec::new() });
        } else if let Some(e) = out.last_mut() {
            e.codes.push((*c, v.clone()));
        }
    }
    out
}

fn layers(p: &[(i32, String)]) -> Vec<(String, u8)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < p.len() {
        if p[i] == (0, "LAYER".into()) {
            let rec: Vec<_> = p[i + 1..].iter().take_while(|(c, _)| *c != 0).collect();
            let name = rec.iter().find(|(c, _)| *c == 2).unwrap().1.clone();
            let aci = rec.iter().find(|(c, _)| *c == 62).unwrap().1.parse().unwrap();
            out.push((name, aci));
        }
        i += 1;
    }
    out
}

fn square_layered() -> Layered {
    // A 40 mm square window inside a 60 mm frame, a score line.
    let mut score = BezPath::new();
    score.move_to((10.0, 30.0));
    score.line_to((50.0, 30.0));
    Layered {
        cut: vec![Rect::new(10.0, 10.0, 50.0, 50.0).to_path(0.1), Rect::new(0.0, 0.0, 60.0, 60.0).to_path(0.1)],
        score: vec![score],
        engrave: vec![],
        registration: vec![Circle::new((5.0, 5.0), 1.0).to_path(0.01)],
        bounds: Rect::ZERO,
    }
    .with_bounds()
}

#[test]
fn r13_silhouette_header_and_entities() {
    let dxf = laser_dxf(&square_layered(), DxfFlavour::R13Flat, 0.02).unwrap();
    let text = String::from_utf8(dxf.clone()).unwrap();
    // Literal header variables.
    assert!(text.contains("  9\n$ACADVER\n  1\nAC1012\n"), "{text}");
    assert!(text.contains("  9\n$INSUNITS\n 70\n4\n"));
    assert!(text.contains("  9\n$MEASUREMENT\n 70\n1\n"));
    let p = pairs(&dxf);
    let num = |v: &[(i32, String)], c: i32| v.iter().find(|(k, _)| *k == c).unwrap().1.parse::<f64>().unwrap();
    let min = header(&p, "$EXTMIN");
    let max = header(&p, "$EXTMAX");
    assert_eq!((num(&min, 10), num(&min, 20), num(&max, 10), num(&max, 20)), (0.0, 0.0, 60.0, 60.0));
    // No blocks, no groups; only LINE/ARC/LWPOLYLINE; everything on layer 0.
    assert!(!text.contains("BLOCK"), "no BLOCKS section, no INSERTs");
    assert!(!text.contains("GROUP") && !text.contains("SPLINE"));
    let ents = entities(&p);
    assert!(!ents.is_empty());
    assert!(ents.iter().all(|e| ["LINE", "ARC", "LWPOLYLINE"].contains(&e.kind.as_str())), "{ents:?}");
    assert!(ents.iter().all(|e| e.get(8) == Some("0")));
    assert_eq!(layers(&p), [("0".to_string(), 7)]);
    // Ends with EOF.
    assert_eq!(p.last().unwrap(), &(0, "EOF".to_string()));
}

#[test]
fn r2000_layers_and_round_trip() {
    let dxf = laser_dxf(&square_layered(), DxfFlavour::R2000Layered, 0.02).unwrap();
    let p = pairs(&dxf);
    assert_eq!(header(&p, "$ACADVER"), [(1, "AC1015".to_string())]);
    assert_eq!(header(&p, "$INSUNITS"), [(70, "4".to_string())]);
    let names: Vec<(String, u8)> = layers(&p);
    assert_eq!(
        names,
        [("0".into(), 7), ("CUT".into(), 1), ("SCORE".into(), 5), ("ENGRAVE".into(), 7), ("REG".into(), 30)]
    );
    let ents = entities(&p);
    let cut: Vec<&Entity> = ents.iter().filter(|e| e.get(8) == Some("CUT")).collect();
    assert_eq!(cut.len(), 2);
    // The 40 mm square comes back 40 mm, closed, four vertices, no bulges.
    let sq = cut[0];
    assert_eq!(sq.kind, "LWPOLYLINE");
    assert_eq!(sq.get(70), Some("1"), "closed flag");
    let v = sq.vertices();
    assert_eq!(v.len(), 4);
    assert!(v.iter().all(|(_, b)| *b == 0.0));
    let xs: Vec<f64> = v.iter().map(|(p, _)| p.x).collect();
    let ys: Vec<f64> = v.iter().map(|(p, _)| p.y).collect();
    let span = |a: &[f64]| a.iter().cloned().fold(f64::MIN, f64::max) - a.iter().cloned().fold(f64::MAX, f64::min);
    assert_eq!((span(&xs), span(&ys)), (40.0, 40.0));
    // Score line is open.
    let score: Vec<&Entity> = ents.iter().filter(|e| e.get(8) == Some("SCORE")).collect();
    assert_eq!(score.len(), 1);
    assert_eq!(score[0].get(70), Some("0"));
    // Deterministic.
    assert_eq!(dxf, laser_dxf(&square_layered(), DxfFlavour::R2000Layered, 0.02).unwrap());
}

#[test]
fn y_axis_is_flipped_into_dxf() {
    // Scene +y down: a point near the top (y = 1) lands near the top in DXF (y = 99).
    let mut p = BezPath::new();
    p.move_to((0.0, 1.0));
    p.line_to((10.0, 1.0));
    let l = Layered { cut: vec![p], bounds: Rect::new(0.0, 0.0, 10.0, 100.0), ..Layered::default() };
    let dxf = laser_dxf(&l, DxfFlavour::R2000Layered, 0.02).unwrap();
    let e = &entities(&pairs(&dxf))[0];
    assert!(e.vertices().iter().all(|(p, _)| p.y == 99.0), "{e:?}");
}

#[test]
fn circles_become_arcs_within_tolerance() {
    let tol = 0.02;
    let circle = Circle::new((30.0, 30.0), 10.0).to_path(1e-4);
    let polys = to_arc_polyline(&circle, tol);
    assert_eq!(polys.len(), 1);
    assert!(polys[0].closed);
    assert!(polys[0].vertices.iter().all(|(_, b)| *b != 0.0), "a circle is all arcs");
    assert!(polys[0].vertices.len() <= 16, "{} segments", polys[0].vertices.len());
    // Bulged LWPOLYLINE round trip: every vertex and every arc midpoint on the circle (DXF frame).
    let l = Layered { cut: vec![circle.clone()], ..Layered::default() }.with_bounds();
    let dxf = laser_dxf(&l, DxfFlavour::R2000Layered, tol).unwrap();
    let e = &entities(&pairs(&dxf))[0];
    let v = e.vertices();
    let centre = Point::new(30.0, l.bounds.y0 + l.bounds.y1 - 30.0);
    for (i, (a, b)) in v.iter().enumerate() {
        assert!(((*a - centre).hypot() - 10.0).abs() < tol, "vertex {i}");
        let next = v[(i + 1) % v.len()].0;
        let (c, r) = knotwork_fab::bulge_arc(*a, next, *b).unwrap();
        assert!((c - centre).hypot() < tol && (r - 10.0).abs() < tol, "arc {i}: {c:?} r {r}");
    }
    // LINE/ARC mode writes ARC entities with the radius.
    let layers = vec![(DxfLayer { name: "CUT".into(), aci: 1 }, polys)];
    let dxf = write_dxf(&layers, l.bounds, DxfFlavour::R13Flat, DxfEntities::LinesAndArcs).unwrap();
    let ents = entities(&pairs(&dxf));
    assert!(ents.iter().all(|e| e.kind == "ARC"));
    let sweep: f64 = ents
        .iter()
        .map(|e| {
            assert!((e.f(40) - 10.0).abs() < tol);
            (e.f(51) - e.f(50)).rem_euclid(360.0)
        })
        .sum();
    assert!((sweep - 360.0).abs() < 1e-3, "arcs cover the circle once: {sweep}");
    // Squares in LINE/ARC mode are four LINEs.
    let sq = to_arc_polyline(&Rect::new(0.0, 0.0, 40.0, 40.0).to_path(0.1), tol);
    let dxf = write_dxf(
        &[(DxfLayer { name: "0".into(), aci: 7 }, sq)],
        Rect::new(0.0, 0.0, 40.0, 40.0),
        DxfFlavour::R13Flat,
        DxfEntities::LinesAndArcs,
    )
    .unwrap();
    let ents = entities(&pairs(&dxf));
    assert_eq!(ents.len(), 4);
    assert!(ents.iter().all(|e| e.kind == "LINE"));
}

#[test]
fn profile_layers_and_knot_export() {
    let lb = shipped_profile("lightburn").unwrap();
    let dxf = profile_dxf(&square_layered(), lb, 0.02).unwrap();
    let names: Vec<String> = layers(&pairs(&dxf)).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["0", "CUT", "SCORE", "ENGRAVE"], "LightBurn's T1 tool layer does not output");
    // A real knot through the Silhouette Profile: closed contours, R13, layer 0.
    let d = Design::grid(GridSource::new(3, 2));
    let knot = d.weave().unwrap();
    let opts = LayoutOptions { frame_margin_mm: Some(15.0), with_islands: true, ..LayoutOptions::default() };
    let scene = layout(&knot, &d, &Style::default(), Purpose::CutStencil, &opts).unwrap();
    let l = knotwork_fab::layered(&scene, Purpose::CutStencil, &ExportSettings::default()).unwrap();
    assert!(!l.cut.is_empty());
    let sil = shipped_profile("silhouette_dxf").unwrap();
    let dxf = profile_dxf(&l, sil, 0.02).unwrap();
    let ents = entities(&pairs(&dxf));
    assert_eq!(ents.len(), l.cut.len());
    assert!(ents.iter().all(|e| e.kind == "LWPOLYLINE" && e.get(70) == Some("1") && e.get(8) == Some("0")));
    let frame = scene.frame.unwrap();
    let p = pairs(&dxf);
    let max = header(&p, "$EXTMAX");
    assert!((max[0].1.parse::<f64>().unwrap() - frame.x1).abs() < 1e-3);
}
