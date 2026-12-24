//! Zoomorph glyphs in the display list and SVG: one group per
//! glyph (kerbs, then the body filled even-odd in the Strand's colour), drawn
//! after the Strands in Finished, X-ray and Skeleton views, Painted and True.

mod common;

use common::*;
use knotwork_core::{BorderPath, BorderSource, Break, Design, GridSource, Pivot, TerminationKind};
use knotwork_geom::{GeometryMode, Purpose, Role, Style};
use knotwork_render::{DrawMode, GroupKind, SvgOptions, UnderGap, View, display_list, to_svg};

fn band() -> Design {
    let mut u = GridSource::new(3, 2);
    u.breaks.insert(Pivot::new(3, 2), Break::Horizontal);
    let z = |s: &str| Some(TerminationKind::Zoomorph { glyph: s.to_string() });
    Design::border(BorderSource {
        terminations: (z("knot.heads.hound"), z("knot.tails.fish")),
        ..BorderSource::new(BorderPath::Straight { length_units: 12.0 }, u)
    })
}

#[test]
fn glyphs_are_grouped_and_drawn_last() {
    let style = Style::default();
    for (mode, view) in [
        (GeometryMode::Painted, View::finished()),
        (GeometryMode::True, View::Finished { mode: DrawMode::True }),
        (GeometryMode::True, View::Skeleton { under_gap: UnderGap::None, width_mm: 0.35 }),
    ] {
        let scene = scene_with(&band(), &style, Purpose::Screen, Some(mode));
        let n = scene.items.iter().filter(|i| i.role == Role::Glyph).count();
        assert_eq!(n, 8);
        let list = display_list(&scene, &view, &style, &SvgOptions::default()).unwrap();
        let glyph_groups: Vec<_> = list.groups.iter().filter(|g| g.kind == GroupKind::Glyph).collect();
        assert_eq!(glyph_groups.len(), n, "{view:?}");
        assert!(
            glyph_groups.iter().any(|g| g.id == "glyph-1-start") && glyph_groups.iter().any(|g| g.id.ends_with("-end"))
        );
        let svg = to_svg(&scene, &view, &style, &SvgOptions::default()).unwrap();
        assert!(svg.contains("id=\"glyph-1-start\""), "{view:?}");
        if !matches!(view, View::Skeleton { .. }) {
            assert!(svg.contains("fill-rule=\"evenodd\""));
            // Glyph bodies come after every strand body.
            let last_body = svg.rfind("pass-body").unwrap();
            assert!(svg.find("pass-glyphs").unwrap() > last_body);
        }
    }
}
