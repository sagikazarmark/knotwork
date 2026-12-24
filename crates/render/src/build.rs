//! The DisplayList builder: the one place that knows Views, draw modes,
//! colouring and order.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;
use hashbrown::HashMap;

use knotwork_core::Break;
use knotwork_geom::kurbo::{BezPath, PathEl, Point, Rect, Shape, Size, Vec2};
use knotwork_geom::{
    Colouring, Layer, Paint, Progress, Purpose, Rgb, Rgba, Role, Scene, StrokeStyle, Style, format_number,
    write_path_data, write_path_elements,
};

use crate::colour::{check_contrast, check_crossing_contrast, grey_k, resolve_colours};
use crate::effects::{Fx, LiftIndex, REGION_PATTERN_ID, RIBBON_PATTERN_ID, tone};
use crate::paths::{
    ChainJob, KerbEnds, Key, TrueEdge, TrueEdgesJob, arclen, arclen_lower_bound, bbox, bbox_slice, circle,
    drop_collinear, drop_collinear_owned, ends, extend_ends_pair, kerb_ends, key, rect_path,
};
use crate::svg::Hoister;
use crate::types::{
    DisplayItem, DisplayList, DisplayPath, DrawMode, FillRule, Group, GroupKind, Hidden, HitRegion, HitShape,
    HitTarget, LayerInfo, LineCap, LineJoin, ResolvedPaint, StrandLabel, SvgOptions, UnderGap, View,
};
use crate::{Error, Warning};

/// Layers in their fixed emission order.
pub(crate) const LAYERS: [Layer; 10] = [
    Layer::Regions,
    Layer::Construction,
    Layer::Strands,
    Layer::Marks,
    Layer::Cut,
    Layer::Score,
    Layer::Engrave,
    Layer::Frame,
    Layer::Registration,
    Layer::Preview,
];

/// The id key of a layer (`layer-{key}`).
pub fn layer_key(l: Layer) -> &'static str {
    match l {
        Layer::Regions => "regions",
        Layer::Construction => "construction",
        Layer::Strands => "strands",
        Layer::Marks => "marks",
        Layer::Cut => "cut",
        Layer::Score => "score",
        Layer::Engrave => "engrave",
        Layer::Frame => "frame",
        Layer::Registration => "registration",
        Layer::Preview => "preview",
    }
}

fn layer_label(l: Layer) -> &'static str {
    match l {
        Layer::Regions => "Regions",
        Layer::Construction => "Construction",
        Layer::Strands => "Strands",
        Layer::Marks => "Marks",
        Layer::Cut => "Cut",
        Layer::Score => "Score",
        Layer::Engrave => "Engrave",
        Layer::Frame => "Frame",
        Layer::Registration => "Registration",
        Layer::Preview => "Preview",
    }
}

const BLACK: Rgba = Rgba::BLACK;
/// Flattening tolerance of variable-width outlines (mm).
const VAR_OUTLINE_TOL: f64 = 0.02;
const ISLAND_RED: Rgb = Rgb(0xe0, 0x3a, 0x3a);

/// Optional bounded cache of pure Painted Crossing preparation (128 MiB record
/// data plus at most about 14.5 MiB of hash tables). Clones share
/// storage; cancelled jobs may contribute exact geometric results, never list
/// metadata. Ordinary/export builders do not use it unless explicitly supplied.
#[derive(Clone, Debug)]
pub struct RenderReuse(Option<Rc<RefCell<RenderReuseData>>>);

impl Default for RenderReuse {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
struct RenderReuseData {
    // Independent small tables bound rehash work in a cooperative step.
    entries: [HashMap<(u64, u64, bool), Arc<PreparedCrossing>>; 256],
    stats: RenderReuseStats,
    bytes: usize,
}

impl Default for RenderReuseData {
    fn default() -> Self {
        Self { entries: core::array::from_fn(|_| HashMap::new()), stats: RenderReuseStats::default(), bytes: 0 }
    }
}

/// Cumulative preparation counts, independent of timing and output metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderReuseStats {
    /// Exact-equality hits.
    pub hits: usize,
    /// Eligible Crossings prepared normally.
    pub misses: usize,
    /// Retained entries (at most 262,144, each at most 16 input elements).
    pub entries: usize,
    /// Retained table/path/string capacity plus records; excludes allocator
    /// headers, alignment slack and transient builder/output allocations.
    pub retained_bytes: usize,
}

impl RenderReuse {
    /// Enables bounded preparation reuse (also the default).
    pub fn new() -> Self {
        Self(Some(Rc::new(RefCell::new(RenderReuseData::default()))))
    }

    /// Disables preparation reuse for reference/parity and cold measurements.
    pub fn disabled() -> Self {
        Self(None)
    }

    /// Current counters, suitable for before/after differences around a job.
    pub fn stats(&self) -> RenderReuseStats {
        let Some(data) = &self.0 else { return RenderReuseStats::default() };
        let data = data.borrow();
        let mut bytes = core::mem::size_of::<RenderReuseData>() + data.bytes;
        for shard in &data.entries {
            bytes += shard.capacity() * (core::mem::size_of::<((u64, u64, bool), Arc<PreparedCrossing>)>() + 1);
        }
        RenderReuseStats { entries: data.entries.iter().map(HashMap::len).sum(), retained_bytes: bytes, ..data.stats }
    }
}

#[derive(Debug)]
pub(crate) struct PreparedPath {
    pub(crate) hit_path: Option<Arc<BezPath>>,
    pub(crate) data: Arc<DisplayPath>,
    pub(crate) raw: Rect,
    path_capacity: usize,
    drawable: bool,
}

impl PreparedPath {
    fn new(path: BezPath, offset: Vec2, hit_path: bool) -> Self {
        let path = drop_collinear_owned(path);
        let raw = path.bounding_box() + offset;
        let mut d = String::with_capacity(path.elements().len() * 20);
        write_path_data(&mut d, &path, offset, 3);
        d.shrink_to_fit();
        let drawable = path.elements().len() >= 2;
        // Only the body needs geometry again for its hit area. Halo/kerb
        // emission needs the formatted bytes and bounds, not retained paths.
        let mut path = path;
        if hit_path {
            path.apply_affine(knotwork_geom::kurbo::Affine::translate(offset));
        }
        let mut elements = if hit_path { path.into_elements() } else { Vec::new() };
        elements.shrink_to_fit();
        let path_capacity = elements.capacity();
        Self {
            hit_path: hit_path.then(|| Arc::new(BezPath::from_vec(elements))),
            data: Arc::new(DisplayPath { d }),
            raw,
            path_capacity,
            drawable,
        }
    }
}

#[derive(Debug)]
pub(crate) struct PreparedCrossing {
    input: BezPath,
    extension: [f64; 4],
    offset: Vec2,
    halo: PreparedPath,
    kerb: PreparedPath,
    body: PreparedPath,
}

impl PreparedCrossing {
    pub(crate) fn path(&self, kind: usize) -> &PreparedPath {
        match kind {
            0 => &self.halo,
            1 => &self.kerb,
            _ => &self.body,
        }
    }
    fn bytes(&self) -> usize {
        core::mem::size_of::<Self>()
            + 2 * core::mem::size_of::<usize>()
            + core::mem::size_of_val(self.input.elements())
            + [&self.halo, &self.kerb, &self.body]
                .iter()
                .map(|p| {
                    p.path_capacity * core::mem::size_of::<PathEl>()
                        + p.data.d.capacity()
                        + core::mem::size_of::<DisplayPath>()
                        + 2 * core::mem::size_of::<usize>()
                        + p.hit_path
                            .as_ref()
                            .map_or(0, |_| core::mem::size_of::<BezPath>() + 2 * core::mem::size_of::<usize>())
                })
                .sum::<usize>()
    }
}

/// Immutable render lookups tied to the Scene they index. Clones share the
/// lookups; borrowing the Scene prevents using a stale index after an edit.
/// Reuse this across Skeleton, Construction and Finished lists of one Scene.
#[derive(Clone)]
pub struct SceneIndex<'a> {
    scene: &'a Scene,
    index: Arc<Index>,
}

impl<'a> SceneIndex<'a> {
    /// Indexes a Scene once. View, Style and SVG options remain per-list inputs.
    pub fn new(scene: &'a Scene) -> Self {
        SceneIndexBuilder::new(scene).finish()
    }

    /// Whether fabrication/mark items are drawn in addition to a View's paths.
    pub fn has_extras(&self) -> bool {
        !self.index.extras.is_empty()
    }
}

/// Bounded preparation shared by all Views of a Scene. Construction is O(1);
/// both lookup sizing and item indexing are charged to [`Self::step`].
pub struct SceneIndexBuilder<'a> {
    scene: &'a Scene,
    index: Index,
    next: usize,
}

impl<'a> SceneIndexBuilder<'a> {
    /// Starts without walking the Scene or allocating per-Strand lookups.
    pub fn new(scene: &'a Scene) -> Self {
        Self { scene, index: Index::default(), next: 0 }
    }

    /// Sizes or indexes at most `budget` entries; returns true when ready.
    pub fn step(&mut self, budget: usize) -> bool {
        let ix = &mut self.index;
        let mut left = budget.max(1);
        while left > 0 && ix.centreline.len() < self.scene.strands.len() {
            ix.centreline.push(None);
            ix.segs.push(Vec::new());
            ix.bodies.push(Vec::new());
            ix.edges.push(Vec::new());
            ix.hidden.push(Vec::new());
            ix.hidden_body.push(Vec::new());
            ix.glyphs.push(Vec::new());
            left -= 1;
        }
        let end = ix.over.len().saturating_add(left).min(self.scene.crossings.len());
        left -= end - ix.over.len();
        ix.over.resize(end, None);
        if ix.centreline.len() < self.scene.strands.len() || ix.over.len() < self.scene.crossings.len() {
            return false;
        }
        let end = self.next.saturating_add(left).min(self.scene.items.len());
        ix.add(self.scene, self.next..end);
        self.next = end;
        end == self.scene.items.len()
    }

    /// Takes the index, draining remaining work for synchronous callers.
    pub fn finish(mut self) -> SceneIndex<'a> {
        while !self.step(usize::MAX) {}
        SceneIndex { scene: self.scene, index: Arc::new(self.index) }
    }
}

/// Scene items by what render needs them for.
#[derive(Default)]
struct Index {
    centreline: Vec<Option<usize>>,
    /// OverSegment and UnderPiece items per strand, in Scene order.
    segs: Vec<Vec<usize>>,
    bodies: Vec<Vec<usize>>,
    edges: Vec<Vec<usize>>,
    hidden: Vec<Vec<usize>>,
    /// UnderHiddenBody items per strand (True mode), in Scene order.
    hidden_body: Vec<Vec<usize>>,
    /// Zoomorph glyph bodies and edges per strand, pairwise in Scene order.
    glyphs: Vec<Vec<(usize, Option<usize>)>>,
    over: Vec<Option<usize>>,
    regions: Vec<usize>,
    extras: Vec<usize>,
    /// Ornament items, in Scene order.
    ornaments: Vec<usize>,
    /// Items per Role (by discriminant).
    count: [usize; ROLES],
}

/// Number of [`Role`] variants.
const ROLES: usize = Role::Ornament as usize + 1;

impl Index {
    fn add(&mut self, scene: &Scene, range: core::ops::Range<usize>) {
        let ns = scene.strands.len();
        let nc = scene.crossings.len();
        let ix = self;
        for i in range {
            let it = &scene.items[i];
            if let Some(n) = ix.count.get_mut(it.role as usize) {
                *n += 1;
            }
            match it.role {
                Role::RegionFill => {
                    ix.regions.push(i);
                    continue;
                }
                Role::Mark | Role::Frame | Role::Window | Role::Bridge | Role::Island => {
                    ix.extras.push(i);
                    continue;
                }
                Role::Ornament => {
                    ix.ornaments.push(i);
                    continue;
                }
                _ => {}
            }
            let Some(s) = it.prov.strand.map(|s| s as usize).filter(|s| *s < ns) else { continue };
            let crossing = it.prov.crossing.map(|c| c as usize).filter(|c| *c < nc);
            match it.role {
                Role::Centreline => {
                    ix.centreline[s].get_or_insert(i);
                }
                Role::OverSegment => {
                    ix.segs[s].push(i);
                    if let Some(c) = crossing {
                        ix.over[c].get_or_insert(i);
                    }
                }
                Role::UnderPiece => ix.segs[s].push(i),
                Role::UnderHidden => ix.hidden[s].push(i),
                Role::UnderHiddenBody => ix.hidden_body[s].push(i),
                Role::RibbonBody => ix.bodies[s].push(i),
                Role::RibbonEdge => ix.edges[s].push(i),
                Role::Glyph => ix.glyphs[s].push((i, None)),
                Role::GlyphEdge => {
                    if let Some(g) = ix.glyphs[s].iter_mut().rev().find(|g| g.1.is_none()) {
                        g.1 = Some(i);
                    }
                }
                _ => {}
            }
        }
    }

    fn has(&self, role: Role) -> bool {
        self.count.get(role as usize).is_some_and(|n| *n > 0)
    }
}

/// Resolved stroke style: body width, gap, kerbs (innermost first) and separator.
struct Look {
    w: f64,
    g: f64,
    kerbs: Vec<(f64, Paint)>,
    separator: Option<(f64, Paint)>,
    line_art: bool,
}

impl Look {
    fn new(scene: &Scene, style: &Style) -> Look {
        let w = scene.width_mm;
        let g = scene.gap_mm;
        let zip = |paints: &mut dyn Iterator<Item = Paint>| -> Vec<(f64, Paint)> {
            scene.outline_mm.iter().copied().zip(paints).filter(|(o, _)| *o > 0.0).collect()
        };
        match &style.stroke {
            StrokeStyle::Ribbon { outline } => {
                Look { w, g, kerbs: zip(&mut outline.iter().map(|k| k.colour)), separator: None, line_art: false }
            }
            StrokeStyle::DoubleLine { kerb, separator } => {
                let sep = separator.map(|s| {
                    let ctx = knotwork_geom::UnitContext {
                        cell_mm: cell_mm(scene, style),
                        width_mm: Some(w),
                        stitch_mm: None,
                    };
                    (knotwork_geom::resolve(s.width, &ctx).unwrap_or(0.2).max(0.0), s.colour)
                });
                Look { w, g, kerbs: zip(&mut core::iter::once(kerb.colour)), separator: sep, line_art: false }
            }
            StrokeStyle::Stacked { outlines } => {
                Look { w, g, kerbs: zip(&mut outlines.iter().map(|k| k.colour)), separator: None, line_art: false }
            }
            StrokeStyle::Centreline { width_mm } => {
                let lw = if width_mm.is_finite() && *width_mm > 0.0 { *width_mm } else { 0.35 };
                Look { w: lw, g: 1.5 * lw, kerbs: Vec::new(), separator: None, line_art: true }
            }
        }
    }

    /// Total outline per side.
    fn o(&self) -> f64 {
        self.kerbs.iter().map(|k| k.0).sum()
    }

    /// Cumulative outline `Σ_{j≤k} o_j`.
    fn cum(&self, k: usize) -> f64 {
        self.kerbs[..=k].iter().map(|k| k.0).sum()
    }
}

