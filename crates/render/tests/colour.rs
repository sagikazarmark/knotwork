//! Colouring, palettes and contrast.

mod common;

use std::collections::BTreeMap;

use common::*;
use knotwork_geom::{Colouring, Palette, Rgb, Rgba, Style};
use knotwork_render::{
    View, Warning, check_contrast, colour_per_braid, contrast_ratio, display_list, palette_colours, resolve_colours,
};

fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

#[test]
fn palettes_are_the_spec_lists() {
    let okabe: Vec<String> = palette_colours(&Palette::OkabeIto).iter().map(|c| hex(*c)).collect();
    assert_eq!(okabe, ["#e69f00", "#56b4e9", "#009e73", "#f0e442", "#0072b2", "#d55e00", "#cc79a7", "#000000"]);
    let tol: Vec<String> = palette_colours(&Palette::TolBright).iter().map(|c| hex(*c)).collect();
    assert_eq!(tol, ["#4477aa", "#ee6677", "#228833", "#ccbb44", "#66ccee", "#aa3377", "#bbbbbb"]);
    let hc: Vec<String> = palette_colours(&Palette::HighContrast).iter().map(|c| hex(*c)).collect();
    assert_eq!(hc, ["#000000", "#ffffff", "#ffd700", "#0057e7", "#d62d20", "#008744"]);
    let greys: Vec<String> = palette_colours(&Palette::Greys).iter().map(|c| hex(*c)).collect();
    assert_eq!(greys, ["#cccccc", "#9f9f9f", "#737373", "#464646", "#1a1a1a"]);
    assert_eq!(palette_colours(&Palette::Custom(vec![Rgb(1, 2, 3)])), &[Rgb(1, 2, 3)]);
}

#[test]
fn per_braid_crossing_strands_differ() {
    for (name, d) in fixtures().into_iter().chain([("plait-20x20", plait(20, 20))]) {
        let scene = painted(&d);
        let idx = colour_per_braid(&scene, &Palette::OkabeIto);
        assert_eq!(idx.len(), scene.strands.len());
        let (colours, warnings) = resolve_colours(&scene, &Colouring::PerBraid, &Palette::OkabeIto);
        if name == "plait-20x20" {
            // Every diagonal of a 20×20 plait crosses every other: 20 colours needed.
            assert_eq!(warnings, [Warning::PaletteExhausted { needed: 20, available: 8 }]);
            let tol = Palette::Custom((0..20).map(|i| Rgb(i * 10, 0, 0)).collect());
            let (colours, warnings) = resolve_colours(&scene, &Colouring::PerBraid, &tol);
            assert!(warnings.is_empty());
            for c in &scene.crossings {
                assert_ne!(colours[c.over as usize], colours[c.under as usize]);
            }
            continue;
        }
        assert!(warnings.is_empty(), "{name}: {warnings:?}");
        for c in &scene.crossings {
            if c.over != c.under {
                assert_ne!(colours[c.over as usize], colours[c.under as usize], "{name}: crossing {}", c.index);
            }
        }
        // Deterministic.
        assert_eq!(colour_per_braid(&scene, &Palette::OkabeIto), idx);
    }
}

#[test]
fn per_braid_restarts_per_component() {
    // Two braids that never cross reuse palette index 0.
    let mut scene = painted(&plait(2, 3));
    let s0 = scene.strands[0].clone();
    scene.strands = (0..4).map(|i| knotwork_geom::StrandInfo { index: i, ..s0.clone() }).collect();
    let c0 = scene.crossings[0].clone();
    scene.crossings = vec![
        knotwork_geom::CrossingInfo { index: 0, over: 0, under: 1, ..c0.clone() },
        knotwork_geom::CrossingInfo { index: 1, over: 2, under: 3, ..c0.clone() },
        knotwork_geom::CrossingInfo { index: 2, over: 3, under: 3, ..c0 },
    ];
    let idx = colour_per_braid(&scene, &Palette::OkabeIto);
    assert_eq!(idx.into_iter().collect::<Vec<_>>(), [(0, 0), (1, 1), (2, 0), (3, 1)]);
}

