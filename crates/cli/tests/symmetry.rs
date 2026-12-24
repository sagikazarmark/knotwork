//! `knotwork analyze --symmetry`.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

#[test]
fn grid_classes_and_weave_effects() {
    let j = json_of(&["--json", "analyze", "--symmetry", "docs/spec/fixtures/1.0.0/mirror-4x4/fixture.knot"]);
    assert_eq!(
        j["body"]["symmetry"],
        json!({ "break_set": "mirror_h", "ops": [ { "op": "mirror_h", "weave": "turned_over" } ], "frieze": null })
    );
    let j = json_of(&["--json", "analyze", "--symmetry", "docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot"]);
    assert_eq!(j["body"]["symmetry"]["break_set"], "full");
    assert_eq!(j["body"]["symmetry"]["ops"][0], json!({ "op": "rot90", "weave": "exact" }));
    let j = json_of(&["--json", "analyze", "packs/knotwork-default/templates/allen-3.knot"]);
    assert!(j["body"].get("symmetry").is_none(), "only with --symmetry");
    let out = knot()
        .args(["analyze", "--symmetry", "packs/knotwork-default/templates/allen-6.knot"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("symmetry   mirror_hv: rot180 exact, mirror_h turned over, mirror_v turned over"), "{text}");
}

#[test]
fn border_friezes() {
    let j = json_of(&["--json", "analyze", "--symmetry", "docs/spec/fixtures/1.2.0/border-straight-12u/fixture.knot"]);
    assert_eq!(
        j["body"]["symmetry"],
        json!({ "break_set": null, "ops": [], "frieze": { "class": "p2mm", "conway": "spinning jump", "period_cells": 2 } })
    );
    let out = knot()
        .args(["analyze", "--symmetry", "docs/spec/fixtures/1.1.0/hex-2/fixture.knot"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert!(String::from_utf8(out).unwrap().contains("symmetry   n/a"));
}
