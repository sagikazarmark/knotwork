//! End-to-end tests of the `knotwork` binary: help snapshots, exit codes,
//! goldens, determinism and round trips.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// SHA-256 of `knotwork random --seed 42 --grid 12x8 --density 0.3 -o -`
/// (identical on every platform; also the `random-seed-42-12x8` fixture).
const RANDOM_42_SHA256: &str = "a0cd9e319dee1490c9e099785a0e4dbbded3caf9bd7605b813afe5d2436cca19";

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

fn stdout_of(args: &[&str]) -> Vec<u8> {
    knot().args(args).assert().success().get_output().stdout.clone()
}

fn json_of(args: &[&str]) -> Value {
    serde_json::from_slice(&stdout_of(args)).expect("stdout is one JSON document")
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

// ───────────────────────────── help ─────────────────────────────

fn help(args: &[&str]) -> String {
    let out = knot().args(args).arg("--help").assert().success().get_output().stdout.clone();
    String::from_utf8(out).unwrap()
}

#[test]
fn help_snapshots() {
    let cmds: &[&[&str]] = &[
        &[],
        &["render"],
        &["convert"],
        &["random"],
        &["analyze"],
        &["fit"],
        &["check"],
        &["schema"],
        &["compact"],
        &["compact", "encode"],
        &["compact", "decode"],
        &["presets"],
        &["presets", "list"],
        &["presets", "show"],
        &["import"],
        &["batch"],
        &["nest"],
        &["watch"],
        &["worksheet"],
        &["pack"],
        &["pack", "validate"],
        &["pack", "list"],
        &["pack", "thumbs"],
        &["pack", "new"],
        &["pack", "build"],
        &["pack", "info"],
        &["pack", "install"],
        &["pack", "uninstall"],
        &["glyphs"],
        &["glyphs", "show"],
        &["fill"],
    ];
    for c in cmds {
        let name = if c.is_empty() { "knotwork".to_string() } else { format!("knotwork-{}", c.join("-")) };
        insta::assert_snapshot!(name, help(c));
    }
}

#[test]
fn version_lists_crates_document_range_and_prng() {
    knot()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("knotwork-core").and(predicate::str::contains("prng: chacha8")))
        .stdout(predicate::str::contains(format!(
            "document format {} through {}",
            knotwork_format::FORMAT_VERSION,
            knotwork_format::FORMAT_VERSION_SUPPORTED
        )));
}

// ───────────────────────────── exit codes ─────────────────────────────

#[test]
fn exit_1_unknown_flag() {
    knot().args(["render", "--no-such-flag"]).assert().code(1);
}

#[test]
fn exit_1_unitless_size() {
    knot()
        .args(["render", &fixture("plait-2x3"), "--size", "89"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("no unit"));
}

#[test]
fn exit_1_px_size_needs_png() {
    knot().args(["render", &fixture("plait-2x3"), "--size", "512px", "-o", "-"]).assert().code(1);
}

#[test]
fn exit_1_missing_subcommand() {
    knot().assert().code(1);
}

#[test]
fn exit_3_missing_file() {
    knot().args(["render", "does-not-exist.knot"]).assert().code(3);
}

#[test]
fn exit_3_json_error_envelope() {
    let out = knot().args(["--json", "analyze", "does-not-exist.knot"]).assert().code(3).get_output().stdout.clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["schema"], "knot.error/1");
    assert_eq!(v["ok"], false);
    assert_eq!(v["exit"], 3);
    assert_eq!(v["error"]["code"], "input_not_found");
}

#[test]
fn exit_1_json_usage_envelope() {
    let out = knot().args(["render", "--bogus", "--json"]).assert().code(1).get_output().stdout.clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["exit"], 1);
}

#[test]
fn exit_2_compact_encode_free_graph() {
    knot()
        .args(["compact", "encode", &fixture("free-triangle-trefoil")])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("not a Grid Design"));
}

#[test]
fn exit_4_purpose_not_in_build() {
    // CNC writes svg: the layers, to stdout.
    knot()
        .args(["render", &fixture("plait-2x3"), "--purpose", "cnc"])
        .assert()
        .success()
        .stdout(predicate::str::contains("id=\"OUTLINE\"").and(predicate::str::contains("id=\"VCARVE\"")));
    // Solid writes meshes and Blender curves, not svg.
    knot().args(["render", &fixture("plait-2x3"), "--purpose", "solid"]).assert().code(1);
}

#[test]
fn exit_4_format_not_in_build() {
    knot().args(["render", &fixture("plait-2x3"), "--format", "glb"]).assert().code(4);
}

#[test]
fn exit_3_unbuildable_design() {
    knot().args(["analyze", &fixture("unknown-source-kind")]).assert().code(3);
}

#[test]
fn exit_2_validation_and_force() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("big.pdf");
    let out = out.to_str().unwrap();
    let args = ["render", &fixture("plait-20x20"), "--size", "600mm", "--format", "pdf", "-o", out];
    knot().args(args).assert().code(2);
    assert!(!Path::new(out).exists(), "nothing is written when blocked");
    let v: Value = serde_json::from_slice(
        &knot().args(args).args(["--force", "--json"]).assert().success().get_output().stdout.clone(),
    )
    .unwrap();
    assert_eq!(v["forced"], true);
    assert!(Path::new(out).exists());
}

