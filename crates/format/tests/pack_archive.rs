//! `.knotpack` archives and the pack seal: deterministic
//! writing, round trips, hostile archives (zip-slip, symlinks, bombs,
//! oversize, duplicates, damage), the content hash, and the manifest checks
//! of `validate_pack` (licence, namespace, compatibility).
#![cfg(feature = "archive")]

use knotwork_core::{Design, GridSource};
use knotwork_format::pack::archive::{self, ArchiveError, Limits, Method};
use knotwork_format::pack::{self, Entry, Integrity, IssueSeverity, PackError, PatternPack};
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

fn files() -> Vec<(String, Vec<u8>)> {
    vec![
        ("templates/b.knot".into(), template(2, 3)),
        ("pack.json".into(), manifest("acme.corners", r#", "licence": "CC0-1.0""#)),
        ("README.md".into(), b"# Corners\n".to_vec()),
        ("templates/a.knot".into(), template(3, 3)),
        ("presets/acme.bold.style.json".into(), bold("acme.corners.bold", "1.0.0")),
    ]
}

fn bold(id: &str, version: &str) -> Vec<u8> {
    let mut p = knotwork_format::presets::bundled_styles().remove(1);
    p.id = id.into();
    p.version = version.into();
    knotwork_format::presets::write_style(&p).unwrap()
}

fn read_pack(files: &[(String, Vec<u8>)]) -> Result<PatternPack, PackError> {
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    pack::read(&entries)
}

// ───────────────────────── a raw ZIP writer for hostile archives ─────────────────────────

struct Raw {
    name: String,
    data: Vec<u8>,
    /// Bytes as stored (compressed or not).
    body: Vec<u8>,
    method: u16,
    made_by: u16,
    external: u32,
    crc: u32,
    usize_: u32,
}

impl Raw {
    fn stored(name: &str, data: &[u8]) -> Raw {
        Raw {
            name: name.into(),
            data: data.to_vec(),
            body: data.to_vec(),
            method: 0,
            made_by: 20,
            external: 0,
            crc: crc32fast::hash(data),
            usize_: data.len() as u32,
        }
    }
    fn deflated(name: &str, data: &[u8]) -> Raw {
        let body = miniz_oxide::deflate::compress_to_vec(data, 9);
        Raw { body, method: 8, ..Raw::stored(name, data) }
    }
}

fn raw_zip(members: &[Raw]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for m in members {
        let _ = &m.data;
        let offset = out.len() as u32;
        let mut h = Vec::new();
        h.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        h.extend_from_slice(&20u16.to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        h.extend_from_slice(&m.method.to_le_bytes());
        h.extend_from_slice(&[0, 0, 0x21, 0]);
        h.extend_from_slice(&m.crc.to_le_bytes());
        h.extend_from_slice(&(m.body.len() as u32).to_le_bytes());
        h.extend_from_slice(&m.usize_.to_le_bytes());
        h.extend_from_slice(&(m.name.len() as u16).to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        h.extend_from_slice(m.name.as_bytes());
        out.extend(h);
        out.extend_from_slice(&m.body);
        let mut c = Vec::new();
        c.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        c.extend_from_slice(&m.made_by.to_le_bytes());
        c.extend_from_slice(&20u16.to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes());
        c.extend_from_slice(&m.method.to_le_bytes());
        c.extend_from_slice(&[0, 0, 0x21, 0]);
        c.extend_from_slice(&m.crc.to_le_bytes());
        c.extend_from_slice(&(m.body.len() as u32).to_le_bytes());
        c.extend_from_slice(&m.usize_.to_le_bytes());
        c.extend_from_slice(&(m.name.len() as u16).to_le_bytes());
        c.extend_from_slice(&[0; 8]);
        c.extend_from_slice(&m.external.to_le_bytes());
        c.extend_from_slice(&offset.to_le_bytes());
        c.extend_from_slice(m.name.as_bytes());
        central.extend(c);
    }
    let cd_at = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(members.len() as u16).to_le_bytes());
    out.extend_from_slice(&(members.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn ok_manifest() -> Raw {
    Raw::stored("pack.json", &manifest("acme.x", ""))
}

// ───────────────────────── writing and reading ─────────────────────────

#[test]
fn writing_is_deterministic_and_round_trips() {
    let a = archive::write(&files(), Method::Deflate).unwrap();
    let mut shuffled = files();
    shuffled.reverse();
    let b = archive::write(&shuffled, Method::Deflate).unwrap();
    assert_eq!(a, b, "member order does not matter");
    let back = archive::read(&a).unwrap();
    let names: Vec<&str> = back.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        names,
        ["pack.json", "README.md", "presets/acme.bold.style.json", "templates/a.knot", "templates/b.knot"],
        "pack.json first, then sorted"
    );
    for (p, bytes) in files() {
        assert_eq!(back.iter().find(|(q, _)| *q == p).unwrap().1, bytes, "{p}");
    }
    let stored = archive::write(&files(), Method::Stored).unwrap();
    assert!(a.len() < stored.len());
    assert_eq!(archive::read(&stored).unwrap(), back);
    // Fixed timestamps: 1980-01-01 00:00 in every local header.
    assert_eq!(&a[10..14], &[0, 0, 0x21, 0]);
}

#[test]
fn build_seals_and_open_verifies() {
    let built = archive::build(&files()).unwrap();
    assert_eq!(built.hash.len(), 64);
    assert_eq!(built.pack.manifest.content_sha256.as_deref(), Some(built.hash.as_str()));
    assert_eq!(archive::build(&files()).unwrap().bytes, built.bytes, "building twice gives the same bytes");
    let opened = archive::open(&built.bytes).unwrap();
    assert_eq!(opened.integrity, Integrity::Verified { hash: built.hash.clone() });
    let p = opened.read().unwrap();
    assert_eq!(p.id(), "acme.corners");
    assert_eq!(p.templates.len(), 2);
    // A pack inside one top-level folder opens too.
    let nested: Vec<(String, Vec<u8>)> =
        opened.files.iter().map(|(p, b)| (format!("acme-corners/{p}"), b.clone())).collect();
    let o2 = archive::open(&archive::write(&nested, Method::Deflate).unwrap()).unwrap();
    assert_eq!(o2.integrity, opened.integrity);
    // Edited after sealing.
    let mut edited = opened.files.clone();
    edited.iter_mut().find(|(p, _)| p == "README.md").unwrap().1 = b"# Changed\n".to_vec();
    let o3 = archive::open(&archive::write(&edited, Method::Stored).unwrap()).unwrap();
    assert!(
        matches!(o3.integrity, Integrity::Mismatch { ref expected, .. } if *expected == built.hash),
        "{:?}",
        o3.integrity
    );
    // Zipped by hand (no seal).
    let o4 = archive::open(&archive::write(&files(), Method::Stored).unwrap()).unwrap();
    assert!(matches!(o4.integrity, Integrity::Unsealed { .. }));
    assert_eq!(o4.integrity.hash(), built.hash, "the seal does not change the content hash");
}

#[test]
fn content_hash_ignores_order_junk_and_the_manifest() {
    let h = pack::content_hash(&files());
    let mut same = files();
    same.reverse();
    same.push((".DS_Store".into(), vec![1]));
    same.push(("__MACOSX/._a".into(), vec![2]));
    same.push(("templates/.hidden".into(), vec![3]));
    same.iter_mut().find(|(p, _)| p == "pack.json").unwrap().1 = manifest("acme.corners", r#", "description": "x""#);
    assert_eq!(pack::content_hash(&same), h);
    same.iter_mut().find(|(p, _)| p == "README.md").unwrap().1.push(b' ');
    assert_ne!(pack::content_hash(&same), h, "one byte changed");
    let mut renamed = files();
    renamed.iter_mut().find(|(p, _)| p == "README.md").unwrap().0 = "README.txt".into();
    assert_ne!(pack::content_hash(&renamed), h, "a rename changes the hash");
}

#[test]
fn file_names() {
    assert_eq!(archive::file_name("acme.corners", "1.0.0"), "acme.corners-1.0.0.knotpack");
    assert_eq!(archive::file_name("acme.corners", "../x"), "acme.corners-..x.knotpack");
}

// ───────────────────────── hostile archives ─────────────────────────

#[test]
fn zip_slip_names_are_refused() {
    for name in
        ["../evil.knot", "a/../../evil", "/etc/passwd", "C:/x", "C:\\x", "a//b", "..\\evil", "./a", "a/./b", "x\0y"]
    {
        let zip = raw_zip(&[ok_manifest(), Raw::stored(name, b"x")]);
        assert!(
            matches!(archive::read(&zip), Err(ArchiveError::UnsafePath { .. })),
            "{name:?}: {:?}",
            archive::read(&zip)
        );
    }
    assert!(matches!(archive::write(&[("../x".into(), vec![])], Method::Stored), Err(ArchiveError::UnsafePath { .. })));
}

#[test]
fn symlinks_and_duplicates_are_refused() {
    let link =
        Raw { made_by: 3 << 8 | 20, external: 0o120_777 << 16, ..Raw::stored("templates/a.knot", b"/etc/passwd") };
    assert!(matches!(archive::read(&raw_zip(&[ok_manifest(), link])), Err(ArchiveError::Symlink { .. })));
    let dup = raw_zip(&[ok_manifest(), Raw::stored("a.txt", b"1"), Raw::stored("a.txt", b"2")]);
    assert!(matches!(archive::read(&dup), Err(ArchiveError::Duplicate { .. })));
    let dup2 = raw_zip(&[ok_manifest(), Raw::stored("a/b.txt", b"1"), Raw::stored("a\\b.txt", b"2")]);
    assert!(matches!(archive::read(&dup2), Err(ArchiveError::Duplicate { .. })), "backslash names normalise");
    assert!(matches!(
        archive::write(&[("a".into(), vec![]), ("a".into(), vec![])], Method::Stored),
        Err(ArchiveError::Duplicate { .. })
    ));
}

#[test]
fn bombs_and_oversize_are_refused() {
    // 8 MiB of zeros deflate to a few KiB: ratio ≫ 100.
    let zeros = vec![0u8; 8 * 1024 * 1024];
    let bomb = raw_zip(&[ok_manifest(), Raw::deflated("templates/zeros.knot", &zeros)]);
    assert!(bomb.len() < 64 * 1024);
    assert!(matches!(archive::read(&bomb), Err(ArchiveError::Bomb { .. })), "{:?}", archive::read(&bomb).err());
    // A lying header: declares 10 bytes, inflates to 8 MiB — bounded by the declared size.
    let mut liar = Raw::deflated("templates/liar.knot", &zeros);
    liar.usize_ = 10;
    assert!(matches!(archive::read(&raw_zip(&[ok_manifest(), liar])), Err(ArchiveError::Corrupt(_))));
    // Total and count caps.
    let small = Limits { max_total: 1000, ..Limits::DEFAULT };
    let big = raw_zip(&[ok_manifest(), Raw::stored("a.bin", &[7u8; 2000])]);
    assert!(matches!(archive::read_with(&big, &small), Err(ArchiveError::TooLarge { what: "unpacked size", .. })));
    let few = Limits { max_entries: 2, ..Limits::DEFAULT };
    let many = raw_zip(&[ok_manifest(), Raw::stored("a", b"1"), Raw::stored("b", b"2")]);
    assert!(matches!(archive::read_with(&many, &few), Err(ArchiveError::TooLarge { what: "member count", .. })));
    let tiny = Limits { max_archive: 100, ..Limits::DEFAULT };
    assert!(matches!(archive::read_with(&big, &tiny), Err(ArchiveError::TooLarge { what: "archive size", .. })));
}

#[test]
fn damage_and_unsupported_features_are_reported() {
    assert_eq!(archive::read(b"not a zip archive, not at all"), Err(ArchiveError::NotZip));
    let zip = archive::write(&files(), Method::Deflate).unwrap();
    assert!(archive::read(&zip[10..]).is_err());
    for i in (0..zip.len()).step_by(37) {
        let mut bad = zip.clone();
        bad[i] ^= 0x5a;
        let _ = archive::read(&bad); // never panics
    }
    let mut wrong_crc = Raw::stored("a.txt", b"hello");
    wrong_crc.crc ^= 1;
    assert!(matches!(archive::read(&raw_zip(&[ok_manifest(), wrong_crc])), Err(ArchiveError::Checksum { .. })));
    let bzip = Raw { method: 12, ..Raw::stored("a.txt", b"x") };
    assert!(matches!(archive::read(&raw_zip(&[ok_manifest(), bzip])), Err(ArchiveError::Unsupported(_))));
    // Directories and junk are skipped, not refused.
    let junk = raw_zip(&[
        ok_manifest(),
        Raw::stored("templates/", b""),
        Raw::stored("__MACOSX/._pack.json", b"x"),
        Raw::stored(".DS_Store", b"x"),
    ]);
    assert_eq!(archive::read(&junk).unwrap().len(), 1);
    // No pack.json anywhere.
    let none = archive::write(&[("a/b/pack.json".into(), b"{}".to_vec())], Method::Stored).unwrap();
    assert_eq!(archive::open(&none), Err(PackError::NotAPack));
    assert!(matches!(archive::open(b"junk junk junk junk junk"), Err(PackError::Archive(ArchiveError::NotZip))));
}

// ───────────────────────── manifest checks ─────────────────────────

fn codes(p: &PatternPack) -> Vec<(&'static str, IssueSeverity)> {
    pack::validate_pack(p).into_iter().map(|i| (i.code, i.severity)).collect()
}

#[test]
fn manifest_fields_round_trip_and_license_is_a_synonym() {
    let mut f = files();
    f[1].1 = manifest(
        "acme.corners",
        &format!(
            r#", "license": "CC-BY-4.0", "homepage": "https://example.org/corners", "min_app_version": "{}""#,
            pack::APP_VERSION
        ),
    );
    let p = read_pack(&f).unwrap();
    assert_eq!(p.manifest.licence.as_deref(), Some("CC-BY-4.0"));
    assert_eq!(p.manifest.homepage.as_deref(), Some("https://example.org/corners"));
    assert_eq!(p.manifest.min_app_version.as_deref(), Some(pack::APP_VERSION));
    let written = pack::write(&p).unwrap();
    let text = String::from_utf8(written[0].1.clone()).unwrap();
    assert!(text.contains("\"licence\": \"CC-BY-4.0\"") && !text.contains("license"), "{text}");
    assert!(codes(&p).is_empty(), "{:?}", codes(&p));
}

#[test]
fn validate_warns_on_licence_namespace_and_compatibility() {
    let mut f = files();
    f[1].1 = manifest("acme.corners", r#", "min_app_version": "99.0.0", "format_version_note": 1"#);
    f.push(("presets/stolen.style.json".into(), bold("knot.classic", "9.0.0")));
    f.push(("presets/other.style.json".into(), bold("other.thing", "1.0.0")));
    let p = read_pack(&f).unwrap();
    let c = codes(&p);
    use IssueSeverity::Warning;
    for want in ["licence-missing", "app-too-old", "id-reserved", "id-namespace"] {
        assert!(c.contains(&(want, Warning)), "{want}: {c:?}");
    }
    assert!(!c.iter().any(|(_, s)| *s == IssueSeverity::Error), "{c:?}");

    f[1].1 =
        br#"{ "format": "knot-pack", "format_version": "1.9.0", "id": "acme.corners", "name": "T", "version": "1.0.0",
        "licence": "Do what you like", "min_app_version": "next" }"#
            .to_vec();
    let p = read_pack(&f).unwrap();
    let c = codes(&p);
    assert!(c.contains(&("licence-not-spdx", Warning)), "{c:?}");
    assert!(c.contains(&("manifest-version", IssueSeverity::Error)), "{c:?}");
    assert!(c.contains(&("format-newer", Warning)), "{c:?}");

    // The bundled namespace is fine in the bundled pack.
    let mut k = files();
    k[1].1 = manifest("knot.extra", r#", "licence": "CC0-1.0""#);
    k.retain(|(p, _)| !p.starts_with("presets/"));
    k.push(("presets/k.style.json".into(), bold("knot.extra.bold", "1.0.0")));
    let p = read_pack(&k).unwrap();
    assert!(codes(&p).is_empty(), "{:?}", codes(&p));
}

#[test]
fn spdx_expressions() {
    for ok in [
        "CC0-1.0",
        "MIT OR Apache-2.0",
        "(MIT AND CC-BY-4.0)",
        "GPL-2.0+ WITH Classpath-exception-2.0",
        "LicenseRef-acme",
    ] {
        assert!(pack::is_spdx_expression(ok), "{ok}");
    }
    for bad in ["", "All rights reserved", "MIT OR", "(MIT", "CC0 1.0", "-x"] {
        assert!(!pack::is_spdx_expression(bad), "{bad}");
    }
}