fn cell_mm(scene: &Scene, style: &Style) -> f64 {
    if let Some(c) = &scene.construction {
        return c.cell_mm;
    }
    knotwork_geom::resolve(style.cell, &knotwork_geom::UnitContext::default()).unwrap_or(10.0)
}

fn stroke(c: Rgba, w: f64, cap: LineCap) -> ResolvedPaint {
    ResolvedPaint::stroke(c, w, cap)
}

/// The two edges of a Ribbon of half-width `h` along every sub-path of the
/// hidden centreline `p` (the X-ray's dashed hidden lines): each sub-path is
/// flattened and offset to both sides, mitred at its vertices (the mitre is
/// capped at `3·h`; hidden stretches are short and gentle).
fn hidden_edges(p: &BezPath, h: f64) -> BezPath {
    let unit = |v: Vec2| {
        let l = v.hypot();
        if l > 1e-12 { v / l } else { Vec2::ZERO }
    };
    let normal = |v: Vec2| Vec2::new(v.y, -v.x);
    let mut out = BezPath::new();
    let mut emit = |sub: &BezPath| {
        if sub.elements().len() < 2 {
            return;
        }
        // Consecutive duplicates (a segment boundary flattens to the same
        // point twice) would give a zero normal and a runaway mitre.
        let mut pts: Vec<Point> = Vec::new();
        for q in knotwork_geom::flatten(sub, 0.02) {
            if pts.last().is_none_or(|l| (*l - q).hypot() > 1e-9) {
                pts.push(q);
            }
        }
        if pts.len() < 2 {
            return;
        }
        for sign in [1.0, -1.0] {
            let mut first = true;
            for (i, q) in pts.iter().enumerate() {
                let ni = (i > 0).then(|| normal(unit(*q - pts[i - 1])));
                let no = (i + 1 < pts.len()).then(|| normal(unit(pts[i + 1] - *q)));
                let n = match (ni, no) {
                    (Some(a), Some(b)) => {
                        let m = unit(a + b);
                        // Mitre, capped at 3·h (a hairpin would otherwise run away).
                        if m.hypot() < 0.5 { a } else { m / m.dot(a).max(1.0 / 3.0) }
                    }
                    (Some(a), None) | (None, Some(a)) => a,
                    (None, None) => continue,
                };
                let e = *q + n * (sign * h);
                if first {
                    out.move_to(e);
                    first = false;
                } else {
                    out.line_to(e);
                }
            }
        }
    };
    let mut sub = BezPath::new();
    for el in p.elements() {
        if matches!(el, PathEl::MoveTo(_)) {
            emit(&sub);
            sub = BezPath::new();
        }
        sub.push(*el);
    }
    emit(&sub);
    out
}

/// The join of Finished strand strokes: a Pointed Cusp is a mitre
/// (bevelled beyond [`MITER_LIMIT`](crate::MITER_LIMIT) exactly as geom bevels
/// the True outer edge), every other Cusp is rounded.
fn cusp_join(style: &Style) -> LineJoin {
    match style.cusp {
        knotwork_geom::Cusp::Pointed => LineJoin::Miter,
        _ => LineJoin::Round,
    }
}

fn fill(c: Rgba, rule: FillRule) -> ResolvedPaint {
    ResolvedPaint::fill(c, rule)
}

fn hex_rgb(s: &str) -> Rgba {
    Rgba::parse_hex(s).unwrap_or(BLACK)
}

/// Builds a [`DisplayList`]: resolves View, draw mode, colouring and order into a
/// flat list of formatted paths.
pub fn display_list(scene: &Scene, view: &View, style: &Style, opts: &SvgOptions) -> Result<DisplayList, Error> {
    DisplayListBuilder::new(scene, view, style, opts)?.finish()
}

/// Incremental form of [`display_list`]: each [`step`](Self::step)
/// does a bounded slice of the work; [`finish`](Self::finish) drains the rest.
/// The result is identical to `display_list`.
pub struct DisplayListBuilder<'a> {
    b: Builder<'a>,
}

impl<'a> DisplayListBuilder<'a> {
    /// Selects compact metadata for the narrow complete Painted Screen case.
    /// Unsupported inputs keep the ordinary eager representation.
    pub fn for_editor(mut self) -> Self {
        let b = &mut self.b;
        if b.cur != 0 || !b.items.is_empty() {
            return self;
        }
        let default = Style::default();
        let mut style = b.style.clone();
        style.colouring = default.colouring.clone();
        style.palette = default.palette.clone();
        b.compact = b.cur == 0
            && b.items.is_empty()
            && b.scene.detail == knotwork_geom::ScreenDetail::Painted
            && b.scene.purpose == Purpose::Screen
            && b.mode == DrawMode::Painted
            && *b.view == View::finished()
            && !b.opts.fabrication
            && style == default
            && b.fx.is_none()
            && b.ix.extras.is_empty()
            && b.ix.ornaments.is_empty()
            // Compact Crossing passes follow every eager base item. Extended
            // Scenes may attach Glyphs even with default Style; their trailing
            // emission requires the eager adapter to preserve logical order.
            && b.ix.glyphs.iter().all(Vec::is_empty)
            && b.scene.strands.iter().all(|s| s.width.is_none());
        self
    }

    /// Completes all geometry before returning compact logical passes.
    pub fn finish_editor(mut self) -> Result<crate::EditorDisplayList, Error> {
        while !self.b.is_done() {
            self.b.run(usize::MAX);
        }
        let crossings = core::mem::take(&mut self.b.compact_blocks);
        let passes = core::mem::take(&mut self.b.compact_passes);
        let base = self.b.finish()?;
        Ok(crate::EditorDisplayList { base, crossings, passes })
    }
    /// Reuses only exactly equal, bounded Painted Crossing preparation.
    /// All paints, labels, identities, hit targets and ordering remain current.
    /// May be enabled or replaced between steps. Earlier Crossings keep their
    /// existing preparation; the supplied cache applies to subsequent work.
    pub fn with_reuse(mut self, reuse: RenderReuse) -> Self {
        if self.b.mode == DrawMode::Painted && self.b.fx.is_none() && reuse.0.is_some() {
            self.b.reuse = Some(reuse);
            self.b.prepared.reserve(self.b.scene.crossings.len().saturating_sub(self.b.prepared.len()));
            // extend_over appends in Crossing order. Late activation must
            // preserve slots for previously extended, uncached Crossings.
            self.b.prepared.resize_with(self.b.ext.len(), || None);
        }
        self
    }
    /// Work at the start of the next step, for native and editor traces. A step
    /// may cross pass boundaries; this labels the work unit, not an exact span.
    pub fn work_label(&self) -> &'static str {
        if !self.b.outbox.is_empty() {
            return "format paths";
        }
        match self.b.ops.get(self.b.cur) {
            None => "finish",
            Some(Op::CellLines | Op::ConsLayer) => "cell lines",
            Some(Op::Dots) => "dots",
            Some(Op::Breaks) => "breaks",
            Some(Op::PivotHits) => "pivot hits",
            Some(Op::Skeleton(..)) => "Skeleton",
            Some(Op::PaintedEnds) => "Painted ends",
            Some(Op::PaintedExtend) => "Painted extend",
            Some(Op::PaintedDropEnds) => "release endpoints",
            Some(Op::PaintedHalo) => "Painted halo",
            Some(Op::PaintedOverBody | Op::PaintedOverKerb(_) | Op::PaintedOverSeparator) => "Painted redraw",
            Some(Op::PaintedBody | Op::PaintedKerb(_) | Op::PaintedSeparator) => "Painted strands",
            Some(Op::TrueKerb(_) | Op::TrueKerbCaps(_) | Op::TrueKerbEnds(_)) => "True kerbs",
            Some(Op::TrueBody | Op::TrueSeparatorRuns | Op::TrueSeparatorEdges) => "True strands",
            Some(Op::Hidden(_)) => "hidden passes",
            _ => "other passes",
        }
    }

    /// Validates the request and resolves mode and colours.
    pub fn new(
        scene: &'a Scene,
        view: &'a View,
        style: &'a Style,
        opts: &'a SvgOptions,
    ) -> Result<DisplayListBuilder<'a>, Error> {
        Self::with_index(SceneIndex::new(scene), view, style, opts)
    }

    /// Builds another list using shared immutable lookups for the same Scene.
    pub fn with_index(
        index: SceneIndex<'a>,
        view: &'a View,
        style: &'a Style,
        opts: &'a SvgOptions,
    ) -> Result<Self, Error> {
        Ok(Self { b: Builder::new(index, view, style, opts)? })
    }

    /// Shares this builder's Scene index without copying its lookup vectors.
    pub fn index(&self) -> SceneIndex<'a> {
        SceneIndex { scene: self.b.scene, index: self.b.ix.clone() }
    }

    /// Does about `budget_items` items' worth of work (at least one unit) and
    /// reports progress.
    ///
    /// A unit is one list item built from a single Scene item (a Crossing's
    /// redraw, a Region, a mark), one Scene item of a per-Strand item (a
    /// Strand's body, kerb or run counts every Scene item it is made from), or
    /// formatting about eight path elements of path data; long paths are
    /// formatted across several steps. Per-Strand geometry (True-mode edges and
    /// kerb ends) is computed whole for one Strand at a time. On a 200×200 Grid
    /// a budget of a thousand or two makes slices of about a millisecond or two.
    pub fn step(&mut self, budget_items: usize) -> Progress {
        self.b.run(budget_items);
        self.b.progress()
    }

    /// Completes the list (hoisting, labels).
    pub fn finish(mut self) -> Result<DisplayList, Error> {
        if self.b.compact {
            return self.finish_editor().map(|l| l.to_display_list());
        }
        while !self.b.is_done() {
            self.b.run(usize::MAX);
        }
        self.b.finish()
    }
}

/// One emission pass of the builder. Passes run in order; a
/// pass creates its group when it starts and then emits one item per index.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    /// Region fills (Region colouring).
    Regions,
    /// The Construction layer.
    ConsLayer,
    /// Construction cell lines.
    CellLines,
    /// The Construction bands group, parent of the True passes that follow.
    Bands,
    /// Construction Dots.
    Dots,
    /// Construction Break bars.
    Breaks,
    /// Pivot hit discs (per Pivot, nothing drawn).
    PivotHits,
    /// The Strands layer, parent of the passes that follow.
    StrandsLayer,
    /// Painted kerb `k` (per Strand).
    PaintedKerb(usize),
    /// Painted DoubleLine separator (per Strand).
    PaintedSeparator,
    /// Painted bodies (per Strand).
    PaintedBody,
    /// Over redraw extension lookups (per Strand, nothing drawn).
    PaintedEnds,
    /// Extended over segments (per Crossing, nothing drawn).
    PaintedExtend,
    /// Release endpoint maps in bounded batches before the halo pass.
    PaintedDropEnds,
    /// Halos (per Crossing).
    PaintedHalo,
    /// Over kerb `k` redraws (per Crossing).
    PaintedOverKerb(usize),
    /// Over separator redraws (per Crossing).
    PaintedOverSeparator,
    /// Over body redraws (per Crossing).
    PaintedOverBody,
    /// Effects on the strands: bevel bands, 3D-look tones, Ribbon pattern (per Strand).
    PaintedEffects,
    /// Effects redrawn on the over redraws (per Crossing).
    PaintedOverEffects,
    /// Effects on the True bodies (per Strand).
    TrueEffects,
    /// True kerb `k` (per Strand).
    TrueKerb(usize),
    /// True kerb `k` square ends (per Strand).
    TrueKerbCaps(usize),
    /// True kerb `k` wedge ends (per Strand).
    TrueKerbEnds(usize),
    /// True separator over centreline runs (per Strand).
    TrueSeparatorRuns,
    /// True bodies (per Strand).
    TrueBody,
    /// True separator over ribbon edges (per Strand).
    TrueSeparatorEdges,
    /// Zoomorph glyphs: kerbs then body, one group per glyph (per Strand;
    /// `true`: with kerbs).
    Glyphs(bool),
    /// The Ornament: kerbs then body, one group (`true`: with kerbs).
    Ornament(bool),
    /// X-ray hidden passes (per Strand).
    Hidden(Hidden),
    /// Skeleton centrelines (per Strand).
    Skeleton(UnderGap, f64),
    /// Stencil preview.
    Preview,
    /// Fab-supplied items of a layer (per item).
    Extras(Layer),
}

/// What an op's index runs over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Over {
    Strands,
    Crossings,
    Regions,
    Pivots,
    Extras(Layer),
    One,
    Nothing,
}

impl Op {
    fn over(self) -> Over {
        match self {
            Op::Regions => Over::Regions,
            Op::ConsLayer | Op::Bands | Op::StrandsLayer => Over::Nothing,
            Op::CellLines | Op::Dots | Op::Breaks | Op::Preview | Op::Ornament(_) => Over::One,
            Op::PivotHits => Over::Pivots,
            Op::PaintedEnds
            | Op::PaintedDropEnds
            | Op::PaintedKerb(_)
            | Op::PaintedSeparator
            | Op::PaintedBody
            | Op::TrueKerb(_)
            | Op::TrueKerbCaps(_)
            | Op::TrueKerbEnds(_)
            | Op::TrueSeparatorRuns
            | Op::TrueBody
            | Op::TrueSeparatorEdges
            | Op::Hidden(_)
            | Op::Glyphs(_)
            | Op::PaintedEffects
            | Op::TrueEffects
            | Op::Skeleton(..) => Over::Strands,
            Op::PaintedExtend
            | Op::PaintedHalo
            | Op::PaintedOverKerb(_)
            | Op::PaintedOverSeparator
            | Op::PaintedOverBody
            | Op::PaintedOverEffects => Over::Crossings,
            Op::Extras(l) => Over::Extras(l),
        }
    }
}

/// Where a pushed path came from, for reusing its formatted data when the
/// same path is pushed again (kerb, separator and body passes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Src {
    /// A Scene item.
    Scene(usize),
    /// A Strand's chained run.
    Run(usize),
}

/// The paths a resumable chain ([`ChainJob`]) is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChainSrc {
    /// A Strand's OverSegment and UnderPiece items.
    Run(usize),
    /// A Strand's UnderHidden items.
    Hidden(usize),
    /// A Strand's True-mode ribbon edges.
    Edges(usize),
}

/// Per-Strand work of the current item that takes several steps on long Strands.
enum Work<'a> {
    CellLines(CellLinesJob),
    ConstructionPath {
        next: usize,
        primary: BezPath,
        secondary: BezPath,
    },
    Chain(ChainSrc, ChainJob, usize),
    Edges(usize, TrueEdgesJob<'a>),
    Kerb(usize, KerbJob),
    /// A Strand's OverSegment/UnderPiece items by start and end point.
    Ends(usize, usize, HashMap<Key, usize>, HashMap<Key, usize>),
}

/// Inputs fed to, or sub-paths merged by, a [`ChainJob`] per slice.
const WORK_CHUNK: usize = 4096;

/// Edges matched or kerb runs shaped per slice.
const EDGE_CHUNK: usize = 256;

/// A pushed item whose path data is still being formatted.
struct Pending {
    gi: usize,
    role: Role,
    id: Option<String>,
    /// The path as drawn (collinear vertices dropped).
    path: BezPath,
    paint: ResolvedPaint,
    hit: Option<HitTarget>,
    d: String,
    /// The next element to format.
    next: usize,
    /// Bounds in list coordinates without stroke padding, once known.
    raw: Option<Rect>,
    src: Option<Src>,
    /// Bounds of the elements formatted so far and the sub-path state after
    /// them (paths formatted in several slices).
    bb: Option<Rect>,
    state: (Point, Point),
}

