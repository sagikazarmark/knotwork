//! Pattern packs: reading, scanning, extras, ids,
//! shadowing and the write round trip.

use knotwork_core::{Design, GridSource};
use knotwork_format::pack::{self, Entry, ItemKind, PackError, PatternPack};
use knotwork_format::{Document, Layout};
use knotwork_geom::Style;

fn template(cols: u32, rows: u32) -> Vec<u8> {
    let mut doc = Document::new(Design::grid(GridSource::new(cols, rows)), Style::default());
    doc.meta.template = true;
    knotwork_format::write(&doc, Layout::Pretty).unwrap()
}

fn manifest(id: &str, extra: &str) -> Vec<u8> {
    format!(
        r#"{{ "format": "knot-pack", "format_version": "1.0.0", "id": "{id}", "name": "Test", "version": "1.0.0"{extra} }}"#
    )
    .into_bytes()
}

fn read(files: &[(&str, Vec<u8>)]) -> Result<PatternPack, PackError> {
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    pack::read(&entries)
}

const LESSON: &str = r#"{ "id": "acme.flow", "title_id": "t", "steps": [] }"#;

fn scanned() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("pack.json", manifest("acme.pack", "")),
        ("README.md", b"# Test\n".to_vec()),
        ("LICENSE", b"CC0-1.0\n".to_vec()),
        ("templates/b-plait.knot", template(2, 3)),
        ("templates/a-plait.knot", template(3, 3)),
        ("templates/nested/ignored.knot", template(1, 1)),
        ("presets/knot.bold.style.json", knotwork_format::presets::BUNDLED_STYLE_FILES[1].1.as_bytes().to_vec()),
        ("lessons/flow.lesson.json", LESSON.as_bytes().to_vec()),
        ("i18n/en/lesson.ftl", b"t = Title\n".to_vec()),
        ("i18n/hu/lesson.ftl", "t = Cím\n".as_bytes().to_vec()),
        ("thumbs/a-plait.svg", b"<svg/>".to_vec()),
        ("notes.txt", b"scratch".to_vec()),
    ]
}

#[test]
fn scans_conventional_folders_and_lists_extras() {
    let p = read(&scanned()).unwrap();
    assert_eq!(p.id(), "acme.pack");
    let ids: Vec<&str> = p.templates.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["acme.pack.a-plait", "acme.pack.b-plait"], "sorted by path, ids from the file stem");
    assert_eq!(p.presets.len(), 1);
    assert_eq!(p.presets[0].id, "knot.bold");
    assert_eq!(p.lessons.len(), 1);
    assert_eq!(p.messages.iter().map(|m| m.lang.as_str()).collect::<Vec<_>>(), ["en", "hu"]);
    assert_eq!(p.extras, ["notes.txt", "templates/nested/ignored.knot"]);
    assert!(p.file("README.md").is_some() && p.file("LICENSE").is_some() && p.file("thumbs/a-plait.svg").is_some());
    assert_eq!(p.languages(), ["en"], "no languages declared → en");
}

#[test]
fn listed_files_win_over_scanning() {
    let mut files = scanned();
    files[0].1 = manifest(
        "acme.pack",
        r#", "languages": ["en", "hu"], "templates": [ { "file": "./templates/b-plait.knot", "id": "acme.plait", "repeat": 2 } ]"#,
    );
    let p = read(&files).unwrap();
    assert_eq!(p.templates.len(), 1);
    assert_eq!(p.templates[0].id, "acme.plait");
    assert_eq!(p.templates[0].entry.file, "templates/b-plait.knot");
    assert_eq!(p.templates[0].entry.repeat, Some(2));
    assert!(p.extras.contains(&"templates/a-plait.knot".to_string()), "unlisted templates are extras");
    assert_eq!(p.languages(), ["en", "hu"]);
}

