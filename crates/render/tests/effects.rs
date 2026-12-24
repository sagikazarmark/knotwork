//! Surface effects: pattern fills, bevel and the 3D look.
#![cfg(feature = "raster")]

mod common;

use common::*;
use knotwork_geom::{
    Bevel, Colouring, Depth, Effects, FillPattern, GeometryMode, LayoutOptions, PatternKind, Purpose, Quantity, Rgba,
    Style, layout,
};
use knotwork_render::{
    DrawMode, LayerColourMap, LayerPaint, RasterOptions, SvgOptions, View, Warning, defs_svg, display_list, to_image,
    to_svg, tone,
};

fn style_with(effects: Effects) -> Style {
    Style { effects, ..Style::default() }
}

fn scene_for(style: &Style, mode: Option<GeometryMode>) -> knotwork_geom::Scene {
    let d = breaks_5x7();
    let knot = d.weave().unwrap();
    let s = layout(&knot, &d, style, Purpose::Screen, &LayoutOptions { mode, ..Default::default() }).unwrap();
    knotwork_geom::with_region_fills(s)
}

fn hatch() -> FillPattern {
    FillPattern::default()
}

fn dump(name: &str, scene: &knotwork_geom::Scene, style: &Style, view: &View) {
    if let Some(dir) = std::env::var_os("KNOTWORK_VIS_DIR") {
        let raster = RasterOptions { dpi: 150.0, background: style.background, ..Default::default() };
        let img = to_image(scene, view, style, &opts(), &raster).unwrap();
        let png = knotwork_render::encode_png(&img).unwrap();
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.png")), png).unwrap();
    }
}

#[test]
fn tone_moves_towards_black_and_white() {
    let c = Rgba(100, 150, 200, 255);
    assert_eq!(tone(c, 0.0), c);
    assert_eq!(tone(c, -1.0), Rgba(0, 0, 0, 255));
    assert_eq!(tone(c, 1.0), Rgba(255, 255, 255, 255));
    assert_eq!(tone(c, -0.5), Rgba(50, 75, 100, 255));
}

#[test]
fn ribbon_patterns_are_svg_patterns_outside_fabrication() {
    for kind in [PatternKind::Hatch, PatternKind::CrossHatch, PatternKind::Dots, PatternKind::Checker] {
        for angle in [0.0, 45.0, 90.0, 135.0] {
            let style = style_with(Effects {
                ribbon_pattern: Some(FillPattern { kind, angle_deg: angle, ..hatch() }),
                ..Default::default()
            });
            let scene = scene_for(&style, None);
            let list = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
            assert_eq!(list.mode, DrawMode::Painted, "an opaque ink keeps Painted mode");
            assert_eq!(list.defs.len(), 1);
            let svg = to_svg(&scene, &View::finished(), &style, &opts()).unwrap();
            assert!(svg.contains("<pattern id=\"pattern-ribbon\" patternUnits=\"userSpaceOnUse\""), "{kind:?}");
            assert!(svg.contains("url(#pattern-ribbon)"));
            let doc = roxmltree::Document::parse(&svg).unwrap();
            // Every over redraw carries the pattern again.
            let uses = doc.descendants().filter(|n| n.attribute("stroke") == Some("url(#pattern-ribbon)")).count()
                + doc
                    .descendants()
                    .filter(|n| n.tag_name().name() == "g" && n.attribute("stroke") == Some("url(#pattern-ribbon)"))
                    .map(|g| g.children().filter(|c| c.is_element()).count())
                    .sum::<usize>();
            assert!(uses >= scene.crossings.len(), "{kind:?} {angle}: {uses}");
            assert!(defs_svg(&list).starts_with("<pattern id=\"pattern-ribbon\""));
            if kind == PatternKind::Hatch && angle == 45.0 {
                dump("fx-hatch", &scene, &style, &View::finished());
            }
            if kind == PatternKind::Dots && angle == 0.0 {
                dump("fx-dots", &scene, &style, &View::finished());
            }
        }
    }
}

#[test]
fn fabrication_never_draws_effects() {
    let style = style_with(Effects {
        ribbon_pattern: Some(hatch()),
        region_pattern: Some(hatch()),
        bevel: Some(Bevel::default()),
        depth: Some(Depth::default()),
    });
    let scene = scene_for(&style, Some(GeometryMode::True));
    let mut entries = std::collections::BTreeMap::new();
    for l in [knotwork_geom::Layer::Strands, knotwork_geom::Layer::Regions] {
        entries.insert(
            l,
            LayerPaint {
                label: "x".into(),
                stroke: None,
                stroke_width_mm: 0.1,
                fill: Some(knotwork_geom::Rgb(0, 0, 0)),
            },
        );
    }
    let o = SvgOptions { fabrication: true, layer_colours: Some(LayerColourMap { entries }), ..opts() };
    let svg = to_svg(&scene, &View::finished(), &style, &o).unwrap();
    for bad in ["<pattern", "<defs", "url(#"] {
        assert!(!svg.contains(bad), "{bad}");
    }
}

#[test]
fn region_patterns_force_true_mode() {
    let style = style_with(Effects {
        region_pattern: Some(FillPattern { kind: PatternKind::Dots, ..hatch() }),
        ..Default::default()
    });
    let scene = scene_for(&style, Some(GeometryMode::True));
    let list = display_list(&scene, &View::Finished { mode: DrawMode::Painted }, &style, &opts()).unwrap();
    assert_eq!(list.mode, DrawMode::True);
    assert!(list.warnings.iter().any(|w| matches!(w, Warning::ModeForced { reason } if reason == "region pattern")));
    let svg = knotwork_render::write_svg(&list, &opts());
    assert!(svg.contains("fill=\"url(#pattern-region)\""));
    dump("fx-regions-dots", &scene, &style, &View::finished());
    // Translucent ink forces True mode too.
    let ink = Rgba(0, 0, 0, 128);
    let style = style_with(Effects { ribbon_pattern: Some(FillPattern { ink, ..hatch() }), ..Default::default() });
    let scene = scene_for(&style, None);
    let list = display_list(&scene, &View::Finished { mode: DrawMode::Painted }, &style, &opts()).unwrap();
    assert_eq!(list.mode, DrawMode::True);
}

