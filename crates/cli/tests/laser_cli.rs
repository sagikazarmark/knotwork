//! End-to-end tests of `knotwork render` for the Laser and Plotter Purposes and of
//! tool presets.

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

fn stdout_of(args: &[&str]) -> Vec<u8> {
    knot().args(args).assert().success().get_output().stdout.clone()
}

fn json_of(args: &[&str]) -> Value {
    serde_json::from_slice(&stdout_of(args)).expect("stdout is one JSON document")
}

/// The `<g … inkscape:groupmode="layer" …>` start tags of an SVG.
fn layer_tags(svg: &str) -> Vec<&str> {
    svg.match_indices("<g ").map(|(i, _)| &svg[i..i + svg[i..].find('>').unwrap()]).collect()
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let i = tag.find(&key)? + key.len();
    Some(&tag[i..i + tag[i..].find('"')?])
}

fn svg_mm(svg: &str, a: &str) -> f64 {
    let key = format!("{a}=\"");
    let i = svg.find(&key).unwrap() + key.len();
    svg[i..].split("mm\"").next().unwrap().parse().unwrap()
}

/// `knotwork render coaster.knot --profile lightburn --size 89mm --kerf
/// 0.15 -o coaster.svg` — three layers in mm with LightBurn's palette, exit 0,
/// report on stderr, the Cam kerf noted.
#[test]
fn b1_lightburn_coaster() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("coaster.svg");
    let assert = knot()
        .args(["render", &fixture("frame-5x7-breaks"), "--profile", "lightburn", "--size", "89mm", "--kerf", "0.15"])
        .args(["-o", out.to_str().unwrap()])
        .assert()
        .success();
    let stderr = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains("lightburn") && stderr.contains("kerf 0.15 mm cam"), "{stderr}");
    let svg = std::fs::read_to_string(&out).unwrap();
    let tags = layer_tags(&svg);
    let layers: Vec<(Option<&str>, Option<&str>, Option<&str>)> = tags
        .iter()
        .filter(|t| t.contains("inkscape:groupmode=\"layer\""))
        .map(|t| (attr(t, "inkscape:label"), attr(t, "stroke"), attr(t, "fill")))
        .collect();
    assert_eq!(
        layers,
        [
            (Some("C02"), Some("#ff0000"), Some("none")),
            (Some("C01"), Some("#0000ff"), Some("none")),
            (Some("C00"), None, Some("#000000")),
        ],
        "{svg}"
    );
    let (w, h) = (svg_mm(&svg, "width"), svg_mm(&svg, "height"));
    assert!(h > 85.0 && h < 89.0 && w > 55.0, "{w} × {h} mm");
    for bad in ["<text", "<clipPath", " transform=", "<use", "<image", "<pattern", "<mask"] {
        assert!(!svg.contains(bad), "{bad}");
    }
    // The JSON body: Laser, Cam kerf noted, no errors.
    let v = json_of(&[
        "render",
        &fixture("frame-5x7-breaks"),
        "--profile",
        "lightburn",
        "--kerf",
        "0.15",
        "-o",
        out.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!((v["body"]["purpose"].as_str(), v["body"]["mode"].as_str()), (Some("laser"), Some("laser")));
    assert_eq!(v["body"]["kerf"]["mode"], "cam");
    assert!(v["body"]["notes"].as_array().unwrap().iter().any(|n| n == "fab-note-kerf-cam"));
    assert_eq!(v["body"]["report"]["summary"]["errors"], 0);
}

/// Glowforge — one colour per operation, Plain SVG, no text; baked kerf.
#[test]
fn glowforge_svg_and_dxf_refused() {
    let svg = String::from_utf8(stdout_of(&[
        "render",
        &fixture("frame-5x7-breaks"),
        "--profile",
        "glowforge",
        "--material",
        "ply_3",
        "--no-embed",
    ]))
    .unwrap();
    assert!(!svg.contains("inkscape") && !svg.contains("<text"));
    let colours: Vec<(Option<&str>, Option<&str>)> = layer_tags(&svg)
        .iter()
        .filter(|t| t.contains("id=\"layer-"))
        .map(|t| (attr(t, "stroke"), attr(t, "fill")))
        .collect();
    assert_eq!(colours.len(), 3);
    for (i, c) in colours.iter().enumerate() {
        assert!(!colours[..i].contains(c), "colour reused: {colours:?}");
    }
    // Glowforge takes SVG only.
    knot()
        .args(["render", &fixture("plait-2x3"), "--profile", "glowforge", "--format", "dxf", "-o", "-"])
        .assert()
        .code(1);
}

/// `--layers` selects operation layers; `--engrave none` drops the engrave layer.
#[test]
fn layers_and_engrave_flags() {
    let args = ["render", &fixture("plait-2x3"), "--profile", "lightburn", "--no-embed"];
    let only_cut = String::from_utf8(stdout_of(&[&args[..], &["--layers", "cut"]].concat())).unwrap();
    assert!(only_cut.contains("id=\"layer-cut\"") && !only_cut.contains("layer-score"));
    let no_engrave = String::from_utf8(stdout_of(&[&args[..], &["--engrave", "none"]].concat())).unwrap();
    assert!(no_engrave.contains("layer-score") && !no_engrave.contains("layer-engrave"));
    knot().args(args).args(["--layers", "bogus"]).assert().code(1);
}

/// Laser DXF with the Profile's layers; kerf too large for a hole is exit 2.
#[test]
fn laser_dxf_and_kerf_refusal() {
    let dxf = String::from_utf8(stdout_of(&[
        "render",
        &fixture("frame-5x7-breaks"),
        "--profile",
        "lightburn",
        "--format",
        "dxf",
        "--force-tty",
        "-o",
        "-",
    ]))
    .unwrap();
    assert!(dxf.contains("\n  8\nCUT\n") && dxf.contains("\n  8\nSCORE\n") && dxf.contains("\n  8\nENGRAVE\n"));
    // A 3 mm kerf baked on a 2×3 plait closes its Regions' holes in the material.
    knot()
        .args(["render", &fixture("plait-2x3"), "--profile", "generic_laser", "--kerf", "3", "-o", "-"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("would close a hole"));
}

/// Plotter centrelines — path count == Strand count, mm units, for
/// the generic plotter (vpype/AxiDraw) and a Cricut pen.
#[test]
fn b11_plotter_centrelines() {
    for (name, strands) in [("plait-2x3", 1), ("frame-5x7-breaks", 4), ("random-seed-42-12x8", 2)] {
        for profile in ["generic_plotter", "cricut_12x12"] {
            let svg = String::from_utf8(stdout_of(&[
                "render",
                &fixture(name),
                "--purpose",
                "plotter",
                "--profile",
                profile,
                "--view",
                "skeleton",
                "--order",
                "strand",
                "--under-gap",
                "none",
            ]))
            .unwrap();
            assert_eq!(svg.matches("<path").count(), strands, "{name} {profile}");
            assert!(svg.contains("mm\" height=\""), "mm units");
            assert!(!svg.contains("<metadata") && !svg.contains("<!--"), "plotter SVGs carry no embedded Document");
        }
        // The screen Skeleton (no purpose) has the same count.
        let svg = String::from_utf8(stdout_of(&[
            "render",
            &fixture(name),
            "--view",
            "skeleton",
            "--order",
            "strand",
            "--under-gap",
            "none",
            "--no-embed",
        ]))
        .unwrap();
        assert_eq!(svg.matches("<path").count(), strands, "{name} screen skeleton");
    }
}

/// `--under-gap <mm>` breaks the pen lines (sub-paths), `--pen-width` sets
/// the pen layer, plotter DXF writes the draw layer.
#[test]
fn plotter_under_gap_pen_width_and_dxf() {
    let f = fixture("frame-5x7-breaks");
    let svg = String::from_utf8(stdout_of(&[
        "render",
        &f,
        "--purpose",
        "plotter",
        "--profile",
        "generic_plotter",
        "--under-gap",
        "1mm",
        "--pen-width",
        "0.5",
    ]))
    .unwrap();
    assert_eq!(svg.matches("<path").count(), 4);
    assert!(svg.matches(" M").count() + svg.matches("\"M").count() > 4, "broken into pieces");
    assert!(svg.contains("stroke-width=\"0.5\""));
    let dxf = String::from_utf8(stdout_of(&[
        "render",
        &f,
        "--purpose",
        "plotter",
        "--profile",
        "generic_plotter",
        "--format",
        "dxf",
        "--force-tty",
        "-o",
        "-",
    ]))
    .unwrap();
    assert!(dxf.contains("\n  8\nDRAW\n"));
    knot().args(["render", &f, "--under-gap", "-1mm", "-o", "-"]).assert().code(1);
}

/// PNG preview of a fabrication file.
#[test]
fn laser_png_preview() {
    let png = knot()
        .args(["render", &fixture("plait-2x3"), "--profile", "lightburn", "--format", "png", "--dpi", "96"])
        .args(["--force-tty", "-o", "-"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(&png[1..4], b"PNG");
}

/// Tool presets in `presets`, `schema`, `check --tool` and `render --tool`.
#[test]
fn tool_presets_and_k01() {
    let v = json_of(&["presets", "list", "--kind", "tool", "--json"]);
    let ids: Vec<&str> = v["body"]["presets"].as_array().unwrap().iter().filter_map(|p| p["id"].as_str()).collect();
    assert_eq!(ids, ["swivel_knife", "beveller_3", "v_tool_60_6", "gouge_8", "gouge_6", "pyrography_pen"]);
    knot()
        .args(["presets", "show", "swivel_knife"])
        .assert()
        .success()
        .stdout(predicate::str::contains("min radius").and(predicate::str::contains("3 mm (U)")));
    let s: Value = serde_json::from_slice(&stdout_of(&["schema", "preset", "--kind", "tool"])).unwrap();
    assert_eq!(s["$id"], "https://knotwork.cc/schema/knot-preset-tool-1.json");
    // K01 warns (never blocks) on a small transfer sheet for a swivel knife.
    let v =
        json_of(&["check", &fixture("frame-5x7-breaks"), "--purpose", "transfer", "--tool", "swivel_knife", "--json"]);
    assert_eq!(v["exit"], 0);
    let k01: Vec<&str> = v["body"]["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["code"] == "K01")
        .filter_map(|i| i["message_id"].as_str())
        .collect();
    assert!(k01.contains(&"fab-k01-width") && k01.contains(&"fab-k01-gap"), "{k01:?}");
    // --strict turns the warnings into exit 2.
    knot()
        .args(["check", &fixture("frame-5x7-breaks"), "--purpose", "transfer", "--tool", "swivel_knife", "--strict"])
        .assert()
        .code(2);
    // render --tool warns on stderr and lists the findings in the body.
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("t.svg");
    let out = knot()
        .args(["render", &fixture("frame-5x7-breaks"), "--tool", "v_tool_60_6", "-o", svg.to_str().unwrap(), "--json"])
        .assert()
        .success();
    let v: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(v["body"]["tool"], "v_tool_60_6");
    assert!(!v["body"]["tool_issues"].as_array().unwrap().is_empty());
    let stderr = String::from_utf8(out.get_output().stderr.clone()).unwrap();
    assert!(stderr.contains("K01"), "{stderr}");
    knot().args(["check", &fixture("plait-2x3"), "--tool", "chisel"]).assert().code(1);
}
