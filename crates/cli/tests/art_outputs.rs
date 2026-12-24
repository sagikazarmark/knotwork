//! End-to-end tests of the art outputs of `knotwork render`: `--thermal` 1-bit PNG pieces and PDF, the `thermal_transfer`
//! Profile, `--format psd|zip`, `--layered`, `--preview wall|stitched|engraved`,
//! `--format gif|apng --anim …`, and the flag checks.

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

const FRAME: &str = "docs/spec/fixtures/1.0.0/frame-5x7-breaks/fixture.knot";

fn render(args: &[&str]) -> Value {
    let mut all = vec!["--json", "render", FRAME];
    all.extend_from_slice(args);
    let out = knot().args(&all).assert().success().get_output().stdout.clone();
    serde_json::from_slice(&out).expect("one JSON document")
}

fn png_info(bytes: &[u8]) -> png::OutputInfo {
    let mut r = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    r.next_frame(&mut buf).unwrap()
}

#[test]
fn thermal_png_and_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let o = dir.path().join("t.png");
    let j = render(&["--thermal", "--dpi", "203", "-o", o.to_str().unwrap()]);
    assert_eq!(j["body"]["profile"], "thermal_transfer");
    assert_eq!(j["body"]["mirror"], true);
    let info = png_info(&fs::read(&o).unwrap());
    assert_eq!(info.bit_depth, png::BitDepth::One);
    assert_eq!(info.width, (208.6_f64 / 25.4 * 203.0).round() as u32);
    // The Profile alone implies it; pdf too.
    let p = dir.path().join("t.pdf");
    let j = render(&["--profile", "thermal_transfer", "--line-weight", "0.4", "-o", p.to_str().unwrap()]);
    assert_eq!(j["body"]["format"], "pdf");
    assert!(fs::read(&p).unwrap().starts_with(b"%PDF"));
    // A thin line warns (T01) but writes.
    let j = render(&["--thermal", "--line-weight", "0.2", "-o", o.to_str().unwrap()]);
    let issues = j["body"]["report"]["issues"].as_array().unwrap();
    assert!(issues.iter().any(|i| i["code"] == "T01"));
}

#[test]
fn thermal_pieces_get_numbered_files() {
    let dir = tempfile::tempdir().unwrap();
    // A 40 × 6 strip at 10 mm cells on Letter sheets: two pieces.
    let doc = dir.path().join("strip.knot");
    fs::write(
        &doc,
        r#"{ "format": "knot", "format_version": "1.0.0", "design": { "source": { "kind": "grid", "cols": 40, "rows": 6 } }, "style": {} }"#,
    )
    .unwrap();
    let o = dir.path().join("arm.png");
    let out = knot()
        .args(["--json", "render", doc.to_str().unwrap(), "--thermal", "--thermal-media", "letter", "-o"])
        .arg(&o)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let j: Value = serde_json::from_slice(&out).unwrap();
    let files: Vec<&str> = j["body"]["files"].as_array().unwrap().iter().map(|f| f.as_str().unwrap()).collect();
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files[0].ends_with("arm_p01.png") && files[1].ends_with("arm_p02.png"));
    for f in files {
        assert_eq!(png_info(&fs::read(f).unwrap()).bit_depth, png::BitDepth::One);
    }
}

#[test]
fn psd_zip_and_layered_png() {
    let dir = tempfile::tempdir().unwrap();
    let psd = dir.path().join("k.psd");
    let j = render(&["--dpi", "72", "-o", psd.to_str().unwrap()]);
    let layers = j["body"]["layers"].as_array().unwrap();
    assert_eq!(layers[0]["name"], "background");
    let bytes = fs::read(&psd).unwrap();
    assert_eq!(&bytes[..4], b"8BPS");
    assert_eq!(u16::from_be_bytes([bytes[12], bytes[13]]), 4);
    let zip = dir.path().join("k.zip");
    render(&["--dpi", "72", "-o", zip.to_str().unwrap()]);
    let z = fs::read(&zip).unwrap();
    assert_eq!(&z[..4], b"PK\x03\x04");
    assert!(z.windows(16).any(|w| w == b"01-background.pn"));
    let png = dir.path().join("k.png");
    let j = render(&["--dpi", "72", "--layered", "-o", png.to_str().unwrap()]);
    let files = j["body"]["files"].as_array().unwrap();
    assert_eq!(files.len(), layers.len());
    assert!(dir.path().join("k-01-background.png").exists());
}

#[test]
fn previews() {
    let dir = tempfile::tempdir().unwrap();
    for (kind, extra) in [("wall", None), ("stitched", None), ("engraved", Some("metal"))] {
        let o = dir.path().join(format!("{kind}.png"));
        let mut args = vec!["--preview", kind, "--dpi", "96", "-o", o.to_str().unwrap()];
        if let Some(f) = extra {
            args.extend_from_slice(&["--finish", f]);
        }
        let j = render(&args);
        assert_eq!(j["body"]["preview"], kind);
        let info = png_info(&fs::read(&o).unwrap());
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert!(info.width > 100);
    }
}

#[test]
fn gif_and_apng() {
    let dir = tempfile::tempdir().unwrap();
    let g = dir.path().join("k.gif");
    let j = render(&[
        "--anim",
        "reveal-crossing",
        "--duration",
        "1",
        "--fps",
        "10",
        "--hold",
        "0.5",
        "--dpi",
        "48",
        "-o",
        g.to_str().unwrap(),
    ]);
    assert_eq!(j["body"]["frames"], 15);
    assert_eq!(j["body"]["delay_cs"], 10);
    assert!(fs::read(&g).unwrap().starts_with(b"GIF89a"));
    let a = dir.path().join("k.apng");
    let j = render(&[
        "--anim",
        "travel",
        "--duration",
        "0.5",
        "--fps",
        "8",
        "--hold",
        "0",
        "--dpi",
        "48",
        "-o",
        a.to_str().unwrap(),
    ]);
    assert_eq!(j["body"]["frames"], 4);
    let bytes = fs::read(&a).unwrap();
    let r = png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();
    assert_eq!(r.info().animation_control().unwrap().num_frames, 4);
    // --format gif from the flag, default reveal-strand.
    let j = render(&["--format", "gif", "--duration", "0.5", "--fps", "4", "--dpi", "36", "-o", g.to_str().unwrap()]);
    assert_eq!(j["body"]["frames"], 2 + 4);
}

#[test]
fn flag_checks() {
    knot().args(["render", FRAME, "--anim", "travel", "-o", "/dev/null", "--format", "svg"]).assert().failure();
    knot().args(["render", FRAME, "--preview", "wall", "--format", "svg", "-o", "/dev/null"]).assert().failure();
    knot().args(["render", FRAME, "--thermal", "--format", "svg", "-o", "/dev/null"]).assert().failure();
    knot().args(["render", FRAME, "--format", "psd", "--purpose", "laser", "-o", "/dev/null"]).assert().failure();
}
