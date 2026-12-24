//! `knotwork analyze`, `render` and `fit` on Borders, Capsules and the Terminations
//! library (format 1.2 fixtures under `docs/spec/fixtures/1.2.0/`).

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(version: &str, name: &str) -> String {
    root().join("docs/spec/fixtures").join(version).join(name).join("fixture.knot").display().to_string()
}

fn knot() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root());
    c
}

fn body(args: &[&str]) -> Value {
    let out = knot().arg("--json").args(args).assert().success().get_output().stdout.clone();
    serde_json::from_slice::<Value>(&out).unwrap()["body"].clone()
}

#[test]
fn analyze_reports_the_border() {
    let b = body(&["analyze", &fixture("1.2.0", "border-straight-12u")]);
    let d = &b["design"];
    assert_eq!(d["kind"], json!("border"));
    assert_eq!(d["path"], json!("straight"));
    assert_eq!(d["repeats"], json!(12));
    assert_eq!(d["corners"], json!(0));
    assert_eq!(d["unit"], json!({ "cols": 2, "rows": 2, "breaks": 1 }));
    assert_eq!(d["stretch_pct"], json!(0.0));
    assert_eq!(b["knot"]["validity"], json!("alternating"));
    let b = body(&["analyze", &fixture("1.2.0", "border-rect-corners")]);
    assert_eq!(b["design"]["corners"], json!(4));
    assert_eq!(b["design"]["corner"], json!("unit"));
    assert_eq!(b["design"]["runs"].as_array().unwrap().len(), 4);
    assert_eq!(b["knot"]["strands"], json!(1));
}

#[test]
fn analyze_reports_capsules_and_terminations() {
    let b = body(&["analyze", &fixture("1.2.0", "capsule-placed")]);
    assert_eq!(b["design"]["capsules"], json!({ "placements": 2, "library": 1, "reversing": true }));
    assert_eq!(b["knot"]["validity"], json!("alternating"));
    let b = body(&["analyze", &fixture("1.0.0", "terminations-loop-merge")]);
    assert_eq!(b["knot"]["open_strands"], json!(2));
    let human =
        knot().args(["analyze", &fixture("1.2.0", "capsule-placed")]).assert().success().get_output().stdout.clone();
    assert!(String::from_utf8(human).unwrap().contains("capsules   2 placed from a library of 1"));
}

#[test]
fn render_borders_and_capsules() {
    let dir = tempfile::tempdir().unwrap();
    for (v, name) in [("1.2.0", "border-straight-12u"), ("1.2.0", "border-rect-corners"), ("1.2.0", "capsule-placed")] {
        let out = dir.path().join(format!("{name}.svg"));
        knot().args(["render", &fixture(v, name), "-o", out.to_str().unwrap()]).assert().success();
        let svg = std::fs::read_to_string(&out).unwrap();
        assert!(svg.contains("<path"), "{name}");
    }
    // The 300 mm Border renders about 300 mm long (the turn-backs stop short of the path ends).
    let out =
        body(&["render", &fixture("1.2.0", "border-straight-12u"), "-o", dir.path().join("b.svg").to_str().unwrap()]);
    let w = out["size_mm"][0].as_f64().unwrap();
    assert!((w - 300.0).abs() < 2.0, "{w}");
    assert_eq!(out["cell_mm"], json!(12.5));
}

#[test]
fn fit_candidates_for_300_mm() {
    // border-straight-12u: 300 mm of 25 mm Units is exactly 12.
    let b = body(&["fit", &fixture("1.2.0", "border-straight-12u"), "--length", "300mm"]);
    assert_eq!(b["unit"], json!({ "cells": 2, "nominal_mm": 25.0, "cell_mm": 12.5 }));
    assert_eq!(b["fits"][0]["repeats"], json!(12));
    assert_eq!(b["fits"][0]["cell_mm"], json!(12.5));
    assert_eq!(b["fits"][0]["stretch_pct"], json!(0.0));
    assert_eq!(b["candidates"][0], json!({ "repeats": 12, "stretch": 0.0, "spacer_cells": 0.0, "corner_count": 0 }));
    // A bare Unit length: 305 mm stretches 12 Units by 1.7 %.
    let b = body(&["fit", "--length", "305mm", "--unit", "25mm"]);
    assert_eq!(b["fits"][0]["repeats"], json!(12));
    assert_eq!(b["fits"][0]["stretch_pct"], json!(1.7));
    // Spacer keeps 25 mm Units and leaves 5 mm; exact finds nothing for 305 mm.
    let b = body(&["fit", "--length", "305mm", "--unit", "25mm", "--policy", "spacer"]);
    assert_eq!(b["fits"][0]["spacer_mm"], json!(5.0));
    let b = body(&["fit", "--length", "305mm", "--unit", "25mm", "--policy", "exact"]);
    assert_eq!(b["fits"], json!([]));
    // Exclusions shorten the usable length.
    let b = body(&["fit", "--length", "340mm", "--unit", "25mm", "--exclude", "40mm"]);
    assert_eq!(b["usable_mm"], json!(300.0));
    assert_eq!(b["fits"][0]["repeats"], json!(12));
    // A rectangle Border reports its Corner units.
    let b = body(&["fit", &fixture("1.2.0", "border-rect-corners"), "--length", "1200mm"]);
    assert_eq!(b["corners"]["count"], json!(4));
    assert!(!b["fits"].as_array().unwrap().is_empty());
    // Errors: no Unit, not a Border.
    knot().args(["fit", "--length", "300mm"]).assert().code(1);
    knot().args(["fit", &fixture("1.0.0", "plait-2x3"), "--length", "300mm"]).assert().code(1);
}
