//! Cut-stencil geometry: lays out plait 4×4, solomon 2×2 and a
//! masked L as Cut stencils with the Island graph, prints Bridge and Island
//! figures, renders the Stencil preview through knotwork-render to
//! `<temp>/knotwork/stencil-*.png` and times a 20×20 stencil layout.
//!
//! `cargo run --release -p knotwork-geom --example stencil_preview`

use std::time::Instant;

use knotwork_core::{Cell, Design, GridSource};
use knotwork_geom::{LayoutOptions, Purpose, Role, Scene, Style, layout};
use knotwork_render::{RasterOptions, Rgb, Rgba, SvgOptions, View, to_png};

fn stencil(design: &Design, style: &Style) -> (Scene, f64) {
    let knot = design.weave().unwrap();
    let opts = LayoutOptions { frame_margin_mm: Some(15.0), with_islands: true, ..LayoutOptions::default() };
    let t = Instant::now();
    let s = layout(&knot, design, style, Purpose::CutStencil, &opts).unwrap();
    (s, t.elapsed().as_secs_f64() * 1e3)
}

fn report(name: &str, s: &Scene, ms: f64) {
    let g = s.islands.as_ref().unwrap();
    let (lo, hi) =
        s.bridges.iter().fold((f64::INFINITY, 0.0f64), |(lo, hi), b| (lo.min(b.min_width_mm), hi.max(b.min_width_mm)));
    let len = s.bridges.iter().map(|b| b.length_mm).fold(0.0, f64::max);
    println!(
        "{name}: {:.1} ms; {} crossings, {} windows, {} bridges (width {lo:.3}–{hi:.3} mm, length ≤ {len:.3} mm), \
         {} pieces, {} unbridged islands, {} islands after bridging",
        ms,
        s.crossings.len(),
        s.items.iter().filter(|i| i.role == Role::Window).count(),
        s.bridges.len(),
        g.nodes.len(),
        g.unbridged_island_count(),
        g.island_count(),
    );
}

fn png(name: &str, s: &Scene, style: &Style) {
    let view = View::StencilPreview {
        material: Rgb(0xd9, 0xd2, 0xc5),
        paper: Some(Rgb::WHITE),
        highlight_islands: true,
        highlight_bridges: true,
        min_bridge_mm: Some(1.5),
    };
    let raster = RasterOptions {
        dpi: if name.starts_with("solomon") { 500.0 } else { 200.0 },
        background: Some(Rgba::WHITE),
        ..RasterOptions::default()
    };
    let bytes = to_png(s, &view, style, &SvgOptions::default(), &raster).unwrap();
    let out = std::env::temp_dir().join("knotwork");
    std::fs::create_dir_all(&out).unwrap();
    let path = out.join(format!("stencil-{name}.png"));
    std::fs::write(&path, bytes).unwrap();
    println!("  wrote {}", path.display());
}

fn main() {
    let style = Style::default();
    for (name, design) in [
        ("plait-4x4", Design::grid(GridSource::new(4, 4))),
        ("solomon-2x2", Design::grid(GridSource::new(2, 2))),
        ("masked-L-6x6", {
            let mut d = Design::grid(GridSource::new(6, 6));
            for c in 2..6 {
                for r in 0..4 {
                    d.set_mask(Cell::new(c, r), true).unwrap();
                }
            }
            d
        }),
    ] {
        let (s, ms) = stencil(&design, &style);
        report(name, &s, ms);
        png(name, &s, &style);
    }
    // Gap 0, no outline: every enclosed Region is an Island.
    let bare = Style {
        gap: knotwork_geom::Quantity::mm(0.0),
        stroke: knotwork_geom::StrokeStyle::Ribbon { outline: None },
        ..Style::default()
    };
    let (s, ms) = stencil(&Design::grid(GridSource::new(2, 2)), &bare);
    report("solomon-2x2 gap 0", &s, ms);
    png("solomon-2x2-gap0", &s, &bare);
    for n in [20, 40] {
        let design = Design::grid(GridSource::new(n, n));
        let (_, warm) = stencil(&design, &style);
        let (s, ms) = stencil(&design, &style);
        report(&format!("plait-{n}x{n}"), &s, ms.min(warm));
        let knot = design.weave().unwrap();
        let t = Instant::now();
        let _ = layout(&knot, &design, &style, Purpose::CutStencil, &LayoutOptions::default()).unwrap();
        println!("  (without islands: {:.1} ms)", t.elapsed().as_secs_f64() * 1e3);
    }
}
