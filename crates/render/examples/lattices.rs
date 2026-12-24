//! Renders the Polar and lattice Sources to
//! `$KNOTWORK_RENDER_OUT/lattice-*.{svg,png}` (default `<temp>/knotwork`) for visual
//! inspection: `cargo run -p knotwork-render --features raster --example lattices`.

use std::fs;

use knotwork_core::{Axis, Break, Design, Half, LatticeSource, Pivot, PolarSource, Wrap};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Rgba, Style, layout};
use knotwork_render::{DrawMode, RasterOptions, SvgOptions, View, to_png, to_svg};

fn cases() -> Vec<(&'static str, Design)> {
    let mut broken_annulus = PolarSource::annulus(12, Half::int(2));
    for x in [1, 7, 13, 19] {
        broken_annulus.breaks.insert(Pivot::new(x, 2), Break::Vertical);
    }
    let mut cyl = LatticeSource::wrapped(8, 2, Wrap::Cylinder { axis: Axis::Y });
    cyl.breaks.insert(Pivot::new(4, 3), Break::Horizontal);
    vec![
        ("annulus-1x3", Design::polar(PolarSource::annulus(3, Half::int(1)))),
        ("annulus-2x6", Design::polar(PolarSource::annulus(6, Half::int(2)))),
        ("annulus-1.5x3", Design::polar(PolarSource::annulus(3, Half(3)))),
        ("annulus-2.5x12", Design::polar(PolarSource::annulus(12, Half(5)))),
        ("annulus-2x12-breaks", Design::polar(broken_annulus)),
        ("disc-3x8", Design::polar(PolarSource::disc(8, 3))),
        ("rosette-3x12-k4", Design::polar(PolarSource::rosette(12, 3, 4))),
        ("triangle-4", Design::lattice(LatticeSource::triangle(4))),
        ("hex-2", Design::lattice(LatticeSource::hexagon(2))),
        ("tilted-4x4", Design::lattice(LatticeSource::tilted(4, 4))),
        ("torus-4x4", Design::lattice(LatticeSource::wrapped(4, 4, Wrap::Torus))),
        ("torus-3x3", Design::lattice(LatticeSource::wrapped(3, 3, Wrap::Torus))),
        ("cylinder-8x2", Design::lattice(cyl)),
        ("open-4x4", open_all(4, 4)),
        ("hex-0", Design::lattice(LatticeSource::hexagon(0))),
        ("hex-1", Design::lattice(LatticeSource::hexagon(1))),
    ]
}

fn main() {
    let out = std::env::var_os("KNOTWORK_RENDER_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    let only = std::env::var("KNOTWORK_ONLY").ok();
    fs::create_dir_all(&out).unwrap();
    let style = Style::default();
    let dpi: f64 = std::env::var("KNOTWORK_DPI").ok().and_then(|v| v.parse().ok()).unwrap_or(200.0);
    for (name, design) in cases() {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let knot = design.weave().unwrap();
        for (suffix, mode, view) in
            [("", None, View::finished()), ("-true", Some(GeometryMode::True), View::Finished { mode: DrawMode::True })]
        {
            let lo = LayoutOptions { mode, ..Default::default() };
            let scene = layout(&knot, &design, &style, Purpose::Screen, &lo).unwrap_or_else(|e| panic!("{name}: {e}"));
            let opts = SvgOptions { generator: None, ..Default::default() };
            let svg = to_svg(&scene, &view, &style, &opts).unwrap();
            fs::write(out.join(format!("lattice-{name}{suffix}.svg")), &svg).unwrap();
            let png = to_png(
                &scene,
                &view,
                &style,
                &opts,
                &RasterOptions { dpi, background: Some(Rgba::WHITE), ..Default::default() },
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
            fs::write(out.join(format!("lattice-{name}{suffix}.png")), &png).unwrap();
            if suffix.is_empty() {
                println!(
                    "{name}: {} — {} strands, {} crossings, {}; warnings {:?}",
                    scene.summary.source_label,
                    scene.summary.strands,
                    scene.summary.crossings,
                    scene.summary.validity,
                    scene.warnings
                );
            }
        }
    }
}

#[allow(dead_code)]
fn open_all(c: u32, r: u32) -> Design {
    let mut g = knotwork_core::GridSource::new(c, r);
    g.border = knotwork_core::Border::Open { sides: knotwork_core::SideSet::ALL };
    Design::grid(g)
}
