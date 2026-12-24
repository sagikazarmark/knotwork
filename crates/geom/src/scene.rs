//! The Scene: geometry with roles, layers and provenance in mm.

use alloc::string::String;
use alloc::vec::Vec;

use knotwork_core::{Break, StrandFingerprint};
use kurbo::{BezPath, Point, Rect, Vec2};

/// The declared intent of an export (defined here, re-exported by `knotwork-fab`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Purpose {
    /// On-screen display.
    Screen,
    /// True-scale print.
    Print,
    /// Mirrored print for transfer.
    TransferSheet,
    /// Cut stencil.
    CutStencil,
    /// Laser cutting/engraving.
    Laser,
    /// Pen plotter / drag knife.
    Plotter,
    /// CNC routing/carving.
    Cnc,
    /// 3D solid.
    Solid,
    /// Textile chart.
    Chart,
}

impl Purpose {
    /// True for Purposes where Painted under-gaps are acceptable.
    pub const fn allows_painted(self) -> bool {
        matches!(self, Purpose::Screen | Purpose::Print | Purpose::TransferSheet)
    }
}

/// How under-gaps are produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GeometryMode {
    /// Nothing removed; the renderer redraws over segments with a halo.
    Painted,
    /// Under pieces are trimmed into closed outlines.
    True,
}

/// What a Scene item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Role {
    /// One path per Strand, closed iff the Strand is closed.
    Centreline,
    /// The over Pass's centreline between the inter-crossing midpoints around one Crossing.
    OverSegment,
    /// The under centreline between crossings, trimmed by the Gap.
    UnderPiece,
    /// The trimmed-away complement (X-ray).
    UnderHidden,
    /// True mode: the closed outline of what the Gap trimmed away from an
    /// under piece — its sides between the two cuts, closed along the halo's
    /// boundary — the exact complement of the piece's `RibbonBody` parts.
    /// What the X-ray's translucent hidden Ribbon fills, so its ends meet the
    /// visible parts' cuts. Emitted only when both sides leave the halo on
    /// both sides of the crossing; Painted mode emits none (the hidden
    /// centreline stroked at the Width stands in).
    UnderHiddenBody,
    /// Closed outline per part of an inter-crossing piece (True mode): exact
    /// offset curves (lines, cubics within 1 µm) along the sides, straight joins,
    /// and the Painted halo's boundary where an under-gap trims it.
    RibbonBody,
    /// Open polyline per side per part of a piece, the side flattened within
    /// `Tolerances::flatten_mm` (outline and kerb strokes).
    RibbonEdge,
    /// True mode: the cut across an under piece at a Gap boundary — the
    /// halo's boundary from one side's cut point to the other's, the line the
    /// piece's two `RibbonEdge`s end on. Two per Crossing (before and after
    /// it), one where only one side leaves the halo within the piece (then
    /// from that side's cut to the piece's end line). What a Transfer sheet's
    /// stop-cut tick draws. Painted mode emits none.
    GapCut,
    /// Closed polygon per Region.
    RegionFill,
    /// Cusp sub-path.
    Cusp,
    /// Fab marks (scale bar, crop and registration marks).
    Mark,
    /// Stencil Frame.
    Frame,
    /// Stencil window.
    Window,
    /// Stencil Bridge.
    Bridge,
    /// Stencil Island.
    Island,
    /// A Zoomorph glyph fitted at a Strand end: closed contours,
    /// filled even-odd in the Strand's colour (details are holes). Its `z`
    /// is 3 at the Strand's start and 4 at its end.
    Glyph,
    /// The glyph's outline without its neck opening, plus its details: what
    /// kerbs stroke.
    GlyphEdge,
    /// An Ornament: a closed band around the drawing — an annulus
    /// as two circles, filled even-odd in the Ornament's colour and stroked by
    /// the kerbs. No Strand, no Crossing; the Strands layer, after every Strand.
    Ornament,
}

/// Drawing layer, in emission order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Layer {
    /// Region fills.
    Regions,
    /// Construction sheet.
    Construction,
    /// Strands.
    Strands,
    /// Marks.
    Marks,
    /// Cut.
    Cut,
    /// Score.
    Score,
    /// Engrave.
    Engrave,
    /// Frame.
    Frame,
    /// Registration.
    Registration,
    /// Preview only.
    Preview,
}

/// Which Pass of a Crossing an item belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PassKind {
    /// The over Pass.
    Over,
    /// The under Pass.
    Under,
}

