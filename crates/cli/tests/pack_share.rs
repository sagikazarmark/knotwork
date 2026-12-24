//! End to end: `knotwork pack new → build → info → install → list → use →
//! uninstall` (docs/reference/packs.md), hostile archives,
//! the example community pack, and the preset version policy in `check`.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn knot(presets: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").env("NO_COLOR", "1").current_dir(root()).arg("--presets-dir").arg(presets);
    c
}

fn json_ok(presets: &Path, args: &[&str]) -> Value {
    let out = knot(presets).arg("--json").args(args).assert().success().get_output().stdout.clone();
    serde_json::from_slice(&out).expect("stdout is one JSON document")
}

fn json_err(presets: &Path, args: &[&str], code: i32) -> Value {
    let out = knot(presets).arg("--json").args(args).assert().code(code).get_output().stdout.clone();
    serde_json::from_slice(&out).expect("stdout is one JSON document")
}

fn s(p: &Path) -> String {
    p.display().to_string()
}

/// pet_190 under another id and version.
fn material(id: &str, version: &str) -> String {
    let src = fs::read_to_string(root().join("crates/format/presets/pet_190.material.json")).unwrap();
    let mut v: Value = serde_json::from_str(&src).unwrap();
    v["id"] = json!(id);
    v["version"] = json!(version);
    serde_json::to_string_pretty(&v).unwrap()
}

fn bold_style(id: &str) -> String {
    let src = fs::read_to_string(root().join("crates/format/presets/knot.bold.style.json")).unwrap();
    src.replace("\"id\": \"knot.bold\"", &format!("\"id\": \"{id}\""))
}

