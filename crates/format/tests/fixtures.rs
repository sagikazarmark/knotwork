//! S4: the fixture corpus `docs/spec/fixtures/<version>/`.

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_format::{Layout, Notice, compact, parse, write, write_value};
use serde_json::{Value, json};

fn fixtures(version: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures").join(version)
}

fn dirs(version: &str) -> Vec<(String, PathBuf)> {
    let mut out: Vec<_> = fs::read_dir(fixtures(version))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), p))
        .collect();
    out.sort();
    out
}

const REQUIRED: [&str; 23] = [
    "plait-2x3",
    "solomon-2x2",
    "frame-8x8-n2",
    "l-shape-6x6-n2",
    "masked-L-6x6",
    "open-border-4x4",
    "with-terminations-pair",
    "flip-one-crossing",
    "mirror-4x4",
    "random-seed-42-12x8",
    "plait-20x20",
    "frame-5x7-breaks",
    "free-triangle-trefoil",
    "with-presets-inline",
    "unknown-fields",
    "unknown-source-kind",
    "newer-minor",
    "stencil-plait-4x4-pet190",
    "stencil-plait-4x4-pet360",
    "terminations-loop-merge",
    "chart-14ct-bookmark",
    "allen-3",
    "allen-6",
];

/// Format 1.1 (Polar and lattice Sources): `docs/spec/fixtures/1.1.0/`.
const REQUIRED_1_1: [&str; 7] = [
    "annulus-1x3-trefoil",
    "annulus-1.5x3-borromean",
    "triangle-4",
    "hex-2",
    "tilted-4x4",
    "torus-4x4",
    "ring-iso54-6mm",
];

/// Format 1.2 (Borders and Capsules): `docs/spec/fixtures/1.2.0/`.
const REQUIRED_1_2: [&str; 3] = ["border-straight-12u", "border-rect-corners", "capsule-placed"];

fn s1_summary(design: &knotwork_core::Design) -> Value {
    let knot = design.weave().unwrap();
    let c = knot.counts();
    let validity = match knot.validity() {
        knotwork_core::Validity::Alternating => "alternating",
        knotwork_core::Validity::NonAlternating { .. } => "non_alternating",
        knotwork_core::Validity::Open { .. } => "open",
        knotwork_core::Validity::NonAlternatingOpen { .. } => "non_alternating_open",
    };
    json!({ "strands": c.strands, "open_strands": c.open_strands, "crossings": c.crossings,
            "regions": c.regions, "validity": validity })
}

#[test]
fn corpus_is_complete() {
    let names: Vec<String> = dirs("1.0.0").into_iter().map(|(n, _)| n).collect();
    for r in REQUIRED {
        assert!(names.iter().any(|n| n == r), "missing fixture {r}");
    }
    let names: Vec<String> = dirs("1.1.0").into_iter().map(|(n, _)| n).collect();
    for r in REQUIRED_1_1 {
        assert!(names.iter().any(|n| n == r), "missing fixture 1.1.0/{r}");
    }
    let names: Vec<String> = dirs("1.2.0").into_iter().map(|(n, _)| n).collect();
    for r in REQUIRED_1_2 {
        assert!(names.iter().any(|n| n == r), "missing fixture 1.2.0/{r}");
    }
}

