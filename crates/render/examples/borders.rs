//! Renders Borders, Capsules and Terminations to
//! `$KNOTWORK_RENDER_OUT/border-*.{svg,png}` (default `<temp>/knotwork`) for visual
//! inspection: `cargo run -p knotwork-render --features raster --example borders`.
//! `KNOTWORK_ONLY=<substring>` renders a subset; `KNOTWORK_DPI` sets the resolution.

use std::fs;

use knotwork_core::{
    Border, BorderPath, BorderSource, Break, Capsule, CapsulePlacement, CornerStyle, Design, GridSource, Pivot, Side,
    SideSet, Termination, TerminationKind, UnitRef,
};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Rgba, Style, layout};
use knotwork_render::{DrawMode, RasterOptions, SvgOptions, View, to_png, to_svg};

/// Allen's knot No. 3-like Unit: a 4-cell strip of width 2 with a horizontal
/// Break in the middle of the band.
fn unit() -> GridSource {
    let mut g = GridSource::new(3, 2);
    g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    g
}

fn knotted_corner() -> GridSource {
    let mut g = GridSource::new(2, 2);
    g.breaks.insert(Pivot::new(2, 1), Break::Vertical);
    g.breaks.insert(Pivot::new(1, 2), Break::Horizontal);
    g
}

fn cases() -> Vec<(&'static str, Design)> {
    let straight =
        BorderSource { repeats: Some(12), ..BorderSource::new(BorderPath::Straight { length_units: 36.0 }, unit()) };
    let open_ends = BorderSource {
        terminations: (Some(TerminationKind::Point), Some(TerminationKind::Loop)),
        ..BorderSource::new(BorderPath::Straight { length_units: 18.0 }, unit())
    };
    let rect = BorderSource::new(BorderPath::Rectangle { w: 32.0, h: 20.0 }, unit());
    let rect_mitre = BorderSource { corner: CornerStyle::Mitre, ..rect.clone() };
    let rect_unit = BorderSource { corner: CornerStyle::Unit(UnitRef::Grid(knotted_corner())), ..rect.clone() };
    let rect_bend = BorderSource { corner: CornerStyle::Bend, ..rect.clone() };
    let circle: Vec<[f64; 2]> = (0..48)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 48.0;
            [14.0 * t.cos(), 14.0 * t.sin()]
        })
        .collect();
    let blob: Vec<[f64; 2]> = (0..64)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 64.0;
            let r = 16.0 + 3.0 * (3.0 * t).sin();
            [r * t.cos(), 0.8 * r * t.sin()]
        })
        .collect();
    let zigzag = BorderSource {
        terminations: (Some(TerminationKind::Point), Some(TerminationKind::Point)),
        ..BorderSource::new(BorderPath::Polyline(vec![[0.0, 0.0], [20.0, 0.0], [20.0, -14.0], [38.0, -14.0]]), unit())
    };
    let hexagon: Vec<[f64; 2]> = (0..6)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 6.0;
            [16.0 * t.cos(), 16.0 * t.sin()]
        })
        .collect();
    vec![
        ("straight-12u", Design::border(straight)),
        ("straight-open-ends", Design::border(open_ends)),
        ("rect-plait-corners", Design::border(rect)),
        ("rect-mitre-corners", Design::border(rect_mitre)),
        ("rect-unit-corners", Design::border(rect_unit)),
        ("rect-bend", Design::border(rect_bend)),
        ("circle", Design::border(BorderSource::new(BorderPath::Closed(circle), unit()))),
        ("blob", Design::border(BorderSource::new(BorderPath::Closed(blob), unit()))),
        ("zigzag", Design::border(zigzag)),
        ("hexagon", Design::border(BorderSource::new(BorderPath::Closed(hexagon), unit()))),
        ("small-plait", small(CornerStyle::Plait)),
        ("small-mitre", small(CornerStyle::Mitre)),
        ("small-unit", small(CornerStyle::Unit(UnitRef::Grid(knotted_corner())))),
        ("capsule-placed", capsules()),
        ("terminations", terminations()),
    ]
}

