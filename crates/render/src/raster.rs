//! Raster output: our own SVG parsed by `usvg`, drawn by `resvg`,
//! encoded as a PNG with `IHDR`, `pHYs`, `IDAT` and `IEND` only. Curves are
//! flattened to 1/50 px before drawing, because tiny-skia strokes curves only
//! to within ¼ px (see `flatten_curves`); a DisplayList's SVG is parsed once,
//! its pixel size being known ([`list_to_image`]).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_geom::kurbo::Size;
use resvg::{tiny_skia, usvg};

use crate::types::{RasterOptions, RgbaImage, SvgBackground, SvgOptions, View};
use crate::{DisplayList, Error, Scene, Style, display_list, write_svg};

/// Pixel size for a size in mm: `round(mm / 25.4 · dpi)` per side (at least 1).
pub fn png_size(size_mm: Size, dpi: f64) -> (u32, u32) {
    let px = |mm: f64| {
        let v = libm::round(mm / 25.4 * dpi);
        if v.is_finite() { v.clamp(1.0, f64::from(u32::MAX)) as u32 } else { 1 }
    };
    (px(size_mm.width), px(size_mm.height))
}

/// Renders a Scene to PNG. `raster.background` replaces the SVG background, so
/// `None` gives a transparent image (and forces True mode).
pub fn to_png(
    scene: &Scene,
    view: &View,
    style: &Style,
    opts: &SvgOptions,
    raster: &RasterOptions,
) -> Result<Vec<u8>, Error> {
    encode_png(&to_image(scene, view, style, opts, raster)?)
}

/// [`to_png`] without the encoding: the decoded pixels (straight alpha).
pub fn to_image(
    scene: &Scene,
    view: &View,
    style: &Style,
    opts: &SvgOptions,
    raster: &RasterOptions,
) -> Result<RgbaImage, Error> {
    let mut o = opts.clone();
    o.background = match raster.background {
        Some(c) => SvgBackground::Colour(c),
        None => SvgBackground::Transparent,
    };
    let list = display_list(scene, view, style, &o)?;
    list_to_image(&list, &o, raster)
}

/// Rasterises a DisplayList as [`write_svg`] writes it, at `raster.dpi`;
/// `raster.background` fills the pixmap first.
pub fn list_to_image(list: &DisplayList, opts: &SvgOptions, raster: &RasterOptions) -> Result<RgbaImage, Error> {
    let (w, h) = png_size(list.size, raster.dpi);
    check(w, h, raster.max_px)?;
    let svg = write_svg(list, opts);
    // The root is `width="{sw}mm"` with `viewBox="0 0 {sw} {sh}"` (3 decimals),
    // so the pixels per user unit are known without parsing: the width usvg
    // computes over the viewBox width. Flattened before the one parse.
    let sw: f64 = knotwork_geom::format_number(list.size.width, 3).parse().unwrap_or(list.size.width);
    let ppu = if sw > 0.0 { usvg_px(sw, raster.dpi) / sw } else { raster.dpi / 96.0 };
    let flat = flatten_curves(&svg, FLATTEN_PX / ppu);
    let tree = parse_tree(flat.as_deref().unwrap_or(&svg), raster.dpi)?;
    pixels(&tree, w, h, raster)
}

/// The pixel length usvg gives `{mm}mm` at `dpi`: its own f32 arithmetic
/// (`usvg::parser::units::convert_length`, `n * dpi / 25.4`), so that a
/// tolerance derived from it is the one the parsed tree implies.
fn usvg_px(mm: f64, dpi: f64) -> f64 {
    f64::from(mm as f32 * dpi as f32 / 25.4f32)
}

/// Rasterises an SVG string (used by tests and by knotwork-fab for thumbnails).
pub fn svg_to_png(svg: &str, raster: &RasterOptions) -> Result<Vec<u8>, Error> {
    encode_png(&svg_to_image(svg, raster)?)
}