// ───────────────────────────── render ─────────────────────────────

#[test]
fn render_plait_golden() {
    let svg = String::from_utf8(stdout_of(&["render", &fixture("plait-2x3"), "--no-embed", "-o", "-"])).unwrap();
    assert!(svg.contains("strand-0"));
    assert!(svg.contains("width=\"18.9mm\""), "mm units");
    let generator = concat!("Knotwork ", env!("CARGO_PKG_VERSION"));
    assert!(svg.contains(generator));
    let svg = svg.replace(generator, "Knotwork [version]");
    insta::assert_snapshot!("render-plait-2x3", svg);
}

#[test]
fn render_is_deterministic() {
    let args = ["render", &fixture("frame-5x7-breaks"), "-o", "-"];
    assert_eq!(stdout_of(&args), stdout_of(&args));
}

#[test]
fn skeleton_has_one_path_per_strand() {
    for (name, strands) in [("plait-2x3", 1), ("frame-5x7-breaks", 4), ("random-seed-42-12x8", 2)] {
        let svg = String::from_utf8(stdout_of(&[
            "render",
            &fixture(name),
            "--view",
            "skeleton",
            "--under-gap",
            "none",
            "--no-embed",
        ]))
        .unwrap();
        assert_eq!(svg.matches("<path").count(), strands, "{name}");
    }
}

fn svg_mm(svg: &str, attr: &str) -> f64 {
    let key = format!("{attr}=\"");
    let i = svg.find(&key).unwrap() + key.len();
    svg[i..].split("mm\"").next().unwrap().parse().unwrap()
}

#[test]
fn png_has_the_size_of_the_svg_at_dpi() {
    let svg = String::from_utf8(stdout_of(&["render", &fixture("plait-2x3"), "--no-embed"])).unwrap();
    let (w_mm, h_mm) = (svg_mm(&svg, "width"), svg_mm(&svg, "height"));
    let png = stdout_of(&["render", &fixture("plait-2x3"), "--format", "png", "--dpi", "96", "-o", "-"]);
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
    assert_eq!((w, h), ((w_mm / 25.4 * 96.0).round() as u32, (h_mm / 25.4 * 96.0).round() as u32));
}

#[test]
fn pdf_starts_with_header() {
    let pdf = stdout_of(&["render", &fixture("plait-2x3"), "--format", "pdf", "-o", "-"]);
    assert!(pdf.starts_with(b"%PDF"));
    let pdf = stdout_of(&["render", &fixture("plait-2x3"), "--purpose", "transfer", "--format", "pdf"]);
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn size_sets_the_longest_side() {
    // 3 rows: a 90 mm longest side is a 30 mm cell pitch.
    let sized = stdout_of(&["render", &fixture("plait-2x3"), "--size", "90mm", "--no-embed"]);
    let cell = stdout_of(&["render", &fixture("plait-2x3"), "--cell", "30", "--no-embed"]);
    assert_eq!(sized, cell);
    // Fit inside 40 × 90 mm: the 2 columns limit, 20 mm cells.
    let fit = stdout_of(&["render", &fixture("plait-2x3"), "--size", "40x90mm", "--no-embed"]);
    assert_eq!(fit, stdout_of(&["render", &fixture("plait-2x3"), "--cell", "20", "--no-embed"]));
    let inch = stdout_of(&["render", &fixture("plait-2x3"), "--size", "4in", "--no-embed"]);
    assert_eq!(inch, stdout_of(&["render", &fixture("plait-2x3"), "--size", "101.6mm", "--no-embed"]));
}

#[test]
fn gallery_artwork_matches_the_editable_downloads() {
    let gallery = root().join("site/patterns");
    for id in ["tidepool", "frame", "seal", "tile", "vine"] {
        let doc = format!("site/patterns/{id}.knot");
        let svg = format!("site/patterns/{id}.svg");
        let drawing = std::fs::read(root().join(&svg)).unwrap();
        let source = std::fs::read(root().join(&doc)).unwrap();
        assert_eq!(sha256(&stdout_of(&["render", &doc])), sha256(&drawing), "regenerate {svg} from {doc}");
        assert_eq!(stdout_of(&["convert", &svg, "-"]), source, "embedded document in {svg}");
    }
    let lines = stdout_of(&["render", "site/patterns/tidepool.knot", "--view", "skeleton", "--under-gap", "none"]);
    assert_eq!(sha256(&lines), sha256(&std::fs::read(gallery.join("skeleton.svg")).unwrap()));
}

#[test]
fn embed_round_trips_through_convert() {
    let dir = tempfile::tempdir().unwrap();
    for ext in ["svg", "png"] {
        let out = dir.path().join(format!("out.{ext}"));
        let back = dir.path().join(format!("back-{ext}.knot"));
        knot().args(["render", &fixture("frame-5x7-breaks"), "-o", out.to_str().unwrap()]).assert().success();
        knot().args(["convert", out.to_str().unwrap(), back.to_str().unwrap()]).assert().success();
        let a = stdout_of(&["convert", &fixture("frame-5x7-breaks"), "-", "--compact"]);
        let b = stdout_of(&["convert", back.to_str().unwrap(), "-", "--compact"]);
        assert_eq!(a, b, "{ext}");
    }
    let plain = dir.path().join("plain.svg");
    knot().args(["render", &fixture("plait-2x3"), "--no-embed", "-o", plain.to_str().unwrap()]).assert().success();
    knot().args(["convert", plain.to_str().unwrap(), "-"]).assert().code(3);
}

#[test]
fn convert_migrates_old_format() {
    let old = root().join("docs/spec/fixtures/0.9.0/plait-2x3/fixture.knot");
    let out = knot()
        .args(["convert", old.to_str().unwrap(), "-"])
        .assert()
        .success()
        .stderr(predicate::str::contains("migrated from 0.9.0"))
        .get_output()
        .stdout
        .clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["format_version"], "1.0.0");
}

