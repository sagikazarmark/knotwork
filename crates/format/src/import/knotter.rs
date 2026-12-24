//! Knotter `.knot` files (Mattia Basaglia's Knotter 0.8–0.9.6, GPL-3; format read
//! from its `src/io/xml_exporter.cpp` and `xml_loader_v{2,3,4}.cpp`).
//!
//! The file is XML with root `<knot version="N">`:
//!
//! * **version 4** (Knotter 0.9.5–0.9.6): `<style>` (`colors`, `borders`, `cusp`
//!   {`shape`, `angle`, `distance`, `curve`}, `crossing` {`gap`, `slide`, `curve`},
//!   `stroke` {`width`, `style`, `join`}) and `<graph><nodes><node id x y>[<style>]`
//!   … `<edges><edge type v1 v2>[<style>]`;
//! * **version 3** (0.9.0–0.9.4): the same, except the edge type is in the `style`
//!   attribute, node styles use `min-angle`/`handle-length`, and the gap lives in
//!   `<cusp>`;
//! * **version ≤ 2** (0.8): `<graph><node id x y>` with nested `<edge type target/>`
//!   (each edge listed at both ends) and pen attributes on `<stroke>`.
//!
//! Edge types: `regular` → Cross, `inverted` → Flip, `wall` → Wall-along (Knotter's
//! `Edge_Wall` keeps the side and swaps the end), `hole` → Wall-across (`Edge_Hole`
//! keeps the end and swaps the side). Knotter's `Edge_Normal` draws the `\` diagonal
//! over on a rightward edge in screen coordinates (y down), which is Knotwork's default
//! chirality, so no Global flip is needed.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{Design, EdgeState, FreeEdge, FreeEdgeId, FreeSource, FreeVertexId};
use knotwork_geom::{Cusp, Quantity, Style};
use serde_json::{Map, Value};

use super::xml::{self, Element};
use super::{ImportError, ImportReport, Imported, Loss};
use crate::{Document, limits, round_f64};

/// Millimetres per Knotter pixel: a CSS pixel (1/96 in). Knotter has no physical
/// unit; this is the scale the importer assumes and reports.
pub const MM_PER_PX: f64 = 25.4 / 96.0;

/// Knotter's default stroke width in pixels (`graph.cpp`).
const DEFAULT_WIDTH_PX: f64 = 5.0;

struct RawNode {
    x: f64,
    y: f64,
    shape: Option<String>,
    styled: bool,
}

struct RawEdge {
    a: usize,
    b: usize,
    kind: String,
    styled: bool,
}

#[derive(Default)]
struct Tally {
    bad_numbers: usize,
    skipped_nodes: usize,
    skipped_edges: usize,
    duplicate_edges: usize,
    styled_nodes: usize,
    styled_edges: usize,
    unknown_types: BTreeSet<String>,
    unknown_types_n: usize,
    unknown_shapes: BTreeSet<String>,
}

fn num(s: Option<&str>, t: &mut Tally) -> f64 {
    let Some(s) = s else { return 0.0 };
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() => v,
        _ => {
            t.bad_numbers += 1;
            0.0
        }
    }
}

fn child_num(e: Option<&Element>, name: &str, t: &mut Tally) -> Option<f64> {
    let c = e?.child(name)?;
    Some(num(Some(&c.text()), t))
}

fn has_any(e: Option<&Element>, names: &[&str]) -> bool {
    e.is_some_and(|e| names.iter().any(|n| e.child(n).is_some()))
}

fn cusp_of(name: &str) -> Option<Cusp> {
    match name.trim() {
        "pointed" => Some(Cusp::Pointed),
        "round" => Some(Cusp::Round { r: Quantity::cell(0.34) }),
        "ogee" => Some(Cusp::Ogee),
        "polygonal" => Some(Cusp::Polygonal { n: 2 }),
        _ => None,
    }
}

fn state_of(kind: &str) -> Option<EdgeState> {
    match kind.trim() {
        "regular" => Some(EdgeState::Cross),
        "inverted" => Some(EdgeState::Flip),
        "wall" => Some(EdgeState::WallAlong),
        "hole" => Some(EdgeState::WallAcross),
        _ => None,
    }
}

/// The graph-wide style, from whichever layout the file uses.
#[derive(Default)]
struct GraphStyle {
    width: Option<f64>,
    gap: Option<f64>,
    slide: Option<f64>,
    shape: Option<String>,
    lost: Vec<String>,
}

