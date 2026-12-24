//! The derivation chain: Design → Scaffold → Knot → Scene →
//! DisplayList, run incrementally through `KnotBuilder::step`,
//! `LayoutBuilder::step` and `DisplayListBuilder::step` so long jobs can
//! yield between slices ([`run_slow`]), with identity-stable Strand colours
//! across edits, Scene bounds pinned to the Grid ([`pin_bounds`]) so that
//! unchanged items keep their `d`, Skeleton-first lists when the canvas is
//! zoomed out ([`Lists::complete`]), and superseded Scenes and lists freed a
//! slice at a time.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use knotwork_core::{Design, Knot, KnotBuilder, StrandId, strand_identity_match};
use knotwork_geom::{Colouring, GeometryMode, Layer, LayoutBuilder, LayoutOptions, Purpose, Rgba, Role, Scene, Style};
use knotwork_render::{DisplayList, DisplayListBuilder, Hidden, SvgOptions, UnderGap, View, palette_colours};
use web_time::Instant;

use super::chunks::Chunking;
use super::doc::DocState;
use super::geometry::{GridFrame, P2};

/// Maximum estimated Source/Style work for synchronous derivation inside an
/// event handler. The legacy name is retained for timing clients.
pub const FAST_PATH_PIVOTS: usize = 900;
/// Time slice of the slow path before yielding to the event loop.
pub const SLICE_MS: f64 = 8.0;
/// Progress notifications are independent of compute slices/input yields.
pub const PROGRESS_MS: f64 = 100.0;
/// Visible-item budget per LOD level.
pub const LOD_ITEM_BUDGET: usize = 6000;

/// Which View the user picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ViewKind {
    /// Ribbons, kerbs and under-gaps.
    #[default]
    Finished,
    /// Centrelines only.
    Skeleton,
    /// Dots, Breaks and bands.
    Construction,
    /// Under passes visible.
    XRay,
}

impl ViewKind {
    /// All Views, in key order (1–4).
    pub const ALL: [ViewKind; 4] = [ViewKind::Finished, ViewKind::Skeleton, ViewKind::Construction, ViewKind::XRay];

    /// Stable key (`<select>` values, Document `view.kind`).
    pub const fn key(self) -> &'static str {
        match self {
            ViewKind::Finished => "finished",
            ViewKind::Skeleton => "skeleton",
            ViewKind::Construction => "construction",
            ViewKind::XRay => "xray",
        }
    }

    /// Inverse of [`Self::key`].
    pub fn from_key(k: &str) -> Option<ViewKind> {
        ViewKind::ALL.into_iter().find(|v| v.key() == k)
    }

    /// True when the View always draws True geometry. Only Finished and the
    /// Skeleton are exempt: the Skeleton has no ribbons, while the Construction
    /// sheet's bands are True ribbons.
    /// The editor then also *lays out* a True Scene ([`DeriveJob::scene_mode`]):
    /// a Painted Scene drawn in True mode strokes its centreline pieces, so its
    /// under-gaps would be butt-capped stroke ends and its hidden passes
    /// strokes too, not the trimmed geometry the View promises.
    pub const fn forces_true(self) -> bool {
        !matches!(self, ViewKind::Finished | ViewKind::Skeleton)
    }
}

/// The options of the Views kept by the editor (▾ popover; the Construction
/// sheet's options live in `Style::construction`).
/// Integers only, so a [`ViewChoice`] stays `Eq` and keys derivations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ViewOpts {
    /// Skeleton: break the centreline at under-gaps.
    pub skeleton_break: bool,
    /// Skeleton line width in µm (default 350).
    pub skeleton_width_um: u16,
    /// X-ray: the hidden centreline and Ribbon edges as dashed lines.
    pub xray_dashed: bool,
    /// X-ray: the hidden Ribbon translucent at this opacity in %.
    pub xray_translucent_pct: Option<u8>,
}

impl ViewOpts {
    /// Default view options.
    pub const DEFAULT: ViewOpts =
        ViewOpts { skeleton_break: true, skeleton_width_um: 350, xray_dashed: true, xray_translucent_pct: None };

    /// How the X-ray shows hidden passes; with neither option on, dashed.
    pub fn hidden(&self) -> Hidden {
        let a = self.xray_translucent_pct.map(|p| f32::from(p.min(100)) / 100.0);
        match (self.xray_dashed, a) {
            (false, Some(a)) => Hidden::Translucent(a),
            (true, Some(a)) => Hidden::Both(a),
            (_, None) => Hidden::Dashed,
        }
    }
}

impl Default for ViewOpts {
    fn default() -> Self {
        ViewOpts::DEFAULT
    }
}

/// The View the user picked with its options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct ViewChoice {
    /// Which View.
    pub kind: ViewKind,
    /// Options of the Views (kept while switching).
    pub opts: ViewOpts,
}

/// The four Views with default options. Named like the Views so call sites
/// read `ViewChoice::Skeleton`; compare [`ViewChoice::kind`] to test the View.
#[allow(non_upper_case_globals)]
impl ViewChoice {
    /// Finished.
    pub const Finished: ViewChoice = ViewChoice::of(ViewKind::Finished);
    /// Skeleton.
    pub const Skeleton: ViewChoice = ViewChoice::of(ViewKind::Skeleton);
    /// Construction sheet.
    pub const Construction: ViewChoice = ViewChoice::of(ViewKind::Construction);
    /// X-ray.
    pub const XRay: ViewChoice = ViewChoice::of(ViewKind::XRay);
}

impl ViewChoice {
    /// All Views (default options).
    pub const ALL: [ViewChoice; 4] =
        [ViewChoice::Finished, ViewChoice::Skeleton, ViewChoice::Construction, ViewChoice::XRay];

    /// A View with default options.
    pub const fn of(kind: ViewKind) -> ViewChoice {
        ViewChoice { kind, opts: ViewOpts::DEFAULT }
    }

    /// The same options, another View.
    pub const fn with_kind(self, kind: ViewKind) -> ViewChoice {
        ViewChoice { kind, opts: self.opts }
    }

    /// The render View.
    pub fn view(self, style: &Style) -> View {
        match self.kind {
            ViewKind::Finished => View::finished(),
            ViewKind::Skeleton => View::Skeleton {
                under_gap: if self.opts.skeleton_break { UnderGap::Break } else { UnderGap::None },
                width_mm: f64::from(self.opts.skeleton_width_um.max(1)) / 1000.0,
            },
            ViewKind::Construction => View::construction_from(&style.construction),
            ViewKind::XRay => View::XRay { hidden: self.opts.hidden() },
        }
    }

    /// Message id of the label.
    pub fn label_id(self) -> &'static str {
        match self.kind {
            ViewKind::Finished => "ui-view-finished",
            ViewKind::Skeleton => "ui-view-skeleton",
            ViewKind::Construction => "ui-view-construction-sheet",
            ViewKind::XRay => "ui-view-xray",
        }
    }
}

/// Level of detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Lod {
    /// Everything.
    #[default]
    Full,
    /// Outlines and kerbs dropped.
    Reduced,
    /// One Skeleton path per Strand.
    Skeleton,
}

impl Lod {
    /// The LOD for a zoom and the number of items visible at full detail,
    /// one level lower while dragging.
    pub fn choose(zoom: f64, visible_full: usize, visible_reduced: usize, dragging: bool) -> Lod {
        let mut l = if zoom <= 0.10 + 1e-9 {
            Lod::Skeleton
        } else if zoom < 0.25 {
            Lod::Reduced
        } else {
            Lod::Full
        };
        if l == Lod::Full && visible_full > LOD_ITEM_BUDGET {
            l = Lod::Reduced;
        }
        if l == Lod::Reduced && visible_reduced > LOD_ITEM_BUDGET {
            l = Lod::Skeleton;
        }
        if dragging {
            l = l.lower();
        }
        l
    }

    fn lower(self) -> Lod {
        match self {
            Lod::Full => Lod::Reduced,
            _ => Lod::Skeleton,
        }
    }
}

/// True for items dropped at [`Lod::Reduced`]: ribbon edges, Cusps and the
/// kerb passes of the Painted draw order.
pub fn is_detail(list: &super::editor_list::EditorList, i: usize) -> bool {
    let (role, group, _) = list.role_group(i);
    matches!(role, Role::RibbonEdge | Role::Cusp)
        || group.is_some_and(|g| g.starts_with("pass-kerb") || g.starts_with("pass-over-kerb"))
}

/// Scheduler progress, shown in the status bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stage {
    /// Up to date.
    #[default]
    Idle,
    /// Tracing Strands.
    Weaving {
        /// Done.
        done: usize,
        /// Total.
        total: usize,
    },
    /// Building geometry.
    LayingOut {
        /// Done.
        done: usize,
        /// Total.
        total: usize,
    },
    /// Building the DisplayLists.
    Listing {
        /// Done.
        done: usize,
        /// Total.
        total: usize,
    },
}

/// Stage timings of the last derivation (ms).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Timings {
    /// `Design::scaffold`.
    pub scaffold: f64,
    /// `KnotBuilder`.
    pub weave: f64,
    /// `LayoutBuilder`.
    pub layout: f64,
    /// `display_list` (all lists).
    pub list: f64,
    /// Layout constructor time, included in `layout`.
    pub layout_prepare: f64,
    /// Longest Scaffold, Knot, layout and list step (ms), excluding yields.
    pub longest_step: [f64; 4],
    /// Individual steps, Scaffold/Knot/layout/list; independent of slice count.
    pub steps: [usize; 4],
    /// This run's scheduler measurements, never cumulative across edits.
    pub slow: SlowDiagnostics,
}

/// Scheduler work attributed to the phase at the start of a slice/pause.
/// A slice may cross phases; exact compute totals remain in [`Timings`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SliceDiagnostics {
    /// Synchronous task segments between host pauses, including setup/callbacks.
    pub tasks: usize,
    /// Total synchronous time, including setup and publication callbacks.
    pub task_ms: f64,
    /// Longest synchronous segment between host pauses (not a browser Long Task).
    pub max_task_ms: f64,
    /// Compute slices (including constructor/finalization boundaries).
    pub slices: usize,
    /// Compute time inside those slices, excluding pause and publication time.
    pub compute_ms: f64,
    /// Longest compute slice.
    pub max_slice_ms: f64,
    /// Calls to the host's cooperative pause, including immediate-ready pauses.
    pub yields: usize,
    /// Elapsed awaiting pauses: includes host scheduling/rendering/input work.
    pub wait_ms: f64,
    /// Longest pause.
    pub max_wait_ms: f64,
    /// DerivedCell writes; potential signal notifications, not render counts.
    pub publications: usize,
}

/// Per-run diagnostic payload for status DOM attributes and native probes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlowDiagnostics {
    /// Scaffold, Knot, layout, lists (checkpoint lists included in lists).
    pub stages: [SliceDiagnostics; 4],
    /// Time spent inside DerivedCell publication callbacks.
    pub publication_ms: f64,
    /// Elapsed since entering run_slow, excluding later Trash/DOM completion.
    pub wall_ms: f64,
}

impl SlowDiagnostics {
    /// Machine-readable JSON for the status element's diagnostic attribute.
    pub fn json(&self) -> String {
        self.value().to_string()
    }

    fn value(&self) -> serde_json::Value {
        let stages: Vec<_> = self
            .stages
            .iter()
            .map(|s| {
                serde_json::json!({
                    "tasks": s.tasks, "task_ms": s.task_ms, "max_task_ms": s.max_task_ms,
                    "slices": s.slices, "compute_ms": s.compute_ms, "max_slice_ms": s.max_slice_ms,
                    "yields": s.yields, "wait_ms": s.wait_ms, "max_wait_ms": s.max_wait_ms,
                    "publications": s.publications,
                })
            })
            .collect();
        serde_json::json!({"order": ["scaffold", "weave", "layout", "list"], "stages": stages,
            "publication_ms": self.publication_ms, "wall_ms": self.wall_ms})
    }
}

impl Timings {
    /// Per-stage compute totals, step counts/maxima and scheduler diagnostics.
    /// Intended for one status DOM attribute; no cumulative previous-run values.
    pub fn diagnostic_json(&self) -> String {
        serde_json::json!({
            "compute_ms": [self.scaffold, self.weave, self.layout, self.list],
            "layout_prepare_ms": self.layout_prepare, "steps": self.steps,
            "max_step_ms": self.longest_step,
            "scheduler": self.slow.value(),
        })
        .to_string()
    }
    /// Sum.
    pub fn total(&self) -> f64 {
        self.scaffold + self.weave + self.layout + self.list
    }
}

/// A contiguous run of DisplayList items in one layer, optionally inside a
/// Strand group (`strand-N`). The canvas wraps Strand runs in a `<g>` that
/// carries hover handlers.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// Layer.
    pub layer: Layer,
    /// Strand index for `strand-N` groups.
    pub strand: Option<u32>,
    /// First item.
    pub start: usize,
    /// One past the last item.
    pub end: usize,
}

/// The visible centreline of a Strand — its `OverSegment`s and `UnderPiece`s
/// (the under centreline trimmed by the Gap), one sub-path each, in Scene
/// order — in the coordinates of a list with `offset`, as path data. What the
/// hover halo and what-if tints stroke: a halo of the whole
/// centreline shows through every under-gap, where it reads as part of the
/// hidden pass (in the X-ray it competed with the translucent Ribbon and, being
/// sized in px, moved with the zoom). Empty for a Strand the Scene has no
/// pieces of.
pub fn visible_centreline_d(scene: &Scene, strand: u32, offset: knotwork_geom::kurbo::Vec2) -> String {
    let mut d = String::new();
    for it in scene
        .items
        .iter()
        .filter(|it| it.prov.strand == Some(strand) && matches!(it.role, Role::OverSegment | Role::UnderPiece))
    {
        if !d.is_empty() {
            d.push(' ');
        }
        knotwork_geom::write_path_data(&mut d, &it.path, offset, 3);
    }
    d
}

