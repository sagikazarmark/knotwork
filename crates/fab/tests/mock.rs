//! Mock previews: stitched charts and engraved heightmaps.

mod common;

use common::*;
use knotwork_core::{Design, GridSource};
use knotwork_fab::{
    BeadKind, BeadSpec, ChartMode, ChartSpec, EngraveFinish, EngravePreview, Gauge, HeightmapSpec, StitchPreview,
    chart, engraved_preview, heightmap, shipped_material, stitched_preview,
};
use knotwork_geom::{GeometryMode, Purpose, Rgba};
use knotwork_render::RgbaImage;

fn grid() -> (GridSource, knotwork_core::Knot) {
    let g = GridSource::new(3, 2);
    let k = Design::grid(g.clone()).weave().unwrap();
    (g, k)
}

fn dump(name: &str, img: &RgbaImage) {
    #[cfg(feature = "raster")]
    if let Some(dir) = std::env::var_os("KNOTWORK_VIS_DIR") {
        let png = knotwork_render::encode_png(img).unwrap();
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.png")), png).unwrap();
    }
    let _ = (name, img);
}

fn opaque(img: &RgbaImage) -> bool {
    img.data.chunks(4).all(|p| p[3] == 255)
}

fn dist(a: Rgba, b: [u8; 3]) -> i32 {
    (i32::from(a.0) - i32::from(b[0])).abs()
        + (i32::from(a.1) - i32::from(b[1])).abs()
        + (i32::from(a.2) - i32::from(b[2])).abs()
}

#[test]
fn cross_stitch_preview_draws_each_stitch_in_its_thread() {
    let (g, k) = grid();
    let model = chart(&g, &k, &ChartSpec::for_grid(&g), Some(shipped_material("aida_14").unwrap())).unwrap();
    let spec = StitchPreview::default();
    let img = stitched_preview(&model, &spec);
    let p = spec.px_per_stitch;
    assert_eq!(img.width, ((model.cols_st as f64 + 8.5) * f64::from(p)).ceil() as u32);
    assert!(opaque(&img));
    assert!((img.dpi - 14.0 / model.pitch_mm[0] * 25.4).abs() < 1e-9);
    // The centre of every stitched cell is near its thread colour.
    let cols = model.cols_st as usize;
    let mut checked = 0;
    for (i, cell) in model.cells.iter().enumerate() {
        let Some(li) = cell else { continue };
        let row = &model.legend[usize::from(*li)];
        let Some(t) = row.thread else { continue };
        let (x, y) = ((i % cols) as u32 + 4, (i / cols) as u32 + 4);
        let c = img.get(x * p + p / 2, y * p + p / 2);
        assert!(dist(c, t.rgb) < 120, "cell {i}: {c:?} vs {:?}", t.rgb);
        checked += 1;
    }
    assert!(checked > 10);
    // Fabric holes at stitch corners in the margin are darker than the fabric.
    let hole = img.get(p, p);
    let cloth = img.get(p + p / 2, p + p / 2);
    assert!(u32::from(hole.0) + 30 < u32::from(cloth.0), "{hole:?} {cloth:?}");
    assert_eq!(img, stitched_preview(&model, &spec), "deterministic");
    dump("mock-stitched", &img);
}

#[test]
fn knit_and_bead_previews() {
    let (g, k) = grid();
    for (name, mode) in [
        ("mock-knit", ChartMode::Knit(Gauge::new(22.0, 30.0))),
        ("mock-beads", ChartMode::Bead(BeadSpec::delica(BeadKind::Peyote))),
    ] {
        let spec = ChartSpec { mode, ..ChartSpec::for_grid(&g) };
        let model = chart(&g, &k, &spec, None).unwrap();
        let img = stitched_preview(&model, &StitchPreview::default());
        assert!(opaque(&img));
        // Non-square stitches keep the chart's aspect.
        let aspect = model.pitch_mm[1] / model.pitch_mm[0];
        let h = ((model.rows_st as f64 + 8.5) * 14.0 * aspect).ceil() as u32;
        assert_eq!(img.height, h, "{name}");
        dump(name, &img);
    }
}

#[test]
fn engraved_preview_lights_the_relief() {
    let d = breaks_5x7();
    let s = scene(&d, Purpose::Cnc, Some(GeometryMode::True));
    let map = heightmap(&s, &HeightmapSpec { px_per_mm: 6.0, ..HeightmapSpec::default() }).unwrap();
    for finish in [EngraveFinish::Wood, EngraveFinish::Metal] {
        let spec = EngravePreview { finish, ..EngravePreview::default() };
        let img = engraved_preview(&map, &spec);
        assert_eq!((img.width, img.height), (map.width_px, map.height_px));
        assert!(opaque(&img));
        assert!((img.dpi - 6.0 * 25.4).abs() < 1e-9);
        // Raised ribbon tops are brighter than the cut floor on average.
        let (mut top, mut nt, mut floor, mut nf) = (0u64, 0u64, 0u64, 0u64);
        for (i, h) in map.heights.iter().enumerate() {
            let p = &img.data[4 * i..4 * i + 3];
            let l = u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2]);
            if *h > 0.8 * map.max_height_mm as f32 {
                top += l;
                nt += 1;
            } else if *h == 0.0 {
                floor += l;
                nf += 1;
            }
        }
        assert!(nt > 0 && nf > 0);
        assert!(top / nt > floor / nf, "{finish:?}: {} vs {}", top / nt, floor / nf);
        assert_eq!(img, engraved_preview(&map, &spec), "deterministic");
        dump(if finish == EngraveFinish::Wood { "mock-engraved-wood" } else { "mock-engraved-metal" }, &img);
    }
}
