//! Layered export: the named layers of a Finished drawing, the
//! per-layer PNG set, and the PSD writer checked by a minimal PSD reader
//! (header, resources, layer records, RLE channels, composite).
#![cfg(feature = "raster")]

mod common;

use common::*;
use knotwork_geom::{Colouring, Kerb, Paint, Quantity, Rgba, StrokeStyle, Style, Unit};
use knotwork_render::{LayerImage, LayeredOptions, RgbaImage, layer_pngs, layered_images, packbits, write_psd};

// ───────────────────────── a minimal PSD reader ─────────────────────────

struct Cur<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Cur<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_be_bytes(self.take(2).try_into().unwrap())
    }
    fn i16(&mut self) -> i16 {
        i16::from_be_bytes(self.take(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_be_bytes(self.take(4).try_into().unwrap())
    }
}

fn unpackbits(mut src: &[u8], n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let h = src[0] as i8;
        src = &src[1..];
        if h >= 0 {
            let k = h as usize + 1;
            out.extend_from_slice(&src[..k]);
            src = &src[k..];
        } else if h != -128 {
            let k = 1 - h as isize;
            out.extend(std::iter::repeat_n(src[0], k as usize));
            src = &src[1..];
        }
    }
    assert!(src.is_empty(), "row data longer than its count");
    out
}

/// RLE planes of `rows` rows of `width` bytes: counts then data.
fn rle_planes(c: &mut Cur, planes: usize, rows: usize, width: usize) -> Vec<Vec<u8>> {
    let counts: Vec<usize> = (0..planes * rows).map(|_| c.u16() as usize).collect();
    let mut out = vec![Vec::with_capacity(rows * width); planes];
    for p in 0..planes {
        for r in 0..rows {
            let row = c.take(counts[p * rows + r]);
            out[p].extend(unpackbits(row, width));
        }
    }
    out
}

struct Layer {
    name: String,
    unicode: Option<String>,
    rect: (i32, i32, i32, i32),
    hidden: bool,
    rgba: Vec<u8>,
}

struct Psd {
    w: u32,
    h: u32,
    dpi: f64,
    layers: Vec<Layer>,
    composite: Vec<u8>,
}

fn read_psd(b: &[u8]) -> Psd {
    let mut c = Cur { b, at: 0 };
    assert_eq!(c.take(4), b"8BPS");
    assert_eq!(c.u16(), 1);
    assert_eq!(c.take(6), &[0; 6]);
    assert_eq!(c.u16(), 4, "R, G, B, alpha");
    let h = c.u32();
    let w = c.u32();
    assert_eq!(c.u16(), 8);
    assert_eq!(c.u16(), 3, "RGB");
    assert_eq!(c.u32(), 0, "no colour-mode data");
    let res_len = c.u32() as usize;
    let res_end = c.at + res_len;
    let mut dpi = 0.0;
    while c.at < res_end {
        assert_eq!(c.take(4), b"8BIM");
        let id = c.u16();
        let nl = c.u8() as usize;
        c.take(nl + usize::from((nl + 1) % 2 == 1));
        let size = c.u32() as usize;
        let data = c.take(size + size % 2);
        if id == 0x03ED {
            dpi = f64::from(u32::from_be_bytes(data[..4].try_into().unwrap())) / 65536.0;
        }
    }
    let lmi_len = c.u32() as usize;
    let lmi_end = c.at + lmi_len;
    let info_len = c.u32() as usize;
    let info_end = c.at + info_len;
    let n = c.i16().unsigned_abs() as usize;
    let mut recs = Vec::new();
    for _ in 0..n {
        let (t, l, bo, r) = (c.u32() as i32, c.u32() as i32, c.u32() as i32, c.u32() as i32);
        let nch = c.u16() as usize;
        let chans: Vec<(i16, usize)> = (0..nch).map(|_| (c.i16(), c.u32() as usize)).collect();
        assert_eq!(c.take(4), b"8BIM");
        assert_eq!(c.take(4), b"norm");
        let _opacity = c.u8();
        let _clip = c.u8();
        let flags = c.u8();
        c.u8();
        let extra = c.u32() as usize;
        let extra_end = c.at + extra;
        let mask = c.u32() as usize;
        c.take(mask);
        let ranges = c.u32() as usize;
        c.take(ranges);
        let nl = c.u8() as usize;
        let name = String::from_utf8(c.take(nl).to_vec()).unwrap();
        let mut padded = 1 + nl;
        while !padded.is_multiple_of(4) {
            c.u8();
            padded += 1;
        }
        let mut unicode = None;
        while c.at < extra_end {
            assert_eq!(c.take(4), b"8BIM");
            let key = c.take(4).to_vec();
            let len = c.u32() as usize;
            let data = c.take(len);
            if key == b"luni" {
                let k = u32::from_be_bytes(data[..4].try_into().unwrap()) as usize;
                let units: Vec<u16> = (0..k).map(|i| u16::from_be_bytes([data[4 + 2 * i], data[5 + 2 * i]])).collect();
                unicode = Some(String::from_utf16(&units).unwrap());
            }
        }
        recs.push((name, unicode, (t, l, bo, r), flags & 2 != 0, chans));
    }
    let mut layers = Vec::new();
    for (name, unicode, rect, hidden, chans) in recs {
        let (lw, lh) = ((rect.3 - rect.1) as usize, (rect.2 - rect.0) as usize);
        let mut planes = std::collections::BTreeMap::new();
        for (id, len) in chans {
            let start = c.at;
            let comp = c.u16();
            let plane = if lw * lh == 0 {
                Vec::new()
            } else if comp == 1 {
                rle_planes(&mut c, 1, lh, lw).remove(0)
            } else {
                assert_eq!(comp, 0);
                c.take(lw * lh).to_vec()
            };
            assert_eq!(c.at - start, len, "channel length of {name}");
            planes.insert(id, plane);
        }
        // Back to a full-canvas RGBA image.
        let mut rgba = vec![0u8; 4 * w as usize * h as usize];
        for y in 0..lh {
            for x in 0..lw {
                let i = 4 * ((y + rect.0 as usize) * w as usize + x + rect.1 as usize);
                for (k, id) in [(0, 0i16), (1, 1), (2, 2), (3, -1)] {
                    rgba[i + k] = planes[&id][y * lw + x];
                }
            }
        }
        layers.push(Layer { name, unicode, rect, hidden, rgba });
    }
    assert!(c.at <= info_end);
    c.at = info_end;
    assert_eq!(c.u32(), 0, "no global layer mask");
    assert_eq!(c.at, lmi_end);
    assert_eq!(c.u16(), 1, "RLE composite");
    let planes = rle_planes(&mut c, 4, h as usize, w as usize);
    assert_eq!(c.at, b.len(), "nothing after the composite");
    let mut composite = vec![0u8; 4 * w as usize * h as usize];
    for i in 0..(w * h) as usize {
        for k in 0..4 {
            composite[4 * i + k] = planes[k][i];
        }
    }
    Psd { w, h, dpi, layers, composite }
}