/// [`svg_to_png`] without the encoding.
pub fn svg_to_image(svg: &str, raster: &RasterOptions) -> Result<RgbaImage, Error> {
    let tree = parse(svg, raster.dpi)?;
    let s = tree.size();
    let px = |v: f32| {
        let r = libm::round(f64::from(v));
        if r.is_finite() { r.clamp(1.0, f64::from(u32::MAX)) as u32 } else { 1 }
    };
    let (w, h) = (px(s.width()), px(s.height()));
    check(w, h, raster.max_px)?;
    pixels(&tree, w, h, raster)
}

/// Encodes an image as an 8-bit RGBA PNG with `IHDR`, `pHYs` (its dpi),
/// `IDAT` and `IEND` only. Deterministic.
pub fn encode_png(img: &RgbaImage) -> Result<Vec<u8>, Error> {
    write_png(img.width, img.height, png::ColorType::Rgba, png::BitDepth::Eight, &img.data, img.dpi)
}

/// Encodes an image as a 1-bit greyscale PNG (thermal printers): a pixel is
/// black when its luma composited over white is below `threshold` (0–255;
/// 128 is the midpoint, see [`mono_black`]), else white. `pHYs` carries the dpi.
pub fn encode_png_mono(img: &RgbaImage, threshold: u8) -> Result<Vec<u8>, Error> {
    let w = img.width as usize;
    let stride = w.div_ceil(8);
    let mut data = alloc::vec![0u8; stride * img.height as usize];
    for y in 0..img.height as usize {
        for x in 0..w {
            if !mono_black(img, x, y, threshold) {
                data[y * stride + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    write_png(img.width, img.height, png::ColorType::Grayscale, png::BitDepth::One, &data, img.dpi)
}

/// True when pixel `(x, y)` of `img` thresholds to black: its Rec. 601 luma
/// composited over white is below `threshold`.
pub fn mono_black(img: &RgbaImage, x: usize, y: usize, threshold: u8) -> bool {
    let i = 4 * (y * img.width as usize + x);
    let p = &img.data[i..i + 4];
    let a = u32::from(p[3]);
    let luma = (299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])) / 1000;
    let over_white = luma * a + 255 * (255 - a);
    over_white < u32::from(threshold) * 255
}

fn check(w: u32, h: u32, max: u32) -> Result<(), Error> {
    if w > max || h > max { Err(Error::RasterTooLarge { w, h, max }) } else { Ok(()) }
}

fn parse_tree(svg: &str, dpi: f64) -> Result<usvg::Tree, Error> {
    // No text is ever emitted, so no font database is needed (built without `text`).
    let opt = usvg::Options { dpi: dpi as f32, ..usvg::Options::default() };
    usvg::Tree::from_str(svg, &opt, &usvg::Resolvers::default()).map_err(|e| Error::SvgParse(e.to_string()))
}

/// Parses an SVG of unknown provenance, flattening its curves first: the tree
/// is parsed once for its size (the pixels per user unit), then again
/// flattened. [`list_to_image`] knows the size and parses once.
fn parse(svg: &str, dpi: f64) -> Result<usvg::Tree, Error> {
    let tree = parse_tree(svg, dpi)?;
    // Pixels per user unit: the output width over the viewBox width (user
    // units are CSS px without a viewBox).
    let ppu = match view_box_width(svg) {
        Some(vw) if vw > 0.0 => f64::from(tree.size().width()) / vw,
        _ => dpi / 96.0,
    };
    match flatten_curves(svg, FLATTEN_PX / ppu) {
        Some(flat) => parse_tree(&flat, dpi),
        None => Ok(tree),
    }
}

/// Curve flattening tolerance handed to resvg, in pixels.
const FLATTEN_PX: f64 = 0.02;

/// The width of the root element's `viewBox`.
fn view_box_width(svg: &str) -> Option<f64> {
    let root = &svg[svg.find("<svg")?..];
    let root = &root[..root.find('>')?];
    let vb = &root[root.find("viewBox=\"")? + 9..];
    vb[..vb.find('"')?].split([' ', ',']).filter(|s| !s.is_empty()).nth(2)?.parse().ok()
}

/// Every `<path d="…">` with curves, flattened to `tol` user units; `None` when
/// there are no curves.
///
/// tiny-skia strokes a curve through quadratic approximations of its offsets
/// accurate to only ¼ px (`1 / (4 · scale)`), so a stroked centreline or edge
/// (Painted bodies and kerbs, True kerbs) would be up to ¼ px off the exact
/// offset a True body fills, and kerb widths would wobble by as much along every
/// curve. Strokes of straight segments are exact, so curves are flattened
/// first, finely enough (1/50 px) that the polyline is the curve at the output
/// resolution.
fn flatten_curves(svg: &str, tol: f64) -> Option<String> {
    use knotwork_geom::kurbo::{BezPath, PathEl, Vec2};
    let mut out = String::with_capacity(svg.len() * 4);
    let mut rest = svg;
    let mut changed = false;
    while let Some(i) = rest.find("<path") {
        let Some(tag_len) = rest[i..].find('>') else { break };
        let tag = &rest[i..i + tag_len];
        let Some(j) = tag.find(" d=\"").map(|j| i + j + 4) else {
            out.push_str(&rest[..i + tag_len]);
            rest = &rest[i + tag_len..];
            continue;
        };
        let Some(k) = rest[j..].find('"').map(|k| j + k) else { break };
        out.push_str(&rest[..j]);
        let d = &rest[j..k];
        match BezPath::from_svg(d) {
            Ok(p) if p.elements().iter().any(|e| matches!(e, PathEl::QuadTo(..) | PathEl::CurveTo(..))) => {
                let mut flat = BezPath::new();
                knotwork_geom::kurbo::flatten(p.iter(), tol, |el| flat.push(el));
                knotwork_geom::write_path_data(&mut out, &flat, Vec2::ZERO, 4);
                changed = true;
            }
            _ => out.push_str(d),
        }
        rest = &rest[k..];
    }
    out.push_str(rest);
    changed.then_some(out)
}

fn pixels(tree: &usvg::Tree, w: u32, h: u32, raster: &RasterOptions) -> Result<RgbaImage, Error> {
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or_else(|| Error::Encode("empty pixmap".to_string()))?;
    if let Some(c) = raster.background {
        pixmap.fill(tiny_skia::Color::from_rgba8(c.0, c.1, c.2, c.3));
    }
    let s = tree.size();
    let ts = tiny_skia::Transform::from_scale(w as f32 / s.width(), h as f32 / s.height());
    resvg::render(tree, ts, &mut pixmap.as_mut());
    let mut data = Vec::with_capacity(pixmap.data().len());
    for p in pixmap.pixels() {
        let c = p.demultiply();
        data.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Ok(RgbaImage { width: w, height: h, data, dpi: raster.dpi })
}

fn write_png(
    w: u32,
    h: u32,
    colour: png::ColorType,
    depth: png::BitDepth,
    data: &[u8],
    dpi: f64,
) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(colour);
    enc.set_depth(depth);
    let ppm = libm::round(dpi / 0.0254);
    let ppm = if ppm.is_finite() { ppm.clamp(1.0, f64::from(u32::MAX)) as u32 } else { 3780 };
    enc.set_pixel_dims(Some(png::PixelDimensions { xppu: ppm, yppu: ppm, unit: png::Unit::Meter }));
    let err = |e: png::EncodingError| Error::Encode(e.to_string());
    let mut writer = enc.write_header().map_err(err)?;
    writer.write_image_data(data).map_err(err)?;
    writer.finish().map_err(err)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usvg_px_is_the_width_usvg_computes() {
        // The one-parse path derives its flattening tolerance from `usvg_px`
        // where the two-parse path reads `tree.size()`: they must agree.
        for mm in [1.0, 10.0, 12.345, 123.456, 210.0, 297.0, 1000.001, 2500.5] {
            for dpi in [72.0, 96.0, 150.0, 300.0, 600.0, 1200.0] {
                let sw = knotwork_geom::format_number(mm, 3);
                let svg = alloc::format!(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{sw}mm\" height=\"{sw}mm\" viewBox=\"0 0 {sw} {sw}\"/>"
                );
                let tree = parse_tree(&svg, dpi).unwrap();
                let parsed: f64 = sw.parse().unwrap();
                assert_eq!(f64::from(tree.size().width()), usvg_px(parsed, dpi), "{mm} mm at {dpi} dpi");
            }
        }
    }
}
