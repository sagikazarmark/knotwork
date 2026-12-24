//! Fixtures built in code (the shared corpus under `docs/spec/fixtures/` does not exist yet).
#![allow(dead_code)]

use knotwork_core::{Border, Break, Design, FreeSource, GridSource, Pivot, Side, SideSet};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Scene, Style, layout};
use knotwork_render::SvgOptions;

pub fn plait(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}

pub fn breaks_5x7() -> Design {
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

pub fn triangle() -> Design {
    Design::free(FreeSource::polygon(3, 20.0))
}

pub fn open_border() -> Design {
    let mut g = GridSource::new(4, 4);
    g.border = Border::Open { sides: SideSet::of(&[Side::E]) };
    Design::grid(g)
}

/// Every fixture with its name.
pub fn fixtures() -> Vec<(&'static str, Design)> {
    vec![
        ("plait-2x3", plait(2, 3)),
        ("solomon-2x2", plait(2, 2)),
        ("frame-5x7-breaks", breaks_5x7()),
        ("free-triangle", triangle()),
        ("open-border-4x4", open_border()),
    ]
}

pub fn scene_with(d: &Design, style: &Style, purpose: Purpose, mode: Option<GeometryMode>) -> Scene {
    let knot = d.weave().unwrap();
    layout(&knot, d, style, purpose, &LayoutOptions { mode, ..Default::default() }).unwrap()
}

/// Screen Scene in the mode the default Style calls for (Painted).
pub fn painted(d: &Design) -> Scene {
    scene_with(d, &Style::default(), Purpose::Screen, None)
}

/// Screen Scene with true geometry.
pub fn trued(d: &Design) -> Scene {
    scene_with(d, &Style::default(), Purpose::Screen, Some(GeometryMode::True))
}

/// Options for byte-stable tests.
pub fn opts() -> SvgOptions {
    SvgOptions { generator: None, ..Default::default() }
}

/// Element-and-attribute tree of an SVG, ignoring whitespace-only text.
pub fn tree(svg: &str) -> String {
    let doc = roxmltree::Document::parse(svg).expect("well-formed SVG");
    let mut out = String::new();
    fn walk(n: roxmltree::Node, depth: usize, out: &mut String) {
        if n.is_element() {
            out.push_str(&" ".repeat(depth));
            out.push_str(n.tag_name().name());
            for a in n.attributes() {
                out.push_str(&format!(" {}={:?}", a.name(), a.value()));
            }
            out.push('\n');
            for c in n.children() {
                walk(c, depth + 1, out);
            }
        } else if n.is_text() {
            let t = n.text().unwrap_or("").trim();
            if !t.is_empty() {
                out.push_str(&" ".repeat(depth));
                out.push_str(&format!("text {t:?}\n"));
            }
        }
    }
    walk(doc.root_element(), 0, &mut out);
    out
}

/// Concatenation of every `d` attribute in document order (the geometry checksum input).
pub fn all_d(svg: &str) -> String {
    let doc = roxmltree::Document::parse(svg).unwrap();
    doc.descendants().filter_map(|n| n.attribute("d")).collect::<Vec<_>>().join("")
}

/// Values of `id` attributes that start with `prefix` followed by a number.
pub fn ids_with(svg: &str, prefix: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(svg).unwrap();
    doc.descendants()
        .filter_map(|n| n.attribute("id"))
        .filter(|id| id.strip_prefix(prefix).is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit())))
        .map(str::to_string)
        .collect()
}