#[test]
fn every_fixture_round_trips() {
    for (name, dir) in dirs("1.0.0").into_iter().chain(dirs("1.1.0")).chain(dirs("1.2.0")) {
        let bytes = fs::read(dir.join("fixture.knot")).unwrap();
        let parsed = parse(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        let doc = &parsed.document;
        assert_eq!(write(doc, Layout::Pretty).unwrap(), bytes, "{name}: Pretty is not byte-identical");
        let canonical = fs::read(dir.join("fixture.canonical.json")).unwrap();
        assert_eq!(write(doc, Layout::Canonical).unwrap(), canonical, "{name}: Canonical differs");
        assert!(!canonical.contains(&b'\n'), "{name}: canonical has whitespace");
        // parse is pure: the canonical file parses to the same Document.
        assert_eq!(parse(&canonical).unwrap().document, *doc, "{name}: canonical parses differently");

        let compact_file = dir.join("fixture.compact.txt");
        if compact_file.exists() {
            let code = fs::read_to_string(&compact_file).unwrap();
            let code = code.trim();
            let model = doc.design.compact_model().unwrap();
            assert_eq!(compact::encode(&model).unwrap(), code, "{name}: compact code");
            assert_eq!(compact::decode(code).unwrap(), model, "{name}: compact decode");
        } else {
            assert!(
                doc.design().is_err() || doc.design.as_grid().is_none(),
                "{name}: Grid fixture without fixture.compact.txt"
            );
        }

        let expect_file = dir.join("fixture.expect.json");
        if expect_file.exists() {
            let expect: Value = serde_json::from_slice(&fs::read(&expect_file).unwrap()).unwrap();
            let design = doc.design().unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(s1_summary(design), expect, "{name}: S1 summary");
            // The expectation file itself is written canonically.
            assert_eq!(write_value(&expect, Layout::Pretty).unwrap(), fs::read(&expect_file).unwrap());
        } else {
            assert!(doc.design().is_err(), "{name}: buildable Design without fixture.expect.json");
        }
    }
}

#[test]
fn fixture_notices() {
    let read = |n: &str| parse(&fs::read(fixtures("1.0.0").join(n).join("fixture.knot")).unwrap()).unwrap();
    let p = read("newer-minor");
    assert!(matches!(&p.notices[..], [Notice::NewerMinor { found, .. }] if found.to_string() == "1.9.0"));
    assert_eq!(p.document.format_version.to_string(), "1.9.0");
    assert!(p.document.ext.fields[""].contains_key("animation"));
    assert!(p.document.ext.fields["/style"].contains_key("hatching"));

    let p = read("unknown-fields");
    assert_eq!(p.notices, vec![Notice::UnknownKind { path: "/style/curve_family".into(), kind: "hobby".into() }]);
    let paths: Vec<&str> = p.document.ext.fields.keys().map(String::as_str).collect();
    assert_eq!(
        paths,
        ["", "/design", "/design/overrides", "/design/source", "/style", "/style/stroke", "/style/width"]
    );
    assert!(p.document.meta.ext.contains_key("x_meta"));
    assert!(p.document.view.ext.contains_key("x_view"));
    assert!(p.document.design().is_ok(), "an unknown curve family keeps the Design buildable");
    assert_eq!(p.document.style.family, None, "unknown family falls back to auto");

    let p = read("unknown-source-kind");
    assert_eq!(p.notices, vec![Notice::UnknownKind { path: "/design/source".into(), kind: "x_lattice".into() }]);
    assert_eq!(p.document.design().unwrap_err(), knotwork_format::Error::Unbuildable { path: "/design/source".into() });
    assert_eq!(p.document.style, knotwork_geom::Style::default(), "style stays editable");

    let p = read("with-presets-inline");
    let snapshot = p.document.presets_inline.style("knot.classic").unwrap().unwrap();
    assert_eq!(snapshot, p.document.style);
    assert_eq!(p.document.style_preset.as_deref(), Some("knot.classic"));
}

#[test]
fn compact_worked_examples() {
    let code = |name: &str| fs::read_to_string(fixtures("1.0.0").join(name).join("fixture.compact.txt")).unwrap();
    assert_eq!(code("plait-2x3").trim(), "K10203000093");
    assert_eq!(code("solomon-2x2").trim(), "K10202000G0");
}

#[test]
fn migration_0_9_to_1_0() {
    let old = fs::read(fixtures("0.9.0").join("plait-2x3/fixture.knot")).unwrap();
    let parsed = parse(&old).unwrap();
    assert_eq!(
        parsed.notices,
        vec![Notice::Migrated { from: semver::Version::new(0, 9, 0), to: knotwork_format::FORMAT_VERSION, notes: 1 }]
    );
    let doc = parsed.document;
    assert_eq!(doc.migration_notes.len(), 1);
    let note = &doc.migration_notes[0];
    assert_eq!((note.from.as_str(), note.to.as_str(), note.path.as_str()), ("0.9.0", "1.0.0", "/style/legacy_glow"));
    assert_eq!(note.value, json!({ "radius": 0.5, "colour": "#ffcc00" }));

    // Without its notes, the migrated Document equals the 1.0.0 fixture (canonical compare).
    let mut stripped = doc.clone();
    stripped.migration_notes.clear();
    let current = fs::read(fixtures("1.0.0").join("plait-2x3/fixture.canonical.json")).unwrap();
    assert_eq!(write(&stripped, Layout::Canonical).unwrap(), current);

    // The notes survive a save/load cycle, and a second migration pass is a no-op.
    let saved = write(&doc, Layout::Pretty).unwrap();
    let again = parse(&saved).unwrap();
    assert!(again.notices.is_empty());
    assert_eq!(again.document, doc);
    let v: Value = serde_json::from_slice(&saved).unwrap();
    let m = knotwork_format::migrate(v.clone(), &knotwork_format::FORMAT_VERSION, &knotwork_format::FORMAT_VERSION)
        .unwrap();
    assert_eq!(m.json, v);
    assert!(m.notes.is_empty());

    // Applying the step function itself twice is also a no-op (it never removes notes).
    let step = &knotwork_format::registry()[0];
    let once = (step.apply)(serde_json::from_slice(&old).unwrap()).unwrap();
    let twice = (step.apply)(once.json.clone()).unwrap();
    assert_eq!(twice.json, once.json);
    assert!(twice.notes.is_empty());
}

#[cfg(feature = "schemars")]
#[test]
fn every_fixture_validates_against_the_schema() {
    for version in ["1.0.0", "1.1.0", "1.2.0"] {
        for (name, dir) in dirs(version) {
            let v: Value = serde_json::from_slice(&fs::read(dir.join("fixture.knot")).unwrap()).unwrap();
            let issues = knotwork_format::schema::validate_against_schema(&v);
            assert!(issues.is_empty(), "{name}: {issues:#?}");
        }
    }
    // The migrated 0.9 fixture validates too.
    let old = fs::read(fixtures("0.9.0").join("plait-2x3/fixture.knot")).unwrap();
    let doc = parse(&old).unwrap().document;
    let v = knotwork_format::to_value(&doc).unwrap();
    assert!(knotwork_format::schema::validate_against_schema(&v).is_empty());
}