fn graph_style(root: &Element, nested: bool, t: &mut Tally) -> GraphStyle {
    let mut g = GraphStyle::default();
    let Some(st) = root.child("style") else { return g };
    let cusp = st.child("cusp");
    if nested {
        // Version ≤ 2: pens as attributes; the cusp shape is `<style>`.
        if let Some(stroke) = st.child("stroke") {
            if stroke.attr("width").is_some() {
                g.width = Some(num(stroke.attr("width"), t));
            }
            if stroke.attr("color").is_some_and(|c| !c.trim().eq_ignore_ascii_case("#000000")) {
                g.lost.push("strand colour".into());
            }
            if stroke.attr("style").is_some_and(|s| s.trim() != "solid")
                || stroke.attr("point").is_some_and(|p| p.trim() != "round")
            {
                g.lost.push("pen style and join".into());
            }
        }
        if st.child("outline").is_some_and(|o| o.attr("style").is_some_and(|s| s.trim() != "nothing")) {
            g.lost.push("outline".into());
        }
        g.shape = cusp.and_then(|c| c.child("style")).map(Element::text);
        g.gap = child_num(cusp, "gap", t);
    } else {
        let colours = st.child("colors").map_or(0, |c| c.children("color").count());
        if colours > 0 {
            g.lost.push(format!("{colours} strand colour(s)"));
        }
        let borders = st.child("borders").map_or(0, |b| b.children("border").count());
        if borders > 0 {
            g.lost.push(format!("{borders} outline border(s)"));
        }
        g.shape = cusp.and_then(|c| c.child("shape")).map(Element::text);
        let crossing = st.child("crossing");
        // Version 3 kept the gap in <cusp>; version 4 moved it to <crossing>.
        g.gap = child_num(crossing, "gap", t).or_else(|| child_num(cusp, "gap", t));
        g.slide = child_num(crossing, "slide", t);
        if has_any(crossing, &["curve", "handle-length"]) {
            g.lost.push("crossing handle length".into());
        }
        if let Some(stroke) = st.child("stroke") {
            g.width = child_num(Some(stroke), "width", t);
            let brush = stroke.child("style").map(Element::text);
            if brush.as_deref().is_some_and(|b| b != "SolidPattern") {
                g.lost.push("fill pattern".into());
            }
            if stroke.child("join").is_some_and(|j| j.text() != "RoundJoin") {
                g.lost.push("pen join style".into());
            }
        }
    }
    if has_any(cusp, &["angle", "min-angle", "distance", "curve", "handle-length"]) {
        g.lost.push("cusp angle, distance and handle length".into());
    }
    g
}

