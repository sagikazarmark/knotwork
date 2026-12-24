//! The canvas: SVG in the DOM whose children come from the
//! DisplayList, culled to the viewport, at a level of detail, with an app-owned
//! overlay for hover, ghosts, cursor, selection and marquee.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::html::geometry::WheelDelta;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use knotwork_core::{Break, Pivot};
use knotwork_geom::format_number;
use knotwork_render::{layer_key, paint_attrs};

use super::ctl::{Ctl, use_ctl};
use crate::core::chunks::{ChunkCache, ChunkData, ChunkItem};
use crate::core::cursor::Dir;
use crate::core::cursor::pivot_row_col;
use crate::core::derive::{LOD_ITEM_BUDGET, ListRuns, Lists, Lod, is_detail, visible_centreline_d};
use crate::core::edit_session::{Phase, PointerEv};
use crate::core::explain::validity_id;
use crate::core::explain_text::break_key;
use crate::core::geometry::{GridFrame, P2, RectMm, Viewport};
use crate::core::grid_tool::{Button, Mods, PointerKind};
use crate::core::guides::GuideAxis;
use crate::core::layers::LayerId;
use crate::core::state::{Action, GuideAction, Hover, KeyName};
use crate::i18n::{Arg, t, tf};

#[cfg(test)]
#[path = "canvas_tests.rs"]
mod tests;

/// An `Rc` compared by pointer, for cheap props and memos.
#[derive(Clone)]
pub struct Shared<T>(pub Rc<T>);

impl<T> PartialEq for Shared<T> {
    fn eq(&self, o: &Self) -> bool {
        Rc::ptr_eq(&self.0, &o.0)
    }
}

/// Keeps a wheel gesture with the overlay it started on, after that overlay
/// has gone.
///
/// A trackpad or Magic Mouse keeps sending `wheel` events for a second or
/// two after the fingers lift (momentum). The browser latches those to the
/// element the gesture began on — until that element leaves the DOM, when it
/// hit-tests again. So scrolling a dialog's `modal-box` and closing it (×,
/// Esc, Enter) while the momentum runs puts the tail of the gesture on what
/// is now under the pointer: the canvas, whose `onwheel` pans it.
/// Inside the DOM the fix is simple: `wheel` events closer than `GAP` ms are
/// one train; a train that began inside an overlay (`[role=dialog]`,
/// `[role=menu]`, a popover — or anywhere while a modal dialog covered the
/// page) stops propagating once its target is outside one, so Dioxus's root
/// listener — hence the canvas — never sees that tail.
/// A capture listener on `document` runs before Dioxus's bubble listener on
/// `#main`; it is passive and never prevents the default, so the native
/// scrolling of whatever is under the pointer is untouched.
pub const WHEEL_GUARD_JS: &str = r#"
if (!window.__knotWheel) {
  window.__knotWheel = true;
  var OVERLAY = '[role=dialog], [role=menu], [data-testid=popover]';
  var MODAL = '[role=dialog][aria-modal=true]';
  var GAP = 200;
  var last = -1e9, began_in_overlay = false;
  document.addEventListener('wheel', function (e) {
    var here = !!(e.target && e.target.closest && e.target.closest(OVERLAY)) || !!document.querySelector(MODAL);
    if (e.timeStamp - last > GAP) began_in_overlay = here;
    last = e.timeStamp;
    if (began_in_overlay && !here) e.stopPropagation();
  }, { capture: true, passive: true });
}
return true;
"#;

/// Installs [`WHEEL_GUARD_JS`] once the DOM exists (idempotent).
pub fn use_wheel_guard() {
    use_effect(|| {
        let _ = document::eval(WHEEL_GUARD_JS);
    });
}

/// Which items are visible, at which LOD.
#[derive(Clone)]
pub struct Visible {
    /// One flag per item of the list being drawn.
    pub bits: Rc<Vec<bool>>,
    /// Visible source ordinals, in exact draw order. Large lists draw directly
    /// from this scope rather than scanning every chunk on each viewport change.
    pub indices: Rc<Vec<usize>>,
    /// LOD.
    pub lod: Lod,
}

impl PartialEq for Visible {
    fn eq(&self, o: &Self) -> bool {
        self.lod == o.lod && (Rc::ptr_eq(&self.indices, &o.indices) || self.indices == o.indices)
    }
}

/// Culls `list` to the viewport (padded 10 %).
pub fn cull(lr: &ListRuns, view: &RectMm) -> Vec<bool> {
    let v = view.padded(0.1);
    let mut bits = vec![false; lr.list.len()];
    lr.culling.visit(&lr.list, &v, |i| {
        bits[i] = true;
        true
    });
    bits
}

fn visible_indices(lr: &ListRuns, mut indices: Vec<usize>, lod: Lod) -> Visible {
    indices.sort_unstable();
    let mut bits = vec![false; lr.list.len()];
    for &i in &indices {
        bits[i] = true;
    }
    Visible { bits: Rc::new(bits), indices: Rc::new(indices), lod }
}

fn visible_skeleton(lr: &ListRuns, view: &RectMm) -> Visible {
    let mut indices = Vec::new();
    lr.culling.visit(&lr.list, &view.padded(0.1), |i| {
        indices.push(i);
        true
    });
    visible_indices(lr, indices, Lod::Skeleton)
}

/// Chooses the LOD and culls the list it draws. Skeleton-first lists
/// ([`Lists::complete`] false) are drawn at the Skeleton LOD.
pub fn visible_for(lists: &Lists, vp: &Viewport, dragging: bool) -> Visible {
    let vb = vp.view_box();
    if !lists.complete {
        let s = lists.skeleton.as_ref().unwrap_or(&lists.main);
        return visible_skeleton(s, &vb);
    }
    // Zoom/drag can force Skeleton without inspecting any full-detail items.
    if Lod::choose(vp.zoom, 0, 0, dragging) == Lod::Skeleton
        && let Some(s) = &lists.skeleton
    {
        return visible_skeleton(s, &vb);
    }
    let mut indices = Vec::new();
    let mut reduced = 0;
    // At most the list length can be visible. Small lists cannot cross either
    // budget, so there is no need to classify detail while counting them.
    let below_budget = lists.main.list.len() <= LOD_ITEM_BUDGET;
    let mut lod = Lod::choose(vp.zoom, 0, 0, dragging);
    lists.main.culling.visit(&lists.main.list, &vb.padded(0.1), |i| {
        indices.push(i);
        if !below_budget {
            reduced += usize::from(!is_detail(&lists.main.list, i));
            lod = Lod::choose(vp.zoom, indices.len(), reduced, dragging);
        }
        // Counts only increase. Once Skeleton is inevitable, stop inspecting
        // detail items, and query the Skeleton instead. Without a Skeleton the
        // Reduced fallback still needs all visible items.
        lod != Lod::Skeleton || lists.skeleton.is_none()
    });
    match (lod, &lists.skeleton) {
        (Lod::Skeleton, Some(s)) => visible_skeleton(s, &vb),
        (Lod::Skeleton, None) => visible_indices(&lists.main, indices, Lod::Reduced),
        _ => visible_indices(&lists.main, indices, lod),
    }
}