/// Where a Scene item came from. Indices are positions in `Scene::strands` /
/// `Scene::crossings`, which equal the Knot's `StrandId` / `CrossingId` — except
/// that a wrapped Source, drawn as its unrolled strip, lists each seam Crossing a
/// second time after the Knot's Crossings (its [`CrossingInfo::index`] is the
/// Knot's `CrossingId`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Provenance {
    /// Strand index.
    pub strand: Option<u32>,
    /// Crossing index.
    pub crossing: Option<u32>,
    /// Over or under.
    pub pass: Option<PassKind>,
    /// Piece index within the Strand (inter-crossing stretches in route order).
    pub piece: u32,
}

/// One path of the Scene.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneItem {
    /// Geometry in mm, +y down.
    pub path: BezPath,
    /// What it is.
    pub role: Role,
    /// Where it is drawn.
    pub layer: Layer,
    /// Where it came from.
    pub prov: Provenance,
    /// Stacking order within its layer.
    pub z: u32,
}

/// Per-Strand summary.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StrandInfo {
    /// Strand index (= `StrandId`).
    pub index: u32,
    /// Stable fingerprint.
    pub fingerprint: StrandFingerprint,
    /// Number of Passes.
    pub crossings: u32,
    /// Closed or open as drawn (a Strand of a wrapped Source that crosses a seam is
    /// drawn open there).
    pub closed: bool,
    /// Centreline length in mm.
    pub length_mm: f64,
    /// Local Width along the Centreline where it varies (`None`:
    /// constant [`Scene::width_mm`]).
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub width: Option<crate::WidthTrack>,
}

/// Per-Crossing summary.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CrossingInfo {
    /// Crossing index (= `CrossingId`; for the second drawing of a seam Crossing of
    /// an unrolled wrapped Source, the Knot's `CrossingId` of the Crossing drawn).
    pub index: u32,
    /// Crossing point in mm.
    pub at: Point,
    /// Strand index of the over Pass.
    pub over: u32,
    /// Strand index of the under Pass.
    pub under: u32,
    /// Unit tangent of the over centreline at the crossing.
    pub over_tangent: Vec2,
    /// Angle between the two centrelines in degrees (90 on a Grid at 45° ports).
    pub angle_deg: f64,
    /// The over Pass's local Width at the Crossing ([`Scene::width_mm`] unless
    /// the Width varies): halos and under-gaps are sized by it.
    pub over_width_mm: f64,
    /// Arc length, along the over Strand's Centreline item, where this
    /// Crossing's `OverSegment` starts (for a variable-width redraw).
    pub over_s_mm: f64,
}

/// Per-Region summary.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RegionInfo {
    /// Region index (= `RegionId`).
    pub index: u32,
    /// Chequerboard class (true for vertex Regions).
    pub parity: bool,
    /// The unbounded Region.
    pub outer: bool,
    /// A representative interior point in mm.
    pub centroid: Point,
}

/// A Pivot on the construction sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConstructionPivot {
    /// Position in mm.
    pub at: Point,
    /// Doubled Grid coordinates.
    pub x: i32,
    /// Doubled Grid coordinates.
    pub y: i32,
    /// The Break there.
    pub brk: Break,
}

/// Construction-sheet data for Grid Sources.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Construction {
    /// Cell pitch in mm.
    pub cell_mm: f64,
    /// Primary dots (cell corners of live cells).
    pub primary_dots: Vec<Point>,
    /// Secondary dots (centres of live cells).
    pub secondary_dots: Vec<Point>,
    /// Every interior Pivot with its Break.
    pub pivots: Vec<ConstructionPivot>,
}

/// Human-readable summary of what the Scene shows.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SceneSummary {
    /// E.g. `"2×3 grid"`, `"free graph, 3 vertices"`.
    pub source_label: String,
    /// `"alternating"`, `"non-alternating"`, `"open"` or `"non-alternating, open"`.
    pub validity: String,
    /// Strand count.
    pub strands: usize,
    /// Crossing count.
    pub crossings: usize,
    /// Region count.
    pub regions: usize,
}

