//! The Cut-stencil pipeline: the material is
//! `Frame ∖ ⋃ windows`, windows are the ribbons, Gaps are what remain as
//! Bridges.
//!
//! [`stencil`] turns a True-mode Scene that carries geom's stencil analysis
//! (`LayoutOptions { frame_margin_mm, with_islands: true }`, or
//! [`knotwork_geom::stencil_scene`]) into a [`StencilGeometry`]:
//!
//! 1. **Frame** — `scene.frame` (from `knotwork-geom`).
//! 2. **Windows** — geom's `Window` items (the union of the `RibbonBody`
//!    pieces, one polygon per connected cut-away area).
//! 3. **Edits** — the user's [`StencilEdit`]s from applied fixes, in order:
//!    `MergeIsland` unions the Island into its surrounding windows, `AddBridge`
//!    subtracts a bridge rectangle from the windows; then every Island is
//!    re-tested on the cut geometry (`Frame ∖ windows` with the 1 µm
//!    Booleans) and the Island graph is updated.
//! 4. **Pencil inset** — every window shrunk by the pencil offset with
//!    `apply_offset_with_gap(.., PencilInset, gap)` (geom refuses offsets that
//!    would close a window; the refusal becomes check C12).
//! 5. **Registration marks** — crosshair slots or pencil-tick holes in the
//!    Frame margin, one repeat `L` apart, with an asymmetry notch (and a
//!    mirrored "F" pair with `flip_set`).
//! 6. **Simplification** — Ramer–Douglas–Peucker at `simplify_mm`, after the
//!    inset so the inset stays exact.
//! 7. **Cut order** — registration slots first, then windows (deepest
//!    containment first, then smallest), holes before outlines, Frame last.
//!
//! Validation runs on this geometry ([`crate::validate`] stages it for
//! [`crate::Purpose::CutStencil`]), and [`crate::export`] emits it: SVG through
//! `knotwork_render::to_svg` in fabrication mode with the Profile's layer colours
//! (filled Profiles get one even-odd compound path), DXF through the Profile's
//! flavour. Fab never mutates a Design: fixes that change the Design come back
//! from [`crate::apply_fix`] as a [`crate::DesignDelta`].

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, Circle, PathEl, Point, Rect, Shape, Vec2};
use knotwork_geom::{
    Booleans, BridgeMetric, GeometryMode, IntOverlay, IslandGraph, Layer, OffsetKind, Polygon, Polys, Provenance, Role,
    Scene, SceneItem, Tolerances, apply_offset_with_gap, dist_to_segment, nesting_depths, scene_with_items,
};

use crate::Error;
use crate::material::Material;
use crate::profile::{Bed, CutOrder, Profile, RegOutput};
use crate::settings::StencilSpec;

// ───────────────────────────── settings types ─────────────────────────────

/// The registration mark of a Cut stencil (confidence grade C).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegistrationKind {
    /// No marks.
    None,
    /// A crosshair cut as two slots of length `arm_mm` (default 6) and width
    /// `slot_mm` (default `max(1.0, min_feature)`).
    CrosshairSlots {
        /// Length of each slot, mm.
        arm_mm: f64,
        /// Slot width, mm; `None` = `max(1.0, Material min feature)`.
        slot_mm: Option<f64>,
    },
    /// A round hole for a pencil tick (default ⌀ 2.0 mm, ≥ 3 × lead).
    PencilTick {
        /// Hole diameter, mm.
        dia_mm: f64,
    },
}

impl Default for RegistrationKind {
    fn default() -> Self {
        RegistrationKind::CrosshairSlots { arm_mm: 6.0, slot_mm: None }
    }
}

/// Two-layer (overs / unders) stencil sets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoLayerSpec {
    /// How far the overs and unders windows overlap at every junction, mm
    /// (default 0.75): each piece is extended along its Centreline by half
    /// of it into its neighbour.
    pub overlap_mm: f64,
    /// Both stencils carry identical registration marks (default true).
    pub shared_marks: bool,
}

impl Default for TwoLayerSpec {
    fn default() -> Self {
        TwoLayerSpec { overlap_mm: 0.75, shared_marks: true }
    }
}

/// Splitting a stencil larger than the mat into sections.
#[derive(Clone, Debug, PartialEq)]
pub struct MatTiling {
    /// The mat; `None` = the Profile's.
    pub mat: Option<Bed>,
    /// Number the sections ("1", "2", …) with a scored label in the Frame margin.
    pub tabs: bool,
}

impl Default for MatTiling {
    fn default() -> Self {
        MatTiling { mat: None, tabs: true }
    }
}

/// A geometry edit recorded by an applied fix. Points are Scene mm, so the edit
/// survives re-validation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StencilEdit {
    /// Subtract a bridge rectangle of `width_mm` along `from → to` from the
    /// windows (`from` on the Island, `to` on material connected to the Frame).
    AddBridge {
        /// Island end, mm.
        from: [f64; 2],
        /// Material end, mm.
        to: [f64; 2],
        /// Bridge width, mm.
        width_mm: f64,
    },
    /// Cut the Island containing `at` away (it becomes part of the window).
    MergeIsland {
        /// A point inside the Island, mm.
        at: [f64; 2],
    },
}

// ───────────────────────────── geometry types ─────────────────────────────

/// What a [`Mark`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// Crosshair (two slots), cut.
    Crosshair,
    /// Round pencil-tick hole, cut.
    Tick,
    /// The 1.5 × 1.5 mm asymmetry notch, cut.
    Notch,
    /// Stroke-text label ("F", section numbers), scored — never cut.
    Label,
}

/// A registration mark or label in the Frame margin.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// What it is.
    pub kind: MarkKind,
    /// Its centre (labels: the baseline start), mm.
    pub at: Point,
    /// Closed contours (cut marks) or open strokes (labels), mm.
    pub path: BezPath,
    /// Part of the mirrored "flip" set.
    pub flip: bool,
}

impl Mark {
    /// True for marks that are cut (slots, holes, notches).
    pub fn is_cut(&self) -> bool {
        self.kind != MarkKind::Label
    }
}

/// A piece of material that would fall out.
#[derive(Clone, Debug, PartialEq)]
pub struct Island {
    /// Its id in the Validation report (the Island graph component).
    pub id: u32,
    /// Area, mm².
    pub area_mm2: f64,
    /// Area-weighted centroid, mm.
    pub centroid: Point,
    /// The nearest point on material connected to the Frame (where a Bridge goes).
    pub nearest_material: Point,
    /// Its polygon (pieces and the Bridges between them); empty when unknown.
    pub polygon: Polys,
}

/// One entry of the cut order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutRef {
    /// A cut registration mark (index into [`StencilGeometry::marks`]).
    Mark(u32),
    /// A window (index into [`StencilGeometry::windows`]).
    Window(u32),
    /// The Frame.
    Frame,
}