#[test]
fn stdin_and_compact_inputs() {
    let doc = std::fs::read(fixture("plait-2x3")).unwrap();
    let a = knot().args(["render", "-", "--no-embed"]).write_stdin(doc).assert().success().get_output().stdout.clone();
    let b = stdout_of(&["render", "compact:K10203000093", "--no-embed"]);
    assert_eq!(a, b);
}

// ───────────────────────────── random ─────────────────────────────

#[test]
fn random_seed_42_is_pinned() {
    let out = knot()
        .args(["random", "--seed", "42", "--grid", "12x8", "--density", "0.3", "-o", "-"])
        .assert()
        .success()
        .stderr(predicate::str::contains("seed: 42"))
        .get_output()
        .stdout
        .clone();
    assert_eq!(sha256(&out), RANDOM_42_SHA256);
    assert_eq!(out, std::fs::read(fixture("random-seed-42-12x8")).unwrap());
    let other = stdout_of(&["random", "--seed", "43", "--grid", "12x8", "--density", "0.3", "-o", "-"]);
    assert_ne!(out, other);
}

#[test]
fn random_print_seed() {
    knot().args(["random", "--seed", "42", "--print-seed"]).assert().success().stdout("42\n");
    // Without --seed a seed is drawn and echoed.
    let out = knot().args(["random", "--print-seed"]).assert().success().get_output().stdout.clone();
    assert!(String::from_utf8(out).unwrap().trim().parse::<u64>().is_ok());
    knot().args(["random", "--grid", "4x4", "-o", "-"]).assert().success().stderr(predicate::function(|s: &str| {
        s.lines().any(|l| l.strip_prefix("seed: ").is_some_and(|n| n.parse::<u64>().is_ok()))
    }));
}

#[test]
fn random_single_strand_with_symmetry() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("r.knot");
    let v = json_of(&[
        "--json",
        "random",
        "--seed",
        "7",
        "--grid",
        "8x8",
        "--symmetry",
        "rot4",
        "--single-strand",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(v["schema"], "knot.random/1");
    assert_eq!(v["body"]["seed"], 7);
    assert_eq!(v["body"]["strands"], 1);
    let a = json_of(&["analyze", "--json", out.to_str().unwrap()]);
    assert_eq!(a["body"]["knot"]["strands"], 1);
}

// ───────────────────────────── analyze ─────────────────────────────

#[test]
fn analyze_plait() {
    let v = json_of(&["analyze", "--json", &fixture("plait-2x3")]);
    assert_eq!(v["schema"], "knot.analyze/1");
    assert_eq!(v["tool"]["prng"], "chacha8");
    let k = &v["body"]["knot"];
    assert_eq!(k["strands"], 1);
    assert_eq!(k["crossings"], 7);
    assert_eq!(k["validity"], "alternating");
    assert_eq!(k["gcd"]["gcd"], 1);
    assert_eq!(k["gcd"]["matches"], true);
    assert_eq!(k["euler_ok"], true);
    assert_eq!(k["parity_ok"], true);
    assert_eq!(k["strand_list"].as_array().unwrap().len(), 1);
    assert!(k["strand_list"][0]["length_mm"].as_f64().unwrap() > 0.0);
    assert_eq!(v["body"]["design"]["kind"], "grid");
}

#[test]
fn analyze_matches_every_fixture_expectation() {
    let dir = root().join("docs/spec/fixtures/1.0.0");
    for entry in std::fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        let Ok(expect) = std::fs::read(p.join("fixture.expect.json")) else { continue };
        let expect: Value = serde_json::from_slice(&expect).unwrap();
        let v = json_of(&["analyze", "--json", p.join("fixture.knot").to_str().unwrap()]);
        for key in ["strands", "open_strands", "crossings", "regions", "validity"] {
            assert_eq!(v["body"]["knot"][key], expect[key], "{} {key}", p.display());
        }
        assert_ne!(v["body"]["knot"]["euler_ok"], false, "{}", p.display());
        assert_ne!(v["body"]["knot"]["parity_ok"], false, "{}", p.display());
    }
}

