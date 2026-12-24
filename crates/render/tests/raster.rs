//! PNG output (feature `raster`).
#![cfg(feature = "raster")]

mod common;

use common::*;
use knotwork_geom::kurbo::Size;
use knotwork_geom::{Quantity, Rgba, Style};
use knotwork_render::{Error, RasterOptions, View, display_list, png_size, svg_to_png, to_png, to_svg};

/// (type, data) of every chunk after the signature.
fn chunks(png: &[u8]) -> Vec<(String, Vec<u8>)> {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let mut out = Vec::new();
    let mut i = 8;
    while i < png.len() {
        let len = u32::from_be_bytes(png[i..i + 4].try_into().unwrap()) as usize;
        let ty = String::from_utf8(png[i + 4..i + 8].to_vec()).unwrap();
        out.push((ty, png[i + 8..i + 8 + len].to_vec()));
        i += 12 + len;
    }
    out
}

fn decode(png: &[u8]) -> (u32, u32, Vec<u8>) {
    let dec = png::Decoder::new(std::io::Cursor::new(png));
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}

#[test]
fn size_and_chunks() {
    assert_eq!(png_size(Size::new(25.4, 50.8), 300.0), (300, 600));
    assert_eq!(png_size(Size::new(18.9, 28.9), 96.0), (71, 109));
    let scene = painted(&plait(2, 3));
    let style = Style::default();
    let list = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    for dpi in [96.0, 300.0] {
        let raster = RasterOptions { dpi, background: Some(Rgba::WHITE), ..Default::default() };
        let png = to_png(&scene, &View::finished(), &style, &opts(), &raster).unwrap();
        let ch = chunks(&png);
        let types: Vec<&str> = ch.iter().map(|c| c.0.as_str()).collect();
        assert_eq!(types.first(), Some(&"IHDR"));
        assert_eq!(types[1], "pHYs");
        assert!(types[2..types.len() - 1].iter().all(|t| *t == "IDAT"), "{types:?}");
        assert_eq!(types.last(), Some(&"IEND"));
        let phys = &ch[1].1;
        let ppm = (dpi / 0.0254).round() as u32;
        assert_eq!(u32::from_be_bytes(phys[0..4].try_into().unwrap()), ppm);
        assert_eq!(u32::from_be_bytes(phys[4..8].try_into().unwrap()), ppm);
        assert_eq!(phys[8], 1, "unit: metre");
        let (w, h, px) = decode(&png);
        assert_eq!((w, h), png_size(list.size, dpi));
        // Opaque white background, some ink.
        assert!(px.chunks(4).all(|p| p[3] == 255));
        assert!(px.chunks(4).any(|p| p[0] < 128));
        // Deterministic.
        assert_eq!(to_png(&scene, &View::finished(), &style, &opts(), &raster).unwrap(), png);
    }
}

#[test]
fn transparent_background_has_alpha() {
    let scene = painted(&plait(2, 3));
    let style = Style::default();
    let raster = RasterOptions { dpi: 150.0, background: None, ..Default::default() };
    let png = to_png(&scene, &View::finished(), &style, &opts(), &raster).unwrap();
    let (w, _, px) = decode(&png);
    // (The corners are inked: a Pointed cusp's mitre reaches the bounds.)
    assert_eq!(px[(w as usize / 2) * 4 + 3], 0, "top centre is transparent");
    assert!(px.chunks(4).any(|p| p[3] == 255));
    // Gaps show transparency: the centre of the central crossing's under-gap.
    let c = &scene.crossings[3];
    let list = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    let scale = 150.0 / 25.4;
    let under_dir = knotwork_geom::kurbo::Vec2::new(-c.over_tangent.y, c.over_tangent.x);
    let gap_pt = c.at + list.offset + under_dir * (0.5 * scene.width_mm + scene.outline_mm[0] + 0.5 * scene.gap_mm);
    let (x, y) = ((gap_pt.x * scale) as usize, (gap_pt.y * scale) as usize);
    assert_eq!(px[(y * w as usize + x) * 4 + 3], 0, "gap at ({x}, {y}) is see-through");
}

#[test]
fn too_large() {
    let style = Style { cell: Quantity::mm(500.0), ..Style::default() };
    let scene = scene_with(&plait(2, 2), &style, knotwork_geom::Purpose::Screen, None);
    let raster = RasterOptions { dpi: 600.0, background: Some(Rgba::WHITE), ..Default::default() };
    let e = to_png(&scene, &View::finished(), &style, &opts(), &raster).unwrap_err();
    assert!(matches!(e, Error::RasterTooLarge { max: 16_384, .. }), "{e:?}");
    let svg = to_svg(&scene, &View::finished(), &style, &opts()).unwrap();
    assert!(matches!(svg_to_png(&svg, &raster), Err(Error::RasterTooLarge { .. })));
    assert!(matches!(svg_to_png("<svg", &raster), Err(Error::SvgParse(_))));
}

#[test]
fn svg_to_png_matches_to_png() {
    let scene = trued(&plait(2, 3));
    let style = Style::default();
    let raster = RasterOptions { dpi: 200.0, background: Some(Rgba::WHITE), ..Default::default() };
    let png = to_png(&scene, &View::finished(), &style, &opts(), &raster).unwrap();
    let o = knotwork_render::SvgOptions { background: knotwork_render::SvgBackground::Colour(Rgba::WHITE), ..opts() };
    let svg = to_svg(&scene, &View::finished(), &style, &o).unwrap();
    assert_eq!(decode(&svg_to_png(&svg, &raster).unwrap()), decode(&png));
}
