//! End-to-end tests of `knotwork worksheet` and of the Print
//! box wrap and depth annotations of `knotwork render`.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> String {
    root().join("docs/spec/fixtures/1.0.0").join(name).join("fixture.knot").display().to_string()
}

fn knot() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root());
    c
}

fn json_of(args: &[&str]) -> Value {
    let out = knot().args(args).assert().success().get_output().stdout.clone();
    serde_json::from_slice(&out).expect("stdout is one JSON document")
}

fn tmp(dir: &tempfile::TempDir, name: &str) -> String {
    dir.path().join(name).display().to_string()
}

#[test]
fn worksheet_levels_answer_key_and_sets() {
    let dir = tempfile::tempdir().unwrap();
    let out = tmp(&dir, "w.pdf");
    let j = json_of(&["--json", "worksheet", "--grid", "5x7", "--level", "2", "--answer-key", "-o", &out]);
    assert_eq!(j["schema"], "knot.worksheet/1");
    assert_eq!(j["body"]["pages"], 2);
    assert_eq!(j["body"]["levels"], serde_json::json!([2]));
    assert_eq!(j["body"]["report"]["profile"], "worksheet");
    assert!(std::fs::read(&out).unwrap().starts_with(b"%PDF"));
    // A set: 3 pupil pages, plus 3 answer keys.
    let j = json_of(&["--json", "worksheet", "--grid", "4x6", "--set", "-o", &out]);
    assert_eq!(j["body"]["pages"], 3);
    let j = json_of(&["--json", "worksheet", "--grid", "4x6", "--set", "--answer-key", "-o", &out]);
    assert_eq!(j["body"]["pages"], 6);
    assert_eq!(j["body"]["levels"], serde_json::json!([1, 2, 3]));
    // A Design with Breaks, two languages, Letter, dyslexia preset.
    let j = json_of(&[
        "--json",
        "worksheet",
        &fixture("frame-5x7-breaks"),
        "--level",
        "3",
        "--lang",
        "hu,en",
        "--paper",
        "letter",
        "--dyslexia",
        "--answer-key",
        "-o",
        &out,
    ]);
    assert_eq!(j["body"]["lang"], serde_json::json!(["hu", "en"]));
    assert_eq!(j["body"]["paper"]["id"], "letter");
    assert_eq!(j["body"]["pages"], 2);
    // Welsh with English underneath, and every other language.
    let j = json_of(&["--json", "worksheet", "--grid", "5x7", "--set", "--answer-key", "--lang", "cy,en", "-o", &out]);
    assert_eq!(j["body"]["lang"], serde_json::json!(["cy", "en"]));
    assert_eq!(j["body"]["pages"], 6);
    for lang in ["de", "es", "fr", "it", "en,cy"] {
        let j = json_of(&[
            "--json",
            "worksheet",
            "--grid",
            "4x6",
            "--level",
            "3",
            "--answer-key",
            "--lang",
            lang,
            "-o",
            &out,
        ]);
        assert_eq!(j["body"]["pages"], 2, "{lang}");
    }
}

#[test]
fn worksheet_is_deterministic() {
    let a = knot().args(["worksheet", "--grid", "5x7", "--level", "3", "--answer-key", "-o", "-"]).assert().success();
    let b = knot().args(["worksheet", "--grid", "5x7", "--level", "3", "--answer-key", "-o", "-"]).assert().success();
    assert_eq!(a.get_output().stdout, b.get_output().stdout);
}

#[test]
fn worksheet_refusals() {
    // Too large at this pitch: exit 2 with the maximum.
    knot()
        .args(["worksheet", "--grid", "30x7", "-o", "-"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("at most 18 ×"));
    knot()
        .args(["worksheet", "--grid", "4x4", "--pitch", "30", "-o", "-"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("5 to 25 mm"));
    // Usage: no source, both a level and --set, three languages.
    knot().args(["worksheet", "-o", "-"]).assert().code(1);
    knot().args(["worksheet", "--grid", "3x3", "--set", "--level", "2", "-o", "-"]).assert().code(1);
    knot().args(["worksheet", "--grid", "3x3", "--lang", "en,hu,en", "-o", "-"]).assert().code(1);
    // A Free graph is not a Grid.
    knot().args(["worksheet", &fixture("free-triangle-trefoil"), "-o", "-"]).assert().code(2);
}

#[test]
fn render_box_wrap_and_depth_annotations() {
    let dir = tempfile::tempdir().unwrap();
    let border = tmp(&dir, "border.knot");
    knot().args(["random", "--seed", "1", "--grid", "20x2", "--density", "0", "-o", &border]).assert().success();
    let out = tmp(&dir, "box.pdf");
    // 20 cells at 10 mm = 200 mm = 2·(60 + 40): no length warning.
    let j = json_of(&[
        "--json",
        "render",
        &border,
        "--cell",
        "10",
        "--box-wrap",
        "60x40x25",
        "--purpose",
        "print",
        "-o",
        &out,
    ]);
    assert_eq!(j["body"]["pages"], 1);
    let issues = j["body"]["report"]["issues"].as_array().unwrap();
    assert!(!issues.iter().any(|i| i["message_id"] == "box-wrap-perimeter"), "{issues:?}");
    assert!(j["body"]["report"]["notes"].as_array().unwrap().iter().any(|n| n == "fab-note-box-wrap"));
    // Strips on a transfer sheet with depth annotations; a wrong box warns.
    let j = json_of(&[
        "--json",
        "render",
        &border,
        "--cell",
        "10",
        "--purpose",
        "transfer",
        "--box-wrap",
        "70x40x25mm",
        "--box-layout",
        "strips",
        "--depth-annotations",
        "60,strand",
        "-o",
        &out,
    ]);
    let issues = j["body"]["report"]["issues"].as_array().unwrap();
    assert!(issues.iter().any(|i| i["message_id"] == "box-wrap-perimeter"), "{issues:?}");
    // Depth annotations alone on a print.
    knot()
        .args(["render", &border, "--purpose", "print", "--depth-annotations", "90,crossing", "-o", &out])
        .assert()
        .success();
    // Print-only flags elsewhere are usage errors.
    knot().args(["render", &border, "--depth-annotations", "60", "-o", &tmp(&dir, "x.svg")]).assert().code(1);
    knot().args(["render", &border, "--box-wrap", "60x40", "-o", &out]).assert().code(1);
    knot().args(["render", &border, "--depth-annotations", "60,edge", "-o", &out]).assert().code(1);
    knot().args(["render", &border, "--box-layout", "strips", "-o", &out]).assert().code(1);
}