/// The prepared geometry of a Cut stencil, mm.
#[derive(Clone, Debug, PartialEq)]
pub struct StencilGeometry {
    /// The Frame rectangle (the outermost cut, last).
    pub frame: Rect,
    /// The design bounds inside it.
    pub design: Rect,
    /// Windows as cut (after edits, pencil inset and simplification).
    pub windows: Vec<Polygon>,
    /// Per window: the Strand and piece it came from.
    pub window_prov: Vec<Provenance>,
    /// Windows at the design edge (after edits, before the inset) — what the
    /// pencil draws; the Stencil preview shows both.
    pub design_windows: Vec<Polygon>,
    /// Bridge metrics (two per Crossing), as geom measured them on the design.
    pub bridges: Vec<BridgeMetric>,
    /// Per Bridge: its Crossing point, mm.
    pub bridge_at: Vec<Point>,
    /// Islands left after the edits.
    pub islands: Vec<Island>,
    /// The Island graph after the edits (`None` when geom's analysis is missing).
    pub graph: Option<IslandGraph>,
    /// Registration marks and labels.
    pub marks: Vec<Mark>,
    /// Physical pieces of material.
    pub pieces: u32,
    /// Cut order: cut marks, windows, Frame last.
    pub cut_order: Vec<CutRef>,
    /// The pencil offset applied, mm.
    pub pencil_offset_mm: f64,
    /// The simplification tolerance applied, mm.
    pub simplify_mm: Option<f64>,
    /// Top-level contours that are cut (windows with their holes, cut marks, Frame).
    pub paths: u32,
    /// Vertices of those contours (curves flattened at 0.05 mm).
    pub nodes: u32,
    /// Cut marks that do not lie inside the Frame and outside the design (S07).
    pub misplaced_marks: u32,
}

/// One extra file of a stencil export: a two-layer half or a mat section.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactPart {
    /// Appended to the file stem: `_overs`, `_unders`, `_s01`, `_overs_s01`, …
    pub name_suffix: String,
    /// The file.
    pub bytes: Vec<u8>,
    /// Its Frame size `[w, h]`, mm.
    pub size_mm: [f64; 2],
    /// Its cut contours.
    pub paths: u32,
}

// ───────────────────────────── helpers ─────────────────────────────

pub(crate) fn ov() -> IntOverlay {
    IntOverlay::new(&Tolerances::default())
}

pub(crate) fn pt(p: [f64; 2]) -> Point {
    Point::new(p[0], p[1])
}

pub(crate) fn arr(p: Point) -> [f64; 2] {
    [crate::report::round3(p.x), crate::report::round3(p.y)]
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// True when `b` reaches the Frame boundary (within 2 µm).
pub(crate) fn touches(b: Rect, f: Rect) -> bool {
    let e = 2e-3;
    (b.x0 - f.x0).abs() < e || (b.y0 - f.y0).abs() < e || (f.x1 - b.x1).abs() < e || (f.y1 - b.y1).abs() < e
}

fn push_contour(p: &mut BezPath, c: &[Point]) {
    if c.len() < 3 {
        return;
    }
    p.move_to(c[0]);
    for q in &c[1..] {
        p.line_to(*q);
    }
    p.close_path();
}

/// A polygon as a compound path: holes first, then the outline (cut order
/// "holes before outlines").
pub(crate) fn polygon_path(g: &Polygon) -> BezPath {
    let mut p = BezPath::new();
    for h in &g.holes {
        push_contour(&mut p, h);
    }
    push_contour(&mut p, &g.outer);
    p
}

pub(crate) fn rect_path(r: Rect) -> BezPath {
    let mut p = BezPath::new();
    push_contour(
        &mut p,
        &[Point::new(r.x0, r.y0), Point::new(r.x1, r.y0), Point::new(r.x1, r.y1), Point::new(r.x0, r.y1)],
    );
    p
}

/// A point inside a polygon (the midpoint of the widest chord of a
/// horizontal scanline near the middle), or `None` for an empty one.
pub(crate) fn interior_point(g: &Polygon) -> Option<Point> {
    let b = g.bounds()?;
    let mut best: Option<(f64, Point)> = None;
    for k in [0.5, 0.37, 0.63, 0.25, 0.75, 0.13, 0.87] {
        // Off the 1 µm grid so the scanline never passes through a vertex.
        let y = b.y0 + b.height() * k + 1.234_567e-4;
        let mut xs: Vec<f64> = Vec::new();
        for c in g.contours() {
            let n = c.len();
            for i in 0..n {
                let (p, q) = (c[i], c[(i + 1) % n]);
                if (p.y > y) != (q.y > y) {
                    xs.push(p.x + (y - p.y) * (q.x - p.x) / (q.y - p.y));
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        for w in xs.as_chunks::<2>().0 {
            let len = w[1] - w[0];
            if best.is_none_or(|(l, _)| len > l) {
                best = Some((len, Point::new(0.5 * (w[0] + w[1]), y)));
            }
        }
        if best.is_some_and(|(l, _)| l > 0.05) {
            break;
        }
    }
    best.map(|(_, p)| p)
}

fn largest(p: &Polys) -> Option<&Polygon> {
    p.polygons.iter().max_by(|a, b| a.area().total_cmp(&b.area()))
}

/// A point inside an Island (its largest polygon), else its centroid.
pub(crate) fn island_point(i: &Island) -> Point {
    largest(&i.polygon).and_then(interior_point).unwrap_or(i.centroid)
}

/// The pencil offset of a stencil export: the spec's, else the Material's
/// calibration, else the tracing tool's default.
pub(crate) fn pencil_of(spec: &StencilSpec, material: Option<&Material>) -> f64 {
    spec.pencil_offset_mm
        .or_else(|| material.and_then(|m| m.pencil_offset_mm.as_ref()).map(|g| g.value))
        .unwrap_or(spec.tool.offset_mm())
}

// ───────────────────────────── build ─────────────────────────────

/// Why the stencil could not be built.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum BuildError {
    Fab(Error),
    /// geom refused the pencil inset: the largest safe offset.
    OffsetRefused {
        requested: f64,
        max_mm: f64,
    },
}

impl From<BuildError> for Error {
    fn from(e: BuildError) -> Error {
        match e {
            BuildError::Fab(e) => e,
            BuildError::OffsetRefused { .. } => Error::InvalidGeometry("the pencil offset would close a window"),
        }
    }
}

/// True when the Scene carries geom's stencil analysis.
pub(crate) fn has_analysis(scene: &Scene) -> bool {
    scene.frame.is_some() && scene.items.iter().any(|i| i.role == Role::Window)
}

/// The Scene with geom's stencil analysis: as given, or computed with
/// `knotwork_geom::stencil_scene` (Frame from `scene.frame`, else the spec's margin).
pub(crate) fn analysed<'a>(scene: &'a Scene, spec: &StencilSpec) -> Result<Cow<'a, Scene>, Error> {
    crate::require_full_scene(scene)?;
    if scene.mode != GeometryMode::True {
        return Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode });
    }
    if has_analysis(scene) {
        return Ok(Cow::Borrowed(scene));
    }
    let b = scene.bounds;
    let margin = match scene.frame {
        Some(f) => (b.x0 - f.x0).min(b.y0 - f.y0).min(f.x1 - b.x1).min(f.y1 - b.y1),
        None => spec.frame_margin_mm,
    };
    let margin = finite(margin).filter(|m| *m >= 0.0).ok_or(Error::InvalidGeometry("frame margin"))?;
    knotwork_geom::stencil_scene(scene, margin, &Tolerances::default())
        .map(Cow::Owned)
        .map_err(|_| Error::InvalidGeometry("stencil analysis failed"))
}

