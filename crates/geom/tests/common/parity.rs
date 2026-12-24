//! Painted-vs-True pixel parity: rasterise Finished Painted and
//! Finished True through knotwork-render at 300 dpi on white and count the pixels
//! whose RGBA channels all agree within 16.
#![allow(dead_code)]

use knotwork_core::Design;
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Rgba, Style, layout};
use knotwork_render::{DrawMode, RasterOptions, SvgBackground, SvgOptions, View, svg_to_png, to_svg};

/// A decoded RGBA image.
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

pub fn decode(png: &[u8]) -> Image {
    let dec = png::Decoder::new(std::io::Cursor::new(png));
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    buf.truncate(info.buffer_size());
    Image { w: info.width, h: info.height, px: buf }
}

pub fn encode(img: &Image) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, img.w, img.h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(&img.px).unwrap();
    w.finish().unwrap();
    out
}

/// Renders a Design in one mode (Screen, default Style, Finished view, white).
/// With `miter`, every `stroke-linejoin="round"` of the SVG becomes
/// `miter` with `stroke-miterlimit="3"` (the join at Pointed cusps), to measure
/// that render change before it is made.
pub fn render(design: &Design, mode: GeometryMode, dpi: f64, miter: bool) -> Image {
    render_with(design, &Style::default(), mode, dpi, miter)
}

/// [`render`] with a Style (its background is forced to white).
pub fn render_with(design: &Design, style: &Style, mode: GeometryMode, dpi: f64, miter: bool) -> Image {
    let knot = design.weave().unwrap();
    let style = Style { background: Some(Rgba::WHITE), ..style.clone() };
    let scene =
        layout(&knot, design, &style, Purpose::Screen, &LayoutOptions { mode: Some(mode), ..Default::default() })
            .unwrap();
    let view = View::Finished { mode: if mode == GeometryMode::True { DrawMode::True } else { DrawMode::Painted } };
    let opts = SvgOptions { generator: None, background: SvgBackground::Colour(Rgba::WHITE), ..Default::default() };
    let mut svg = to_svg(&scene, &view, &style, &opts).unwrap();
    if miter {
        svg = svg.replace("stroke-linejoin=\"round\"", "stroke-linejoin=\"miter\" stroke-miterlimit=\"3\"");
    }
    let raster = RasterOptions { dpi, background: Some(Rgba::WHITE), ..Default::default() };
    decode(&svg_to_png(&svg, &raster).unwrap())
}

/// Result of one comparison.
pub struct Parity {
    /// Share of identical pixels in percent.
    pub percent: f64,
    /// Differing pixels.
    pub differing: usize,
    /// Total pixels.
    pub total: usize,
    /// Painted, True and a diff image (differing pixels red over a faded Painted).
    pub images: [Image; 3],
}

/// Compares Painted and True renders of a Design at `dpi` (see [`render`] for `miter`).
pub fn parity(design: &Design, dpi: f64, miter: bool) -> Parity {
    parity_with(design, &Style::default(), dpi, miter)
}

/// [`parity`] with a Style.
pub fn parity_with(design: &Design, style: &Style, dpi: f64, miter: bool) -> Parity {
    let p = render_with(design, style, GeometryMode::Painted, dpi, miter);
    let t = render_with(design, style, GeometryMode::True, dpi, miter);
    assert_eq!((p.w, p.h), (t.w, t.h), "Painted and True images differ in size");
    let mut diff = Vec::with_capacity(p.px.len());
    let mut differing = 0;
    for (a, b) in p.px.chunks(4).zip(t.px.chunks(4)) {
        let differs = a.iter().zip(b).any(|(x, y)| x.abs_diff(*y) > 16);
        if differs {
            differing += 1;
            diff.extend_from_slice(&[255, 0, 0, 255]);
        } else {
            diff.extend(a[..3].iter().map(|c| 255 - (255 - c) / 4));
            diff.push(255);
        }
    }
    let total = (p.w * p.h) as usize;
    let percent = 100.0 * (total - differing) as f64 / total as f64;
    let d = Image { w: p.w, h: p.h, px: diff };
    Parity { percent, differing, total, images: [p, t, d] }
}

/// Nearest-neighbour crop `(x, y, w, h)` scaled by `k` (for inspection).
pub fn zoom(img: &Image, x: u32, y: u32, w: u32, h: u32, k: u32) -> Image {
    let mut px = Vec::with_capacity((w * h * k * k * 4) as usize);
    for yy in 0..h * k {
        for xx in 0..w * k {
            let (sx, sy) = ((x + xx / k).min(img.w - 1), (y + yy / k).min(img.h - 1));
            let i = ((sy * img.w + sx) * 4) as usize;
            px.extend_from_slice(&img.px[i..i + 4]);
        }
    }
    Image { w: w * k, h: h * k, px }
}