#[test]
fn palette_exhaustion() {
    // 12 strands crossing pairwise need 12 colours; Okabe–Ito has 8.
    let mut scene = painted(&plait(2, 3));
    let s0 = scene.strands[0].clone();
    scene.strands = (0..12).map(|i| knotwork_geom::StrandInfo { index: i, ..s0.clone() }).collect();
    let c0 = scene.crossings[0].clone();
    let mut crossings = Vec::new();
    for a in 0..12u32 {
        for b in a + 1..12 {
            crossings.push(knotwork_geom::CrossingInfo {
                index: crossings.len() as u32,
                over: a,
                under: b,
                ..c0.clone()
            });
        }
    }
    scene.crossings = crossings;
    let (colours, warnings) = resolve_colours(&scene, &Colouring::PerBraid, &Palette::OkabeIto);
    assert_eq!(warnings, [Warning::PaletteExhausted { needed: 12, available: 8 }]);
    assert_eq!(colours.len(), 12);
    assert_eq!(colours[8], colours[0], "indices wrap");
    // Per strand: 20 strands over 8 colours.
    let big = painted(&plait(20, 20));
    let (colours, warnings) =
        resolve_colours(&big, &Colouring::PerStrand { overrides: BTreeMap::new() }, &Palette::OkabeIto);
    assert_eq!(warnings, [Warning::PaletteExhausted { needed: 20, available: 8 }]);
    assert_eq!(colours[8], colours[0]);
    // The warning reaches the DisplayList.
    let list = display_list(&big, &View::finished(), &Style::default(), &opts()).unwrap();
    assert!(list.warnings.contains(&Warning::PaletteExhausted { needed: 20, available: 8 }));
}

#[test]
fn per_strand_overrides_and_orphans() {
    let scene = painted(&plait(3, 3));
    let key = scene.strands[1].fingerprint.to_string();
    let red = Rgba(200, 0, 0, 255);
    let mut overrides = BTreeMap::new();
    overrides.insert(key, red);
    overrides.insert("9:deadbeef".to_string(), red);
    let (colours, warnings) = resolve_colours(&scene, &Colouring::PerStrand { overrides }, &Palette::OkabeIto);
    assert_eq!(colours[1], red);
    assert_eq!(colours[0], Rgb(0xe6, 0x9f, 0x00).opaque());
    assert_eq!(warnings, [Warning::OrphanOverride { key: "9:deadbeef".to_string() }]);
}

#[test]
fn single_custom_and_region() {
    let scene = painted(&plait(3, 3));
    let blue = Rgba(0, 0, 200, 255);
    let (c, w) = resolve_colours(&scene, &Colouring::Single(blue), &Palette::OkabeIto);
    assert!(c.iter().all(|x| *x == blue) && w.is_empty());
    let mut map = BTreeMap::new();
    map.insert(scene.strands[2].fingerprint.to_string(), blue);
    let fallback = Rgba(9, 9, 9, 255);
    let (c, w) = resolve_colours(&scene, &Colouring::Custom { map, fallback }, &Palette::OkabeIto);
    assert_eq!((c[0], c[1], c[2]), (fallback, fallback, blue));
    assert!(w.is_empty());
    let region = Colouring::Region { a: Rgba::WHITE, b: Rgba::BLACK, strands: blue };
    let (c, _) = resolve_colours(&scene, &region, &Palette::OkabeIto);
    assert!(c.iter().all(|x| *x == blue));
    // Region colouring forces True mode; the Scene has no region fills yet.
    let style = Style { colouring: region, ..Style::default() };
    let list = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    assert_eq!(list.mode, knotwork_render::DrawMode::True);
    assert!(list.warnings.contains(&Warning::NoRegionGeometry));
}

#[test]
fn contrast() {
    let yellow = Rgba(0xf0, 0xe4, 0x42, 255);
    let w = check_contrast(&[yellow], Rgba::WHITE, 3.0);
    match &w[..] {
        [Warning::LowContrast { a, b, ratio }] => {
            assert_eq!((*a, *b), (yellow.rgb(), Rgb::WHITE));
            assert!((ratio - 1.3).abs() < 0.05, "{ratio}");
        }
        other => panic!("{other:?}"),
    }
    assert!((contrast_ratio(Rgb::BLACK, Rgb::WHITE) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(Rgb::WHITE, Rgb::WHITE) - 1.0).abs() < 1e-12);
    assert!(check_contrast(&[Rgba::BLACK, Rgba::BLACK], Rgba::WHITE, 3.0).is_empty());
    // The coloured HighContrast entries meet 3:1 against at least one default background.
    for c in palette_colours(&Palette::HighContrast) {
        let best = contrast_ratio(*c, Rgb::WHITE).max(contrast_ratio(*c, Rgb::BLACK));
        assert!(best >= 3.0, "{c:?}");
    }
    // With a black kerb the strand colours do not meet the background: no warning.
    let scene = painted(&plait(2, 3));
    let list = display_list(&scene, &View::finished(), &Style::default(), &opts()).unwrap();
    assert!(list.warnings.is_empty(), "{:?}", list.warnings);
    // Without kerbs, a yellow strand on white is reported.
    let style = Style {
        stroke: knotwork_geom::StrokeStyle::Ribbon { outline: None },
        colouring: Colouring::Single(yellow),
        ..Style::default()
    };
    let scene = scene_with(&plait(2, 3), &style, knotwork_geom::Purpose::Screen, None);
    let list = display_list(&scene, &View::finished(), &style, &opts()).unwrap();
    assert!(list.warnings.iter().any(|w| matches!(w, Warning::LowContrast { .. })), "{:?}", list.warnings);
}