#[test]
fn new_build_install_use_uninstall() {
    let tmp = tempfile::tempdir().unwrap();
    let presets = tmp.path().join("presets");
    fs::create_dir_all(&presets).unwrap();
    let dir = tmp.path().join("acme-corners");

    // new
    let j = json_ok(&presets, &["pack", "new", &s(&dir), "--id", "acme.corners", "--author", "Acme"]);
    assert_eq!(j["schema"], "knot.pack.new/1");
    let m: Value = serde_json::from_slice(&fs::read(dir.join("pack.json")).unwrap()).unwrap();
    assert_eq!(
        (m["id"].as_str(), m["licence"].as_str(), m["name"].as_str()),
        (Some("acme.corners"), Some("CC0-1.0"), Some("Corners"))
    );
    assert!(fs::read_to_string(dir.join("LICENSE")).unwrap().starts_with("CC0 1.0 Universal"));
    assert!(dir.join("templates").is_dir() && dir.join("presets").is_dir());
    // Refusals: not empty, reserved and bad ids.
    assert_eq!(json_err(&presets, &["pack", "new", &s(&dir), "--id", "acme.x"], 1)["error"]["code"], "dir_not_empty");
    let other = s(&tmp.path().join("other"));
    assert_eq!(json_err(&presets, &["pack", "new", &other, "--id", "knot.mine"], 1)["error"]["code"], "reserved_id");
    assert_eq!(json_err(&presets, &["pack", "new", &other, "--id", "Acme"], 1)["error"]["code"], "bad_id");

    // add content: a Template, a Style and a Material.
    fs::copy(root().join("docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot"), dir.join("templates/solomon.knot"))
        .unwrap();
    let doc = fs::read_to_string(dir.join("templates/solomon.knot")).unwrap();
    let mut doc: Value = serde_json::from_str(&doc).unwrap();
    doc["meta"]["template"] = json!(true);
    fs::write(dir.join("templates/solomon.knot"), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    fs::write(dir.join("presets/bold.style.json"), bold_style("acme.corners.bold")).unwrap();
    fs::write(dir.join("presets/pet.material.json"), material("acme.corners.pet", "1.0.0")).unwrap();
    fs::write(dir.join(".DS_Store"), "junk").unwrap();

    // build
    let out = tmp.path().join("dist/acme.knotpack");
    let j = json_ok(&presets, &["pack", "build", &s(&dir), "-o", &s(&out)]);
    assert_eq!(j["schema"], "knot.pack.build/1");
    assert_eq!(j["body"]["files"], 6, "{j}");
    let hash = j["body"]["content_sha256"].as_str().unwrap().to_string();
    let first = fs::read(&out).unwrap();
    json_ok(&presets, &["pack", "build", &s(&dir), "-o", &s(&out)]);
    assert_eq!(fs::read(&out).unwrap(), first, "builds are reproducible");

    // info on the archive and on the folder
    let j = json_ok(&presets, &["pack", "info", &s(&out)]);
    assert_eq!(j["schema"], "knot.pack.info/1");
    assert_eq!(j["body"]["integrity"], json!({ "status": "verified", "content_sha256": hash }));
    assert_eq!(j["body"]["counts"]["templates"], 1);
    assert_eq!(j["body"]["counts"]["presets"], 2);
    assert_eq!(j["body"]["licence"], "CC0-1.0");
    assert_eq!(j["body"]["compatibility"]["app_ok"], true);
    let j = json_ok(&presets, &["pack", "info", &s(&dir)]);
    assert_eq!(j["body"]["integrity"]["status"], "unsealed", "the folder itself is not sealed");
    assert_eq!(j["body"]["integrity"]["content_sha256"], hash.as_str());
    let text = knot(&presets).args(["pack", "info", &s(&out)]).assert().success().get_output().stdout.clone();
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("(verified)") && text.contains("licence          CC0-1.0"), "{text}");

    // install
    let j = json_ok(&presets, &["pack", "install", &s(&out)]);
    assert_eq!(j["schema"], "knot.pack.install/1");
    assert_eq!(j["body"]["replaced"], Value::Null);
    assert!(presets.join("packs/acme.corners/templates/solomon.knot").is_file());
    assert!(!presets.join("packs/acme.corners/.DS_Store").exists());
    let j = json_ok(&presets, &["pack", "list"]);
    assert_eq!(j["schema"], "knot.pack.installed/1");
    assert_eq!(j["body"]["packs"][0]["id"], "acme.corners");
    assert_eq!(j["body"]["packs"][0]["integrity"], "verified");

    // use its presets
    let svg = tmp.path().join("bold.svg");
    knot(&presets)
        .args([
            "render",
            "docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot",
            "--style",
            "acme.corners.bold",
            "-o",
            &s(&svg),
        ])
        .assert()
        .success();
    assert!(fs::read_to_string(&svg).unwrap().contains("<path"));
    let j = json_ok(&presets, &["presets", "show", "acme.corners.pet"]);
    assert_eq!(j["body"]["source"], "user");
    assert!(j["body"]["path"].as_str().unwrap().contains("packs"), "{j}");

    // A second pack shadows the first one's Material; a loose file shadows both.
    let dir2 = tmp.path().join("acme-more");
    json_ok(&presets, &["pack", "new", &s(&dir2), "--id", "acme.more"]);
    fs::write(dir2.join("presets/pet.material.json"), material("acme.corners.pet", "2.0.0")).unwrap();
    fs::write(dir2.join("presets/pet190.material.json"), material("pet_190", "7.0.0")).unwrap();
    let j = json_ok(&presets, &["pack", "install", &s(&dir2)]);
    let shadows = j["body"]["shadows"].as_array().unwrap();
    assert!(
        shadows.contains(&json!({ "id": "acme.corners.pet", "kind": "preset", "shadows": ["acme.corners"] })),
        "{j}"
    );
    assert!(shadows.contains(&json!({ "id": "pet_190", "kind": "preset", "shadows": ["bundled"] })), "{j}");
    let codes: Vec<&str> =
        j["body"]["issues"].as_array().unwrap().iter().map(|i| i["code"].as_str().unwrap()).collect();
    assert!(codes.contains(&"id-namespace"), "{codes:?}");
    assert_eq!(json_ok(&presets, &["presets", "show", "acme.corners.pet"])["body"]["version"], "2.0.0", "latest wins");
    fs::write(presets.join("pet.material.json"), material("acme.corners.pet", "3.0.0")).unwrap();
    assert_eq!(
        json_ok(&presets, &["presets", "show", "acme.corners.pet"])["body"]["version"],
        "3.0.0",
        "loose files win"
    );
    // Reinstalling the first moves it last: now it wins over acme.more.
    fs::remove_file(presets.join("pet.material.json")).unwrap();
    let j = json_ok(&presets, &["pack", "install", &s(&out)]);
    assert_eq!(j["body"]["replaced"], "0.1.0");
    assert_eq!(json_ok(&presets, &["presets", "show", "acme.corners.pet"])["body"]["version"], "1.0.0");

    // uninstall
    let j = json_ok(&presets, &["pack", "uninstall", "acme.corners"]);
    assert_eq!(j["schema"], "knot.pack.uninstall/1");
    assert!(!presets.join("packs/acme.corners").exists());
    assert_eq!(json_err(&presets, &["pack", "uninstall", "acme.corners"], 1)["error"]["code"], "not_installed");
    assert_eq!(json_err(&presets, &["pack", "uninstall", "../presets"], 1)["error"]["code"], "bad_id");
    let j = json_ok(&presets, &["pack", "list"]);
    assert_eq!(j["body"]["packs"].as_array().unwrap().len(), 1);
    knot(&presets)
        .args([
            "render",
            "docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot",
            "--style",
            "acme.corners.bold",
            "-o",
            &s(&svg),
        ])
        .assert()
        .code(1);
}

