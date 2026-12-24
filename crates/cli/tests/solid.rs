//! `knotwork render|batch|check --purpose solid`: the `ring-iso54-6mm` fixture as
//! 3MF, STL, OBJ and Blender curves, a
//! ring size run, the check, and refusals.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn ring() -> &'static str {
    static PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PATH.get_or_init(|| root().join("docs/spec/fixtures/1.1.0/ring-iso54-6mm/fixture.knot").display().to_string())
}

fn knot() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root());
    c
}

fn json_of(args: &[&str]) -> Value {
    let out = knot().args(args).assert().success().get_output().stdout.clone();
    serde_json::from_slice(&out).unwrap()
}

/// Stored ZIP entries (the 3MF writer stores, never deflates).
fn unzip(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    knotwork_fab::read_stored_zip(bytes).expect("a stored zip")
}

const COARSE: [&str; 2] = ["--mesh-resolution", "0.15"];

#[test]
fn the_ring_fixture_renders_a_manifold_3mf_with_the_iso_inner_diameter() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("ring.3mf");
    let mut args = vec!["--json", "render", ring(), "--purpose", "solid", "-o", out.to_str().unwrap()];
    args.extend(COARSE);
    let v = json_of(&args);
    let s = &v["body"]["solid"];
    assert_eq!(v["body"]["format"], "3mf");
    assert_eq!(v["body"]["profile"], "mesh_3mf");
    assert_eq!(v["body"]["material"], "silver_925");
    assert_eq!(s["surface"], "cylinder");
    assert_eq!(s["strands"], 4);
    assert_eq!(s["manifold"], true);
    assert_eq!(s["shells"], 1);
    let id = s["measured_inner_dia_mm"].as_f64().unwrap();
    assert!((id - 17.189).abs() < 0.02, "{id}");
    assert!((s["inner_dia_mm"].as_f64().unwrap() - 17.189).abs() < 5e-4);
    assert_eq!(v["body"]["report"]["ok"], true);
    assert!(s["weight_g"].as_f64().unwrap() > 2.5);
    let parts = unzip(&std::fs::read(&out).unwrap());
    let model = String::from_utf8(parts.iter().find(|(n, _)| n == "3D/3dmodel.model").unwrap().1.clone()).unwrap();
    assert!(model.contains("<model unit=\"millimeter\""));
    assert!(model.contains("<metadata name=\"Title\">Ring ISO 54, 6 mm band</metadata>"));
    assert!(model.contains("<metadata name=\"knot:section\">round</metadata>"));
    let rels = String::from_utf8(parts[1].1.clone()).unwrap();
    assert!(rels.contains("mustpreserve"));
    // The embedded Document opens again and is the ring.
    let doc = &parts.iter().find(|(n, _)| n == "Metadata/knot.json").unwrap().1;
    let back = knotwork_format::parse(doc).unwrap().document;
    assert_eq!(back.meta.title.as_deref(), Some("Ring ISO 54, 6 mm band"));
    // `--no-embed` leaves it out.
    let bare = dir.path().join("bare.3mf");
    let mut args = vec!["render", ring(), "--no-embed", "-o", bare.to_str().unwrap()];
    args.extend(COARSE);
    knot().args(&args).assert().success();
    assert_eq!(unzip(&std::fs::read(&bare).unwrap()).len(), 3);
}

#[test]
fn ring_sizes_stl_obj_and_blender_curves() {
    let dir = tempfile::tempdir().unwrap();
    let stl = dir.path().join("r60.stl");
    let mut args = vec!["--json", "render", ring(), "--ring", "ISO:60", "-o", stl.to_str().unwrap()];
    args.extend(COARSE);
    let v = json_of(&args);
    let s = &v["body"]["solid"];
    assert_eq!(v["body"]["profile"], "mesh_stl");
    assert_eq!(s["ring"]["size"], "60");
    assert_eq!(s["cols"], 22.0);
    assert_eq!(s["strands"], 2, "22 columns on 2 rows: gcd(4, 22) = 2 strands");
    assert!((s["measured_inner_dia_mm"].as_f64().unwrap() - 19.099).abs() < 0.02);
    assert!(v["body"]["notes"].as_array().unwrap().iter().any(|n| n == "fab-note-stl-units"));
    let bytes = std::fs::read(&stl).unwrap();
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 84 + 50 * n);
    assert_eq!(n as u64, s["triangles"].as_u64().unwrap());
    // OBJ in mm.
    let obj = dir.path().join("r.obj");
    let mut args =
        vec!["render", ring(), "--section", "half-round", "--material", "resin_sla", "-o", obj.to_str().unwrap()];
    args.extend(COARSE);
    knot().args(&args).assert().success();
    let text = std::fs::read_to_string(&obj).unwrap();
    assert!(text.contains("# units mm\n") && text.lines().any(|l| l.starts_with("f ")));
    // Blender: curves at 1 unit = 1 mm, one closed curve per Strand.
    let py = dir.path().join("r.py");
    knot()
        .args(["render", ring(), "--purpose", "solid", "--format", "blender", "-o", py.to_str().unwrap()])
        .assert()
        .success();
    let script = std::fs::read_to_string(&py).unwrap();
    assert!(script.contains("import bpy"));
    assert!(script.contains("units.scale_length = 0.001"));
    assert!(script.contains("units.length_unit = 'MILLIMETERS'"));
    assert_eq!(script.matches("(\"Strand ").count(), 4);
    assert_eq!(script.matches(", True, (").count(), 4, "closed across the seam");
}

