//! The Solid Purpose: rings on the ISO table with
//! several sections and bands, flat pendants from a plait and a Polar annulus,
//! the `ring-iso54-6mm` fixture, size runs, printability, export through the
//! engine, and an independent check of the written bytes.
#![cfg(feature = "mesh")]

#[path = "common/meshcheck.rs"]
mod meshcheck;

use std::f64::consts::PI;
use std::path::PathBuf;

use knotwork_core::{Axis, Border, Design, GridSource, Half, LatticeSource, PolarSource, Side, SideSet, Source, Wrap};
use knotwork_fab::batch::{Keep, SizeBase, ring_run_cells};
use knotwork_fab::ring::size_run;
use knotwork_fab::{
    CheckCode, CrossSection, Error, ExportSettings, Format, MeshMeta, RingRunSpec, RingSize, RingSystem, Severity,
    Solid, SolidSpec, Surface, check_registry, export, ring_inner_diameter, shipped_material, shipped_profile, solid,
    validate, weight_g,
};
use knotwork_geom::{LayoutOptions, LiftProfile, Purpose, Quantity, Scene, Style, Unit, layout, lift_paths};
use meshcheck::{check_3mf, check_stl};

fn mm(v: f64) -> Quantity {
    Quantity { value: v, unit: Unit::Mm }
}

fn scene(design: &Design, style: &Style) -> Scene {
    let knot = design.weave().unwrap();
    layout(&knot, design, style, Purpose::Solid, &LayoutOptions::default()).unwrap()
}

/// A `rows`-row cylinder band sized for `spec` (the strip is the circumference
/// at the section centroid), Width and Gap in mm.
fn ring(spec: &SolidSpec, rows: u32, cell: f64, width: f64, gap: f64) -> (Design, Style, u32) {
    let d = spec.surface_diameter_mm(width).unwrap();
    let base = SizeBase {
        cell_mm: cell,
        cols: 20.0,
        rows: f64::from(rows),
        width_mm: width,
        gap_mm: gap,
        surface_dia_mm: Some(d),
    };
    let step = ring_run_cells(&base, d, Keep::Gap).unwrap();
    assert!((step.cols * step.cell_mm - PI * d).abs() < 1e-9);
    assert_eq!((step.width_mm, step.gap_mm), (width, gap), "a ring run keeps Width and Gap");
    let cols = step.cols as u32;
    let design = Design::new(Source::Lattice(LatticeSource::wrapped(cols, rows, Wrap::Cylinder { axis: Axis::Y })));
    let style = Style { cell: mm(step.cell_mm), width: mm(step.width_mm), gap: mm(step.gap_mm), ..Style::default() };
    (design, style, cols)
}

fn iso(v: f64) -> RingSize {
    RingSize { system: RingSystem::Iso, value: v }
}

/// Largest plan distance of any vertex from the nearest lifted Centreline
/// (every vertex lies within the swept footprint; the boundary lies at w/2).
fn max_plan_distance(sc: &Scene, s: &Solid, unmap: impl Fn([f64; 3]) -> [f64; 2], period: Option<f64>) -> f64 {
    let paths = lift_paths(sc, 1.0, LiftProfile::default(), 0.1);
    let mut segs = Vec::new();
    for l in &paths {
        for w in l.points.windows(2) {
            let (a, b) = ([w[0].at.x, w[0].at.y], [w[1].at.x, w[1].at.y]);
            segs.push((a, b));
            if let Some(p) = period {
                segs.push(([a[0] + p, a[1]], [b[0] + p, b[1]]));
                segs.push(([a[0] - p, a[1]], [b[0] - p, b[1]]));
            }
        }
    }
    let dist = |p: [f64; 2]| {
        segs.iter()
            .map(|(a, b)| {
                let d = [b[0] - a[0], b[1] - a[1]];
                let l2 = d[0] * d[0] + d[1] * d[1];
                let t =
                    if l2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
                ((p[0] - a[0] - t * d[0]).powi(2) + (p[1] - a[1] - t * d[1]).powi(2)).sqrt()
            })
            .fold(f64::INFINITY, f64::min)
    };
    s.mesh.vertices.iter().step_by(97).map(|&v| dist(unmap(v))).fold(0.0, f64::max)
}