#[test]
fn build_refuses_invalid_and_unlicensed_packs_and_install_refuses_damage() {
    let tmp = tempfile::tempdir().unwrap();
    let presets = tmp.path().join("presets");
    let dir = tmp.path().join("p");
    json_ok(&presets, &["pack", "new", &s(&dir), "--id", "acme.p"]);
    // No licence: build refuses (sharing needs one), validate only warns.
    let mut m: Value = serde_json::from_slice(&fs::read(dir.join("pack.json")).unwrap()).unwrap();
    m.as_object_mut().unwrap().remove("licence");
    fs::write(dir.join("pack.json"), m.to_string()).unwrap();
    let out = s(&tmp.path().join("p.knotpack"));
    assert_eq!(json_err(&presets, &["pack", "build", &s(&dir), "-o", &out], 2)["error"]["code"], "licence_missing");
    let j = json_ok(&presets, &["pack", "validate", &s(&dir)]);
    assert_eq!(j["body"]["issues"][0]["code"], "licence-missing");
    m["licence"] = json!("MIT");
    fs::write(dir.join("pack.json"), m.to_string()).unwrap();
    // A Template that does not weave: an error.
    fs::write(dir.join("templates/bad.knot"), "{ \"format\": \"knot\" }").unwrap();
    assert_eq!(json_err(&presets, &["pack", "build", &s(&dir), "-o", &out], 3)["error"]["code"], "pack_unreadable");
    fs::remove_file(dir.join("templates/bad.knot")).unwrap();
    json_ok(&presets, &["pack", "build", &s(&dir), "-o", &out]);

    // Edited after the build: install refuses without --force.
    let bytes = fs::read(&out).unwrap();
    let mut files = knot_zip_members(&bytes);
    files.iter_mut().find(|(p, _)| p == "README.md").unwrap().1.extend_from_slice(b"edited\n");
    let edited = tmp.path().join("edited.knotpack");
    fs::write(&edited, stored_zip(&files)).unwrap();
    let j = json_err(&presets, &["pack", "install", &s(&edited)], 2);
    assert_eq!(j["error"]["code"], "pack_damaged");
    json_ok(&presets, &["pack", "install", &s(&edited), "--force"]);

    // Zip-slip: refused before anything is written.
    let slip = tmp.path().join("slip.knotpack");
    files.push(("../../escaped.txt".into(), b"x".to_vec()));
    fs::write(&slip, stored_zip(&files)).unwrap();
    let j = json_err(&presets, &["pack", "install", &s(&slip)], 3);
    assert_eq!(j["error"]["code"], "pack_unreadable");
    assert!(j["error"]["message"].as_str().unwrap().contains("stay in the pack"), "{j}");
    assert!(!tmp.path().join("escaped.txt").exists() && !presets.join("escaped.txt").exists());
    // Not a zip at all.
    fs::write(&slip, "hello").unwrap();
    assert_eq!(json_err(&presets, &["pack", "info", &s(&slip)], 3)["error"]["code"], "pack_unreadable");
    // No packs folder without --presets-dir.
    let mut c = Command::new(env!("CARGO_BIN_EXE_knotwork"));
    c.env_remove("KNOTWORK_PRESETS").args(["pack", "list"]).assert().code(1);
}

/// The members of a stored-or-deflated ZIP (through `knotwork pack info`'s reader).
fn knot_zip_members(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    knotwork_format::pack::archive::read(bytes).unwrap()
}

