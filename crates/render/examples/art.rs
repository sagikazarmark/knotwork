//! Renders the art features — variable width (taper, swell, per-Strand
//! profiles), deformation, Zoomorph glyphs and shape fills — to
//! `$KNOTWORK_RENDER_OUT/art-*.{svg,png}` (default `<temp>/knotwork`), Painted and
//! True, for visual inspection:
//! `cargo run -p knotwork-render --features raster --example art`.
//! `KNOTWORK_ONLY=<substring>` renders a subset; `KNOTWORK_DPI` sets the resolution.

use std::fs;

use knotwork_core::{
    Border, BorderPath, BorderSource, Break, Design, FillLattice, GridSource, Pivot, Side, SideSet, Termination,
    TerminationKind, shape_fill,
};
use knotwork_geom::{
    Deformation, Ease, Envelope, FlowField, GeometryMode, LayoutOptions, Purpose, Quantity, Rgba, Style, Swell, Taper,
    VariableWidth, WidthProfile, WidthStop, layout,
};
use knotwork_render::{DrawMode, RasterOptions, SvgOptions, View, to_png, to_svg};

fn unit() -> GridSource {
    let mut g = GridSource::new(3, 2);
    g.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    g
}

fn taper(tip: f64) -> VariableWidth {
    VariableWidth { taper: Some(Taper { tip, ..Taper::default() }), ..VariableWidth::default() }
}

fn swell(amount: f64) -> VariableWidth {
    VariableWidth { swell: Some(Swell { amount }), ..VariableWidth::default() }
}

fn breaks_5x7() -> Design {
    let mut d = Design::grid(GridSource::new(5, 7));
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

/// A 6 × 2 Grid open on the east with two Point Terminations at its west cusps.
fn pointed_ends() -> Design {
    use knotwork_core::{DartRef, EdgeEnd, EdgeRef, Hand};
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    g.breaks.insert(Pivot::new(6, 1), Break::Vertical);
    let mut d = Design::grid(g);
    let at = |x: i32, y: i32, end: EdgeEnd, hand: Hand| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand };
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A, Hand::Left), kind: TerminationKind::Point });
    d.terminations.push(Termination { at: at(1, 2, EdgeEnd::B, Hand::Left), kind: TerminationKind::Point });
    d
}

/// A 6 × 2 Grid open on the east with Zoomorph Terminations at two west cusps.
fn zoomorph_grid(a: &str, b: &str) -> Design {
    use knotwork_core::{DartRef, EdgeEnd, EdgeRef, Hand};
    let mut g = GridSource::new(6, 2);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    g.breaks.insert(Pivot::new(6, 1), Break::Vertical);
    let mut d = Design::grid(g);
    let at = |x: i32, y: i32, end: EdgeEnd, hand: Hand| DartRef { edge: EdgeRef::Pivot(Pivot::new(x, y)), end, hand };
    let z = |s: &str| TerminationKind::Zoomorph { glyph: s.to_string() };
    d.terminations.push(Termination { at: at(2, 1, EdgeEnd::A, Hand::Left), kind: z(a) });
    d.terminations.push(Termination { at: at(1, 2, EdgeEnd::B, Hand::Left), kind: z(b) });
    d
}

fn zoomorph_band(a: &str, b: &str) -> Design {
    let z = |s: &str| Some(TerminationKind::Zoomorph { glyph: s.to_string() });
    Design::border(BorderSource {
        terminations: (z(a), z(b)),
        ..BorderSource::new(BorderPath::Straight { length_units: 18.0 }, unit())
    })
}

/// The classic heart curve, about 100 mm wide, point down.
fn heart() -> Vec<[f64; 2]> {
    (0..240)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 240.0;
            let x = 16.0 * t.sin().powi(3);
            let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
            [3.0 * x, 3.0 * y]
        })
        .collect()
}

fn circle() -> Vec<[f64; 2]> {
    (0..180)
        .map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 180.0;
            [50.0 * t.cos(), 50.0 * t.sin()]
        })
        .collect()
}

fn filled(outline: &[[f64; 2]], spacing: f64, lattice: FillLattice) -> Design {
    Design::free(shape_fill(outline, spacing, lattice).unwrap())
}

/// One Strand (a 3 × 2 plait) whose Width swells from thin to thick and back.
fn profiled(design: &Design) -> VariableWidth {
    let knot = design.weave().unwrap();
    let fp = knot.strands()[0].fingerprint.to_string();
    let profile = WidthProfile {
        stops: vec![
            WidthStop { t: 0.0, factor: 0.5 },
            WidthStop { t: 0.5, factor: 1.4 },
            WidthStop { t: 1.0, factor: 0.5 },
        ],
        ease: Ease::Smooth,
    };
    VariableWidth { strands: [(fp, profile)].into_iter().collect(), ..VariableWidth::default() }
}

fn long_border() -> Design {
    Design::border(BorderSource {
        repeats: Some(10),
        ..BorderSource::new(BorderPath::Straight { length_units: 30.0 }, unit())
    })
}