#[test]
fn analyze_pd_code_dialects() {
    // Verified with SnapPy 3.x: snappy.Link(...).exterior().identify() lists 7_4 / K7a6.
    let seven_four = "[[8,1,9,2],[14,9,1,10],[2,7,3,8],[6,13,7,14],[10,5,11,6],[12,3,13,4],[4,11,5,12]]";
    knot()
        .args(["analyze", &fixture("plait-2x3"), "--pd-code", "--dialect", "raw"])
        .assert()
        .success()
        .stdout(format!("{seven_four}\n"));
    knot()
        .args(["analyze", &fixture("plait-2x3"), "--pd-code"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("PD[X[8,1,9,2],X[14,9,1,10],"));
    knot()
        .args(["analyze", &fixture("plait-2x3"), "--pd-code", "--dialect", "sage"])
        .assert()
        .success()
        .stdout(format!("L = Link({seven_four}); print(L.jones_polynomial()); print(L.number_of_components())\n"));
    knot()
        .args(["analyze", &fixture("flip-one-crossing"), "--pd-code", "--dialect", "snappy"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("# Validity: Non-alternating"));
    let v = json_of(&["analyze", "--json", &fixture("solomon-2x2"), "--pd-code", "--dialect", "snappy"]);
    let pd = &v["body"]["pd_code"];
    assert_eq!(pd["dialect"], "snappy");
    assert_eq!(pd["crossings"].as_array().unwrap().len(), 4);
    assert_eq!(pd["components"].as_array().unwrap().len(), 2);
    assert_eq!(pd["linking"][0]["linking_number"], -2);
    assert_eq!(pd["writhe"], -4);
    assert_eq!(v["body"]["knot"]["strands"], 2);
    // Open Knots have no PD code: exit 2.
    knot().args(["analyze", &fixture("open-border-4x4"), "--pd-code"]).assert().code(2);
    knot().args(["analyze", &fixture("plait-2x3"), "--dialect", "raw"]).assert().code(1);
}

// ───────────────────────────── compact, schema, presets, import ─────────────────────────────

#[test]
fn compact_round_trip() {
    knot().args(["compact", "encode", &fixture("plait-2x3")]).assert().success().stdout("K10203000093\n");
    knot()
        .args(["compact", "encode", &fixture("plait-2x3"), "--url"])
        .assert()
        .success()
        .stdout("https://studio.knotwork.cc/#k=K10203000093\n");
    let doc = stdout_of(&["compact", "decode", "K10203000093", "-o", "-"]);
    assert_eq!(doc, std::fs::read(fixture("plait-2x3")).unwrap());
    let doc2 = stdout_of(&["compact", "decode", "https://studio.knotwork.cc/#k=K10203000093"]);
    assert_eq!(doc, doc2);
    knot().args(["compact", "decode", "K10203000094"]).assert().code(3);
}

#[test]
fn schema_document_has_id() {
    let v: Value = serde_json::from_slice(&stdout_of(&["schema", "document"])).unwrap();
    assert_eq!(v["$id"], "https://knotwork.cc/schema/knot-1.json");
    let r: Value = serde_json::from_slice(&stdout_of(&["schema", "report"])).unwrap();
    assert!(r["$id"].is_string());
    let p: Value = serde_json::from_slice(&stdout_of(&["schema", "preset"])).unwrap();
    assert!(p["$id"].as_str().unwrap().contains("preset-style"));
}

#[test]
fn presets_list_and_show() {
    let v = json_of(&["presets", "list", "--json"]);
    let ids: Vec<&str> = v["body"]["presets"].as_array().unwrap().iter().filter_map(|p| p["id"].as_str()).collect();
    assert!(ids.contains(&"knot.classic") && ids.contains(&"a4") && ids.contains(&"laser"));
    let v = json_of(&["presets", "list", "--kind", "paper", "--json"]);
    assert!(v["body"]["presets"].as_array().unwrap().iter().all(|p| p["kind"] == "paper"));
    knot().args(["presets", "show", "knot.bold"]).assert().success().stdout(predicate::str::contains("\"knot.bold\""));
    knot().args(["presets", "show", "no.such"]).assert().code(1);
}

#[test]
fn user_presets_and_style_flag() {
    let dir = tempfile::tempdir().unwrap();
    let bold = stdout_of(&["presets", "show", "knot.bold"]);
    let mine = String::from_utf8(bold).unwrap().replace("\"knot.bold\"", "\"me.wide\"");
    std::fs::write(dir.path().join("me.wide.style.json"), mine).unwrap();
    let v = json_of(&["presets", "list", "--kind", "style", "--json", "--presets-dir", dir.path().to_str().unwrap()]);
    assert!(v["body"]["presets"].as_array().unwrap().iter().any(|p| p["id"] == "me.wide" && p["source"] == "user"));
    let a = knot()
        .env("KNOTWORK_PRESETS", dir.path())
        .args(["render", &fixture("plait-2x3"), "--style", "me.wide", "--no-embed"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let b = stdout_of(&["render", &fixture("plait-2x3"), "--style", "knot.bold", "--no-embed"]);
    assert_eq!(a, b);
}

#[test]
fn import_ckm_url_and_failures() {
    let doc = stdout_of(&["import", "--from", "ckm-url", "https://example.org/knot#cols=2&rows=3&k=aaa"]);
    let plait = std::fs::read(fixture("plait-2x3")).unwrap();
    // Same Grid and Breaks as the plait; the importer records its source in meta.notes.
    let v: Value = serde_json::from_slice(&doc).unwrap();
    let p: Value = serde_json::from_slice(&plait).unwrap();
    assert_eq!(v["design"], p["design"]);
    knot().args(["import", "--from", "ckm-url", "https://example.org/?rows=3"]).assert().code(3);
    knot()
        .args(["import", "--from", "tikz", "no-such.tex"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("no-such.tex"));
    knot().args(["import", "--from", "compact", "K10203000093"]).assert().success();
}

#[test]
fn import_tikz_font_and_knotter() {
    let dir = tempfile::tempdir().unwrap();
    let scratch = dir.path().join("scratch.knot");
    // TikZ: a file, stdin, or the key list itself on the command line.
    let tex = dir.path().join("k.tex");
    std::fs::write(
        &tex,
        "\\begin{tikzpicture}\n\\CelticDrawPath{size={4,6}, crossings={2,3,|}, flip}\n\\end{tikzpicture}\n",
    )
    .unwrap();
    let v = json_of(&["import", "--from", "tikz", tex.to_str().unwrap(), "-o", scratch.to_str().unwrap(), "--json"]);
    assert_eq!(v["body"]["source"], "tikz-celtic");
    assert_eq!(v["body"]["grid"], serde_json::json!({ "cols": 2, "rows": 3, "breaks": 1 }));
    assert!(v["body"]["assumptions"].as_array().unwrap().len() >= 2);
    let a = stdout_of(&["import", "--from", "tikz", tex.to_str().unwrap()]);
    let b = stdout_of(&["import", "--from", "tikz", "size={4,6}, crossings={2,3,|}, flip"]);
    let (a, b): (Value, Value) = (serde_json::from_slice(&a).unwrap(), serde_json::from_slice(&b).unwrap());
    assert_eq!(a["design"], b["design"]);
    knot().args(["import", "--from", "tikz", "size={5,6}"]).assert().code(3).stderr(predicate::str::contains("even"));

    // Font tiles: KNOTS Zoo by default, ClanBadge with --keymap.
    let zoo = knot()
        .args(["import", "--from", "font", "-", "--json", "-o", scratch.to_str().unwrap()])
        .write_stdin("OHOOOOOB\n")
        .assert()
        .success();
    let v: Value = serde_json::from_slice(&zoo.get_output().stdout).unwrap();
    assert_eq!(v["body"]["source"], "knots-zoo");
    assert!(v["body"]["losses"][0].as_str().unwrap().contains("zoomorph"));
    let badge = knot()
        .args(["import", "--from", "font", "--keymap", "clanbadge", "-"])
        .write_stdin("qwe\nasd\nzxc\n")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: Value = serde_json::from_slice(&badge).unwrap();
    assert_eq!(v["design"]["source"]["cols"], 3);
    knot().args(["import", "--from", "font", "-"]).write_stdin("XOX\n").assert().code(3);

    // Knotter: a Free graph; its .knot is XML, which convert recognises and refuses.
    let k = dir.path().join("old.knot");
    std::fs::write(
        &k,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<knot version="4" generator="Knotter 0.9.6">
    <graph>
        <nodes><node id="node_0" x="0" y="0"/><node id="node_1" x="64" y="0"/><node id="node_2" x="32" y="55"/></nodes>
        <edges>
            <edge type="regular" v1="node_0" v2="node_1"/>
            <edge type="inverted" v1="node_1" v2="node_2"/>
            <edge type="hole" v1="node_2" v2="node_0"/>
        </edges>
    </graph>
</knot>
"#,
    )
    .unwrap();
    let v = json_of(&["import", "--from", "knotter", k.to_str().unwrap(), "-o", scratch.to_str().unwrap(), "--json"]);
    assert_eq!(v["body"]["source"], "knotter");
    assert_eq!(v["body"]["free"], serde_json::json!({ "vertices": 3, "edges": 3 }));
    assert_eq!(v["body"]["grid"], Value::Null);
    let doc = stdout_of(&["import", "--from", "knotter", k.to_str().unwrap()]);
    let d: Value = serde_json::from_slice(&doc).unwrap();
    assert_eq!(d["design"]["source"]["edges"][1]["state"], "flip");
    assert_eq!(d["design"]["source"]["edges"][2]["state"], "wall_across");
    // The imported Document analyses like any other.
    let out = dir.path().join("new.knot");
    std::fs::write(&out, &doc).unwrap();
    knot().args(["analyze", out.to_str().unwrap()]).assert().success();
    knot()
        .args(["convert", k.to_str().unwrap(), "-"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("--from knotter"));
    knot().args(["import", "--from", "knotter", tex.to_str().unwrap()]).assert().code(3);
}

#[test]
fn convert_to_tikz() {
    let dir = tempfile::tempdir().unwrap();
    // The format follows the .tex extension; the picture reads back as the same Grid.
    let tex = dir.path().join("frame.tex");
    knot().args(["convert", &fixture("frame-5x7-breaks"), tex.to_str().unwrap()]).assert().success();
    let text = std::fs::read_to_string(&tex).unwrap();
    assert!(text.contains("\\CelticDrawPath{") && text.contains("size={10,14}"));
    let explicit = stdout_of(&["convert", &fixture("frame-5x7-breaks"), "-", "--format", "tex"]);
    assert_eq!(explicit, text.as_bytes());
    let back = stdout_of(&["import", "--from", "tikz", tex.to_str().unwrap()]);
    let (a, b): (Value, Value) = (
        serde_json::from_slice(&back).unwrap(),
        serde_json::from_slice(&std::fs::read(fixture("frame-5x7-breaks")).unwrap()).unwrap(),
    );
    assert_eq!(a["design"], b["design"]);
    // Losses are warnings and in the JSON body.
    let v = json_of(&["convert", &fixture("flip-one-crossing"), tex.to_str().unwrap(), "--json"]);
    assert_eq!(v["body"]["format"], "tex");
    assert!(v["body"]["losses"][0].as_str().unwrap().contains("Flip"));
    knot()
        .args(["convert", &fixture("open-border-4x4"), "-", "--format", "tex"])
        .assert()
        .success()
        .stderr(predicate::str::contains("open border"));
    // A Free graph has no TikZ celtic form.
    knot()
        .args(["convert", &fixture("free-triangle-trefoil"), tex.to_str().unwrap(), "--json"])
        .assert()
        .code(2)
        .stdout(predicate::str::contains("not_exportable"));
}

// ───────────────────────────── check, profiles, materials ─────────────────────────────

/// Validates a JSON value against `knotwork schema report`.
fn assert_report_schema(report: &Value) {
    let schema = knotwork_format::schema::report_schema();
    let issues = knotwork_format::schema::validate_against(&schema, report);
    assert!(issues.is_empty(), "{issues:#?}\n{report:#}");
}

/// A Document written to a temp dir from a fixture with JSON edits.
fn doc_with(dir: &Path, name: &str, edit: impl FnOnce(&mut Value)) -> String {
    let mut v: Value = serde_json::from_slice(&std::fs::read(fixture("plait-2x3")).unwrap()).unwrap();
    edit(&mut v);
    let p = dir.join(name);
    std::fs::write(&p, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
    p.display().to_string()
}

#[test]
fn check_exit_codes_and_report_schema() {
    let plait = fixture("plait-2x3");
    // Clean: exit 0, the body is the knot-report document.
    let v = json_of(&["check", &plait, "--profile", "cricut_12x12", "--material", "pet_190", "--json"]);
    assert_eq!(v["schema"], "knot.check/1");
    assert_eq!((v["ok"].as_bool(), v["exit"].as_u64()), (Some(true), Some(0)));
    let body = &v["body"];
    assert_eq!(body["format"], "knot-report");
    assert_eq!(body["format_version"], "1.0.0");
    assert_eq!((body["purpose"].as_str(), body["profile"].as_str()), (Some("cut_stencil"), Some("cricut_12x12")));
    assert_eq!(body["material"], "pet_190");
    assert_report_schema(body);
    // Plywood on a Cricut → errors, exit 2, still one envelope with the report.
    let out =
        knot().args(["check", &plait, "--profile", "cricut_12x12", "--material", "ply_3", "--json"]).assert().code(2);
    let v: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!((v["ok"].as_bool(), v["exit"].as_u64()), (Some(false), Some(2)));
    assert_report_schema(&v["body"]);
    let codes: Vec<&str> =
        v["body"]["issues"].as_array().unwrap().iter().filter_map(|i| i["message_id"].as_str()).collect();
    assert!(codes.contains(&"fab-s06-laser-only"), "{codes:?}");
    // --force: exit 0, forced.
    let v = json_of(&["check", &plait, "--profile", "cricut_12x12", "--material", "ply_3", "--force", "--json"]);
    assert_eq!((v["forced"].as_bool(), v["body"]["forced"].as_bool()), (Some(true), Some(true)));
    // --strict: warnings fail (the hidden pp_sheet warns).
    let pp = ["check", &plait, "--profile", "silhouette_svg", "--material", "pp_sheet", "--size", "120mm"];
    knot().args(pp).assert().success();
    knot().args(pp).arg("--strict").assert().code(2);
    // Human output lists issues with codes on stdout.
    knot()
        .args(["check", &plait, "--profile", "cricut_knife", "--material", "lldpe_3200"])
        .assert()
        .code(2)
        .stdout(predicate::str::contains("S06 fab-s06-thickness: 3.2 mm vs 2.4 mm"));
    // --report writes the same document.
    let dir = tempfile::tempdir().unwrap();
    let rp = dir.path().join("r.json");
    knot().args(["check", &plait, "--purpose", "laser", "--report", rp.to_str().unwrap()]).assert().success();
    let r: Value = serde_json::from_slice(&std::fs::read(&rp).unwrap()).unwrap();
    assert_report_schema(&r);
}

#[test]
fn check_stencil_islands_and_bridges() {
    // stencil-plait-4x4 at the preset Gap passes; Gap 0 fails C02 with scale-to-legal first.
    let dir = tempfile::tempdir().unwrap();
    let p44 = doc_with(dir.path(), "p44.knot", |v| {
        v["design"]["source"]["cols"] = 4.into();
        v["design"]["source"]["rows"] = 4.into();
    });
    let v = json_of(&["check", &p44, "--profile", "cricut_12x12", "--material", "pet_190", "--json"]);
    assert_eq!(v["body"]["summary"]["islands"], 0);
    assert!(v["body"]["summary"]["min_bridge_mm"].as_f64().unwrap() >= 1.5);
    let gap0 = doc_with(dir.path(), "gap0.knot", |v| {
        v["design"]["source"]["cols"] = 4.into();
        v["design"]["source"]["rows"] = 4.into();
        v["style"]["gap"] = serde_json::json!({ "value": 0, "unit": "mm" });
    });
    let out =
        knot().args(["check", &gap0, "--profile", "cricut_12x12", "--material", "pet_190", "--json"]).assert().code(2);
    let v: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_report_schema(&v["body"]);
    let c02: Vec<&Value> = v["body"]["issues"].as_array().unwrap().iter().filter(|i| i["code"] == "C02").collect();
    assert_eq!(c02.len(), 48);
    assert_eq!(c02[0]["location"]["kind"], "bridge");
    assert_eq!(c02[0]["fixes"][0]["id"], "scale_to_legal");
    assert!(v["body"]["summary"]["scale_to_legal"].as_f64().unwrap() > 1.0);
    // pet_360 has a lower minimum: a different fix list (fewer failing bridges or none).
    let v360 =
        knot().args(["check", &gap0, "--profile", "cricut_12x12", "--material", "pet_360", "--json"]).output().unwrap();
    let v360: Value = serde_json::from_slice(&v360.stdout).unwrap();
    assert_ne!(v360["body"]["summary"]["scale_to_legal"], v["body"]["summary"]["scale_to_legal"]);
}

#[test]
fn check_uses_the_documents_fabrication_block() {
    let dir = tempfile::tempdir().unwrap();
    let doc = doc_with(dir.path(), "fab.knot", |v| {
        v["fabrication"] =
            serde_json::json!({ "purpose": "cut_stencil", "profile": "cricut_knife", "material": "lldpe_3200" });
    });
    let out = knot().args(["check", &doc, "--json"]).assert().code(2);
    let v: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(v["body"]["profile"], "cricut_knife");
    assert_eq!(v["body"]["material"], "lldpe_3200");
    // Flags win.
    let v = json_of(&["check", &doc, "--profile", "lightburn", "--material", "ply_3", "--json"]);
    assert_eq!((v["body"]["purpose"].as_str(), v["body"]["profile"].as_str()), (Some("laser"), Some("lightburn")));
}

#[test]
fn purpose_profile_conflicts_are_usage_errors() {
    let plait = fixture("plait-2x3");
    knot().args(["check", &plait, "--profile", "lightburn", "--purpose", "stencil"]).assert().code(1);
    knot().args(["check", &plait, "--profile", "no_such_profile"]).assert().code(1);
    knot().args(["check", &plait, "--material", "unobtainium"]).assert().code(1);
    // cricut_* imply Cut stencil, or Plotter on request.
    let v = json_of(&["check", &plait, "--profile", "cricut_12x12", "--purpose", "plotter", "--json"]);
    assert_eq!(v["body"]["purpose"], "plotter");
}

/// `(code, value)` pairs of a DXF.
fn dxf_pairs(bytes: &[u8]) -> Vec<(i32, String)> {
    let text = std::str::from_utf8(bytes).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    lines.chunks(2).map(|c| (c[0].trim().parse().unwrap(), c[1].to_string())).collect()
}

#[test]
fn render_dxf_per_profile() {
    let dir = tempfile::tempdir().unwrap();
    let plait = fixture("plait-2x3");
    // Silhouette DXF R13.
    let sil = dir.path().join("s.dxf");
    knot()
        .args(["render", &plait, "--profile", "silhouette_dxf", "--material", "pet_190", "-o", sil.to_str().unwrap()])
        .assert()
        .success();
    let p = dxf_pairs(&std::fs::read(&sil).unwrap());
    let after = |var: &str| p[p.iter().position(|(c, v)| *c == 9 && v == var).unwrap() + 1].1.clone();
    assert_eq!(after("$ACADVER"), "AC1012");
    assert_eq!(after("$INSUNITS"), "4");
    let ents: Vec<&str> = p
        .windows(2)
        .skip_while(|w| w[1] != (2, "ENTITIES".to_string()))
        .filter(|w| w[0].0 == 0 && w[1].0 == 5)
        .map(|w| w[0].1.as_str())
        .collect();
    assert!(!ents.is_empty() && ents.iter().all(|e| ["LINE", "ARC", "LWPOLYLINE"].contains(e)), "{ents:?}");
    // Default DXF: Laser + generic_dxf2000, layered.
    let g = dir.path().join("g.dxf");
    let v: Value = serde_json::from_slice(
        &knot().args(["render", &plait, "-o", g.to_str().unwrap(), "--json"]).assert().success().get_output().stdout,
    )
    .unwrap();
    assert_eq!(
        (v["body"]["profile"].as_str(), v["body"]["purpose"].as_str()),
        (Some("generic_dxf2000"), Some("laser"))
    );
    assert_report_schema(&v["body"]["report"]);
    let text = String::from_utf8(std::fs::read(&g).unwrap()).unwrap();
    assert!(text.contains("AC1015") && text.contains("\n  2\nCUT\n") && text.contains("\n  2\nSCORE\n"));
    // Blocked → exit 2, nothing written; --force writes.
    let v = dir.path().join("v.dxf");
    let args = [
        "render",
        &plait,
        "--profile",
        "lightburn",
        "--material",
        "vinyl_adhesive",
        "--format",
        "dxf",
        "-o",
        v.to_str().unwrap(),
    ];
    knot().args(args).assert().code(2);
    assert!(!v.exists());
    knot().args(args).arg("--force").assert().success();
    assert!(v.exists());
    // A Profile that cannot write the format → usage.
    knot().args(["render", &plait, "--profile", "cricut_12x12", "--format", "dxf", "-o", "-"]).assert().code(1);
}

#[test]
fn render_pdf_report_has_the_envelope() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("p.pdf");
    let v = json_of(&["render", &fixture("plait-2x3"), "--format", "pdf", "-o", out.to_str().unwrap(), "--json"]);
    assert_eq!(v["body"]["report"]["format"], "knot-report");
    assert_report_schema(&v["body"]["report"]);
}

#[test]
fn presets_materials_and_profiles() {
    let v = json_of(&["presets", "list", "--kind", "material", "--json"]);
    let list = v["body"]["presets"].as_array().unwrap();
    assert!(list.iter().any(|p| p["id"] == "pet_190" && p["source"] == "bundled"));
    assert!(list.iter().any(|p| p["id"] == "pp_sheet" && p["hidden"] == true));
    let v = json_of(&["presets", "list", "--kind", "profile", "--json"]);
    let ids: Vec<&str> = v["body"]["presets"].as_array().unwrap().iter().filter_map(|p| p["id"].as_str()).collect();
    for id in ["lightburn", "glowforge", "xtool", "cricut_12x12", "silhouette_dxf", "carbide_create", "generic_dxf2000"]
    {
        assert!(ids.contains(&id), "{id}");
    }
    // Show with grades and "tested by".
    knot().args(["presets", "show", "pet_190"]).assert().success().stdout(
        predicate::str::contains("min bridge")
            .and(predicate::str::contains("1.5 mm (C)"))
            .and(predicate::str::contains("tested by")),
    );
    let v = json_of(&["presets", "show", "lightburn", "--json"]);
    assert_eq!(v["body"]["preset"]["values"]["layers"][0]["stroke"], "#FF0000");
    // A user copy shadows the bundled preset and carries its test record.
    let dir = tempfile::tempdir().unwrap();
    let mut mine: Value = v_of(&json_of(&["presets", "show", "pet_190", "--json"])["body"]["preset"]);
    mine["values"]["min_bridge"] = serde_json::json!({ "value": 1.25, "unit": "mm", "confidence": "supported",
        "tested_by": { "who": "Bronwen", "date": "2026-10-20", "tool": "Cameo 4", "method": "tear_test" } });
    std::fs::write(dir.path().join("pet_190.material.json"), serde_json::to_vec_pretty(&mine).unwrap()).unwrap();
    let d = dir.path().to_str().unwrap();
    knot().args(["presets", "show", "pet_190", "--presets-dir", d]).assert().success().stdout(
        predicate::str::contains("Bronwen on 2026-10-20 (tear_test, Cameo 4)").and(predicate::str::contains("user")),
    );
    let v = json_of(&[
        "check",
        &fixture("plait-2x3"),
        "--profile",
        "cricut_12x12",
        "--material",
        "pet_190",
        "--presets-dir",
        d,
        "--json",
    ]);
    assert_eq!(v["exit"], 0);
}

fn v_of(v: &Value) -> Value {
    v.clone()
}

#[test]
fn schema_report_and_preset_kinds() {
    let r: Value = serde_json::from_slice(&stdout_of(&["schema", "report"])).unwrap();
    assert_eq!(r["$id"], "https://knotwork.cc/schema/knot-report-1.json");
    assert!(r["required"].as_array().unwrap().iter().any(|k| k == "issues"));
    let m: Value = serde_json::from_slice(&stdout_of(&["schema", "preset", "--kind", "material"])).unwrap();
    assert!(m["$defs"].get("Material").is_some(), "typed Material values");
}

#[test]
fn render_keep_holds_the_gap_in_mm() {
    // plait-2x3: 10 mm cells, Width 0.3 cell (3 mm), Gap 0.5 Width (1.5 mm).
    let dir = tempfile::tempdir().unwrap();
    let gap_of = |args: &[&str]| -> f64 {
        let out = dir.path().join("k.svg");
        let input = fixture("plait-2x3");
        let mut all = vec!["render", input.as_str()];
        all.extend_from_slice(args);
        knot().args(&all).arg("-o").arg(&out).assert().success();
        let ex = knotwork_format::embed::extract_svg(&std::fs::read(&out).unwrap()).unwrap().unwrap();
        let r = knotwork_geom::resolve_style(&ex.document.style, knotwork_geom::Purpose::Screen).unwrap();
        r.gap_mm
    };
    assert!((gap_of(&["--size", "60mm", "--keep", "gap"]) - 1.5).abs() < 1e-9);
    assert!((gap_of(&["--cell", "20", "--keep", "width"]) - 3.0).abs() < 1e-9);
    assert!((gap_of(&["--size", "60mm"]) - 3.0).abs() < 1e-9, "default: ratios as stored scale");
}
