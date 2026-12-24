//! Layered PSD writer: 8-bit RGB with transparency,
//! one named layer per [`LayerImage`], channel data PackBits (RLE)
//! compressed, a merged composite, and the resolution as `ResolutionInfo`
//! so the file opens at its physical size. Pure and deterministic: no
//! timestamps, no thumbnails, fixed field order.
//!
//! Layout (Adobe Photoshop File Format Specification, version 1):
//! header `8BPS` · empty colour-mode data · image resources (`0x03ED`) ·
//! layer and mask information (layer records, then each layer's channels
//! `-1` alpha, `0` R, `1` G, `2` B over the layer's tight bounds) · the
//! composite, planar R, G, B, A.

use alloc::string::String;
use alloc::vec::Vec;

use crate::types::RgbaImage;

/// One layer of a layered export: a full-canvas image with a name.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerImage {
    /// Layer name (`"background"`, `"outline"`, `"fill #e69f00"`, …).
    pub name: String,
    /// Pixels, the canvas size of the export.
    pub image: RgbaImage,
    /// Shown when the file opens (hidden layers are left out of the composite).
    pub visible: bool,
}

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// PackBits (Apple / TIFF RLE) of one row.
pub fn packbits(row: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(row.len() / 2 + 2);
    let n = row.len();
    let mut i = 0;
    while i < n {
        // A run of at least 2 equal bytes (up to 128).
        let mut run = 1;
        while i + run < n && run < 128 && row[i + run] == row[i] {
            run += 1;
        }
        if run >= 2 {
            out.push((257 - run) as u8);
            out.push(row[i]);
            i += run;
            continue;
        }
        // A literal stretch up to the next run of 2 (up to 128).
        let start = i;
        while i < n && i - start < 128 {
            if i + 1 < n && row[i + 1] == row[i] {
                break;
            }
            i += 1;
        }
        if i == start {
            // A trailing pair starts here: emit it as a run next round.
            continue;
        }
        out.push((i - start - 1) as u8);
        out.extend_from_slice(&row[start..i]);
    }
    out
}

/// The tight bounds `(top, left, bottom, right)` of a layer's non-transparent
/// pixels; `None` when it is empty.
fn bounds(img: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = (img.width, img.height);
    let (mut t, mut l, mut b, mut r) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.data[4 * (y as usize * w as usize + x as usize) + 3] != 0 {
                t = t.min(y);
                b = b.max(y + 1);
                l = l.min(x);
                r = r.max(x + 1);
            }
        }
    }
    (t != u32::MAX).then_some((t, l, b, r))
}

/// One channel of a rectangle of `img` (`k`: 0 R, 1 G, 2 B, 3 A), RLE: the
/// row byte counts then the rows, without the compression tag.
fn channel_rle(img: &RgbaImage, k: usize, rect: (u32, u32, u32, u32)) -> (Vec<u8>, Vec<u8>) {
    let (t, l, b, r) = rect;
    let mut counts = Vec::with_capacity(2 * (b - t) as usize);
    let mut data = Vec::new();
    let mut row = Vec::with_capacity((r - l) as usize);
    for y in t..b {
        row.clear();
        for x in l..r {
            row.push(img.data[4 * (y as usize * img.width as usize + x as usize) + k]);
        }
        let p = packbits(&row);
        be16(&mut counts, p.len() as u16);
        data.extend_from_slice(&p);
    }
    (counts, data)
}

/// A Pascal string padded so that length byte plus text is a multiple of `m`.
fn pascal(out: &mut Vec<u8>, s: &str, m: usize) {
    let bytes: Vec<u8> =
        s.chars().map(|c| if c.is_ascii() && !c.is_ascii_control() { c as u8 } else { b'?' }).collect();
    let n = bytes.len().min(255);
    out.push(n as u8);
    out.extend_from_slice(&bytes[..n]);
    let mut total = 1 + n;
    while !total.is_multiple_of(m) {
        out.push(0);
        total += 1;
    }
}

