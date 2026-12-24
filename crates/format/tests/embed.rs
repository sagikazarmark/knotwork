//! S4/S3: SVG and PNG embedding.
#![cfg(feature = "embed")]

use knotwork_core::{Design, GridSource};
use knotwork_format::embed::{
    EmbedError, EmbedOptions, EmbedSourceKind, Match, extract_png, extract_svg, geometry_crc32, inject_png, inject_svg,
    png_chunk, strip_svg, svg_payload,
};
use knotwork_format::{Document, Notice, canonical_crc32};
use knotwork_geom::{LayoutOptions, Purpose, Style, layout, scene_fingerprint};

/// A hand-made SVG with render's guarantee: the root start tag on its own line,
/// followed by a newline.
const SVG: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!-- a leading comment with a <path d=\"M9 9\"/> inside -->\n\
<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"20mm\" height=\"30mm\" viewBox=\"0 0 20 30\" data-x=\"a>b\">\n\
<title>plait</title>\n\
<g id=\"strand-0\">\n\
<path d=\"M1.000 2.000L3.000 4.000Z\" fill=\"#e69f00\"/>\n\
<path fill=\"none\" d='M5 6C7 8 9 10 11 12'/>\n\
</g>\n\
</svg>\n";

fn doc(cols: u32, rows: u32) -> Document {
    Document::new(Design::grid(GridSource::new(cols, rows)), Style::default())
}

fn embedded(d: &Document) -> String {
    inject_svg(SVG, &svg_payload(d, None, SVG, &EmbedOptions::default()).unwrap())
}

#[test]
fn svg_round_trip_and_placement() {
    let d = doc(2, 3);
    let p = svg_payload(&d, None, SVG, &EmbedOptions::default()).unwrap();
    assert!(!p.comment_block[4..p.comment_block.len() - 3].contains("--"), "no -- inside the comment");
    assert!(p.comment_block.lines().skip(1).all(|l| l.len() <= 76));
    let out = inject_svg(SVG, &p);
    let lines: Vec<&str> = out.lines().collect();
    let root = lines.iter().position(|l| l.starts_with("<svg")).unwrap();
    assert!(lines[root + 1].starts_with("<!-- knot-document v=1.0.0 enc=deflate+base64 crc="));
    let crc = format!("crc={:08x}", canonical_crc32(&d).unwrap());
    assert!(lines[root + 1].contains(&crc));
    assert!(lines[root + 1].contains(&format!("geo={:08x}", geometry_crc32(SVG))));
    let meta = lines.iter().position(|l| l.starts_with("<metadata><knot:document")).unwrap();
    assert_eq!(lines[meta - 1], "-->");
    assert!(out.contains("</knot:document></metadata>\n<title>"), "metadata is the first child");
    assert_eq!(out.matches("<path").count(), SVG.matches("<path").count(), "no paths added");
    assert_eq!(geometry_crc32(&out), geometry_crc32(SVG));

    let x = extract_svg(out.as_bytes()).unwrap().unwrap();
    assert_eq!(x.document, d);
    assert_eq!(x.from, EmbedSourceKind::Metadata);
    assert!(x.checks.doc_ok);
    assert_eq!(x.checks.geometry, Match::Same);
    assert_eq!(x.checks.scene_fingerprint, None);
    assert!(x.notices.is_empty());

    // Re-embedding replaces the carriers instead of stacking them.
    let again = inject_svg(&out, &svg_payload(&doc(3, 3), None, &out, &EmbedOptions::default()).unwrap());
    assert_eq!(again.matches("knot-document v=").count(), 1);
    assert_eq!(again.matches("<metadata>").count(), 1);
    assert_eq!(extract_svg(again.as_bytes()).unwrap().unwrap().document, doc(3, 3));
    assert_eq!(strip_svg(&again), SVG);
    assert_eq!(extract_svg(SVG.as_bytes()).unwrap(), None);
}