/// The Islands of a graph, in [`IslandGraph::islands`] order, with the
/// polygons of the Scene's `Island` items (same order).
fn islands_of(graph: Option<&IslandGraph>, polys: &[Polys]) -> Vec<Island> {
    let Some(g) = graph else { return Vec::new() };
    g.islands()
        .into_iter()
        .enumerate()
        .map(|(k, members)| {
            let first = &g.nodes[members[0]];
            let (mut area, mut c) = (0.0f64, Vec2::ZERO);
            for &m in &members {
                let n = &g.nodes[m];
                let a = if n.area_mm2.is_finite() { n.area_mm2.max(0.0) } else { 0.0 };
                if a > 0.0 && n.centroid.x.is_finite() && n.centroid.y.is_finite() {
                    c += n.centroid.to_vec2() * a;
                    area += a;
                }
            }
            let centroid = if area > 0.0 { (c / area).to_point() } else { first.centroid };
            Island {
                id: u32::try_from(first.component).unwrap_or(u32::MAX),
                area_mm2: area,
                centroid,
                nearest_material: first.nearest_material,
                polygon: polys.get(k).cloned().unwrap_or_default(),
            }
        })
        .collect()
}

/// The bridge rectangle of an `AddBridge` edit, extended 0.2 mm into the
/// Island and into the material so it surely crosses the window.
pub(crate) fn bridge_rect(from: Point, to: Point, width_mm: f64) -> Option<Polys> {
    let d = to - from;
    let len = d.hypot();
    let w = finite(width_mm).filter(|w| *w > 0.0)?;
    if !(len.is_finite() && len > 1e-6) {
        return None;
    }
    let u = d / len;
    let n = Vec2::new(-u.y, u.x) * (0.5 * w);
    let (a, b) = (from - u * 0.2, to + u * 0.2);
    let c = vec![a + n, b + n, b - n, a - n];
    Some(Polys::from_contours(&[c], &Tolerances::default()))
}

pub(crate) type Windows = Vec<(Polygon, Provenance)>;

fn apply_edit(ov: &IntOverlay, windows: &mut Windows, islands: &[Island], e: &StencilEdit) {
    match *e {
        StencilEdit::MergeIsland { at } => {
            let p = pt(at);
            let Some(isl) = islands.iter().find(|i| i.polygon.contains(p)) else { return };
            // Grown by 5 µm so the union surely closes over the shared edges.
            let grown = ov.buffer(&isl.polygon, 0.005);
            let Some(bb) = grown.bounds() else { return };
            let (mut parts, mut prov, mut out): (Vec<Polys>, Option<Provenance>, Windows) =
                (vec![grown], None, Vec::new());
            let mut at_idx = None;
            for (g, pv) in windows.drain(..) {
                if g.bounds().is_some_and(|b| b.overlaps(bb)) {
                    prov.get_or_insert(pv);
                    at_idx.get_or_insert(out.len());
                    parts.push(g.into());
                } else {
                    out.push((g, pv));
                }
            }
            let merged = ov.union_all(&parts);
            let k = at_idx.unwrap_or(out.len());
            let pv = prov.unwrap_or_default();
            for (j, g) in merged.polygons.into_iter().enumerate() {
                out.insert(k + j, (g, pv));
            }
            *windows = out;
        }
        StencilEdit::AddBridge { from, to, width_mm } => {
            let Some(rect) = bridge_rect(pt(from), pt(to), width_mm) else { return };
            let Some(rb) = rect.bounds() else { return };
            let mut out: Windows = Vec::with_capacity(windows.len() + 1);
            for (g, pv) in windows.drain(..) {
                if g.bounds().is_some_and(|b| b.overlaps(rb)) {
                    for q in ov.difference(&g.into(), &rect).polygons {
                        out.push((q, pv));
                    }
                } else {
                    out.push((g, pv));
                }
            }
            *windows = out;
        }
    }
}

/// Re-tests the Islands on the cut geometry after edits: an Island whose
/// interior lies in material reaching the Frame is connected; one whose
/// interior is no longer material was merged. Returns the remaining Islands
/// and the updated graph.
fn retest(
    ov: &IntOverlay,
    frame: Rect,
    windows: &Windows,
    islands: Vec<Island>,
    graph: Option<IslandGraph>,
) -> (Vec<Island>, Option<IslandGraph>) {
    let all = Polys { polygons: windows.iter().map(|w| w.0.clone()).collect() };
    let material = ov.difference(&Polys::from_rect(frame), &all);
    let boxes: Vec<Rect> = material.polygons.iter().map(|g| g.bounds().unwrap_or(Rect::ZERO)).collect();
    let mut removed: Vec<u32> = Vec::new();
    let mut connected: Vec<u32> = Vec::new();
    let mut left: Vec<Island> = Vec::new();
    for isl in islands {
        let p = island_point(&isl);
        let hit = (0..material.len()).find(|&k| boxes[k].contains(p) && material.polygons[k].contains(p));
        match hit {
            None => removed.push(isl.id),
            Some(k) if touches(boxes[k], frame) => connected.push(isl.id),
            Some(_) => left.push(isl),
        }
    }
    let Some(mut g) = graph else { return (left, None) };
    let frame_comp = g.nodes.iter().find(|n| n.touches_frame).map(|n| n.component);
    let n = g.nodes.len();
    let mut remap = vec![usize::MAX; n];
    let mut nodes = Vec::with_capacity(n);
    for (i, node) in g.nodes.iter().enumerate() {
        let comp = u32::try_from(node.component).unwrap_or(u32::MAX);
        if removed.contains(&comp) {
            continue;
        }
        remap[i] = nodes.len();
        let mut node = node.clone();
        if connected.contains(&comp) {
            node.touches_frame = true;
            node.component = frame_comp.unwrap_or(node.component);
        }
        nodes.push(node);
    }
    for node in &mut nodes {
        node.component = remap.get(node.component).copied().filter(|c| *c != usize::MAX).unwrap_or(node.component);
    }
    g.edges = g
        .edges
        .iter()
        .filter(|(a, b, _)| remap[*a] != usize::MAX && remap[*b] != usize::MAX)
        .map(|&(a, b, e)| (remap[a], remap[b], e))
        .collect();
    g.nodes = nodes;
    for isl in &mut left {
        let old = isl.id as usize;
        if let Some(&r) = remap.get(old).filter(|r| **r != usize::MAX) {
            isl.id = u32::try_from(r).unwrap_or(u32::MAX);
        }
    }
    (left, Some(g))
}

