//! End-to-end tests of `knotwork pack validate|list|thumbs`.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;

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

/// A small pack: one Template from a fixture, one lesson flow, an unknown file.
fn small_pack(dir: &Path) {
    fs::create_dir_all(dir.join("templates")).unwrap();
    fs::create_dir_all(dir.join("lessons")).unwrap();
    fs::write(
        dir.join("pack.json"),
        r#"{ "format": "knot-pack", "format_version": "1.0.0", "id": "acme.small", "name": "Small", "version": "1.0.0", "licence": "CC0-1.0" }"#,
    )
    .unwrap();
    fs::copy(root().join("docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot"), dir.join("templates/solomon.knot"))
        .unwrap();
    fs::write(dir.join("lessons/one.lesson.json"), r#"{ "id": "acme.one", "title_id": "t", "steps": [] }"#).unwrap();
    fs::write(dir.join("notes.txt"), "scratch").unwrap();
    fs::write(dir.join(".DS_Store"), "x").unwrap();
}

#[test]
fn list_and_thumbs_on_a_small_pack() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("small");
    small_pack(&dir);
    let d = dir.display().to_string();

    let j = json_of(&["--json", "pack", "list", &d]);
    assert_eq!(j["schema"], "knot.pack.list/1");
    assert_eq!(j["body"]["pack"]["id"], "acme.small");
    assert_eq!(j["body"]["pack"]["extras"], serde_json::json!(["notes.txt"]), "dot files are skipped");
    let ids: Vec<&str> = j["body"]["items"].as_array().unwrap().iter().map(|i| i["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["acme.small.solomon", "acme.one"]);

    let out = knot().args(["pack", "list", &d]).assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("template  acme.small.solomon"), "{text}");

    let j = json_of(&["--json", "pack", "thumbs", &d]);
    assert_eq!(j["schema"], "knot.pack.thumbs/1");
    assert_eq!(j["body"]["written"][0]["file"], "thumbs/solomon.svg");
    let svg = fs::read_to_string(dir.join("thumbs/solomon.svg")).unwrap();
    assert!(svg.starts_with("<svg") && svg.contains("<path"), "{svg}");
    // Thumbnails are part of the pack now, not extras.
    let j = json_of(&["--json", "pack", "list", &d]);
    assert_eq!(j["body"]["pack"]["extras"], serde_json::json!(["notes.txt"]));
}

#[test]
fn unreadable_packs_exit_3() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path().display().to_string();
    knot().args(["pack", "validate", &d]).assert().code(3);
    knot().args(["pack", "list", "no/such/folder"]).assert().code(3);
    fs::write(
        tmp.path().join("pack.json"),
        r#"{ "format": "knot-pack", "format_version": "1.0.0", "id": "acme.dup", "name": "", "version": "1" }"#,
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join("lessons")).unwrap();
    for f in ["a", "b"] {
        fs::write(
            tmp.path().join(format!("lessons/{f}.lesson.json")),
            r#"{ "id": "acme.same", "title_id": "t", "steps": [] }"#,
        )
        .unwrap();
    }
    let out = knot().args(["pack", "validate", &d]).assert().code(3).get_output().stderr.clone();
    assert!(String::from_utf8(out).unwrap().contains("duplicate id \"acme.same\""));
}

#[test]
fn the_default_pack_validates() {
    let j = json_of(&["--json", "pack", "validate", "packs/knotwork-default"]);
    assert_eq!(j["schema"], "knot.pack.validate/1");
    assert_eq!(j["body"]["ok"], true);
    assert_eq!(j["body"]["issues"], serde_json::json!([]));
    assert_eq!(j["body"]["pack"]["id"], "knot.default");
    let j = json_of(&["--json", "pack", "list", "packs/knotwork-default"]);
    let items = j["body"]["items"].as_array().unwrap();
    let allen3 = items.iter().find(|i| i["id"] == "knot.allen.3").unwrap();
    assert_eq!((allen3["repeat"].as_u64(), allen3["unverified"].as_bool()), (Some(3), Some(false)));
    let govan = items.iter().find(|i| i["id"] == "knot.corpus.govan-stones-panel").unwrap();
    assert_eq!(govan["confidence"], "schematic");
    assert_eq!(items.iter().filter(|i| i["kind"] == "exercise").count(), 7);
}

#[test]
fn issues_exit_2() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("small");
    small_pack(&dir);
    let out = knot()
        .args(["--json", "pack", "validate", &dir.display().to_string()])
        .assert()
        .code(2)
        .get_output()
        .stdout
        .clone();
    let j: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(j["error"]["code"], "pack_invalid");
    let codes: Vec<&str> =
        j["error"]["details"]["issues"].as_array().unwrap().iter().map(|i| i["code"].as_str().unwrap()).collect();
    assert_eq!(codes, ["message-missing", "template-not-flagged", "lesson-empty"]);
}