// ───────────────────────── tests ─────────────────────────

fn kerbed_style() -> Style {
    Style {
        stroke: StrokeStyle::Ribbon {
            outline: Some(Kerb {
                width: Quantity { value: 0.15, unit: Unit::WidthRatio },
                colour: Paint::Colour(Rgba::BLACK),
            }),
        },
        colouring: Colouring::PerStrand { overrides: Default::default() },
        ..Style::default()
    }
}

fn lo(dpi: f64) -> LayeredOptions {
    LayeredOptions { raster: knotwork_render::RasterOptions { dpi, ..Default::default() }, ..LayeredOptions::default() }
}

#[test]
fn packbits_round_trips() {
    let rows: Vec<Vec<u8>> = vec![
        vec![],
        vec![7],
        vec![1, 1],
        vec![1, 2, 3, 3, 3, 4],
        (0..300).map(|i| (i / 7) as u8).collect(),
        vec![9; 1000],
        (0..1000).map(|i| (i * 37 % 251) as u8).collect(),
    ];
    for r in rows {
        let p = packbits(&r);
        assert_eq!(unpackbits(&p, r.len()), r);
    }
}

#[test]
fn layers_are_named_and_composite_to_the_true_render() {
    let style = kerbed_style();
    let scene = trued(&plait(4, 6));
    let (layers, merged) = layered_images(&scene, &style, &opts(), &lo(96.0)).unwrap();
    let names: Vec<&str> = layers.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names[0], "background");
    assert!(names.contains(&"outline"), "{names:?}");
    let fills: Vec<&&str> = names.iter().filter(|n| n.starts_with("fill #")).collect();
    // One fill layer per strand colour.
    let colours: std::collections::BTreeSet<_> =
        knotwork_render::resolve_colours(&scene, &style.colouring, &style.palette).0.into_iter().collect();
    assert_eq!(fills.len(), colours.len(), "{names:?}");
    assert!(names.contains(&"stencil-line") && names.contains(&"guides"), "{names:?}");
    for l in &layers {
        assert_eq!((l.image.width, l.image.height), (merged.width, merged.height), "{}", l.name);
        assert_eq!(l.visible, !matches!(l.name.as_str(), "stencil-line" | "guides"));
    }
    // The composite of the visible layers is the True render.
    let raster = knotwork_render::RasterOptions { dpi: 96.0, background: style.background, ..Default::default() };
    let view = knotwork_render::View::Finished { mode: knotwork_render::DrawMode::True };
    let full = knotwork_render::to_image(&scene, &view, &style, &opts(), &raster).unwrap();
    let diff = full
        .data
        .chunks(4)
        .zip(merged.data.chunks(4))
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| (i16::from(*x) - i16::from(*y)).abs() > 3));
    let n = diff.count();
    let total = (full.width * full.height) as usize;
    assert!((n as f64) < 0.01 * total as f64, "{n} of {total} pixels differ beyond anti-aliasing");
}