/// Bridge measurement at a Crossing (Cut stencil). Two per Crossing, one
/// on each side of the over Ribbon (see [`crate::BridgeShape`] for the exact
/// definitions of width and length).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BridgeMetric {
    /// Crossing index.
    pub crossing: u32,
    /// The Bridge's neck: narrowest chord across it between its two cut edges
    /// (`g + o` by construction; along the under Centreline at 90°).
    pub min_width_mm: f64,
    /// Extent along the over Centreline: the span across the under Ribbon the
    /// Bridge holds (`≈ w/|sin φ|`).
    pub length_mm: f64,
    /// Index of its `Role::Bridge` item in `Scene::items`.
    pub polygon_idx: usize,
}

/// A piece of stencil material before bridging — a node of the
/// [`IslandGraph`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MaterialPiece {
    /// In a Scene: the index of the `Role::Island` item of the Island this
    /// piece belongs to, or of the `Role::Frame` item when it is connected to
    /// the Frame. In a [`crate::MaterialMap`]: the index in its `pieces`.
    pub polygon_idx: usize,
    /// Area of the piece.
    pub area_mm2: f64,
    /// Area centroid of the piece.
    pub centroid: Point,
    /// True when connected to the Frame through uncut material — directly or
    /// across Bridges. `false` ⇔ the piece is (part of) an Island.
    pub touches_frame: bool,
    /// For an Island piece, the nearest point on material connected to the
    /// Frame (from its boundary sampled every 0.1 mm; where fab's `AddBridge`
    /// goes); for other pieces their `centroid`.
    pub nearest_material: Point,
    /// True when the piece itself reaches the Frame (before bridging only the
    /// outer material does: every other piece is an enclosed Region).
    pub borders_frame: bool,
    /// Its connected component across Bridges (the index of the component's
    /// first node): pieces with equal `component` are one physical piece.
    pub component: usize,
}

/// Material connectivity: nodes are material pieces before
/// bridging, edges the Bridges joining them.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IslandGraph {
    /// Pieces.
    pub nodes: Vec<MaterialPiece>,
    /// Bridges between pieces: `(a, b, bridge)` with `a < b` node indices and
    /// `bridge` the index in `Scene::bridges` (or `MaterialMap::bridges`).
    pub edges: Vec<(usize, usize, usize)>,
}

/// Lift sample for the Solid Purpose.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LiftSample {
    /// Strand index.
    pub strand: u32,
    /// Arc length along the centreline.
    pub t_mm: f64,
    /// Height.
    pub z_mm: f64,
}

/// A non-fatal finding of layout.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Warning {
    /// The inner offset folded and was culled.
    TightTurn {
        /// Strand index.
        strand: u32,
        /// Piece index.
        piece: u32,
    },
    /// `w ≥ (1 − 1/√2)·cell`: neighbouring ribbons touch.
    TouchingWidth {
        /// Width.
        width_mm: f64,
        /// Cell pitch.
        cell_mm: f64,
    },
    /// `w/2 + g + o > cell/(2√2)` on a Grid: the under-gap zone of a Crossing
    /// (the halo the Gap trims) reaches past the midpoint to the
    /// next Crossing along the under Strand, so it cuts into that Crossing's
    /// territory — the turn-backs beside it get notched. The Gap and the
    /// outline must shrink as the Width grows: for a dense weave at Width
    /// 0.5 cell, a Gap of 0.1 Width and an outline of 0.1 Width.
    GapOverlap {
        /// Width.
        width_mm: f64,
        /// Gap.
        gap_mm: f64,
        /// Total outline per side.
        outline_mm: f64,
        /// What `w/2 + g + o` must stay within: half the distance between
        /// consecutive Crossings, `cell/(2√2)`.
        limit_mm: f64,
        /// Cell pitch (the Style panel speaks in cells).
        cell_mm: f64,
    },
    /// `w + 2o > 2·meta_offset` on a Grid with Breaks: the two Strands that
    /// pass a Wall run `2·meta_offset` apart (0.5 cell at the
    /// default offset), so their Ribbons overlap there. Raise the turn offset
    /// or reduce the Width.
    WallOverlap {
        /// Width.
        width_mm: f64,
        /// Total outline per side.
        outline_mm: f64,
        /// Centre-to-centre distance of the two Strands at a Wall.
        spacing_mm: f64,
        /// Cell pitch (the turn offset is a fraction of it).
        cell_mm: f64,
    },
    /// The requested mode could not be honoured.
    ModeForced {
        /// Why.
        reason: String,
    },
    /// A Polar Source whose outermost ring is more than twice as wide (arc length
    /// per cell) as its innermost: a Width in cell units resolves against the
    /// innermost ring, so outer rings look sparse.
    RingRatio {
        /// Outermost over innermost arc length per cell.
        ratio: f64,
    },
    /// The deformation folds the plane over itself somewhere (a non-positive
    /// Jacobian at `probes` of 289 probe points over the frame): Ribbons may
    /// overlap or turn inside out there.
    WarpFolds {
        /// Probe points where it folds.
        probes: u32,
    },
    /// A Zoomorph Termination names a glyph that is neither built in nor in
    /// `LayoutOptions::glyphs`: its end is drawn as a Point.
    MissingGlyph {
        /// The glyph reference.
        glyph: String,
    },
}

