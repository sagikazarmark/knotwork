//! `knotwork analyze`, `render` and `convert` on the format 1.1 Source kinds (Polar and
//! lattice fixtures under `docs/spec/fixtures/1.1.0/`).

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> String {
    root().join("docs/spec/fixtures/1.1.0").join(name).join("fixture.knot").display().to_string()
}

fn knot() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root());
    c
}

fn analyze(name: &str) -> Value {
    let out = knot().args(["--json", "analyze", &fixture(name)]).assert().success().get_output().stdout.clone();
    serde_json::from_slice::<Value>(&out).unwrap()["body"].clone()
}

#[test]
fn analyze_reports_the_annulus_theorem() {
    let b = analyze("annulus-1.5x3-borromean");
    assert_eq!(
        b["design"],
        json!({ "kind": "polar", "shape": "annulus", "sectors": 3, "rings": 1.5, "breaks": 0, "masks": 0 })
    );
    assert_eq!(b["knot"]["strands"], json!(3));
    assert_eq!(
        b["knot"]["gcd"],
        json!({ "theorem": "annulus", "rings": 1.5, "sectors": 3, "gcd": 3, "predicted_strands": 3, "matches": true })
    );
    assert_eq!(b["knot"]["euler_ok"], json!(true));
    let b = analyze("triangle-4");
    assert_eq!(b["design"]["lattice"], json!("tri"));
    assert_eq!(b["knot"]["gcd"]["predicted_strands"], json!(2));
    assert_eq!(b["knot"]["gcd"]["matches"], json!(true));
}

#[test]
fn analyze_on_the_torus() {
    let b = analyze("torus-4x4");
    assert_eq!(b["design"]["lattice"], json!("torus"));
    assert_eq!(b["knot"]["validity"], json!("alternating"));
    assert_eq!(b["knot"]["strands"], json!(8));
    assert_eq!(b["knot"]["euler_ok"], Value::Null);
    let lens: Vec<f64> =
        b["knot"]["strand_list"].as_array().unwrap().iter().map(|s| s["length_mm"].as_f64().unwrap()).collect();
    assert!(lens.iter().all(|l| *l > 0.0), "every torus Strand has a drawn length: {lens:?}");
}

#[test]
fn render_and_convert_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["annulus-1x3-trefoil", "hex-2", "tilted-4x4", "torus-4x4"] {
        let svg = dir.path().join(format!("{name}.svg"));
        knot().args(["render", &fixture(name), "-o"]).arg(&svg).assert().success();
        let back = dir.path().join(format!("{name}.knot"));
        knot().arg("convert").arg(&svg).arg(&back).assert().success();
        assert_eq!(std::fs::read(&back).unwrap(), std::fs::read(fixture(name)).unwrap(), "{name}");
    }
    // The Construction sheet is a Grid view: not applicable to a Polar Scene.
    knot()
        .args(["render", &fixture("annulus-1x3-trefoil"), "--view", "construction", "-o"])
        .arg(dir.path().join("c.svg"))
        .assert()
        .code(2);
    // Compact codes stay Grid-only.
    knot().args(["compact", "encode", &fixture("annulus-1x3-trefoil")]).assert().code(2);
}
