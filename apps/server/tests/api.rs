//! Document inputs and fabrication behind the HTTP handlers.

mod common;

use common::fixture;
use knotwork_fab::Purpose;
use knotwork_server::api::{self, ErrorKind, FabOptions, RenderOptions};

#[test]
fn compact_round_trip() {
    let doc = fixture("plait-2x3");
    let code = api::load(&doc).unwrap().compact_code().unwrap();
    assert_eq!(code, "K10203000093");
    let url = knotwork_format::compact::url(&code, "https://example.org/");
    for input in [&code, &url, &format!("compact:{code}")] {
        let loaded = api::load(input.as_bytes()).unwrap();
        assert_eq!(loaded.compact_code().as_ref(), Some(&code));
        assert_eq!(api::write_pretty(&loaded.doc).unwrap(), doc);
    }
    let e = api::load(b"Kxyz").unwrap_err();
    assert_eq!((e.kind, e.code), (ErrorKind::Input, "bad_compact_code"));
}

#[test]
fn render_svg_and_png() {
    let input = fixture("plait-2x3");
    let no_embed = RenderOptions { embed: Some(false), ..RenderOptions::default() };
    let svg = api::render_svg(&input, "finished", &no_embed).unwrap();
    assert!(svg.starts_with("<?xml"), "{}", &svg[..40]);
    assert!(!svg.contains("knot:document"));
    // The default embeds the Document, which loads back.
    let embedded = api::render_svg(&input, "finished", &RenderOptions::default()).unwrap();
    assert_eq!(api::load(embedded.as_bytes()).unwrap().origin, "svg");
    for view in ["skeleton", "construction", "xray", "stencil"] {
        let s = api::render_svg(&input, view, &no_embed).unwrap();
        assert!(s.contains("<svg"), "{view}");
    }
    let e = api::render_svg(&input, "nope", &no_embed).unwrap_err();
    assert_eq!((e.kind, e.code), (ErrorKind::Usage, "bad_view"));

    let png = api::render_png(&input, "finished", &RenderOptions::default()).unwrap();
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let w = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(png[20..24].try_into().unwrap());
    assert_eq!((w, h), (223, 341));
    assert_eq!(api::load(&png).unwrap().origin, "png");
}

#[test]
fn validate_and_export_a_stencil() {
    let input = fixture("plait-2x3");
    let r = api::validate(&input, Some("stencil"), None, Some("pet_190"), &FabOptions::default()).unwrap();
    assert_eq!(r["format"], "knot-report");
    assert_eq!(r["purpose"], "cut_stencil");
    assert!(r["ok"].is_boolean());

    let o = FabOptions { force: true, ..FabOptions::default() };
    let svg = api::export(&input, Some("cut_stencil"), None, Some("pet_190"), &o).unwrap();
    assert_eq!(svg.ext, "svg");
    assert!(std::str::from_utf8(&svg.bytes).unwrap().contains("<svg"));
    let dxf =
        api::export(&input, Some("cut_stencil"), None, None, &FabOptions { format: Some("dxf".into()), ..o }).unwrap();
    assert_eq!(dxf.ext, "dxf");
    assert!(dxf.bytes.starts_with(b"  0\nSECTION\n"));

    let e = api::validate(&input, Some("nope"), None, None, &FabOptions::default()).unwrap_err();
    assert_eq!(e.code, "bad_purpose");
    let e = api::validate(&input, None, Some("nope"), None, &FabOptions::default()).unwrap_err();
    assert_eq!(e.code, "unknown_profile");
}

#[test]
fn export_print_pdf_and_laser() {
    let input = fixture("plait-2x3");
    let o = FabOptions::default();
    for purpose in ["print", "transfer"] {
        let pdf = api::export(&input, Some(purpose), None, None, &o).unwrap();
        assert!(pdf.bytes.starts_with(b"%PDF"), "{purpose}");
        assert_eq!(pdf.pages, Some(1), "{purpose}");
    }
    let laser = api::export(&input, Some("laser"), Some("lightburn"), None, &o).unwrap();
    assert_eq!((laser.ext, laser.report.purpose, laser.report.profile.as_ref()), ("svg", Purpose::Laser, "lightburn"));
    // A Profile implies its Purpose.
    assert_eq!(api::export(&input, None, Some("lightburn"), None, &o).unwrap().report.purpose, Purpose::Laser);
    assert_eq!(api::export(&input, Some("plotter"), None, None, &o).unwrap().ext, "svg");
    assert_eq!(api::export(&input, Some("cnc"), None, None, &o).unwrap().ext, "svg");
    let solid =
        api::export(&input, Some("solid"), None, None, &FabOptions { format: Some("stl".into()), ..o }).unwrap();
    assert_eq!(solid.ext, "stl");
}

#[test]
fn blocked_exports_carry_the_report() {
    let input = fixture("plait-2x3");
    let o = FabOptions { cell_mm: Some(2.0), ..FabOptions::default() };
    let e = api::export(&input, Some("cut_stencil"), None, Some("pet_190"), &o).unwrap_err();
    assert_eq!((e.kind, e.code), (ErrorKind::Validation, "validation_failed"));
    assert_eq!(e.details["report"]["ok"], false);
}