#[test]
fn bevel_draws_toned_bands_darkest_outside() {
    let style = style_with(Effects { bevel: Some(Bevel { depth: 0.6, steps: 4 }), ..Default::default() });
    let plain = Style::default();
    let scene = scene_for(&style, None);
    let a = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    let b = display_list(&scene, &View::finished(), &plain, &opts()).unwrap();
    let n = scene.strands.len() + scene.crossings.len();
    assert_eq!(a.items.len(), b.items.len() + 4 * n, "four bands per strand and per over redraw");
    let shade: Vec<_> = a.items.iter().filter(|it| it.group.as_deref() == Some("pass-shade")).collect();
    assert_eq!(shade.len(), 4 * scene.strands.len());
    // Widest band first and darkest; narrowest lightest.
    let base = a.strands[0].colour;
    let lum = |c: Rgba| u32::from(c.0) + u32::from(c.1) + u32::from(c.2);
    assert!(shade[0].paint.stroke_width > shade[3].paint.stroke_width);
    assert!(lum(shade[0].paint.stroke.unwrap()) < lum(base));
    assert!(lum(shade[3].paint.stroke.unwrap()) > lum(base));
    assert_eq!(to_svg(&scene, &View::finished(), &style, &opts()), to_svg(&scene, &View::finished(), &style, &opts()));
    dump("fx-bevel", &scene, &style, &View::finished());
}

#[test]
fn depth_darkens_under_passes_and_lightens_over_passes() {
    let style = style_with(Effects { depth: Some(Depth::default()), ..Default::default() });
    let scene = scene_for(&style, None);
    let list = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    let shade: Vec<_> = list.items.iter().filter(|it| it.group.as_deref() == Some("pass-shade")).collect();
    assert!(!shade.is_empty());
    let base: Vec<Rgba> = list.strands.iter().map(|s| s.colour).collect();
    let lum = |c: Rgba| u32::from(c.0) + u32::from(c.1) + u32::from(c.2);
    assert!(shade.iter().any(|it| it.paint.stroke.is_some_and(|c| lum(c) < lum(base[0]))), "shadows");
    assert!(shade.iter().any(|it| it.paint.stroke.is_some_and(|c| lum(c) > lum(base[0]))), "highlights");
    // Over redraws carry only level ≥ 0 tones at the crossing itself: every
    // pass-2 redraw path starts and ends at an over segment, so its items
    // exist per Crossing.
    let over: Vec<_> = list.items.iter().filter(|it| it.group.as_deref() == Some("pass-over-shade")).collect();
    assert!(over.len() >= scene.crossings.len());
    dump("fx-depth", &scene, &style, &View::finished());
}

#[test]
fn painted_and_true_effects_agree() {
    let style = style_with(Effects {
        bevel: Some(Bevel::default()),
        depth: Some(Depth::default()),
        ribbon_pattern: Some(hatch()),
        ..Default::default()
    });
    let scene = scene_for(&style, Some(GeometryMode::True));
    let raster = RasterOptions { dpi: 150.0, background: Some(Rgba::WHITE), ..Default::default() };
    let p = to_image(&scene, &View::Finished { mode: DrawMode::Painted }, &style, &opts(), &raster);
    let t = to_image(&scene, &View::Finished { mode: DrawMode::True }, &style, &opts(), &raster).unwrap();
    // The True Scene forces True: compare against a Painted-mode Scene instead.
    let ps = scene_for(&style, None);
    let p2 = to_image(&ps, &View::Finished { mode: DrawMode::Painted }, &style, &opts(), &raster).unwrap();
    let _ = p;
    assert_eq!((p2.width, p2.height), (t.width, t.height));
    let close = p2
        .data
        .chunks(4)
        .zip(t.data.chunks(4))
        .filter(|(a, b)| a.iter().zip(b.iter()).all(|(x, y)| (i16::from(*x) - i16::from(*y)).abs() <= 24))
        .count();
    let total = (t.width * t.height) as usize;
    assert!(close as f64 > 0.97 * total as f64, "{close} of {total} pixels agree");
    dump("fx-all-true", &scene, &style, &View::Finished { mode: DrawMode::True });
    dump("fx-all-painted", &ps, &style, &View::finished());
}

#[test]
fn region_colouring_with_pattern_and_bevel() {
    let style = Style {
        colouring: Colouring::Region {
            a: Rgba(0xe8, 0xd8, 0xb0, 255),
            b: Rgba(0x40, 0x60, 0x80, 255),
            strands: Rgba(0xc0, 0x40, 0x30, 255),
        },
        effects: Effects {
            region_pattern: Some(FillPattern {
                kind: PatternKind::Checker,
                spacing: Quantity::width(0.4),
                ink: Rgba(255, 255, 255, 60),
                ..hatch()
            }),
            bevel: Some(Bevel::default()),
            ..Default::default()
        },
        ..Style::default()
    };
    let scene = scene_for(&style, Some(GeometryMode::True));
    let svg = to_svg(&scene, &View::finished(), &style, &opts()).unwrap();
    assert!(svg.contains("url(#pattern-region)"));
    dump("fx-regions-checker", &scene, &style, &View::finished());
}