#[test]
fn carriers_fall_back() {
    let d = doc(4, 2);
    let out = embedded(&d);
    // Strip <metadata>: the comment is used.
    let start = out.find("<metadata>").unwrap();
    let end = out.find("</metadata>\n").unwrap() + "</metadata>\n".len();
    let no_meta = format!("{}{}", &out[..start], &out[end..]);
    let x = extract_svg(no_meta.as_bytes()).unwrap().unwrap();
    assert_eq!((x.from, x.document == d, x.checks.doc_ok), (EmbedSourceKind::Comment, true, true));
    // Strip the comment: the element is used.
    let cs = out.find("<!-- knot-document").unwrap();
    let ce = out[cs..].find("-->\n").unwrap() + cs + 4;
    let no_comment = format!("{}{}", &out[..cs], &out[ce..]);
    let x = extract_svg(no_comment.as_bytes()).unwrap().unwrap();
    assert_eq!((x.from, x.document == d), (EmbedSourceKind::Metadata, true));
    // Corrupt the element (crc mismatch): the comment wins without a conflict.
    let corrupt = out.replacen(&format!("crc=\"{:08x}\"", canonical_crc32(&d).unwrap()), "crc=\"00000000\"", 1);
    let x = extract_svg(corrupt.as_bytes()).unwrap().unwrap();
    assert_eq!(x.from, EmbedSourceKind::Comment);
    assert!(x.checks.doc_ok);
    assert!(x.notices.is_empty());
    // Corrupt the comment's base64: the element wins, no conflict.
    let line = out[cs..].lines().nth(1).unwrap().to_owned();
    let mut bad = line.clone().into_bytes();
    bad[5] = if bad[5] == b'A' { b'B' } else { b'A' };
    let corrupt = out.replacen(&line, std::str::from_utf8(&bad).unwrap(), 1);
    assert_ne!(corrupt, out);
    let x = extract_svg(corrupt.as_bytes()).unwrap().unwrap();
    assert_eq!(x.from, EmbedSourceKind::Metadata);
    assert!(x.notices.is_empty());
}

#[test]
fn conflict_prefers_metadata() {
    let a = doc(2, 3);
    let b = doc(5, 5);
    let pa = svg_payload(&a, None, SVG, &EmbedOptions::default()).unwrap();
    let pb = svg_payload(&b, None, SVG, &EmbedOptions::default()).unwrap();
    let mixed = inject_svg(
        SVG,
        &knotwork_format::embed::EmbedPayload { metadata_xml: pa.metadata_xml, comment_block: pb.comment_block },
    );
    let x = extract_svg(mixed.as_bytes()).unwrap().unwrap();
    assert_eq!(x.document, a);
    assert_eq!(x.from, EmbedSourceKind::Metadata);
    assert_eq!(x.notices, vec![Notice::EmbedConflict]);
}

#[test]
fn edited_geometry_is_detected() {
    let out = embedded(&doc(2, 3));
    let edited = out.replace("L3.000 4.000Z", "L3.000 4.500Z");
    let x = extract_svg(edited.as_bytes()).unwrap().unwrap();
    assert_eq!(x.checks.geometry, Match::Changed);
    assert!(x.checks.doc_ok);
    // Paths inside <metadata> and comments do not count.
    let with_meta_path = out.replace("<title>", "<metadata><path d=\"M0 0\"/></metadata><!-- <path d='Z'/> --><title>");
    assert_eq!(extract_svg(with_meta_path.as_bytes()).unwrap().unwrap().checks.geometry, Match::Same);
}

#[test]
fn options() {
    let d = doc(3, 2);
    let readable = EmbedOptions { readable_metadata: true, ..EmbedOptions::default() };
    let p = svg_payload(&d, None, SVG, &readable).unwrap();
    assert!(p.metadata_xml.contains("encoding=\"json\""));
    assert!(p.metadata_xml.contains("{\"format\":\"knot\""));
    let out = inject_svg(SVG, &p);
    let x = extract_svg(out.as_bytes()).unwrap().unwrap();
    assert_eq!((x.document == d, x.from), (true, EmbedSourceKind::Metadata));

    let plain = EmbedOptions { deflate: false, ..EmbedOptions::default() };
    let p = svg_payload(&d, None, SVG, &plain).unwrap();
    assert!(p.comment_block.contains("enc=base64 "));
    assert_eq!(extract_svg(inject_svg(SVG, &p).as_bytes()).unwrap().unwrap().document, d);

    let off = EmbedOptions { embed_source: false, ..EmbedOptions::default() };
    let p = svg_payload(&d, None, SVG, &off).unwrap();
    assert!(p.is_empty());
    assert_eq!(inject_svg(SVG, &p), SVG);
    assert!(png_chunk(&d, None, &off).unwrap().is_empty());

    let tiny = EmbedOptions { max_payload: 10, ..EmbedOptions::default() };
    assert!(matches!(svg_payload(&d, None, SVG, &tiny), Err(EmbedError::TooLarge { max: 10, .. })));
}