/// The pencil inset of every window (per window, so provenance survives).
pub(crate) fn inset_windows(windows: &Windows, delta: f64, gap_mm: f64) -> Result<Windows, BuildError> {
    let mut out = Vec::with_capacity(windows.len());
    let mut refused: Option<f64> = None;
    for (g, pv) in windows {
        match apply_offset_with_gap(&g.clone().into(), delta, OffsetKind::PencilInset, gap_mm) {
            Ok(r) => out.extend(r.polygons.into_iter().map(|q| (q, *pv))),
            Err(knotwork_geom::Error::OffsetTooLarge { max_mm, .. }) => {
                refused = Some(refused.map_or(max_mm, |m: f64| m.min(max_mm)));
            }
            Err(_) => return Err(BuildError::Fab(Error::InvalidGeometry("pencil offset"))),
        }
    }
    match refused {
        Some(max_mm) => Err(BuildError::OffsetRefused { requested: delta, max_mm }),
        None => Ok(out),
    }
}

/// Builds the stencil; `with_inset = false` skips the pencil inset (the
/// geometry validation falls back to when geom refuses the offset).
pub(crate) fn build(
    scene: &Scene,
    spec: &StencilSpec,
    material: Option<&Material>,
    profile: &Profile,
    with_inset: bool,
) -> Result<StencilGeometry, BuildError> {
    let base = analysed(scene, spec).map_err(BuildError::Fab)?;
    let base: &Scene = &base;
    let frame = base.frame.ok_or(BuildError::Fab(Error::InvalidGeometry("no frame")))?;
    if ![frame.x0, frame.y0, frame.x1, frame.y1].iter().all(|v| v.is_finite()) {
        return Err(BuildError::Fab(Error::InvalidGeometry("non-finite frame")));
    }
    let tol = Tolerances::default();
    let ov = ov();
    let mut windows: Windows = Vec::new();
    let mut island_polys: Vec<Polys> = Vec::new();
    for it in &base.items {
        match it.role {
            Role::Window => windows.extend(Polys::from_path(&it.path, &tol).polygons.into_iter().map(|g| (g, it.prov))),
            Role::Island => island_polys.push(Polys::from_path(&it.path, &tol)),
            _ => {}
        }
    }
    let mut graph = base.islands.clone();
    let mut islands = islands_of(graph.as_ref(), &island_polys);
    if !spec.edits.is_empty() {
        for e in &spec.edits {
            apply_edit(&ov, &mut windows, &islands, e);
        }
        (islands, graph) = retest(&ov, frame, &windows, islands, graph);
    }
    let design_windows: Vec<Polygon> = windows.iter().map(|w| w.0.clone()).collect();
    let delta = pencil_of(spec, material);
    let delta = if delta.is_finite() { delta.max(0.0) } else { 0.0 };
    let applied = if with_inset && delta > 0.0 { delta } else { 0.0 };
    if applied > 0.0 {
        windows = inset_windows(&windows, applied, base.gap_mm)?;
    }
    let design = base.bounds;
    let (marks, misplaced) = registration(spec, material, frame, design);
    let bridge_at = base
        .bridges
        .iter()
        .map(|b| base.crossings.iter().find(|c| c.index == b.crossing).map_or(Point::ZERO, |c| c.at))
        .collect();
    let pieces = graph.as_ref().map_or(0, |g| {
        let mut c: Vec<usize> = g.nodes.iter().map(|n| n.component).collect();
        c.sort_unstable();
        c.dedup();
        u32::try_from(c.len()).unwrap_or(u32::MAX)
    });
    let (window_polys, window_prov): (Vec<Polygon>, Vec<Provenance>) = windows.into_iter().unzip();
    let mut g = StencilGeometry {
        frame,
        design,
        windows: window_polys,
        window_prov,
        design_windows,
        bridges: base.bridges.clone(),
        bridge_at,
        islands,
        graph,
        marks,
        pieces,
        cut_order: Vec::new(),
        pencil_offset_mm: applied,
        simplify_mm: None,
        paths: 0,
        nodes: 0,
        misplaced_marks: misplaced,
    };
    if let Some(t) = spec.simplify_mm.and_then(finite).filter(|t| *t > 0.0) {
        simplify(&mut g, t);
    }
    g.cut_order = cut_order(&g.windows, &g.marks, spec.cut_order.unwrap_or(profile.cut_order));
    g.recount();
    Ok(g)
}

/// The Cut-stencil geometry of a True-mode Scene:
/// Frame, windows (with the user's edits and the pencil inset), Bridges and
/// Islands from geom's analysis (computed with `knotwork_geom::stencil_scene`
/// when the Scene lacks it), registration marks, simplification and cut
/// order. Errors: [`Error::WrongGeometryMode`] for a Painted Scene,
/// [`Error::InvalidGeometry`] when geom refuses the pencil offset (validation
/// reports it as C12 with the largest safe offset).
pub fn stencil(
    scene: &Scene,
    spec: &StencilSpec,
    material: &Material,
    profile: &Profile,
) -> Result<StencilGeometry, Error> {
    build(scene, spec, Some(material), profile, true).map_err(Error::from)
}

impl StencilGeometry {
    /// Recomputes [`Self::paths`] and [`Self::nodes`].
    pub fn recount(&mut self) {
        let mut paths = 1usize; // the Frame
        let mut nodes = 4usize;
        for w in &self.windows {
            paths += 1 + w.holes.len();
            nodes += w.contours().map(Vec::len).sum::<usize>();
        }
        for m in self.marks.iter().filter(|m| m.is_cut()) {
            paths += m.path.elements().iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count();
            nodes += knotwork_geom::flatten(&m.path, 0.05).len();
        }
        self.paths = u32::try_from(paths).unwrap_or(u32::MAX);
        self.nodes = u32::try_from(nodes).unwrap_or(u32::MAX);
    }
}

// ───────────────────────────── registration ─────────────────────────────

/// Size of the asymmetry notch (derived).
pub const NOTCH_MM: f64 = 1.5;