/// What ends an open Strand.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum EndKind {
    /// An open-border stub: the strand runs off the panel (butt end).
    RunOff,
    /// A Point Termination (or a Border end): a clean end.
    Point,
    /// A Loop Termination, drawn as a small closed loop at the end.
    Loop,
    /// A Zoomorph Termination: drawn as a Point until glyphs land; the
    /// [`StrandEnd`] is the neck anchor frame its glyph is fitted to.
    Zoomorph {
        /// Glyph id.
        glyph: String,
    },
}

/// One end of an open Strand: its anchor frame.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StrandEnd {
    /// Strand index.
    pub strand: u32,
    /// False for the Strand's start, true for its end.
    pub at_end: bool,
    /// What ends it.
    pub kind: EndKind,
    /// The end point of the centreline (for a Loop: where the loop leaves the strand).
    pub at: Point,
    /// Unit tangent pointing out of the Strand.
    pub tangent: Vec2,
    /// The neck width a glyph is fitted to: the ribbon Width (a glyph may deviate ±5 %).
    pub width_mm: f64,
}

/// Explicit geometry representation, independent of viewport and scheduling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScreenDetail {
    /// Ordinary geometry for every Purpose, including physical Ribbon edges.
    #[default]
    Full,
    /// Complete default Painted Screen display inputs and diagnostics, without
    /// materialized RibbonEdge items. Not physical fabrication geometry.
    Painted,
}

/// The geometry derived from a Knot and a Style for a Purpose. Units are mm, +y down.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Representation produced by the explicit layout request.
    pub detail: ScreenDetail,
    /// Bounds of all items (including ribbon widths and outlines).
    pub bounds: Rect,
    /// Material Frame (Cut stencil / Laser).
    pub frame: Option<Rect>,
    /// The Purpose laid out for.
    pub purpose: Purpose,
    /// The geometry mode produced.
    pub mode: GeometryMode,
    /// Items in canonical order: layer, strand index, piece index, role.
    pub items: Vec<SceneItem>,
    /// Per Strand.
    pub strands: Vec<StrandInfo>,
    /// Per Crossing.
    pub crossings: Vec<CrossingInfo>,
    /// Per Region.
    pub regions: Vec<RegionInfo>,
    /// Construction data (Grid Sources).
    pub construction: Option<Construction>,
    /// Summary.
    pub summary: SceneSummary,
    /// Resolved Width.
    pub width_mm: f64,
    /// Resolved Gap per side.
    pub gap_mm: f64,
    /// Resolved kerb widths, innermost first.
    pub outline_mm: Vec<f64>,
    /// Bridge metrics (Cut stencil, True mode).
    pub bridges: Vec<BridgeMetric>,
    /// Island graph.
    pub islands: Option<IslandGraph>,
    /// Lift (Solid).
    pub lift: Option<Vec<LiftSample>>,
    /// Warnings.
    pub warnings: Vec<Warning>,
    /// The ends of open Strands in Strand order, start before end: run-offs, Point,
    /// Loop and Zoomorph ends with their anchor frames (Zoomorph neck ports).
    pub ends: Vec<StrandEnd>,
}

/// Cooperative disposal of a retired, uniquely owned Scene. Dropping thousands
/// of separately allocated item paths can otherwise occupy one editor task.
/// A caller owns the scheduling: keep this value across yields and call `step`.
/// Dropping it early still disposes the remainder synchronously.
pub struct SceneDisposal {
    scene: Option<Scene>,
}

impl SceneDisposal {
    /// Takes ownership without scanning or cloning the Scene. An editor using
    /// shared Scenes should call this only after recovering unique ownership.
    pub fn new(scene: Scene) -> Self {
        Self { scene: Some(scene) }
    }

