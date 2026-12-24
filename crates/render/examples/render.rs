//! Writes SVG and PNG renders of a few designs to `<temp>/knotwork/render-*.{svg,png}`
//! for visual inspection: `cargo run -p knotwork-render --features raster --example render`.

use std::fs;

use knotwork_core::{Border, Break, Design, FreeSource, GridSource, Pivot, Side, SideSet};
use knotwork_geom::{GeometryMode, Kerb, LayoutOptions, Paint, Purpose, Quantity, Rgba, StrokeStyle, Style, layout};
use knotwork_render::{DrawMode, RasterOptions, SvgOptions, UnderGap, View, to_png, to_svg};

fn plait(c: u32, r: u32) -> Design {
    Design::grid(GridSource::new(c, r))
}

fn breaks_5x7() -> Design {
    let mut d = plait(5, 7);
    for (x, y, b) in [
        (2, 1, Break::Vertical),
        (4, 3, Break::Horizontal),
        (5, 4, Break::Vertical),
        (7, 6, Break::Horizontal),
        (3, 8, Break::Vertical),
        (6, 11, Break::Horizontal),
        (8, 9, Break::Vertical),
    ] {
        d.set_break(Pivot::new(x, y), b).unwrap();
    }
    d
}

fn open_border() -> Design {
    let mut g = GridSource::new(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    Design::grid(g)
}

fn main() {
    let out = std::env::var_os("KNOTWORK_RENDER_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    fs::create_dir_all(&out).unwrap();
    let style = Style::default();
    let stacked = Style {
        stroke: StrokeStyle::Stacked {
            outlines: vec![
                Kerb { width: Quantity::mm(0.3), colour: Paint::Colour(Rgba(0x20, 0x20, 0x20, 255)) },
                Kerb { width: Quantity::mm(0.5), colour: Paint::Colour(Rgba(0xc0, 0x90, 0x20, 255)) },
                Kerb { width: Quantity::mm(0.3), colour: Paint::Colour(Rgba(0x20, 0x20, 0x20, 255)) },
            ],
        },
        gap: Quantity::mm(1.0),
        ..Style::default()
    };
    let double = Style {
        stroke: StrokeStyle::DoubleLine {
            kerb: Kerb { width: Quantity::mm(0.5), colour: Paint::Colour(Rgba(0x90, 0x10, 0x10, 255)) },
            separator: Some(Kerb { width: Quantity::mm(0.2), colour: Paint::Colour(Rgba::BLACK) }),
        },
        ..Style::default()
    };
    let line_art = Style { stroke: StrokeStyle::Centreline { width_mm: 0.6 }, ..Style::default() };
    let finished = View::finished();
    let true_view = View::Finished { mode: DrawMode::True };
    let cases: Vec<(&str, Design, &Style, Option<GeometryMode>, View, Option<Rgba>)> = vec![
        ("plait-2x3-painted", plait(2, 3), &style, None, finished.clone(), Some(Rgba::WHITE)),
        ("plait-2x3-true", plait(2, 3), &style, Some(GeometryMode::True), true_view.clone(), Some(Rgba::WHITE)),
        ("plait-2x3-transparent", plait(2, 3), &style, Some(GeometryMode::True), finished.clone(), None),
        ("plait-2x3-runs", plait(2, 3), &style, None, true_view.clone(), None),
        ("plait-2x3-skeleton-break", plait(2, 3), &style, None, View::skeleton(UnderGap::Break), Some(Rgba::WHITE)),
        ("plait-2x3-xray", plait(2, 3), &style, Some(GeometryMode::True), View::xray(), Some(Rgba::WHITE)),
        ("breaks-5x7-painted", breaks_5x7(), &style, None, finished.clone(), Some(Rgba::WHITE)),
        ("breaks-5x7-true", breaks_5x7(), &style, Some(GeometryMode::True), true_view.clone(), Some(Rgba::WHITE)),
        ("breaks-5x7-construction", breaks_5x7(), &style, None, View::construction(), Some(Rgba::WHITE)),
        ("plait-20x20-painted", plait(20, 20), &style, None, finished.clone(), Some(Rgba::WHITE)),
        (
            "triangle-painted",
            Design::free(FreeSource::polygon(3, 20.0)),
            &style,
            None,
            finished.clone(),
            Some(Rgba::WHITE),
        ),
        (
            "triangle-true",
            Design::free(FreeSource::polygon(3, 20.0)),
            &style,
            Some(GeometryMode::True),
            true_view.clone(),
            Some(Rgba::WHITE),
        ),
        ("open-4x4-painted", open_border(), &style, None, finished.clone(), Some(Rgba::WHITE)),
        ("stacked-3x3-painted", plait(3, 3), &stacked, None, finished.clone(), Some(Rgba::WHITE)),
        ("stacked-3x3-true", plait(3, 3), &stacked, Some(GeometryMode::True), true_view.clone(), Some(Rgba::WHITE)),
        ("double-3x3-painted", plait(3, 3), &double, None, finished.clone(), Some(Rgba::WHITE)),
        ("double-3x3-true", plait(3, 3), &double, Some(GeometryMode::True), true_view.clone(), Some(Rgba::WHITE)),
        ("lineart-3x3-painted", plait(3, 3), &line_art, None, finished.clone(), Some(Rgba::WHITE)),
    ];
    for (name, design, style, mode, view, bg) in cases {
        let knot = design.weave().unwrap();
        let lo = LayoutOptions { mode, ..Default::default() };
        let scene = layout(&knot, &design, style, Purpose::Screen, &lo).unwrap();
        let opts = SvgOptions { generator: None, ..Default::default() };
        let svg = to_svg(&scene, &view, style, &opts).unwrap();
        fs::write(out.join(format!("render-{name}.svg")), &svg).unwrap();
        let dpi = if name.contains("20x20") { 150.0 } else { 400.0 };
        let dpi: f64 = std::env::var("KNOTWORK_DPI").ok().and_then(|v| v.parse().ok()).unwrap_or(dpi);
        let png = to_png(&scene, &view, style, &opts, &RasterOptions { dpi, background: bg, ..Default::default() })
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        fs::write(out.join(format!("render-{name}.png")), &png).unwrap();
        println!("{name}: svg {} B, png {} B", svg.len(), png.len());
    }
    marks_page(&out);
}

/// A print page sketch: the 2×3 plait with a scale bar, crop and registration marks.
fn marks_page(out: &std::path::Path) {
    use knotwork_geom::kurbo::{Point, Rect};
    use knotwork_render::{crop_marks, display_list, registration_marks, scale_bar, svg_to_png, write_svg};
    let design = plait(2, 3);
    let knot = design.weave().unwrap();
    let style = Style::default();
    let scene = layout(&knot, &design, &style, Purpose::Print, &LayoutOptions::default()).unwrap();
    let opts = SvgOptions { generator: None, ..Default::default() };
    let mut list = display_list(&scene, &View::finished(), &style, &opts).unwrap();
    // Grow the page to make room for the marks.
    let (w, h) = (list.size.width, list.size.height);
    list.size = knotwork_geom::kurbo::Size::new(w + 20.0, h + 30.0);
    let shift = knotwork_geom::kurbo::Vec2::new(10.0, 10.0);
    for it in &mut list.items {
        let mut p = knotwork_geom::kurbo::BezPath::from_svg(&it.d).unwrap();
        p.apply_affine(knotwork_geom::kurbo::Affine::translate(shift));
        it.d = String::new();
        knotwork_geom::write_path_data(&mut it.d, &p, knotwork_geom::kurbo::Vec2::ZERO, 3);
    }
    list.items.extend(crop_marks(Rect::new(10.0, 10.0, 10.0 + w, 10.0 + h), 5.0, 3.0));
    list.items.extend(scale_bar(Point::new(10.0, h + 16.0), 10.0, 1.0, "10 mm"));
    list.items.extend(registration_marks(&[Point::new(5.0, 5.0), Point::new(w + 15.0, h + 15.0)], 5.0));
    let svg = write_svg(&list, &opts);
    fs::write(out.join("render-marks.svg"), &svg).unwrap();
    let png =
        svg_to_png(&svg, &RasterOptions { dpi: 300.0, background: Some(Rgba::WHITE), ..Default::default() }).unwrap();
    fs::write(out.join("render-marks.png"), &png).unwrap();
}