#[test]
fn rings_on_the_iso_table_are_manifold_and_keep_their_inner_diameter() {
    for size in [52.0, 60.0, 70.0] {
        for section in [CrossSection::HalfRound, CrossSection::RoundedRect { thick_mm: 0.9, r_mm: 0.2 }] {
            for band in [None, Some(0.8)] {
                let spec = SolidSpec {
                    cross_section: section,
                    base_band_mm: band,
                    resolution_mm: Some(0.1),
                    ..SolidSpec::ring(iso(size))
                };
                let (d, st, _) = ring(&spec, 2, 3.0, 1.0, 0.5);
                let sc = scene(&d, &st);
                let s = solid(&sc, &spec).unwrap();
                let m = &s.mesh.manifold;
                assert!(m.ok, "ISO {size} {section:?} {band:?}: {m:?}");
                assert_eq!(m.shells, 1);
                assert!(s.mesh.volume_mm3 > 0.0);
                let id = ring_inner_diameter(iso(size));
                let r_min = s.mesh.vertices.iter().map(|v| v[0].hypot(v[1])).fold(f64::INFINITY, f64::min);
                // The innermost surface is the band's inside, or the sections' under
                // the Crossings (r_c − h/2 − s/2 = ID/2 + band, the grid within a
                // tenth of a cell of the Centreline).
                let tol = if band.is_some() { 0.002 } else { 0.01 };
                assert!((r_min - id / 2.0).abs() < tol, "ISO {size}: {r_min}");
                let rc = s.stats.centroid_radius_mm.unwrap();
                let lowest_section = rc - s.stats.weave_height_mm / 2.0 - s.stats.thickness_mm / 2.0;
                assert!((lowest_section - (id / 2.0 + band.unwrap_or(0.0))).abs() < 1e-9);
                assert!(s.stats.stretch.abs() < 1e-9, "the strip is the circumference at r_c");
                if band.is_none() && size == 60.0 {
                    // Width along the surface: every vertex within w/2 of a
                    // Centreline in the unrolled plan, the boundary at w/2.
                    let rc = s.stats.centroid_radius_mm.unwrap();
                    let w = s.stats.design_width_mm;
                    let y1 = sc.bounds.y1;
                    let fy1 = lift_paths(&sc, 1.0, LiftProfile::default(), 0.1)
                        .iter()
                        .flat_map(|l| l.points.iter().map(|p| p.at.y))
                        .fold(f64::NEG_INFINITY, f64::max)
                        + 0.5;
                    assert!(fy1 < y1 + 1.0);
                    let unmap = |v: [f64; 3]| {
                        let t = v[1].atan2(v[0]).rem_euclid(2.0 * PI);
                        [t / (2.0 * PI) * w, fy1 - v[2]]
                    };
                    let far = max_plan_distance(&sc, &s, unmap, Some(w));
                    assert!((far - 0.5).abs() < 0.025, "half width measured {far} (r_c {rc})");
                }
            }
        }
    }
}

#[test]
fn ring_iso54_fixture_has_the_iso_inner_diameter_and_one_manifold_shell() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures/1.1.0/ring-iso54-6mm");
    let bytes = std::fs::read(dir.join("fixture.knot")).unwrap();
    let doc = knotwork_format::parse(&bytes).unwrap().document;
    let expect: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("fixture.solid.json")).unwrap()).unwrap();
    let design = doc.design().unwrap();
    let sc = scene(design, &doc.style);
    assert_eq!(sc.strands.len() as u64, expect["strands"].as_u64().unwrap());
    let spec = SolidSpec::ring(iso(54.0));
    let s = solid(&sc, &spec).unwrap();
    let id = s.stats.measured_inner_dia_mm.unwrap();
    let want = expect["inner_dia_mm"].as_f64().unwrap();
    assert!((want - 17.189).abs() < 5e-4);
    assert!((id - want).abs() <= expect["inner_dia_tol_mm"].as_f64().unwrap(), "{id}");
    assert!(s.mesh.manifold.ok && s.mesh.manifold.shells == 1, "{:?}", s.mesh.manifold);
    assert!(s.stats.stretch.abs() < 1e-6);
    assert!((s.stats.design_width_mm - expect["circumference_mm"].as_f64().unwrap()).abs() < 1e-3);
    let vol = expect["volume_mm3"].as_f64().unwrap();
    assert!((s.mesh.volume_mm3 / vol - 1.0).abs() < 0.01, "volume {} vs {vol}", s.mesh.volume_mm3);
    let silver = shipped_material("silver_925").unwrap();
    let g = weight_g(s.mesh.volume_mm3, silver.density_g_cm3.as_ref().unwrap().value);
    assert!((g / expect["weight_g_silver_925"].as_f64().unwrap() - 1.0).abs() < 0.01, "{g}");
    // Printability in 925 silver: a 1.0 mm wire is legal (min wire 1.0, wall 0.8).
    let issues = knotwork_fab::solid_issues(&s, &spec, Some(silver));
    assert!(issues.iter().all(|i| i.severity != Severity::Error), "{issues:#?}");
    assert!(issues.iter().any(|i| i.message_id == "fab-c13-weight"));
    // The written 3MF parses back to the same mesh, closed and outward.
    let bytes =
        knotwork_fab::mesh_3mf(&s.mesh, &MeshMeta { title: "ring".into(), ..MeshMeta::default() }, None).unwrap();
    let c = check_3mf(&bytes);
    assert_eq!((c.vertices, c.triangles), (s.mesh.vertices.len(), s.mesh.triangles.len()));
    assert!(c.closed && c.oriented && c.volume > 0.0 && c.shells == 1, "{c:?}");
}

