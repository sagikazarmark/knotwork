//! `knotwork batch` and `knotwork watch`.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use assert_cmd::Command;
use knotwork_geom::{LayoutOptions, Purpose, layout};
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

/// A 4×4 coaster with a 2.00 mm Gap per side at its base size, no title (so
/// `{design}` is the file stem `coaster`).
fn coaster(dir: &Path) -> String {
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixture("stencil-plait-4x4-pet190")).unwrap()).unwrap();
    doc["style"]["gap"] = serde_json::json!({ "value": 2.0, "unit": "mm" });
    doc["meta"].as_object_mut().unwrap().remove("title");
    let path = dir.join("coaster.knot");
    std::fs::write(&path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    path.display().to_string()
}

fn ndjson(stdout: &[u8]) -> Vec<Value> {
    String::from_utf8_lossy(stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("not one JSON per line ({e}): {l}")))
        .collect()
}

fn svg_width_mm(svg: &str) -> f64 {
    root_width(svg).trim_end_matches("mm").parse().unwrap()
}

/// The root `width` attribute.
fn root_width(svg: &str) -> String {
    let start = svg.find("<svg").unwrap();
    let tag = &svg[start..start + svg[start..].find('>').unwrap()];
    let w = tag.find(" width=\"").unwrap() + 8;
    tag[w..w + tag[w..].find('"').unwrap()].to_string()
}

/// Three sizes at constant Gap through the LightBurn Profile.
#[test]
fn b4_sizes_keep_gap_lightburn() {
    let dir = tempfile::tempdir().unwrap();
    let input = coaster(dir.path());
    let out = dir.path().join("out");
    let res = knot()
        .args(["batch", &input, "--sizes", "3in,3.5in,4in", "--keep", "gap", "--profile", "lightburn", "--json"])
        .arg("--out-dir")
        .arg(&out)
        .assert()
        .success();
    let lines = ndjson(&res.get_output().stdout);
    assert_eq!(lines.len(), 4, "three progress events and one envelope");
    assert!(lines[..3].iter().all(|e| e["event"] == "rendered" && e["ok"] == true && e["ms"].is_u64()));
    let env = &lines[3];
    assert_eq!(env["schema"], "knot.batch/1");
    assert_eq!(env["exit"], 0);
    let outputs = env["body"]["outputs"].as_array().unwrap();
    let sizes: Vec<&str> = outputs.iter().map(|o| o["size"].as_str().unwrap()).collect();
    assert_eq!(sizes, ["3in", "3.5in", "4in"], "summary in input order");

    let mut widths = Vec::new();
    for (o, (typed, mm)) in outputs.iter().zip([("3in", 76.2), ("3.5in", 88.9), ("4in", 101.6)]) {
        let name = format!("coaster_lightburn_{typed}.svg");
        let path = out.join(&name);
        assert_eq!(Path::new(o["output"].as_str().unwrap()).file_name().unwrap(), name.as_str());
        let svg = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{name} missing"));
        // The parsed SVG width (mm) follows the requested size: the ribbons sit inside it.
        let w = svg_width_mm(&svg);
        assert!(w <= mm && w > 0.9 * mm, "{name}: {w} mm for {mm} mm");
        widths.push(w);
        // The embedded Document is the resized one: 4 cells span the size.
        let ex = knotwork_format::embed::extract_svg(svg.as_bytes()).unwrap().expect("embedded Document");
        let doc = ex.document;
        let cell = knotwork_geom::resolve(doc.style.cell, &knotwork_geom::UnitContext::default()).unwrap();
        assert!((4.0 * cell - mm).abs() < 1e-9, "{name}: cell {cell}");
        // Gap measured in the Scene: 2.00 ± 0.05 mm.
        let design = doc.design().unwrap().clone();
        let knot = design.weave().unwrap();
        let scene = layout(&knot, &design, &doc.style, Purpose::Laser, &LayoutOptions::default()).unwrap();
        assert!((scene.gap_mm - 2.0).abs() <= 0.05, "{name}: gap {}", scene.gap_mm);
        assert!((o["gap_mm"].as_f64().unwrap() - 2.0).abs() <= 0.05);
        // The ribbon scales with the size.
        assert!((scene.width_mm - 0.3 * cell).abs() < 1e-9);
    }
    assert!(widths.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn sizes_range_and_templates() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("o");
    knot()
        .args(["batch", &fixture("plait-2x3"), "--sizes", "60-100mm:10", "--name", "{design}:{size}_{index:03}.{ext}"])
        .arg("--out-dir")
        .arg(&out)
        .assert()
        .success();
    let mut names: Vec<String> =
        std::fs::read_dir(&out).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "fixture-100mm_005.svg",
            "fixture-60mm_001.svg",
            "fixture-70mm_002.svg",
            "fixture-80mm_003.svg",
            "fixture-90mm_004.svg"
        ],
        "range expanded inclusively, `:` sanitised, index zero-padded"
    );
    // Default template, one size: {design}_{size}.{ext}; Keep defaults to none.
    let json = knot()
        .args(["batch", &fixture("plait-2x3"), "--sizes", "90mm", "--formats", "svg,png", "--json"])
        .arg("--out-dir")
        .arg(&out)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let env = ndjson(&json).pop().unwrap();
    assert_eq!(env["body"]["keep"], Value::Null);
    assert!(out.join("fixture_90mm.svg").exists() && out.join("fixture_90mm.png").exists());
}

