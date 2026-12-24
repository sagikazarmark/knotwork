//! Writes crude SVGs of a few designs to `<temp>/knotwork/geom-*.svg` for eyeballing
//! (True-mode bodies and edges, centrelines in red) and times a 20×20 layout.
//!
//! `cargo run -p knotwork-geom --example debug_svg --release`

use std::fmt::Write as _;
use std::time::Instant;

use knotwork_core::{Border, Break, Cell, Design, FreeSource, GridSource, Pivot, Side, SideSet};
use knotwork_geom::{
    AlParams, CurveFamily, Cusp, GeometryMode, LayoutOptions, Purpose, Role, Scene, Style, TbParams, kurbo::Vec2,
    layout, write_path_data,
};

fn svg(scene: &Scene) -> String {
    let b = scene.bounds;
    let off = Vec2::new(-b.x0, -b.y0);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}mm" height="{h}mm" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="white"/>"#,
        w = b.width(),
        h = b.height()
    );
    let colours = ["#e69f00", "#56b4e9", "#009e73", "#f0e442", "#0072b2", "#d55e00", "#cc79a7"];
    let (w, g) = (scene.width_mm, scene.gap_mm);
    let o: f64 = scene.outline_mm.iter().sum();
    let path_d = |it: &knotwork_geom::SceneItem| {
        let mut d = String::new();
        write_path_data(&mut d, &it.path, off, 3);
        d
    };
    if scene.mode == GeometryMode::Painted {
        // Kerbs, bodies, then per crossing halo → kerb → body.
        for (stroke, width) in [("black", w + 2.0 * o), ("", w)] {
            for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
                let c = if stroke.is_empty() { colours[it.prov.strand.unwrap() as usize % 7] } else { stroke };
                let _ = writeln!(
                    s,
                    r#"<path d="{}" fill="none" stroke="{c}" stroke-width="{width}" stroke-linejoin="round"/>"#,
                    path_d(it)
                );
            }
        }
        for it in scene.items.iter().filter(|i| i.role == Role::OverSegment) {
            let c = colours[it.prov.strand.unwrap() as usize % 7];
            for (col, width) in [("white", w + 2.0 * o + 2.0 * g), ("black", w + 2.0 * o), (c, w)] {
                let _ = writeln!(s, r#"<path d="{}" fill="none" stroke="{col}" stroke-width="{width}"/>"#, path_d(it));
            }
        }
    } else {
        // Edge kerbs, under bodies, over bodies.
        for it in scene.items.iter().filter(|i| i.role == Role::RibbonEdge) {
            let _ = writeln!(
                s,
                r#"<path d="{}" fill="none" stroke="black" stroke-width="{}" stroke-linejoin="round"/>"#,
                path_d(it),
                2.0 * o
            );
        }
        for z in [1, 2] {
            for it in scene.items.iter().filter(|i| i.role == Role::RibbonBody && i.z == z) {
                let c = colours[it.prov.strand.unwrap() as usize % 7];
                let _ = writeln!(s, r#"<path d="{}" fill="{c}"/>"#, path_d(it));
            }
        }
    }
    for it in &scene.items {
        match it.role {
            Role::Centreline => {
                let _ = writeln!(s, r#"<path d="{}" fill="none" stroke="red" stroke-width="0.08"/>"#, path_d(it));
            }
            Role::Cusp => {
                let _ = writeln!(s, r#"<path d="{}" fill="none" stroke="blue" stroke-width="0.12"/>"#, path_d(it));
            }
            _ => {}
        }
    }
    s.push_str("</svg>\n");
    s
}

fn grid_with(cols: u32, rows: u32, breaks: &[((i32, i32), Break)]) -> Design {
    let mut d = Design::grid(GridSource::new(cols, rows));
    for ((x, y), b) in breaks {
        d.set_break(Pivot::new(*x, *y), *b).unwrap();
    }
    d
}

fn main() {
    let mut designs: Vec<(&str, Design)> = vec![
        ("plait-2x3", Design::grid(GridSource::new(2, 3))),
        ("solomon-2x2", Design::grid(GridSource::new(2, 2))),
        (
            "breaks-4x4",
            grid_with(
                4,
                4,
                &[
                    ((4, 1), Break::Vertical),
                    ((4, 3), Break::Horizontal),
                    ((3, 4), Break::Horizontal),
                    ((5, 6), Break::Vertical),
                ],
            ),
        ),
        ("free-triangle", Design::free(FreeSource::polygon(3, 20.0))),
    ];
    let mut open = GridSource::new(4, 4);
    open.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    designs.push(("open-4x4", Design::grid(open)));
    let mut frame = Design::grid(GridSource::new(6, 6));
    for c in 2..4 {
        for r in 2..4 {
            frame.set_mask(Cell::new(c, r), true).unwrap();
        }
    }
    designs.push(("frame-6x6", frame));
    let styles = [
        ("tb", Some(CurveFamily::TangentBezier(TbParams::default())), Cusp::Pointed),
        ("al", Some(CurveFamily::ArcLine(AlParams::default())), Cusp::Pointed),
        ("bi", Some(CurveFamily::Biarc(knotwork_geom::BiarcParams::default())), Cusp::Pointed),
        (
            "tb-round",
            Some(CurveFamily::TangentBezier(TbParams::default())),
            Cusp::Round { r: knotwork_geom::Quantity::cell(0.34) },
        ),
    ];
    let out = std::env::temp_dir().join("knotwork");
    std::fs::create_dir_all(&out).unwrap();
    for (name, design) in &designs {
        let knot = design.weave().unwrap();
        for (sname, family, cusp) in &styles {
            for mode in [GeometryMode::Painted, GeometryMode::True] {
                let style = Style { family: *family, cusp: *cusp, ..Style::default() };
                let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
                let scene = layout(&knot, design, &style, Purpose::Screen, &opts).unwrap();
                let m = if mode == GeometryMode::True { "true" } else { "painted" };
                let path = out.join(format!("geom-{name}-{sname}-{m}.svg"));
                std::fs::write(&path, svg(&scene)).unwrap();
                println!("{}: {} items, warnings {:?}", path.display(), scene.items.len(), scene.warnings);
            }
        }
    }
    let design = Design::grid(GridSource::new(20, 20));
    let knot = design.weave().unwrap();
    let style = Style::default();
    for mode in [GeometryMode::Painted, GeometryMode::True] {
        let opts = LayoutOptions { mode: Some(mode), ..LayoutOptions::default() };
        let _ = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
        let n = 10;
        let t = Instant::now();
        let mut items = 0;
        for _ in 0..n {
            items = layout(&knot, &design, &style, Purpose::Screen, &opts).unwrap().items.len();
        }
        println!(
            "20×20 plait {mode:?}: {:.2} ms per layout ({items} items)",
            t.elapsed().as_secs_f64() * 1e3 / n as f64
        );
    }
}