fn crosshair(c: Point, arm: f64, slot: f64) -> BezPath {
    let (a, s) = (0.5 * arm, 0.5 * slot);
    let pts =
        [(-s, -a), (s, -a), (s, -s), (a, -s), (a, s), (s, s), (s, a), (-s, a), (-s, s), (-a, s), (-a, -s), (-s, -s)];
    let mut p = BezPath::new();
    push_contour(&mut p, &pts.map(|(x, y)| Point::new(c.x + x, c.y + y)));
    p
}

fn square(c: Point, side: f64) -> BezPath {
    rect_path(Rect::from_center_size(c, (side, side)))
}

/// The registration marks of a stencil: emitted when a
/// repeat length is set, for two-layer sets, or on request
/// (`registration_pair`). With a repeat `L`: a start and an end mark in
/// the margin beside the design, `L` apart along the long axis, centred on the
/// design. Without: a pair at the midpoints of the two margins of the long
/// axis. Returns the marks and how many are misplaced (outside the Frame or
/// over the design).
pub(crate) fn registration(
    spec: &StencilSpec,
    material: Option<&Material>,
    frame: Rect,
    design: Rect,
) -> (Vec<Mark>, u32) {
    let wanted = spec.repeat_mm.is_some() || spec.registration_pair || spec.two_layer.is_some();
    if spec.registration == RegistrationKind::None || !wanted {
        return (Vec::new(), 0);
    }
    let min_feature = material.and_then(|m| m.min_feature_mm.as_ref()).map_or(1.0, |g| g.value);
    let (kind, ext) = match spec.registration {
        RegistrationKind::CrosshairSlots { arm_mm, slot_mm } => {
            let arm = finite(arm_mm).filter(|a| *a > 0.0).unwrap_or(6.0);
            let slot = slot_mm.and_then(finite).filter(|s| *s > 0.0).unwrap_or(1.0f64.max(min_feature));
            (MarkKind::Crosshair, (0.5 * arm, slot))
        }
        RegistrationKind::PencilTick { dia_mm } => {
            let d = finite(dia_mm).filter(|d| *d > 0.0).unwrap_or(2.0);
            (MarkKind::Tick, (0.5 * d, d))
        }
        RegistrationKind::None => return (Vec::new(), 0),
    };
    let (half, size) = ext;
    let horizontal = design.width() >= design.height();
    // (along, across) → world.
    let at = |u: f64, v: f64| if horizontal { Point::new(u, v) } else { Point::new(v, u) };
    let (d0, d1, f0, f1) = if horizontal {
        (design.x0, design.x1, frame.x0, frame.x1)
    } else {
        (design.y0, design.y1, frame.y0, frame.y1)
    };
    let (c0, c1, g0, g1) = if horizontal {
        (design.y0, design.y1, frame.y0, frame.y1)
    } else {
        (design.x0, design.x1, frame.x0, frame.x1)
    };
    let mid_u = 0.5 * (d0 + d1);
    let (u_s, u_e, v, v_flip) = match spec.repeat_mm.and_then(finite).filter(|l| *l > 0.0) {
        Some(l) => (mid_u - 0.5 * l, mid_u + 0.5 * l, 0.5 * (g0 + c0), 0.5 * (c1 + g1)),
        None => {
            let mid_v = 0.5 * (c0 + c1);
            (0.5 * (f0 + d0), 0.5 * (d1 + f1), mid_v, mid_v + 0.25 * (c1 - c0))
        }
    };
    let shape = |c: Point| match kind {
        MarkKind::Tick => Circle::new(c, half).to_path(0.01),
        _ => crosshair(c, 2.0 * half, size),
    };
    let notch_at = |c: Point, mirrored: bool| {
        let dx = half + 1.0 + 0.5 * NOTCH_MM;
        let dy = -(half - 0.5 * NOTCH_MM).max(0.5 * NOTCH_MM);
        Point::new(c.x + if mirrored { -dx } else { dx }, c.y + dy)
    };
    let mut marks = Vec::new();
    let mut add = |flip: bool, v: f64| {
        for (i, u) in [u_s, u_e].into_iter().enumerate() {
            let c = at(u, v);
            marks.push(Mark { kind, at: c, path: shape(c), flip });
            if i == 0 && (spec.asymmetry_notch || flip) {
                let n = notch_at(c, flip);
                marks.push(Mark { kind: MarkKind::Notch, at: n, path: square(n, NOTCH_MM), flip });
            }
            if flip {
                let h = 3.0;
                let o = Point::new(c.x - 0.5 * crate::font::label_width("F", h), c.y + half + 1.0 + h);
                marks.push(Mark { kind: MarkKind::Label, at: o, path: crate::font::stroke_label(o, "F", h), flip });
            }
        }
    };
    add(false, v);
    if spec.flip_set {
        add(true, v_flip);
    }
    let misplaced = marks.iter().filter(|m| m.is_cut() && misplaced(m, frame, design)).count();
    (marks, u32::try_from(misplaced).unwrap_or(u32::MAX))
}

/// A cut mark is misplaced when it is not inside the Frame (with 1 mm of
/// material) or overlaps the design (S07).
fn misplaced(m: &Mark, frame: Rect, design: Rect) -> bool {
    let b = m.path.bounding_box();
    let inside = b.x0 >= frame.x0 + 1.0 && b.y0 >= frame.y0 + 1.0 && b.x1 <= frame.x1 - 1.0 && b.y1 <= frame.y1 - 1.0;
    !inside || b.overlaps(design) || !b.is_finite()
}

// ───────────────────────────── order and simplify ─────────────────────────────

/// The cut order: cut marks first, then the
/// windows — `InnerFirst`: containment depth descending, then area
/// ascending; `SmallFirst`: area ascending; `AsIs`: as found — then the Frame.
pub(crate) fn cut_order(windows: &[Polygon], marks: &[Mark], order: CutOrder) -> Vec<CutRef> {
    let mut out: Vec<CutRef> = marks
        .iter()
        .enumerate()
        .filter(|(_, m)| m.is_cut())
        .map(|(i, _)| CutRef::Mark(u32::try_from(i).unwrap_or(u32::MAX)))
        .collect();
    let areas: Vec<f64> = windows.iter().map(Polygon::area).collect();
    let mut idx: Vec<usize> = (0..windows.len()).collect();
    match order {
        CutOrder::AsIs => {}
        CutOrder::SmallFirst => idx.sort_by(|&a, &b| areas[a].total_cmp(&areas[b]).then(a.cmp(&b))),
        CutOrder::InnerFirst => {
            // Each window probed at its first vertex; a window with none is at
            // depth 0 (its probe is never inside anything).
            let contours: Vec<&[Point]> = windows.iter().map(|g| g.outer.as_slice()).collect();
            let probes: Vec<Point> =
                windows.iter().map(|g| g.outer.first().copied().unwrap_or(Point::new(f64::NAN, f64::NAN))).collect();
            let depth = nesting_depths(&contours, &probes);
            idx.sort_by(|&a, &b| depth[b].cmp(&depth[a]).then(areas[a].total_cmp(&areas[b])).then(a.cmp(&b)));
        }
    }
    out.extend(idx.into_iter().map(|i| CutRef::Window(u32::try_from(i).unwrap_or(u32::MAX))));
    out.push(CutRef::Frame);
    out
}