/// Splits a list into runs.
pub fn runs(list: &super::editor_list::EditorList) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    list.visit_runs(|start, end, _, group, layer| {
        let strand = group.and_then(|g| g.strip_prefix("strand-")).and_then(|n| n.parse().ok());
        match out.last_mut() {
            Some(r) if r.layer == layer && r.strand == strand && r.end == start => r.end = end,
            _ => out.push(Run { layer, strand, start, end }),
        }
    });
    out
}

/// A DisplayList with its runs and, once drawn, its keyed chunks.
#[derive(Clone, Debug)]
pub struct ListRuns {
    /// The list.
    pub list: super::editor_list::EditorList,
    /// Its runs.
    pub runs: Vec<Run>,
    /// Bounds-only index, prepared before publication; no path hashing.
    pub culling: super::chunks::CullIndex,
    /// Content-defined chunks for small lists. Large lists draw demand-assembled
    /// visible scopes instead; explicit callers can still request full chunks.
    chunks: OnceCell<Chunking>,
}

impl PartialEq for ListRuns {
    fn eq(&self, o: &Self) -> bool {
        self.list == o.list && self.runs == o.runs
    }
}

impl ListRuns {
    /// Wraps a list.
    pub fn new(list: impl Into<super::editor_list::EditorList>) -> ListRuns {
        let list = list.into();
        let runs = runs(&list);
        let culling = super::chunks::CullIndex::new(&list);
        ListRuns { list, runs, culling, chunks: OnceCell::new() }
    }

    /// The keyed chunks the canvas draws ([`Chunking`]).
    pub fn chunks(&self) -> &Chunking {
        self.chunks.get_or_init(|| Chunking::new(self))
    }

    #[cfg(test)]
    pub(crate) fn has_chunks(&self) -> bool {
        self.chunks.get().is_some()
    }
}

/// Every list the canvas needs for one (Scene, View, colours).
#[derive(Clone, Debug, PartialEq)]
pub struct Lists {
    /// The chosen View (or Finished after a fallback). While `!complete`, the
    /// Skeleton list stands in for it (see [`Self::complete`]).
    pub main: ListRuns,
    /// Skeleton: hover halos and [`Lod::Skeleton`].
    pub skeleton: Option<ListRuns>,
    /// Construction sheet Break bars and cell lines drawn over every View
    /// while editing, with the shift into `main`'s list coordinates.
    pub overlay: Option<(Rc<ListRuns>, P2)>,
    /// The View actually shown.
    pub shown: ViewChoice,
    /// The requested View fell back to Finished.
    pub fallback: bool,
    /// Grid placement in `main`'s list mm.
    pub frame: Option<GridFrame>,
    /// False for the Skeleton-first lists of the slow path ([`run_slow`]):
    /// the canvas was drawing the Skeleton LOD, so the Skeleton and overlay
    /// lists are published as soon as they are built and the full-detail
    /// list follows in the background. Meanwhile `main` is the Skeleton list
    /// (same Scene bounds, so same size, offset and frame) carrying the
    /// previous full list's draw mode and warnings, and the canvas stays at
    /// [`Lod::Skeleton`].
    pub complete: bool,
}

/// Palette slots per Strand, kept stable across edits by `strand_identity_match`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ColourSlots {
    /// Slot per Strand id of the current Knot.
    pub slots: Vec<usize>,
}

impl ColourSlots {
    /// Resolve a historical assignment before consulting the previous Knot.
    /// Snapshot slots are raw indices: a shorter palette only affects paint.
    fn for_document(derived: &Derived, doc: &DocState, new: &Knot) -> ColourSlots {
        let context = &doc.colours;
        let palette_len = palette_colours(&doc.document.style.palette).len().max(1);
        if let Some(snapshot) = context.position.snapshot()
            && snapshot.fingerprints.iter().copied().eq(new.strands().iter().map(|s| s.fingerprint))
        {
            return snapshot.slots.clone();
        }
        if context.navigating || context.branch_baseline.is_some() {
            let baseline = context.branch_baseline.as_ref().or(context.nearest.as_ref()).and_then(|p| p.upgrade());
            let snapshot = baseline.as_ref().and_then(|p| p.snapshot());
            let matches: BTreeMap<_, _> = snapshot
                .map(|s| s.fingerprints.iter().copied().zip(s.slots.slots.iter().copied()).collect())
                .unwrap_or_default();
            let mut used = vec![0usize; palette_len];
            let mut slots: Vec<_> = new.strands().iter().map(|s| matches.get(&s.fingerprint).copied()).collect();
            for slot in slots.iter().flatten() {
                used[slot % palette_len] += 1;
            }
            for slot in &mut slots {
                if slot.is_none() {
                    let best = (0..palette_len).min_by_key(|i| (used[*i], *i)).unwrap();
                    used[best] += 1;
                    *slot = Some(best);
                }
            }
            return ColourSlots { slots: slots.into_iter().map(Option::unwrap).collect() };
        }
        let prev = derived
            .published_colours
            .as_ref()
            .filter(|(_, _, family)| family == &context.family)
            .map(|(k, slots, _)| (k.as_ref(), slots));
        if let Some((old, slots)) = prev
            && std::ptr::eq(old, new)
        {
            return slots.clone();
        }
        Self::next(prev, new, palette_len)
    }

    /// Slots for `new`: Strands matched to a Strand of `prev` keep its slot; new
    /// Strands take the least-used slot (lowest index on ties).
    pub fn next(prev: Option<(&Knot, &ColourSlots)>, new: &Knot, palette_len: usize) -> ColourSlots {
        let n = new.strands().len();
        let palette_len = palette_len.max(1);
        let Some((old, old_slots)) = prev else {
            return ColourSlots { slots: (0..n).map(|i| i % palette_len).collect() };
        };
        let m = strand_identity_match(old, new);
        let mut slots: Vec<Option<usize>> = vec![None; n];
        for (StrandId(i), StrandId(j)) in m {
            if let (Some(s), Some(dst)) = (old_slots.slots.get(i as usize), slots.get_mut(j as usize)) {
                *dst = Some(*s);
            }
        }
        let mut used = vec![0usize; palette_len];
        for s in slots.iter().flatten() {
            used[s % palette_len] += 1;
        }
        let slots = slots
            .into_iter()
            .map(|s| {
                s.unwrap_or_else(|| {
                    let best = (0..palette_len).min_by_key(|k| (used[*k], *k)).unwrap_or(0);
                    used[best] += 1;
                    best
                })
            })
            .collect();
        ColourSlots { slots }
    }
}

/// The Style the canvas renders with: Per Strand colouring becomes a Custom map
/// from fingerprint to the Strand's stable palette slot (user overrides win).
pub fn render_style(style: &Style, knot: &Knot, slots: &ColourSlots) -> Style {
    let Colouring::PerStrand { overrides } = &style.colouring else { return style.clone() };
    let palette = palette_colours(&style.palette);
    let colour = |slot: usize| palette.get(slot % palette.len().max(1)).map_or(Rgba::BLACK, |c| c.opaque());
    let map = knot
        .strands()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let key = s.fingerprint.to_string();
            let c = overrides.get(&key).copied().unwrap_or_else(|| colour(slots.slots.get(i).copied().unwrap_or(i)));
            (key, c)
        })
        .collect::<BTreeMap<_, _>>();
    Style { colouring: Colouring::Custom { map, fallback: colour(0) }, ..style.clone() }
}

/// Widens a Grid Scene's bounds to the Grid's cell rectangle (the hull of its
/// primary dots), so that the editor's lists have a stable origin.
///
/// A DisplayList is origin-shifted by its bounds (`list = scene + offset`), and
/// the tight bounds of the geometry move when a Break near the border moves a
/// Cusp. Without this a toggle could shift every `d` string — and redraw every
/// DOM node — and the drawing would jump by a fraction of a
/// millimetre. Still a pure function of the Scene; geometry outside the cell
/// rectangle keeps widening the bounds. Exports lay out their own Scenes.
pub fn pin_bounds(scene: &mut Scene) {
    let Some(c) = &scene.construction else { return };
    let mut it = c.primary_dots.iter();
    let Some(first) = it.next() else { return };
    let cells = it.fold(knotwork_geom::kurbo::Rect::from_points(*first, *first), |r, p| r.union_pt(*p));
    scene.bounds = scene.bounds.union(cells);
}

/// List options for the canvas: ids on, English labels, no XML declaration.
pub fn list_options() -> SvgOptions {
    SvgOptions { xml_decl: false, pretty: false, generator: None, ..SvgOptions::default() }
}

/// Builds every list for a Scene. Pure and synchronous (a View change on a
/// small Grid); large Grids step a [`ListJob`] instead.
pub fn build_lists(scene: &Scene, style: &Style, view: ViewChoice) -> Result<Lists, knotwork_render::Error> {
    let inputs = ListInputs::new(style.clone(), view);
    let mut job = ListJob::new(scene, &inputs)?;
    while !job.step(usize::MAX) {}
    job.finish()
}

/// Items' worth of work per [`ListJob::step`] call (about a millisecond on a
/// 200×200 Grid; see `DisplayListBuilder::step`).
pub const LIST_BUDGET: usize = 1500;

/// Units of work per `LayoutBuilder::step` call (a millisecond or two on a
/// 200×200 Grid; see `LayoutBuilder::step`).
pub const LAYOUT_BUDGET: usize = 2000;

/// What the lists of one (Scene, View) are drawn with, owned so that a
/// [`ListJob`] can borrow it across yields.
pub struct ListInputs {
    style: Style,
    view: ViewChoice,
    /// The requested View, Finished (the fallback), the hover Skeleton and the
    /// construction overlay.
    views: [View; 4],
    opts: SvgOptions,
    reuse: Option<knotwork_render::RenderReuse>,
}

impl ListInputs {
    /// Inputs for `view` drawn with the render `style` ([`render_style`]).
    pub fn new(style: Style, view: ViewChoice) -> ListInputs {
        let views = [
            view.view(&style),
            View::finished(),
            View::skeleton(UnderGap::None),
            View::Construction { dots: false, breaks: true, bands: false, cell_lines: true, grey_k: 15 },
        ];
        ListInputs { style, view, views, opts: list_options(), reuse: None }
    }

    /// Reuse pure renderer preparation across edits; output metadata is rebuilt.
    pub fn with_reuse(mut self, reuse: knotwork_render::RenderReuse) -> Self {
        self.reuse = Some(reuse);
        self
    }
}

/// [`build_lists`] in steps, each list through `DisplayListBuilder::step`:
/// the Skeleton and the construction overlay first (small; enough for the
/// Skeleton LOD, see [`Self::early_lists`]), then the main list.
pub struct ListJob<'a> {
    scene: &'a Scene,
    inputs: &'a ListInputs,
    index: Option<knotwork_render::SceneIndexBuilder<'a>>,
    main: Option<DisplayListBuilder<'a>>,
    error: Option<knotwork_render::Error>,
    shown: ViewChoice,
    fallback: bool,
    skeleton: Part<'a>,
    overlay: Part<'a>,
    main_done: bool,
    /// Progress of the main list.
    progress: (usize, usize),
    overlay_reuse: Option<OverlayReuse>,
    /// Listing work, including index preparation, across all lists.
    pub steps: usize,
    /// Longest individual listing step, including secondary-list finish.
    pub longest_step_ms: f64,
}

/// A conservative, exact key for the editor's secondary lists.
/// Keep its input Scene alive only during the next list job; the trash still
/// owns disposal. No hash or revision is used as evidence of equal geometry.
#[derive(Clone, Debug)]
struct OverlayReuse {
    scene: Rc<Scene>,
    style: Style,
    list: Rc<ListRuns>,
    skeleton: Option<ListRuns>,
}

impl OverlayReuse {
    fn matches(&self, scene: &Scene, style: &Style) -> bool {
        let old = &*self.scene;
        // Per-braid colours depend on Crossings (absent in a checkpoint).
        // Extras also render in Construction: restrict reuse to ordinary
        // Screen geometry, checking the excluded roles during index building.
        self.style == *style
            && !matches!(style.colouring, Colouring::PerBraid)
            && old.bounds == scene.bounds
            && old.frame == scene.frame
            && old.purpose == scene.purpose
            && old.summary == scene.summary
            && old.width_mm == scene.width_mm
            && old.gap_mm == scene.gap_mm
            && old.outline_mm == scene.outline_mm
            && old.strands == scene.strands
            && old.construction == scene.construction
    }
}

/// A secondary list of a [`ListJob`].
enum Part<'a> {
    /// Not started.
    Todo,
    /// Being built.
    Building(Box<DisplayListBuilder<'a>>),
    /// Built (`None`: not applicable).
    Done(Option<Rc<ListRuns>>),
}

impl<'a> Part<'a> {
    /// Steps the list (starting it with `start`); true when done.
    fn step(&mut self, budget: usize, start: impl FnOnce() -> Option<DisplayListBuilder<'a>>) -> bool {
        *self = match std::mem::replace(self, Part::Todo) {
            Part::Todo => match start() {
                Some(b) => Part::Building(Box::new(b)),
                None => Part::Done(None),
            },
            Part::Building(mut b) => {
                if b.step(budget).is_finished() {
                    Part::Done((*b).finish().ok().map(ListRuns::new).map(Rc::new))
                } else {
                    Part::Building(b)
                }
            }
            done => done,
        };
        matches!(self, Part::Done(_))
    }

    fn list(&self) -> Option<&Rc<ListRuns>> {
        match self {
            Part::Done(l) => l.as_ref(),
            _ => None,
        }
    }

    fn take(self) -> Option<Rc<ListRuns>> {
        match self {
            Part::Done(l) => l,
            _ => None,
        }
    }
}

