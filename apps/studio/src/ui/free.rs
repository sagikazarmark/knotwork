//! Free-graph editing on the canvas and in the Design panel,
//! and the sandbox's canvas marks and switch: the graph
//! overlay (artboard, edges with their Edge-state glyphs, vertices, pins,
//! hover, keyboard focus, the Edge chain's rubber band), the Free-graph
//! fieldset (counts, Relax, pin, delete, keys) and the Sandbox fieldset.

use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
use knotwork_core::EdgeState;
use knotwork_geom::format_number;

use super::canvas::Shared;
use super::ctl::use_ctl;
use crate::core::free::{self, FreeHit};
use crate::core::free_tool::Hit;
use crate::core::geometry::{P2, RectMm};
use crate::core::grid_tool::Tool;
use crate::core::sandbox::{CutKind, SandboxHit};
use crate::core::state::{Action, FreeAction, Locate};
use crate::i18n::{t, tf};

#[cfg(test)]
#[path = "free_tests.rs"]
mod tests;

fn num(v: f64) -> String {
    format_number(v, 3)
}

const GRAPH: &str = "#4a4a52";
const HOVER: &str = "#0b5cad";
const FOCUS: &str = "#b4006e";
const FLIP: &str = "#c4161c";

/// SVG path data of a polyline.
fn path_d(p: &[P2]) -> String {
    let mut d = String::new();
    for (i, q) in p.iter().enumerate() {
        d.push(if i == 0 { 'M' } else { 'L' });
        d.push_str(&format!("{} {}", num(q.x), num(q.y)));
    }
    d
}

/// One edge as drawn: its polyline, midpoint, unit direction there and state.
#[derive(Clone, PartialEq)]
struct EdgeDraw {
    id: u32,
    pts: Vec<P2>,
    mid: P2,
    dir: P2,
    state: EdgeState,
}

#[derive(Clone, PartialEq)]
struct VertexDraw {
    id: u32,
    at: P2,
    pinned: bool,
}

/// Stable ID buckets bound each path's size and retain unaffected geometry
/// across edits/deletions. Even a fitted 40×40 graph mounts hundreds of nodes,
/// not tens of thousands. Nothing waits for an idle callback to become editable.
const BATCH: u32 = 64;

#[derive(Clone, PartialEq, Default)]
struct Geometry {
    edges: Vec<(u32, Shared<Vec<EdgeDraw>>)>,
    vertices: Vec<(u32, Shared<Vec<VertexDraw>>)>,
    art: Option<RectMm>,
}

fn retain_batches<T: PartialEq>(
    items: impl Iterator<Item = (u32, T)>,
    old: &[(u32, Shared<Vec<T>>)],
) -> Vec<(u32, Shared<Vec<T>>)> {
    let mut groups: Vec<(u32, Vec<T>)> = Vec::new();
    for (id, item) in items {
        let bucket = id / BATCH;
        if groups.last().is_none_or(|(key, _)| *key != bucket) {
            groups.push((bucket, Vec::new()));
        }
        groups.last_mut().unwrap().1.push(item);
    }
    groups
        .into_iter()
        .map(|(key, items)| {
            let retained =
                old.binary_search_by_key(&key, |(key, _)| *key).ok().map(|i| &old[i].1).filter(|data| *data.0 == items);
            (key, retained.map_or_else(|| Shared(Rc::new(items)), |data| Shared(data.0.clone())))
        })
        .collect()
}

fn geometry(design: &knotwork_core::Design, old: &Geometry) -> Geometry {
    let Some(g) = free::free(design) else { return Geometry::default() };
    let edges = g.edges.iter().filter_map(|(id, e)| {
        let (pa, pb) = (free::pos(g, e.a)?, free::pos(g, e.b)?);
        let line = free::polyline(pa, pb, e.bend);
        let mid = free::midpoint(pa, pb, e.bend);
        let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
        let len = dx.hypot(dy).max(1e-9);
        Some((id.0, EdgeDraw { id: id.0, pts: line, mid, dir: P2::new(dx / len, dy / len), state: e.state }))
    });
    Geometry {
        edges: retain_batches(edges, &old.edges),
        vertices: retain_batches(
            g.vertices
                .iter()
                .map(|(id, v)| (id.0, VertexDraw { id: id.0, at: P2::new(v.pos[0], v.pos[1]), pinned: v.pinned })),
            &old.vertices,
        ),
        art: free::artboard(design),
    }
}