#[test]
fn usage_errors_exit_1() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().display().to_string();
    let p = fixture("plait-2x3");
    for args in [
        vec!["batch", &p, "--sizes", "89", "--out-dir", &d],
        vec!["batch", &p, "--sizes", "60-100mm", "--out-dir", &d],
        vec!["batch", &p, "--sizes", "100-60mm:10", "--out-dir", &d],
        vec!["batch", &p, "--sizes", "89mm", "--name", "{colour}.svg", "--out-dir", &d],
        vec!["batch", &p, "--sizes", "89mm", "--name", "{design:03}.svg", "--out-dir", &d],
        vec!["batch", &p, "--sizes", "80mm,90mm", "--name", "same.{ext}", "--out-dir", &d],
        vec!["batch", &p, "--out-dir", &d],
        vec!["batch", &p, "--sizes", "89mm", "--formats", "tex", "--out-dir", &d],
        vec!["batch", &p, "--ring", "XYZ:1-2", "--out-dir", &d],
        vec!["batch", &p, "--sizes", "89mm", "--profiles", "nope", "--out-dir", &d],
    ] {
        knot().args(&args).assert().code(1);
    }
    knot()
        .args(["batch", &p, "--sizes", "89mm", "--name", "{colour}.svg", "--out-dir", &d])
        .assert()
        .code(1)
        .stderr(predicates::str::contains("unknown template token {colour}"));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "nothing written");
}

#[test]
fn ring_runs_need_cylinder_sources() {
    let dir = tempfile::tempdir().unwrap();
    knot()
        .args(["batch", &fixture("plait-2x3"), "--ring", "ISO:50-66:2"])
        .arg("--out-dir")
        .arg(dir.path())
        .assert()
        .code(1)
        .stderr(predicates::str::contains("cylinder Source"));
}

/// Each output is validated on its own; a failing one exits 2 but
/// the passing ones are written.
#[test]
fn failing_outputs_exit_2_and_passing_ones_are_written() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("o");
    let args = ["batch", &fixture("stencil-plait-4x4-pet190"), "--purpose", "stencil", "--material", "pet_190"];
    let res = knot()
        .args(args)
        .args(["--sizes", "20mm,89mm", "--name", "{size}.{ext}", "--json"])
        .arg("--out-dir")
        .arg(&out)
        .assert()
        .code(2);
    let env = ndjson(&res.get_output().stdout).pop().unwrap();
    assert_eq!(env["ok"], false);
    assert_eq!(env["body"]["failed"], 1);
    assert_eq!(env["body"]["outputs"][0]["error"]["code"], "validation_failed");
    assert!(!out.join("20mm.svg").exists());
    assert!(out.join("89mm.svg").exists());
    // --force writes both.
    knot()
        .args(args)
        .args(["--sizes", "20mm,89mm", "--name", "{size}.{ext}", "--force"])
        .arg("--out-dir")
        .arg(&out)
        .assert()
        .success();
    assert!(out.join("20mm.svg").exists());
}

#[test]
fn watch_once_renders_and_exits() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("d.svg");
    let res = knot()
        .args(["watch", &fixture("plait-2x3"), "--once", "--json", "--view", "skeleton", "-o"])
        .arg(&out)
        .assert()
        .success();
    let events = ndjson(&res.get_output().stdout);
    assert_eq!(events.len(), 1, "one NDJSON event, no envelope");
    assert_eq!(events[0]["event"], "rendered");
    assert_eq!(events[0]["ok"], true);
    assert!(out.exists());
    // A failing render: the event says so and the exit code is the render's.
    let res = knot().args(["watch", "missing.knot", "--once", "--json", "-o"]).arg(&out).assert().code(3);
    let events = ndjson(&res.get_output().stdout);
    assert_eq!(events[0]["ok"], false);
    assert_eq!(events[0]["error"]["code"], "input_not_found");
}

/// A real watch sees a save and re-renders within 2 s.
#[test]
fn watch_rerenders_on_save() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("d.knot");
    std::fs::copy(fixture("plait-2x3"), &input).unwrap();
    let out = dir.path().join("d.svg");
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_knotwork"))
        .args(["watch", "--json", "-q"])
        .arg(&input)
        .arg("-o")
        .arg(&out)
        .env("NO_COLOR", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let first = rx.recv_timeout(Duration::from_secs(20));
    let result = (|| {
        let first: Value = serde_json::from_str(&first.map_err(|_| "no first event")?).map_err(|_| "bad JSON")?;
        if first["run"] != 1 || first["ok"] != true {
            return Err("first run failed");
        }
        // Let the watcher settle, then save (a broken file first: errors do not stop the watch).
        std::thread::sleep(Duration::from_millis(300));
        std::fs::write(&input, b"{ not json").unwrap();
        let t = Instant::now();
        let second: Value =
            serde_json::from_str(&rx.recv_timeout(Duration::from_secs(2)).map_err(|_| "no event in 2 s")?)
                .map_err(|_| "bad JSON")?;
        if second["run"] != 2 || second["ok"] != false || t.elapsed() > Duration::from_secs(2) {
            return Err("second event wrong");
        }
        std::thread::sleep(Duration::from_millis(300));
        std::fs::copy(fixture("plait-2x3"), &input).unwrap();
        let third: Value =
            serde_json::from_str(&rx.recv_timeout(Duration::from_secs(2)).map_err(|_| "no event in 2 s")?)
                .map_err(|_| "bad JSON")?;
        if third["ok"] != true {
            return Err("third run failed");
        }
        Ok(())
    })();
    let _ = child.kill();
    let _ = child.wait();
    result.unwrap();
}