/// Writes a layered PSD of `layers` (bottom first) over `composite` (the
/// merged image every PSD carries; readers that ignore layers show it).
/// Every layer must have the composite's size. Names are written as
/// Pascal strings (ASCII, `?` for others) and in full as Unicode (`luni`).
pub fn write_psd(layers: &[LayerImage], composite: &RgbaImage) -> Vec<u8> {
    let (w, h) = (composite.width, composite.height);
    let mut out = Vec::new();
    // ── header ──
    out.extend_from_slice(b"8BPS");
    be16(&mut out, 1);
    out.extend_from_slice(&[0; 6]);
    be16(&mut out, 4); // R, G, B, alpha
    be32(&mut out, h);
    be32(&mut out, w);
    be16(&mut out, 8);
    be16(&mut out, 3); // RGB
    // ── colour mode data ──
    be32(&mut out, 0);
    // ── image resources: ResolutionInfo (0x03ED) ──
    let mut res = Vec::new();
    res.extend_from_slice(b"8BIM");
    be16(&mut res, 0x03ED);
    res.extend_from_slice(&[0, 0]); // empty name, padded to even
    be32(&mut res, 16);
    let fixed = libm::round(composite.dpi.clamp(1.0, 32_000.0) * 65_536.0) as u32;
    be32(&mut res, fixed);
    be16(&mut res, 1); // pixels per inch
    be16(&mut res, 2); // width shown in cm
    be32(&mut res, fixed);
    be16(&mut res, 1);
    be16(&mut res, 2);
    be32(&mut out, res.len() as u32);
    out.extend_from_slice(&res);
    // ── layer and mask information ──
    let mut info = Vec::new();
    be16(&mut info, layers.len() as u16);
    let mut channel_data = Vec::new();
    for layer in layers {
        let rect = bounds(&layer.image);
        let (t, l, b, r) = rect.unwrap_or((0, 0, 0, 0));
        be32(&mut info, t);
        be32(&mut info, l);
        be32(&mut info, b);
        be32(&mut info, r);
        be16(&mut info, 4);
        for (id, k) in [(-1i16, 3usize), (0, 0), (1, 1), (2, 2)] {
            let mut ch = Vec::new();
            match rect {
                Some(rc) if layer.image.width == w && layer.image.height == h => {
                    be16(&mut ch, 1);
                    let (counts, data) = channel_rle(&layer.image, k, rc);
                    ch.extend_from_slice(&counts);
                    ch.extend_from_slice(&data);
                }
                _ => be16(&mut ch, 0),
            }
            info.extend_from_slice(&id.to_be_bytes());
            be32(&mut info, ch.len() as u32);
            channel_data.extend_from_slice(&ch);
        }
        info.extend_from_slice(b"8BIMnorm");
        info.push(255); // opacity
        info.push(0); // clipping: base
        info.push(if layer.visible { 0 } else { 2 }); // flags: bit 1 = hidden
        info.push(0);
        let mut extra = Vec::new();
        be32(&mut extra, 0); // no layer mask
        be32(&mut extra, 0); // no blending ranges
        pascal(&mut extra, &layer.name, 4);
        // Unicode name.
        let units: Vec<u16> = layer.name.encode_utf16().collect();
        let mut luni = Vec::new();
        be32(&mut luni, units.len() as u32);
        for u in units {
            be16(&mut luni, u);
        }
        if luni.len() % 2 != 0 {
            luni.push(0);
        }
        extra.extend_from_slice(b"8BIMluni");
        be32(&mut extra, luni.len() as u32);
        extra.extend_from_slice(&luni);
        be32(&mut info, extra.len() as u32);
        info.extend_from_slice(&extra);
    }
    info.extend_from_slice(&channel_data);
    if info.len() % 2 != 0 {
        info.push(0);
    }
    let mut lmi = Vec::new();
    be32(&mut lmi, info.len() as u32);
    lmi.extend_from_slice(&info);
    be32(&mut lmi, 0); // global layer mask info
    be32(&mut out, lmi.len() as u32);
    out.extend_from_slice(&lmi);
    // ── composite, planar, RLE ──
    be16(&mut out, 1);
    let full = (0, 0, h, w);
    let mut counts = Vec::new();
    let mut data = Vec::new();
    for k in [0usize, 1, 2, 3] {
        let (c, d) = if w == 0 || h == 0 { (Vec::new(), Vec::new()) } else { channel_rle(composite, k, full) };
        counts.extend_from_slice(&c);
        data.extend_from_slice(&d);
    }
    out.extend_from_slice(&counts);
    out.extend_from_slice(&data);
    out
}

/// Composites visible layers, bottom first, over transparency (what
/// [`write_psd`]'s composite should be).
pub fn composite(layers: &[LayerImage], width: u32, height: u32, dpi: f64) -> RgbaImage {
    let mut out = RgbaImage::new(width, height, knotwork_geom::Rgba(0, 0, 0, 0), dpi);
    for l in layers.iter().filter(|l| l.visible) {
        for y in 0..height.min(l.image.height) {
            for x in 0..width.min(l.image.width) {
                let c = l.image.get(x, y);
                if c.3 != 0 {
                    out.blend(x, y, c, 1.0);
                }
            }
        }
    }
    out
}