#[test]
fn flat_pendants_from_a_plait_and_a_polar_annulus_are_closed_solids() {
    let plait = Design::grid(GridSource::new(3, 3));
    let annulus = Design::polar(PolarSource::annulus(12, Half::int(2)));
    for (name, d, section) in [
        ("plait", &plait, CrossSection::Round),
        ("plait-d", &plait, CrossSection::d()),
        ("plait-flat", &plait, CrossSection::Flat { thick_mm: 1.2 }),
        ("annulus", &annulus, CrossSection::HalfRound),
    ] {
        let sc = scene(d, &Style::default());
        let spec = SolidSpec { cross_section: section, resolution_mm: Some(0.3), ..SolidSpec::default() };
        let s = solid(&sc, &spec).unwrap();
        assert!(s.mesh.manifold.ok && s.mesh.manifold.shells == 1, "{name}: {:?}", s.mesh.manifold);
        let w = sc.width_mm;
        let t = section.thickness_mm(w);
        let h = spec.weave_height(w);
        // On the bed, as tall as a weave height plus a section.
        assert_eq!(s.mesh.bbox[0][2], 0.0, "{name}");
        assert!((s.mesh.bbox[1][2] - (h + t)).abs() < 0.01, "{name}: {:?}", s.mesh.bbox);
        assert!(s.stats.holes > 0, "{name}: the Regions are openings");
        let c = check_stl(&knotwork_fab::mesh_stl(&s.mesh));
        assert!(c.closed && c.oriented && c.normals_agree && c.shells == 1, "{name}: {c:?}");
        assert!((c.volume - s.mesh.volume_mm3).abs() < 1e-3 * s.mesh.volume_mm3);
    }
    // A base band under a flat pendant fills the openings.
    let sc = scene(&plait, &Style::default());
    let spec = SolidSpec { base_band_mm: Some(1.0), resolution_mm: Some(0.3), ..SolidSpec::default() };
    let s = solid(&sc, &spec).unwrap();
    assert!(s.mesh.manifold.ok);
    assert_eq!(s.stats.holes, 0);
}