#[test]
fn scene_fingerprint_is_recorded() {
    let d = doc(2, 3);
    let knot = d.design.weave().unwrap();
    let scene = layout(&knot, &d.design, &d.style, Purpose::Screen, &LayoutOptions::default()).unwrap();
    let p = svg_payload(&d, Some(&scene), SVG, &EmbedOptions::default()).unwrap();
    let x = extract_svg(inject_svg(SVG, &p).as_bytes()).unwrap().unwrap();
    assert_eq!(x.checks.scene_fingerprint, Some(scene_fingerprint(&scene)));
    let chunk = png_chunk(&d, Some(&scene), &EmbedOptions::default()).unwrap();
    let x = extract_png(&inject_png(&png(), &chunk).unwrap()).unwrap().unwrap();
    assert_eq!(x.checks.scene_fingerprint, Some(scene_fingerprint(&scene)));
}

// ───────────────────────────── PNG ─────────────────────────────

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut c = (data.len() as u32).to_be_bytes().to_vec();
    c.extend_from_slice(kind);
    c.extend_from_slice(data);
    let mut h = crc32fast::Hasher::new();
    h.update(kind);
    h.update(data);
    c.extend_from_slice(&h.finalize().to_be_bytes());
    c
}

/// A valid 1×1 8-bit greyscale PNG.
fn png() -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let ihdr = [0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0];
    out.extend(chunk(b"IHDR", &ihdr));
    out.extend(chunk(b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&[0, 0x80], 6)));
    out.extend(chunk(b"IEND", &[]));
    out
}

#[test]
fn png_round_trip() {
    let d = doc(3, 4);
    let c = png_chunk(&d, None, &EmbedOptions::default()).unwrap();
    assert_eq!(&c[4..8], b"tEXt");
    assert!(c[8..].starts_with(b"knot:document\0knot-document v=1.0.0 enc=deflate+base64 crc="));
    assert!(!String::from_utf8_lossy(&c).contains(" geo="), "no geometry checksum for PNG");
    let img = png();
    let out = inject_png(&img, &c).unwrap();
    assert_eq!(out.len(), img.len() + c.len());
    assert!(out.ends_with(&chunk(b"IEND", &[])));
    let x = extract_png(&out).unwrap().unwrap();
    assert_eq!(x.document, d);
    assert_eq!((x.from, x.checks.geometry, x.checks.doc_ok), (EmbedSourceKind::PngText, Match::Unknown, true));
    // Re-injecting replaces the chunk.
    let c2 = png_chunk(&doc(1, 1), None, &EmbedOptions::default()).unwrap();
    let out2 = inject_png(&out, &c2).unwrap();
    assert_eq!(out2.len(), img.len() + c2.len());
    assert_eq!(extract_png(&out2).unwrap().unwrap().document, doc(1, 1));
    assert_eq!(extract_png(&img).unwrap(), None);
    assert!(matches!(extract_png(b"GIF89a"), Err(EmbedError::BadPng(_))));
    assert!(matches!(inject_png(&img[..img.len() - 4], &c), Err(EmbedError::BadPng(_))));
}

#[test]
fn png_itxt_is_accepted() {
    let d = doc(2, 2);
    let c = png_chunk(&d, None, &EmbedOptions::default()).unwrap();
    let text = &c[8 + "knot:document\0".len()..c.len() - 4];
    for compressed in [false, true] {
        let mut data = b"knot:document\0".to_vec();
        data.extend([u8::from(compressed), 0]);
        data.extend(b"en\0\0");
        if compressed {
            data.extend(miniz_oxide::deflate::compress_to_vec_zlib(text, 6));
        } else {
            data.extend(text);
        }
        let out = inject_png(&png(), &chunk(b"iTXt", &data)).unwrap();
        let x = extract_png(&out).unwrap().unwrap();
        assert_eq!(x.document, d, "compressed = {compressed}");
    }
}