/// A 4 × 4 Grid open east and west with a knotted Capsule joined on each side;
/// the west one mirrored (turned over).
fn capsules() -> Design {
    let mut host = GridSource::new(4, 4);
    host.border = Border::Open { sides: SideSet::of(&[Side::E, Side::W]) };
    host.breaks.insert(Pivot::new(4, 3), Break::Vertical);
    host.breaks.insert(Pivot::new(4, 5), Break::Vertical);
    let mut cg = GridSource::new(3, 4);
    cg.border = Border::Open { sides: SideSet::of(&[Side::W]) };
    cg.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    cg.breaks.insert(Pivot::new(3, 6), Break::Horizontal);
    cg.breaks.insert(Pivot::new(4, 3), Break::Vertical);
    let mut cap = Capsule::new("knot.capsules.end-knot", Design::grid(cg));
    for r in 0..4 {
        cap = cap.with_port(format!("w{r}"), Pivot::new(0, 2 * r + 1));
    }
    let mut d = Design::grid(host);
    d.capsule_library.push(cap);
    let mut east = CapsulePlacement::new("knot.capsules.end-knot", Pivot::new(8, 0));
    let mut west = CapsulePlacement::new("knot.capsules.end-knot", Pivot::new(-6, 0));
    west.at.mirror = true;
    for r in 0..4 {
        east = east.link(format!("w{r}"), Pivot::new(8, 2 * r + 1));
        west = west.link(format!("w{r}"), Pivot::new(0, 2 * r + 1));
    }
    d.capsules = vec![east, west];
    d
}

/// A 6 × 2 Grid open on the east: a Loop cut at the top-left cusp, a Point cut
/// at the bottom-left cusp, and the two east run-offs joined by a Merge.
fn terminations() -> Design {
    use knotwork_core::{DartRef, EdgeEnd, EdgeRef, Hand};
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    g.breaks.insert(Pivot::new(6, 1), Break::Vertical);
    let mut d = Design::grid(g);
    let at = |x: i32, y: i32, end: EdgeEnd, hand: Hand| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand };
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A, Hand::Left), kind: TerminationKind::Loop });
    d.terminations.push(Termination { at: at(1, 2, EdgeEnd::B, Hand::Left), kind: TerminationKind::Point });
    // The stubs' far corners: the B end of each east perimeter edge.
    d.terminations.push(Termination {
        at: at(12, 1, EdgeEnd::B, Hand::Left),
        kind: TerminationKind::Merge { with: at(12, 3, EdgeEnd::B, Hand::Left) },
    });
    d
}

fn main() {
    let out = std::env::var_os("KNOTWORK_RENDER_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    let only = std::env::var("KNOTWORK_ONLY").ok();
    fs::create_dir_all(&out).unwrap();
    let style = Style::default();
    let dpi: f64 = std::env::var("KNOTWORK_DPI").ok().and_then(|v| v.parse().ok()).unwrap_or(150.0);
    for (name, design) in cases() {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let knot = design.weave().unwrap_or_else(|e| panic!("{name}: {e}"));
        for (suffix, mode, view) in
            [("", None, View::finished()), ("-true", Some(GeometryMode::True), View::Finished { mode: DrawMode::True })]
        {
            let lo = LayoutOptions { mode, ..Default::default() };
            let scene = layout(&knot, &design, &style, Purpose::Screen, &lo).unwrap_or_else(|e| panic!("{name}: {e}"));
            let opts = SvgOptions { generator: None, ..Default::default() };
            let svg = to_svg(&scene, &view, &style, &opts).unwrap();
            fs::write(out.join(format!("border-{name}{suffix}.svg")), &svg).unwrap();
            let png = to_png(
                &scene,
                &view,
                &style,
                &opts,
                &RasterOptions { dpi, background: Some(Rgba::WHITE), ..Default::default() },
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
            fs::write(out.join(format!("border-{name}{suffix}.png")), &png).unwrap();
            if suffix.is_empty() {
                println!(
                    "{name}: {} — {} strands, {} crossings, {}; ends {}; warnings {:?}",
                    scene.summary.source_label,
                    scene.summary.strands,
                    scene.summary.crossings,
                    scene.summary.validity,
                    scene.ends.len(),
                    scene
                        .warnings
                        .iter()
                        .filter(|w| !matches!(w, knotwork_geom::Warning::TouchingWidth { .. }))
                        .count()
                );
            }
        }
    }
}

/// A small 10 × 8 frame of 2-cell Units, to inspect corners up close.
fn small(corner: CornerStyle) -> Design {
    let mut u = GridSource::new(2, 2);
    u.breaks.insert(Pivot::new(2, 1), Break::Horizontal);
    Design::border(BorderSource { corner, ..BorderSource::new(BorderPath::Rectangle { w: 10.0, h: 8.0 }, u) })
}
