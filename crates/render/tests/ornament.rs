//! The Ornament ring in the display list and SVG: one group
//! (kerbs, then the band filled even-odd) drawn after every Strand and glyph
//! in Finished, X-ray and Skeleton views, Painted and True; never in the
//! Construction sheet; its colour is the Ornament's, else the kerb's.

mod common;

use common::*;
use knotwork_core::{Design, GridSource};
use knotwork_geom::{GeometryMode, Ornament, Purpose, Rgba, Ring, Role, Style};
use knotwork_render::{DrawMode, GroupKind, SvgOptions, UnderGap, View, display_list, to_svg};

fn ringed(colour: Option<Rgba>) -> Style {
    Style { ornament: Some(Ornament::Ring(Ring { colour, ..Ring::default() })), ..Style::default() }
}

#[test]
fn the_ring_is_grouped_and_drawn_last() {
    let d = Design::grid(GridSource::new(4, 4));
    let style = ringed(None);
    for (mode, view) in [
        (GeometryMode::Painted, View::finished()),
        (GeometryMode::True, View::Finished { mode: DrawMode::True }),
        (GeometryMode::True, View::XRay { hidden: knotwork_render::Hidden::default() }),
        (GeometryMode::True, View::Skeleton { under_gap: UnderGap::None, width_mm: 0.35 }),
    ] {
        let scene = scene_with(&d, &style, Purpose::Screen, Some(mode));
        assert_eq!(scene.items.iter().filter(|i| i.role == Role::Ornament).count(), 1);
        let list = display_list(&scene, &view, &style, &SvgOptions::default()).unwrap();
        let groups: Vec<_> = list.groups.iter().filter(|g| g.kind == GroupKind::Ornament).collect();
        assert_eq!(groups.len(), 1, "{view:?}");
        assert_eq!(groups[0].id, "ornament-1");
        let svg = to_svg(&scene, &view, &style, &SvgOptions::default()).unwrap();
        assert!(svg.contains("id=\"ornament-1\""), "{view:?}");
        let last_body = svg.rfind("pass-body").or_else(|| svg.rfind("strand-")).unwrap();
        assert!(svg.find("pass-ornament").unwrap() > last_body, "{view:?}: the ring comes after the Strands");
        if matches!(view, View::Skeleton { .. }) {
            assert!(!svg[svg.find("pass-ornament").unwrap()..].contains("fill-rule"), "skeleton strokes the edges");
        } else {
            let tail = &svg[svg.find("pass-ornament").unwrap()..];
            assert!(tail.contains("fill-rule=\"evenodd\""), "{view:?}");
            // The default band is the kerb's colour (black), stroked by the kerb and filled.
            assert!(tail.contains("fill=\"#000000\""), "{view:?}: {tail}");
        }
    }
    // The Construction sheet never draws it.
    let scene = scene_with(&d, &style, Purpose::Screen, Some(GeometryMode::True));
    let svg = to_svg(&scene, &View::construction(), &style, &SvgOptions::default()).unwrap();
    assert!(!svg.contains("ornament"));
}

#[test]
fn the_ring_takes_its_own_colour() {
    let d = Design::grid(GridSource::new(3, 3));
    let style = ringed(Some(Rgba(0x12, 0x34, 0x56, 255)));
    let scene = scene_with(&d, &style, Purpose::Screen, Some(GeometryMode::True));
    let svg = to_svg(&scene, &View::Finished { mode: DrawMode::True }, &style, &SvgOptions::default()).unwrap();
    let tail = &svg[svg.find("pass-ornament").unwrap()..];
    assert!(tail.contains("fill=\"#123456\""), "{tail}");
}