#[test]
fn a_size_run_keeps_width_gap_and_inner_diameters() {
    let run = size_run(&RingRunSpec { system: RingSystem::Iso, from: 50.0, to: 66.0, step: 2.0 });
    assert_eq!(run.len(), 9);
    let mut strands = Vec::new();
    for size in run {
        let spec = SolidSpec { resolution_mm: Some(0.12), ..SolidSpec::ring(size) };
        let (d, st, cols) = ring(&spec, 2, 3.0, 1.0, 0.5);
        let sc = scene(&d, &st);
        assert_eq!((sc.width_mm, sc.gap_mm), (1.0, 0.5));
        let s = solid(&sc, &spec).unwrap();
        assert!(s.mesh.manifold.ok, "ISO {}", size.value);
        let id = s.stats.measured_inner_dia_mm.unwrap();
        assert!((id - ring_inner_diameter(size)).abs() < 0.02, "ISO {}: {id}", size.value);
        // Strand count of a 2-row cylinder band: gcd(2·rows, cols).
        let n = sc.strands.len();
        assert_eq!(n, gcd(4, cols as usize), "ISO {} with {cols} columns", size.value);
        strands.push(n);
    }
    // The count changes along the run.
    assert!(strands.iter().any(|&n| n != strands[0]), "{strands:?}");
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[test]
fn thin_strands_fail_silver_printability_per_strand() {
    let spec = SolidSpec { resolution_mm: Some(0.1), ..SolidSpec::ring(iso(56.0)) };
    let (d, st, _) = ring(&spec, 2, 3.0, 0.6, 0.5);
    let sc = scene(&d, &st);
    let s = solid(&sc, &spec).unwrap();
    let silver = shipped_material("silver_925").unwrap();
    let issues = knotwork_fab::solid_issues(&s, &spec, Some(silver));
    let wire: Vec<_> = issues.iter().filter(|i| i.message_id == "fab-c13-wire").collect();
    assert_eq!(wire.len(), sc.strands.len());
    assert!(wire.iter().all(|i| i.severity == Severity::Error && i.code == CheckCode::C13));
    assert!(matches!(wire[0].location, knotwork_fab::Location::Strand { id: 0 }));
    assert!(wire[0].fixes.iter().any(|f| f.id == "thicken_strand"));
    let wall: Vec<_> = issues.iter().filter(|i| i.message_id == "fab-c13-wall").collect();
    assert_eq!(wall.len(), sc.strands.len(), "a 0.6 mm round wire is a 0.6 mm wall");
    // Resin allows it.
    let resin = shipped_material("resin_sla").unwrap();
    assert!(knotwork_fab::solid_issues(&s, &spec, Some(resin)).iter().all(|i| i.severity != Severity::Error));
    assert!((weight_g(1000.0, 10.4) - 10.4).abs() < 1e-12);
}

#[test]
fn rings_refuse_open_strands_and_report_the_seam_of_a_plain_grid() {
    let mut g = GridSource::new(20, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    let sc = scene(&Design::grid(g), &Style::default());
    assert_eq!(solid(&sc, &SolidSpec::ring(iso(54.0))).unwrap_err(), Error::RequiresClosedStrands);
    // A closed Grid bent round: the seam joins its borders (a C13 note).
    let spec = SolidSpec { resolution_mm: Some(0.4), ..SolidSpec::ring(iso(54.0)) };
    let sc = scene(&Design::grid(GridSource::new(6, 2)), &Style::default());
    let s = solid(&sc, &spec).unwrap();
    assert!(!s.stats.seamless);
    let issues = knotwork_fab::solid_issues(&s, &spec, None);
    assert!(issues.iter().any(|i| i.message_id == "fab-c13-seam"));
    assert!(issues.iter().any(|i| i.message_id == "fab-c13-ring-stretch"), "a 60 mm Grid on a 17 mm ring");
}

#[test]
fn export_validates_gates_and_writes_3mf_stl_and_obj() {
    let spec = SolidSpec { resolution_mm: Some(0.15), ..SolidSpec::ring(iso(54.0)) };
    let (d, st, _) = ring(&spec, 2, 3.0, 1.0, 0.5);
    let sc = scene(&d, &st);
    let silver = shipped_material("silver_925").unwrap();
    let p3 = shipped_profile("mesh_3mf").unwrap();
    assert_eq!(knotwork_fab::default_profile(Purpose::Solid).id, "mesh_3mf");
    let reg = check_registry(Purpose::Solid, p3, Some(silver));
    assert!(reg.contains(&CheckCode::C13) && reg.contains(&CheckCode::M01) && reg.contains(&CheckCode::C10));
    let settings = ExportSettings {
        solid: Some(spec.clone()),
        mesh_meta: Some(MeshMeta {
            title: "Ring ISO 54".into(),
            designer: Some("Ingrid".into()),
            ..MeshMeta::default()
        }),
        embedding: Some(knotwork_fab::EmbeddingPayload { bytes: b"{}".to_vec(), mime: "application/json".into() }),
        ..ExportSettings::default()
    };
    let r = validate(&sc, Purpose::Solid, p3, Some(silver), &settings);
    assert!(r.ok(), "{:#?}", r.issues);
    assert!(r.with_code(CheckCode::C13).any(|i| i.message_id == "fab-c13-mesh"));
    assert!(r.notes.iter().any(|n| n == "fab-note-casting-shrink"));
    assert_eq!(r.summary.pieces, 1);
    let art = export(&sc, Purpose::Solid, p3, Some(silver), &settings).unwrap();
    assert_eq!((art.format, art.ext), (Format::ThreeMf, "3mf"));
    assert_eq!(art.report, r);
    let parts = knotwork_fab::read_stored_zip(&art.bytes).unwrap();
    assert!(parts.iter().any(|(n, b)| n == "Metadata/knot.json" && b == b"{}"));
    assert!(check_3mf(&art.bytes).closed);
    // Deterministic bytes.
    assert_eq!(art.bytes, export(&sc, Purpose::Solid, p3, Some(silver), &settings).unwrap().bytes);
    let stl = export(&sc, Purpose::Solid, shipped_profile("mesh_stl").unwrap(), Some(silver), &settings).unwrap();
    assert_eq!(stl.format, Format::Stl);
    assert!(stl.notes.iter().any(|n| n == "fab-note-stl-units"));
    let c = check_stl(&stl.bytes);
    assert!(c.closed && c.oriented && c.normals_agree);
    let obj = export(&sc, Purpose::Solid, shipped_profile("mesh_obj").unwrap(), None, &settings).unwrap();
    assert!(String::from_utf8(obj.bytes).unwrap().contains("# units mm"));
    // A thin wire in silver blocks the export unless forced.
    let (d, st, _) = ring(&spec, 2, 3.0, 0.6, 0.5);
    let thin = scene(&d, &st);
    assert!(matches!(export(&thin, Purpose::Solid, p3, Some(silver), &settings), Err(Error::Blocked(_))));
    let forced = ExportSettings { force: true, ..settings };
    let art = export(&thin, Purpose::Solid, p3, Some(silver), &forced).unwrap();
    assert!(art.notes.iter().any(|n| n == "fab-note-forced"));
}

#[test]
fn surfaces_and_sections_have_their_dimensions() {
    let w = 1.0;
    assert_eq!(CrossSection::Round.thickness_mm(w), 1.0);
    assert_eq!(CrossSection::HalfRound.thickness_mm(w), 0.5);
    assert!((CrossSection::d().thickness_mm(w) - 0.5 * (1.0 + (1.0f64 - 0.49).sqrt())).abs() < 1e-12);
    for s in [
        CrossSection::Round,
        CrossSection::HalfRound,
        CrossSection::d(),
        CrossSection::RoundedRect { thick_mm: 0.8, r_mm: 0.2 },
    ] {
        let t = s.thickness_mm(w);
        let (lo, hi) = s.profile(w, 0.0);
        assert!((lo + t / 2.0).abs() < 1e-12 && (hi - t / 2.0).abs() < 1e-12, "{s:?}");
        let (lo, hi) = s.profile(w, 0.5);
        assert!(hi >= lo);
    }
    let spec = SolidSpec::ring(iso(54.0));
    assert_eq!(spec.surface, Surface::Cylinder { inner_dia_mm: 54.0 / PI });
    // r_c = ID/2 + band + h/2 + s/2 with h = s = w for a round wire.
    assert!((spec.centroid_radius_mm(1.0).unwrap() - (27.0 / PI + 1.0)).abs() < 1e-12);
    assert_eq!(SolidSpec::default().centroid_radius_mm(1.0), None);
}

#[test]
fn curves_close_across_the_seam_and_hand_off_to_blender_in_mm() {
    let spec = SolidSpec::ring(iso(54.0));
    let (d, st, _) = ring(&spec, 2, 3.0, 1.0, 0.5);
    let sc = scene(&d, &st);
    let curves = knotwork_fab::solid_curves(&sc, &spec).unwrap();
    assert_eq!(curves.len(), sc.strands.len(), "one closed curve per Strand");
    let rc = spec.centroid_radius_mm(1.0).unwrap();
    for c in &curves {
        assert!(c.closed);
        for p in &c.points {
            let r = p[0].hypot(p[1]);
            assert!(r >= rc - 0.5 - 1e-9 && r <= rc + 0.5 + 1e-9, "{r}");
        }
        // Consecutive points are close (no jump at the seam).
        let n = c.points.len();
        for k in 0..n {
            let (a, b) = (c.points[k], c.points[(k + 1) % n]);
            let gap = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            assert!(gap < 0.3, "{k}/{n}: {gap} {a:?} {b:?}");
        }
    }
    let meta = MeshMeta { title: "Ring \"54\"".into(), ..MeshMeta::default() };
    let py = knotwork_fab::blender_script(&sc, &spec, &meta).unwrap();
    assert!(py.contains("TITLE = \"Ring \\\"54\\\"\""));
    assert!(py.contains("units.scale_length = 0.001") && py.contains("'MILLIMETERS'"));
    assert!(py.contains("WIDTH_MM = 1\n"));
    assert_eq!(py.matches(", True, (").count(), 4);
    assert!(py.ends_with("build()\n"));
    // Indentation survives (Python blocks).
    assert!(py.contains("\n    for name, cyclic, points in STRANDS:\n        cu = bpy.data.curves.new"));
}