/// Static geometry subscribes through small selectors; interaction subscribes
/// separately. A pointer sample cannot clone the Source, rebuild geometry, or
/// diff static paths.
#[component]
pub fn FreeOverlay() -> Element {
    let ctl = use_ctl();
    let revision = use_memo(move || {
        let s = ctl.session.read();
        (s.loads, s.doc.design_rev)
    });
    let previous = use_hook(|| Rc::new(RefCell::new(Geometry::default())));
    let data = use_memo(move || {
        let _ = revision();
        let next = geometry(ctl.session.peek().doc.design(), &previous.borrow());
        *previous.borrow_mut() = next.clone();
        next
    });
    let view = use_memo(move || {
        let s = ctl.session.read();
        let ed = &s.editor;
        (ed.viewport, ed.list_offset, ed.tool.is_free() || ed.prefs.grid_overlay)
    });
    rsx! {
        FreeGeometry { data, view, layer: GeometryLayer::Edges }
        FreeInteraction { edges_only: true }
        FreeGeometry { data, view, layer: GeometryLayer::Glyphs }
        FreeGeometry { data, view, layer: GeometryLayer::Vertices }
        FreeInteraction { edges_only: false }
    }
}

type OverlayView = (crate::core::geometry::Viewport, P2, bool);

/// Paint order matters: edge highlights sit below the single glyph background
/// and all vertex/pin markers, even when neither endpoint is an interaction hit.
#[derive(Clone, Copy, PartialEq)]
enum GeometryLayer {
    Edges,
    Glyphs,
    Vertices,
}

fn padded_view(view: RectMm, offset: P2, k: f64) -> RectMm {
    // Include the complete focus/glyph footprint at the viewport boundary.
    let p = 14.0 * k;
    RectMm {
        x0: view.x0 - offset.x - p,
        y0: view.y0 - offset.y - p,
        x1: view.x1 - offset.x + p,
        y1: view.y1 - offset.y + p,
    }
}

fn edge_visible(e: &EdgeDraw, view: RectMm) -> bool {
    e.pts.windows(2).any(|p| view.intersects(&RectMm::from_points(p[0], p[1])))
}

#[component]
fn FreeGeometry(data: Memo<Geometry>, view: Memo<OverlayView>, layer: GeometryLayer) -> Element {
    let data = data.read();
    let Some(art) = data.art else { return rsx! {} };
    let (vp, o, show) = view();
    let k = 1.0 / vp.scale();
    let bounds = padded_view(vp.view_box(), o, k);
    rsx! {
        g { class: "free-overlay free-geometry", pointer_events: "none", "aria-hidden": "true",
            transform: "translate({num(o.x)} {num(o.y)})",
            if layer == GeometryLayer::Edges {
                rect { class: "artboard", x: num(art.x0), y: num(art.y0), width: num(art.width()), height: num(art.height()),
                    fill: "none", stroke: "#9a9aa2", stroke_width: "1", stroke_dasharray: "6 4", vector_effect: "non-scaling-stroke" }
            }
            if show {
                if layer == GeometryLayer::Vertices {
                    for (key, vertices) in &data.vertices {
                        VertexPaths { key: "v{key}", data: vertices.clone(), view: bounds, k }
                    }
                } else {
                    for (key, edges) in &data.edges {
                        EdgePaths { key: "e{key}", data: edges.clone(), view: bounds, k, glyphs_only: layer == GeometryLayer::Glyphs }
                    }
                }
            }
        }
    }
}

fn circle_d(p: P2, r: f64) -> String {
    format!(
        "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0Z",
        num(p.x - r),
        num(p.y),
        num(r),
        num(r),
        num(2.0 * r),
        num(r),
        num(r),
        num(-2.0 * r)
    )
}