/// Path elements formatted per slice.
const FMT_CHUNK: usize = 4096;

/// Formatting units per path element (see [`DisplayListBuilder::step`]).
const ELEMENTS_PER_UNIT: usize = 8;

struct Builder<'a> {
    scene: &'a Scene,
    view: &'a View,
    style: &'a Style,
    opts: &'a SvgOptions,
    ix: Arc<Index>,
    look: Look,
    colours: Vec<Rgba>,
    bg: Option<Rgba>,
    mode: DrawMode,
    bounds: Rect,
    offset: Vec2,
    warnings: Vec<Warning>,
    groups: Vec<Group>,
    items: Vec<DisplayItem>,
    hits: Vec<HitRegion>,
    layer_groups: BTreeMap<Layer, usize>,
    /// Join of Finished strand strokes ([`cusp_join`]).
    join: LineJoin,
    /// The passes, in order, and the cumulative work after each.
    ops: Vec<Op>,
    op_end: Vec<usize>,
    /// Current pass, its next index and its length (once started).
    cur: usize,
    i: usize,
    len: Option<usize>,
    /// Work done (in the units of `op_end`).
    done: usize,
    /// Per Strand: the Scene items it is made of, plus one.
    weight: Vec<usize>,
    /// Per-Strand work of the current item, and the work done so far (units).
    work: Option<Work<'a>>,
    work_units: usize,
    /// Pushed items not yet formatted, in push order.
    outbox: VecDeque<Pending>,
    /// Formatted paths by source, for repeated pushes.
    cache: BTreeMap<Src, (BezPath, String, Rect)>,
    hoist: Hoister,
    /// First fabrication item without a layer paint.
    fab_error: Option<Error>,
    /// Current layer group and pass group.
    lg: usize,
    gi: usize,
    /// Context of the True passes: parent group, grey override, decoration.
    tparent: usize,
    tgrey: Option<Rgba>,
    tdeco: bool,
    /// True passes draw ribbon bodies (else centreline runs).
    bodies: bool,
    /// Indices the current pass runs over (Extras).
    idx: Vec<usize>,
    /// Pre-chained centreline runs (OverSegment + UnderPiece) per strand.
    runs: Vec<Option<BezPath>>,
    /// True-mode ribbon edges per strand ([`TrueEdgesJob`]).
    edges: Vec<Option<Vec<TrueEdge>>>,
    /// Kerb paths of the current True kerb per strand.
    kp: Vec<Option<KerbEnds>>,
    /// Per strand: OverSegment/UnderPiece items by start and by end point.
    ends_by: Vec<(HashMap<Key, usize>, HashMap<Key, usize>)>,
    /// The last pass that reads `edges` (they are dropped there).
    edges_last: Option<Op>,
    /// Per Crossing: the over segment extended for kerbs and for the body.
    kerb_ext: Vec<Option<BezPath>>,
    ext: Vec<Option<BezPath>>,
    /// Surface effects and, per Crossing, the over redraw they follow.
    fx: Option<Fx>,
    fx_ext: Vec<Option<BezPath>>,
    reuse: Option<RenderReuse>,
    prepared: Vec<Option<Arc<PreparedCrossing>>>,
    compact: bool,
    compact_blocks: Vec<Arc<[crate::editor::CrossingBinding]>>,
    compact_passes: Vec<crate::editor::CrossingPass>,
    compact_pending: Vec<crate::editor::CrossingBinding>,
    compact_slots: Vec<Option<u32>>,
    compact_seen: Vec<bool>,
    compact_indices: Vec<u32>,
}

impl<'a> Builder<'a> {
    fn new(
        index: SceneIndex<'a>,
        view: &'a View,
        style: &'a Style,
        opts: &'a SvgOptions,
    ) -> Result<Builder<'a>, Error> {
        let SceneIndex { scene, index: ix } = index;
        if scene.items.is_empty() {
            return Err(Error::EmptyScene);
        }
        let not_applicable = Error::ViewNotApplicable { view: view.name(), purpose: scene.purpose };
        match view {
            View::Construction { .. } if scene.construction.is_none() => return Err(not_applicable),
            View::StencilPreview { .. } if !(ix.has(Role::Frame) && ix.has(Role::Window)) => {
                return Err(not_applicable);
            }
            View::XRay { .. } if !scene.crossings.is_empty() && !ix.has(Role::UnderHidden) => {
                return Err(Error::MissingRole { view: view.name(), role: Role::UnderHidden });
            }
            _ => {}
        }
        let bg = opts.background.resolve(style);
        let (colours, mut warnings) = resolve_colours(scene, &style.colouring, &style.palette);
        let look = Look::new(scene, style);

        // Bounds: the Scene's, plus fab items, the Frame and construction marks.
        let mut bounds = scene.bounds;
        if let Some(f) = scene.frame {
            bounds = bounds.union(f);
        }
        for &i in &ix.extras {
            bounds = bounds.union(bbox(&scene.items[i].path, Vec2::ZERO, 0.0));
        }
        if let (View::Construction { .. }, Some(c)) = (view, &scene.construction) {
            let pad = (0.04 * c.cell_mm).max(0.075) + 0.05;
            for p in c.primary_dots.iter().chain(&c.secondary_dots) {
                bounds = bounds.union(Rect::from_points(*p, *p).inflate(pad, pad));
            }
        }
        let offset = Vec2::new(-bounds.x0, -bounds.y0);
        let ns = scene.strands.len();
        let nc = scene.crossings.len();
        let weight = (0..ns)
            .map(|s| ix.segs[s].len() + ix.bodies[s].len() + ix.edges[s].len() + ix.hidden[s].len() + 1)
            .collect();

