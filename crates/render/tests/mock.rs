//! The painted-wall mock preview.
#![cfg(feature = "raster")]

mod common;

use common::*;
use knotwork_geom::{Rgb, Rgba, Style};
use knotwork_render::mock::{fbm, value_noise};
use knotwork_render::{RasterOptions, View, WallPreview, to_image, wall_preview};

#[test]
fn noise_is_bounded_smooth_and_seeded() {
    for i in 0..200 {
        let (x, y) = (f64::from(i) * 0.37, f64::from(i) * 0.91);
        let v = value_noise(x, y, 7);
        assert!((0.0..=1.0).contains(&v));
        let f = fbm(x, y, 3.0, 4, 7);
        assert!((0.0..=1.0).contains(&f));
        assert!((value_noise(x, y, 7) - value_noise(x + 1e-6, y, 7)).abs() < 1e-3);
    }
    assert_ne!(value_noise(0.5, 0.5, 1), value_noise(0.5, 0.5, 2));
}

#[test]
fn wall_preview_paints_the_knot_on_plaster() {
    let style = Style::default();
    let scene = painted(&breaks_5x7());
    let raster = RasterOptions { dpi: 100.0, background: None, ..Default::default() };
    let paint = to_image(&scene, &View::finished(), &style, &opts(), &raster).unwrap();
    let spec = WallPreview::default();
    let wall = wall_preview(&paint, &spec);
    let m = (10.0_f64 / 25.4 * 100.0).round() as u32;
    assert_eq!((wall.width, wall.height), (paint.width + 2 * m, paint.height + 2 * m));
    assert!(wall.data.chunks(4).all(|p| p[3] == 255), "opaque");
    // The margin is plaster: close to the plaster colour.
    let c = wall.get(2, 2);
    let Rgb(r, g, b) = spec.plaster;
    assert!(
        (i32::from(c.0) - i32::from(r)).abs() < 60
            && (i32::from(c.1) - i32::from(g)).abs() < 40
            && (i32::from(c.2) - i32::from(b)).abs() < 40,
        "{c:?}"
    );
    // Where the drawing is opaque and away from edges the wall shows its colour, shaded.
    let mut close = 0;
    let mut total = 0;
    for y in 5..paint.height - 5 {
        for x in 5..paint.width - 5 {
            let p = paint.get(x, y);
            let around = [(x - 3, y), (x + 3, y), (x, y - 3), (x, y + 3)].iter().all(|&(a, b)| paint.get(a, b) == p);
            if p.3 == 255 && around {
                total += 1;
                let q = wall.get(x + m, y + m);
                let d = (i32::from(p.0) - i32::from(q.0)).abs()
                    + (i32::from(p.1) - i32::from(q.1)).abs()
                    + (i32::from(p.2) - i32::from(q.2)).abs();
                close += usize::from(d < 90);
            }
        }
    }
    assert!(total > 100 && close * 10 > total * 9, "{close} of {total}");
    assert_eq!(wall, wall_preview(&paint, &spec), "deterministic");
    assert_ne!(wall, wall_preview(&paint, &WallPreview { seed: 3, ..spec }));
    if let Some(dir) = std::env::var_os("KNOTWORK_VIS_DIR") {
        let png = knotwork_render::encode_png(&wall).unwrap();
        std::fs::write(std::path::Path::new(&dir).join("mock-wall.png"), png).unwrap();
        // A darker wall with a one-colour knot.
        let s2 = Style { colouring: knotwork_geom::Colouring::Single(Rgba(0x9b, 0x2d, 0x20, 255)), ..Style::default() };
        let p2 = to_image(&scene, &View::finished(), &s2, &opts(), &raster).unwrap();
        let w2 = wall_preview(&p2, &WallPreview { plaster: Rgb(0xd8, 0xc8, 0xa8), texture: 0.8, ..spec });
        std::fs::write(
            std::path::Path::new(&dir).join("mock-wall-ochre.png"),
            knotwork_render::encode_png(&w2).unwrap(),
        )
        .unwrap();
    }
}