#[component]
fn EdgePaths(data: Shared<Vec<EdgeDraw>>, view: RectMm, k: f64, glyphs_only: bool) -> Element {
    let mut lines = String::new();
    let mut ids = String::new();
    let mut glyphs: [String; 4] = Default::default();
    let mut states: [String; 4] = Default::default();
    let mut circles: [String; 2] = Default::default();
    for e in data.0.iter().filter(|e| edge_visible(e, view)) {
        ids.push_str(&format!("{} ", e.id));
        if !glyphs_only {
            lines.push_str(&path_d(&e.pts));
            continue;
        }
        let index = match e.state {
            EdgeState::Cross => 0,
            EdgeState::Flip => 1,
            EdgeState::WallAlong => 2,
            EdgeState::WallAcross => 3,
        };
        states[index].push_str(&format!("{} ", e.id));
        let s = 6.0 * k;
        let d = e.dir;
        let n = P2::new(-d.y, d.x);
        let mut segment = |u: P2, len: f64| {
            glyphs[index].push_str(&path_d(&[
                P2::new(e.mid.x - u.x * len, e.mid.y - u.y * len),
                P2::new(e.mid.x + u.x * len, e.mid.y + u.y * len),
            ]));
        };
        if index < 2 {
            circles[index].push_str(&circle_d(e.mid, s * 1.05));
            segment(P2::new((d.x + n.x) / 2f64.sqrt(), (d.y + n.y) / 2f64.sqrt()), s * 0.7);
            segment(P2::new((d.x - n.x) / 2f64.sqrt(), (d.y - n.y) / 2f64.sqrt()), s * 0.7);
        } else {
            segment(if index == 2 { d } else { n }, s);
        }
    }
    if ids.is_empty() {
        return rsx! {};
    }
    if !glyphs_only {
        return rsx! {
            path { class: "free-edges", "data-edges": ids.trim_end(), d: lines, fill: "none", stroke: GRAPH,
                stroke_width: "1.25", stroke_dasharray: "5 3", vector_effect: "non-scaling-stroke", opacity: "0.85" }
        };
    }
    rsx! {
        for i in 0..4 {
            if !states[i].is_empty() {
                g { key: "{i}", "data-state": ["cross", "flip", "wall-along", "wall-across"][i], "data-edges": states[i].trim_end(),
                    if i < 2 {
                        path { d: circles[i].clone(), fill: "#ffffff", fill_opacity: "0.85", stroke: if i == 1 { FLIP } else { "none" }, stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
                    } else {
                        path { d: glyphs[i].clone(), fill: "none", stroke: "#ffffff", stroke_width: "7", stroke_linecap: "round", vector_effect: "non-scaling-stroke" }
                    }
                    path { d: glyphs[i].clone(), fill: "none", stroke: if i == 1 { FLIP } else { GRAPH },
                        stroke_width: if i < 2 { "2" } else { "3.5" }, stroke_linecap: if i < 2 { "butt" } else { "round" }, vector_effect: "non-scaling-stroke" }
                }
            }
        }
    }
}

#[component]
fn VertexPaths(data: Shared<Vec<VertexDraw>>, view: RectMm, k: f64) -> Element {
    let mut paths: [String; 2] = Default::default();
    let mut ids: [String; 2] = Default::default();
    let r = 5.0 * k;
    for v in data.0.iter().filter(|v| view.contains(v.at)) {
        let i = usize::from(v.pinned);
        ids[i].push_str(&format!("{} ", v.id));
        if v.pinned {
            paths[i].push_str(&format!(
                "M{} {}h{}v{}h{}Z",
                num(v.at.x - r),
                num(v.at.y - r),
                num(2.0 * r),
                num(2.0 * r),
                num(-2.0 * r)
            ));
        } else {
            paths[i].push_str(&circle_d(v.at, r));
        }
    }
    rsx! {
        for i in 0..2 {
            if !ids[i].is_empty() {
                path { key: "{i}", class: "free-vertices", "data-vertices": ids[i].trim_end(), "data-pinned": if i == 1 { "true" } else { "false" },
                    d: paths[i].clone(), fill: if i == 1 { GRAPH } else { "#ffffff" }, stroke: if i == 1 { "#ffffff" } else { GRAPH },
                    stroke_width: if i == 1 { "1.5" } else { "1.75" }, vector_effect: "non-scaling-stroke" }
            }
        }
    }
}

/// A bounded overlay of the current targets only. These retain the individual
/// semantic IDs and circles consumed by editor probes; the canvas owns keyboard
/// focus, announcements and coordinate hit testing, including touch radii.
#[component]
fn FreeInteraction(edges_only: bool) -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let Some(g) = free::free(s.doc.design()) else { return rsx! {} };
    let ed = &s.editor;
    let show = ed.tool.is_free() || ed.prefs.grid_overlay;
    let o = ed.list_offset;
    let k = 1.0 / ed.viewport.scale();
    let to_list = |p: P2| P2::new(p.x + o.x, p.y + o.y);
    let hover = match ed.hit_hover {
        Some(Hit::Free(h)) => Some(h),
        _ => None,
    };
    let mut hits = Vec::with_capacity(3);
    for hit in [hover, ed.free_focus, ed.chain.map(FreeHit::Vertex)].into_iter().flatten() {
        if matches!(hit, FreeHit::Edge(_)) == edges_only && !hits.contains(&hit) {
            hits.push(hit);
        }
    }
    let mut edges = Vec::new();
    let mut vertices = Vec::new();
    for hit in hits {
        match hit {
            FreeHit::Vertex(id) => {
                if let Some(v) = g.vertices.get(&id) {
                    vertices.push((
                        id.0,
                        to_list(P2::new(v.pos[0], v.pos[1])),
                        v.pinned,
                        hover == Some(hit),
                        ed.free_focus == Some(hit),
                        ed.chain == Some(id),
                    ));
                }
            }
            FreeHit::Edge(id) => {
                if let Some(e) = g.edges.get(&id)
                    && let (Some(a), Some(b)) = (free::pos(g, e.a), free::pos(g, e.b))
                {
                    let len = a.dist(b).max(1e-9);
                    edges.push((
                        EdgeDraw {
                            id: id.0,
                            pts: free::polyline(a, b, e.bend).into_iter().map(to_list).collect(),
                            mid: to_list(free::midpoint(a, b, e.bend)),
                            dir: P2::new((b.x - a.x) / len, (b.y - a.y) / len),
                            state: e.state,
                        },
                        ed.free_focus == Some(hit),
                    ));
                }
            }
        }
    }
    let band = ed.chain.filter(|_| !edges_only).and_then(|c| Some((to_list(free::pos(g, c)?), ed.pointer_mm?)));
    drop(s);
    let r = 5.0 * k;
    rsx! {
        g { class: "free-overlay free-interaction", pointer_events: "none", "aria-hidden": "true",
            if show {
                for (e, focus) in edges.iter() {
                    g { key: "e{e.id}", "data-edge": "{e.id}", "data-state": free::state_key(e.state),
                        path {
                            d: path_d(&e.pts), fill: "none",
                            stroke: if *focus { FOCUS } else { HOVER },
                            stroke_width: "2.5",
                            stroke_dasharray: "5 3", vector_effect: "non-scaling-stroke", opacity: "0.85",
                        }
                    }
                }
                for (id, p, pinned, hv, fc, chain) in vertices.iter().copied() {
                    g { key: "v{id}", "data-vertex": "{id}", "data-pinned": if pinned { "true" } else { "false" },
                        if fc {
                            circle { cx: num(p.x), cy: num(p.y), r: num(r * 1.9), fill: "none", stroke: "#ffffff", stroke_width: "5", vector_effect: "non-scaling-stroke" }
                            circle { class: "free-focus", cx: num(p.x), cy: num(p.y), r: num(r * 1.9), fill: "none", stroke: FOCUS, stroke_width: "2.5", vector_effect: "non-scaling-stroke" }
                        }
                        if chain {
                            circle { cx: num(p.x), cy: num(p.y), r: num(r * 1.5), fill: "none", stroke: FOCUS, stroke_width: "2", stroke_dasharray: "3 2", vector_effect: "non-scaling-stroke" }
                        }
                        if pinned {
                            rect { x: num(p.x - r), y: num(p.y - r), width: num(2.0 * r), height: num(2.0 * r), fill: GRAPH, stroke: if hv { HOVER } else { "#ffffff" }, stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
                        } else {
                            circle { cx: num(p.x), cy: num(p.y), r: num(r), fill: "#ffffff", stroke: if hv { HOVER } else { GRAPH }, stroke_width: if hv { "3" } else { "1.75" }, vector_effect: "non-scaling-stroke" }
                        }
                    }
                }
            }
            if let Some((a, b)) = band {
                line { class: "chain-band", x1: num(a.x), y1: num(a.y), x2: num(b.x), y2: num(b.y), stroke: FOCUS, stroke_width: "1.5", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
            }
        }
    }
}

/// Sandbox marks: flipped Crossings ringed red, cut strand pieces,
/// the tool's hover target, and the Crossing a Validity chip located.
#[component]
pub fn SandboxOverlay() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let ed = &s.editor;
    let k = 1.0 / ed.viewport.scale();
    let located = match ed.located {
        Some(Locate::Crossing(c)) => ed.crossing_at.get(c as usize).copied(),
        _ => None,
    };
    let (flipped, cuts, hover): (Vec<P2>, Vec<P2>, Option<P2>) = match (ed.sandbox, ed.sandbox_hits.as_deref()) {
        (true, Some(h)) => (
            h.crossings.iter().filter(|c| c.flipped).map(|c| c.at).collect(),
            h.corners.iter().filter(|c| c.cut).map(|c| c.at).collect(),
            match ed.hit_hover {
                Some(Hit::Sandbox(SandboxHit::Crossing(i))) => h.crossings.get(i).map(|c| c.at),
                Some(Hit::Sandbox(SandboxHit::Corner(i))) => h.corners.get(i).map(|c| c.at),
                _ => None,
            },
        ),
        _ => (Vec::new(), Vec::new(), None),
    };
    // The first end picked for a Merge.
    let merge =
        ed.merge_first.and_then(|m| ed.sandbox_hits.as_deref()?.corners.iter().find(|c| c.dart == m).map(|c| c.at));
    drop(s);
    let r = 9.0 * k;
    rsx! {
        g { class: "sandbox-overlay", pointer_events: "none", "aria-hidden": "true",
            for (i, p) in flipped.iter().enumerate() {
                circle { key: "f{i}", class: "flip-mark", cx: num(p.x), cy: num(p.y), r: num(r), fill: "none", stroke: FLIP, stroke_width: "2", stroke_dasharray: "3 2", vector_effect: "non-scaling-stroke" }
            }
            for (i, p) in cuts.iter().enumerate() {
                g { key: "c{i}", class: "cut-mark",
                    circle { cx: num(p.x), cy: num(p.y), r: num(r * 0.45), fill: FLIP, stroke: "#ffffff", stroke_width: "1.5", vector_effect: "non-scaling-stroke" }
                }
            }
            if let Some(p) = merge {
                circle { class: "merge-first", cx: num(p.x), cy: num(p.y), r: num(r * 0.9), fill: "none", stroke: FOCUS, stroke_width: "2.5", stroke_dasharray: "2 2", vector_effect: "non-scaling-stroke" }
            }
            if let Some(p) = hover {
                circle { class: "is-hover", cx: num(p.x), cy: num(p.y), r: num(r * 1.2), fill: "none", stroke: HOVER, stroke_width: "2.5", vector_effect: "non-scaling-stroke" }
            }
            if let Some(p) = located {
                circle { class: "located", cx: num(p.x), cy: num(p.y), r: num(r * 1.6), fill: "none", stroke: "#ffffff", stroke_width: "6", vector_effect: "non-scaling-stroke" }
                circle { cx: num(p.x), cy: num(p.y), r: num(r * 1.6), fill: "none", stroke: FOCUS, stroke_width: "3", vector_effect: "non-scaling-stroke" }
            }
        }
    }
}

/// The Free-graph fieldset of the Design panel.
#[component]
pub fn FreePanel() -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let Some(g) = free::free(s.doc.design()) else { return rsx! {} };
    let (nv, ne) = (g.vertices.len(), g.edges.len());
    let focus = s.editor.free_focus;
    let pinned = match focus {
        Some(FreeHit::Vertex(v)) => g.vertices.get(&v).map(|x| x.pinned),
        _ => None,
    };
    let chain = s.editor.chain.is_some();
    let snap = s.editor.prefs.snap;
    let busy = s.editor.relax_anim.is_some();
    let focus_text = match focus {
        Some(FreeHit::Vertex(v)) => tf("free-focus-vertex", &[("n", (v.0 + 1).into())]),
        Some(FreeHit::Edge(e)) => tf("free-focus-edge", &[("n", (e.0 + 1).into())]),
        None => t("free-focus-none"),
    };
    drop(s);
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
            legend { class: "fieldset-legend", {t("free-panel")} }
            p { class: "text-sm text-knot-muted", id: "free-counts", {tf("free-counts", &[("vertices", nv.into()), ("edges", ne.into())])} }
            div { class: "flex flex-wrap items-center gap-2",
                button {
                    r#type: "button", class: "btn btn-sm", id: "free-relax", disabled: nv < 2 || busy,
                    title: t("free-relax.tooltip"),
                    onclick: move |_| ctl.act(Action::Free(FreeAction::Relax)),
                    {t("free-relax")}
                }
                label { class: "label cursor-pointer gap-2", input { r#type: "checkbox", class: "checkbox checkbox-sm", checked: snap, onchange: move |_| ctl.act(Action::ToggleSnap) } {t("free-snap")} }
            }
            p { class: "text-sm text-knot-muted", aria_live: "off", "{focus_text}" }
            super::layers::VertexCuspRow {}
            div { class: "flex flex-wrap items-center gap-2",
                button {
                    r#type: "button", class: "btn btn-sm", disabled: pinned.is_none(),
                    onclick: move |_| ctl.act(Action::Free(FreeAction::TogglePinFocused)),
                    {if pinned == Some(true) { t("free-unpin") } else { t("free-pin") }}
                }
                button {
                    r#type: "button", class: "btn btn-sm", disabled: focus.is_none(),
                    onclick: move |_| ctl.act(Action::Free(FreeAction::DeleteFocused)),
                    {t("free-delete")}
                }
                if chain {
                    button { r#type: "button", class: "btn btn-sm btn-primary", onclick: move |_| ctl.act(Action::Free(FreeAction::EndChain)), {t("free-end-chain")} }
                }
            }
            details { class: "text-sm text-knot-muted",
                summary { class: "cursor-pointer link", {t("free-keys")} }
                p { class: "my-1", {t("free-keys-help")} }
            }
        }
    }
}

/// The Sandbox switch (both Sources): unlocks the Flip and Cut tools and
/// Flip in the Edge-state cycle; with the sandbox on, what the Cut
/// tool makes — Point, Loop, Merge (pick two ends) or Zoomorph (glyph id).
#[component]
pub fn SandboxFieldset() -> Element {
    let ctl = use_ctl();
    let (on, kind, glyph, pending, cut_active) = {
        let s = ctl.session.read();
        (
            s.editor.sandbox,
            s.editor.cut_kind,
            s.editor.zoomorph_glyph.clone(),
            s.editor.merge_first.is_some(),
            s.editor.tool == Tool::Cut,
        )
    };
    rsx! {
        fieldset { class: "fieldset border border-knot-border rounded-box p-2 mb-3 text-sm",
            legend { class: "fieldset-legend", {t("sandbox")} }
            label { class: "label cursor-pointer gap-2",
                input { r#type: "checkbox", class: "checkbox checkbox-sm", id: "sandbox-toggle", checked: on, onchange: move |e| ctl.act(Action::SetSandbox(e.checked())) }
                {t("sandbox-toggle")}
            }
            p { class: "text-sm text-knot-muted", {t("sandbox-help")} }
            // Active Cut settings live beside the canvas. Keep the inspector's
            // existing controls and IDs for preparation with any other tool.
            if on && !cut_active {
                p { class: "text-sm text-knot-muted", {t("sandbox-keys")} }
                div { class: "flex flex-wrap items-center gap-2", role: "radiogroup", aria_label: t("cut-kind"), id: "cut-kind",
                    span { class: "label", {t("cut-kind")} }
                    for k in CutKind::ALL {
                        label { key: "{k.key()}", class: "label cursor-pointer gap-2",
                            input { r#type: "radio", class: "radio radio-sm", name: "cut-kind", id: "cut-kind-{k.key()}", checked: kind == k, onchange: move |_| ctl.act(Action::SetCutKind(k)) }
                            {t(crate::core::borders::end_label_id(k.key()))}
                        }
                    }
                }
                if kind == CutKind::Zoomorph {
                    div { class: "flex flex-wrap items-center gap-2",
                        label { class: "label", r#for: "cut-glyph", {t("termination-glyph")} }
                        super::art::GlyphPicker { id: "cut-glyph", value: glyph.clone(), on_change: move |g| ctl.act(Action::SetZoomorphGlyph(g)) }
                    }
                    p { class: "text-sm text-knot-muted", {t("cut-zoomorph-note")} }
                }
                if kind == CutKind::Merge {
                    p { class: "text-sm text-knot-muted", role: "status", {if pending { t("cut-merge-second") } else { t("cut-merge-first") }} }
                }
            }
        }
    }
}

/// Tool buttons of the toolbar for the open Source (and the sandbox).
pub fn tools_for(free: bool, sandbox: bool) -> Vec<Tool> {
    let mut v: Vec<Tool> = if free {
        vec![Tool::AddVertex, Tool::EdgeChain, Tool::EdgeState, Tool::MoveVertex, Tool::Pin]
    } else {
        vec![Tool::Break, Tool::MaskPaint, Tool::MaskFlood, Tool::Select]
    };
    if sandbox {
        v.extend([Tool::Flip, Tool::Cut]);
    }
    v.extend([Tool::Pan, Tool::Measure]);
    v
}