/// The Grid frame of a Scene in the coordinates of a list with `offset`.
fn grid_frame(scene: &Scene, offset: knotwork_geom::kurbo::Vec2) -> Option<GridFrame> {
    scene.construction.as_ref().map(|c| {
        let k = c.cell_mm / 2.0;
        let origin_scene = c.pivots.first().map_or_else(
            || c.secondary_dots.first().map_or(P2::new(0.0, 0.0), |p| P2::new(p.x - k, p.y - k)),
            |p| P2::new(p.at.x - f64::from(p.x) * k, p.at.y - f64::from(p.y) * k),
        );
        let origin = P2::new(origin_scene.x + offset.x, origin_scene.y + offset.y);
        GridFrame { origin, cell_mm: c.cell_mm, cols: 0, rows: 0 }
    })
}

/// The overlay list with its shift into the coordinates of a list with `offset`.
fn with_shift(overlay: Rc<ListRuns>, offset: knotwork_geom::kurbo::Vec2) -> (Rc<ListRuns>, P2) {
    let shift = P2::new(offset.x - overlay.list.header().offset.x, offset.y - overlay.list.header().offset.y);
    (overlay, shift)
}

impl<'a> ListJob<'a> {
    /// Starts a job without indexing the Scene. `step` prepares the shared
    /// index and validates the View (falling back to Finished if necessary).
    pub fn new(scene: &'a Scene, inputs: &'a ListInputs) -> Result<ListJob<'a>, knotwork_render::Error> {
        if scene.items.is_empty() {
            return Err(knotwork_render::Error::EmptyScene);
        }
        Ok(ListJob {
            scene,
            inputs,
            index: Some(knotwork_render::SceneIndexBuilder::new(scene)),
            main: None,
            error: None,
            shown: inputs.view,
            fallback: false,
            skeleton: Part::Todo,
            overlay: Part::Todo,
            main_done: false,
            progress: (0, 1),
            overlay_reuse: None,
            steps: 0,
            longest_step_ms: 0.0,
        })
    }

    fn prepare(&mut self, index: knotwork_render::SceneIndex<'a>) -> Result<(), knotwork_render::Error> {
        let inputs = self.inputs;
        if let Some(reuse) = self.overlay_reuse.take()
            && !index.has_extras()
            && reuse.matches(self.scene, &inputs.style)
        {
            // In plain Painted Grids the unbroken hover list depends only on
            // the centrelines, their paint and the shared metadata above.
            // Compare the actual paths, not fingerprints. The Finished list
            // still has to build every crossing and hit target.
            if let Some(skeleton) = reuse.skeleton
                && self.scene.detail == knotwork_geom::ScreenDetail::Painted
                && self.scene.items.iter().filter(|i| i.role == Role::Centreline).eq(&reuse.scene.items)
            {
                self.skeleton = Part::Done(Some(Rc::new(skeleton)));
            }
            self.overlay = Part::Done(Some(reuse.list));
        }
        let (style, opts) = (&inputs.style, &inputs.opts);
        let (main, shown, fallback) = match DisplayListBuilder::with_index(index.clone(), &inputs.views[0], style, opts)
        {
            Ok(b) => (b, inputs.view, false),
            Err(knotwork_render::Error::EmptyScene) => return Err(knotwork_render::Error::EmptyScene),
            Err(_) if inputs.view.kind != ViewKind::Finished => (
                DisplayListBuilder::with_index(index, &inputs.views[1], style, opts)?,
                inputs.view.with_kind(ViewKind::Finished),
                true,
            ),
            Err(e) => return Err(e),
        };
        let main = if let Some(reuse) = &inputs.reuse { main.with_reuse(reuse.clone()) } else { main };
        self.main = Some(main.for_editor());
        self.shown = shown;
        self.fallback = fallback;
        Ok(())
    }

    /// Does about `budget` items' worth of work; true when every list is built.
    pub fn step(&mut self, budget: usize) -> bool {
        let started = Instant::now();
        let done = self.step_inner(budget);
        self.steps += 1;
        self.longest_step_ms = self.longest_step_ms.max(started.elapsed().as_secs_f64() * 1e3);
        done
    }

    fn step_inner(&mut self, budget: usize) -> bool {
        if let Some(index) = self.index.as_mut() {
            if !index.step(budget) {
                return false;
            }
            let index = self.index.take().unwrap().finish();
            if let Err(e) = self.prepare(index) {
                self.error = Some(e);
                self.main_done = true;
            }
            return self.main_done;
        }
        let Some(main) = self.main.as_mut() else { return true };
        let (scene, inputs) = (self.scene, self.inputs);
        let (style, opts, views) = (&inputs.style, &inputs.opts, &inputs.views);
        let index = main.index();
        if !self.skeleton.step(budget, || DisplayListBuilder::with_index(index.clone(), &views[2], style, opts).ok()) {
            return false;
        }
        let overlay = || {
            scene.construction.as_ref().and_then(|_| DisplayListBuilder::with_index(index, &views[3], style, opts).ok())
        };
        if !self.overlay.step(budget, overlay) {
            return false;
        }
        if !self.main_done {
            let p = main.step(budget);
            self.progress = (p.done, p.total);
            self.main_done = p.is_finished();
        }
        self.main_done
    }

    /// Steps until done or until `budget_ms` has elapsed; with `early`, also
    /// stops once [`Self::early_lists`] can be built. Returns true when done.
    pub fn run_for(&mut self, budget_ms: f64, early: bool) -> bool {
        let t = Instant::now();
        loop {
            if self.step(LIST_BUDGET) {
                return true;
            }
            if (early && self.early_ready()) || t.elapsed().as_secs_f64() * 1e3 >= budget_ms {
                return false;
            }
        }
    }

    /// The stage for the status bar (the main list's progress).
    pub fn stage(&self) -> Stage {
        Stage::Listing { done: self.progress.0, total: self.progress.1 }
    }

    /// True once the Skeleton and overlay lists are built and the main list is not.
    pub fn early_ready(&self) -> bool {
        matches!((&self.skeleton, &self.overlay), (Part::Done(_), Part::Done(_))) && !self.main_done
    }

    /// The Skeleton-first lists ([`Lists::complete`] false) once
    /// [`Self::early_ready`], when they can stand in for the lists being
    /// built: the same View as `prev` (whose draw mode and warnings they
    /// carry) and not the Construction sheet (whose list is wider than the
    /// Skeleton's, by its dots).
    pub fn early_lists(&self, prev: &Lists) -> Option<Lists> {
        if !self.early_ready() || self.shown != prev.shown || self.shown.kind == ViewKind::Construction {
            return None;
        }
        let sk = self.skeleton.list()?;
        let mut main = sk.list.to_display_list();
        main.mode = prev.main.list.header().mode;
        main.warnings = prev.main.list.header().warnings.clone();
        Some(Lists {
            frame: grid_frame(self.scene, sk.list.header().offset),
            overlay: self.overlay.list().cloned().map(|o| with_shift(o, sk.list.header().offset)),
            main: ListRuns::new(main),
            skeleton: Some((**sk).clone()),
            shown: self.shown,
            fallback: self.fallback,
            complete: false,
        })
    }

    /// The lists (drains any remaining work).
    pub fn finish(mut self) -> Result<Lists, knotwork_render::Error> {
        while !self.step(usize::MAX) {}
        if let Some(e) = self.error {
            return Err(e);
        }
        let main = self.main.unwrap().finish_editor()?;
        Ok(Lists {
            frame: grid_frame(self.scene, main.header().offset),
            skeleton: self.skeleton.take().map(Rc::unwrap_or_clone),
            overlay: self.overlay.take().map(|o| with_shift(o, main.header().offset)),
            main: ListRuns::new(main),
            shown: self.shown,
            fallback: self.fallback,
            complete: true,
        })
    }
}

/// Superseded Scenes and lists, freed a slice at a time: freeing a 200×200
/// Scene or DisplayList at once takes tens of milliseconds.
#[derive(Default)]
pub struct Trash {
    bins: Vec<Garbage>,
    diagnostics: TrashDiagnostics,
}

/// Disposal measurements, separate from derivation/full-detail completion.
/// Cumulative since construction or [`Trash::reset_diagnostics`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrashDiagnostics {
    /// Host task turns (`collect_for` calls).
    pub turns: usize,
    /// Bounded work batches (`collect` calls).
    pub batches: usize,
    /// Total disposal work time, excluding host waits.
    pub work_ms: f64,
    /// Longest work batch.
    pub max_batch_ms: f64,
    /// Longest host disposal turn.
    pub max_turn_ms: f64,
    /// Turns which stopped waiting for shared owners.
    pub waiting_turns: usize,
    /// Duplicate shared owners removed from Trash.
    pub duplicates: usize,
    /// Shared values handed back to an external owner after the retry limit.
    pub released_shared: usize,
}

impl TrashDiagnostics {
    /// Machine-readable diagnostic for a separate status/probe attribute.
    pub fn json(&self) -> String {
        serde_json::json!({"turns": self.turns, "batches": self.batches, "work_ms": self.work_ms,
            "max_batch_ms": self.max_batch_ms, "max_turn_ms": self.max_turn_ms,
            "waiting_turns": self.waiting_turns, "duplicates": self.duplicates,
            "released_shared": self.released_shared})
        .to_string()
    }
}

enum Garbage {
    /// A Scene, while something else may still hold it (with retries left).
    Scene(Rc<Scene>, u32),
    /// Lists, while the canvas may still hold them (with retries left).
    Lists(Rc<Lists>, u32),
    List(Rc<ListRuns>),
    SceneDisposal(Box<knotwork_geom::SceneDisposal>),
    ListDisposal(Box<DisplayList>),
    EditorDisposal(Box<knotwork_render::EditorListDisposal>),
}

/// How many times shared garbage is retried before the last holder is left
/// to free it.
const TRASH_RETRIES: u32 = 120;

/// Time slice of the task that frees superseded Scenes and lists.
pub const TRASH_SLICE_MS: f64 = 4.0;
/// Recheck elapsed time after at most this many disposal work units.
/// A DisplayItem costs four units because it owns several allocations.
pub const TRASH_BATCH: usize = 1000;

impl core::fmt::Debug for Trash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Trash({} bins)", self.bins.len())
    }
}

impl Trash {
    /// Current measurements; reading does not collect or notify the UI.
    pub fn diagnostics(&self) -> TrashDiagnostics {
        self.diagnostics
    }

    /// Starts a new measurement window without affecting queued disposal.
    pub fn reset_diagnostics(&mut self) {
        self.diagnostics = TrashDiagnostics::default();
    }
    /// True when nothing is left to free.
    pub fn is_empty(&self) -> bool {
        self.bins.is_empty()
    }

    fn scene(&mut self, s: Rc<Scene>) {
        self.bins.push(Garbage::Scene(s, TRASH_RETRIES));
    }

    fn lists(&mut self, l: Rc<Lists>) {
        self.bins.push(Garbage::Lists(l, TRASH_RETRIES));
    }

    /// Frees about `budget` items. Returns true when empty, false when work
    /// is left (or shared garbage has to wait for its other holder).
    pub fn collect(&mut self, budget: usize) -> bool {
        let started = Instant::now();
        let done = self.collect_inner(budget);
        let ms = started.elapsed().as_secs_f64() * 1e3;
        self.diagnostics.batches += 1;
        self.diagnostics.work_ms += ms;
        self.diagnostics.max_batch_ms = self.diagnostics.max_batch_ms.max(ms);
        done
    }

    fn collect_inner(&mut self, budget: usize) -> bool {
        let mut left = budget.max(1);
        // Shared garbage waits at the front for its other holder.
        let mut waiting = Vec::new();
        while left > 0 {
            let Some(bin) = self.bins.pop() else { break };
            // All shared kinds may be enqueued more than once (checkpoint,
            // accepted Scene, clones of Derived). Trash must never wait on
            // another reference it owns itself.
            let duplicate = self.bins.iter().chain(&waiting).any(|other| match (&bin, other) {
                (Garbage::Scene(a, _), Garbage::Scene(b, _)) => Rc::ptr_eq(a, b),
                (Garbage::Lists(a, _), Garbage::Lists(b, _)) => Rc::ptr_eq(a, b),
                (Garbage::List(a), Garbage::List(b)) => Rc::ptr_eq(a, b),
                _ => false,
            });
            if duplicate {
                self.diagnostics.duplicates += 1;
                left -= 1;
                continue;
            }
            match bin {
                Garbage::EditorDisposal(mut list) => {
                    if !list.step() {
                        self.bins.push(Garbage::EditorDisposal(list));
                        left = left.saturating_sub(256);
                    } else {
                        self.bins.push(Garbage::ListDisposal(Box::new(list.into_header())));
                        left = left.saturating_sub(1);
                    }
                }
                Garbage::SceneDisposal(mut disposal) => {
                    // The API owns all Scene fields, including per-Strand
                    // Width tracks, Terminations and allocated warnings.
                    if !disposal.step(left) {
                        self.bins.push(Garbage::SceneDisposal(disposal));
                    }
                    left = 0;
                }
                Garbage::ListDisposal(mut list) => {
                    for _ in 0..(left / 4).max(1) {
                        if list.items.pop().is_some()
                            || list.hits.pop().is_some()
                            || list.groups.pop().is_some()
                            || list.strands.pop().is_some()
                            || list.warnings.pop().is_some()
                            || list.defs.pop().is_some()
                            || list.layers.pop().is_some()
                        {
                            left = left.saturating_sub(4);
                        } else {
                            break;
                        }
                    }
                    if !list.items.is_empty()
                        || !list.hits.is_empty()
                        || !list.groups.is_empty()
                        || !list.strands.is_empty()
                        || !list.warnings.is_empty()
                        || !list.defs.is_empty()
                        || !list.layers.is_empty()
                    {
                        self.bins.push(Garbage::ListDisposal(list));
                    }
                }
                Garbage::Scene(rc, tries) => match Rc::try_unwrap(rc) {
                    Ok(s) => self.bins.push(Garbage::SceneDisposal(Box::new(knotwork_geom::SceneDisposal::new(s)))),
                    Err(rc) if tries > 0 => waiting.push(Garbage::Scene(rc, tries - 1)),
                    Err(_) => self.diagnostics.released_shared += 1,
                },
                Garbage::Lists(rc, tries) => match Rc::try_unwrap(rc) {
                    Ok(l) => {
                        self.bins.push(Garbage::EditorDisposal(Box::new(l.main.list.into_disposal())));
                        if let Some(skeleton) = l.skeleton {
                            self.bins.push(Garbage::EditorDisposal(Box::new(skeleton.list.into_disposal())));
                        }
                        if let Some(lr) = l.overlay.map(|o| o.0) {
                            self.bins.push(Garbage::List(lr));
                        }
                    }
                    Err(rc) if tries > 0 => waiting.push(Garbage::Lists(rc, tries - 1)),
                    Err(_) => self.diagnostics.released_shared += 1,
                },
                Garbage::List(rc) => {
                    if let Ok(lr) = Rc::try_unwrap(rc) {
                        self.bins.push(Garbage::EditorDisposal(Box::new(lr.list.into_disposal())));
                    }
                    // This is an immutable overlay shared by checkpoint/final
                    // Lists. Its other enclosing Lists owns retirement; do not
                    // keep the current overlay alive in a retry task as well.
                }
            }
        }
        let empty = self.bins.is_empty() && waiting.is_empty();
        self.bins.splice(0..0, waiting);
        empty
    }

