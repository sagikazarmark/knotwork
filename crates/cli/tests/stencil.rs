//! `knotwork render` / `knotwork check` for the Cut stencil Purpose: the stencil fixtures' goldens (`fixture.report.json`,
//! `fixture.svg`; `KNOTWORK_BLESS=1` rewrites them), exit codes, `--force`,
//! `--report`, DXF, two-layer sets, mat sections and the Stencil preview.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Repository-relative, so the report's `document` is the same everywhere.
fn fixture(name: &str) -> String {
    format!("docs/spec/fixtures/1.0.0/{name}/fixture.knot")
}

fn knot() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root());
    c
}

fn bless() -> bool {
    std::env::var_os("KNOTWORK_BLESS").is_some()
}

fn golden(path: &Path, actual: &str) {
    if bless() {
        std::fs::write(path, actual).unwrap();
        return;
    }
    let expected =
        std::fs::read_to_string(path).unwrap_or_else(|_| panic!("{} missing (KNOTWORK_BLESS=1)", path.display()));
    assert_eq!(actual, expected, "{} differs (KNOTWORK_BLESS=1 to accept)", path.display());
}

const FIXTURES: [(&str, &str, &str); 2] = [
    ("stencil-plait-4x4-pet190", "silhouette_svg", "pet_190"),
    ("stencil-plait-4x4-pet360", "cricut_12x12", "pet_360"),
];

/// The knot-report golden and the stencil SVG golden of each
/// stencil fixture; `knotwork check` reads the Document's fabrication block and
/// exits 0.
#[test]
fn stencil_fixture_goldens() {
    let dir = tempfile::tempdir().unwrap();
    for (name, profile, material) in FIXTURES {
        let report = dir.path().join(format!("{name}.report.json"));
        knot().args(["check", &fixture(name), "--report", report.to_str().unwrap()]).assert().success();
        let text = std::fs::read_to_string(&report).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["format"], "knot-report");
        assert_eq!(v["purpose"], "cut_stencil");
        assert_eq!(v["profile"], profile);
        assert_eq!(v["material"], material);
        assert_eq!(v["ok"], true);
        assert_eq!(v["summary"]["islands"], 0);
        assert!(v["summary"]["min_bridge_mm"].as_f64().unwrap() >= 1.5);
        let fdir = root().join("docs/spec/fixtures/1.0.0").join(name);
        golden(&fdir.join("fixture.report.json"), &text);
        let svg = dir.path().join(format!("{name}.svg"));
        knot()
            .args(["render", &fixture(name), "--purpose", "stencil", "--profile", profile, "--material", material])
            .args(["-o", svg.to_str().unwrap()])
            .assert()
            .success();
        let s = std::fs::read_to_string(&svg).unwrap();
        assert!(s.contains("mm\" height=\"") && s.contains("viewBox=\"0 0 "));
        for bad in ["<metadata", "<!--", "<text", "transform=", "<clipPath"] {
            assert!(!s.contains(bad), "{name}: {bad}");
        }
        golden(&fdir.join("fixture.svg"), &s);
        if material == "pet_190" {
            let dxf = dir.path().join(format!("{name}.dxf"));
            knot()
                .args(["render", &fixture(name), "--purpose", "stencil", "--profile", "silhouette_dxf"])
                .args(["--material", material, "--format", "dxf", "-o", dxf.to_str().unwrap()])
                .assert()
                .success();
            golden(&fdir.join("fixture.silhouette.dxf"), &std::fs::read_to_string(&dxf).unwrap());
        }
    }
}