fn visible_during_navigation(lists: &Lists, vp: &Viewport, dragging: bool, zooming: bool) -> Visible {
    // Painted Reduced LOD drops kerbs, not Crossing passes. A one-level
    // reduction still mounts ~6,000 paths while traversing the budget boundary.
    // Keep the large Design's Skeleton during zoom; idle uses the exact normal
    // policy. Small Designs and wheel pan never enter this temporary policy.
    if zooming
        && lists.main.list.len() > LOD_ITEM_BUDGET
        && let Some(s) = &lists.skeleton
    {
        return visible_skeleton(s, &vp.view_box());
    }
    visible_for(lists, vp, dragging)
}

const ZOOM_QUIET_MS: u32 = 150;

/// One component-scoped quiet timer. A newer wheel event cancels the previous
/// timer; the generation check also rejects an already queued stale completion.
#[derive(Clone, Copy)]
struct ZoomNavigation {
    active: Signal<bool>,
    generation: CopyValue<u64>,
    timer: CopyValue<Option<dioxus::core::Task>>,
}

fn use_zoom_navigation() -> ZoomNavigation {
    let navigation = ZoomNavigation {
        active: use_signal(|| false),
        generation: use_hook(|| CopyValue::new(0)),
        timer: use_hook(|| CopyValue::new(None)),
    };
    let ctl = use_ctl();
    let loads = use_memo(move || ctl.session.read().loads);
    use_effect(move || {
        let _ = loads();
        navigation.cancel();
    });
    navigation
}

impl ZoomNavigation {
    fn start(self) {
        self.start_with(super::lifecycle::sleep_ms(ZOOM_QUIET_MS));
    }

    fn start_with(mut self, quiet: impl Future<Output = ()> + 'static) {
        self.cancel_timer();
        let generation = *self.generation.peek();
        if !*self.active.peek() {
            self.active.set(true);
        }
        let task = spawn(async move {
            quiet.await;
            self.finish(generation);
        });
        self.timer.set(Some(task));
    }

    fn finish(mut self, generation: u64) {
        if generation == *self.generation.peek() {
            self.timer.set(None);
            self.active.set(false);
        }
    }

    fn cancel_timer(&mut self) {
        if let Some(task) = self.timer.take() {
            task.cancel();
        }
        let next = self.generation.peek().wrapping_add(1);
        self.generation.set(next);
    }

    fn cancel(mut self) {
        self.cancel_timer();
        if *self.active.peek() {
            self.active.set(false);
        }
    }
}

fn hex(c: knotwork_geom::Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

fn num(v: f64) -> String {
    format_number(v, 3)
}

/// Dioxus diffs spread attributes by name in sorted order. Keep the SVG
/// writer's values, with an optional Skeleton width, but sort the DOM spread.
fn svg_paint_attrs(paint: &knotwork_render::ResolvedPaint, width_override: Option<f64>) -> Vec<Attribute> {
    let mut attrs: Vec<Attribute> = paint_attrs(paint, false)
        .into_iter()
        .map(|(name, value)| {
            let value = match (name, width_override) {
                ("stroke-width", Some(w)) => num(w),
                _ => value,
            };
            Attribute::new(name, value, None, false)
        })
        .collect();
    attrs.sort_unstable_by_key(|attr| attr.name);
    attrs
}

/// One `<path>` with its `ResolvedPaint` as the SVG writer's attributes
/// (`knotwork_render::paint_attrs`); `width_override` replaces the
/// stroke width. Keyed by the item's content key ([`ChunkItem::key`]).
#[cfg(test)]
fn path_el(it: &ChunkItem, width_override: Option<f64>) -> Element {
    path_el_key(it, width_override, format!("{:x}", it.key))
}

fn path_el_key(it: &ChunkItem, width_override: Option<f64>, key: String) -> Element {
    let p = &it.paint;
    // The common Painted ribbon is an opaque, unfilled, butt-capped miter
    // stroke. Put invariant attributes in Dioxus's cloned DOM template instead
    // of formatting and sending them again for every new path. Other paints
    // keep the SVG writer's complete attribute handling below.
    if p.fill.is_none()
        && p.fill_rule == knotwork_render::FillRule::NonZero
        && p.stroke.is_some_and(|c| c.3 == 255)
        && p.linecap == knotwork_render::LineCap::Butt
        && p.linejoin == knotwork_render::LineJoin::Miter
        && p.dash.is_none()
        && p.opacity == 1.0
        && p.pattern.is_none()
    {
        return rsx! {
            path {
                key: "{key}",
                id: it.id.clone(),
                d: it.d.clone(),
                fill: "none",
                stroke: hex(p.stroke.unwrap()),
                stroke_width: num(width_override.unwrap_or(p.stroke_width)),
                stroke_linecap: "butt",
                stroke_linejoin: "miter",
                stroke_miterlimit: "3",
            }
        };
    }
    let attrs = svg_paint_attrs(&it.paint, width_override);
    rsx! {
        path {
            key: "{key}",
            id: it.id.clone(),
            d: it.d.clone(),
            ..attrs,
        }
    }
}

/// The `<pattern>`s the list's paints refer to, written
/// as the SVG writer writes them so `url(#pattern-…)` resolves.
#[component]
fn PatternDefs(lists: Shared<Lists>) -> Element {
    let defs = lists.0.main.list.header().defs.clone();
    if defs.is_empty() {
        return rsx! {};
    }
    rsx! {
        defs {
            for d in defs {
                pattern {
                    key: "{d.id}",
                    id: "{d.id}",
                    pattern_units: "userSpaceOnUse",
                    x: "0",
                    y: "0",
                    width: num(d.tile_mm),
                    height: num(d.tile_mm),
                    for (i, (pd, paint)) in d.shapes.iter().enumerate() {
                        path {
                            key: "{i}",
                            d: "{pd}",
                            ..svg_paint_attrs(paint, None),
                        }
                    }
                }
            }
        }
    }
}

/// The items of one chunk whose bit is set in `mask`. Memoised:
/// an unchanged chunk keeps its `Rc` ([`ChunkCache`]) and is neither
/// re-rendered nor diffed.
#[component]
#[cfg(test)]
fn ChunkPaths(data: Shared<ChunkData>, mask: u64, width: Option<f64>) -> Element {
    // Yield the keyed path VNodes directly: a `for { {path_el(..)} }` body
    // wraps each path in an unkeyed VNode and matches those wrappers by position.
    rsx! {
        {data.0.items.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, it)| path_el(it, width))}
    }
}

/// The visible chunks of a list: per run, its chunks with their masks.
type DrawRuns = Vec<(usize, Vec<(u64, Rc<ChunkData>, u64)>)>;

type RunNode = (Rc<ChunkData>, usize, Element);

// Item keys are already well-mixed content hashes. The run map needs only
// distinguish their occurrence counter, not hash path strings a second time.
#[derive(Default)]
struct RunHasher(u64);

impl std::hash::Hasher for RunHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.rotate_left(5) ^ u64::from(*byte);
        }
    }
    fn write_u64(&mut self, value: u64) {
        self.0 = self.0.rotate_left(5) ^ value;
    }
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

type RunMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<RunHasher>>;

#[derive(Default)]
struct RunNodes {
    width: Option<f64>,
    nodes: RunMap<(u64, usize), RunNode>,
}