    /// Frees garbage for about `budget_ms`. Returns true when empty.
    pub fn collect_for(&mut self, budget_ms: f64) -> bool {
        let t = Instant::now();
        let done = loop {
            if self.collect(TRASH_BATCH) {
                break true;
            }
            if self.bins.iter().all(|b| matches!(b, Garbage::Scene(..) | Garbage::Lists(..) | Garbage::List(..))) {
                self.diagnostics.waiting_turns += 1;
                break false;
            }
            if t.elapsed().as_secs_f64() * 1e3 >= budget_ms {
                break false;
            }
        };
        self.diagnostics.turns += 1;
        self.diagnostics.max_turn_ms = self.diagnostics.max_turn_ms.max(t.elapsed().as_secs_f64() * 1e3);
        done
    }
}

/// What a Scene was laid out from: revisions, forced True and explicit detail.
pub type SceneKey = (u64, u64, bool, knotwork_geom::ScreenDetail);

/// The key of the Scene that `doc` needs for `view`.
pub fn scene_key(doc: &DocState, view: ViewChoice) -> SceneKey {
    let style = super::scene_prep::style(&doc.document.style, &doc.document.design);
    let detail = if !view.kind.forces_true()
        && knotwork_geom::ScreenDetail::supports_painted(&doc.document.design, &style, &LayoutOptions::default())
    {
        knotwork_geom::ScreenDetail::Painted
    } else {
        knotwork_geom::ScreenDetail::Full
    };
    (doc.design_rev, doc.style_rev, view.kind.forces_true(), detail)
}

/// Derived values.
#[derive(Clone, Debug, Default)]
pub struct Derived {
    /// Outer Ribbon extent before the editor expands the board to fit the Grid.
    pub artwork_mm: Option<(f64, f64)>,
    /// Bounded exact geometric preparation shared across complete list jobs.
    /// It contains no Scene/Lists references or generation-dependent metadata.
    pub render_reuse: knotwork_render::RenderReuse,
    /// Reach calculations from the last accepted complete Scene, never a preview.
    pub layout_reuse: Option<Arc<knotwork_geom::LayoutReuse>>,
    /// Reach work avoided by that derivation.
    pub layout_reuse_stats: knotwork_geom::LayoutReuseStats,
    /// False while the Scene is a centreline checkpoint rather than final geometry.
    pub scene_complete: bool,
    /// The Knot.
    pub knot: Option<Rc<Knot>>,
    /// `design_rev` it was built from.
    pub knot_for: u64,
    /// The Scene.
    pub scene: Option<Rc<Scene>>,
    /// What it was built from: `(design_rev, style_rev, forced True, detail)` — the
    /// third is [`ViewKind::forces_true`] of the View it was laid out for
    /// ([`DeriveJob::scene_mode`]); a View change across mode or detail re-lays
    /// out, within them only re-lists.
    pub scene_for: SceneKey,
    /// Installed glyph revision captured by the Scene job; part of its identity.
    pub glyph_for: u64,
    /// Glyph revision of the last attempt, including failures retaining an old Scene.
    pub attempted_glyph: u64,
    /// The lists.
    pub lists: Option<Rc<Lists>>,
    /// `(design_rev, style_rev, view)` they were built from.
    pub lists_for: (u64, u64, ViewChoice),
    /// Stable colour slots for `knot`.
    pub slots: ColourSlots,
    /// Stable history identity of the assignment (independent of revisions).
    pub colour_position: Option<super::history::ColourPosition>,
    /// Document boundary: never match colours against an adopted Document.
    pub colour_family: Option<super::history::ColourPosition>,
    /// Only the last published Knot may seed forward identity matching. A job
    /// cancelled between accepting its Scene and publishing lists is not seen.
    published_colours: Option<(Rc<Knot>, ColourSlots, super::history::ColourPosition)>,
    /// Scheduler stage.
    pub stage: Stage,
    /// Last error (the previous lists stay visible).
    pub error: Option<String>,
    /// The Scene is empty (e.g. everything masked).
    pub empty: bool,
    /// Stage timings of the last run.
    pub timings: Timings,
    /// Bumped whenever anything here changes (cheap equality for memos).
    pub generation: u64,
    /// `(design_rev, style_rev, view)` of the last attempt, successful or not.
    pub attempted: (u64, u64, ViewChoice),
    /// Superseded Scenes and lists still to be freed (shared, so a task can
    /// free them without writing `Derived`).
    pub trash: Rc<RefCell<Trash>>,
}

impl PartialEq for Derived {
    fn eq(&self, other: &Self) -> bool {
        self.generation == other.generation
    }
}

impl Derived {
    /// Retire the displayed geometry at a Document boundary. Unlike an edit,
    /// adoption resets the viewport, so retaining the previous lists would draw
    /// an unrelated Scene at the new scale before the first checkpoint. Keep
    /// the exact reuse caches and the shared disposal queue; never drop a whole
    /// large Derived in the input task.
    pub fn retire_display(&mut self) {
        self.discard_scene();
        self.discard_lists();
        self.scene_complete = false;
        self.artwork_mm = None;
        self.published_colours = None;
        self.empty = false;
        self.error = None;
        self.stage = Stage::Weaving { done: 0, total: 1 };
        self.generation += 1;
    }

    /// True when everything matches the Document and View.
    pub fn is_current(&self, doc: &DocState, view: ViewChoice) -> bool {
        self.attempted == (doc.design_rev, doc.style_rev, view)
            && self.stage == Stage::Idle
            && self.attempted_glyph == super::packs::glyph_revision()
    }

    /// Rebuilds only the lists (a View change within the Scene's geometry
    /// mode, see [`scene_key`]; synchronous). What it supersedes goes to the
    /// [`Trash`], freed later.
    pub fn relist(&mut self, doc: &DocState, view: ViewChoice) {
        let Some((scene, style)) = self.list_inputs(doc) else { return };
        self.timings.slow = SlowDiagnostics::default();
        self.timings.steps[3] = 0;
        self.timings.longest_step[3] = 0.0;
        let t = Instant::now();
        let inputs = ListInputs::new(style, view).with_reuse(self.render_reuse.clone());
        let lists = ListJob::new(&scene, &inputs).and_then(|mut job| {
            while !job.step(LIST_BUDGET) {}
            self.timings.steps[3] = job.steps + 1;
            self.timings.longest_step[3] = job.longest_step_ms;
            let finish = Instant::now();
            let lists = job.finish();
            self.timings.longest_step[3] = self.timings.longest_step[3].max(finish.elapsed().as_secs_f64() * 1e3);
            lists
        });
        self.set_lists(lists, doc, view, t.elapsed().as_secs_f64() * 1e3);
    }

    /// Moves the current Scene to the trash.
    fn discard_scene(&mut self) {
        if let Some(s) = self.scene.take() {
            self.trash.borrow_mut().scene(s);
        }
    }

    /// Moves the current lists to the trash.
    fn discard_lists(&mut self) {
        if let Some(l) = self.lists.take() {
            self.trash.borrow_mut().lists(l);
        }
    }

    /// The Scene and render Style the lists are built from, when there is a Scene.
    pub fn list_inputs(&self, doc: &DocState) -> Option<(Rc<Scene>, Style)> {
        if !self.scene_complete {
            return None;
        }
        let (scene, knot) = (self.scene.clone()?, self.knot.as_ref()?);
        let style = super::scene_prep::style(&doc.document.style, &doc.document.design);
        Some((scene, render_style(&style, knot, &self.slots)))
    }