#[test]
fn check_exit_codes_force_and_report() {
    let dir = tempfile::tempdir().unwrap();
    // 4 mm cells: 0.78 mm Bridges fail pet_190's 1.5 mm → exit 2; --force → 0.
    let narrow = ["check", &fixture("stencil-plait-4x4-pet190"), "--cell", "4"];
    let out = knot().args(narrow).assert().code(2).get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("C02") && text.contains("scale_to_legal"), "{text}");
    let report = dir.path().join("r.json");
    knot().args(narrow).args(["--force", "--report", report.to_str().unwrap()]).assert().success();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).unwrap();
    assert_eq!((v["ok"].as_bool(), v["forced"].as_bool()), (Some(false), Some(true)));
    assert!(v["summary"]["scale_to_legal"].as_f64().unwrap() > 1.8, "{v:#}");
    // render: blocked → exit 2, nothing written; --force writes with a forced report.
    let svg = dir.path().join("x.svg");
    knot()
        .args(["render", &fixture("stencil-plait-4x4-pet190"), "--purpose", "stencil", "--profile", "silhouette_svg"])
        .args(["--material", "pet_190", "--cell", "4", "-o", svg.to_str().unwrap()])
        .assert()
        .code(2);
    assert!(!svg.exists());
    let rep = dir.path().join("x.json");
    knot()
        .args(["render", &fixture("stencil-plait-4x4-pet190"), "--purpose", "stencil", "--profile", "silhouette_svg"])
        .args(["--material", "pet_190", "--cell", "4", "--force", "--report", rep.to_str().unwrap()])
        .args(["-o", svg.to_str().unwrap()])
        .assert()
        .success();
    assert!(svg.exists());
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&rep).unwrap()).unwrap();
    assert_eq!(v["forced"], true);
}

#[test]
fn render_dxf_two_layer_mat_tiles_and_preview() {
    let dir = tempfile::tempdir().unwrap();
    let f = fixture("stencil-plait-4x4-pet190");
    let dxf = dir.path().join("s.dxf");
    knot()
        .args(["render", &f, "--purpose", "stencil", "--profile", "silhouette_dxf", "--material", "pet_190"])
        .args(["--format", "dxf", "-o", dxf.to_str().unwrap()])
        .assert()
        .success();
    let d = std::fs::read_to_string(&dxf).unwrap();
    assert!(d.contains("AC1012") && d.contains("$INSUNITS\n 70\n4"));
    // Two-layer set: OUT_overs and OUT_unders beside OUT.
    let svg = dir.path().join("two.svg");
    let out = knot()
        .args(["--json", "render", &f, "--purpose", "stencil", "--profile", "silhouette_svg", "--material", "pet_190"])
        .args(["--two-layer", "--pencil-offset", "0", "-o", svg.to_str().unwrap()])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["body"]["parts"].as_array().unwrap().len(), 2, "{v:#}");
    assert!(dir.path().join("two_overs.svg").exists() && dir.path().join("two_unders.svg").exists());
    // Mat sections: a 70 × 3 border at 10 mm on the 12 × 12 in Cricut mat.
    let big = dir.path().join("big.svg");
    let border = dir.path().join("border.knot");
    knot()
        .args(["random", "--seed", "1", "--grid", "70x3", "--density", "0", "-o", border.to_str().unwrap()])
        .assert()
        .success();
    knot()
        .args(["render", border.to_str().unwrap(), "--purpose", "stencil", "--profile", "cricut_12x12"])
        .args(["--material", "pet_190", "--mat-tiles", "--repeat", "40", "-o", big.to_str().unwrap()])
        .assert()
        .success();
    assert!(dir.path().join("big_s01.svg").exists() && dir.path().join("big_s03.svg").exists());
    // Without --mat-tiles it does not fit: exit 2 (C05).
    knot()
        .args(["render", border.to_str().unwrap(), "--purpose", "stencil", "--profile", "cricut_12x12"])
        .args(["--material", "pet_190", "-o", big.to_str().unwrap()])
        .assert()
        .code(2);
    // Stencil preview as png.
    let png = dir.path().join("p.png");
    knot()
        .args(["render", &f, "--purpose", "stencil", "--material", "pet_190", "--view", "stencil", "--dpi", "96"])
        .args(["-o", png.to_str().unwrap()])
        .assert()
        .success();
    assert_eq!(&std::fs::read(&png).unwrap()[1..4], b"PNG");
    // The preview view needs the stencil Purpose.
    knot()
        .args(["render", &f, "--purpose", "print", "--view", "stencil", "-o", png.to_str().unwrap()])
        .assert()
        .code(1);
}