impl RunNodes {
    fn render(&mut self, chunks: &[(Shared<ChunkData>, u64)], width: Option<f64>) -> Vec<Element> {
        let count = chunks.iter().map(|(data, _)| data.0.items.len()).sum();
        let mut next = RunMap::with_capacity_and_hasher(count, Default::default());
        let mut occurrences = RunMap::<u64, usize>::with_capacity_and_hasher(count, Default::default());
        let mut out = Vec::with_capacity(count);
        for (data, mask) in chunks {
            for (i, item) in data.0.items.iter().enumerate() {
                // Chunk keys are unique only within a chunk. Include occurrence
                // within the entire run, counting culled items too, for siblings.
                let occurrence = occurrences.entry(item.key).or_default();
                let key = (item.key, item.ordinal.unwrap_or(*occurrence));
                *occurrence += 1;
                if mask >> i & 1 == 0 {
                    continue;
                }
                let retained = self.nodes.remove(&key).filter(|(old, j, _)| {
                    self.width == width
                        && (Rc::ptr_eq(old, &data.0) && *j == i
                            || old.items[*j].d == item.d && old.items[*j].paint == item.paint)
                });
                let node = match retained {
                    Some((old, j, node)) if old.items[j].id == item.id => node,
                    Some((_, _, Ok(node))) => {
                        // Crossing renumbering changes the user ID, not paint or
                        // geometry. Patch it without reformatting the paint.
                        let mut attrs = node.dynamic_attrs.clone();
                        for slot in &mut attrs {
                            for attr in slot {
                                if attr.name == "id" {
                                    *attr = Attribute::new("id", item.id.clone(), None, false);
                                }
                            }
                        }
                        Ok(dioxus::core::VNode::new(node.key.clone(), node.template, node.dynamic_nodes.clone(), attrs))
                    }
                    _ => path_el_key(item, width, format!("{:x}-{}", key.0, key.1)),
                };
                out.push(node.clone());
                next.insert(key, (data.0.clone(), i, node));
            }
        }
        self.width = width;
        self.nodes = next;
        out
    }
}

/// Direct keyed siblings within the existing Strand/layer group. Chunk data
/// still memoises exact content, but moving a path across a chunk boundary no
/// longer destroys its DOM node. Only the previous visible run is retained.
#[component]
fn RunPaths(chunks: Vec<(Shared<ChunkData>, u64)>, width: Option<f64>) -> Element {
    let nodes = use_hook(|| Rc::new(RefCell::new(RunNodes::default())));
    let paths = nodes.borrow_mut().render(&chunks, width);
    rsx! { {paths.into_iter()} }
}

/// Chunks of `lr` with any item shown (`shown`: per-item flags, all when
/// `None`), their data from `cache` (which is swept afterwards).
fn draw_runs(lr: &ListRuns, shown: Option<&[bool]>, reduced: bool, cache: &mut ChunkCache) -> DrawRuns {
    let ch = lr.chunks();
    let mut out = Vec::new();
    for (r, rc) in ch.runs.iter().enumerate() {
        let mut chunks = Vec::new();
        for sp in &ch.spans[rc.spans.clone()] {
            let mask = match shown {
                Some(bits) => sp.mask(bits, reduced),
                None => u64::MAX >> (64 - (sp.end - sp.start)),
            };
            if mask != 0 {
                chunks.push((sp.key, cache.get(&lr.list, ch, sp), mask));
            }
        }
        if !chunks.is_empty() {
            out.push((r, chunks));
        }
    }
    cache.sweep();
    out
}

/// A large list is never synchronously chunked in full, even on the first
/// detail frame. Only visible ordinals are hashed and copied. Partitioning this
/// scope changes neither source order nor path identity (RunPaths uses the
/// source ordinal to distinguish identical paths across visibility changes).
fn draw_visible_runs(lr: &ListRuns, visible: &Visible, cache: &mut ChunkCache) -> DrawRuns {
    if lr.list.len() <= LOD_ITEM_BUDGET {
        return draw_runs(lr, Some(&visible.bits), visible.lod == Lod::Reduced, cache);
    }
    let mut out: DrawRuns = Vec::new();
    let mut scope = Vec::with_capacity(crate::core::chunks::CHUNK_MAX);
    let mut current = None;
    let flush = |r: usize, scope: &mut Vec<usize>, out: &mut DrawRuns, cache: &mut ChunkCache| {
        if scope.is_empty() {
            return;
        }
        let data = cache.scoped(&lr.list, scope);
        let mask = u64::MAX >> (64 - scope.len());
        if out.last().is_none_or(|(last, _)| *last != r) {
            out.push((r, Vec::new()));
        }
        out.last_mut().unwrap().1.push((scope[0] as u64, data, mask));
        scope.clear();
    };
    for &i in visible.indices.iter() {
        if visible.lod == Lod::Reduced && is_detail(&lr.list, i) {
            continue;
        }
        let r = lr.runs.partition_point(|run| run.end <= i);
        if let Some(old) = current
            && (old != r || scope.len() == crate::core::chunks::CHUNK_MAX)
        {
            flush(old, &mut scope, &mut out, cache);
        }
        current = Some(r);
        scope.push(i);
    }
    if let Some(r) = current {
        flush(r, &mut scope, &mut out, cache);
    }
    cache.sweep();
    out
}

fn draw_run_key(lr: &ListRuns, r: usize) -> String {
    if lr.list.len() <= LOD_ITEM_BUDGET {
        format!("{:x}", lr.chunks().runs[r].key)
    } else {
        // Scope-independent structural group identity, without hashing an
        // offscreen Strand's potentially very long first path.
        format!("scope-{r}")
    }
}

/// The DisplayList layer: one `<g>` per run (Strand groups carry hover
/// handlers), its paths in list order (never re-sorted). [`RunPaths`] retains
/// paths across chunk boundaries while the chunk cache shares unchanged data.
#[component]
pub fn StrandsLayer(lists: Shared<Lists>, visible: Visible, ribbon_mm: f64) -> Element {
    let ctl = use_ctl();
    let cache = use_hook(|| Rc::new(RefCell::new(ChunkCache::default())));
    let lr: &ListRuns = match (visible.lod, &lists.0.skeleton) {
        (Lod::Skeleton, Some(s)) => s,
        _ => &lists.0.main,
    };
    // At the Skeleton LOD the centrelines stand in for ribbons: draw them at ribbon width.
    let width = (visible.lod == Lod::Skeleton).then_some(ribbon_mm);
    let runs = draw_visible_runs(lr, &visible, &mut cache.borrow_mut());
    rsx! {
        g { class: "strands",
            for (r, chunks) in runs {
                g {
                    key: "{draw_run_key(lr, r)}",
                    "data-layer": layer_key(lr.runs[r].layer),
                    "data-strand": lr.runs[r].strand.map(|s| s.to_string()),
                    class: if lr.runs[r].strand.is_some() { "strand" },
                    onpointerover: {
                        let s = lr.runs[r].strand;
                        move |_| {
                            if let Some(s) = s
                                && ctl.session.peek().editor.hover_strand != Some(s)
                            {
                                ctl.act(Action::HoverStrand(Some(s)));
                            }
                        }
                    },
                    RunPaths { chunks: chunks.into_iter().map(|(_, data, mask)| (Shared(data), mask)).collect(), width }
                }
            }
        }
    }
}

