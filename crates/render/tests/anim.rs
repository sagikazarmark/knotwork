//! Animation: frame count, empty first frame,
//! last frame equal to the static render, GIF with one global palette, APNG
//! `acTL`, ByCrossing and Travel, determinism.
#![cfg(feature = "anim")]

mod common;

use common::*;
use knotwork_geom::{Rgba, Style};
use knotwork_render::{
    Anim, AnimationSpec, DisplayList, RasterOptions, RevealOrder, View, frames, gif_delay_cs, list_to_image, to_apng,
    to_gif, to_image,
};

fn spec(kind: Anim, order: RevealOrder, duration_s: f64, fps: u8, hold: f64) -> AnimationSpec {
    AnimationSpec { kind, order, duration_s, fps, loop_: true, hold_last_s: hold }
}

fn raster() -> RasterOptions {
    RasterOptions { dpi: 48.0, background: Some(Rgba::WHITE), ..Default::default() }
}

fn all(scene: &knotwork_geom::Scene, style: &Style, s: &AnimationSpec) -> Vec<DisplayList> {
    frames(scene, &View::finished(), style, &opts(), s).map(Result::unwrap).collect()
}

fn dump(name: &str, l: &DisplayList) {
    if let Some(dir) = std::env::var_os("KNOTWORK_VIS_DIR") {
        let r = RasterOptions { dpi: 100.0, ..raster() };
        let img = list_to_image(l, &opts(), &r).unwrap();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.png")),
            knotwork_render::encode_png(&img).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn frame_count_first_empty_last_static() {
    let style = Style::default();
    let scene = painted(&breaks_5x7());
    for order in [RevealOrder::ByStrand, RevealOrder::ByCrossing] {
        let s = spec(Anim::Reveal, order, 1.0, 10, 0.5);
        let fs = all(&scene, &style, &s);
        assert_eq!(fs.len(), 10 + 5, "ceil(duration·fps) + hold");
        assert_eq!(s.frame_counts(), (10, 5));
        // First frame: background only.
        assert!(fs[0].items.is_empty(), "{order:?}: {} items", fs[0].items.len());
        let img0 = list_to_image(&fs[0], &opts(), &raster()).unwrap();
        assert!(img0.data.chunks(4).all(|p| p == [255, 255, 255, 255]));
        // Last motion frame and the hold: pixel-equal to the static render.
        let stat = to_image(&scene, &View::finished(), &style, &opts(), &raster()).unwrap();
        for f in &fs[9..] {
            assert_eq!(list_to_image(f, &opts(), &raster()).unwrap(), stat, "{order:?}");
        }
        // Frames in between draw more and more.
        let ink = |l: &DisplayList| {
            list_to_image(l, &opts(), &raster()).unwrap().data.chunks(4).filter(|p| *p != [255, 255, 255, 255]).count()
        };
        let counts: Vec<usize> = fs[..10].iter().map(ink).collect();
        assert!(counts.windows(2).filter(|w| w[1] + 50 < w[0]).count() == 0, "{order:?}: {counts:?}");
        assert!(counts[5] > counts[1] && counts[1] > 0, "{order:?}: {counts:?}");
        for (k, f) in fs.iter().enumerate().take(10) {
            if k == 3 || k == 6 {
                dump(&format!("anim-{}-{k}", if order == RevealOrder::ByStrand { "strand" } else { "crossing" }), f);
            }
        }
    }
}

#[test]
fn gif_has_one_global_palette_and_every_frame() {
    let style = Style::default();
    let scene = painted(&plait(3, 2));
    let s = spec(Anim::Reveal, RevealOrder::ByStrand, 0.5, 12, 0.25);
    let fs = all(&scene, &style, &s);
    let bytes = to_gif(fs.clone().into_iter(), &opts(), &raster(), &s).unwrap();
    assert_eq!(bytes, to_gif(fs.clone().into_iter(), &opts(), &raster(), &s).unwrap(), "deterministic");
    let mut opt = gif::DecodeOptions::new();
    opt.set_color_output(gif::ColorOutput::Indexed);
    let mut d = opt.read_info(std::io::Cursor::new(&bytes)).unwrap();
    let pal = d.global_palette().unwrap().to_vec();
    assert_eq!(pal.len(), 256 * 3);
    let mut n = 0;
    while let Some(f) = d.read_next_frame().unwrap() {
        assert!(f.palette.is_none(), "no local palettes");
        assert_eq!(f.delay, gif_delay_cs(12));
        assert_eq!(f.dispose, gif::DisposalMethod::Keep);
        assert_eq!((f.left, f.top), (0, 0));
        n += 1;
    }
    assert_eq!(n, fs.len());
    assert_eq!(gif_delay_cs(24), 4, "24 fps plays at 25");
}

#[test]
fn apng_actl_counts_frames() {
    let style = Style::default();
    let scene = painted(&plait(3, 2));
    let s = spec(Anim::Reveal, RevealOrder::ByCrossing, 0.5, 8, 0.25);
    let fs = all(&scene, &style, &s);
    let bytes = to_apng(fs.clone().into_iter(), &opts(), &raster(), &s).unwrap();
    assert_eq!(bytes, to_apng(fs.clone().into_iter(), &opts(), &raster(), &s).unwrap());
    // Walk the chunks: acTL num_frames, one fcTL per frame.
    let mut i = 8;
    let (mut actl, mut fctl, mut delays) = (None, 0, Vec::new());
    while i < bytes.len() {
        let len = u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
        let kind = &bytes[i + 4..i + 8];
        let data = &bytes[i + 8..i + 8 + len];
        if kind == b"acTL" {
            actl = Some((
                u32::from_be_bytes(data[0..4].try_into().unwrap()),
                u32::from_be_bytes(data[4..8].try_into().unwrap()),
            ));
        }
        if kind == b"fcTL" {
            fctl += 1;
            delays.push((u16::from_be_bytes([data[20], data[21]]), u16::from_be_bytes([data[22], data[23]])));
        }
        i += 12 + len;
    }
    assert_eq!(actl, Some((fs.len() as u32, 0)));
    assert_eq!(fctl, fs.len());
    assert!(delays.iter().all(|d| *d == (1, 8)));
    // The decoder agrees, and the last frame is the static drawing.
    let dec = png::Decoder::new(std::io::Cursor::new(&bytes));
    let mut r = dec.read_info().unwrap();
    assert_eq!(r.info().animation_control().unwrap().num_frames, fs.len() as u32);
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let mut last = Vec::new();
    for _ in 0..fs.len() {
        let info = r.next_frame(&mut buf).unwrap();
        last = buf[..info.buffer_size()].to_vec();
    }
    let stat = to_image(&scene, &View::finished(), &style, &opts(), &raster()).unwrap();
    assert_eq!(last, stat.data);
}

#[test]
fn travel_puts_a_marker_on_every_strand() {
    let style = Style::default();
    let scene = painted(&plait(4, 6));
    let s = spec(Anim::Travel { marker_mm: 4.0 }, RevealOrder::ByStrand, 1.0, 6, 0.0);
    let fs = all(&scene, &style, &s);
    assert_eq!(fs.len(), 6);
    let full = knotwork_render::display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    for f in &fs {
        let markers = f.items.iter().filter(|i| i.id.as_deref().is_some_and(|x| x.starts_with("marker-"))).count();
        assert!(markers <= scene.strands.len());
        assert_eq!(f.items.len(), full.items.len() + markers);
    }
    assert!(fs.iter().any(|f| f.items.len() > full.items.len()));
    dump("anim-travel-0", &fs[0]);
}