    /// Releases at most `budget.max(1)` separately allocated records. Returns
    /// true once empty. Individual allocator frees (including a large single
    /// Centreline path or flat Construction array) remain indivisible.
    pub fn step(&mut self, budget: usize) -> bool {
        let Some(scene) = self.scene.as_mut() else { return true };
        for _ in 0..budget.max(1) {
            if scene.items.pop().is_some() {
                continue;
            }
            if scene.strands.pop().is_some() {
                continue;
            }
            if scene.ends.pop().is_some() {
                continue;
            }
            if scene.warnings.pop().is_some() {
                continue;
            }
            self.scene = None;
            return true;
        }
        false
    }
}

/// A Scene whose items are replaced by `items` and whose bounds are `bounds`: fab
/// uses it to add Frame/Window/Bridge/Mark items — or to drop the
/// Strands-layer ones — before calling render. Every other field is copied.
///
/// Index fields follow their items: when `items` starts with `base.items`
/// (extension) indices are unchanged; otherwise each `BridgeMetric::polygon_idx`
/// and `MaterialPiece::polygon_idx` is remapped to the first item of `items`
/// equal to the one it referenced, or set to `usize::MAX` when that item is gone.
pub fn scene_with_items(base: &Scene, items: Vec<SceneItem>, bounds: Rect) -> Scene {
    let extends = items.len() >= base.items.len() && items[..base.items.len()] == base.items[..];
    let mut out = clone_without_items(base);
    out.bounds = bounds;
    if !extends {
        type Key = (Role, Option<u32>, Option<u32>, u32, u64, u64);
        let key = |it: &SceneItem| -> Key {
            let p = it.path.elements().first().and_then(|e| match *e {
                kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) => Some(p),
                _ => None,
            });
            let (x, y) = p.map_or((0, 0), |p| (p.x.to_bits(), p.y.to_bits()));
            (it.role, it.prov.strand, it.prov.crossing, it.prov.piece, x, y)
        };
        let mut index: alloc::collections::BTreeMap<Key, Vec<usize>> = alloc::collections::BTreeMap::new();
        for (j, it) in items.iter().enumerate() {
            index.entry(key(it)).or_default().push(j);
        }
        let remap = |old: usize| -> usize {
            let Some(it) = base.items.get(old) else { return usize::MAX };
            index.get(&key(it)).and_then(|js| js.iter().copied().find(|&j| items[j] == *it)).unwrap_or(usize::MAX)
        };
        for b in &mut out.bridges {
            b.polygon_idx = remap(b.polygon_idx);
        }
        if let Some(g) = &mut out.islands {
            for n in &mut g.nodes {
                n.polygon_idx = remap(n.polygon_idx);
            }
        }
    }
    out.items = items;
    out
}

/// Clones every field of a Scene except its items (left empty).
fn clone_without_items(s: &Scene) -> Scene {
    Scene {
        detail: s.detail,
        bounds: s.bounds,
        frame: s.frame,
        purpose: s.purpose,
        mode: s.mode,
        items: Vec::new(),
        strands: s.strands.clone(),
        crossings: s.crossings.clone(),
        regions: s.regions.clone(),
        construction: s.construction.clone(),
        summary: s.summary.clone(),
        width_mm: s.width_mm,
        gap_mm: s.gap_mm,
        outline_mm: s.outline_mm.clone(),
        bridges: s.bridges.clone(),
        islands: s.islands.clone(),
        lift: s.lift.clone(),
        warnings: s.warnings.clone(),
        ends: s.ends.clone(),
    }
}

#[cfg(test)]
mod disposal_tests {
    use super::*;

    #[test]
    fn retired_scene_releases_paths_in_bounded_batches() {
        let design = knotwork_core::Design::grid(knotwork_core::GridSource::new(9, 10));
        let scene = crate::layout(
            &design.weave().unwrap(),
            &design,
            &crate::Style::default(),
            Purpose::Screen,
            &crate::LayoutOptions::default(),
        )
        .unwrap();
        let n = scene.items.len();
        let mut disposal = SceneDisposal::new(scene);
        assert!(!disposal.step(7));
        assert_eq!(disposal.scene.as_ref().unwrap().items.len(), n - 7);
        let mut steps = 1;
        while !disposal.step(7) {
            steps += 1;
        }
        assert!(steps >= n / 7);
        assert!(disposal.scene.is_none());
        assert!(disposal.step(0));
    }
}