    /// Takes the lists of the current Scene (built by [`build_lists`] or a
    /// [`ListJob`] in `ms` of work) and returns to [`Stage::Idle`].
    pub fn set_lists(
        &mut self,
        lists: Result<Lists, knotwork_render::Error>,
        doc: &DocState,
        view: ViewChoice,
        ms: f64,
    ) {
        match lists {
            Ok(mut l) => {
                if let (Some(f), Some(g)) = (l.frame.as_mut(), doc.grid()) {
                    f.cols = g.cols;
                    f.rows = g.cell_rows();
                }
                self.discard_lists();
                self.lists = Some(Rc::new(l));
                self.empty = false;
                self.error = None;
                if let (Some(knot), Some(position), Some(family)) =
                    (&self.knot, &self.colour_position, &self.colour_family)
                {
                    position.record(knot, &self.slots);
                    self.published_colours = Some((knot.clone(), self.slots.clone(), family.clone()));
                }
            }
            Err(knotwork_render::Error::EmptyScene) => {
                self.discard_lists();
                self.empty = true;
                self.published_colours = None;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        self.stage = Stage::Idle;
        self.lists_for = (self.scene_for.0, self.scene_for.1, view);
        self.attempted = self.lists_for;
        self.timings.list = ms;
        self.generation += 1;
    }

    /// Runs the whole chain to completion (fast path, tests, examples). What
    /// it supersedes goes to the [`Trash`], freed later (outside the event that
    /// asked for the derivation).
    pub fn derive_sync(&mut self, doc: &DocState, view: ViewChoice) {
        let mut job = DeriveJob::new(doc, self, view);
        while !job.is_done() {
            job.step(usize::MAX);
        }
        self.accept(job, doc, view);
    }

    /// Takes a finished job: matches Strand identities, assigns colour slots,
    /// builds the lists.
    pub fn accept(&mut self, job: DeriveJob, doc: &DocState, view: ViewChoice) {
        if self.accept_scene(job, doc, view) {
            self.relist(doc, view);
        }
    }

    /// The first half of [`Self::accept`]: takes the Knot and Scene of a
    /// finished job, matches Strand identities and assigns colour slots.
    /// Returns true when the lists still have to be built for the new Scene
    /// (the stage is then [`Stage::Listing`] until [`Self::set_lists`]).
    pub fn accept_scene(&mut self, job: DeriveJob, doc: &DocState, view: ViewChoice) -> bool {
        if !job.is_done() || !job.matches_document(doc, scene_key(doc, view)) {
            return false;
        }
        self.attempted_glyph = job.glyph_revision;
        self.artwork_mm = job.artwork_mm;
        self.timings.scaffold = job.timings.scaffold;
        self.timings.weave = job.timings.weave;
        self.timings.layout = job.timings.layout;
        self.timings.layout_prepare = job.timings.layout_prepare;
        self.timings.longest_step = job.timings.longest_step;
        self.timings.steps = job.timings.steps;
        self.timings.slow = SlowDiagnostics::default();
        self.stage = Stage::Idle;
        self.attempted = (job.design_rev, job.style_rev, view);
        self.generation += 1;
        match job.phase {
            Phase::Done { knot, scene } => {
                self.layout_reuse = if scene.is_some() { job.reuse } else { None };
                self.layout_reuse_stats = job.reuse_stats;
                self.scene_complete = true;
                self.glyph_for = job.glyph_revision;
                self.error = None;
                if self.knot_for != job.design_rev
                    || self.knot.is_none()
                    || self.colour_position.as_ref() != Some(&doc.colours.position)
                {
                    self.slots = ColourSlots::for_document(self, doc, &knot);
                }
                self.colour_position = Some(doc.colours.position.clone());
                self.colour_family = Some(doc.colours.family.clone());
                self.knot = Some(knot);
                self.knot_for = job.design_rev;
                self.scene_for = (job.design_rev, job.style_rev, job.forced_true, job.detail);
                match scene {
                    Some(s) => {
                        self.discard_scene();
                        self.scene = Some(s);
                        self.stage = Stage::Listing { done: 0, total: 1 };
                        true
                    }
                    None => {
                        self.discard_scene();
                        self.discard_lists();
                        self.empty = true;
                        doc.colours.position.record(self.knot.as_deref().unwrap(), &self.slots);
                        self.published_colours = None;
                        self.lists_for = (job.design_rev, job.style_rev, view);
                        false
                    }
                }
            }
            Phase::Failed(msg) => {
                self.error = Some(msg);
                false
            }
            Phase::Empty => {
                self.layout_reuse = None;
                self.layout_reuse_stats = Default::default();
                self.scene_complete = true;
                self.glyph_for = job.glyph_revision;
                self.knot = None;
                self.knot_for = job.design_rev;
                self.slots = ColourSlots::default();
                self.published_colours = None;
                self.colour_position = Some(doc.colours.position.clone());
                self.colour_family = Some(doc.colours.family.clone());
                self.scene_for = (job.design_rev, job.style_rev, job.forced_true, job.detail);
                self.discard_scene();
                self.discard_lists();
                self.empty = true;
                self.error = None;
                self.lists_for = (job.design_rev, job.style_rev, view);
                false
            }
            _ => false,
        }
    }

    /// An empty scene or a successfully derived Knot with no Strands has
    /// no weave to assess. A pending first derivation is not an empty weave.
    pub fn no_weave(&self) -> bool {
        self.empty || self.knot.as_ref().is_some_and(|k| k.strands().is_empty())
    }

    /// Strand count of the current Knot.
    pub fn strand_count(&self) -> usize {
        self.knot.as_ref().map_or(0, |k| k.strands().len())
    }
}

/// Where a [`DeriveJob`] is.
pub enum Phase {
    /// Nothing done yet.
    Start,
    /// The Knot is ready; expensive layout preparation runs in the next slice.
    PrepareLayout(Rc<Knot>),
    /// Tracing.
    Weave(Box<KnotBuilder>),
    /// Building geometry.
    Layout {
        /// The Knot.
        knot: Rc<Knot>,
        /// The builder.
        builder: Box<LayoutBuilder>,
    },
    /// Finished. `scene` is `None` for an empty Knot.
    Done {
        /// The Knot.
        knot: Rc<Knot>,
        /// The Scene.
        scene: Option<Rc<Scene>>,
    },
    /// Failed.
    Failed(String),
    /// Nothing to weave: a Free graph without vertices (a new Free-graph
    /// Document). Not an error: the canvas is empty and ready for a vertex.
    Empty,
}

/// One run of the chain, steppable. Built from a snapshot of the Document so a
/// newer revision can supersede it at any yield.
pub struct DeriveJob {
    artwork_mm: Option<(f64, f64)>,
    colour_position: super::history::ColourPosition,
    colour_family: super::history::ColourPosition,
    reuse: Option<Arc<knotwork_geom::LayoutReuse>>,
    reuse_stats: knotwork_geom::LayoutReuseStats,
    skeleton_checkpoint: bool,
    /// Installed glyph revision captured when this job starts.
    pub glyph_revision: u64,
    glyphs: Option<Arc<knotwork_geom::GlyphLibrary>>,
    /// The Design revision it derives.
    pub design_rev: u64,
    /// The Style revision it derives.
    pub style_rev: u64,
    /// The View forces True geometry ([`Self::scene_mode`]); part of the
    /// Scene's key ([`SceneKey`]).
    pub forced_true: bool,
    /// Explicit complete representation requested by this editor job.
    pub detail: knotwork_geom::ScreenDetail,
    design: Design,
    style: Style,
    /// Current phase.
    pub phase: Phase,
    /// Timings so far.
    pub timings: Timings,
    /// Stage after the last step.
    pub last: Stage,
}

impl DeriveJob {
    /// Shared acceptance guard for provisional and complete publications.
    /// The immutable Document's Scene key is prepared once by the slow runner.
    fn matches_document(&self, doc: &DocState, key: SceneKey) -> bool {
        self.colour_position == doc.colours.position
            && self.colour_family == doc.colours.family
            && self.glyph_revision == super::packs::glyph_revision()
            && (self.design_rev, self.style_rev, self.forced_true, self.detail) == key
    }

    /// A job for `doc` laid out for `view`, reusing `prev`'s Knot when only
    /// the Style or the View's geometry mode changed.
    pub fn new(doc: &DocState, prev: &Derived, view: ViewChoice) -> DeriveJob {
        let forced_true = view.kind.forces_true();
        let phase = match &prev.knot {
            Some(k) if prev.knot_for == doc.design_rev && k.strands().is_empty() => {
                Phase::Done { knot: k.clone(), scene: None }
            }
            Some(k) if prev.knot_for == doc.design_rev => Phase::PrepareLayout(k.clone()),
            _ => Phase::Start,
        };
        DeriveJob {
            artwork_mm: None,
            colour_position: doc.colours.position.clone(),
            colour_family: doc.colours.family.clone(),
            reuse: prev.layout_reuse.clone(),
            reuse_stats: Default::default(),
            skeleton_checkpoint: false,
            glyph_revision: super::packs::glyph_revision(),
            glyphs: super::packs::glyphs(),
            design_rev: doc.design_rev,
            style_rev: doc.style_rev,
            forced_true,
            detail: scene_key(doc, view).3,
            design: doc.document.design.clone(),
            style: doc.document.style.clone(),
            phase,
            timings: Timings::default(),
            last: Stage::Weaving { done: 0, total: 1 },
        }
    }

    /// The geometry mode the Scene is laid out in: True when the View forces
    /// it (a Painted Scene drawn in True mode would stroke its
    /// centreline pieces instead of trimming ribbons), else `mode_for`'s.
    pub fn scene_mode(forced_true: bool) -> Option<GeometryMode> {
        forced_true.then_some(GeometryMode::True)
    }

    fn layout_builder(&self, knot: &Knot) -> Result<LayoutBuilder, String> {
        let (design, style) = (&self.design, &self.style);
        let opts = super::scene_prep::geometry_options(
            self.forced_true,
            LayoutOptions { detail: self.detail, glyphs: self.glyphs.clone(), ..LayoutOptions::default() },
        );
        let style = super::scene_prep::style(style, design);
        LayoutBuilder::new(knot, design, &style, Purpose::Screen, &opts)
            .map(|b| b.with_reuse(self.reuse.clone()))
            .map(|b| if self.skeleton_checkpoint { b.with_skeleton_checkpoint() } else { b })
            .map_err(|e| e.to_string())
    }

    /// The editor's Scene: [`pin_bounds`] applied (a Free graph's bounds
    /// include its [`super::free::artboard`], so its first vertices do not
    /// move the drawing's origin).
    fn editor_scene(&mut self, mut scene: Scene) -> Scene {
        // Region colouring and Region patterns draw the Regions.
        scene = super::scene_prep::finish(scene, &self.style);
        self.artwork_mm = Some((scene.bounds.width(), scene.bounds.height()));
        pin_bounds(&mut scene);
        if let Some(a) = super::free::artboard(&self.design) {
            scene.bounds = scene.bounds.union(knotwork_geom::kurbo::Rect::new(a.x0, a.y0, a.x1, a.y1));
        }
        scene
    }

    /// True when finished or failed.
    pub fn is_done(&self) -> bool {
        matches!(self.phase, Phase::Done { .. } | Phase::Failed(_) | Phase::Empty)
    }

    /// The stage for the status bar.
    pub fn stage(&self) -> Stage {
        self.last
    }

    /// Does one unit of work: builds the Scaffold, or `budget` half-passes of
    /// weaving, or `budget / 10` units of `LayoutBuilder::step` (at most
    /// [`LAYOUT_BUDGET`] from [`Self::run_for`]). Returns the stage.
    pub fn step(&mut self, budget: usize) -> Stage {
        let t = Instant::now();
        let preparing_layout = matches!(self.phase, Phase::PrepareLayout(_));
        let phase = std::mem::replace(&mut self.phase, Phase::Start);
        let (next, stage, slot): (Phase, Stage, u8) = match phase {
            Phase::Start => match self.design.scaffold() {
                Ok(sc) => {
                    (Phase::Weave(Box::new(KnotBuilder::new(Arc::new(sc)))), Stage::Weaving { done: 0, total: 1 }, 0)
                }
                Err(knotwork_core::Error::EmptySource) if super::free::is_free(&self.design) => {
                    (Phase::Empty, Stage::Listing { done: 0, total: 1 }, 0)
                }
                Err(e) => (Phase::Failed(e.to_string()), Stage::Idle, 0),
            },
            Phase::Weave(mut b) => {
                let p = b.step(budget);
                if p.is_finished() {
                    let knot = Rc::new(b.finish());
                    if knot.strands().is_empty() {
                        (Phase::Done { knot, scene: None }, Stage::Listing { done: 0, total: 1 }, 1)
                    } else {
                        (Phase::PrepareLayout(knot), Stage::LayingOut { done: 0, total: 1 }, 1)
                    }
                } else {
                    (Phase::Weave(b), Stage::Weaving { done: p.done, total: p.total }, 1)
                }
            }
            Phase::PrepareLayout(knot) => match self.layout_builder(&knot) {
                Ok(builder) => {
                    (Phase::Layout { knot, builder: Box::new(builder) }, Stage::LayingOut { done: 0, total: 1 }, 2)
                }
                Err(e) => (Phase::Failed(e), Stage::Idle, 2),
            },
            Phase::Layout { knot, mut builder } => {
                let p = builder.step(budget / 10);
                if p.is_finished() {
                    match builder.finish_with_reuse() {
                        Ok((scene, reuse, stats)) => {
                            self.reuse = reuse;
                            self.reuse_stats = stats;
                            (
                                Phase::Done { knot, scene: Some(Rc::new(self.editor_scene(scene))) },
                                Stage::Listing { done: 0, total: 1 },
                                2,
                            )
                        }
                        Err(e) => (Phase::Failed(e.to_string()), Stage::Idle, 2),
                    }
                } else {
                    (Phase::Layout { knot, builder }, Stage::LayingOut { done: p.done, total: p.total }, 2)
                }
            }
            done => (done, Stage::Listing { done: 0, total: 1 }, 3),
        };
        self.phase = next;
        self.last = stage;
        let ms = t.elapsed().as_secs_f64() * 1e3;
        if preparing_layout {
            self.timings.layout_prepare += ms;
        }
        if let Some(longest) = self.timings.longest_step.get_mut(usize::from(slot)) {
            *longest = longest.max(ms);
            self.timings.steps[usize::from(slot)] += 1;
        }
        match slot {
            0 => self.timings.scaffold += ms,
            1 => self.timings.weave += ms,
            2 => self.timings.layout += ms,
            _ => {}
        }
        stage
    }

    /// Steps until done or until `budget_ms` has elapsed. Returns true when done.
    pub fn run_for(&mut self, budget_ms: f64) -> bool {
        let t = Instant::now();
        while !self.is_done() {
            let constructor = matches!(self.phase, Phase::Start | Phase::PrepareLayout(_));
            self.step(10 * LAYOUT_BUDGET);
            if constructor
                || matches!(self.phase, Phase::PrepareLayout(_))
                || matches!(&self.phase, Phase::Layout { builder, .. } if builder.skeleton_ready())
                || t.elapsed().as_secs_f64() * 1e3 >= budget_ms
            {
                break;
            }
        }
        self.is_done()
    }
}

/// Shared access to the [`Derived`] value a slow-path run updates (a Dioxus
/// signal in the app, a `RefCell` or plain reference in tests and examples).
pub trait DerivedCell {
    /// Runs `f` on the value.
    fn update<R>(&mut self, f: impl FnOnce(&mut Derived) -> R) -> R;
    /// Reads without notifying subscribers. Signal adapters should use `peek`.
    /// The default preserves compatibility with existing host adapters.
    fn read<R>(&mut self, f: impl FnOnce(&Derived) -> R) -> R {
        self.update(|d| f(d))
    }
}

impl DerivedCell for &mut Derived {
    fn update<R>(&mut self, f: impl FnOnce(&mut Derived) -> R) -> R {
        f(self)
    }

    fn read<R>(&mut self, f: impl FnOnce(&Derived) -> R) -> R {
        f(self)
    }
}

impl DerivedCell for &std::cell::RefCell<Derived> {
    fn update<R>(&mut self, f: impl FnOnce(&mut Derived) -> R) -> R {
        f(&mut self.borrow_mut())
    }

    fn read<R>(&mut self, f: impl FnOnce(&Derived) -> R) -> R {
        f(&self.borrow())
    }
}

struct SlowTrace {
    started: Instant,
    stage: Cell<usize>,
    stats: Cell<SlowDiagnostics>,
    active: Cell<Option<(Instant, usize)>>,
}

impl SlowTrace {
    fn end_task(&self) {
        if let Some((start, i)) = self.active.take() {
            self.change(|s, _| {
                let ms = start.elapsed().as_secs_f64() * 1e3;
                s.stages[i].tasks += 1;
                s.stages[i].task_ms += ms;
                s.stages[i].max_task_ms = s.stages[i].max_task_ms.max(ms);
            });
        }
    }
    fn change(&self, f: impl FnOnce(&mut SlowDiagnostics, usize)) {
        let mut stats = self.stats.get();
        f(&mut stats, self.stage.get());
        stats.wall_ms = self.started.elapsed().as_secs_f64() * 1e3;
        self.stats.set(stats);
    }

    fn compute(&self, start: Instant) {
        self.change(|s, i| {
            let ms = start.elapsed().as_secs_f64() * 1e3;
            s.stages[i].slices += 1;
            s.stages[i].compute_ms += ms;
            s.stages[i].max_slice_ms = s.stages[i].max_slice_ms.max(ms);
        });
    }
}

struct TracedCell<'a, D> {
    cell: D,
    trace: &'a SlowTrace,
}

impl<D: DerivedCell> DerivedCell for TracedCell<'_, D> {
    fn update<R>(&mut self, f: impl FnOnce(&mut Derived) -> R) -> R {
        let start = Instant::now();
        self.trace.change(|s, i| s.stages[i].publications += 1);
        self.cell.update(|d| {
            let result = f(d);
            self.trace.change(|s, _| s.publication_ms += start.elapsed().as_secs_f64() * 1e3);
            d.timings.slow = self.trace.stats.get();
            result
        })
    }

    fn read<R>(&mut self, f: impl FnOnce(&Derived) -> R) -> R {
        self.cell.read(f)
    }
}

/// Stage transitions publish immediately; progress within a stage is sampled.
/// This never changes the compute budget or skips an input/cancellation yield.
struct ProgressPublication {
    stage: Stage,
    at: Instant,
}

impl ProgressPublication {
    fn due(&mut self, stage: Stage) -> bool {
        let transition = std::mem::discriminant(&self.stage) != std::mem::discriminant(&stage);
        if stage != self.stage && (transition || self.at.elapsed().as_secs_f64() * 1e3 >= PROGRESS_MS) {
            self.stage = stage;
            self.at = Instant::now();
            true
        } else {
            false
        }
    }
}