        let mut b = Builder {
            scene,
            view,
            style,
            opts,
            ix,
            look,
            colours,
            bg,
            mode: DrawMode::True,
            bounds,
            offset,
            warnings: Vec::new(),
            groups: Vec::new(),
            items: Vec::new(),
            hits: Vec::new(),
            layer_groups: BTreeMap::new(),
            join: cusp_join(style),
            ops: Vec::new(),
            op_end: Vec::new(),
            cur: 0,
            i: 0,
            len: None,
            done: 0,
            weight,
            work: None,
            work_units: 0,
            outbox: VecDeque::new(),
            cache: BTreeMap::new(),
            hoist: Hoister::new(opts.fabrication),
            fab_error: None,
            lg: 0,
            gi: 0,
            tparent: 0,
            tgrey: None,
            tdeco: false,
            bodies: false,
            idx: Vec::new(),
            runs: vec![None; ns],
            edges: Vec::new(),
            kp: Vec::new(),
            ends_by: Vec::new(),
            edges_last: None,
            kerb_ext: Vec::with_capacity(nc),
            ext: Vec::with_capacity(nc),
            fx: None,
            fx_ext: Vec::new(),
            reuse: None,
            prepared: Vec::new(),
            compact: false,
            compact_blocks: Vec::new(),
            compact_passes: Vec::new(),
            compact_pending: Vec::new(),
            compact_slots: Vec::new(),
            compact_seen: Vec::new(),
            compact_indices: Vec::new(),
        };
        if matches!(view, View::Finished { .. } | View::XRay { .. }) && !opts.fabrication && !b.look.line_art {
            b.fx = Fx::new(scene, style, cell_mm(scene, style));
        }
        b.mode = b.resolve_mode();
        if scene.detail == knotwork_geom::ScreenDetail::Painted
            && (scene.purpose != Purpose::Screen
                || scene.mode != knotwork_geom::GeometryMode::Painted
                || opts.fabrication
                || !style.effects.is_none()
                || !matches!(view, View::Skeleton { .. } | View::Construction { bands: false, .. })
                    && !(matches!(view, View::Finished { .. }) && b.mode == DrawMode::Painted))
        {
            return Err(Error::NeedsFullScene);
        }
        warnings.append(&mut b.warnings);
        b.warnings = warnings;
        b.contrast();
        b.bodies = b.ix.has(Role::RibbonBody) && !b.look.line_art;
        b.plan();
        Ok(b)
    }

    // ── mode and colours ────────────────────────────────────────────────

    fn paint_of(&self, p: Paint, strand: usize) -> Option<Rgba> {
        match p {
            Paint::Colour(c) => Some(c),
            Paint::Background => self.bg,
            Paint::Strand => self.colours.get(strand).copied(),
        }
    }

    /// [`Self::paint_of`] for an item that belongs to no Strand (the Ornament):
    /// `Paint::Strand` has no Strand to take a colour from, so it is black.
    fn paint_unowned(&self, p: Paint) -> Option<Rgba> {
        match p {
            Paint::Strand => Some(BLACK),
            p => self.paint_of(p, 0),
        }
    }

    /// The Skeleton view's line width, `None` in every other view.
    fn skeleton_width(&self) -> Option<f64> {
        match self.view {
            View::Skeleton { width_mm, .. } => {
                Some(if width_mm.is_finite() && *width_mm > 0.0 { *width_mm } else { 0.35 })
            }
            _ => None,
        }
    }

    /// The kerbs stroked along `path`, outermost first, each at twice its
    /// cumulative width so that half shows beyond the body: a glyph's edge
    /// or the Ornament's band. `strand` resolves `Paint::Strand`.
    fn push_kerbs(&mut self, gi: usize, role: Role, path: &BezPath, strand: Option<usize>) {
        for k in (0..self.look.kerbs.len()).rev() {
            let cum = self.look.cum(k);
            let paint = self.look.kerbs[k].1;
            let c = match strand {
                Some(s) => self.paint_of(paint, s),
                None => self.paint_unowned(paint),
            };
            let Some(c) = c else { continue };
            let mut p = stroke(c, 2.0 * cum, LineCap::Butt);
            p.linejoin = LineJoin::Round;
            self.push(gi, role, None, path, p, None);
        }
    }

    /// Why Painted would lie, if it would.
    fn force_reason(&self) -> Option<String> {
        if self.opts.fabrication {
            return Some("fabrication output has no background to paint halos with".to_string());
        }
        match self.bg {
            None => return Some("transparent background".to_string()),
            Some(c) if !c.is_opaque() => return Some("translucent background".to_string()),
            _ => {}
        }
        if self.colours.iter().any(|c| !c.is_opaque()) {
            return Some("translucent strand colours".to_string());
        }
        let n = self.colours.len();
        if self.look.kerbs.iter().any(|(_, p)| (0..n).any(|s| self.paint_of(*p, s).is_some_and(|c| !c.is_opaque()))) {
            return Some("translucent kerb colours".to_string());
        }
        if matches!(self.style.colouring, Colouring::Region { .. }) {
            return Some("region colouring".to_string());
        }
        if let Some(fx) = &self.fx {
            if fx.region.is_some() {
                return Some("region pattern".to_string());
            }
            if fx.ribbon.is_some_and(|c| !c.is_opaque()) {
                return Some("translucent pattern ink".to_string());
            }
        }
        if !self.scene.purpose.allows_painted() {
            return Some(format!("the {:?} purpose needs true geometry", self.scene.purpose));
        }
        if self.scene.mode == knotwork_geom::GeometryMode::True {
            return Some("the Scene carries true geometry".to_string());
        }
        None
    }

    fn resolve_mode(&mut self) -> DrawMode {
        match self.view {
            View::Finished { mode } => match (mode, self.force_reason()) {
                (DrawMode::Auto, None) | (DrawMode::Painted, None) => DrawMode::Painted,
                (DrawMode::Painted, Some(reason)) => {
                    self.warnings.push(Warning::ModeForced { reason });
                    DrawMode::True
                }
                _ => DrawMode::True,
            },
            _ => DrawMode::True,
        }
    }

    fn contrast(&mut self) {
        if !matches!(self.view, View::Finished { .. } | View::XRay { .. }) {
            return;
        }
        let Some(bg) = self.bg.filter(|c| c.is_opaque()) else { return };
        let n = self.colours.len();
        // What meets the background: the outermost kerb if any, else the body.
        let edge: Vec<Rgba> = match self.look.kerbs.last() {
            Some((_, p)) => (0..n).filter_map(|s| self.paint_of(*p, s)).collect(),
            None => self.colours.clone(),
        };
        let mut w = check_contrast(&edge, bg, 3.0);
        if matches!(self.style.colouring, Colouring::PerBraid) {
            w.extend(check_crossing_contrast(self.scene, &self.colours, 3.0));
        }
        self.warnings.extend(w);
    }

    // ── plan and stepping ───────────────────────────────────────────────

    /// The passes of every layer in emission order, with their work.
    fn plan(&mut self) {
        let mut ops = Vec::new();
        for layer in LAYERS {
            match (layer, self.view) {
                (Layer::Regions, View::Finished { .. } | View::XRay { .. }) => ops.push(Op::Regions),
                (Layer::Construction, View::Construction { dots, breaks, bands, cell_lines, .. }) => {
                    if self.scene.construction.is_some() {
                        ops.push(Op::ConsLayer);
                        if *cell_lines {
                            ops.push(Op::CellLines);
                        }
                        if *bands {
                            ops.push(Op::Bands);
                            self.true_ops(false, &mut ops);
                        }
                        if *dots {
                            ops.push(Op::Dots);
                        }
                        if *breaks {
                            ops.push(Op::Breaks);
                        }
                        ops.push(Op::PivotHits);
                    }
                }
                (Layer::Strands, View::Finished { .. } | View::XRay { .. }) => {
                    ops.push(Op::StrandsLayer);
                    if self.mode == DrawMode::Painted {
                        let nk = self.look.kerbs.len();
                        let sep = self.look.separator.is_some();
                        ops.extend((0..nk).rev().map(Op::PaintedKerb));
                        if sep {
                            ops.push(Op::PaintedSeparator);
                        }
                        ops.push(Op::PaintedBody);
                        let fx = self.fx.as_ref().is_some_and(Fx::on_ribbons);
                        if fx {
                            ops.push(Op::PaintedEffects);
                        }
                        ops.extend([Op::PaintedEnds, Op::PaintedExtend, Op::PaintedDropEnds, Op::PaintedHalo]);
                        ops.extend((0..nk).rev().map(Op::PaintedOverKerb));
                        if sep {
                            ops.push(Op::PaintedOverSeparator);
                        }
                        ops.push(Op::PaintedOverBody);
                        if fx {
                            ops.push(Op::PaintedOverEffects);
                        }
                    } else {
                        self.true_ops(!self.opts.fabrication, &mut ops);
                    }
                    ops.push(Op::Glyphs(!self.opts.fabrication));
                    ops.push(Op::Ornament(!self.opts.fabrication));
                    if let View::XRay { hidden } = self.view {
                        ops.push(Op::Hidden(*hidden));
                    }
                }
                (Layer::Strands, View::Skeleton { under_gap, width_mm }) => {
                    ops.push(Op::Skeleton(*under_gap, *width_mm));
                    ops.push(Op::Glyphs(false));
                    ops.push(Op::Ornament(false));
                }
                (Layer::Preview, View::StencilPreview { .. }) => ops.push(Op::Preview),
                _ => {}
            }
            ops.push(Op::Extras(layer));
        }
        let strands: usize = self.weight.iter().sum();
        let mut acc = 0;
        self.op_end = ops
            .iter()
            .map(|op| {
                acc += match op.over() {
                    Over::Strands => strands,
                    Over::Crossings => self.scene.crossings.len(),
                    Over::Regions => self.ix.regions.len(),
                    Over::Pivots => self.scene.construction.as_ref().map_or(0, |c| c.pivots.len()),
                    Over::Extras(l) => self.ix.extras.iter().filter(|&&i| self.scene.items[i].layer == l).count(),
                    Over::One => 1,
                    Over::Nothing => 0,
                };
                acc
            })
            .collect();
        self.edges_last = ops.iter().rev().copied().find(|op| matches!(op, Op::TrueKerb(_) | Op::TrueSeparatorEdges));
        self.ops = ops;
    }

    /// The True passes: kerbs as strokes of the trimmed edges, then
    /// bodies. `deco` draws kerbs and separators.
    fn true_ops(&self, deco: bool, ops: &mut Vec<Op>) {
        let nk = if deco { self.look.kerbs.len() } else { 0 };
        let sep = deco && self.look.separator.is_some();
        let bodies = self.ix.has(Role::RibbonBody) && !self.look.line_art;
        for k in (0..nk).rev() {
            ops.push(Op::TrueKerb(k));
            if bodies {
                ops.extend([Op::TrueKerbCaps(k), Op::TrueKerbEnds(k)]);
            }
        }
        if sep && !bodies {
            ops.push(Op::TrueSeparatorRuns);
        }
        ops.push(Op::TrueBody);
        if deco && self.fx.as_ref().is_some_and(Fx::on_ribbons) {
            ops.push(Op::TrueEffects);
        }
        if sep && bodies {
            ops.push(Op::TrueSeparatorEdges);
        }
    }

    fn is_done(&self) -> bool {
        self.cur >= self.ops.len() && self.outbox.is_empty()
    }

    fn progress(&self) -> Progress {
        let total = self.op_end.last().copied().unwrap_or(0) + 1;
        let done = if self.is_done() { total } else { self.done.min(total - 1) };
        Progress { done, total }
    }

    /// Works until about `budget` units are spent or everything is done.
    fn run(&mut self, budget: usize) {
        // Representation selection happens after construction. Reserve only at
        // the first step, so compact lists never allocate an unused flat vector.
        if self.cur == 0 && self.items.capacity() == 0 && self.mode == DrawMode::Painted {
            let passes = 2 + self.look.kerbs.len() + usize::from(self.look.separator.is_some());
            let count = self.scene.strands.len() + if self.compact { 0 } else { self.scene.crossings.len() };
            self.items.reserve(count.saturating_mul(passes));
        }
        let budget = budget.max(1);
        let mut spent = 0;
        while spent < budget && !self.is_done() {
            if !self.outbox.is_empty() {
                spent += self.format_some();
                continue;
            }
            let op = self.ops[self.cur];
            let len = match self.len {
                Some(n) => n,
                None => {
                    let n = if self.start(op) { self.op_len(op) } else { 0 };
                    self.len = Some(n);
                    n
                }
            };
            if self.i < len {
                let w = match op.over() {
                    Over::Strands => self.weight.get(self.i).copied().unwrap_or(1),
                    _ => 1,
                };
                let before = self.work_units;
                if self.item(op, self.i) {
                    self.i += 1;
                    self.done += w;
                    spent += w;
                } else {
                    spent += (self.work_units - before).max(1);
                }
            }
            if self.i >= len {
                self.done = self.op_end[self.cur];
                self.cur += 1;
                self.i = 0;
                self.len = None;
            }
        }
    }

    fn op_len(&self, op: Op) -> usize {
        match op.over() {
            Over::Strands => self.scene.strands.len(),
            Over::Crossings => self.scene.crossings.len(),
            Over::Regions => self.ix.regions.len(),
            Over::Pivots => self.scene.construction.as_ref().map_or(0, |c| c.pivots.len()),
            Over::Extras(_) => self.idx.len(),
            Over::One => 1,
            Over::Nothing => 0,
        }
    }

    /// Starts a pass: creates its groups; false when it draws nothing.
    fn start(&mut self, op: Op) -> bool {
        let pass = |s: &mut Self, parent: usize, id: String| {
            s.gi = s.group(parent, id, GroupKind::Pass, None);
        };
        let (lg, tp) = (self.lg, self.tparent);
        match op {
            Op::Regions => {
                let pattern = self.fx.as_ref().is_some_and(|f| f.region.is_some());
                if !matches!(self.style.colouring, Colouring::Region { .. }) && !pattern {
                    return false;
                }
                if self.ix.regions.is_empty() {
                    self.warnings.push(Warning::NoRegionGeometry);
                    return false;
                }
                self.lg = self.layer_group(Layer::Regions);
            }
            Op::ConsLayer => self.lg = self.layer_group(Layer::Construction),
            Op::CellLines => pass(self, lg, "cell-lines".to_string()),
            Op::Bands => {
                let View::Construction { grey_k: k, .. } = *self.view else { return false };
                pass(self, lg, "bands".to_string());
                (self.tparent, self.tgrey, self.tdeco) = (self.gi, Some(grey_k(f64::from(k)).opaque()), false);
            }
            Op::Dots => pass(self, lg, "dots".to_string()),
            Op::Breaks => pass(self, lg, "breaks".to_string()),
            Op::PivotHits | Op::Preview => {}
            Op::Skeleton(..) => self.lg = self.layer_group(Layer::Strands),
            Op::StrandsLayer => {
                self.lg = self.layer_group(Layer::Strands);
                (self.tparent, self.tgrey, self.tdeco) = (self.lg, None, !self.opts.fabrication);
            }
            Op::PaintedKerb(k) => pass(self, lg, format!("pass-kerb-{}", k + 1)),
            Op::PaintedSeparator => pass(self, lg, "pass-separator".to_string()),
            Op::PaintedBody => pass(self, lg, "pass-body".to_string()),
            Op::PaintedEnds | Op::PaintedExtend | Op::PaintedDropEnds => {}
            Op::PaintedHalo => {
                self.ends_by = Vec::new();
                pass(self, lg, "pass-over-halo".to_string());
            }
            Op::PaintedOverKerb(k) => pass(self, lg, format!("pass-over-kerb-{}", k + 1)),
            Op::PaintedOverSeparator => pass(self, lg, "pass-over-separator".to_string()),
            Op::PaintedOverBody => {
                if self.fx.is_some() {
                    self.fx_ext = (0..self.scene.crossings.len()).map(|_| None).collect();
                }
                pass(self, lg, "pass-over-body".to_string());
            }
            Op::PaintedEffects => pass(self, lg, "pass-shade".to_string()),
            Op::PaintedOverEffects => pass(self, lg, "pass-over-shade".to_string()),
            Op::TrueEffects => pass(self, tp, "pass-shade".to_string()),
            Op::TrueKerb(k) => {
                pass(self, tp, format!("pass-kerb-{}", k + 1));
                self.kp = (0..self.scene.strands.len()).map(|_| None).collect();
            }
            Op::TrueKerbCaps(k) => {
                if !self.kp.iter().flatten().any(|p| !p.caps.elements().is_empty()) {
                    return false;
                }
                pass(self, tp, format!("pass-kerb-{}-caps", k + 1));
            }
            Op::TrueKerbEnds(k) => {
                if !self.kp.iter().flatten().any(|p| !p.wedges.elements().is_empty()) {
                    return false;
                }
                pass(self, tp, format!("pass-kerb-{}-ends", k + 1));
            }
            Op::TrueSeparatorRuns | Op::TrueSeparatorEdges => pass(self, tp, "pass-separator".to_string()),
            Op::TrueBody => pass(self, tp, "pass-body".to_string()),
            Op::Hidden(_) => pass(self, lg, "pass-hidden".to_string()),
            Op::Glyphs(_) => {
                if self.ix.glyphs.iter().all(Vec::is_empty) {
                    return false;
                }
                pass(self, lg, "pass-glyphs".to_string());
            }
            Op::Ornament(_) => {
                if self.ix.ornaments.is_empty() {
                    return false;
                }
                pass(self, lg, "pass-ornament".to_string());
            }
            Op::Extras(layer) => {
                let scene = self.scene;
                let preview = matches!(self.view, View::StencilPreview { .. });
                self.idx = self
                    .ix
                    .extras
                    .iter()
                    .copied()
                    .filter(|&i| scene.items[i].layer == layer)
                    .filter(|&i| !(preview && scene.items[i].role != Role::Mark))
                    .collect();
                if self.idx.is_empty() {
                    return false;
                }
                self.lg = self.layer_group(layer);
            }
        }
        true
    }

    /// Emits item `i` of a pass, then releases what no later pass reads;
    /// false when the item needs more steps (long Strands).
    fn compact_item(&mut self, op: Op, i: usize) {
        let kind = match op {
            Op::PaintedHalo => 0,
            Op::PaintedOverKerb(_) => 1,
            _ => 2,
        };
        if i == 0 {
            let paints = (0..self.scene.strands.len())
                .map(|s| match op {
                    Op::PaintedHalo => self.sj(
                        self.bg.unwrap_or(Rgba::WHITE),
                        self.look.w + 2.0 * self.look.o() + 2.0 * self.look.g,
                        LineCap::Butt,
                    ),
                    Op::PaintedOverKerb(k) => self.sj(
                        self.paint_of(self.look.kerbs[k].1, s).unwrap(),
                        self.look.w + 2.0 * self.look.cum(k),
                        LineCap::Butt,
                    ),
                    _ => self.sj(self.colours[s], self.painted_body_width(), LineCap::Butt),
                })
                .collect();
            let start = self.compact_passes.last().map_or(self.items.len(), |p| p.start + p.indices.len());
            self.compact_passes.push(crate::editor::CrossingPass {
                start,
                group: self.gi,
                kind,
                paints,
                indices: Default::default(),
            });
            self.compact_seen = vec![false; self.scene.strands.len()];
        }
        if kind == 0 {
            let slot = self.prepared[i].as_ref().map(|geometry| {
                let slot = (self.compact_blocks.len() * 256 + self.compact_pending.len()) as u32;
                self.compact_pending.push(crate::editor::CrossingBinding {
                    geometry: geometry.clone(),
                    crossing: i as u32,
                    over: self.scene.crossings[i].over as usize,
                });
                if self.compact_pending.len() == 256 {
                    self.compact_blocks.push(core::mem::take(&mut self.compact_pending).into());
                }
                slot
            });
            self.compact_slots.push(slot);
            if i + 1 == self.scene.crossings.len() && !self.compact_pending.is_empty() {
                self.compact_blocks.push(core::mem::take(&mut self.compact_pending).into());
            }
        }
        if let Some(slot) = self.compact_slots[i] {
            let binding =
                &self.compact_blocks.get(slot as usize / 256).map_or(self.compact_pending.as_slice(), |b| b.as_ref())
                    [slot as usize % 256];
            if binding.geometry.path(kind).drawable {
                let pass = self.compact_passes.last_mut().unwrap();
                self.compact_indices.push(slot);
                if !self.compact_seen[binding.over] {
                    self.hoist.add_projected(self.gi, &pass.paints[binding.over]);
                    self.compact_seen[binding.over] = true;
                }
            }
        }
        if kind == 2 {
            self.prepared[i] = None;
        }
        if i + 1 == self.scene.crossings.len() {
            self.compact_passes.last_mut().unwrap().indices = core::mem::take(&mut self.compact_indices).into();
        }
    }

    fn item(&mut self, op: Op, i: usize) -> bool {
        if self.compact && matches!(op, Op::PaintedHalo | Op::PaintedOverKerb(_) | Op::PaintedOverBody) {
            self.compact_item(op, i);
            return true;
        }
        if !self.emit(op, i) {
            return false;
        }
        if Some(op) == self.edges_last
            && let Some(e) = self.edges.get_mut(i)
        {
            *e = None;
        }
        true
    }

    fn emit(&mut self, op: Op, i: usize) -> bool {
        let scene = self.scene;
        let (w, g, o) = (self.look.w, self.look.g, self.look.o());
        let (lg, gi) = (self.lg, self.gi);
        match op {
            Op::Regions => {
                let idx = self.ix.regions[i];
                let r = scene.items[idx].prov.piece;
                let info = scene.regions.get(r as usize);
                if info.is_some_and(|x| x.outer) {
                    return true;
                }
                let hit = Some(HitTarget::Region(r));
                if let Colouring::Region { a, b, .. } = self.style.colouring {
                    let c = if info.is_some_and(|x| x.parity) { a } else { b };
                    let paint = fill(c, FillRule::NonZero);
                    self.push(lg, Role::RegionFill, Some(format!("region-{r}")), &scene.items[idx].path, paint, hit);
                }
                if let Some(ink) = self.fx.as_ref().and_then(|f| f.region) {
                    let mut paint = fill(ink, FillRule::NonZero);
                    paint.pattern = Some(REGION_PATTERN_ID.to_string());
                    self.push(lg, Role::RegionFill, None, &scene.items[idx].path, paint, None);
                }
            }
            Op::CellLines => {
                let Some(c) = &scene.construction else { return true };
                let mut job = match self.work.take() {
                    Some(Work::CellLines(job)) => job,
                    _ => CellLinesJob::default(),
                };
                self.work_units += EDGE_CHUNK;
                if !job.step(&c.secondary_dots, c.cell_mm) {
                    self.work = Some(Work::CellLines(job));
                    return false;
                }
                let p = job.path;
                self.push_owned(gi, Role::Mark, None, p, stroke(grey_k(10.0).opaque(), 0.15, LineCap::Butt), None);
            }
            Op::Dots => {
                let Some(c) = &scene.construction else { return true };
                let cell = c.cell_mm;
                let (next, mut primary, mut secondary) = match self.work.take() {
                    Some(Work::ConstructionPath { next, primary, secondary }) => (next, primary, secondary),
                    _ => (0, BezPath::new(), BezPath::new()),
                };
                let n = c.primary_dots.len() + c.secondary_dots.len();
                let end = (next + EDGE_CHUNK).min(n);
                for i in next..end {
                    if i < c.primary_dots.len() {
                        circle(&mut primary, c.primary_dots[i], 0.04 * cell);
                    } else {
                        circle(&mut secondary, c.secondary_dots[i - c.primary_dots.len()], 0.03 * cell);
                    }
                }
                self.work_units += end - next;
                if end < n {
                    self.work = Some(Work::ConstructionPath { next: end, primary, secondary });
                    return false;
                }
                self.push_owned(gi, Role::Mark, None, primary, fill(BLACK, FillRule::NonZero), None);
                self.push_owned(gi, Role::Mark, None, secondary, stroke(BLACK, 0.15, LineCap::Butt), None);
            }
            Op::Breaks => {
                let Some(c) = &scene.construction else { return true };
                let h = 0.25 * c.cell_mm;
                let (next, mut p) = match self.work.take() {
                    Some(Work::ConstructionPath { next, primary, .. }) => (next, primary),
                    _ => (0, BezPath::new()),
                };
                let end = (next + EDGE_CHUNK).min(c.pivots.len());
                for pv in &c.pivots[next..end] {
                    let (dx, dy) = match pv.brk {
                        Break::None => continue,
                        Break::Horizontal => (h, 0.0),
                        Break::Vertical => (0.0, h),
                    };
                    p.move_to((pv.at.x - dx, pv.at.y - dy));
                    p.line_to((pv.at.x + dx, pv.at.y + dy));
                }
                self.work_units += end - next;
                if end < c.pivots.len() {
                    self.work = Some(Work::ConstructionPath { next: end, primary: p, secondary: BezPath::new() });
                    return false;
                }
                self.push_owned(gi, Role::Mark, None, p, stroke(BLACK, 0.3, LineCap::Butt), None);
            }
            Op::PivotHits => {
                let Some(c) = &scene.construction else { return true };
                let pv = &c.pivots[i];
                self.hits.push(HitRegion {
                    target: HitTarget::Pivot { x: pv.x, y: pv.y },
                    shape: HitShape::Disc { centre: pv.at + self.offset, r: 0.25 * c.cell_mm },
                });
            }
            Op::PaintedKerb(k) => {
                let s = i;
                let paint = self.look.kerbs[k].1;
                let cum = self.look.cum(k);
                let width = w + 2.0 * cum;
                if let (Some(ci), Some(c)) = (self.ix.centreline[s], self.paint_of(paint, s)) {
                    if let Some(p) = self.var_outline(s, self.path(ci), 0.0, cum) {
                        self.push_owned(gi, Role::Centreline, None, p, fill(c, FillRule::NonZero), None);
                    } else {
                        let p = self.sj(c, width, self.cap(s));
                        self.push_src(gi, Role::Centreline, None, Src::Scene(ci), p, None, false);
                    }
                }
            }
            Op::PaintedSeparator => {
                let s = i;
                let Some((sw, sp)) = self.look.separator else { return true };
                if let (Some(ci), Some(c)) = (self.ix.centreline[s], self.paint_of(sp, s)) {
                    if let Some(p) = self.var_outline(s, self.path(ci), 0.0, 0.5 * sw) {
                        self.push_owned(gi, Role::Centreline, None, p, fill(c, FillRule::NonZero), None);
                    } else {
                        let p = self.sj(c, w + sw, self.cap(s));
                        self.push_src(gi, Role::Centreline, None, Src::Scene(ci), p, None, false);
                    }
                }
            }
            Op::PaintedBody => {
                let s = i;
                let Some(ci) = self.ix.centreline[s] else { return true };
                let sg = self.strand_group(gi, s);
                let hit = Some(HitTarget::Strand(s as u32));
                let inset = 0.5 * (w - self.painted_body_width());
                if let Some(p) = self.var_outline(s, self.path(ci), 0.0, -inset) {
                    self.push_owned(sg, Role::Centreline, None, p, fill(self.colours[s], FillRule::NonZero), hit);
                } else {
                    let paint = self.sj(self.colours[s], self.painted_body_width(), self.cap(s));
                    self.push_src(sg, Role::Centreline, None, Src::Scene(ci), paint, hit, true);
                }
            }
            Op::PaintedEnds => {
                let (next, mut st, mut en) = match self.work.take() {
                    Some(Work::Ends(t, next, st, en)) if t == i => (next, st, en),
                    // Reserve once: growing the table halfway through a long
                    // Strand would rehash all earlier endpoints in one step.
                    _ => {
                        let n = self.ix.segs[i].len();
                        (0, HashMap::with_capacity(n), HashMap::with_capacity(n))
                    }
                };
                let segs = &self.ix.segs[i];
                let end = segs.len().min(next + WORK_CHUNK);
                for &j in &segs[next..end] {
                    if let Some((a, b)) = ends(&scene.items[j].path) {
                        st.entry(key(a)).or_insert(j);
                        en.entry(key(b)).or_insert(j);
                    }
                }
                self.work_units += end - next;
                if end < segs.len() {
                    self.work = Some(Work::Ends(i, end, st, en));
                    return false;
                }
                self.ends_by.push((st, en));
            }
            Op::PaintedExtend => self.extend_over(i),
            Op::PaintedDropEnds => {
                let (start, end) = &mut self.ends_by[i];
                // Keys and values have no destructors. Releasing the two flat
                // tables does not walk and free a tree node per endpoint.
                *start = HashMap::new();
                *end = HashMap::new();
            }
            Op::PaintedHalo => {
                if let Some(j) = self.ix.over[i] {
                    // Sized by the over Pass's local Width, as geom's True trim.
                    let wl = scene.crossings[i].over_width_mm;
                    let wl = if wl.is_finite() && wl > 0.0 { wl } else { w };
                    let paint = self.sj(self.bg.unwrap_or(Rgba::WHITE), wl + 2.0 * o + 2.0 * g, LineCap::Butt);
                    if let Some(p) = self.prepared.get(i).and_then(Option::as_ref).cloned() {
                        self.push_prepared(gi, None, &p.halo, paint, None);
                    } else {
                        self.push(gi, Role::OverSegment, None, self.path(j), paint, None);
                    }
                }
            }
            Op::PaintedOverKerb(k) => {
                let paint = self.look.kerbs[k].1;
                let cum = self.look.cum(k);
                let width = w + 2.0 * cum;
                let over = scene.crossings[i].over as usize;
                let Some(col) = self.paint_of(paint, over) else { return true };
                if let Some(p) = self.prepared.get(i).and_then(Option::as_ref).cloned() {
                    self.push_prepared(gi, None, &p.kerb, self.sj(col, width, LineCap::Butt), None);
                    return true;
                }
                if let Some(p) = self.kerb_ext[i].take() {
                    let s0 = self.over_s0(i, &p);
                    if let Some(v) = self.var_outline(over, &p, s0, cum) {
                        self.push_owned(gi, Role::OverSegment, None, v, fill(col, FillRule::NonZero), None);
                    } else {
                        let pt = self.sj(col, width, LineCap::Butt);
                        self.push(gi, Role::OverSegment, None, &p, pt, None);
                    }
                    self.kerb_ext[i] = Some(p);
                }
            }
            Op::PaintedOverSeparator => {
                let Some((sw, sp)) = self.look.separator else { return true };
                let over = scene.crossings[i].over as usize;
                let Some(col) = self.paint_of(sp, over) else { return true };
                if let Some(p) = self.prepared.get(i).and_then(Option::as_ref).cloned() {
                    self.push_prepared(gi, None, &p.kerb, self.sj(col, w + sw, LineCap::Butt), None);
                    return true;
                }
                if let Some(p) = self.kerb_ext[i].take() {
                    let s0 = self.over_s0(i, &p);
                    if let Some(v) = self.var_outline(over, &p, s0, 0.5 * sw) {
                        self.push_owned(gi, Role::OverSegment, None, v, fill(col, FillRule::NonZero), None);
                    } else {
                        let pt = self.sj(col, w + sw, LineCap::Butt);
                        self.push(gi, Role::OverSegment, None, &p, pt, None);
                    }
                    self.kerb_ext[i] = Some(p);
                }
            }
            Op::PaintedOverBody => {
                let over = scene.crossings[i].over as usize;
                // The last pass over this Crossing: release its kerb redraw path.
                self.kerb_ext[i] = None;
                let Some(col) = self.colours.get(over).copied() else { return true };
                if let Some(p) = self.prepared.get_mut(i).and_then(Option::take) {
                    self.push_prepared(
                        gi,
                        Some(format!("crossing-{i}")),
                        &p.body,
                        self.sj(col, self.painted_body_width(), LineCap::Butt),
                        Some(HitTarget::Crossing(i as u32)),
                    );
                    return true;
                }
                if let Some(p) = self.ext[i].take() {
                    let hit = Some(HitTarget::Crossing(i as u32));
                    let id = Some(format!("crossing-{i}"));
                    let inset = 0.5 * (w - self.painted_body_width());
                    let s0 = self.over_s0(i, &p);
                    if let Some(v) = self.var_outline(over, &p, s0, -inset) {
                        self.push_owned(gi, Role::OverSegment, id, v, fill(col, FillRule::NonZero), hit);
                    } else {
                        let paint = self.sj(col, self.painted_body_width(), LineCap::Butt);
                        if let Some(slot) = self.fx_ext.get_mut(i) {
                            *slot = Some(p.clone());
                        }
                        self.push_owned(gi, Role::OverSegment, id, p, paint, hit);
                    }
                }
            }
            Op::PaintedEffects => {
                let s = i;
                let Some(ci) = self.ix.centreline[s] else { return true };
                if self.scene.strands.get(s).is_some_and(|x| x.width.is_some()) {
                    return true;
                }
                let cap = if self.fx.as_ref().is_some_and(|f| f.levels > 0) { LineCap::Butt } else { self.cap(s) };
                self.effects(gi, Role::Centreline, s, self.path(ci), cap, None);
            }
            Op::PaintedOverEffects => {
                let over = scene.crossings[i].over as usize;
                if self.scene.strands.get(over).is_some_and(|x| x.width.is_some()) {
                    return true;
                }
                if let Some(p) = self.fx_ext.get_mut(i).and_then(Option::take) {
                    self.effects(gi, Role::OverSegment, over, &p, LineCap::Butt, None);
                }
            }
            Op::TrueEffects => {
                let s = i;
                if !self.run_ready(s) {
                    return false;
                }
                let run = self.runs[s].take().unwrap_or_default();
                let bodies = if self.bodies { Some(self.concat(&self.ix.bodies[s])) } else { None };
                self.effects(gi, Role::UnderPiece, s, &run, LineCap::Butt, bodies);
            }
            Op::TrueKerb(k) => {
                let s = i;
                let cum = self.look.cum(k);
                let paint = self.look.kerbs[k].1;
                if !self.bodies {
                    if let Some(c) = self.paint_of(paint, s) {
                        if !self.run_ready(s) {
                            return false;
                        }
                        let p = self.sj(c, w + 2.0 * cum, LineCap::Butt);
                        self.push_src(gi, Role::UnderPiece, None, Src::Run(s), p, None, false);
                    }
                    return true;
                }
                let Some((kerbs, ends)) = self.kerb_step(s, cum) else { return false };
                if let Some(c) = self.paint_of(paint, s) {
                    let p = self.sj(c, 2.0 * cum, LineCap::Butt);
                    self.push_owned(gi, Role::RibbonEdge, None, kerbs, p, None);
                }
                self.kp[s] = Some(ends);
            }
            Op::TrueKerbCaps(k) => {
                let s = i;
                let cum = self.look.cum(k);
                let Some(c) = self.paint_of(self.look.kerbs[k].1, s) else { return true };
                if let Some(kp) = self.kp[s].take() {
                    let p = self.sj(c, KerbEnds::cap_width(cum), LineCap::Butt);
                    self.push(gi, Role::RibbonEdge, None, &kp.caps, p, None);
                    self.kp[s] = Some(kp);
                }
            }
            Op::TrueKerbEnds(k) => {
                let s = i;
                let Some(c) = self.paint_of(self.look.kerbs[k].1, s) else { return true };
                if let Some(kp) = self.kp[s].take() {
                    self.push(gi, Role::RibbonEdge, None, &kp.wedges, fill(c, FillRule::NonZero), None);
                }
            }
            Op::TrueSeparatorRuns => {
                let s = i;
                let Some((sw, sp)) = self.look.separator.filter(|_| self.tdeco) else { return true };
                if let Some(c) = self.paint_of(sp, s) {
                    if !self.run_ready(s) {
                        return false;
                    }
                    let p = self.sj(c, w + sw, LineCap::Butt);
                    self.push_src(gi, Role::UnderPiece, None, Src::Run(s), p, None, false);
                }
            }
            Op::TrueBody => {
                let s = i;
                if !self.bodies && !self.run_ready(s) {
                    return false;
                }
                let sg = self.strand_group(gi, s);
                let c = self.tgrey.unwrap_or(self.colours[s]);
                let hit = Some(HitTarget::Strand(s as u32));
                if self.bodies {
                    let p = self.concat(&self.ix.bodies[s]);
                    self.push_owned(sg, Role::RibbonBody, None, p, fill(c, FillRule::NonZero), hit);
                } else {
                    let bw = match self.look.separator.filter(|_| self.tdeco) {
                        Some((sw, _)) => (w - sw).max(0.0),
                        None => w,
                    };
                    let p = self.sj(c, bw, LineCap::Butt);
                    self.push_src(sg, Role::UnderPiece, None, Src::Run(s), p, hit, true);
                    if !(self.tdeco && self.fx.as_ref().is_some_and(Fx::on_ribbons)) {
                        self.runs[s] = None;
                    }
                }
            }
            Op::TrueSeparatorEdges => {
                let s = i;
                let Some((sw, sp)) = self.look.separator.filter(|_| self.tdeco) else { return true };
                if let Some(c) = self.paint_of(sp, s) {
                    if !self.edges_ready(s) {
                        return false;
                    }
                    let Some(p) = self.chain_step(ChainSrc::Edges(s)) else { return false };
                    self.push_owned(gi, Role::RibbonEdge, None, p, self.sj(c, sw, LineCap::Butt), None);
                }
            }
            Op::Hidden(hidden) => {
                let s = i;
                if self.ix.hidden[s].is_empty() {
                    return true;
                }
                let Some(p) = self.chain_step(ChainSrc::Hidden(s)) else { return false };
                let base = self.colours[s];
                // The innermost kerb: its width and colour for this Strand.
                let kerb = self.look.kerbs.first().map(|k| k.0).filter(|o| *o > 0.0);
                let kerb_colour =
                    self.look.kerbs.first().and_then(|k| self.paint_of(k.1, s)).filter(|c| c.3 > 0).unwrap_or(BLACK);
                // The edges sit on the kerb's centre line (w/2 + o/2), where the
                // visible outline runs, so a hidden edge continues the solid one.
                let edge_off = 0.5 * w + 0.5 * kerb.unwrap_or(0.0);
                if let Some(a) = hidden.translucent() {
                    // The hidden Ribbon's body see-through: the trimmed-away
                    // bodies where the Scene has them (True mode; their ends
                    // meet the visible parts' cuts), else the hidden centreline
                    // stroked at the Width (Painted Scenes). No kerbs: a
                    // translucent kerb stroked along the hidden centreline's
                    // offsets ends on the centreline's normal, not on the cut,
                    // so it left notches against the visible kerb (which ends
                    // flush with the cut) — and under the dashed edges it
                    // doubled the outline. Where a Strand crosses its own
                    // colour the body alone vanishes; the dashed edges show it.
                    let a = if a.is_finite() { a.clamp(0.0, 1.0) } else { 0.35 };
                    let colour = Rgba(base.0, base.1, base.2, libm::roundf(a * f32::from(base.3)) as u8);
                    let bodies = self.ix.hidden_body[s].clone();
                    if bodies.is_empty() {
                        let paint = stroke(colour, w, LineCap::Butt);
                        self.push_owned(gi, Role::UnderHidden, None, p.clone(), paint, None);
                    } else {
                        for j in bodies {
                            let paint = fill(colour, FillRule::NonZero);
                            self.push_src(gi, Role::UnderHiddenBody, None, Src::Scene(j), paint, None, true);
                        }
                    }
                }
                if hidden.dashed() {
                    // Hidden-line convention: the hidden centreline and the
                    // hidden Ribbon's two edges as thin dashed lines in the
                    // kerb colour (the colour that already contrasts with
                    // every body; a Strand's own colour would vanish where it
                    // passes under itself), the over Ribbon left as it is.
                    // Not a stroke of the full Width: that paints blocks over
                    // the over Ribbon.
                    // Half the kerb: hidden lines read lighter than visible outlines.
                    let lw = (0.5 * kerb.unwrap_or(0.1 * w)).clamp(0.15, 0.35);
                    let mut paint = stroke(kerb_colour, lw, LineCap::Butt);
                    paint.dash = Some(vec![0.25 * w, 0.15 * w]);
                    let mut lines = p;
                    lines.extend(hidden_edges(&lines, edge_off));
                    self.push_owned(gi, Role::UnderHidden, None, lines, paint, None);
                }
            }
            Op::Skeleton(under_gap, width_mm) => {
                let s = i;
                let lw = if width_mm.is_finite() && width_mm > 0.0 { width_mm } else { 0.35 };
                let single = matches!(self.style.colouring, Colouring::Single(_));
                let c = if single { BLACK } else { self.colours[s] };
                let src = match under_gap {
                    UnderGap::None => match self.ix.centreline[s] {
                        Some(j) => Src::Scene(j),
                        None => return true,
                    },
                    UnderGap::Break => {
                        if !self.run_ready(s) {
                            return false;
                        }
                        Src::Run(s)
                    }
                };
                let sg = self.strand_group(lg, s);
                let role = if under_gap == UnderGap::None { Role::Centreline } else { Role::UnderPiece };
                let paint = stroke(c, lw, LineCap::Round);
                self.push_src(sg, role, None, src, paint, Some(HitTarget::Strand(s as u32)), true);
                self.runs[s] = None;
            }
            Op::Glyphs(deco) => {
                let s = i;
                if self.ix.glyphs[s].is_empty() {
                    return true;
                }
                let gs = self.ix.glyphs[s].clone();
                let skeleton = self.skeleton_width();
                for (body, edge) in gs {
                    let at_end = scene.items[body].z == 4;
                    let glyph = scene
                        .ends
                        .iter()
                        .find(|e| e.strand as usize == s && e.at_end == at_end)
                        .and_then(|e| match &e.kind {
                            knotwork_geom::EndKind::Zoomorph { glyph } => Some(glyph.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let id = format!("glyph-{}-{}", s + 1, if at_end { "end" } else { "start" });
                    let title = format!("{} – {glyph}", self.strand_title(s));
                    let gg = self.group(gi, id, GroupKind::Glyph, Some(title));
                    let hit = Some(HitTarget::Strand(s as u32));
                    if let Some(lw) = skeleton {
                        let single = matches!(self.style.colouring, Colouring::Single(_));
                        let c = if single { BLACK } else { self.colours[s] };
                        let mut p = stroke(c, lw, LineCap::Round);
                        p.linejoin = LineJoin::Round;
                        self.push(gg, Role::GlyphEdge, None, &scene.items[body].path, p, hit);
                        continue;
                    }
                    if deco && let Some(e) = edge {
                        self.push_kerbs(gg, Role::GlyphEdge, &scene.items[e].path, Some(s));
                    }
                    let c = self.tgrey.unwrap_or(self.colours[s]);
                    self.push(gg, Role::Glyph, None, &scene.items[body].path, fill(c, FillRule::EvenOdd), hit);
                }
            }
            Op::Ornament(deco) => {
                // The Ornament: kerbs stroked along both edges of the
                // band, then the band filled even-odd — in the Ornament's colour,
                // else the outermost kerb's, else black. The Skeleton strokes
                // the band's edges at the line width, like a glyph.
                let items = self.ix.ornaments.clone();
                let colour = match &self.style.ornament {
                    Some(knotwork_geom::Ornament::Ring(r)) => r.colour,
                    None => None,
                }
                .or_else(|| self.look.kerbs.last().and_then(|(_, p)| self.paint_unowned(*p)))
                .unwrap_or(BLACK);
                let skeleton = self.skeleton_width();
                for (k, &it) in items.iter().enumerate() {
                    let path = &scene.items[it].path;
                    let id = format!("ornament-{}", k + 1);
                    let og = self.group(gi, id, GroupKind::Ornament, Some(self.opts.labels.ornament.clone()));
                    if let Some(lw) = skeleton {
                        let mut p = stroke(colour, lw, LineCap::Round);
                        p.linejoin = LineJoin::Round;
                        self.push(og, Role::Ornament, None, path, p, None);
                        continue;
                    }
                    if deco {
                        self.push_kerbs(og, Role::Ornament, path, None);
                    }
                    let c = self.tgrey.unwrap_or(colour);
                    self.push(og, Role::Ornament, None, path, fill(c, FillRule::EvenOdd), None);
                }
            }
            Op::Preview => self.preview(),
            Op::Extras(_) => {
                let it = &scene.items[self.idx[i]];
                let paint = match it.role {
                    Role::Mark => stroke(BLACK, 0.25, LineCap::Round),
                    // Stencil windows and frames are compound paths: cutters
                    // read their rule even-odd.
                    Role::Window | Role::Frame | Role::Island if self.opts.fabrication => {
                        let mut p = stroke(BLACK, 0.1, LineCap::Round);
                        p.fill_rule = FillRule::EvenOdd;
                        p
                    }
                    _ => stroke(BLACK, 0.1, LineCap::Round),
                };
                self.push(lg, it.role, None, &it.path, paint, None);
            }
            _ => {}
        }
        true
    }

    /// The effect items of Strand `s` along `path`: per bevel band
    /// (widest first) and lift level, one opaque stroke of the toned strand
    /// colour; then the Ribbon pattern — a fill of `bodies` (True ribbon
    /// bodies) or a stroke of `path` at the body width.
    fn effects(&mut self, gi: usize, role: Role, s: usize, path: &BezPath, cap: LineCap, bodies: Option<BezPath>) {
        let Some(fx) = self.fx.as_mut() else { return };
        let bw = self.look.separator.map_or(self.look.w, |(sw, _)| (self.look.w - sw).max(0.0));
        let base = self.colours.get(s).copied().unwrap_or(BLACK);
        let pieces: Vec<(i32, BezPath)> = if fx.levels > 0 {
            if fx.lift.is_none() {
                fx.lift = Some(LiftIndex::new(self.scene));
            }
            let levels = fx.levels;
            fx.lift.as_ref().map(|l| l.split(s as u32, path, levels)).unwrap_or_default()
        } else {
            alloc::vec![(0, path.clone())]
        };
        self.work_units += pieces.len();
        let bevel = self.style.effects.bevel.is_some();
        let mut items = Vec::new();
        for &(r, t) in &fx.bands {
            for (lv, p) in &pieces {
                let tn = t + fx.zeta(*lv);
                if !bevel && *lv == 0 {
                    continue;
                }
                items.push((p.clone(), tone(base, tn), bw * r));
            }
        }
        let pattern = fx.ribbon;
        for (p, c, w) in items {
            let paint = self.sj(c, w, cap);
            self.push_owned(gi, role, None, p, paint, None);
        }
        if let Some(ink) = pattern {
            let id = Some(RIBBON_PATTERN_ID.to_string());
            match bodies {
                Some(b) => {
                    let mut paint = fill(ink, FillRule::NonZero);
                    paint.pattern = id;
                    self.push_owned(gi, Role::RibbonBody, None, b, paint, None);
                }
                None => {
                    let mut paint = self.sj(ink, bw, cap);
                    paint.pattern = id;
                    self.push(gi, role, None, path, paint, None);
                }
            }
        }
    }

    /// Body width of Painted strands (under a DoubleLine separator, narrower).
    fn painted_body_width(&self) -> f64 {
        let w = self.look.w;
        self.look.separator.map_or(w, |(sw, _)| (w - sw).max(0.0))
    }

    /// The Painted over redraws of Crossing `c`: its OverSegment
    /// extended so no halo erases a redraw end. ε = o/√2; with no outline a
    /// small fraction of w still covers the halo's anti-aliased end. Kerbs
    /// extend by ε/2 so their soft ends lie under the opaque body redraw
    /// instead of coinciding with its soft end. A short neighbouring
    /// UnderPiece of length `b` limits the body to b/2 and the kerb to b/8, so
    /// the redraw never ends on that piece's halo edge (where the soft ends of
    /// kerb, body and halo would conflate into a dark seam along the cut).
    fn extend_over(&mut self, c: usize) {
        let (w, o) = (self.look.w, self.look.o());
        let eps = if o > 0.0 { o / core::f64::consts::SQRT_2 } else { 0.1 * w };
        let (b0, b1) = self.extension_budget(c, eps);
        let extension =
            [(0.5 * eps).min(0.125 * b0), (0.5 * eps).min(0.125 * b1), eps.min(0.5 * b0), eps.min(0.5 * b1)];
        if let Some(i) = self.ix.over[c] {
            let path = &self.scene.items[i].path;
            if let Some(reuse) = &self.reuse
                && path.elements().len() <= 16
                && self.scene.strands.get(self.scene.crossings[c].over as usize).is_some_and(|s| s.width.is_none())
            {
                // Crossing positions steer lookup only. Exact path, offset and
                // all extension inputs below determine reuse, not IDs/hashes.
                let at = self.scene.crossings[c].at;
                // A merge can reverse most of a Strand. Keep both traversal
                // directions at a physical site; never canonicalise the path
                // itself, as its formatted bytes and hit geometry must match.
                let direction = ends(path).is_some_and(|(a, b)| (a.x, a.y) > (b.x, b.y));
                let key = (at.x.to_bits(), at.y.to_bits(), direction);
                let mut hash = key.0 ^ key.1.rotate_left(29);
                hash ^= hash >> 33;
                hash = hash.wrapping_mul(0xff51afd7ed558ccd);
                hash ^= hash >> 33;
                let shard = hash as usize & 255;
                let mut data = reuse.0.as_ref().unwrap().borrow_mut();
                // Floating equality treats signed zeros equally, but path
                // arithmetic/encoding need not. Compare exact coordinate bits.
                let old = data.entries[shard]
                    .get(&key)
                    .filter(|p| {
                        same_path_bits(&p.input, path)
                            && p.extension.map(f64::to_bits) == extension.map(f64::to_bits)
                            && p.offset.x.to_bits() == self.offset.x.to_bits()
                            && p.offset.y.to_bits() == self.offset.y.to_bits()
                    })
                    .cloned();
                let prepared = if let Some(p) = old {
                    data.stats.hits += 1;
                    p
                } else {
                    data.stats.misses += 1;
                    let (kerb, body) =
                        extend_ends_pair(path, (extension[0], extension[1]), (extension[2], extension[3]));
                    let p = Arc::new(PreparedCrossing {
                        input: path.clone(),
                        extension,
                        offset: self.offset,
                        halo: PreparedPath::new(path.clone(), self.offset, false),
                        kerb: PreparedPath::new(kerb, self.offset, false),
                        body: PreparedPath::new(body, self.offset, true),
                    });
                    // Bound retained memory. Existing positions can always be
                    // replaced; exceeding the cap only reduces cache coverage.
                    let old_bytes = data.entries[shard].get(&key).map_or(0, |p| p.bytes());
                    let bytes = data.bytes - old_bytes + p.bytes();
                    if bytes <= 128 * 1024 * 1024
                        && (data.entries[shard].len() < 1024 || data.entries[shard].contains_key(&key))
                    {
                        data.entries[shard].insert(key, p.clone());
                        data.bytes = bytes;
                    }
                    p
                };
                self.prepared.push(Some(prepared));
                self.kerb_ext.push(None);
                self.ext.push(None);
                return;
            }
            let (kerb, body) = extend_ends_pair(path, (extension[0], extension[1]), (extension[2], extension[3]));
            if self.compact {
                self.prepared.push(Some(Arc::new(PreparedCrossing {
                    input: path.clone(),
                    extension,
                    offset: self.offset,
                    halo: PreparedPath::new(path.clone(), self.offset, false),
                    kerb: PreparedPath::new(kerb, self.offset, false),
                    body: PreparedPath::new(body, self.offset, true),
                })));
                self.kerb_ext.push(None);
                self.ext.push(None);
                return;
            }
            self.kerb_ext.push(Some(kerb));
            self.ext.push(Some(body));
        } else {
            self.kerb_ext.push(None);
            self.ext.push(None);
        }
        if self.reuse.is_some() || self.compact {
            self.prepared.push(None);
        }
    }

    /// How far the over redraw of Crossing `c` may extend before its start and
    /// after its end without entering a neighbouring under-gap: the length of
    /// the UnderPiece that continues the strand there, unbounded where another
    /// OverSegment continues it (that redraw repaints the same ribbon), zero at
    /// an open strand end. Lengths of at least `4·eps` only ever meet `eps`
    /// and `eps/2` in a `min`, so they are reported as unbounded unmeasured.
    fn extension_budget(&self, c: usize, eps: f64) -> (f64, f64) {
        let scene = self.scene;
        let Some(i) = self.ix.over[c] else { return (0.0, 0.0) };
        let it = &scene.items[i];
        let (Some(s), Some((a, b))) = (it.prov.strand.map(|s| s as usize), ends(&it.path)) else {
            return (0.0, 0.0);
        };
        let Some((by_start, by_end)) = self.ends_by.get(s) else { return (0.0, 0.0) };
        // Walks the UnderPieces that continue the Strand (a piece boundary
        // splits one stretch into two items) until a gap or an OverSegment.
        let budget = |first: Option<&usize>, forward: bool| {
            let mut total = 0.0;
            let mut next = first.copied();
            for _ in 0..8 {
                let Some(j) = next else { return total };
                let p = &scene.items[j].path;
                if scene.items[j].role == Role::OverSegment || arclen_lower_bound(p) >= 4.0 * eps {
                    return f64::INFINITY;
                }
                total += arclen(p);
                if total >= 4.0 * eps {
                    return f64::INFINITY;
                }
                next = ends(p).and_then(|(pa, pb)| {
                    if forward { by_start.get(&key(pb)) } else { by_end.get(&key(pa)) }.copied().filter(|n| *n != j)
                });
            }
            total
        };
        (budget(by_end.get(&key(a)), false), budget(by_start.get(&key(b)), true))
    }

    /// True when Strand `s`'s chained run (OverSegment + UnderPiece) is ready;
    /// else does a slice of work towards it.
    fn run_ready(&mut self, s: usize) -> bool {
        if self.runs[s].is_some() {
            return true;
        }
        match self.chain_step(ChainSrc::Run(s)) {
            Some(p) => {
                self.runs[s] = Some(p);
                true
            }
            None => false,
        }
    }

    fn chain_len(&self, src: ChainSrc) -> usize {
        match src {
            ChainSrc::Run(s) => self.ix.segs[s].len(),
            ChainSrc::Hidden(s) => self.ix.hidden[s].len(),
            ChainSrc::Edges(s) => self.edges.get(s).and_then(Option::as_ref).map_or(0, Vec::len),
        }
    }

    fn chain_input(&self, src: ChainSrc, i: usize) -> &BezPath {
        match src {
            ChainSrc::Run(s) => &self.scene.items[self.ix.segs[s][i]].path,
            ChainSrc::Hidden(s) => &self.scene.items[self.ix.hidden[s][i]].path,
            ChainSrc::Edges(s) => &self.edges[s].as_ref().map_or(&[][..], Vec::as_slice)[i].path,
        }
    }

    /// A slice of work on the chain ([`ChainJob`]) of `src`; the chained path once done.
    fn chain_step(&mut self, src: ChainSrc) -> Option<BezPath> {
        let (mut job, mut fed) = match self.work.take() {
            Some(Work::Chain(t, job, fed)) if t == src => (job, fed),
            _ => (ChainJob::default(), 0),
        };
        let n = self.chain_len(src);
        if fed < n {
            let end = n.min(fed + WORK_CHUNK);
            for i in fed..end {
                job.feed(self.chain_input(src, i));
            }
            self.work_units += end - fed;
            fed = end;
        } else {
            let done = job.merge(WORK_CHUNK);
            self.work_units += WORK_CHUNK / 4;
            if done {
                return Some(job.path());
            }
        }
        self.work = Some(Work::Chain(src, job, fed));
        None
    }

    /// True when Strand `s`'s ribbon edges as stroked in True mode (exact
    /// curves recovered from the bodies, see [`TrueEdgesJob`]) are ready; else
    /// does a slice of work towards them.
    fn edges_ready(&mut self, s: usize) -> bool {
        if self.edges.is_empty() {
            self.edges = (0..self.scene.strands.len()).map(|_| None).collect();
        }
        if self.edges[s].is_some() {
            return true;
        }
        let mut job = match self.work.take() {
            Some(Work::Edges(t, job)) if t == s => job,
            _ => {
                let scene = self.scene;
                let tol = 0.25 * scene.width_mm.max(0.01);
                let paths = |idx: &[usize]| -> Vec<&'a BezPath> { idx.iter().map(|&i| &scene.items[i].path).collect() };
                TrueEdgesJob::new(paths(&self.ix.edges[s]), paths(&self.ix.bodies[s]), tol)
            }
        };
        self.work_units += EDGE_CHUNK;
        if job.step(EDGE_CHUNK) {
            self.edges[s] = Some(job.finish());
            return true;
        }
        self.work = Some(Work::Edges(s, job));
        false
    }

    /// A slice of work on Strand `s`'s kerb paths of half-width `hw`
    /// ([`KerbJob`]); the paths once done.
    fn kerb_step(&mut self, s: usize, hw: f64) -> Option<(BezPath, KerbEnds)> {
        if !self.edges_ready(s) {
            return None;
        }
        let mut job = match self.work.take() {
            Some(Work::Kerb(t, job)) if t == s => job,
            _ => KerbJob::new(hw),
        };
        self.work_units += EDGE_CHUNK;
        if job.step(self.edges[s].as_deref().unwrap_or_default(), EDGE_CHUNK) {
            return Some(job.finish());
        }
        self.work = Some(Work::Kerb(s, job));
        None
    }

    // ── groups and items ────────────────────────────────────────────────

    fn layer_group(&mut self, layer: Layer) -> usize {
        if let Some(g) = self.layer_groups.get(&layer) {
            return *g;
        }
        let label = match (&self.opts.layer_colours, self.opts.fabrication) {
            (Some(m), true) => m.entries.get(&layer).map(|e| e.label.clone()),
            _ => None,
        }
        .unwrap_or_else(|| layer_label(layer).to_string());
        let gi = self.groups.len();
        self.groups.push(Group {
            id: format!("layer-{}", layer_key(layer)),
            kind: GroupKind::Layer,
            parent: None,
            layer,
            label: Some(label),
            title: None,
            attrs: Vec::new(),
            inherited: Vec::new(),
        });
        self.layer_groups.insert(layer, gi);
        gi
    }

    fn group(&mut self, parent: usize, id: String, kind: GroupKind, title: Option<String>) -> usize {
        let gi = self.groups.len();
        let layer = self.groups[parent].layer;
        self.groups.push(Group {
            id,
            kind,
            parent: Some(parent),
            layer,
            label: None,
            title,
            attrs: Vec::new(),
            inherited: Vec::new(),
        });
        gi
    }

    fn strand_group(&mut self, parent: usize, s: usize) -> usize {
        let title = self.strand_title(s);
        self.group(parent, format!("strand-{s}"), GroupKind::Strand, Some(title))
    }

    fn strand_title(&self, s: usize) -> String {
        let open = self.scene.strands.get(s).is_some_and(|i| !i.closed);
        let l = &self.opts.labels;
        let t = if open { &l.strand_open } else { &l.strand };
        t.replace("{n}", &(s + 1).to_string())
    }

    /// Emits final geometry directly. Prepared hits are already translated;
    /// only per-list metadata and stroke-dependent bounds are constructed.
    fn push_prepared(
        &mut self,
        gi: usize,
        id: Option<String>,
        p: &PreparedPath,
        paint: ResolvedPaint,
        hit: Option<HitTarget>,
    ) {
        if !p.drawable {
            return;
        }
        let pad = if paint.stroke.is_some() { 0.5 * paint.stroke_width } else { 0.0 };
        let hit = hit.map(|target| HitRegion {
            target,
            shape: if paint.fill.is_some() && paint.stroke.is_none() {
                HitShape::Polygon { path: p.hit_path.as_ref().unwrap().clone() }
            } else {
                HitShape::Stroke { half_width: 0.5 * paint.stroke_width, path: p.hit_path.as_ref().unwrap().clone() }
            },
        });
        let layer = self.groups[gi].layer;
        let paint = self.fab_paint(layer, paint);
        self.hoist.add(gi, &paint, &self.items);
        self.items.push(DisplayItem {
            id,
            role: Role::OverSegment,
            layer,
            z: self.items.len() as u32,
            group: Some(self.groups[gi].id.clone()),
            path: p.data.clone(),
            bbox: p.raw.inflate(pad, pad),
            paint,
            hit,
        });
    }

    /// Queues an item; its path data is formatted by [`Self::format_some`].
    fn push(
        &mut self,
        gi: usize,
        role: Role,
        id: Option<String>,
        path: &BezPath,
        paint: ResolvedPaint,
        hit: Option<HitTarget>,
    ) {
        if path.elements().len() < 2 {
            return;
        }
        self.enqueue(gi, role, id, drop_collinear(path), paint, hit, None);
    }

    /// [`Self::push`] of a path the caller no longer needs.
    fn push_owned(
        &mut self,
        gi: usize,
        role: Role,
        id: Option<String>,
        path: BezPath,
        paint: ResolvedPaint,
        hit: Option<HitTarget>,
    ) {
        if path.elements().len() < 2 {
            return;
        }
        self.enqueue(gi, role, id, drop_collinear_owned(path), paint, hit, None);
    }

    /// [`Self::push`] of a Scene item's path or a Strand's run, reusing the
    /// formatted data of an earlier push of the same path; `last` when no
    /// later push repeats it (the cached data is then released).
    fn push_src(
        &mut self,
        gi: usize,
        role: Role,
        id: Option<String>,
        src: Src,
        paint: ResolvedPaint,
        hit: Option<HitTarget>,
        last: bool,
    ) {
        let cached = if last {
            self.cache.remove(&src)
        } else {
            let path = |p: &BezPath| if hit.is_some() { p.clone() } else { BezPath::new() };
            self.cache.get(&src).map(|(p, d, r)| (path(p), d.clone(), *r))
        };
        if let Some((path, d, raw)) = cached {
            // The path itself is only needed again for a hit area.
            let path = if hit.is_some() { path } else { BezPath::new() };
            let next = path.elements().len();
            self.outbox.push_back(Pending {
                gi,
                role,
                id,
                path,
                paint,
                hit,
                d,
                next,
                raw: Some(raw),
                src: None,
                bb: None,
                state: Default::default(),
            });
            return;
        }
        let keep = (!last).then_some(src);
        let path = match src {
            Src::Run(s) if last => match self.runs[s].take() {
                Some(p) if p.elements().len() >= 2 => drop_collinear_owned(p),
                _ => return,
            },
            Src::Run(s) => match &self.runs[s] {
                Some(p) if p.elements().len() >= 2 => drop_collinear(p),
                _ => return,
            },
            Src::Scene(i) => match &self.scene.items[i].path {
                p if p.elements().len() >= 2 => drop_collinear(p),
                _ => return,
            },
        };
        self.enqueue(gi, role, id, path, paint, hit, keep);
    }

    fn enqueue(
        &mut self,
        gi: usize,
        role: Role,
        id: Option<String>,
        path: BezPath,
        paint: ResolvedPaint,
        hit: Option<HitTarget>,
        src: Option<Src>,
    ) {
        let d = String::with_capacity(path.elements().len() * 20);
        self.outbox.push_back(Pending {
            gi,
            role,
            id,
            path,
            paint,
            hit,
            d,
            next: 0,
            raw: None,
            src,
            bb: None,
            state: Default::default(),
        });
    }

    /// Formats the next slice of the first queued item and, once complete,
    /// adds it to the list. Returns the units spent.
    fn format_some(&mut self) -> usize {
        let Some(p) = self.outbox.front_mut() else { return 0 };
        let els = p.path.elements();
        let n = els.len();
        let mut units = 1;
        if p.next < n {
            let end = if p.next == 0 && n <= FMT_CHUNK { n } else { (p.next + FMT_CHUNK).min(n) };
            if p.next == 0 && end == n {
                write_path_data(&mut p.d, &p.path, self.offset, 3);
            } else {
                if p.next > 0 {
                    p.d.push(' ');
                }
                write_path_elements(&mut p.d, &els[p.next..end], self.offset, 3);
                p.state = bbox_slice(&els[p.next..end], p.state, &mut p.bb);
                if end == n {
                    p.raw = Some(p.bb.unwrap_or_default() + self.offset);
                }
            }
            units += (end - p.next) / ELEMENTS_PER_UNIT;
            p.next = end;
            if end < n {
                return units;
            }
        }
        if let Some(p) = self.outbox.pop_front() {
            self.materialise(p);
        }
        units
    }

    /// Adds a formatted item: bounds, hit area, fabrication paint, hoisting.
    fn materialise(&mut self, p: Pending) {
        let Pending { gi, role, id, path, paint, hit, d, raw, src, .. } = p;
        let pad = if paint.stroke.is_some() { 0.5 * paint.stroke_width } else { 0.0 };
        let raw = raw.unwrap_or_else(|| path.bounding_box() + self.offset);
        let mut path = Some(path);
        let hit = hit.map(|target| {
            // Pending owns the final path. Move it into the hit area rather
            // than allocating and immediately dropping another copy.
            let mut p = if src.is_some() { path.as_ref().unwrap().clone() } else { path.take().unwrap() };
            p.apply_affine(knotwork_geom::kurbo::Affine::translate(self.offset));
            let shape = if paint.fill.is_some() && paint.stroke.is_none() {
                HitShape::Polygon { path: Arc::new(p) }
            } else {
                HitShape::Stroke { half_width: 0.5 * paint.stroke_width, path: Arc::new(p) }
            };
            HitRegion { target, shape }
        });
        let layer = self.groups[gi].layer;
        let paint = self.fab_paint(layer, paint);
        self.hoist.add(gi, &paint, &self.items);
        if let Some(src) = src {
            self.cache.insert(src, (path.unwrap(), d.clone(), raw));
        }
        self.items.push(DisplayItem {
            id,
            role,
            layer,
            z: self.items.len() as u32,
            group: Some(self.groups[gi].id.clone()),
            path: Arc::new(DisplayPath { d }),
            bbox: raw.inflate(pad, pad),
            paint,
            hit,
        });
    }

    /// Fabrication output paints every item with its layer's colour;
    /// a layer without one is an error reported by `finish`.
    fn fab_paint(&mut self, layer: Layer, paint: ResolvedPaint) -> ResolvedPaint {
        if !self.opts.fabrication {
            return paint;
        }
        match self.opts.layer_colours.as_ref().and_then(|m| m.entries.get(&layer)) {
            Some(lp) => ResolvedPaint {
                fill: lp.fill.map(Rgb::opaque),
                fill_rule: paint.fill_rule,
                stroke: lp.stroke.map(Rgb::opaque),
                stroke_width: lp.stroke_width_mm,
                linecap: LineCap::Round,
                linejoin: LineJoin::Round,
                dash: None,
                opacity: 1.0,
                pattern: None,
            },
            None => {
                self.fab_error.get_or_insert(Error::MissingLayerColour(layer));
                paint
            }
        }
    }

    /// A Finished strand stroke, joined per the Cusp.
    fn sj(&self, c: Rgba, w: f64, cap: LineCap) -> ResolvedPaint {
        let mut p = stroke(c, w, cap);
        p.linejoin = self.join;
        p
    }

    /// The filled outline replacing a Painted stroke of a variable-width
    /// Strand `s`: `path` is a piece of its Centreline starting at
    /// arc length `s0`, drawn at the local half-width plus `extra`. `None` when
    /// the Strand's Width is constant (stroke as usual).
    fn var_outline(&self, s: usize, path: &BezPath, s0: f64, extra: f64) -> Option<BezPath> {
        let t = self.scene.strands.get(s)?.width.as_ref()?;
        Some(knotwork_geom::variable_outline(path, s0, t, extra, VAR_OUTLINE_TOL))
    }

    /// Arc length along the over Strand where `p` — Crossing `c`'s
    /// OverSegment, possibly extended straight at its start — begins.
    fn over_s0(&self, c: usize, p: &BezPath) -> f64 {
        let x = &self.scene.crossings[c];
        let first = |q: &BezPath| ends(q).map(|(a, _)| a);
        match (self.ix.over[c].and_then(|j| first(self.path(j))), first(p)) {
            (Some(a), Some(b)) => x.over_s_mm - (a - b).hypot(),
            _ => x.over_s_mm,
        }
    }

    /// The cap of a Painted strand stroke: round on a closed Strand (where it
    /// never shows), butt on an open one, so its ends stop square like True
    /// geometry's instead of poking out of a halo as a nub.
    fn cap(&self, s: usize) -> LineCap {
        if self.scene.strands.get(s).is_some_and(|i| !i.closed) { LineCap::Butt } else { LineCap::Round }
    }

    fn path(&self, i: usize) -> &'a BezPath {
        &self.scene.items[i].path
    }

    fn concat(&self, idx: &[usize]) -> BezPath {
        let n = idx.iter().map(|&i| self.path(i).elements().len()).sum();
        let mut p = BezPath::with_capacity(n);
        for &i in idx {
            p.extend(self.path(i).iter());
        }
        p
    }

    /// Stencil preview.
    fn preview(&mut self) {
        let View::StencilPreview { material, paper, highlight_islands, highlight_bridges, min_bridge_mm } = *self.view
        else {
            return;
        };
        let scene = self.scene;
        let lg = self.layer_group(Layer::Preview);
        if let Some(p) = paper {
            let r = rect_path(self.bounds);
            self.push(lg, Role::Mark, Some("paper".to_string()), &r, fill(p.opaque(), FillRule::NonZero), None);
        }
        let of = |role: Role| -> Vec<usize> {
            self.ix.extras.iter().copied().filter(|&i| scene.items[i].role == role).collect()
        };
        let (frames, windows, bridges, islands) =
            (of(Role::Frame), of(Role::Window), of(Role::Bridge), of(Role::Island));
        let mut idx = frames;
        idx.extend(&windows);
        let p = self.concat(&idx);
        let mut paint = fill(material.opaque(), FillRule::EvenOdd);
        paint.stroke = Some(hex_rgb("#8a7a66"));
        paint.stroke_width = 0.1;
        self.push(lg, Role::Frame, Some("material".to_string()), &p, paint, None);
        for &i in &bridges {
            let narrow = highlight_bridges
                && min_bridge_mm
                    .is_some_and(|m| scene.bridges.iter().any(|b| b.polygon_idx == i && b.min_width_mm < m));
            let paint = if narrow {
                let mut p = stroke(ISLAND_RED.opaque(), 0.4, LineCap::Butt);
                p.dash = Some(vec![1.0, 0.6]);
                p
            } else {
                stroke(hex_rgb("#8a6d3b"), 0.1, LineCap::Butt)
            };
            self.push(lg, Role::Bridge, None, self.path(i), paint, None);
        }
        if highlight_islands {
            for (n, &i) in islands.iter().enumerate() {
                let red = Rgba(ISLAND_RED.0, ISLAND_RED.1, ISLAND_RED.2, 153);
                let id = Some(format!("island-{n}"));
                self.push(
                    lg,
                    Role::Island,
                    id,
                    self.path(i),
                    fill(red, FillRule::EvenOdd),
                    Some(HitTarget::Island(n as u32)),
                );
            }
        }
    }

    // ── finish ──────────────────────────────────────────────────────────

    fn finish(mut self) -> Result<DisplayList, Error> {
        if let Some(e) = self.fab_error.take() {
            return Err(e);
        }
        let fab = self.opts.fabrication;
        core::mem::replace(&mut self.hoist, Hoister::new(fab)).finish(&mut self.groups);
        let layers = self
            .groups
            .iter()
            .filter(|g| g.kind == GroupKind::Layer)
            .map(|g| LayerInfo {
                layer: g.layer,
                label: g.label.clone().unwrap_or_default(),
                id: g.id.clone(),
                visible: true,
            })
            .collect();
        let scene = self.scene;
        let sum = &scene.summary;
        let l = &self.opts.labels;
        let plural = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let title = l
            .title
            .replace("{source}", &sum.source_label)
            // English default: "{strands} strands" reads "1 strand" when singular.
            .replace("{strands} strands", &plural(sum.strands, "strand", "strands"))
            .replace("{crossings} crossings", &plural(sum.crossings, "crossing", "crossings"))
            .replace("{strands}", &sum.strands.to_string())
            .replace("{crossings}", &sum.crossings.to_string());
        let view = match (self.view, self.mode) {
            (View::Finished { .. }, DrawMode::Painted) => "finished, painted",
            (View::Finished { .. }, _) => "finished, true",
            (v, _) => v.name(),
        };
        let mut desc = l
            .desc
            .replace("{validity}", &sum.validity)
            .replace("{width}", &format_number(scene.width_mm, 3))
            .replace("{gap}", &format_number(scene.gap_mm, 3))
            .replace("{view}", view);
        if let Some(g) = &self.opts.generator {
            desc.push_str("; ");
            desc.push_str(g);
        }
        let strands = (0..scene.strands.len())
            .map(|s| StrandLabel { id: format!("strand-{s}"), title: self.strand_title(s), colour: self.colours[s] })
            .collect();
        let background_rect = !fab
            && self.bg.is_some()
            && matches!(scene.purpose, Purpose::Screen | Purpose::Print)
            && !matches!(self.view, View::StencilPreview { .. });
        let background = match (self.view, self.bg) {
            // The construction sheet is greyscale.
            (View::Construction { .. }, Some(_)) => Some(Rgba::WHITE),
            (_, bg) => bg,
        };
        Ok(DisplayList {
            size: Size::new(self.bounds.width(), self.bounds.height()),
            offset: self.offset,
            background,
            background_rect,
            mode: self.mode,
            view: self.view.name(),
            fabrication: fab,
            title,
            desc,
            layers,
            groups: self.groups,
            items: self.items,
            hits: self.hits,
            strands,
            warnings: self.warnings,
            defs: self.fx.map(|f| f.defs).unwrap_or_default(),
        })
    }
}

fn same_path_bits(a: &BezPath, b: &BezPath) -> bool {
    let point = |a: Point, b: Point| a.x.to_bits() == b.x.to_bits() && a.y.to_bits() == b.y.to_bits();
    a.elements().len() == b.elements().len()
        && a.elements().iter().zip(b.elements()).all(|(a, b)| match (*a, *b) {
            (PathEl::MoveTo(a), PathEl::MoveTo(b)) | (PathEl::LineTo(a), PathEl::LineTo(b)) => point(a, b),
            (PathEl::QuadTo(a, b), PathEl::QuadTo(c, d)) => point(a, c) && point(b, d),
            (PathEl::CurveTo(a, b, c), PathEl::CurveTo(d, e, f)) => point(a, d) && point(b, e) && point(c, f),
            (PathEl::ClosePath, PathEl::ClosePath) => true,
            _ => false,
        })
}

/// A strand's ribbon edges chained into continuous runs, for a kerb stroke of
/// half-width `hw`, with their gap-cut ends shaped as a halo leaves them (see
/// [`kerb_ends`]): (edges to stroke, ends to fill and stroke). Built in steps
/// of bounded work.
struct KerbJob {
    hw: f64,
    /// 0: shared ends, 1: cuts, 2: chaining (feed), 3: chaining (merge), 4: runs,
    /// 5: freeing the end maps.
    phase: u8,
    next: usize,
    shared: BTreeMap<Key, u32>,
    cuts: BTreeMap<Key, Vec2>,
    chain: ChainJob,
    runs: Vec<Vec<PathEl>>,
    p: BezPath,
    ke: KerbEnds,
}

impl KerbJob {
    fn new(hw: f64) -> KerbJob {
        KerbJob {
            hw,
            phase: 0,
            next: 0,
            shared: BTreeMap::new(),
            cuts: BTreeMap::new(),
            chain: ChainJob::default(),
            runs: Vec::new(),
            p: BezPath::new(),
            ke: KerbEnds::default(),
        }
    }

    /// Does up to about `budget` edges or runs of work; true when done.
    fn step(&mut self, edges: &[TrueEdge], budget: usize) -> bool {
        let mut left = budget.max(1);
        while left > 0 {
            let i = self.next;
            match self.phase {
                // An end shared by two edges continues into the next piece; a free
                // end is a gap cut or a strand end. Runs are trimmed after chaining,
                // so a cut just past a piece boundary may trim into the previous piece.
                0 if i < edges.len() => {
                    if let Some((a, b)) = ends(&edges[i].path) {
                        *self.shared.entry(key(a)).or_insert(0) += 1;
                        *self.shared.entry(key(b)).or_insert(0) += 1;
                    }
                }
                1 if i < edges.len() => {
                    let e = &edges[i];
                    if let Some((a, b)) = ends(&e.path) {
                        for (p, along) in [(a, e.cut[0]), (b, e.cut[1])] {
                            if let (1, Some(v)) = (self.shared.get(&key(p)).copied().unwrap_or(0), along) {
                                self.cuts.insert(key(p), v);
                            }
                        }
                    }
                }
                2 if i < edges.len() => self.chain.feed(&edges[i].path),
                3 => {
                    if self.chain.merge(left) {
                        self.runs = core::mem::take(&mut self.chain).runs().collect();
                        self.runs.reverse();
                        self.phase = 4;
                    }
                    return false;
                }
                4 => {
                    let Some(run) = self.runs.pop() else {
                        self.phase = 5;
                        continue;
                    };
                    let path = BezPath::from_vec(run);
                    let cut = ends(&path).map_or([None, None], |(a, b)| {
                        [self.cuts.get(&key(a)).copied(), self.cuts.get(&key(b)).copied()]
                    });
                    self.p.extend(kerb_ends(&TrueEdge { path, cut }, self.hw, &mut self.ke).iter());
                }
                5 => {
                    for _ in 0..64 {
                        let (a, b) = (self.shared.pop_last(), self.cuts.pop_last());
                        if a.is_none() && b.is_none() {
                            return true;
                        }
                    }
                }
                _ => {
                    self.phase += 1;
                    self.next = 0;
                    continue;
                }
            }
            self.next += 1;
            left -= 1;
        }
        false
    }

    fn finish(self) -> (BezPath, KerbEnds) {
        (self.p, self.ke)
    }
}

/// Outlines of the live cells as merged horizontal and vertical runs.
#[derive(Default)]
struct CellLinesJob {
    next: usize,
    horiz: BTreeMap<i64, Vec<(i64, i64)>>,
    vert: BTreeMap<i64, Vec<(i64, i64)>>,
    path: BezPath,
}

impl CellLinesJob {
    fn step(&mut self, centres: &[Point], cell: f64) -> bool {
        if self.next < centres.len() {
            let end = (self.next + EDGE_CHUNK).min(centres.len());
            let h = 0.5 * cell;
            let q = |v: f64| libm::round(v * 1e3) as i64;
            // Grid cells arrive in spatial order. Coalesce adjacent spans on
            // insertion, avoiding four stored edges per cell. Unordered/masked
            // input still goes through the sorted union below.
            let add = |map: &mut BTreeMap<i64, Vec<(i64, i64)>>, fixed, a, b| {
                let spans = map.entry(fixed).or_default();
                if let Some((ca, cb)) = spans.last_mut()
                    && a <= *cb
                    && b >= *ca
                {
                    *ca = (*ca).min(a);
                    *cb = (*cb).max(b);
                } else {
                    spans.push((a, b));
                }
            };
            for c in &centres[self.next..end] {
                let (x0, x1, y0, y1) = (q(c.x - h), q(c.x + h), q(c.y - h), q(c.y + h));
                add(&mut self.horiz, y0, x0, x1);
                add(&mut self.horiz, y1, x0, x1);
                add(&mut self.vert, x0, y0, y1);
                add(&mut self.vert, x1, y0, y1);
            }
            self.next = end;
            return false;
        }
        // One coordinate's spans at a time, preserving the original horizontal
        // then vertical, sorted-coordinate emission order.
        let horizontal = !self.horiz.is_empty();
        let map = if horizontal { &mut self.horiz } else { &mut self.vert };
        let Some((fixed, mut spans)) = map.pop_first() else { return true };
        spans.sort_unstable();
        let mut current: Option<(i64, i64)> = None;
        let mut emit = |a: i64, b: i64| {
            let f = |v: i64| v as f64 / 1e3;
            if horizontal {
                self.path.move_to((f(a), f(fixed)));
                self.path.line_to((f(b), f(fixed)));
            } else {
                self.path.move_to((f(fixed), f(a)));
                self.path.line_to((f(fixed), f(b)));
            }
        };
        for (a, b) in spans {
            current = match current {
                Some((ca, cb)) if a <= cb => Some((ca, cb.max(b))),
                Some((ca, cb)) => {
                    emit(ca, cb);
                    Some((a, b))
                }
                None => Some((a, b)),
            };
        }
        if let Some((a, b)) = current {
            emit(a, b);
        }
        self.horiz.is_empty() && self.vert.is_empty()
    }
}

#[cfg(test)]
fn cell_line_path(centres: &[Point], cell: f64) -> BezPath {
    let h = 0.5 * cell;
    let q = |v: f64| libm::round(v * 1e3) as i64;
    // (fixed coordinate, start, end) per orientation, keyed for merging.
    let mut horiz: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    let mut vert: BTreeMap<i64, Vec<(i64, i64)>> = BTreeMap::new();
    for c in centres {
        let (x0, x1, y0, y1) = (q(c.x - h), q(c.x + h), q(c.y - h), q(c.y + h));
        horiz.entry(y0).or_default().push((x0, x1));
        horiz.entry(y1).or_default().push((x0, x1));
        vert.entry(x0).or_default().push((y0, y1));
        vert.entry(x1).or_default().push((y0, y1));
    }
    let mut p = BezPath::new();
    let f = |v: i64| v as f64 / 1e3;
    for (horizontal, map) in [(true, horiz), (false, vert)] {
        for (fixed, mut spans) in map {
            spans.sort_unstable();
            spans.dedup();
            let mut cur: Option<(i64, i64)> = None;
            let emit = |a: i64, b: i64, p: &mut BezPath| {
                if horizontal {
                    p.move_to((f(a), f(fixed)));
                    p.line_to((f(b), f(fixed)));
                } else {
                    p.move_to((f(fixed), f(a)));
                    p.line_to((f(fixed), f(b)));
                }
            };
            for (a, b) in spans {
                cur = match cur {
                    Some((ca, cb)) if a <= cb => Some((ca, cb.max(b))),
                    Some((ca, cb)) => {
                        emit(ca, cb, &mut p);
                        Some((a, b))
                    }
                    None => Some((a, b)),
                };
            }
            if let Some((a, b)) = cur {
                emit(a, b, &mut p);
            }
        }
    }
    p
}

#[cfg(test)]
mod index_tests {
    use super::*;

    #[test]
    fn reuse_path_identity_keeps_direction_and_signed_zero() {
        let a = BezPath::from_vec(vec![PathEl::MoveTo(Point::new(0.0, 0.0)), PathEl::LineTo(Point::new(1.0, 2.0))]);
        let zero = BezPath::from_vec(vec![PathEl::MoveTo(Point::new(-0.0, 0.0)), PathEl::LineTo(Point::new(1.0, 2.0))]);
        let reverse =
            BezPath::from_vec(vec![PathEl::MoveTo(Point::new(1.0, 2.0)), PathEl::LineTo(Point::new(0.0, 0.0))]);
        assert!(same_path_bits(&a, &a.clone()));
        assert!(!same_path_bits(&a, &zero));
        assert!(!same_path_bits(&a, &reverse));
    }

    #[test]
    fn views_reuse_the_same_scene_index_allocation() {
        let design = knotwork_core::Design::grid(knotwork_core::GridSource::new(3, 4));
        let knot = design.weave().unwrap();
        let style = Style::default();
        let scene = knotwork_geom::layout(&knot, &design, &style, Purpose::Screen, &Default::default()).unwrap();
        let opts = SvgOptions::default();
        let index = SceneIndex::new(&scene);
        for view in [View::skeleton(UnderGap::None), View::construction(), View::finished()] {
            let mut builder = DisplayListBuilder::with_index(index.clone(), &view, &style, &opts).unwrap();
            assert!(Arc::ptr_eq(&index.index, &builder.index().index));
            while !builder.step(3).is_finished() {}
            assert!(Arc::ptr_eq(&index.index, &builder.index().index));
            assert!(!builder.finish().unwrap().items.is_empty());
        }
    }

    #[test]
    fn cell_line_steps_match_original_union_with_masks_duplicates_and_unsorted_cells() {
        for cell in [0.013, 10.0, 13.7] {
            let mut centres = Vec::new();
            for y in 0..31 {
                for x in 0..29 {
                    if (x + y) % 7 != 0 {
                        centres.push(Point::new(f64::from(x) * cell, f64::from(y) * cell));
                    }
                }
            }
            for order in 0..3 {
                if order == 1 {
                    centres.reverse();
                }
                if order == 2 {
                    centres.sort_by_key(|p| key(*p).0 % 13);
                    centres.extend_from_within(..100);
                }
                let expected = cell_line_path(&centres, cell);
                let mut job = CellLinesJob::default();
                while !job.step(&centres, cell) {}
                assert_eq!(job.path, expected);
            }
        }
    }
}