/// Ramer–Douglas–Peucker on an open polyline (iterative).
fn rdp(p: &[Point], tol: f64) -> Vec<Point> {
    let n = p.len();
    if n < 3 {
        return p.to_vec();
    }
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    let mut stack = vec![(0usize, n - 1)];
    while let Some((a, b)) = stack.pop() {
        let (mut far, mut dmax) = (a, 0.0f64);
        for (i, q) in p.iter().enumerate().take(b).skip(a + 1) {
            let d = dist_to_segment(*q, p[a], p[b]);
            if d > dmax {
                (far, dmax) = (i, d);
            }
        }
        if dmax > tol && far > a {
            keep[far] = true;
            stack.push((a, far));
            stack.push((far, b));
        }
    }
    p.iter().zip(keep).filter(|(_, k)| *k).map(|(q, _)| *q).collect()
}

/// RDP on a closed contour: split at its first point and the point farthest
/// from it; contours that would collapse below a triangle are kept.
fn rdp_closed(c: &[Point], tol: f64) -> Vec<Point> {
    let n = c.len();
    if n <= 4 {
        return c.to_vec();
    }
    let far = (1..n).max_by(|&a, &b| (c[a] - c[0]).hypot2().total_cmp(&(c[b] - c[0]).hypot2())).unwrap_or(n / 2);
    let mut a = rdp(&c[..=far], tol);
    let mut tail: Vec<Point> = c[far..].to_vec();
    tail.push(c[0]);
    let b = rdp(&tail, tol);
    a.pop();
    a.extend_from_slice(&b[..b.len() - 1]);
    if a.len() < 3 { c.to_vec() } else { a }
}

/// Simplifies the windows with Ramer–Douglas–Peucker at `tol_mm` after the pencil inset and returns the new `(paths, nodes)`.
/// Contours never drop below a triangle, so the path count is unchanged —
/// only the node count falls.
pub fn simplify(geom: &mut StencilGeometry, tol_mm: f64) -> (u32, u32) {
    if tol_mm.is_finite() && tol_mm > 0.0 {
        for w in &mut geom.windows {
            w.outer = rdp_closed(&w.outer, tol_mm);
            for h in &mut w.holes {
                *h = rdp_closed(h, tol_mm);
            }
        }
        geom.simplify_mm = Some(tol_mm);
    }
    geom.recount();
    (geom.paths, geom.nodes)
}

// ───────────────────────────── scenes ─────────────────────────────

fn item(path: BezPath, role: Role, layer: Layer, prov: Provenance) -> SceneItem {
    SceneItem { path, role, layer, prov, z: 0 }
}

/// The stencil as a Scene (validation and the Stencil preview): `Window`
/// items in cut order on `Layer::Cut` (cut registration marks first — they are
/// cut away like windows), the `Frame` on `Layer::Frame`, labels as `Mark`
/// items on `Layer::Score`,
/// and for the preview the design edge (`Mark`), `Island` and `Bridge` items
/// on `Layer::Preview`. Bridge metrics and the (updated) Island graph are
/// carried over; `bounds` stay the design's and `frame` is the Frame.
pub fn stencil_preview_scene(scene: &Scene, geom: &StencilGeometry) -> Scene {
    let mut items = Vec::new();
    for c in &geom.cut_order {
        match *c {
            CutRef::Mark(i) => {
                let m = &geom.marks[i as usize];
                // A slot is cut away like a window (the preview shows it as a hole;
                // validation counts it on the Cut layer and as a waste piece).
                items.push(item(m.path.clone(), Role::Window, Layer::Cut, Provenance::default()));
            }
            CutRef::Window(i) => {
                let i = i as usize;
                items.push(item(polygon_path(&geom.windows[i]), Role::Window, Layer::Cut, geom.window_prov[i]));
            }
            CutRef::Frame => items.push(item(rect_path(geom.frame), Role::Frame, Layer::Frame, Provenance::default())),
        }
    }
    for m in geom.marks.iter().filter(|m| !m.is_cut()) {
        items.push(item(m.path.clone(), Role::Mark, Layer::Score, Provenance::default()));
    }
    if geom.pencil_offset_mm > 0.0 {
        let mut p = BezPath::new();
        for g in &geom.design_windows {
            p.extend(polygon_path(g));
        }
        items.push(item(p, Role::Mark, Layer::Preview, Provenance::default()));
    }
    for (k, isl) in geom.islands.iter().enumerate() {
        let prov = Provenance { piece: u32::try_from(k).unwrap_or(u32::MAX), ..Provenance::default() };
        items.push(item(isl.polygon.to_bezpath(), Role::Island, Layer::Preview, prov));
    }
    let base_bridges: Vec<SceneItem> = scene.items.iter().filter(|i| i.role == Role::Bridge).cloned().collect();
    items.extend(base_bridges);
    let mut out = scene_with_items(scene, items, geom.design);
    out.frame = Some(geom.frame);
    out.islands = geom.graph.clone();
    if scene.bridges.is_empty() {
        out.bridges = geom.bridges.clone();
    }
    out
}

