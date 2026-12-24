//! `knotwork render --purpose chart`: the bookmark fixture's
//! dimensions, word charts, knitting gauge, bead modes, refusals.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn bookmark() -> String {
    root().join("docs/spec/fixtures/1.0.0/chart-14ct-bookmark/fixture.knot").display().to_string()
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

#[test]
fn bookmark_pdf_matches_the_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let pdf = dir.path().join("b.pdf");
    let v = json_of(&[
        "--json",
        "render",
        &bookmark(),
        "--purpose",
        "chart",
        "--material",
        "aida_14",
        "-o",
        pdf.to_str().unwrap(),
    ]);
    let expect: Value = serde_json::from_slice(
        &std::fs::read(root().join("docs/spec/fixtures/1.0.0/chart-14ct-bookmark/fixture.chart.json")).unwrap(),
    )
    .unwrap();
    let c = &v["body"]["chart"];
    assert_eq!(c["cols"], expect["cols_st"]);
    assert_eq!(c["rows"], expect["rows_st"]);
    assert_eq!(c["finished_mm"], expect["finished_mm"]);
    assert_eq!(c["fabric_cut_mm"], expect["fabric_cut_mm"]);
    assert_eq!(c["legend"].as_array().unwrap().len() as u64, expect["legend_rows"].as_u64().unwrap());
    assert_eq!(c["legend"][0]["thread"]["brand"], "DMC");
    assert_eq!(v["body"]["profile"], "chart_pdf");
    assert_eq!(v["body"]["report"]["ok"], true);
    let bytes = std::fs::read(&pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF"));
    // Deterministic.
    let again = dir.path().join("c.pdf");
    knot().args(["render", &bookmark(), "--purpose", "chart", "-o", again.to_str().unwrap()]).assert().success();
    assert_eq!(bytes, std::fs::read(&again).unwrap());
}

#[test]
fn word_charts_and_modes() {
    for mode in ["cross", "knit", "bead-peyote", "bead-brick", "bead-loom"] {
        let out = knot()
            .args(["render", &bookmark(), "--purpose", "chart", "--mode", mode, "--format", "txt", "-o", "-"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let text = String::from_utf8(out).unwrap();
        let rows = knotwork_fab::parse_word_chart(&text).unwrap();
        assert!(!rows.is_empty(), "{mode}");
        let width = rows[0].1.len();
        assert!(rows.iter().all(|(_, k)| k.len() == width), "{mode}: ragged rows");
        assert_eq!(width, 18, "{mode}");
    }
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("k.svg");
    let v = json_of(&[
        "--json",
        "render",
        &bookmark(),
        "--purpose",
        "chart",
        "--mode",
        "knit",
        "--gauge",
        "22x30",
        "-o",
        svg.to_str().unwrap(),
    ]);
    // 12 cells × 6 stitches × 30/22 = 98.2 → 98 rows.
    assert_eq!(v["body"]["chart"]["rows"], 98);
    assert_eq!(v["body"]["chart"]["mode"], "knit");
    assert_eq!(v["body"]["material"], Value::Null);
}

#[test]
fn png_and_svg_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("c.png");
    knot()
        .args([
            "render",
            &bookmark(),
            "--purpose",
            "chart",
            "--mode",
            "bead-loom",
            "-o",
            png.to_str().unwrap(),
            "--dpi",
            "96",
        ])
        .assert()
        .success();
    assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
    let out = knot()
        .args(["render", &bookmark(), "--purpose", "chart", "--format", "svg", "-o", "-"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert!(String::from_utf8(out).unwrap().starts_with("<svg"));
}

#[test]
fn refusals() {
    // txt needs the chart Purpose.
    knot().args(["render", &bookmark(), "--format", "txt", "-o", "-"]).assert().code(1);
    // A non-fabric Material.
    knot().args(["render", &bookmark(), "--purpose", "chart", "--material", "pet_190", "-o", "-"]).assert().code(1);
    // A non-Grid Source.
    let tri = root().join("docs/spec/fixtures/1.0.0/free-triangle-trefoil/fixture.knot");
    knot().args(["render", tri.to_str().unwrap(), "--purpose", "chart", "--format", "txt", "-o", "-"]).assert().code(2);
    // Bad stitch counts and gauges are usage errors.
    knot().args(["render", &bookmark(), "--purpose", "chart", "--stitches", "3,2,1", "-o", "-"]).assert().code(1);
    knot()
        .args(["render", &bookmark(), "--purpose", "chart", "--mode", "knit", "--gauge", "0x30", "-o", "-"])
        .assert()
        .code(1);
    // dxf is not a chart format.
    knot().args(["render", &bookmark(), "--purpose", "chart", "--format", "dxf", "-o", "/dev/null"]).assert().code(1);
}