/// Imports a Knotter `.knot` file (XML; versions 2–4) as a Free graph.
pub(super) fn import(bytes: &[u8]) -> Result<Imported, ImportError> {
    if bytes.len() > limits::MAX_FILE {
        return Err(ImportError::Dimensions(format!("file larger than {} bytes", limits::MAX_FILE)));
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let src = core::str::from_utf8(bytes).map_err(|e| ImportError::Syntax {
        line: 0,
        col: 0,
        message: format!("not UTF-8 text ({e})"),
    })?;
    let root = xml::parse(src).map_err(|e| ImportError::Syntax { line: e.line, col: e.col, message: e.message })?;
    if root.name != "knot" {
        return Err(ImportError::Invalid(format!("not a Knotter file: the root element is <{}>", root.name)));
    }
    let graph = root.child("graph").ok_or(ImportError::Missing("<graph>"))?;
    let version = root.attr("version").and_then(|v| v.trim().parse::<i64>().ok());
    let nested = graph.child("nodes").is_none() && graph.child("node").is_some();
    let mut t = Tally::default();
    let mut assumptions = Vec::new();
    match version {
        Some(v @ 2..=4) => assumptions.push(format!("Knotter file format version {v}")),
        Some(v) if v <= 1 => assumptions.push(format!("Knotter file format version {v}, read as version 2")),
        Some(v) => assumptions.push(format!("Knotter file format version {v} is newer than 4; read as version 4")),
        None => assumptions
            .push(format!("no Knotter format version; read as version {} from the layout", if nested { 2 } else { 4 })),
    }

    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut nodes: Vec<RawNode> = Vec::new();
    let mut edges: Vec<RawEdge> = Vec::new();
    let node_elements: Vec<&Element> = if nested {
        graph.children("node").collect()
    } else {
        graph.child("nodes").into_iter().flat_map(|n| n.children("node")).collect()
    };
    if node_elements.len() > limits::MAX_FREE_VERTICES {
        return Err(ImportError::Dimensions(format!(
            "{} nodes (at most {})",
            node_elements.len(),
            limits::MAX_FREE_VERTICES
        )));
    }
    for n in &node_elements {
        let id = n.attr("id").unwrap_or("").trim();
        if id.is_empty() || ids.contains_key(id) {
            t.skipped_nodes += 1;
            continue;
        }
        let style = n.child(if nested { "custom-style" } else { "style" });
        let shape = style.and_then(|s| s.child(if nested { "style" } else { "shape" })).map(Element::text);
        let styled = has_any(style, &["angle", "min-angle", "distance", "curve", "handle-length", "gap"]);
        ids.insert(id.to_owned(), nodes.len());
        nodes.push(RawNode { x: num(n.attr("x"), &mut t), y: num(n.attr("y"), &mut t), shape, styled });
    }
    if nodes.is_empty() {
        return Err(ImportError::Invalid("the graph has no nodes".into()));
    }
    if nested {
        // Each edge is listed at both of its ends; Knotter keeps the first.
        let mut pairs = BTreeSet::new();
        for n in &node_elements {
            let Some(&a) = n.attr("id").and_then(|id| ids.get(id.trim())) else { continue };
            for e in n.children("edge") {
                let Some(&b) = e.attr("target").and_then(|id| ids.get(id.trim())) else {
                    t.skipped_edges += 1;
                    continue;
                };
                if pairs.insert((a.min(b), a.max(b))) {
                    let kind = e.attr("type").unwrap_or("regular").to_owned();
                    edges.push(RawEdge { a, b, kind, styled: false });
                }
            }
        }
    } else {
        for e in graph.child("edges").into_iter().flat_map(|e| e.children("edge")) {
            let end = |k: &str| e.attr(k).and_then(|id| ids.get(id.trim())).copied();
            let (Some(a), Some(b)) = (end("v1"), end("v2")) else {
                t.skipped_edges += 1;
                continue;
            };
            // Version 4 names the type `type`; version 3 named it `style`.
            let kind = e.attr("type").or_else(|| e.attr("style")).unwrap_or("regular").to_owned();
            let styled = e.child("style").is_some_and(|s| s.elements().next().is_some());
            edges.push(RawEdge { a, b, kind, styled });
            if edges.len() > limits::MAX_FREE_EDGES {
                return Err(ImportError::Dimensions(format!("more than {} edges", limits::MAX_FREE_EDGES)));
            }
        }
    }

    let gs = graph_style(&root, nested, &mut t);
    let mut g = FreeSource::new();
    let vid: Vec<FreeVertexId> =
        nodes.iter().map(|n| g.add_vertex([round_f64(n.x * MM_PER_PX), round_f64(n.y * MM_PER_PX)])).collect();
    let mut vertex_overrides = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        t.styled_nodes += usize::from(n.styled);
        let Some(shape) = n.shape.as_deref() else { continue };
        if cusp_of(shape).is_some() {
            let mut m = Map::new();
            m.insert("at".into(), Value::String(format!("v{}", vid[i].0)));
            m.insert("cusp".into(), Value::String(shape.trim().to_owned()));
            vertex_overrides.push(Value::Object(m));
        } else {
            t.unknown_shapes.insert(shape.to_owned());
        }
    }
    let mut parallel: BTreeMap<(usize, usize), u8> = BTreeMap::new();
    let mut loops = 0;
    for e in &edges {
        t.styled_edges += usize::from(e.styled);
        let state = state_of(&e.kind).unwrap_or_else(|| {
            t.unknown_types_n += 1;
            if t.unknown_types.len() < 8 {
                t.unknown_types.insert(e.kind.clone());
            }
            EdgeState::Cross
        });
        loops += usize::from(e.a == e.b);
        let seen = parallel.entry((e.a.min(e.b), e.a.max(e.b))).or_insert(0);
        // Parallel edges are bent apart, on opposite sides of the straight one.
        let bend: i8 = match *seen {
            0 => 0,
            1 => 1,
            2 => -1,
            _ => {
                t.duplicate_edges += 1;
                continue;
            }
        };
        *seen += 1;
        let bend = if e.a > e.b { -bend } else { bend };
        let id = FreeEdgeId(g.edges.len() as u32);
        g.edges.insert(id, FreeEdge { a: vid[e.a], b: vid[e.b], state, bend });
    }

    let mut style = Style::default();
    let mut losses = Vec::new();
    let width_px = gs.width.filter(|w| *w > 0.0);
    if let Some(w) = width_px {
        style.width = Quantity::mm(round_f64(w * MM_PER_PX));
    }
    if let Some(gap) = gs.gap {
        let w = width_px.unwrap_or(DEFAULT_WIDTH_PX);
        style.gap = Quantity::mm(round_f64(((gap - w) / 2.0).max(0.0) * MM_PER_PX));
        assumptions.push(
            "Gap per side = (Knotter gap − stroke width) / 2: Knotter's gap is the whole interruption of the under strand"
                .to_owned(),
        );
    }
    if let Some(s) = gs.slide {
        style.slide = s.clamp(0.0, 1.0);
    }
    // Knotter falls back to its first registered shape (Pointed) and edge type
    // (regular) for unknown names (`main.cpp`, `resource_manager.cpp`); so do we.
    if let Some(shape) = gs.shape.as_deref() {
        match cusp_of(shape) {
            Some(c) => style.cusp = c,
            None => losses.push(Loss::Unsupported(format!("cusp shape {shape:?} (a plugin?); Pointed used"))),
        }
    }
    for l in gs.lost {
        losses.push(Loss::Style(l));
    }
    if t.styled_nodes > 0 {
        losses.push(Loss::Style(format!("cusp angle, distance or handle length on {} node(s)", t.styled_nodes)));
    }
    if t.styled_edges > 0 {
        losses.push(Loss::Style(format!("gap, slide or handle length on {} edge(s)", t.styled_edges)));
    }
    if !t.unknown_shapes.is_empty() {
        let names: Vec<_> = t.unknown_shapes.iter().map(|s| format!("{s:?}")).collect();
        losses.push(Loss::Unsupported(format!("per-node cusp shape(s) {} (plugins?)", names.join(", "))));
    }
    if t.unknown_types_n > 0 {
        let names: Vec<_> = t.unknown_types.iter().map(|s| format!("{s:?}")).collect();
        losses.push(Loss::Unsupported(format!(
            "{} edge(s) of unknown type {} imported as Cross",
            t.unknown_types_n,
            names.join(", ")
        )));
    }
    if t.skipped_nodes > 0 {
        losses.push(Loss::Ignored(format!("{} node(s) with a missing or duplicate id", t.skipped_nodes)));
    }
    if t.skipped_edges > 0 {
        losses.push(Loss::Ignored(format!("{} edge(s) to unknown nodes", t.skipped_edges)));
    }
    if t.duplicate_edges > 0 {
        losses.push(Loss::Ignored(format!("{} edge(s) beyond three parallel ones", t.duplicate_edges)));
    }
    if parallel.values().any(|n| *n > 1) {
        losses
            .push(Loss::Approximate("parallel edges are bent apart (Knotter draws them on top of each other)".into()));
    }
    if loops > 0 {
        losses.push(Loss::Approximate(format!("{loops} self-loop edge(s); Knotter does not define them")));
    }
    if t.bad_numbers > 0 {
        losses.push(Loss::Approximate(format!("{} unreadable number(s) read as 0, as Knotter does", t.bad_numbers)));
    }
    assumptions.push(format!(
        "1 Knotter px = 25.4/96 mm (a CSS pixel; {MM_PER_PX:.4} mm); y grows downwards in both; scale the Document if needed"
    ));

    let mut doc = Document::new(Design::free(g), style);
    if !vertex_overrides.is_empty() {
        doc.ext.unknown.insert("/design/overrides/vertices".into(), Value::Array(vertex_overrides));
    }
    let generator = root.attr("generator").map(|s| s.chars().take(80).collect::<String>());
    doc.meta.notes = Some(match generator {
        Some(generator) => format!("Imported from a Knotter file ({generator})"),
        None => "Imported from a Knotter file".to_string(),
    });
    Ok(Imported { document: doc, report: ImportReport { source: "knotter", losses, assumptions } })
}