#[test]
fn read_errors() {
    assert_eq!(read(&[("README.md", vec![])]), Err(PackError::NotAPack));
    let bad = read(&[("pack.json", br#"{ "format": "knot" }"#.to_vec())]);
    assert!(matches!(bad, Err(PackError::Manifest(_))), "{bad:?}");
    let major = read(&[(
        "pack.json",
        br#"{ "format": "knot-pack", "format_version": "2.0.0", "id": "a.b", "name": "", "version": "1" }"#.to_vec(),
    )]);
    assert!(matches!(major, Err(PackError::Manifest(_))), "{major:?}");
    let missing = read(&[("pack.json", manifest("a.b", r#", "lessons": [ { "file": "lessons/x.lesson.json" } ]"#))]);
    assert_eq!(missing, Err(PackError::Missing { path: "lessons/x.lesson.json".into() }));
    let escape = read(&[("pack.json", manifest("a.b", r#", "lessons": [ { "file": "../x.lesson.json" } ]"#))]);
    assert!(matches!(escape, Err(PackError::BadPath { .. })), "{escape:?}");
    let bad_id = read(&[("pack.json", manifest("Acme", ""))]);
    assert!(matches!(bad_id, Err(PackError::BadId { .. })), "{bad_id:?}");
    let broken = read(&[("pack.json", manifest("a.b", "")), ("templates/x.knot", b"{".to_vec())]);
    assert!(matches!(broken, Err(PackError::File { ref path, .. }) if path == "templates/x.knot"), "{broken:?}");
}

#[test]
fn duplicate_ids_in_one_pack() {
    let files = vec![
        ("pack.json", manifest("acme.pack", "")),
        ("lessons/a.lesson.json", LESSON.as_bytes().to_vec()),
        ("lessons/b.lesson.json", LESSON.as_bytes().to_vec()),
    ];
    assert_eq!(
        read(&files),
        Err(PackError::DuplicateId {
            id: "acme.flow".into(),
            first: "lessons/a.lesson.json".into(),
            second: "lessons/b.lesson.json".into(),
        })
    );
    // One id space across kinds: a Template may not reuse a lesson flow's id.
    let files = vec![
        ("pack.json", manifest("acme.pack", r#", "templates": [ { "file": "t.knot", "id": "acme.flow" } ]"#)),
        ("t.knot", template(2, 2)),
        ("lessons/a.lesson.json", LESSON.as_bytes().to_vec()),
    ];
    assert!(matches!(read(&files), Err(PackError::DuplicateId { .. })));
}

#[test]
fn later_packs_shadow_earlier_ones() {
    let bundled = read(&[
        ("pack.json", manifest("knot.bundled", r#", "templates": [ { "file": "t.knot", "id": "knot.plait" } ]"#)),
        ("t.knot", template(2, 3)),
    ])
    .unwrap();
    let user1 = read(&[
        ("pack.json", manifest("acme.one", r#", "templates": [ { "file": "t.knot", "id": "knot.plait" } ]"#)),
        ("t.knot", template(4, 4)),
    ])
    .unwrap();
    let user2 = read(&[("pack.json", manifest("acme.two", "")), ("lessons/f.lesson.json", LESSON.as_bytes().to_vec())])
        .unwrap();
    let packs = [bundled, user1, user2];
    let r = pack::resolve(&packs, "knot.plait").unwrap();
    assert_eq!((r.pack, r.kind, r.index, r.shadows.clone()), (1, ItemKind::Template, 0, vec![0]));
    let doc = &packs[r.pack].templates[r.index].document;
    assert_eq!(doc.design.as_grid().unwrap().cols, 4, "the user pack's Template wins");
    assert_eq!(pack::resolve(&packs[..1], "knot.plait").unwrap().pack, 0);
    let f = pack::resolve(&packs, "acme.flow").unwrap();
    assert_eq!((f.pack, f.kind, f.shadows.len()), (2, ItemKind::Lesson, 0));
    assert_eq!(pack::resolve(&packs, "knot.nothing"), None);
}

#[test]
fn write_round_trips() {
    let p = read(&scanned()).unwrap();
    let out = pack::write(&p).unwrap();
    assert_eq!(out[0].0, "pack.json");
    assert!(!out.iter().any(|(path, _)| path == "notes.txt"), "extras are not written");
    let entries: Vec<Entry<'_>> = out.iter().map(|(path, b)| Entry { path, bytes: Some(b) }).collect();
    let again = pack::read(&entries).unwrap();
    assert_eq!(again.templates, p.templates);
    assert_eq!(again.presets, p.presets);
    assert_eq!(again.lessons, p.lessons);
    assert_eq!(again.messages, p.messages);
    assert_eq!(again.files, p.files);
    assert_eq!(pack::write(&again).unwrap(), out, "write is deterministic");
}