/// A stored ZIP of `files`, in the order given (no sorting, no checks).
fn stored_zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let crc = crc(data);
        let offset = out.len() as u32;
        for (sig, c) in [(0x0403_4b50u32, false), (0x0201_4b50, true)] {
            let mut h = Vec::new();
            h.extend_from_slice(&sig.to_le_bytes());
            if c {
                h.extend_from_slice(&20u16.to_le_bytes());
            }
            h.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0]);
            h.extend_from_slice(&crc.to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            if c {
                h.extend_from_slice(&[0; 10]);
                h.extend_from_slice(&offset.to_le_bytes());
                h.extend_from_slice(name.as_bytes());
                central.extend(h);
            } else {
                h.extend_from_slice(name.as_bytes());
                out.extend(h);
                out.extend_from_slice(data);
            }
        }
    }
    let cd = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn crc(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for b in data {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
        }
    }
    !c
}

#[test]
fn check_follows_the_preset_version_policy() {
    let tmp = tempfile::tempdir().unwrap();
    let presets = tmp.path().join("presets");
    let dir = tmp.path().join("p");
    json_ok(&presets, &["pack", "new", &s(&dir), "--id", "acme.mat"]);
    fs::write(dir.join("presets/pet.material.json"), material("acme.mat.pet", "2.0.0")).unwrap();
    json_ok(&presets, &["pack", "install", &s(&dir)]);

    // A Document cut with acme.mat.pet 1.0.0, its snapshot inline.
    let src = fs::read_to_string(root().join("docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot")).unwrap();
    let mut doc: Value = serde_json::from_str(&src).unwrap();
    let snap: Value = serde_json::from_str(&material("acme.mat.pet", "1.0.0")).unwrap();
    doc["fabrication"] = json!({ "purpose": "cut_stencil", "material": "acme.mat.pet" });
    doc["presets_inline"] =
        json!({ "materials": { "acme.mat.pet": { "version": "1.0.0", "values": snap["values"] } } });
    let path = tmp.path().join("doc.knot");
    fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();

    let out = knot(&presets).args(["check", &s(&path)]).output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("acme.mat.pet") && err.contains("installed is 2.0.0"), "{err}");
    assert!(!err.contains("not installed"), "{err}");

    // Same version installed: no warning.
    fs::write(dir.join("presets/pet.material.json"), material("acme.mat.pet", "1.0.0")).unwrap();
    json_ok(&presets, &["pack", "install", &s(&dir)]);
    let out = knot(&presets).args(["check", &s(&path)]).output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!err.contains("installed is"), "{err}");

    // Uninstalled: the snapshot stands in, silently.
    json_ok(&presets, &["pack", "uninstall", "acme.mat"]);
    let out = knot(&presets).args(["check", &s(&path)]).output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!err.contains("not installed") && !err.contains("installed is"), "{err}");
}

#[test]
fn the_example_community_pack_builds_installs_and_lends_its_style() {
    let tmp = tempfile::tempdir().unwrap();
    let presets = tmp.path().join("presets");
    let example = root().join("packs/examples/acme-corners");
    let j = json_ok(&presets, &["pack", "validate", &s(&example)]);
    assert_eq!(j["body"]["issues"], json!([]), "the example pack is clean: {j}");
    let out = tmp.path().join("acme-corners.knotpack");
    let j = json_ok(&presets, &["pack", "build", &s(&example), "-o", &s(&out)]);
    assert_eq!(j["body"]["id"], "acme.corners");
    json_ok(&presets, &["pack", "install", &s(&out)]);
    let j = json_ok(&presets, &["pack", "list"]);
    assert!(j["body"]["packs"][0]["counts"]["templates"].as_u64().unwrap() >= 2, "{j}");
    let svg = tmp.path().join("x.svg");
    knot(&presets)
        .args([
            "render",
            "docs/spec/fixtures/1.0.0/solomon-2x2/fixture.knot",
            "--style",
            "acme.corners.leather",
            "-o",
            &s(&svg),
        ])
        .assert()
        .success();
    // Every Template of the example renders.
    for t in fs::read_dir(example.join("templates")).unwrap() {
        let t = t.unwrap().path();
        knot(&presets).args(["render", &s(&t), "-o", &s(&svg)]).assert().success();
    }
}