/// The slow path: runs `job` (or, with `None`, only the lists of the
/// current Scene) in slices of about [`SLICE_MS`] — weaving, layout and every
/// DisplayList through their `step` — awaiting `pause` between slices, which
/// yields to the event loop and resolves to false when a newer job supersedes
/// this one. Stage transitions publish immediately; progress within a stage
/// publishes at most once per [`PROGRESS_MS`], independently of input yields. The
/// result is identical to [`Derived::derive_sync`]. Returns false when
/// superseded.
///
/// With `early`, layout first publishes its centreline checkpoint as an
/// unbroken Skeleton, then continues the same builder to final geometry.
/// The checkpoint stays non-current and the stage stays busy. Sources without
/// a geometry checkpoint can still publish [`ListJob::early_lists`] after
/// full layout. `early` is called at most once, after visible lists exist.
pub async fn run_slow<D: DerivedCell, P: Future<Output = bool>>(
    derived: D,
    job: Option<DeriveJob>,
    doc: &DocState,
    view: ViewChoice,
    mut host_pause: impl FnMut() -> P,
    mut early: Option<impl FnMut()>,
) -> bool {
    let key = scene_key(doc, view);
    if job.as_ref().is_some_and(|job| !job.matches_document(doc, key)) {
        return false;
    }
    let trace = SlowTrace {
        started: Instant::now(),
        stage: Cell::new(if job.is_some() { 0 } else { 3 }),
        stats: Cell::default(),
        active: Cell::default(),
    };
    let mut derived = TracedCell { cell: derived, trace: &trace };
    let mut publication = ProgressPublication { stage: Stage::Idle, at: Instant::now() };
    let mut pause = || {
        trace.end_task();
        let future = host_pause();
        let trace = &trace;
        async move {
            let start = Instant::now();
            let result = future.await;
            trace.change(|s, i| {
                let ms = start.elapsed().as_secs_f64() * 1e3;
                s.stages[i].yields += 1;
                s.stages[i].wait_ms += ms;
                s.stages[i].max_wait_ms = s.stages[i].max_wait_ms.max(ms);
            });
            trace.active.set(Some((Instant::now(), trace.stage.get())));
            result
        }
    };
    let mut checkpoint_list_ms = 0.0;
    let mut list_steps = 0;
    let mut list_max = 0.0f64;
    let mut overlay_reuse = None;
    // Also yield before preparing a list-only job (Style maps and list constructors).
    if !pause().await || job.as_ref().is_some_and(|job| !job.matches_document(doc, key)) {
        return false;
    }
    derived.update(|d| {
        d.timings = Timings::default();
        d.stage =
            if job.is_some() { Stage::Weaving { done: 0, total: 1 } } else { Stage::Listing { done: 0, total: 1 } };
        publication.stage = d.stage;
    });
    if let Some(mut job) = job {
        job.skeleton_checkpoint = early.is_some() && view.kind != ViewKind::Construction;
        loop {
            trace.stage.set(match job.phase {
                Phase::Start => 0,
                Phase::Weave(_) => 1,
                _ => 2,
            });
            if !pause().await || !job.matches_document(doc, key) {
                return false;
            }
            let started = Instant::now();
            let done = job.run_for(SLICE_MS);
            trace.compute(started);
            if done {
                break;
            }
            let started = Instant::now();
            let checkpoint = match &mut job.phase {
                Phase::Layout { knot, builder } => builder.take_skeleton().map(|scene| (knot.clone(), scene)),
                _ => None,
            };
            job.timings.layout += started.elapsed().as_secs_f64() * 1e3;
            if let Some((knot, mut scene)) = checkpoint {
                job.timings.longest_step[2] = job.timings.longest_step[2].max(started.elapsed().as_secs_f64() * 1e3);
                job.timings.steps[2] += 1;
                trace.compute(started);
                trace.stage.set(3);
                if !pause().await || !job.matches_document(doc, key) {
                    return false;
                }
                // This is a View-only checkpoint. Do not apply Region booleans
                // or mark the full Scene key current until layout finishes.
                pin_bounds(&mut scene);
                if let Some(a) = super::free::artboard(&job.design) {
                    scene.bounds = scene.bounds.union(knotwork_geom::kurbo::Rect::new(a.x0, a.y0, a.x1, a.y1));
                }
                let slots = derived.read(|d| {
                    if d.knot_for == job.design_rev
                        && d.knot.is_some()
                        && d.colour_position.as_ref() == Some(&doc.colours.position)
                    {
                        d.slots.clone()
                    } else {
                        ColourSlots::for_document(d, doc, &knot)
                    }
                });
                let style = render_style(&super::scene_prep::style(&job.style, &job.design), &knot, &slots);
                let mut skeleton_view = ViewChoice::Skeleton;
                skeleton_view.opts.skeleton_break = false;
                let inputs = ListInputs::new(style, skeleton_view);
                let started = Instant::now();
                if let Ok(mut lists) = ListJob::new(&scene, &inputs) {
                    checkpoint_list_ms += started.elapsed().as_secs_f64() * 1e3;
                    // Main is already the unbroken Skeleton for this checkpoint.
                    lists.skeleton = Part::Done(None);
                    loop {
                        if !pause().await || !job.matches_document(doc, key) {
                            return false;
                        }
                        let started = Instant::now();
                        let done = lists.run_for(SLICE_MS, false);
                        checkpoint_list_ms += started.elapsed().as_secs_f64() * 1e3;
                        trace.compute(started);
                        if done {
                            break;
                        }
                    }
                    let started = Instant::now();
                    list_steps += lists.steps + 1;
                    list_max = list_max.max(lists.longest_step_ms);
                    let lists = lists.finish();
                    checkpoint_list_ms += started.elapsed().as_secs_f64() * 1e3;
                    list_max = list_max.max(started.elapsed().as_secs_f64() * 1e3);
                    trace.compute(started);
                    if !pause().await || !job.matches_document(doc, key) {
                        return false;
                    }
                    if let Ok(mut lists) = lists {
                        lists.shown = view;
                        lists.complete = false;
                        let scene = Rc::new(scene);
                        // Checkpoint Scenes contain centrelines only, so they
                        // cannot have fabrication extras in their overlay.
                        overlay_reuse = lists.overlay.as_ref().map(|(list, _)| OverlayReuse {
                            scene: scene.clone(),
                            style: inputs.style.clone(),
                            list: list.clone(),
                            skeleton: (scene.detail == knotwork_geom::ScreenDetail::Painted
                                && !lists.fallback
                                && inputs.views[0] == inputs.views[2])
                                .then(|| lists.main.clone()),
                        });
                        derived.update(|d| {
                            d.timings = job.timings;
                            d.timings.steps[3] = list_steps;
                            d.timings.longest_step[3] = list_max;
                            d.discard_scene();
                            d.scene = Some(scene);
                            d.scene_complete = false;
                            d.glyph_for = job.glyph_revision;
                            d.knot = Some(knot);
                            d.knot_for = job.design_rev;
                            d.slots = slots;
                            d.colour_position = Some(doc.colours.position.clone());
                            d.colour_family = Some(doc.colours.family.clone());
                            let attempted = d.attempted;
                            let lists_for = d.lists_for;
                            d.set_lists(Ok(lists), doc, view, checkpoint_list_ms);
                            d.attempted = attempted;
                            d.lists_for = lists_for;
                            // set_lists publishes a generation, but this is not
                            // a completed derivation or a reusable final Scene.
                            d.stage = job.stage();
                        });
                        publication.stage = job.stage();
                        publication.at = Instant::now();
                        if let Some(mut on_early) = early.take() {
                            on_early();
                        }
                    }
                }
            }
            let stage = job.stage();
            trace.stage.set(match stage {
                Stage::Weaving { .. } => 1,
                _ => 2,
            });
            if publication.due(stage) {
                derived.update(|d| {
                    d.stage = stage;
                    d.timings = job.timings;
                    d.timings.list = checkpoint_list_ms;
                    d.timings.steps[3] = list_steps;
                    d.timings.longest_step[3] = list_max;
                });
            }
        }
        if !pause().await || !job.matches_document(doc, key) {
            return false;
        }
        if !derived.update(|d| {
            let accepted = d.accept_scene(job, doc, view);
            publication.stage = d.stage;
            publication.at = Instant::now();
            accepted
        }) {
            return true;
        }
        if !pause().await {
            return false;
        }
    }
    trace.stage.set(3);
    let Some((scene, style)) = derived.read(|d| d.list_inputs(doc)) else {
        derived.update(|d| d.stage = Stage::Idle);
        return true;
    };
    let reuse = derived.read(|d| d.render_reuse.clone());
    let inputs = ListInputs::new(style, view).with_reuse(reuse);
    let mut ms = checkpoint_list_ms;
    let t = Instant::now();
    let lists = match ListJob::new(&scene, &inputs) {
        Err(e) => Err(e),
        Ok(mut lj) => {
            lj.overlay_reuse = overlay_reuse;
            ms += t.elapsed().as_secs_f64() * 1e3;
            loop {
                if !pause().await {
                    return false;
                }
                let t = Instant::now();
                let done = lj.run_for(SLICE_MS, early.is_some());
                ms += t.elapsed().as_secs_f64() * 1e3;
                trace.compute(t);
                if done {
                    break;
                }
                if let Some(mut on_early) = early.take_if(|_| lj.early_ready()) {
                    let published = derived.update(|d| {
                        let lists = d.lists.as_deref().and_then(|prev| lj.early_lists(prev));
                        lists
                            .map(|l| {
                                d.set_lists(Ok(l), doc, view, ms);
                                d.stage = lj.stage();
                            })
                            .is_some()
                    });
                    if published {
                        publication.stage = lj.stage();
                        publication.at = Instant::now();
                        on_early();
                    }
                }
                let stage = lj.stage();
                if publication.due(stage) {
                    derived.update(|d| {
                        d.stage = stage;
                        d.timings.list = ms;
                        d.timings.steps[3] = list_steps + lj.steps;
                        d.timings.longest_step[3] = list_max.max(lj.longest_step_ms);
                    });
                }
            }
            if !pause().await {
                return false;
            }
            let t = Instant::now();
            list_steps += lj.steps + 1;
            list_max = list_max.max(lj.longest_step_ms);
            let lists = lj.finish();
            ms += t.elapsed().as_secs_f64() * 1e3;
            list_max = list_max.max(t.elapsed().as_secs_f64() * 1e3);
            trace.compute(t);
            lists
        }
    };
    trace.end_task();
    derived.update(|d| {
        d.set_lists(lists, doc, view, ms);
        d.timings.steps[3] = list_steps;
        d.timings.longest_step[3] = list_max;
    });
    true
}

/// Cheap, conservative work estimate for the fast-path decision. Includes
/// constructor work even when Masks remove most Crossings; never builds a
/// Scaffold, strip map or Pivot list. Unknown/complex Sources use the slow path.
pub fn work_estimate(design: &Design) -> usize {
    estimate_design(design, 0)
}

fn estimate_design(design: &Design, depth: usize) -> usize {
    use knotwork_core::{LatticeExtent, Source};
    if depth >= 64 {
        return FAST_PATH_PIVOTS + 1;
    }
    let area = |c: u32, r: u32| (c as usize).saturating_mul(r as usize);
    let mut source = match &design.source {
        Source::Grid(g) => area(g.cols, g.cell_rows()).saturating_mul(2),
        Source::Free(g) => g.vertices.len().saturating_add(g.edges.len().saturating_mul(2)),
        Source::Polar(p) => area(p.sectors, p.cell_rings()).saturating_mul(4),
        Source::Lattice(l) => {
            // Unrolling can reconstruct topology independently of the extent,
            // and nested wrappers must not enter the synchronous fast path.
            if matches!(&l.lattice, knotwork_core::LatticeKind::Wrapped { .. }) {
                return FAST_PATH_PIVOTS + 1;
            }
            let cells = match l.extent {
                LatticeExtent::Rect { cols, rows } => area(cols, rows),
                LatticeExtent::Parallelogram { a, b } => area(a, b),
                LatticeExtent::Triangle { side } => area(side, side),
                LatticeExtent::Hexagon { radius } => {
                    area(radius.saturating_mul(2).saturating_add(1), radius.saturating_mul(2).saturating_add(1))
                }
            };
            cells.saturating_mul(12)
        }
        // Fitting and expanding a Border can be expensive independently of its
        // editable Unit. Do that under scheduling, including Capsule Units.
        _ => FAST_PATH_PIVOTS + 1,
    };
    source = source
        .saturating_add(design.source.breaks().map_or(0, |b| b.len()))
        .saturating_add(super::ops::source_masks_of(&design.source).map_or(0, |m| m.len()))
        .saturating_add(design.flips.len())
        .saturating_add(design.terminations.len())
        .saturating_add(design.strand_overrides.len());
    // Cloning and validating an inline library costs work even if unplaced.
    // Cap traversal: only the comparison with FAST_PATH_PIVOTS is significant.
    let mut total = source
        .saturating_add(design.capsules.len().saturating_mul(16))
        .saturating_add(design.capsule_library.len().saturating_mul(16));
    let mut largest = 0;
    for t in &design.terminations {
        if total > FAST_PATH_PIVOTS {
            return total;
        }
        if let knotwork_core::TerminationKind::Zoomorph { glyph } = &t.kind {
            total = total.saturating_add(glyph.len());
        }
    }
    for c in &design.capsules {
        if total > FAST_PATH_PIVOTS {
            return total;
        }
        total = total.saturating_add(c.capsule.len()).saturating_add(c.port_map.len());
        for name in c.port_map.keys() {
            if total > FAST_PATH_PIVOTS {
                return total;
            }
            total = total.saturating_add(name.len());
        }
    }
    for c in &design.capsule_library {
        if total > FAST_PATH_PIVOTS {
            break;
        }
        let mut work = estimate_design(&c.design, depth + 1).saturating_add(c.ports.len()).saturating_add(c.id.len());
        for p in &c.ports {
            if work > FAST_PATH_PIVOTS {
                break;
            }
            work = work.saturating_add(p.name.len());
        }
        largest = largest.max(work);
        total = total.saturating_add(work);
    }
    // Each placement expands geometry, even when all placements share one
    // library entry. Using the largest entry avoids repeated id searches.
    total.saturating_add(largest.saturating_mul(design.capsules.len()))
}

