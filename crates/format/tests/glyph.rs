//! Zoomorph glyph files (`heads/*.json`) and glyphs in
//! Pattern packs.

use knotwork_format::glyph::{GLYPH_FORMAT, glyph_to_dto, parse_glyph, write_glyph};
use knotwork_format::pack::{self, Entry, ItemKind, PackError};
use knotwork_geom::GlyphLibrary;
use serde_json::{Value, json};

#[test]
fn builtin_glyphs_round_trip_through_files() {
    for g in GlyphLibrary::builtin().glyphs.values() {
        let bytes = write_glyph(g).unwrap();
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["format"], GLYPH_FORMAT);
        assert_eq!(v["neck"], json!({ "at": [0, 0], "direction": [1, 0], "width": 1 }));
        let back = parse_glyph(&bytes).unwrap();
        assert_eq!(back.id, g.id);
        assert_eq!(back.kind, g.kind);
        // Paths at 4 decimals: write(parse(write(g))) is a fixed point.
        assert_eq!(write_glyph(&back).unwrap(), bytes);
        assert_eq!(glyph_to_dto(&back).paths.len(), glyph_to_dto(g).paths.len());
    }
}

fn wolf() -> Value {
    json!({
        "format": "knot-glyph", "format_version": "1.0.0",
        "id": "acme.heads.wolf", "kind": "head", "title": "Wolf", "licence": "CC0-1.0",
        "neck": { "at": [10, 20], "direction": [0, -1], "width": 4 },
        "paths": ["M 8 20 L 8 10 L 12 6 L 12 20 Z"],
        "x_note": "kept"
    })
}

#[test]
fn glyph_files_are_validated() {
    let ok = serde_json::to_vec(&wolf()).unwrap();
    let g = parse_glyph(&ok).unwrap();
    assert_eq!(g.neck.width, 4.0);
    for (ptr, bad) in [
        ("/format", json!("knot")),
        ("/kind", json!("wing")),
        ("/id", json!("Wolf")),
        ("/neck/width", json!(5)),
        ("/paths/0", json!("M 8 20 L 8 10 L 12 6 L 12 20")),
    ] {
        let mut v = wolf();
        *v.pointer_mut(ptr).unwrap() = bad;
        assert!(parse_glyph(&serde_json::to_vec(&v).unwrap()).is_err(), "{ptr}");
    }
}

fn manifest() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "format": "knot-pack", "format_version": "1.0.0", "id": "acme.beasts", "name": "Beasts", "version": "1.0.0"
    }))
    .unwrap()
}

#[test]
fn packs_carry_glyphs() {
    let m = manifest();
    let w = serde_json::to_vec(&wolf()).unwrap();
    let old = b"{}".to_vec();
    let entries = [
        Entry { path: "pack.json", bytes: Some(&m) },
        Entry { path: "heads/wolf.json", bytes: Some(&w) },
        Entry { path: "heads/legacy.knot", bytes: Some(&old) },
    ];
    let p = pack::read(&entries).unwrap();
    assert_eq!(p.glyphs.len(), 1);
    assert!(
        p.items()
            .iter()
            .any(|(id, k, _, f)| *id == "acme.heads.wolf" && *k == ItemKind::Glyph && *f == "heads/wolf.json")
    );
    assert!(p.file("heads/legacy.knot").is_some(), "heads/*.knot stay verbatim");
    let lib = pack::glyph_library(std::slice::from_ref(&p));
    assert!(lib.get("acme.heads.wolf").is_some());
    assert_eq!(p.glyph_library().glyphs.len(), 1);
    // Written back with its unknown keys.
    let out = pack::write(&p).unwrap();
    let (_, bytes) = out.iter().find(|(f, _)| f == "heads/wolf.json").unwrap();
    let v: Value = serde_json::from_slice(bytes).unwrap();
    assert_eq!(v["x_note"], "kept");
    assert_eq!(v["licence"], "CC0-1.0");
    assert_eq!(pack::read(&out.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect::<Vec<_>>()).unwrap(), p);
    // A broken glyph names its file; a glyph id shares the pack's id space.
    let mut bad = wolf();
    bad["paths"] = json!(["M 0 0 L 1 1"]);
    let b = serde_json::to_vec(&bad).unwrap();
    let e =
        pack::read(&[Entry { path: "pack.json", bytes: Some(&m) }, Entry { path: "heads/bad.json", bytes: Some(&b) }])
            .unwrap_err();
    assert!(matches!(&e, PackError::File { path, .. } if path == "heads/bad.json"), "{e:?}");
    let e = pack::read(&[
        Entry { path: "pack.json", bytes: Some(&m) },
        Entry { path: "heads/a.json", bytes: Some(&w) },
        Entry { path: "heads/b.json", bytes: Some(&w) },
    ])
    .unwrap_err();
    assert!(matches!(e, PackError::DuplicateId { .. }));
}

#[cfg(feature = "schemars")]
#[test]
fn glyph_schema_accepts_glyph_files() {
    use knotwork_format::schema::{PackSchemaKind, pack_schema, validate_against};
    let s = pack_schema(PackSchemaKind::Glyph);
    assert!(validate_against(&s, &wolf()).is_empty());
    for g in GlyphLibrary::builtin().glyphs.values() {
        let v: Value = serde_json::from_slice(&write_glyph(g).unwrap()).unwrap();
        assert!(validate_against(&s, &v).is_empty(), "{}", g.id);
    }
}