/// Construction-sheet Break bars and cell lines over any View.
#[component]
fn ConstructionOverlay(lists: Shared<Lists>, viewport: Viewport) -> Element {
    let cache = use_hook(|| Rc::new(RefCell::new(ChunkCache::default())));
    let Some((lr, shift)) = &lists.0.overlay else { return rsx! {} };
    let vb = viewport.view_box();
    let view = RectMm { x0: vb.x0 - shift.x, y0: vb.y0 - shift.y, x1: vb.x1 - shift.x, y1: vb.y1 - shift.y };
    let mut visible = visible_skeleton(lr, &view);
    visible.lod = Lod::Full;
    let runs = draw_visible_runs(lr, &visible, &mut cache.borrow_mut());
    rsx! {
        g {
            class: "construction-overlay",
            pointer_events: "none",
            transform: "translate({num(shift.x)} {num(shift.y)})",
            for (r, chunks) in runs {
                g { key: "{draw_run_key(lr, r)}",
                    RunPaths { chunks: chunks.into_iter().map(|(_, data, mask)| (Shared(data), mask)).collect(), width: None }
                }
            }
        }
    }
}

/// Hover halo beneath the Strands and what-if tints: `paths` are
/// the Strands' visible centrelines ([`visible_centreline_d`]) in list
/// coordinates, stroked `width_mm` wide. `dash_mm` dashes a tint; in mm,
/// so the dashes stay put while zooming.
#[component]
fn HaloLayer(lists: Shared<Lists>, paths: Vec<(u32, String)>, dash_mm: Option<f64>, width_mm: f64) -> Element {
    let colours = &lists.0.main.list.header().strands;
    rsx! {
        g { class: "halo", pointer_events: "none",
            for (s, d) in paths.iter() {
                path {
                    key: "{s}",
                    d: "{d}",
                    fill: "none",
                    stroke: colours.get(*s as usize).map_or("#888888".to_string(), |l| hex(l.colour)),
                    stroke_width: num(width_mm),
                    // Butt: a round cap would bulge into every under-gap (the
                    // pieces end there) — in X-ray it read as the hidden pass
                    // turning round.
                    stroke_linecap: "butt",
                    stroke_linejoin: "round",
                    stroke_dasharray: dash_mm.map(num),
                    opacity: "0.4",
                }
            }
        }
    }
}

fn glyph(frame: &GridFrame, p: Pivot, b: Break) -> Option<(P2, P2)> {
    let c = frame.pivot_mm(p);
    let h = frame.cell_mm * 0.45;
    match b {
        Break::None => None,
        Break::Horizontal => Some((P2::new(c.x - h, c.y), P2::new(c.x + h, c.y))),
        Break::Vertical => Some((P2::new(c.x, c.y - h), P2::new(c.x, c.y + h))),
    }
}

/// The faint dots at editable Pivots (in view), keyed by Pivot. Memoised: the
/// overlay re-renders on every pointer move, the dots only when they move.
#[component]
pub(super) fn PivotDots(dots: Vec<(i32, i32, P2)>, r: f64) -> Element {
    // Hit testing and keyboard navigation use GridFrame, never these decorative
    // nodes. Keep individual IDs on compact Sources; batch larger overlays into
    // exact circles so modal isolation does not restyle thousands of elements.
    if dots.len() > 128 {
        let paths = pivot_dot_paths(&dots, r);
        return rsx! {
            for (i, d) in paths.into_iter().enumerate() {
                path { key: "{i}", class: "pivot-dot", d, fill: "#7a7a7a", opacity: "0.55" }
            }
        };
    }
    let r = num(r);
    // `id = pivot-x-y` (doubled coordinates). A seam Pivot of a
    // wrapped Source is drawn twice: its second dot gets a `-2` suffix.
    let mut seen = std::collections::BTreeSet::new();
    let dots: Vec<(String, P2)> = dots
        .iter()
        .map(|(x, y, d)| {
            let id = format!("pivot-{x}-{y}");
            let id = if seen.insert((*x, *y)) { id } else { format!("{id}-2") };
            (id, *d)
        })
        .collect();
    rsx! {
        for (id, d) in dots {
            circle { key: "{id}", id: "{id}", class: "pivot-dot", cx: num(d.x), cy: num(d.y), r: r.clone(), fill: "#7a7a7a", opacity: "0.55" }
        }
    }
}

fn pivot_dot_paths(dots: &[(i32, i32, P2)], r: f64) -> Vec<String> {
    use std::fmt::Write;
    // Match the three-decimal SVG circle geometry, including its radius, before
    // calculating arc endpoints. Absolute moves keep every circle independent.
    let radius = num(r).parse::<f64>().unwrap();
    dots.chunks(64)
        .map(|chunk| {
            let mut d = String::new();
            for (_, _, p) in chunk {
                let x = num(p.x).parse::<f64>().unwrap();
                let y = num(p.y);
                let left = num(x - radius);
                let right = num(x + radius);
                let r = num(radius);
                write!(d, "M{left} {y}A{r} {r} 0 1 0 {right} {y}A{r} {r} 0 1 0 {left} {y}Z").unwrap();
            }
            d
        })
        .collect()
}