/// The Scene `knotwork_render` writes: only the cut and scored geometry, Strand
/// data cleared so no Strand pass draws. Filled Profiles (Cricut) get one
/// even-odd compound path; stroked ones one path per contour group in cut
/// order with the Frame last on `Layer::Frame`.
fn emission_scene(scene: &Scene, geom: &StencilGeometry, profile: &Profile) -> Scene {
    let filled = profile.layer(Layer::Cut).is_some_and(|l| l.fill.is_some());
    let reg_layer = match profile.registration_output {
        RegOutput::Cut => Some(Layer::Cut),
        RegOutput::ToolLayer => Some(Layer::Registration),
        RegOutput::Omit => None,
    };
    let mut items = Vec::new();
    let mut compound = BezPath::new();
    for c in &geom.cut_order {
        match *c {
            CutRef::Mark(i) => {
                let m = &geom.marks[i as usize];
                match reg_layer {
                    Some(Layer::Cut) if filled => compound.extend(m.path.iter()),
                    Some(l) => items.push(item(m.path.clone(), Role::Mark, l, Provenance::default())),
                    None => {}
                }
            }
            CutRef::Window(i) => {
                let i = i as usize;
                let p = polygon_path(&geom.windows[i]);
                if filled {
                    compound.extend(p.iter());
                } else {
                    items.push(item(p, Role::Window, Layer::Cut, geom.window_prov[i]));
                }
            }
            CutRef::Frame => {
                if filled {
                    compound.extend(rect_path(geom.frame).iter());
                } else {
                    items.push(item(rect_path(geom.frame), Role::Frame, Layer::Frame, Provenance::default()));
                }
            }
        }
    }
    if filled {
        items.insert(0, item(compound, Role::Window, Layer::Cut, Provenance::default()));
    }
    if profile.layer(Layer::Score).is_some() {
        for m in geom.marks.iter().filter(|m| !m.is_cut()) {
            items.push(item(m.path.clone(), Role::Mark, Layer::Score, Provenance::default()));
        }
    }
    let mut s = scene_with_items(scene, items, geom.design);
    s.frame = Some(geom.frame);
    s.strands.clear();
    s.crossings.clear();
    s.regions.clear();
    s.construction = None;
    s.bridges.clear();
    s.islands = None;
    s.lift = None;
    s.warnings.clear();
    s
}

/// The fabrication SVG of a stencil: `knotwork_render::to_svg` in
/// fabrication mode with the Profile's layer colours, Plain flavour, no
/// titles, ids or generator; `width`/`height` in mm and `viewBox 0 0 W H`
/// (the Frame). C08's forbidden-construct scan runs over the result and an
/// Internal error is returned if it ever fires.
pub fn stencil_svg(
    scene: &Scene,
    geom: &StencilGeometry,
    profile: &Profile,
    style: &knotwork_geom::Style,
) -> Result<String, Error> {
    let s = emission_scene(scene, geom, profile);
    let opts = knotwork_render::SvgOptions {
        flavour: knotwork_render::Flavour::Plain,
        fabrication: true,
        layer_colours: Some(profile.layer_colours()),
        background: knotwork_render::SvgBackground::Transparent,
        a11y: false,
        lang: None,
        ids: false,
        generator: None,
        ..knotwork_render::SvgOptions::default()
    };
    let svg = knotwork_render::to_svg(&s, &knotwork_render::View::finished(), style, &opts).map_err(Error::Render)?;
    if !crate::engine::scan_forbidden(&svg, profile).is_empty() {
        return Err(Error::Internal("forbidden construct in fabrication SVG"));
    }
    Ok(svg)
}

/// The operation layers of a stencil for the DXF writer: cut marks (when the
/// Profile cuts them), windows (holes first) and the Frame on Cut in cut
/// order; tool-layer marks on Registration; labels on Score except for flat
/// single-layer DXF (where they would be cut). Bounds are the Frame.
pub fn stencil_layered(geom: &StencilGeometry, profile: &Profile) -> crate::prepare::Layered {
    let mut l = crate::prepare::Layered::default();
    for c in &geom.cut_order {
        match *c {
            CutRef::Mark(i) => {
                let m = &geom.marks[i as usize];
                match profile.registration_output {
                    RegOutput::Cut => l.cut.push(m.path.clone()),
                    RegOutput::ToolLayer => l.registration.push(m.path.clone()),
                    RegOutput::Omit => {}
                }
            }
            CutRef::Window(i) => l.cut.push(polygon_path(&geom.windows[i as usize])),
            CutRef::Frame => l.cut.push(rect_path(geom.frame)),
        }
    }
    if profile.dxf != Some(crate::profile::DxfFlavour::R13Flat) {
        l.score.extend(geom.marks.iter().filter(|m| !m.is_cut()).map(|m| m.path.clone()));
    }
    l.bounds = geom.frame;
    l
}

/// The file bytes of a stencil geometry in `format`.
pub(crate) fn geometry_bytes(
    scene: &Scene,
    geom: &StencilGeometry,
    profile: &Profile,
    format: crate::Format,
    settings: &crate::ExportSettings,
) -> Result<Vec<u8>, Error> {
    match format {
        crate::Format::Svg => Ok(stencil_svg(scene, geom, profile, &settings.style)?.into_bytes()),
        crate::Format::Dxf => dxf_bytes(geom, profile, settings.arc_tolerance_mm.unwrap_or(0.02)),
        _ => Err(Error::NotImplemented("this format for the Cut stencil purpose")),
    }
}

#[cfg(feature = "dxf")]
fn dxf_bytes(geom: &StencilGeometry, profile: &Profile, tol: f64) -> Result<Vec<u8>, Error> {
    crate::dxf::profile_dxf(&stencil_layered(geom, profile), profile, tol)
}

#[cfg(not(feature = "dxf"))]
fn dxf_bytes(_: &StencilGeometry, _: &Profile, _: f64) -> Result<Vec<u8>, Error> {
    Err(Error::FeatureDisabled("dxf"))
}

// ───────────────────────────── validation staging ─────────────────────────────

/// What validation of a Cut stencil runs on.
pub(crate) struct Staged {
    /// The stencil as a Scene ([`stencil_preview_scene`]).
    pub scene: Scene,
    /// geom refused the pencil inset: (requested, largest safe).
    pub refused: Option<(f64, f64)>,
    /// Cut marks misplaced (S07).
    pub misplaced_marks: u32,
    /// Mat tiling: sections and whether every one fits the mat.
    pub tiles: Option<(usize, bool)>,
    /// Two-layer set requested.
    pub two_layer: bool,
}

/// Stages a Cut stencil for validation; `None` when the Scene lacks geom's
/// stencil analysis or the stencil cannot be built (the plain checks then run
/// on the Scene as given).
pub(crate) fn staged(
    scene: &Scene,
    profile: &Profile,
    material: Option<&Material>,
    settings: &crate::ExportSettings,
) -> Option<Staged> {
    if scene.mode != GeometryMode::True || !has_analysis(scene) {
        return None;
    }
    let spec = settings.stencil.clone().unwrap_or_default();
    let (geom, refused) = match build(scene, &spec, material, profile, true) {
        Ok(g) => (g, None),
        Err(BuildError::OffsetRefused { requested, max_mm }) => {
            (build(scene, &spec, material, profile, false).ok()?, Some((requested, max_mm)))
        }
        Err(BuildError::Fab(_)) => return None,
    };
    let tiles = spec.mat_tiling.as_ref().and_then(|t| {
        let mat = t.mat.clone().or_else(|| profile.bed.clone())?;
        let parts = crate::mat::mat_tiles(&geom, &mat, &spec);
        let fits = parts.iter().all(|p| {
            let (w, h) = (p.frame.width(), p.frame.height());
            mat.fits(w, h) || mat.fits(h, w)
        });
        Some((parts.len(), fits))
    });
    Some(Staged {
        scene: stencil_preview_scene(scene, &geom),
        refused,
        misplaced_marks: geom.misplaced_marks,
        tiles,
        two_layer: spec.two_layer.is_some(),
    })
}

