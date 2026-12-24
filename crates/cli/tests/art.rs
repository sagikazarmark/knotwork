//! End-to-end tests of `knotwork glyphs list|show`, `--pack` glyphs in `render`,
//! and `knotwork fill`.

use std::fs;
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

/// A pack with one glyph: a box tail with a 2-unit neck pointing up.
fn glyph_pack(dir: &Path) {
    fs::create_dir_all(dir.join("heads")).unwrap();
    fs::write(
        dir.join("pack.json"),
        r#"{ "format": "knot-pack", "format_version": "1.0.0", "id": "acme.beasts", "name": "Beasts", "version": "1.0.0" }"#,
    )
    .unwrap();
    let g = json!({
        "format": "knot-glyph", "format_version": "1.0.0", "id": "acme.tails.box", "kind": "tail", "title": "Box",
        "neck": { "at": [5, 5], "direction": [0, -1], "width": 2 },
        "paths": ["M 4 5 L 4 1 L 6 1 L 6 5 Z"]
    });
    fs::write(dir.join("heads/box.json"), serde_json::to_vec_pretty(&g).unwrap()).unwrap();
}

/// A 3 × 2 strip with Zoomorph ends.
fn zoomorph_doc(dir: &Path, glyph: &str) -> PathBuf {
    let doc = json!({
        "format": "knot", "format_version": "1.2.0",
        "design": { "source": { "kind": "border", "path": { "kind": "straight", "length": 9 },
            "unit": { "inline": { "kind": "grid", "cols": 3, "rows": 2 } },
            "terminations": [{ "kind": "zoomorph", "glyph": glyph }, { "kind": "zoomorph", "glyph": glyph }] } },
        "style": {}
    });
    let p = dir.join("zoo.knot");
    fs::write(&p, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    p
}

#[test]
fn glyphs_list_and_show() {
    let j = json_of(&["--json", "glyphs", "list"]);
    assert_eq!(j["schema"], "knot.glyphs/1");
    let ids: Vec<&str> = j["body"]["glyphs"].as_array().unwrap().iter().map(|g| g["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["knot.feet.claw", "knot.heads.bird", "knot.heads.hound", "knot.heads.serpent", "knot.tails.fish"]);

    let tmp = tempfile::tempdir().unwrap();
    let svg = tmp.path().join("hound.svg");
    knot().args(["glyphs", "show", "knot.heads.hound;mirror", "-o"]).arg(&svg).assert().success();
    let text = fs::read_to_string(&svg).unwrap();
    assert!(text.starts_with("<svg") && text.contains("fill-rule=\"evenodd\"") && text.contains("knot.heads.hound"));
    let file = tmp.path().join("fish.json");
    knot().args(["glyphs", "show", "knot.tails.fish", "-o"]).arg(&file).assert().success();
    let g: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(g["format"], "knot-glyph");
    assert_eq!(g["kind"], "tail");

    let out = knot().args(["glyphs", "show", "acme.nobody"]).assert().failure().get_output().clone();
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn pack_glyphs_reach_render() {
    let tmp = tempfile::tempdir().unwrap();
    let pack = tmp.path().join("beasts");
    glyph_pack(&pack);
    let p = pack.display().to_string();
    let j = json_of(&["--json", "--pack", &p, "glyphs", "list"]);
    let mine: Vec<&Value> =
        j["body"]["glyphs"].as_array().unwrap().iter().filter(|g| g["id"] == "acme.tails.box").collect();
    assert_eq!(mine.len(), 1);
    assert!(mine[0]["from"].as_str().unwrap().starts_with("acme.beasts"));
    let items = json_of(&["--json", "pack", "list", &p]);
    assert_eq!(items["body"]["items"][0]["kind"], "glyph");

    let doc = zoomorph_doc(tmp.path(), "acme.tails.box");
    let out = tmp.path().join("zoo.svg");
    // Without the pack the glyph is missing: a warning, the ends drawn as points.
    let o = knot().args(["render"]).arg(&doc).arg("-o").arg(&out).assert().success().get_output().clone();
    assert!(String::from_utf8_lossy(&o.stderr).contains("acme.tails.box is not installed"));
    assert!(!fs::read_to_string(&out).unwrap().contains("glyph-1-start"));
    // With it, every end gets its glyph group.
    let o = knot().args(["--pack", &p, "render"]).arg(&doc).arg("-o").arg(&out).assert().success().get_output().clone();
    assert!(!String::from_utf8_lossy(&o.stderr).contains("not installed"));
    let svg = fs::read_to_string(&out).unwrap();
    assert!(svg.contains("id=\"glyph-1-start\"") && svg.contains("glyph-1-end"), "{svg}");
}

#[test]
fn fill_from_svg_and_points() {
    let tmp = tempfile::tempdir().unwrap();
    let svg = tmp.path().join("heart.svg");
    fs::write(
        &svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="90mm" viewBox="0 0 100 90">
  <path d="M 50 85 C 20 65 0 45 5 25 C 10 5 40 0 50 20 C 60 0 90 5 95 25 C 100 45 80 65 50 85 Z"/></svg>"#,
    )
    .unwrap();
    let out = tmp.path().join("heart.knot");
    let j = json_of(&[
        "--json",
        "fill",
        "--outline",
        svg.to_str().unwrap(),
        "--spacing",
        "8mm",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(j["schema"], "knot.fill/1");
    assert_eq!(j["body"]["validity"], "alternating");
    assert!(j["body"]["vertices"].as_u64().unwrap() > 40);
    let a = json_of(&["--json", "analyze", out.to_str().unwrap()]);
    assert_eq!(a["body"]["knot"]["validity"], "alternating", "{a}");
    assert_eq!(a["body"]["knot"]["open_strands"], 0);
    assert_eq!(a["body"]["knot"]["euler_ok"], true);
    // Deterministic.
    let again = tmp.path().join("again.knot");
    knot().args(["fill", "--outline"]).arg(&svg).args(["--spacing", "8mm", "-o"]).arg(&again).assert().success();
    assert_eq!(fs::read(&out).unwrap(), fs::read(&again).unwrap());

    let pts = tmp.path().join("l.json");
    fs::write(&pts, "[[0,0],[40,0],[40,80],[100,80],[100,120],[0,120]]").unwrap();
    let j = json_of(&[
        "--json",
        "fill",
        "--outline",
        pts.to_str().unwrap(),
        "--lattice",
        "hex",
        "-o",
        tmp.path().join("l.knot").to_str().unwrap(),
    ]);
    assert_eq!(j["body"]["lattice"], "hex");
    assert_eq!(j["body"]["validity"], "alternating");

    let bad = tmp.path().join("bad.json");
    fs::write(&bad, "[[0,0],[1,1]]").unwrap();
    let o = knot().args(["fill", "--outline"]).arg(&bad).assert().failure().get_output().clone();
    assert_eq!(o.status.code(), Some(3));
}