/// App-owned overlay: Pivot dots, masked cells, hover ring, ghosts, Pivot
/// cursor, selection rings and the marquee. Strokes are non-scaling (px).
#[component]
fn EditOverlay(zooming: bool) -> Element {
    let ctl = use_ctl();
    let s = ctl.session.read();
    let ed = &s.editor;
    let Some(frame) = ed.frame else { return rsx! {} };
    let Some(g) = s.doc.grid() else { return rsx! {} };
    let r = frame.cell_mm * 0.16;
    let vb = ed.viewport.view_box();
    let cell_px = frame.cell_mm * ed.viewport.scale();
    // Faint dots at every editable Pivot in view, when they are far enough apart.
    let mut dots: Vec<(i32, i32, P2)> = Vec::new();
    if s.break_zoom().is_none()
        && pivot_dots_visible(zooming, ed.prefs.grid_overlay, ed.layers.visible(LayerId::Construction), cell_px)
    {
        let a = frame.doubled(P2::new(vb.x0, vb.y0));
        let b = frame.doubled(P2::new(vb.x1, vb.y1));
        let (x0, x1) = ((a.x.floor() as i32).max(1), (b.x.ceil() as i32).min(2 * g.cols as i32 - 1));
        let (y0, y1) = ((a.y.floor() as i32).max(1), (b.y.ceil() as i32).min(2 * g.cell_rows() as i32 - 1));
        'outer: for y in y0..=y1 {
            for x in x0..=x1 {
                let p = Pivot::new(x, y);
                if p.has_pivot_parity() && g.is_user_pivot(p) {
                    dots.push((x, y, frame.pivot_mm(p)));
                    if dots.len() > crate::core::geometry::PIVOT_LIMIT {
                        dots.clear();
                        break 'outer;
                    }
                }
            }
        }
    }
    let masked: Vec<RectMm> = g
        .masks
        .iter()
        .map(|c| {
            RectMm::from_points(
                frame.at(2 * c.col as i32, 2 * c.row as i32),
                frame.at(2 * c.col as i32 + 2, 2 * c.row as i32 + 2),
            )
        })
        .filter(|r| r.intersects(&vb))
        .collect();
    let hover = match ed.hover {
        Hover::Pivot(p) => Some(frame.pivot_mm(p)),
        _ => None,
    };
    let hover_cell = match ed.hover {
        Hover::Cell(c) => Some(RectMm::from_points(
            frame.at(2 * c.col as i32, 2 * c.row as i32),
            frame.at(2 * c.col as i32 + 2, 2 * c.row as i32 + 2),
        )),
        _ => None,
    };
    let ghosts: Vec<(P2, Option<(P2, P2)>)> =
        ed.ghost.iter().chain(ed.sym_ghost.iter()).map(|(p, b)| (frame.pivot_mm(*p), glyph(&frame, *p, *b))).collect();
    let selected: Vec<P2> = ed.selection.pivots.iter().map(|p| frame.pivot_mm(*p)).collect();
    let selected_cells: Vec<RectMm> = ed
        .selection
        .cells
        .iter()
        .map(|c| {
            RectMm::from_points(
                frame.at(2 * c.col as i32, 2 * c.row as i32),
                frame.at(2 * c.col as i32 + 2, 2 * c.row as i32 + 2),
            )
        })
        .collect();
    let cursor = ed.cursor_visible.then(|| frame.pivot_mm(ed.cursor.pivot));
    // Introduce one editable dot before the first Break. Real hover and
    // keyboard feedback always win, and hidden construction stays hidden.
    let example = if ed.tool == crate::core::grid_tool::Tool::Break
        && cursor.is_none()
        && hover.is_none()
        && ghosts.is_empty()
        && !s.history.can_undo()
        && !s.history.can_redo()
    {
        dots.get(dots.len() / 2).map(|d| d.2)
    } else {
        None
    };
    let marquee = ed.marquee;
    rsx! {
        g { class: "overlay", pointer_events: "none",
            for (i, m) in masked.iter().enumerate() {
                rect { key: "m{i}", x: num(m.x0), y: num(m.y0), width: num(m.width()), height: num(m.height()), fill: "url(#mask-hatch)", stroke: "#9a9a9a", stroke_width: "1", vector_effect: "non-scaling-stroke" }
            }
            PivotDots { dots, r: r * 0.35 }
            if let Some(c) = example {
                circle { cx: num(c.x), cy: num(c.y), r: num(r), fill: "none", stroke: "white", stroke_width: "4", vector_effect: "non-scaling-stroke" }
                circle { class: "example-pivot", cx: num(c.x), cy: num(c.y), r: num(r), fill: "none", stroke: "var(--color-primary)", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
            for (i, c) in selected_cells.iter().enumerate() {
                rect { key: "sc{i}", x: num(c.x0), y: num(c.y0), width: num(c.width()), height: num(c.height()), fill: "#0b5cad", opacity: "0.12" }
            }
            if let Some(c) = hover_cell {
                rect { x: num(c.x0), y: num(c.y0), width: num(c.width()), height: num(c.height()), fill: "none", stroke: "#0b5cad", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
            for (i, (c, line)) in ghosts.iter().enumerate() {
                g { key: "g{i}", class: "is-ghost",
                    circle { cx: num(c.x), cy: num(c.y), r: num(r), fill: "none", stroke: "#b4006e", stroke_width: "1.5", stroke_dasharray: "3 2", vector_effect: "non-scaling-stroke" }
                    if let Some((a, b)) = line {
                        line { x1: num(a.x), y1: num(a.y), x2: num(b.x), y2: num(b.y), stroke: "#b4006e", stroke_width: "2.5", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
                    }
                }
            }
            for (i, c) in selected.iter().enumerate() {
                circle { key: "s{i}", class: "is-selected", cx: num(c.x), cy: num(c.y), r: num(r * 0.8), fill: "#0b5cad", opacity: "0.55" }
            }
            if let Some(c) = hover {
                circle { class: "is-hover", cx: num(c.x), cy: num(c.y), r: num(r), fill: "none", stroke: "#0b5cad", stroke_width: "2", vector_effect: "non-scaling-stroke" }
            }
            if let Some(c) = cursor {
                circle { id: "pivot-cursor-ring", cx: num(c.x), cy: num(c.y), r: num(r * 1.25), fill: "none", stroke: "#ffffff", stroke_width: "5", vector_effect: "non-scaling-stroke" }
                circle { cx: num(c.x), cy: num(c.y), r: num(r * 1.25), fill: "none", stroke: "#b4006e", stroke_width: "2.5", vector_effect: "non-scaling-stroke" }
            }
            if let Some(m) = marquee {
                rect { class: "marquee", x: num(m.x0), y: num(m.y0), width: num(m.width()), height: num(m.height()), fill: "#0b5cad", fill_opacity: "0.08", stroke: "#0b5cad", stroke_width: "1", stroke_dasharray: "4 3", vector_effect: "non-scaling-stroke" }
            }
        }
    }
}

fn pivot_dots_visible(zooming: bool, overlay: bool, construction: bool, cell_px: f64) -> bool {
    // At intermediate zoom the editable Pivot dots alone can add thousands of
    // SVG circles. Keep cursor/selection/ghost feedback, but restore the dense
    // construction dots together with settled detail after the wheel train.
    !zooming && overlay && construction && cell_px >= crate::core::geometry::PIVOT_MIN_PX
}

/// Ruler ticks in the preferred length unit; positions remain Scene mm.
#[component]
fn Ruler(horizontal: bool, viewport: Viewport, marker: Option<f64>, cursor: Option<f64>) -> Element {
    let ctl = use_ctl();
    let scale = super::guides::annotation_scale();
    let baseline = 9.0 * scale;
    let axis = if horizontal { GuideAxis::X } else { GuideAxis::Y };
    let loc = super::style_panel::use_num_locale();
    let unit = crate::i18n::length_unit();
    let mm_per_unit = if unit == crate::i18n::LengthUnit::In { 25.4 } else { 1.0 };
    let vb = viewport.view_box();
    let s = viewport.scale();
    let (lo, hi, _len_px) =
        if horizontal { (vb.x0, vb.x1, viewport.size_px.x) } else { (vb.y0, vb.y1, viewport.size_px.y) };
    let major = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0]
        .into_iter()
        .map(|m| m * mm_per_unit)
        .find(|m| *m >= 10.0 && m * s >= 40.0 * scale)
        .unwrap_or(1000.0 * mm_per_unit);
    let minor = if viewport.zoom >= 2.0 {
        mm_per_unit / if unit == crate::i18n::LengthUnit::In { 8.0 } else { 1.0 }
    } else if viewport.zoom >= 0.5 {
        if unit == crate::i18n::LengthUnit::In { mm_per_unit / 4.0 } else { 5.0 }
    } else {
        major
    };
    let mut ticks: Vec<(f64, bool, Option<String>)> = Vec::new();
    let mut v = (lo / minor).floor() * minor;
    let mut guard = 0;
    while v <= hi && guard < 2000 {
        let is_major = ((v / major) - (v / major).round()).abs() < 1e-6;
        ticks.push((
            (v - lo) * s,
            is_major,
            is_major.then(|| crate::core::quantity::format_num(v / mm_per_unit, 2, loc)),
        ));
        v += minor;
        guard += 1;
    }
    let mk = marker.map(|m| (m - lo) * s);
    let cu = cursor.map(|m| (m - lo) * s);
    rsx! {
        svg {
            class: if horizontal { "ruler top" } else { "ruler left" },
            "aria-hidden": "true",
            // Drag a guide out of the ruler (and back onto it to remove one).
            onpointerdown: move |e| {
                e.prevent_default();
                ctl.act(Action::Guide(GuideAction::Start { axis, index: None }));
            },
            onpointermove: move |_| {
                if ctl.session.peek().editor.guide_drag.is_some_and(|d| d.at.is_some()) {
                    ctl.act(Action::Guide(GuideAction::Move(None)));
                }
            },
            for (i, (p, big, label)) in ticks.iter().enumerate() {
                g { key: "{i}",
                    if horizontal {
                        line { x1: num(*p), x2: num(*p), y1: num(if *big { baseline + 1.0 } else { 21.0 }), y2: "24", stroke_width: "1" }
                        if let Some(l) = label { text { x: num(p + 2.0), y: num(baseline), "{l}" } }
                    } else {
                        line { y1: num(*p), y2: num(*p), x1: num(if *big { baseline + 1.0 } else { 21.0 }), x2: "24", stroke_width: "1" }
                        if let Some(l) = label { text { transform: "translate({num(baseline)} {num(p - 2.0)}) rotate(-90)", "{l}" } }
                    }
                }
            }
            if let Some(m) = mk {
                if horizontal {
                    line { class: "marker", x1: num(m), x2: num(m), y1: "0", y2: "24", stroke_width: "1" }
                } else {
                    line { class: "marker", y1: num(m), y2: num(m), x1: "0", x2: "24", stroke_width: "1" }
                }
            }
            if let Some(m) = cu {
                if horizontal {
                    line { class: "marker", x1: num(m), x2: num(m), y1: "12", y2: "24", stroke_width: "3" }
                } else {
                    line { class: "marker", y1: num(m), y2: num(m), x1: "12", x2: "24", stroke_width: "3" }
                }
            }
        }
    }
}

fn mods_of(m: dioxus::prelude::Modifiers) -> Mods {
    Mods { shift: m.shift(), alt: m.alt(), ctrl: m.ctrl() || m.meta() }
}

/// A raw pointer event for [`super::ctl::Ctl::pointer_event`].
fn raw(e: &PointerEvent, phase: Phase, px: P2) -> PointerEv {
    PointerEv {
        id: e.pointer_id(),
        kind: PointerKind::from_dom(&e.pointer_type()),
        phase,
        px,
        mods: mods_of(e.modifiers()),
        t_ms: super::ctl::now_ms(),
    }
}

/// Maps a platform key to the editor's key names.
pub fn key_name(k: &Key) -> Option<KeyName> {
    Some(match k {
        Key::ArrowLeft => KeyName::Nav(Dir::Left),
        Key::ArrowRight => KeyName::Nav(Dir::Right),
        Key::ArrowUp => KeyName::Nav(Dir::Up),
        Key::ArrowDown => KeyName::Nav(Dir::Down),
        Key::Home => KeyName::Nav(Dir::Home),
        Key::End => KeyName::Nav(Dir::End),
        Key::PageUp => KeyName::Nav(Dir::PageUp),
        Key::PageDown => KeyName::Nav(Dir::PageDown),
        Key::Enter => KeyName::Enter,
        Key::Escape => KeyName::Escape,
        Key::Delete => KeyName::Delete,
        Key::Backspace => KeyName::Backspace,
        Key::Character(s) if s == " " => KeyName::Space,
        Key::Character(s) => KeyName::Char(s.chars().next()?.to_ascii_lowercase()),
        _ => return None,
    })
}

fn canvas_summary(ctl: &Ctl) -> String {
    let s = ctl.session.read();
    let d = ctl.derived.read();
    let hidden = s.editor.edu.counts_hidden;
    let validity = if hidden {
        t("edu-validity-hidden")
    } else if d.knot_for != s.doc.design_rev {
        t("canvas-updating")
    } else if d.no_weave() {
        t("studio-no-weave")
    } else {
        d.knot.as_ref().map_or(String::new(), |k| t(validity_id(k.validity())))
    };
    // Before a lesson's reveal the summary does not say the count.
    let strands = if hidden { t("edu-count-hidden") } else { crate::t!("status-strands", n = d.strand_count()) };
    if let Some(g) = crate::core::free::free(s.doc.design()) {
        return tf(
            "a11y-canvas-summary-free",
            &[
                ("vertices", Arg::from(g.vertices.len())),
                ("edges", Arg::from(g.edges.len())),
                ("strands", Arg::from(strands)),
                ("validity", Arg::from(validity)),
            ],
        );
    }
    if crate::core::sites::uses_sites(s.doc.design()) {
        return tf(
            "a11y-canvas-summary-source",
            &[
                ("source", Arg::from(super::sources::source_label(s.doc.design()))),
                ("strands", Arg::from(strands)),
                ("validity", Arg::from(validity)),
            ],
        );
    }
    let (cols, rows) = s.doc.grid().map_or((0, 0), |g| (g.cols, g.cell_rows()));
    tf(
        "a11y-canvas-summary",
        &[
            ("cols", Arg::from(cols)),
            ("rows", Arg::from(rows)),
            ("strands", Arg::from(strands)),
            ("validity", Arg::from(validity)),
        ],
    )
}

/// The editor canvas with rulers.
#[component]
pub fn Canvas() -> Element {
    let ctl = use_ctl();
    let glyph_revision = super::ctl::use_glyph_revision();
    use_effect(move || {
        let _ = glyph_revision();
        ctl.sync();
    });
    let viewport = use_memo(move || ctl.session.read().editor.viewport);
    let dragging = use_memo(move || ctl.session.read().editor.dragging);
    let navigation = use_zoom_navigation();
    let lists = use_memo(move || ctl.derived.read().lists.clone().map(Shared));
    let layers = use_memo(move || ctl.session.read().editor.layers);
    let knot_on = use_memo(move || layers().visible(LayerId::Knot));
    let visible = use_memo(move || {
        let v = lists()
            .filter(|_| knot_on())
            .map(|l| visible_during_navigation(&l.0, &viewport(), dragging(), (navigation.active)()));
        // Not reactive: read by the scheduler when it starts a slow-path job.
        let mut drawn = ctl.drawn_lod;
        drawn.set(v.as_ref().map_or(Lod::Full, |v| v.lod));
        v
    });
    let tool = use_memo(move || ctl.session.read().editor.tool);
    let rulers = use_memo(move || ctl.session.read().editor.prefs.rulers);
    let overlay_on = use_memo(move || ctl.session.read().editor.prefs.grid_overlay);
    let markers = use_memo(move || {
        let s = ctl.session.read();
        let cur = s.editor.frame.filter(|_| s.editor.cursor_visible).map(|f| f.pivot_mm(s.editor.cursor.pivot));
        (s.editor.pointer_mm, cur)
    });
    let halo_ids = use_memo(move || {
        let s = ctl.session.read();
        let mut v: Vec<u32> = s.editor.hover_strand.into_iter().collect();
        // A Strand located by a Validity chip stays highlighted.
        v.extend(s.editor.selection.strands.iter().copied().filter(|x| Some(*x) != s.editor.hover_strand));
        let tint: Vec<u32> = s.editor.what_if.as_ref().map(|w| w.affected.clone()).unwrap_or_default();
        v.retain(|x| !tint.contains(x));
        (v, tint)
    });
    // The halo paths, built only when the highlighted Strands or the Scene change.
    let halo = use_memo(move || {
        let (v, tint) = halo_ids();
        let d = ctl.derived.read();
        let (Some(scene), Some(l)) = (d.scene.as_deref(), d.lists.as_deref()) else { return (Vec::new(), Vec::new()) };
        let offset = l.main.list.header().offset;
        let paths = |ids: &[u32]| ids.iter().map(|&s| (s, visible_centreline_d(scene, s, offset))).collect::<Vec<_>>();
        (paths(&v), paths(&tint))
    });
    let stage_busy = use_memo(move || ctl.derived.read().stage != crate::core::derive::Stage::Idle);
    let empty = use_memo(move || ctl.derived.read().empty);
    let error = use_memo(move || ctl.derived.read().error.clone());
    let width_mm = use_memo(move || ctl.derived.read().scene.as_ref().map_or(3.0, |s| s.width_mm));
    let mut mounted: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    // ResizeObserver may publish several intermediate sizes in a layout turn.
    // Retain only the latest; pointer/tool events still run in their exact order.
    let pending_size = use_hook(|| Rc::new(RefCell::new(None::<P2>)));
    let mut resizing = use_signal(|| false);

    let refresh_origin = move || {
        if let Some(m) = mounted.peek().clone() {
            let mut origin = ctl.canvas_origin;
            spawn(async move {
                if let Ok(r) = m.get_client_rect().await {
                    origin.set(P2::new(r.origin.x, r.origin.y));
                }
            });
        }
    };
    // Studio's compact workspace can scroll without resizing the Canvas. Keep
    // client-coordinate hit testing aligned with that scroll on both renderers.
    // The listener is capture-phase because element scroll events do not bubble.
    use_effect(move || {
        if mounted().is_none() {
            return;
        }
        let mut origin = ctl.canvas_origin;
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.__knotCanvasOriginDispose?.();
                const abort = new AbortController();
                let frame = 0;
                const update = () => {
                    frame = 0;
                    const canvas = document.querySelector('[data-testid=canvas-wrap]');
                    if (!canvas) return;
                    const rect = canvas.getBoundingClientRect();
                    dioxus.send([rect.left, rect.top]);
                };
                const schedule = () => { if (!frame) frame = requestAnimationFrame(update); };
                document.addEventListener('scroll', schedule, {capture:true, passive:true, signal:abort.signal});
                window.addEventListener('resize', schedule, {passive:true, signal:abort.signal});
                window.__knotCanvasOriginDispose = () => { abort.abort(); cancelAnimationFrame(frame); };
                update();
            "#,
            );
            while let Ok([x, y]) = eval.recv::<[f64; 2]>().await {
                let next = P2::new(x, y);
                if *origin.peek() != next {
                    origin.set(next);
                }
            }
        });
    });
    use_drop(|| {
        let _ = document::eval(
            "window.__knotCanvasOriginDispose?.(); delete window.__knotCanvasOriginDispose; return true;",
        );
    });
    let to_px = move |c: dioxus::html::geometry::ClientPoint| {
        let o = *ctl.canvas_origin.peek();
        P2::new(c.x - o.x, c.y - o.y)
    };

    let vp = viewport();
    let vb = vp.view_box();
    let view_box = format!("{} {} {} {}", num(vb.x0), num(vb.y0), num(vb.width()), num(vb.height()));
    let (pm, cm) = markers();
    let (halo_strands, tint) = halo();
    let summary = canvas_summary(&ctl);
    let help_id = if ctl.session.read().is_free() { "free-keys-help" } else { "a11y-canvas-help" };
    // The Pivot cursor's description (`a11y-pivot-announce`), the
    // text of the active descendant the application role points at.
    let cursor_text = {
        let s = ctl.session.read();
        let n = ctl.derived.read().strand_count();
        if let Some(g) = crate::core::free::free(s.doc.design()) {
            // A Free graph: the keyboard's element.
            use crate::core::free::FreeHit;
            match s.editor.free_focus {
                Some(FreeHit::Vertex(v)) => tf(
                    "a11y-free-focus-vertex",
                    &[
                        ("n", Arg::from(v.0 + 1)),
                        ("degree", Arg::from(g.edges.values().filter(|e| e.a == v || e.b == v).count())),
                        ("pinned", Arg::from(g.vertices.get(&v).is_some_and(|x| x.pinned))),
                    ],
                ),
                Some(FreeHit::Edge(e)) => g.edges.get(&e).map_or_else(String::new, |x| {
                    tf(
                        "a11y-free-focus-edge",
                        &[
                            ("n", Arg::from(e.0 + 1)),
                            ("a", Arg::from(x.a.0 + 1)),
                            ("b", Arg::from(x.b.0 + 1)),
                            ("state", Arg::from(crate::core::free::state_key(x.state))),
                        ],
                    )
                }),
                None => t("a11y-free-no-focus"),
            }
        } else {
            let p = s.editor.cursor.pivot;
            let (row, col) = pivot_row_col(p);
            let b = s.break_of(p);
            if s.editor.edu.counts_hidden {
                crate::t!("edu-pivot-announce", r = row, c = col, state = break_key(b))
            } else {
                crate::t!("a11y-pivot-announce", r = row, c = col, state = break_key(b), n = n)
            }
        }
    };
    let updating = stage_busy() || (navigation.active)();
    let wrap_class = format!("canvas-wrap tool-{}{}", tool().class(), if updating { " updating" } else { "" });

    rsx! {
        main {
            class: if rulers() { "canvas-area" } else { "canvas-area no-rulers" },
            aria_label: t("a11y-region-canvas"),
            onpointerup: move |_| {
                if ctl.session.peek().editor.guide_drag.is_some() {
                    ctl.act(Action::Guide(GuideAction::End));
                }
            },
            div { class: "ruler-corner", {t(crate::i18n::length_unit().label_id())} }
            if rulers() {
                Ruler { horizontal: true, viewport: vp, marker: pm.map(|p| p.x), cursor: cm.map(|p| p.x) }
            } else { div {} }
            if rulers() {
                Ruler { horizontal: false, viewport: vp, marker: pm.map(|p| p.y), cursor: cm.map(|p| p.y) }
            } else { div {} }
            div {
                class: "{wrap_class}",
                "data-testid": "canvas-wrap",
                aria_busy: "{updating}",
                tabindex: "0",
                role: "application",
                "data-f6": "canvas",
                aria_label: t("a11y-region-canvas"),
                aria_roledescription: t("canvas-aria"),
                aria_describedby: "canvas-summary canvas-help",
                aria_activedescendant: "pivot-cursor",
                onmounted: move |e| {
                    mounted.set(Some(e.data()));
                    refresh_origin();
                },
                onresize: move |e| {
                    if let Ok(sz) = e.get_content_box_size() {
                        *pending_size.borrow_mut() = Some(P2::new(sz.width, sz.height));
                        if !*resizing.peek() {
                            resizing.set(true);
                            let pending = pending_size.clone();
                            spawn(async move {
                                super::lifecycle::sleep_ms(16).await;
                                if let Some(size) = pending.borrow_mut().take()
                                    && ctl.session.peek().editor.viewport.size_px != size
                                {
                                    ctl.act(Action::CanvasSize(size.x, size.y));
                                }
                                resizing.set(false);
                            });
                        }
                    }
                    refresh_origin();
                },
                onfocus: move |_| ctl.act(Action::CanvasFocus(true)),
                onblur: move |_| ctl.act(Action::CanvasFocus(false)),
                onkeydown: move |e| {
                    // The context menu from the keyboard: Shift+F10 or the Menu key.
                    if e.key() == Key::ContextMenu || (e.key() == Key::F10 && e.modifiers().shift()) {
                        e.prevent_default();
                        e.stop_propagation();
                        ctl.act(Action::ContextAtCursor);
                        return;
                    }
                    if let Some(k) = key_name(&e.key())
                        && ctl.key(k, mods_of(e.modifiers()))
                    {
                        e.prevent_default();
                        e.stop_propagation();
                    }
                },
                onkeyup: move |e| {
                    if let Some(k) = key_name(&e.key())
                        && ctl.key_up(k, mods_of(e.modifiers()))
                    {
                        e.prevent_default();
                    }
                },
                onpointerleave: move |e| {
                    ctl.pointer_event(raw(&e, Phase::Leave, P2::default()));
                    if e.pointer_type() != "touch" {
                        ctl.act(Action::HoverStrand(None));
                    }
                },
                oncontextmenu: move |e| e.prevent_default(),
                onwheel: move |e| {
                    e.prevent_default();
                    let k = match e.delta() {
                        WheelDelta::Pixels(_) => 1.0,
                        WheelDelta::Lines(_) => 16.0,
                        WheelDelta::Pages(_) => 400.0,
                    };
                    let d = e.delta().strip_units();
                    let m = mods_of(e.modifiers());
                    if m.ctrl {
                        let px = to_px(e.client_coordinates());
                        let z = ctl.session.peek().editor.viewport.zoom * (-d.y * k * 0.0015).exp();
                        if d.y != 0.0 && lists.peek().as_ref().is_some_and(|l| {
                            l.0.main.list.len() > LOD_ITEM_BUDGET && l.0.skeleton.is_some()
                        }) {
                            navigation.start();
                        }
                        ctl.act(Action::ZoomAbout(px, z));
                    } else if m.shift {
                        navigation.cancel();
                        ctl.act(Action::PanBy(-d.y * k, -d.x * k));
                    } else {
                        navigation.cancel();
                        ctl.act(Action::PanBy(-d.x * k, -d.y * k));
                    }
                },
                svg {
                    class: "canvas",
                    xmlns: "http://www.w3.org/2000/svg",
                    view_box: "{view_box}",
                    role: "img",
                    "aria-labelledby": "canvas-summary",
                    // Pen and touch: every event goes through the gesture
                    // recogniser with its pointerId and pointerType (pinch, palm
                    // rejection, long press); pressure is not read.
                    onpointermove: move |e| ctl.pointer_event(raw(&e, Phase::Move, to_px(e.client_coordinates()))),
                    onpointerdown: move |e| {
                        let button = match e.trigger_button() {
                            Some(MouseButton::Secondary) => Button::Secondary,
                            Some(MouseButton::Auxiliary) => Button::Middle,
                            _ => Button::Primary,
                        };
                        ctl.pointer_event(raw(&e, Phase::Down(button), to_px(e.client_coordinates())));
                    },
                    onpointerup: move |e| ctl.pointer_event(raw(&e, Phase::Up, to_px(e.client_coordinates()))),
                    onpointercancel: move |e| ctl.pointer_event(raw(&e, Phase::Cancel, to_px(e.client_coordinates()))),
                    defs {
                        pattern {
                            id: "mask-hatch",
                            pattern_units: "userSpaceOnUse",
                            width: "2",
                            height: "2",
                            pattern_transform: "rotate(45)",
                            line { x1: "0", y1: "0", x2: "0", y2: "2", stroke: "#9a9a9a", stroke_width: "0.5" }
                        }
                    }
                    if let Some(l) = lists() {
                        if let (true, Some(bg)) = (l.0.main.list.header().background_rect, l.0.main.list.header().background) {
                            rect {
                                class: "bg",
                                x: num(vb.x0),
                                y: num(vb.y0),
                                width: num(vb.width()),
                                height: num(vb.height()),
                                fill: hex(bg),
                                onpointerover: move |_| if ctl.session.peek().editor.hover_strand.is_some() { ctl.act(Action::HoverStrand(None)) },
                            }
                        }
                    }
                    // The reference image beneath the knot.
                    super::layers::UnderlayImage {}
                    if let Some(l) = lists().filter(|_| layers().visible(LayerId::Knot)) {
                        PatternDefs { lists: l.clone() }
                        if !tint.is_empty() {
                            HaloLayer { lists: l.clone(), paths: tint.clone(), dash_mm: Some(0.6 * width_mm()), width_mm: width_mm() + 6.0 / vp.scale() }
                        }
                        if !halo_strands.is_empty() {
                            HaloLayer { lists: l.clone(), paths: halo_strands.clone(), dash_mm: None, width_mm: width_mm() + 6.0 / vp.scale() }
                        }
                        if let Some(v) = visible() {
                            StrandsLayer { lists: l.clone(), visible: v, ribbon_mm: width_mm() }
                        }
                    }
                    if let Some(l) = lists().filter(|_| overlay_on() && layers().visible(LayerId::Construction)) {
                        ConstructionOverlay { lists: l.clone(), viewport: vp }
                    }
                    EditOverlay { zooming: (navigation.active)() }
                    // A lesson's reveal: Strand numbers, ringed Crossings, the asked-about Pivot.
                    super::lesson::RevealOverlay {}
                    super::layers::SiteOverlay {}
                    super::border::PathDrawOverlay {}
                    super::capsule::CapsuleOverlay {}
                    if layers().visible(LayerId::Construction) {
                        super::free::FreeOverlay {}
                    }
                    super::free::SandboxOverlay {}
                    if layers().visible(LayerId::Guides) {
                        super::guides::GuidesLayer {}
                    }
                    super::layers::UnderlayHandles {}
                }
                super::layers::ContextMenuView {}
                if empty() {
                    div { class: "canvas-empty absolute inset-0 grid place-items-center p-4 text-center text-balance text-knot-muted pointer-events-none", "data-testid": "canvas-empty", role: "status",
                        {super::validity::empty_message(ctl.session.read().doc.design())}
                    }
                }
                if let Some(e) = error() {
                    div { class: "banner", role: "alert", {tf("err-derive", &[("msg", Arg::from(e))])} }
                }
                div { id: "canvas-summary", class: "sr-only", "{summary}" }
                div { id: "canvas-help", class: "sr-only", {t(help_id)} }
                div { class: "sr-only", role: "grid", aria_label: t("a11y-cursor-grid"),
                    div { role: "row",
                        div { id: "pivot-cursor", role: "gridcell", "{cursor_text}" }
                    }
                }
            }
        }
    }
}