#[test]
fn psd_parses_back_layer_by_layer() {
    let style = kerbed_style();
    let scene = trued(&breaks_5x7());
    let (mut layers, merged) = layered_images(&scene, &style, &opts(), &lo(72.0)).unwrap();
    layers.push(LayerImage {
        name: "Ünïcode".to_string(),
        image: RgbaImage::new(merged.width, merged.height, Rgba(0, 0, 0, 0), 72.0),
        visible: true,
    });
    let bytes = write_psd(&layers, &merged);
    assert_eq!(bytes, write_psd(&layers, &merged), "deterministic");
    let psd = read_psd(&bytes);
    assert_eq!((psd.w, psd.h), (merged.width, merged.height));
    assert!((psd.dpi - 72.0).abs() < 1e-3);
    assert_eq!(psd.layers.len(), layers.len());
    for (a, b) in psd.layers.iter().zip(&layers) {
        assert_eq!(a.unicode.as_deref(), Some(b.name.as_str()));
        assert_eq!(a.hidden, !b.visible);
        // Pixels inside the bounds equal; outside the bounds transparent.
        for (i, (p, q)) in a.rgba.chunks(4).zip(b.image.data.chunks(4)).enumerate() {
            if q[3] == 0 {
                assert_eq!(p[3], 0, "{} pixel {i}", b.name);
            } else {
                assert_eq!(p, q, "{} pixel {i}", b.name);
            }
        }
    }
    let empty = psd.layers.last().unwrap();
    assert_eq!(empty.rect, (0, 0, 0, 0));
    assert_eq!(empty.name, "?n?code");
    assert_eq!(psd.composite, merged.data);
    // An independent reader (the `psd` crate) agrees with ours: the header,
    // the layer records with their names and the composite — what Photoshop,
    // Procreate and GIMP would read, which no one has yet opened this in.
    let theirs = psd::Psd::from_bytes(&bytes).expect("the psd crate parses it");
    assert_eq!((theirs.width(), theirs.height()), (merged.width, merged.height));
    assert_eq!(theirs.depth(), psd::PsdDepth::Eight);
    assert_eq!(theirs.color_mode(), psd::ColorMode::Rgb);
    assert_eq!(theirs.layers().len(), layers.len());
    // The psd crate lists layers bottom-up, as the file stores them.
    for (l, ours) in theirs.layers().iter().zip(layers.iter().rev()) {
        assert_eq!(l.name(), ours.name, "layer names through the independent reader");
    }
    assert_eq!(theirs.rgba(), merged.data, "the composite through the independent reader");
    if let Some(dir) = std::env::var_os("KNOTWORK_VIS_DIR") {
        std::fs::write(std::path::Path::new(&dir).join("layers.psd"), &bytes).unwrap();
        // The layers as read back from the PSD, over white.
        for (i, l) in psd.layers.iter().enumerate() {
            let img = RgbaImage { width: psd.w, height: psd.h, data: l.rgba.clone(), dpi: 72.0 };
            let png = knotwork_render::encode_png(&img.flattened(knotwork_geom::Rgb::WHITE)).unwrap();
            std::fs::write(std::path::Path::new(&dir).join(format!("psd-layer-{i}.png")), png).unwrap();
        }
    }
}

#[test]
fn layer_png_names_are_numbered_slugs() {
    let style = kerbed_style();
    let scene = trued(&plait(2, 3));
    let (layers, _) = layered_images(&scene, &style, &opts(), &lo(48.0)).unwrap();
    let pngs = layer_pngs(&layers).unwrap();
    assert_eq!(pngs[0].0, "01-background.png");
    assert!(pngs.iter().any(|(n, _)| n.ends_with("-outline.png")));
    assert!(
        pngs.iter().any(|(n, _)| n.contains("-fill-") && n.ends_with(".png")),
        "{:?}",
        pngs.iter().map(|p| &p.0).collect::<Vec<_>>()
    );
    for (_, png) in &pngs {
        assert_eq!(&png[1..4], b"PNG");
    }
}