/// The Cut-stencil checks that need the stencil geometry,
/// appended to a report: C12 when geom refused the pencil offset, S07 for
/// misplaced registration marks, and mat tiling turning a C05 bed-fit error
/// into a note when every section fits.
pub(crate) fn stencil_checks(st: &Staged, r: &mut crate::ValidationReport) {
    use crate::report::{CheckCode, FixAction, Measure, Param, Params, Severity};
    use crate::validate::{fix, issue, mm, params};
    if let Some((requested, max)) = st.refused
        && !r.issues.iter().any(|i| i.code == CheckCode::C12 && i.severity == Severity::Error)
    {
        let safe = libm::floor(max.max(0.0) * 100.0) / 100.0;
        let mut i = issue(
            CheckCode::C12,
            Severity::Error,
            "fab-c12-offset-refused",
            params(&[("offset", mm(requested)), ("max", mm(max))]),
        );
        i.measured = Some(Measure::mm(requested));
        i.limit = Some(Measure::mm(max));
        i.fixes.push(fix(
            "set_pencil_offset",
            "fab-fix-set-pencil-offset",
            params(&[("offset", mm(safe))]),
            FixAction::SetPencilOffset { mm: safe },
        ));
        r.issues.push(i);
    }
    if st.misplaced_marks > 0 {
        let mut i = issue(
            CheckCode::S07,
            Severity::Error,
            "fab-s07-marks",
            params(&[("count", Param::Int(i64::from(st.misplaced_marks)))]),
        );
        i.measured = Some(Measure::count(st.misplaced_marks, "marks"));
        i.limit = Some(Measure::count(0, "marks"));
        i.fixes.push(fix(
            "set_frame_margin",
            "fab-fix-set-frame-margin",
            params(&[("margin", mm(20.0))]),
            FixAction::SetFrameMargin { mm: 20.0 },
        ));
        r.issues.push(i);
    }
    let mut notes: Vec<(&'static str, Params)> = Vec::new();
    if let Some((n, true)) = st.tiles
        && n > 1
    {
        // Every section fits the mat: the bed-fit error is answered by the tiling.
        r.issues.retain(|i| !(i.code == CheckCode::C05 && i.severity == Severity::Error));
        r.summary.bed_fit = true;
        notes.push(("fab-note-mat-tiled", params(&[("sections", Param::Int(i64::try_from(n).unwrap_or(0)))])));
    }
    if st.two_layer {
        notes.push(("fab-note-two-layer", Params::new()));
    }
    for (id, p) in notes {
        let id = Cow::Borrowed(id);
        if !r.notes.contains(&id) {
            r.notes.push(id.clone());
        }
        let mut i = issue(CheckCode::S12, Severity::Note, "fab-s12-note", p);
        i.params.insert(Cow::Borrowed("note"), Param::Text(String::from(id.as_ref())));
        r.issues.push(i);
    }
}

// ───────────────────────────── export ─────────────────────────────

/// The Cut-stencil arm of [`crate::export`]: builds the stencil (the same
/// geometry validation ran on) and writes it as SVG or DXF.
pub(crate) fn emit_stencil(
    scene: &Scene,
    profile: &Profile,
    material: Option<&Material>,
    settings: &crate::ExportSettings,
    format: crate::Format,
    report: &crate::ValidationReport,
) -> Result<crate::Artifact, Error> {
    let spec = settings.stencil.clone().unwrap_or_default();
    // A refused offset was reported (C12) and forced through: cut uninset.
    let geom = match build(scene, &spec, material, profile, true) {
        Ok(g) => g,
        Err(BuildError::OffsetRefused { .. }) => build(scene, &spec, material, profile, false)?,
        Err(e) => return Err(e.into()),
    };
    let bytes = geometry_bytes(scene, &geom, profile, format, settings)?;
    Ok(crate::Artifact {
        format,
        mime: format.mime(),
        ext: format.ext(),
        bytes,
        report: report.clone(),
        pages: None,
        notes: Vec::new(),
    })
}

/// The extra files of a stencil export (Artifact `parts`): the
/// overs and unders of a two-layer set (`_overs`, `_unders`) and, when the
/// Frame exceeds the mat and mat tiling is on, its sections (`_s01`, …; per
/// layer for a two-layer set). Empty when neither applies.
pub fn stencil_parts(
    scene: &Scene,
    profile: &Profile,
    material: Option<&Material>,
    settings: &crate::ExportSettings,
) -> Result<Vec<ArtifactPart>, Error> {
    let spec = settings.stencil.clone().unwrap_or_default();
    let format = settings.format.unwrap_or(profile.format);
    let mut sets: Vec<(String, StencilGeometry)> = Vec::new();
    if spec.two_layer.is_some() {
        let (o, u) = crate::two_layer::two_layer_with(scene, &spec, material, profile)?;
        sets.push((String::from("_overs"), o));
        sets.push((String::from("_unders"), u));
    }
    let mat = spec.mat_tiling.as_ref().and_then(|t| t.mat.clone().or_else(|| profile.bed.clone()));
    let mut out = Vec::new();
    let tile = |g: &StencilGeometry| -> Vec<StencilGeometry> {
        match &mat {
            Some(m) => crate::mat::mat_tiles(g, m, &spec),
            None => vec![g.clone()],
        }
    };
    if sets.is_empty() {
        if mat.is_some() {
            let g = match build(scene, &spec, material, profile, true) {
                Ok(g) => g,
                Err(BuildError::OffsetRefused { .. }) => build(scene, &spec, material, profile, false)?,
                Err(e) => return Err(e.into()),
            };
            let tiles = tile(&g);
            if tiles.len() > 1 {
                sets.extend(tiles.into_iter().enumerate().map(|(k, t)| (alloc::format!("_s{:02}", k + 1), t)));
            }
        }
    } else if mat.is_some() {
        let mut tiled = Vec::new();
        for (name, g) in sets {
            let tiles = tile(&g);
            if tiles.len() > 1 {
                tiled.extend(tiles.into_iter().enumerate().map(|(k, t)| (alloc::format!("{name}_s{:02}", k + 1), t)));
            } else {
                tiled.push((name, g));
            }
        }
        sets = tiled;
    }
    for (name, g) in sets {
        let bytes = geometry_bytes(scene, &g, profile, format, settings)?;
        out.push(ArtifactPart {
            name_suffix: name,
            bytes,
            size_mm: [crate::report::round3(g.frame.width()), crate::report::round3(g.frame.height())],
            paths: g.paths,
        });
    }
    Ok(out)
}