/// Legacy name for the scheduler's Source-aware work estimate, not a count of
/// editable Pivots. Kept for timing clients.
pub fn pivot_count(doc: &DocState) -> usize {
    let mut work = work_estimate(doc.design());
    let style = &doc.document.style;
    let colours = match &style.colouring {
        Colouring::PerStrand { overrides } | Colouring::Custom { map: overrides, .. } => Some(overrides),
        _ => None,
    };
    if let Some(colours) = colours {
        work = work.saturating_add(colours.len());
        for key in colours.keys() {
            if work > FAST_PATH_PIVOTS {
                return work;
            }
            work = work.saturating_add(key.len());
        }
    }
    work = work.saturating_add(style.variable_width.strands.len());
    for (key, profile) in &style.variable_width.strands {
        if work > FAST_PATH_PIVOTS {
            return work;
        }
        work = work.saturating_add(key.len()).saturating_add(profile.stops.len());
    }
    if let knotwork_geom::Palette::Custom(colours) = &style.palette {
        work = work.saturating_add(colours.len());
    }
    if let knotwork_geom::StrokeStyle::Stacked { outlines } = &style.stroke {
        work = work.saturating_add(outlines.len());
    }
    if let Some(knotwork_geom::Deformation::Flow(flow)) = &style.deformation {
        work = work.saturating_add(flow.displacement_mm.len());
    }
    work
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, GridSource, Pivot};
    use knotwork_format::Document;

    fn doc(cols: u32, rows: u32) -> DocState {
        DocState::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()))
    }

    #[test]
    fn progress_publications_are_independent_of_compute_slices() {
        let mut p = ProgressPublication { stage: Stage::Idle, at: Instant::now() };
        assert!(p.due(Stage::LayingOut { done: 0, total: 1000 }));
        for done in 1..100 {
            assert!(!p.due(Stage::LayingOut { done, total: 1000 }));
        }
        p.at = Instant::now() - std::time::Duration::from_millis(101);
        assert!(p.due(Stage::LayingOut { done: 100, total: 1000 }));
        p.at = Instant::now() - std::time::Duration::from_millis(101);
        assert!(!p.due(Stage::LayingOut { done: 100, total: 1000 }), "unchanged progress never notifies");
        assert!(p.due(Stage::Listing { done: 0, total: 1 }), "stage transitions are immediate");
    }

    #[test]
    fn slow_diagnostics_count_host_yields_and_reset_on_relist() {
        let d = doc(14, 11);
        let cell = RefCell::new(Derived::default());
        for list_only in [false, true] {
            let pauses = Cell::new(0);
            let job = (!list_only).then(|| DeriveJob::new(&d, &cell.borrow(), ViewChoice::Finished));
            let (done, _) = block_on(run_slow(
                &cell,
                job,
                &d,
                ViewChoice::Finished,
                || {
                    pauses.set(pauses.get() + 1);
                    Pause(false, false)
                },
                None::<fn()>,
            ));
            assert!(done);
            let der = cell.borrow();
            let t = der.timings;
            assert_eq!(t.slow.stages.iter().map(|s| s.yields).sum::<usize>(), pauses.get());
            assert!(t.steps[3] > 0 && t.longest_step[3] > 0.0);
            assert!(t.slow.stages[3].slices > 0);
            assert!(t.slow.wall_ms >= t.slow.stages.iter().map(|s| s.wait_ms).sum());
            assert!(der.is_current(&d, ViewChoice::Finished));
            assert!(der.lists.as_ref().unwrap().complete);
            if list_only {
                assert_eq!((t.scaffold, t.weave, t.layout), (0.0, 0.0, 0.0));
                assert_eq!(t.steps[..3], [0; 3]);
                assert!(t.slow.stages[..3].iter().all(|s| *s == SliceDiagnostics::default()));
            }
            let json: serde_json::Value = serde_json::from_str(&t.diagnostic_json()).unwrap();
            assert_eq!(json["steps"][3], t.steps[3]);
        }
    }

    #[test]
    fn stepping_equals_one_shot() {
        let mut d = doc(9, 7);
        d.document.design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        let mut one = Derived::default();
        one.derive_sync(&d, ViewChoice::Finished);
        let mut stepped = Derived::default();
        let mut job = DeriveJob::new(&d, &stepped, ViewChoice::Finished);
        let mut steps = 0;
        while !job.is_done() {
            job.step(7);
            steps += 1;
        }
        assert!(steps > 10, "small budgets take many steps ({steps})");
        stepped.accept(job, &d, ViewChoice::Finished);
        assert_eq!(one.lists.as_deref().unwrap().main.list, stepped.lists.as_deref().unwrap().main.list);
        assert_eq!(one.knot.as_ref().unwrap().counts(), stepped.knot.as_ref().unwrap().counts());
    }

    /// A View that forces True geometry gets a True Scene (trimmed ribbons,
    /// `UnderHiddenBody` items), even for a Style that is Painted in the
    /// Finished View; the Knot is reused; Finished lays the Painted Scene out
    /// again. The Scene's key tells the two apart.
    #[test]
    fn forcing_views_lay_out_a_true_scene() {
        let d = doc(3, 2);
        assert!(d.document.style.background.is_some_and(|c| c.is_opaque()), "the default Style is Painted");
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        assert_eq!(der.scene.as_deref().unwrap().mode, GeometryMode::Painted);
        assert_eq!(der.scene_for, scene_key(&d, ViewChoice::Finished));
        assert_eq!(der.scene_for, (d.design_rev, d.style_rev, false, knotwork_geom::ScreenDetail::Painted));
        let knot = Rc::clone(der.knot.as_ref().unwrap());
        for view in [ViewChoice::XRay, ViewChoice::Construction] {
            der.derive_sync(&d, view);
            let s = der.scene.as_deref().unwrap();
            assert_eq!(s.mode, GeometryMode::True, "{view:?}");
            assert!(s.items.iter().any(|i| i.role == Role::UnderHiddenBody), "{view:?}");
            assert!(s.items.iter().any(|i| i.role == Role::RibbonBody), "{view:?}");
            assert!(Rc::ptr_eq(&knot, der.knot.as_ref().unwrap()), "{view:?}: the Knot is reused");
            assert_eq!(der.scene_for, (d.design_rev, d.style_rev, true, knotwork_geom::ScreenDetail::Full));
            assert_eq!(der.lists.as_deref().unwrap().main.list.header().mode, knotwork_render::DrawMode::True);
        }
        // The two forcing Views share one key: switching between them re-lists only.
        assert_eq!(scene_key(&d, ViewChoice::XRay), scene_key(&d, ViewChoice::Construction));
        assert_ne!(scene_key(&d, ViewChoice::XRay), scene_key(&d, ViewChoice::Skeleton));
        der.derive_sync(&d, ViewChoice::Finished);
        assert_eq!(der.scene.as_deref().unwrap().mode, GeometryMode::Painted);
        assert!(der.scene.as_deref().unwrap().items.iter().all(|i| i.role != Role::UnderHiddenBody));
    }

    /// The halo's path: every visible piece of the Strand, none of the hidden
    /// stretches, in the list's coordinates.
    #[test]
    fn visible_centreline_skips_under_gaps() {
        let d = doc(3, 2);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::XRay);
        let scene = der.scene.as_deref().unwrap();
        let offset = der.lists.as_deref().unwrap().main.list.header().offset;
        for s in 0..scene.strands.len() as u32 {
            let pieces = scene
                .items
                .iter()
                .filter(|it| it.prov.strand == Some(s) && matches!(it.role, Role::OverSegment | Role::UnderPiece))
                .count();
            let hidden =
                scene.items.iter().filter(|it| it.prov.strand == Some(s) && it.role == Role::UnderHidden).count();
            assert!(pieces > 0 && hidden > 0, "strand {s}: {pieces} pieces, {hidden} hidden");
            let path = visible_centreline_d(scene, s, offset);
            assert_eq!(path.matches('M').count(), pieces, "one sub-path per piece");
            // In the list's coordinates, not the Scene's.
            let unshifted = visible_centreline_d(scene, s, knotwork_geom::kurbo::Vec2::ZERO);
            assert_eq!(offset == knotwork_geom::kurbo::Vec2::ZERO, path == unshifted);
        }
        assert!(visible_centreline_d(scene, 99, offset).is_empty());
    }

    /// Polls a future to completion, counting the yields.
    fn block_on<F: Future>(f: F) -> (F::Output, usize) {
        let mut f = std::pin::pin!(f);
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let mut yields = 0;
        loop {
            if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return (v, yields);
            }
            yields += 1;
        }
    }

    /// One yield, then ready (`superseded`: resolves to false).
    struct Pause(bool, bool);

    impl Future for Pause {
        type Output = bool;

        fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<bool> {
            if self.0 {
                std::task::Poll::Ready(!self.1)
            } else {
                self.0 = true;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        }
    }

    #[test]
    fn slow_path_equals_sync() {
        let mut d = doc(14, 11);
        d.document.design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        for view in [ViewChoice::Finished, ViewChoice::XRay, ViewChoice::Construction] {
            let mut one = Derived::default();
            one.derive_sync(&d, view);
            let slow = RefCell::new(Derived::default());
            let job = DeriveJob::new(&d, &slow.borrow(), view);
            let (done, yields) = block_on(run_slow(&slow, Some(job), &d, view, || Pause(false, false), None::<fn()>));
            assert!(done && yields > 3, "{view:?}: {yields} yields");
            let slow = slow.into_inner();
            assert_eq!(slow.stage, Stage::Idle);
            assert!(slow.is_current(&d, view));
            assert_eq!(one.lists, slow.lists, "{view:?}");
            assert_eq!(one.scene, slow.scene, "{view:?}");
        }
    }

    #[test]
    fn skeleton_first_lists_then_the_lists_of_a_sync_derivation() {
        for view in ViewChoice::ALL {
            let mut d = doc(14, 11);
            let cell = RefCell::new(Derived::default());
            cell.borrow_mut().derive_sync(&d, view);
            d.document.design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
            d.design_rev += 1;
            let job = DeriveJob::new(&d, &cell.borrow(), view);
            let early: RefCell<Vec<(Rc<Lists>, Stage, bool)>> = RefCell::default();
            let on_early = || {
                let c = cell.borrow();
                early.borrow_mut().push((c.lists.clone().unwrap(), c.stage, c.scene_complete));
            };
            let (done, _) = block_on(run_slow(&cell, Some(job), &d, view, || Pause(false, false), Some(on_early)));
            assert!(done);
            let mut sync = Derived::default();
            sync.derive_sync(&d, view);
            let fin = cell.borrow().lists.clone().unwrap();
            assert_eq!(sync.lists.as_deref(), Some(&*fin), "{view:?}: the final lists are the sync ones");
            assert!(fin.complete);
            assert!(cell.borrow().scene_complete);
            assert_eq!(cell.borrow().stage, Stage::Idle);
            let early = early.into_inner();
            if view.kind == ViewKind::Construction {
                // Its list is wider than the Skeleton's (dots): no stand-in.
                assert!(early.is_empty());
                continue;
            }
            assert_eq!(early.len(), 1, "{view:?}: published once");
            let (e, stage, complete) = &early[0];
            assert!(!complete, "checkpoint geometry is provisional");
            assert!(matches!(stage, Stage::LayingOut { .. }), "detail continues while the Skeleton is visible");
            assert!(!e.complete);
            let sk = fin.skeleton.as_ref().unwrap();
            assert!(e.skeleton.is_none(), "checkpoint main is already Skeleton; no duplicate list");
            assert_eq!(
                e.main.list.to_display_list().items,
                sk.list.to_display_list().items,
                "the Skeleton stands in for the main list"
            );
            assert_eq!(e.overlay, fin.overlay);
            if view.kind != ViewKind::XRay {
                assert!(
                    Rc::ptr_eq(&e.overlay.as_ref().unwrap().0, &fin.overlay.as_ref().unwrap().0),
                    "unchanged checkpoint overlay is shared through full completion"
                );
            }
            assert_eq!(
                (e.main.list.header().size, e.main.list.header().offset),
                (fin.main.list.header().size, fin.main.list.header().offset)
            );
            assert_eq!((e.frame, e.shown), (fin.frame, fin.shown));
        }
    }

    #[test]
    fn slow_path_view_change_lists_only_and_can_be_superseded() {
        let d = doc(9, 8);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let scene = der.scene.clone().unwrap();
        let cell = RefCell::new(der);
        let (done, _) = block_on(run_slow(&cell, None, &d, ViewChoice::Skeleton, || Pause(false, false), None::<fn()>));
        assert!(done);
        let mut der = cell.into_inner();
        assert!(Rc::ptr_eq(&scene, der.scene.as_ref().unwrap()), "the Scene is reused");
        let lists = der.lists.clone().unwrap();
        assert_eq!(lists.shown, ViewChoice::Skeleton);
        let mut sync = Derived::default();
        sync.derive_sync(&d, ViewChoice::Skeleton);
        assert_eq!(sync.lists.as_deref(), Some(&*lists));
        // A superseded run stops at its next yield and leaves the lists alone.
        let cell = RefCell::new(std::mem::take(&mut der));
        let (done, _) = block_on(run_slow(&cell, None, &d, ViewChoice::XRay, || Pause(false, true), None::<fn()>));
        assert!(!done);
        assert_eq!(cell.borrow().lists.as_deref(), Some(&*lists));
    }

    #[test]
    fn list_job_small_budgets_equal_build_lists() {
        let d = doc(7, 6);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let (scene, style) = der.list_inputs(&d).unwrap();
        for view in ViewChoice::ALL {
            let one = build_lists(&scene, &style, view).unwrap();
            let inputs = ListInputs::new(style.clone(), view);
            let mut job = ListJob::new(&scene, &inputs).unwrap();
            let mut steps = 0;
            while !job.step(5) {
                steps += 1;
            }
            assert!(steps > 10, "{view:?}");
            assert_eq!(job.finish().unwrap(), one, "{view:?}");
        }
    }

    #[test]
    fn renderer_preparation_survives_local_edits_without_reusing_list_metadata() {
        let mut d = doc(12, 13);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let before = der.render_reuse.stats();
        d.document.design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        d.design_rev += 1;
        der.derive_sync(&d, ViewChoice::Finished);
        let after = der.render_reuse.stats();
        assert!(after.hits > before.hits, "before {before:?}, after {after:?}");
        let (scene, style) = der.list_inputs(&d).unwrap();
        let oracle = build_lists(&scene, &style, ViewChoice::Finished).unwrap();
        assert_eq!(&der.lists.as_ref().unwrap().main, &oracle.main);
        assert_eq!(der.lists.as_ref().unwrap().skeleton, oracle.skeleton);
        assert_eq!(der.lists.as_ref().unwrap().overlay, oracle.overlay);
        assert!(der.lists.as_ref().unwrap().complete);
        assert!(der.is_current(&d, ViewChoice::Finished));
    }

    #[test]
    fn cancelled_and_failed_jobs_keep_current_lists_with_shared_render_preparation() {
        let mut d = doc(20, 20);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let previous = der.lists.clone().unwrap();
        let before = der.render_reuse.stats();
        let (scene, style) = der.list_inputs(&d).unwrap();
        let inputs = ListInputs::new(style, ViewChoice::Finished).with_reuse(der.render_reuse.clone());
        let mut listing = ListJob::new(&scene, &inputs).unwrap();
        while der.render_reuse.stats().hits == before.hits {
            assert!(!listing.step(1));
        }
        drop(listing); // superseded before acceptance, but after a cache hit
        assert!(Rc::ptr_eq(&previous, der.lists.as_ref().unwrap()));
        let after_cancel = der.render_reuse.stats();
        let mut job = DeriveJob::new(&d, &der, ViewChoice::Finished);
        job.phase = Phase::Failed("test failure".into());
        der.accept(job, &d, ViewChoice::Finished);
        assert!(Rc::ptr_eq(&previous, der.lists.as_ref().unwrap()));
        assert_eq!(der.render_reuse.stats(), after_cancel);
        d.document.design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        d.design_rev += 1;
        der.derive_sync(&d, ViewChoice::Finished);
        let (scene, style) = der.list_inputs(&d).unwrap();
        assert_eq!(der.lists.as_ref().unwrap().main, build_lists(&scene, &style, ViewChoice::Finished).unwrap().main);
    }

    #[test]
    fn overlay_reuse_requires_exact_inputs_and_rejects_extras() {
        let d = doc(7, 6);
        let mut der = Derived::default();
        // This test deliberately changes the render background without layout;
        // start with Full geometry so that True rendering remains applicable.
        der.derive_sync(&d, ViewChoice::XRay);
        der.relist(&d, ViewChoice::Finished);
        let (scene, style) = der.list_inputs(&d).unwrap();
        let list = der.lists.as_ref().unwrap().overlay.as_ref().unwrap().0.clone();
        let reuse = OverlayReuse { scene: scene.clone(), style: style.clone(), list: list.clone(), skeleton: None };
        for change in 0..5 {
            let mut changed = (*scene).clone();
            let mut style = style.clone();
            match change {
                1 => changed.construction.as_mut().unwrap().pivots[0].brk = Break::Horizontal,
                2 => changed.bounds.x0 -= 0.001,
                3 => style.background = None,
                4 => {
                    let mut extra = changed.items[0].clone();
                    extra.role = Role::Mark;
                    changed.items.push(extra);
                }
                _ => {}
            }
            let inputs = ListInputs::new(style.clone(), ViewChoice::Finished);
            let mut job = ListJob::new(&changed, &inputs).unwrap();
            job.overlay_reuse = Some(reuse.clone());
            let result = job.finish().unwrap();
            assert_eq!(result, build_lists(&changed, &style, ViewChoice::Finished).unwrap());
            assert_eq!(Rc::ptr_eq(&result.overlay.unwrap().0, &list), change == 0);
        }
    }

    #[test]
    fn early_list_only_publication_stays_busy_until_full_completion() {
        let d = doc(29, 30);
        let cell = RefCell::new(Derived::default());
        cell.borrow_mut().derive_sync(&d, ViewChoice::Finished);
        let published = std::cell::Cell::new(false);
        let (done, _) = block_on(run_slow(
            &cell,
            None,
            &d,
            ViewChoice::Finished,
            || Pause(false, false),
            Some(|| {
                let der = cell.borrow();
                assert!(!der.lists.as_ref().unwrap().complete);
                assert!(matches!(der.stage, Stage::Listing { .. }));
                assert!(!der.is_current(&d, ViewChoice::Finished));
                published.set(true);
            }),
        ));
        assert!(done && published.get());
        assert!(cell.borrow().lists.as_ref().unwrap().complete);
        assert!(cell.borrow().is_current(&d, ViewChoice::Finished));
    }

    #[test]
    fn superseded_scenes_and_lists_are_freed_in_slices() {
        let mut d = doc(12, 12);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let old_scene = Rc::downgrade(der.scene.as_ref().unwrap());
        let old_lists = Rc::downgrade(der.lists.as_ref().unwrap());
        // Hold the old lists as the canvas would until its next render.
        let held = der.lists.clone();
        d.document.design.set_break(Pivot::new(4, 3), Break::Horizontal).unwrap();
        d.design_rev += 1;
        let job = DeriveJob::new(&d, &der, ViewChoice::Finished);
        let mut j = job;
        while !j.is_done() {
            j.step(usize::MAX);
        }
        assert!(der.accept_scene(j, &d, ViewChoice::Finished));
        let t0 = Instant::now();
        der.relist(&d, ViewChoice::Finished);
        assert!(t0.elapsed().as_secs_f64() < 5.0);
        let trash = der.trash.clone();
        // Nothing is freed inside the derivation: both wait in the trash.
        assert!(old_scene.upgrade().is_some());
        assert!(!trash.borrow_mut().collect(1));
        // The old Scene had no other holder and is freed; the old lists wait
        // for theirs.
        assert!(old_scene.upgrade().is_none());
        assert!(old_lists.upgrade().is_some());
        assert!(!trash.borrow_mut().collect(1));
        drop(held);
        let mut rounds = 0;
        while !trash.borrow_mut().collect(100) {
            rounds += 1;
        }
        assert!(rounds > 1, "freed a slice at a time");
        assert!(old_lists.upgrade().is_none());
    }

    #[test]
    fn shared_overlay_trash_does_not_wait_on_its_own_references() {
        let d = doc(3, 4);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let overlay = der.lists.as_ref().unwrap().overlay.as_ref().unwrap().0.clone();
        let weak = Rc::downgrade(&overlay);
        let mut trash = Trash::default();
        trash.bins.push(Garbage::List(overlay.clone()));
        trash.bins.push(Garbage::List(overlay));
        drop(der);
        assert!(trash.collect(usize::MAX), "duplicate trash references do not require a retry turn");
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn trash_disposes_scene_auxiliary_records_and_duplicate_scene_owners() {
        let d = doc(3, 4);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let mut scene = (**der.scene.as_ref().unwrap()).clone();
        scene.items.clear();
        scene.strands = vec![scene.strands[0].clone(); 100];
        let scene = Rc::new(scene);
        let weak = Rc::downgrade(&scene);
        let mut trash = Trash::default();
        trash.scene(scene.clone());
        trash.scene(scene);
        assert!(!trash.collect(1));
        assert!(!trash.collect(1), "Scene auxiliary records survive the first batch");
        let mut steps = 2;
        while !trash.collect(1) {
            steps += 1;
            assert!(steps < 110, "Trash cannot keep duplicate Scene references waiting");
        }
        assert!(steps >= 100, "per-Strand records are disposed incrementally");
        assert!(weak.upgrade().is_none());
        assert_eq!(trash.diagnostics().duplicates, 1);
        assert_eq!(trash.diagnostics().released_shared, 0);
    }

    #[test]
    fn trash_duplicate_lists_and_external_holders_eventually_drain() {
        let d = doc(3, 4);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let lists = der.lists.take().unwrap();
        let weak = Rc::downgrade(&lists);
        let mut trash = Trash::default();
        trash.lists(lists.clone());
        trash.lists(lists.clone());
        assert!(!trash.collect_for(0.0));
        drop(lists);
        for _ in 0..20 {
            if trash.collect_for(TRASH_SLICE_MS) {
                break;
            }
        }
        assert!(trash.is_empty());
        assert!(weak.upgrade().is_none());
        assert_eq!(trash.diagnostics().released_shared, 0);
        assert!(trash.diagnostics().turns >= 2);
        trash.reset_diagnostics();
        assert_eq!(trash.diagnostics(), TrashDiagnostics::default());
    }

    #[test]
    fn retiring_checkpoint_overlay_does_not_wait_for_current_lists() {
        let d = doc(3, 4);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let overlay = der.lists.as_ref().unwrap().overlay.as_ref().unwrap().0.clone();
        let weak = Rc::downgrade(&overlay);
        let mut trash = Trash::default();
        trash.bins.push(Garbage::List(overlay));
        assert!(trash.collect_for(TRASH_SLICE_MS));
        assert_eq!(trash.diagnostics().waiting_turns, 0);
        assert!(weak.upgrade().is_some(), "current Lists still owns the overlay");
        trash.lists(der.lists.take().unwrap());
        while !trash.collect(10) {}
        assert!(weak.upgrade().is_none(), "final Lists retires the shared overlay exactly once");
    }

    #[test]
    fn frame_matches_construction() {
        let d = doc(3, 2);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let lists = der.lists.as_deref().unwrap();
        let f = lists.frame.unwrap();
        assert_eq!((f.cols, f.rows, f.cell_mm), (3, 2, 10.0));
        let scene = der.scene.as_deref().unwrap();
        let cp = &scene.construction.as_ref().unwrap().pivots[0];
        let off = lists.main.list.header().offset;
        let at = f.at(cp.x, cp.y);
        assert!((at.x - (cp.at.x + off.x)).abs() < 1e-9 && (at.y - (cp.at.y + off.y)).abs() < 1e-9);
    }

    #[test]
    fn style_only_change_reuses_knot() {
        let mut d = doc(4, 4);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let k1 = der.knot.clone().unwrap();
        d.style_rev += 1;
        let job = DeriveJob::new(&d, &der, ViewChoice::Finished);
        assert!(matches!(job.phase, Phase::PrepareLayout(_)));
        der.accept(
            {
                let mut j = job;
                while !j.is_done() {
                    j.step(usize::MAX);
                }
                j
            },
            &d,
            ViewChoice::Finished,
        );
        assert!(Rc::ptr_eq(&k1, der.knot.as_ref().unwrap()));
    }

    #[test]
    fn view_fallback_and_lod_choice() {
        let d = doc(3, 3);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Construction);
        assert_eq!(der.lists.as_deref().unwrap().shown, ViewChoice::Construction);
        assert_eq!(Lod::choose(1.0, 100, 50, false), Lod::Full);
        assert_eq!(Lod::choose(1.0, 100, 50, true), Lod::Reduced);
        assert_eq!(Lod::choose(0.2, 100, 50, false), Lod::Reduced);
        assert_eq!(Lod::choose(0.1, 100, 50, false), Lod::Skeleton);
        assert_eq!(Lod::choose(1.0, 9000, 7000, false), Lod::Skeleton);
    }

    #[test]
    fn identity_stable_colours_across_a_toggle() {
        // 6×4 plait: gcd = 2 Strands. A Break far from one Strand changes only
        // the Strands it touches; unchanged Strands keep their slot.
        let mut d = doc(6, 4);
        let mut der = Derived::default();
        der.derive_sync(&d, ViewChoice::Finished);
        let before = der.knot.clone().unwrap();
        let before_slots = der.slots.clone();
        let fp_slot = |k: &Knot, s: &ColourSlots| -> BTreeMap<_, _> {
            k.strands().iter().enumerate().map(|(i, st)| (st.fingerprint, s.slots[i])).collect()
        };
        let old_map = fp_slot(&before, &before_slots);
        d.document.design.set_break(Pivot::new(2, 1), Break::Horizontal).unwrap();
        d.design_rev += 1;
        der.derive_sync(&d, ViewChoice::Finished);
        let after = der.knot.clone().unwrap();
        let new_map = fp_slot(&after, &der.slots);
        // Every Strand whose fingerprint survived keeps its colour slot.
        let mut kept = 0;
        for (fp, slot) in &new_map {
            if let Some(old) = old_map.get(fp) {
                assert_eq!(old, slot);
                kept += 1;
            }
        }
        assert!(kept >= 1 || new_map.len() != old_map.len());
        // And the matched slots are exactly what identity matching says.
        let m = strand_identity_match(&before, &after);
        for (StrandId(i), StrandId(j)) in m {
            assert_eq!(before_slots.slots[i as usize], der.slots.slots[j as usize]);
        }
        // Rendering uses those slots, not the Strand index.
        let style = render_style(&d.document.style, &after, &der.slots);
        let Colouring::Custom { map, .. } = &style.colouring else { panic!() };
        let pal = palette_colours(&d.document.style.palette);
        for (i, s) in after.strands().iter().enumerate() {
            assert_eq!(map[&s.fingerprint.to_string()], pal[der.slots.slots[i] % pal.len()].opaque());
        }
    }
}