fn cases() -> Vec<(&'static str, Design, Style)> {
    let base = Style::default();
    let with = |v: VariableWidth| Style { variable_width: v, ..base.clone() };
    let warped = |d: Deformation| Style { deformation: Some(d), ..base.clone() };
    let border = Design::border(BorderSource {
        terminations: (Some(TerminationKind::Point), Some(TerminationKind::Point)),
        ..BorderSource::new(BorderPath::Straight { length_units: 18.0 }, unit())
    });
    let plait = Design::grid(GridSource::new(3, 2));
    let prof = profiled(&plait);
    vec![
        ("taper-border", border.clone(), with(taper(0.2))),
        (
            "taper-linear",
            border,
            with(VariableWidth {
                taper: Some(Taper { ease: Ease::Linear, length: Quantity::cell(3.0), tip: 0.1, run_offs: false }),
                ..VariableWidth::default()
            }),
        ),
        ("taper-points", pointed_ends(), with(taper(0.25))),
        ("swell-plait", Design::grid(GridSource::new(4, 3)), with(swell(0.35))),
        ("pinch-breaks", breaks_5x7(), with(swell(-0.4))),
        ("profile-plait", plait, with(prof)),
        ("pinch-solomon", Design::grid(GridSource::new(2, 2)), with(swell(-0.4))),
        ("swell-solomon", Design::grid(GridSource::new(2, 2)), with(swell(0.3))),
        ("zoomorph-grid", zoomorph_grid("knot.heads.hound", "knot.heads.bird;mirror"), base.clone()),
        ("zoomorph-grid-2", zoomorph_grid("knot.heads.serpent", "knot.tails.fish"), base.clone()),
        ("zoomorph-band", zoomorph_band("knot.heads.hound", "knot.feet.claw"), base.clone()),
        (
            "zoomorph-arc",
            zoomorph_band("knot.heads.bird", "knot.heads.serpent;mirror"),
            warped(Deformation::Arc { bend_deg: 90.0 }),
        ),
        ("fill-heart", filled(&heart(), 10.0, FillLattice::Square), base.clone()),
        ("fill-heart-hex", filled(&heart(), 10.0, FillLattice::Hex), base.clone()),
        (
            "fill-heart-fine",
            filled(&heart(), 7.0, FillLattice::Square),
            Style { cell: Quantity::mm(7.0), ..base.clone() },
        ),
        ("fill-circle", filled(&circle(), 10.0, FillLattice::Square), base.clone()),
        (
            "fill-l",
            filled(
                &[[0.0, 0.0], [40.0, 0.0], [40.0, 80.0], [100.0, 80.0], [100.0, 120.0], [0.0, 120.0]],
                10.0,
                FillLattice::Square,
            ),
            base.clone(),
        ),
        ("warp-arc-band", long_border(), warped(Deformation::Arc { bend_deg: 120.0 })),
        ("warp-envelope-band", long_border(), warped(Deformation::Envelope(Envelope::arch(1.2)))),
        ("warp-bulge-plait", Design::grid(GridSource::new(6, 4)), warped(Deformation::Envelope(Envelope::bulge(0.15)))),
        ("warp-arch-breaks", breaks_5x7(), warped(Deformation::Envelope(Envelope::arch(0.2)))),
        ("warp-taper-plait", Design::grid(GridSource::new(6, 4)), warped(Deformation::Envelope(Envelope::taper(0.15)))),
        ("warp-wave-plait", Design::grid(GridSource::new(4, 8)), warped(Deformation::Flow(FlowField::wave(6.0, 1.0)))),
    ]
}

fn main() {
    let out = std::env::var_os("KNOTWORK_RENDER_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    let only = std::env::var("KNOTWORK_ONLY").ok();
    fs::create_dir_all(&out).unwrap();
    let dpi: f64 = std::env::var("KNOTWORK_DPI").ok().and_then(|v| v.parse().ok()).unwrap_or(150.0);
    for (name, design, style) in cases() {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let knot = design.weave().unwrap_or_else(|e| panic!("{name}: {e}"));
        for (suffix, mode, view) in [
            ("", Some(GeometryMode::Painted), View::finished()),
            ("-true", Some(GeometryMode::True), View::Finished { mode: DrawMode::True }),
        ] {
            let lo = LayoutOptions { mode, ..Default::default() };
            let scene = layout(&knot, &design, &style, Purpose::Screen, &lo).unwrap_or_else(|e| panic!("{name}: {e}"));
            let opts = SvgOptions { generator: None, ..Default::default() };
            let svg = to_svg(&scene, &view, &style, &opts).unwrap();
            fs::write(out.join(format!("art-{name}{suffix}.svg")), &svg).unwrap();
            let png = to_png(
                &scene,
                &view,
                &style,
                &opts,
                &RasterOptions { dpi, background: Some(Rgba::WHITE), ..Default::default() },
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
            fs::write(out.join(format!("art-{name}{suffix}.png")), &png).unwrap();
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