#[test]
fn a_ring_size_run_writes_nine_files_with_strand_counts_and_iso_diameters() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("run");
    let mut doc: Value = serde_json::from_slice(&std::fs::read(ring()).unwrap()).unwrap();
    doc["meta"].as_object_mut().unwrap().remove("title");
    let input = dir.path().join("ring.knot");
    std::fs::write(&input, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let res = knot()
        .args(["--json", "batch", input.to_str().unwrap(), "--ring", "ISO:50-66:2", "--format", "3mf"])
        .args(["--name", "{design}_{system}{ring}.{ext}"])
        .args(COARSE)
        .arg("--out-dir")
        .arg(&out)
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&res.get_output().stdout).to_string();
    let env: Value = serde_json::from_str(stdout.lines().last().unwrap()).unwrap();
    let outputs = env["body"]["outputs"].as_array().unwrap();
    assert_eq!(outputs.len(), 9);
    let mut names: Vec<String> =
        std::fs::read_dir(&out).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names[0], "ring_ISO50.3mf");
    assert_eq!(names[8], "ring_ISO66.3mf");
    let gcd = |mut a: u64, mut b: u64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    for (k, o) in outputs.iter().enumerate() {
        let size = 50.0 + 2.0 * k as f64;
        assert_eq!(o["ok"], true);
        let id = o["ring"]["inner_dia_mm"].as_f64().unwrap();
        assert!((id - size / std::f64::consts::PI).abs() < 5e-4, "{o}");
        let s = &o["solid"];
        assert!((s["measured_inner_dia_mm"].as_f64().unwrap() - id).abs() < 0.02);
        assert_eq!(s["manifold"], true);
        let cols = o["cols"].as_f64().unwrap() as u64;
        assert_eq!(o["strands"].as_u64().unwrap(), gcd(4, cols), "{size}: {cols} columns");
        assert_eq!(s["width_mm"], 1.0);
    }
    let counts: Vec<u64> = outputs.iter().map(|o| o["strands"].as_u64().unwrap()).collect();
    assert!(counts.iter().any(|&c| c != counts[0]));
}

#[test]
fn check_reports_the_solid_and_fails_thin_strands_in_silver() {
    let v = json_of(&["--json", "check", ring(), "--purpose", "solid", "--mesh-resolution", "0.15"]);
    let r = &v["body"];
    assert_eq!(r["purpose"], "solid");
    assert_eq!(r["material"], "silver_925");
    assert_eq!(r["ok"], true);
    assert!(r["issues"].as_array().unwrap().iter().any(|i| i["message_id"] == "fab-c13-mesh"));
    // A 0.6 mm wire is below 925 silver's 1.0 mm minimum.
    let dir = tempfile::tempdir().unwrap();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(ring()).unwrap()).unwrap();
    doc["style"]["width"] = serde_json::json!({ "value": 0.6, "unit": "mm" });
    let thin = dir.path().join("thin.knot");
    std::fs::write(&thin, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    knot()
        .args(["check", thin.to_str().unwrap(), "--purpose", "solid", "--mesh-resolution", "0.15"])
        .assert()
        .code(2)
        .stdout(predicates::str::contains("fab-c13-wire"));
    let out = dir.path().join("thin.3mf");
    knot().args(["render", thin.to_str().unwrap(), "-o", out.to_str().unwrap()]).args(COARSE).assert().code(2);
    assert!(!out.exists());
    knot()
        .args(["render", thin.to_str().unwrap(), "--material", "resin_sla", "-o", out.to_str().unwrap()])
        .args(COARSE)
        .assert()
        .success();
}

#[test]
fn flat_pendants_and_refusals() {
    let dir = tempfile::tempdir().unwrap();
    let plait = root().join("docs/spec/fixtures/1.0.0/plait-2x3/fixture.knot").display().to_string();
    let out = dir.path().join("p.3mf");
    let v = json_of(&[
        "--json",
        "render",
        &plait,
        "--section",
        "d",
        "-o",
        out.to_str().unwrap(),
        "--mesh-resolution",
        "0.4",
    ]);
    assert_eq!(v["body"]["solid"]["surface"], "flat");
    assert_eq!(v["body"]["solid"]["section"], "d");
    assert_eq!(v["body"]["solid"]["manifold"], true);
    // A ring size needs a cylinder Source.
    knot()
        .args(["render", &plait, "--ring", "ISO:54", "-o", out.to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicates::str::contains("cylinder Source"));
    // Mesh formats are Solid.
    knot().args(["render", &plait, "--purpose", "print", "--format", "stl", "-o", "x.stl"]).assert().code(1);
    knot().args(["render", &plait, "--ring", "ISO:0.5", "-o", "x.3mf"]).assert().code(1);
}
