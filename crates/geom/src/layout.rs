//! Layout pipeline: frames → centrelines → cusps → ribbons → gaps → Scene.

use alloc::collections::{BTreeSet, VecDeque};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use knotwork_core::{Design, FaceId, Knot, Progress, Source, Validity};
use kurbo::{BezPath, ParamCurveArclen, PathEl, PathSeg, Point, Rect, Shape, Vec2};

use crate::centre::{Cap, CentreBuild, Centreline, Curves};
use crate::deform::{SharedWarp, Warp, WarpBuild, folds, warp_frame};
use crate::embed::{Embedding, GRID_SLIDE_MIN, GridEmbedBuild, embed};
use crate::geo::{Halo, simplify};
use crate::path::{Pos, SegPath, seg_start};
use crate::ribbon::{
    Edge, HalfWidth, OFFSET_TOL, Off, Ribbon, RibbonBuild, V, VK, el_end, offset_point, reversed, side_curve,
};
use crate::stencil::{Inputs as StencilInputs, StencilBuild, scene_parts};
use crate::width::{StrandShape, build_track, strand_half_width};
use crate::{
    BridgeMetric, Construction, ConstructionPivot, CrossingInfo, CurveFamily, Cusp, Error, GeometryMode, IslandGraph,
    Kerb, Layer, LayoutOptions, PassKind, Provenance, Purpose, Quantity, RegionInfo, ResolvedStyle, Role, Scene,
    SceneItem, SceneSummary, StrandInfo, StrokeStyle, Style, Unit, UnitContext, Warning, default_family, mode_for,
    resolve, write_path_data,
};

/// Resolves every Quantity of a Style to mm for a Purpose.
pub fn resolve_style(style: &Style, purpose: Purpose) -> Result<ResolvedStyle, Error> {
    let cell_mm = match style.cell.unit {
        Unit::CellRatio | Unit::WidthRatio | Unit::Stitch => return Err(Error::MissingContext("cell pitch")),
        _ => resolve(style.cell, &UnitContext::default())?,
    };
    if cell_mm.is_nan() || cell_mm <= 0.0 {
        return Err(Error::MissingContext("positive cell pitch"));
    }
    let base = UnitContext { cell_mm, width_mm: None, stitch_mm: None };
    let width_mm = resolve(style.width, &base)?;
    if width_mm.is_nan() || width_mm <= 0.0 {
        return Err(Error::WidthTooLarge { width_mm, cell_mm });
    }
    if width_mm > cell_mm {
        return Err(Error::WidthTooLarge { width_mm, cell_mm });
    }
    let ctx = UnitContext { width_mm: Some(width_mm), ..base };
    let gap_mm = resolve(style.gap, &ctx)?.max(0.0);
    let kerb = |k: &Kerb| -> Result<f64, Error> {
        let v = resolve(k.width, &ctx)?.max(0.0);
        Ok(if k.width.unit == Unit::WidthRatio { v.clamp(0.2, 0.6) } else { v })
    };
    let outline_mm = match &style.stroke {
        StrokeStyle::Ribbon { outline } => outline.iter().map(kerb).collect::<Result<Vec<_>, _>>()?,
        StrokeStyle::DoubleLine { kerb: k, .. } => alloc::vec![kerb(k)?],
        StrokeStyle::Stacked { outlines } => outlines.iter().take(4).map(kerb).collect::<Result<Vec<_>, _>>()?,
        StrokeStyle::Centreline { .. } => Vec::new(),
    };
    let family = style.family.unwrap_or_else(|| default_family(purpose));
    let default_r = 0.34 * cell_mm;
    let (cusp, cusp_radius_mm) = match style.cusp {
        Cusp::Round { r } => {
            let mm = resolve(r, &ctx)?.max(0.0);
            (Cusp::Round { r: Quantity::mm(mm) }, mm)
        }
        c => (c, default_r),
    };
    let turn_radius_mm = match family {
        CurveFamily::ArcLine(al) => resolve(al.turn_radius, &ctx)?.max(0.0),
        CurveFamily::TangentBezier(_) | CurveFamily::Biarc(_) => 0.5 * cell_mm,
    };
    let crossing_angle_deg =
        if style.crossing_angle_deg.is_finite() { style.crossing_angle_deg.clamp(30.0, 60.0) } else { 45.0 };
    Ok(ResolvedStyle {
        family,
        cell_mm,
        width_mm,
        gap_mm,
        outline_mm,
        cusp,
        cusp_radius_mm,
        turn_radius_mm,
        crossing_angle_deg,
    })
}

/// Full pipeline. Deterministic.
pub fn layout(
    knot: &Knot,
    design: &Design,
    style: &Style,
    purpose: Purpose,
    opts: &LayoutOptions,
) -> Result<Scene, Error> {
    LayoutBuilder::new(knot, design, style, purpose, opts)?.finish()
}

/// One Strand's geometry, kept until its items are out.
struct StrandGeom {
    cl: Centreline,
    rib: Ribbon,
    /// Its pieces in route order.
    pieces: Vec<Piece>,
    /// The whole centreline (the Centreline item), until emitted.
    whole: Option<BezPath>,
    whole_bounds: Rect,
    whole_finite: bool,
    /// Its half-width (constant or tracked).
    hw: HalfWidth,
    /// Zoomorph glyphs fitted at its ends (true: at the end).
    glyphs: Vec<(bool, crate::FittedGlyph)>,
}

/// Per Crossing: how wide its under-gap and over redraw are.
#[derive(Clone, Copy, Debug)]
struct Cross {
    /// Gap half-length along the under centreline.
    gap: f64,
    /// OverSegment reach before and after the crossing along the over centreline.
    reach: [f64; 2],
}

/// Where an incremental layout is (see [`LayoutBuilder::step`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Optional centreline-only checkpoint, before ribbon and Crossing work.
    Centrelines,
    /// Centrelines, ribbons and pieces, resuming within each Strand.
    Strands,
    /// Gaps, reaches and (True mode) halos, one Crossing at a time.
    Crossings,
    /// Scene items in canonical order, one piece at a time.
    Items,
    /// The Ornament ring, once the bounds hold every Strand's
    /// items and before Regions and the stencil read them.
    Ornament,
    /// The Construction sheet geometry (Grid Sources).
    Construction,
    /// Region centroids.
    Regions,
    /// Stencil windows, Bridges and the Island graph (Cut stencil / Laser with
    /// `LayoutOptions::with_islands`).
    Stencil,
    /// Everything is ready for [`LayoutBuilder::finish`].
    Done,
}

/// Incremental form of [`layout`]; identical output.
///
/// The work runs in stages — per-Strand centrelines and ribbons, per-Crossing
/// gaps (and True-mode halos), per-piece Scene items emitted directly in
/// canonical order, then Regions — and [`step`](Self::step) advances through
/// all of them in bounded slices, so [`finish`](Self::finish) only moves the
/// assembled parts into the [`Scene`].
pub struct LayoutBuilder {
    reuse_eligible: bool,
    local_reach: bool,
    reuse: Option<crate::reuse::ReuseBuild>,
    checkpoint: bool,
    centrelines: VecDeque<Centreline>,
    centre_build: Option<CentreBuild>,
    warp_build: Option<WarpBuild>,
    ribbon_build: Option<(RibbonBuild, Option<crate::WidthTrack>)>,
    piece_build: PieceBuild,
    knot: Knot,
    rs: ResolvedStyle,
    emb: Embedding,
    embed_build: Option<GridEmbedBuild>,
    purpose: Purpose,
    mode: GeometryMode,
    opts: LayoutOptions,
    construction: Option<Construction>,
    /// The Grid whose Construction is still to be built.
    grid: Option<knotwork_core::GridSource>,
    /// Seam Pivots of a wrapped Source, added to its Construction.
    seam_pivots: Vec<(knotwork_core::Pivot, knotwork_core::Break)>,
    /// For a wrapped Source: the wrapped Knot and the map from the unrolled
    /// drawing's Strands and Crossings back to it.
    unrolled: Option<UnrollMap>,
    source_label: String,
    warnings: Vec<Warning>,
    error: Option<Error>,
    stage: Stage,
    /// The next Strand (Strands, Items) or Crossing (Crossings) of the stage.
    next: usize,
    /// The next piece of Strand `next` (Items).
    piece: usize,
    /// The centreline (and then ribbon) of Strand `next` while it is built.
    pending: Option<(Centreline, Option<(Ribbon, Option<crate::WidthTrack>)>)>,
    /// Cusp items of Strand `next` not yet emitted, by piece (Items).
    cusps: VecDeque<(u32, SceneItem)>,
    item_start: Option<ItemStart>,
    /// Items of the piece being emitted, before ordering by Role.
    batch: Vec<SceneItem>,
    /// Per Strand; `None` once its items are out.
    geoms: Vec<Option<StrandGeom>>,
    /// Per Crossing id: (strand, index) of its under and over Pass.
    find: Vec<[Option<(usize, usize)>; 2]>,
    asm: Assembler,
    strands: Vec<StrandInfo>,
    crossings: Vec<CrossingInfo>,
    items: Vec<SceneItem>,
    bounds: Option<Rect>,
    regions: Vec<RegionInfo>,
    region_build: RegionBuild,
    /// The stencil stage, when enabled (`Some` once it has started).
    stencil_on: bool,
    stencil: Option<StencilBuild>,
    bridges: Vec<BridgeMetric>,
    islands: Option<IslandGraph>,
    ends: Vec<crate::StrandEnd>,
    /// Variable width and the taper length in mm (None: constant Width).
    var: Option<(crate::VariableWidth, f64)>,
    /// The deformation applied to every Centreline.
    warp: Option<SharedWarp>,
    /// The Ornament ring in mm, until it is emitted.
    ring: Option<RingMm>,
    /// The built-in glyphs, parsed on first use.
    builtin_glyphs: Option<crate::GlyphLibrary>,
    /// Glyph references already reported missing.
    missing_glyphs: BTreeSet<String>,
    done: usize,
    total: usize,
    #[cfg(test)]
    trace_all: bool,
    #[cfg(test)]
    reference_reach: bool,
}

impl LayoutBuilder {
    /// Enables exact-input reach reuse, including population on a cold layout.
    /// Only plain closed integer-row Grids with the default Style and Screen /
    /// Painted geometry participate. Other inputs use the fresh pipeline.
    /// Snapshots retain at most three bounded generations (8 MiB estimated in
    /// total); a running builder can additionally hold one 8/3 MiB generation.
    /// Call before stepping. Custom warps disable reuse in either call order.
    /// Eligible layouts use segment-local reach arithmetic with or without a
    /// cache. Cached and fresh Scenes are exact; pre-localisation Scenes can
    /// differ in floating-point rounding (see the baseline differential tests).
    pub fn with_reuse(mut self, previous: Option<alloc::sync::Arc<crate::LayoutReuse>>) -> Self {
        if self.reuse_eligible && self.warp.is_none() && self.done == 0 {
            self.reuse = Some(crate::reuse::ReuseBuild::new(previous));
        }
        self
    }

    /// Finishes and returns reusable reach calculations and work counters.
    pub fn finish_with_reuse(
        mut self,
    ) -> Result<(Scene, Option<alloc::sync::Arc<crate::LayoutReuse>>, crate::LayoutReuseStats), Error> {
        while !self.progress().is_finished() {
            self.step(usize::MAX);
        }
        let reuse = self.reuse.take();
        let scene = self.finish()?;
        let (snapshot, stats) = reuse.map_or((None, crate::LayoutReuseStats::default()), |r| {
            let (snapshot, stats) = r.finish();
            (Some(snapshot), stats)
        });
        Ok((scene, snapshot, stats))
    }

    /// Starts an incremental layout.
    pub fn new(
        knot: &Knot,
        design: &Design,
        style: &Style,
        purpose: Purpose,
        opts: &LayoutOptions,
    ) -> Result<LayoutBuilder, Error> {
        if opts.detail == crate::ScreenDetail::Painted
            && (purpose != Purpose::Screen || !crate::ScreenDetail::supports_painted(design, style, opts))
        {
            return Err(Error::UnsupportedScreenDetail);
        }
        let rs = resolve_style(style, purpose)?;
        // Wrapped Sources are drawn as the unrolled strip: lay out the
        // Knot cut open along its seams and map the Scene back at the end.
        let wrapped = knot;
        let (owned_knot, unrolled) = match knot.unrolled(design) {
            Ok(Some(u)) => (
                u.knot,
                Some(UnrollMap {
                    strand_of: u.strand_of.iter().map(|s| s.0).collect(),
                    crossing_of: u.crossing_of.iter().map(|c| c.0).collect(),
                    wrapped: wrapped.clone(),
                }),
            ),
            Ok(None) => (knot.clone(), None),
            Err(_) => return Err(Error::Unsupported("the wrapped Source cannot be unrolled")),
        };
        let knot = &owned_knot;
        let (embed_build, emb) = if matches!(design.source, Source::Grid(_))
            && style.slide == 0.5
            && style.deformation.as_ref().is_none_or(|d| d.is_identity())
        {
            let (build, emb) = GridEmbedBuild::new(rs.cell_mm);
            (Some(build), emb)
        } else {
            (None, embed(design, knot, rs.cell_mm, style.slide)?)
        };
        let mut warnings = Vec::new();
        if let Some(p) = design.as_polar() {
            let ratio = p.ring_ratio();
            if ratio > 2.0 {
                warnings.push(Warning::RingRatio { ratio });
            }
        }
        let wanted = mode_for(purpose, style);
        let mode = match opts.mode {
            Some(GeometryMode::Painted) if wanted == GeometryMode::True => {
                warnings.push(Warning::ModeForced {
                    reason: "Painted under-gaps need an opaque background, opaque colours and a Screen/Print Purpose"
                        .to_string(),
                });
                GeometryMode::True
            }
            Some(m) => m,
            None => wanted,
        };
        if rs.width_mm >= (1.0 - core::f64::consts::FRAC_1_SQRT_2) * rs.cell_mm {
            warnings.push(Warning::TouchingWidth { width_mm: rs.width_mm, cell_mm: rs.cell_mm });
        }
        let (grid, seam_pivots) = construction_grid(design);
        let ns = knot.strands().len();
        let nc = knot.crossings().len();
        let ids = knot.crossings().iter().map(|c| c.id.0 as usize + 1).max().unwrap_or(0).max(nc);
        let strand_units: usize = knot.strands().iter().map(|s| s.passes.len().max(1)).sum();
        let h = 0.5 * rs.width_mm;
        let o: f64 = rs.outline_mm.iter().sum();
        if let Some(g) = &grid {
            // The under-gap zone of a Crossing must end before the midpoint to
            // the next Crossing along the Strand (cell/√2 away on the diagonal;
            // `2·min(t, 1 − t)` of that when the crossings are slid to `t` of
            // their cell edges), or it cuts into that Crossing's territory.
            let limit_mm = rs.cell_mm / (2.0 * core::f64::consts::SQRT_2) * 2.0 * grid_slide_min(style.slide);
            if nc > 0 && h + rs.gap_mm + o > limit_mm + 1e-9 {
                warnings.push(Warning::GapOverlap {
                    width_mm: rs.width_mm,
                    gap_mm: rs.gap_mm,
                    outline_mm: o,
                    limit_mm,
                    cell_mm: rs.cell_mm,
                });
            }
            // The two Strands passing a Wall run 2·meta_offset apart.
            let spacing_mm = 2.0 * crate::centre::meta_offset_mm(&rs, rs.cell_mm);
            if !g.breaks.is_empty() && rs.width_mm + 2.0 * o > spacing_mm + 1e-9 {
                warnings.push(Warning::WallOverlap {
                    width_mm: rs.width_mm,
                    outline_mm: o,
                    spacing_mm,
                    cell_mm: rs.cell_mm,
                });
            }
        }
        let source_label = source_label(design, wrapped);
        let edge_tol = opts.tolerances.flatten_mm.max(1e-4);
        let asm = Assembler {
            h,
            o,
            dil: h + rs.gap_mm + o,
            true_mode: mode == GeometryMode::True,
            cross: Vec::with_capacity(nc),
            halo: Vec::new(),
            edge_tol,
            cut_tol: 0.25 * edge_tol,
        };
        let stencil_on = opts.with_islands
            && mode == GeometryMode::True
            && matches!(purpose, Purpose::CutStencil | Purpose::Laser)
            && opts.frame_margin_mm.is_some_and(f64::is_finite);
        let stencil_units = if stencil_on { StencilBuild::units(nc) } else { 0 };
        // Deformation on the frame of the undeformed drawing.
        let warp = match &style.deformation {
            Some(d) if !d.is_identity() => {
                let frame = warp_frame(&emb.vertex_pos, rs.cell_mm);
                let w = d.warp(frame);
                let n = folds(&w, frame);
                if n > 0 {
                    warnings.push(Warning::WarpFolds { probes: n });
                }
                Some(SharedWarp(alloc::sync::Arc::new(w)))
            }
            _ => None,
        };
        // Variable width; a wrapped Source's unrolled strip keeps the Width.
        let var = if style.variable_width.is_constant() || unrolled.is_some() {
            None
        } else {
            let ctx = UnitContext { cell_mm: rs.cell_mm, width_mm: Some(rs.width_mm), stitch_mm: None };
            let taper_mm = match style.variable_width.taper {
                Some(t) => resolve(t.length, &ctx)?.max(0.0),
                None => 0.0,
            };
            Some((style.variable_width.clone(), taper_mm))
        };
        // The Ornament ring; never in a stencil (a Cut stencil, or a
        // Laser with a Frame and Windows), where a closed band would drop its
        // centre as an Island.
        let ring = match &style.ornament {
            Some(crate::Ornament::Ring(r)) if purpose != Purpose::CutStencil && !stencil_on => {
                let ctx = UnitContext { cell_mm: rs.cell_mm, width_mm: Some(rs.width_mm), stitch_mm: None };
                let width = resolve(r.width, &ctx)?;
                let radius = r.radius.map(|q| resolve(q, &ctx)).transpose()?;
                if width.is_finite() && width > 0.0 && radius.is_none_or(f64::is_finite) {
                    Some(RingMm { radius, width })
                } else {
                    None
                }
            }
            _ => None,
        };
        let warp_units = if warp.is_some() { knot.regions().len() } else { 0 };
        // Semantically constant Width options must follow the same arithmetic
        // as the default Style, even though only the latter retains a cache.
        let mut local_style = style.clone();
        if local_style.variable_width.is_constant() {
            local_style.variable_width = Default::default();
        }
        let local_reach = matches!(&design.source, Source::Grid(g) if g.rows.is_integer() && g.border == knotwork_core::Border::Closed && g.masks.is_empty())
            && design.weave == knotwork_core::WeaveMode::Plain
            && !design.global_flip
            && design.flips.is_empty()
            && design.terminations.is_empty()
            && design.capsules.is_empty()
            && design.capsule_library.is_empty()
            && design.strand_overrides.is_empty()
            && local_style == Style::default()
            && purpose == Purpose::Screen
            && mode == GeometryMode::Painted
            && opts.tolerances == crate::Tolerances::default()
            && !opts.with_islands
            && opts.frame_margin_mm.is_none();
        Ok(LayoutBuilder {
            reuse: None,
            reuse_eligible: local_reach && *style == Style::default(),
            local_reach,
            checkpoint: false,
            centrelines: VecDeque::new(),
            centre_build: None,
            warp_build: None,
            ribbon_build: None,
            piece_build: PieceBuild::default(),
            rs,
            emb,
            embed_build,
            purpose,
            mode,
            opts: opts.clone(),
            construction: None,
            grid,
            seam_pivots,
            unrolled,
            source_label,
            warnings,
            error: None,
            stage: Stage::Strands,
            next: 0,
            piece: 0,
            pending: None,
            cusps: VecDeque::new(),
            item_start: None,
            batch: Vec::new(),
            geoms: Vec::with_capacity(ns),
            find: alloc::vec![[None; 2]; ids],
            asm,
            strands: Vec::with_capacity(ns),
            crossings: Vec::with_capacity(nc),
            items: Vec::new(),
            bounds: None,
            regions: Vec::new(),
            region_build: RegionBuild::default(),
            stencil_on,
            stencil: None,
            bridges: Vec::new(),
            islands: None,
            ends: Vec::new(),
            var,
            warp,
            ring,
            builtin_glyphs: None,
            missing_glyphs: BTreeSet::new(),
            done: 0,
            #[cfg(test)]
            trace_all: false,
            #[cfg(test)]
            reference_reach: false,
            // Strands, Crossings, Items (one unit per Pass, at least one per Strand),
            // Construction, Regions, Stencil.
            total: 2 * strand_units
                + nc
                + 2
                + stencil_units
                + knot.scaffold().vertex_count()
                + knot.scaffold().dart_count()
                + knot.scaffold().face_count()
                + 2 * knot.regions().len()
                + warp_units,
            // Move the one owned snapshot; the previous implementation cloned
            // it again here and destroyed the intermediate at constructor exit.
            knot: owned_knot,
        })
    }

    /// Replaces the Style's deformation by any [`Warp`] (a flow field, an
    /// image-driven warp, …), applied to every Centreline
    /// before its Ribbon is built. Call before the first [`step`](Self::step).
    pub fn with_warp(mut self, warp: alloc::sync::Arc<dyn Warp>) -> LayoutBuilder {
        if self.opts.detail == crate::ScreenDetail::Painted {
            self.error = Some(Error::UnsupportedScreenDetail);
        }
        self.reuse_eligible = false;
        self.local_reach = false;
        self.reuse = None;
        self.warp = Some(SharedWarp(warp));
        self
    }

    fn progress(&self) -> Progress {
        let done = if self.error.is_some() || self.stage == Stage::Done { self.total } else { self.done };
        Progress { done: done.min(self.total), total: self.total }
    }

    /// Does about `budget` units of work (at least one) and reports progress.
    ///
    /// Closed-Strand centrelines yield between route entries, anchors and
    /// segments; ribbons yield between sampled segments, offset vertices and
    /// cull probes; piece preparation yields between Passes and segments.
    /// Default Grid embedding, open-border run-offs and deformation also yield.
    /// Curved Crossings and True-mode items cost more budget units than straight
    /// Painted work. Construction, other open-Termination centrelines,
    /// width tracks and individual geometric operations remain indivisible:
    /// the budget is a work target, not a hard latency bound.
    /// Keeps returning unfinished [`Progress`] until everything
    /// [`finish`](Self::finish) needs is built.
    pub fn step(&mut self, budget: usize) -> Progress {
        let budget = budget.max(1);
        if let Some(build) = &mut self.embed_build {
            match build.step(&self.knot, &mut self.emb, budget) {
                Ok(true) => self.embed_build = None,
                Ok(false) => {}
                Err(e) => self.error = Some(e),
            }
            return self.progress();
        }
        let mut spent = 0;
        while spent < budget && self.error.is_none() && self.stage != Stage::Done {
            let stage = self.stage;
            spent += match self.stage {
                Stage::Centrelines => {
                    if let Some(strand) = self.knot.strands().get(self.next) {
                        let units = strand.passes.len().max(1);
                        let Some(result) = self.centre_step(budget - spent) else { break };
                        match result {
                            Ok(cl) => self.centrelines.push_back(cl),
                            Err(e) => self.error = Some(e),
                        }
                        self.next += 1;
                        units
                    } else {
                        self.next = 0;
                        self.stage = Stage::Strands;
                        break;
                    }
                }
                Stage::Strands => self.strand_step(budget - spent),
                Stage::Crossings => self.crossing_step(),
                Stage::Items => self.piece_step(budget - spent),
                Stage::Ornament => self.ornament_step(),
                Stage::Construction => self.construction_step(),
                Stage::Regions => self.regions_step(),
                Stage::Stencil => self.stencil_step(),
                Stage::Done => 0,
            };
            // Yield at phase boundaries too, so a caller can adapt its budget
            // and observe checkpoints before starting a more expensive phase.
            if self.stage != stage {
                break;
            }
        }
        self.progress()
    }

    /// Request a centreline-only preview checkpoint before detail work. The
    /// same centrelines are consumed by the continuing builder; final output
    /// is unchanged. Wrapped Sources currently skip the checkpoint because
    /// their Strand identities are remapped only when full layout finishes.
    pub fn with_skeleton_checkpoint(mut self) -> Self {
        if self.unrolled.is_none()
            && self.stage == Stage::Strands
            && self.next == 0
            && self.pending.is_none()
            && self.centre_build.is_none()
        {
            self.checkpoint = true;
            self.stage = Stage::Centrelines;
        }
        self
    }

    /// Whether the next `take_skeleton` can return a preview. `step` yields at
    /// this checkpoint once; subsequent steps continue full layout normally.
    pub fn skeleton_ready(&self) -> bool {
        self.checkpoint
            && self.stage == Stage::Strands
            && self.next == 0
            && self.pending.is_none()
            && self.error.is_none()
    }

    /// Take a provisional Scene for an unbroken Skeleton View only. It has
    /// centrelines and construction geometry, but no Crossing/Region/ribbon
    /// detail and is not suitable for validation or Artifacts. Call at most
    /// once, after `skeleton_ready`; finishing this builder still yields the
    /// complete Scene. Preview bounds may grow as detail is added.
    pub fn take_skeleton(&mut self) -> Option<Scene> {
        if !self.skeleton_ready() {
            return None;
        }
        self.checkpoint = false;
        let mut items = Vec::with_capacity(self.centrelines.len());
        let mut strands = Vec::with_capacity(self.centrelines.len());
        let mut bounds: Option<Rect> = None;
        for (strand, cl) in self.knot.strands().iter().zip(&self.centrelines) {
            let path = cl.path.to_bezpath();
            let width = self.track(strand, cl);
            let pad = strand_half_width(width.as_ref(), self.rs.width_mm).max() + self.asm.o;
            let b = path.bounding_box().inflate(pad, pad);
            bounds = Some(bounds.map_or(b, |r| r.union(b)));
            strands.push(StrandInfo {
                index: strand.id.0,
                fingerprint: strand.fingerprint,
                crossings: strand.passes.len() as u32,
                closed: strand.closed,
                length_mm: measure(&path),
                width,
            });
            items.push(SceneItem {
                path,
                role: Role::Centreline,
                layer: Layer::Strands,
                prov: Provenance { strand: Some(strand.id.0), ..Default::default() },
                z: 0,
            });
        }
        // Reuse the same construction geometry during final layout, including
        // deformation, rather than rebuilding it after the checkpoint.
        self.prepare_construction();
        let construction = self.construction.clone();
        let validity = match self.knot.validity() {
            Validity::Alternating => "alternating",
            Validity::NonAlternating { .. } => "non-alternating",
            Validity::Open { .. } => "open",
            Validity::NonAlternatingOpen { .. } => "non-alternating, open",
        };
        Some(Scene {
            detail: self.opts.detail,
            bounds: bounds.unwrap_or(Rect::ZERO),
            frame: None,
            purpose: self.purpose,
            mode: self.mode,
            items,
            strands,
            crossings: Vec::new(),
            regions: Vec::new(),
            construction,
            summary: SceneSummary {
                source_label: self.source_label.clone(),
                validity: validity.into(),
                strands: self.knot.strands().len(),
                crossings: self.knot.crossings().len(),
                regions: self.knot.regions().len(),
            },
            width_mm: self.rs.width_mm,
            gap_mm: self.rs.gap_mm,
            outline_mm: self.rs.outline_mm.clone(),
            bridges: Vec::new(),
            islands: None,
            lift: None,
            warnings: self.warnings.clone(),
            ends: Vec::new(),
        })
    }

    /// Current work phase, for profiling cooperative scheduling.
    pub fn phase_name(&self) -> &'static str {
        if self.embed_build.is_some() {
            return "embedding";
        }
        if self.warp_build.is_some() {
            return "deformation";
        }
        if let Some(b) = &self.centre_build {
            return b.phase_name();
        }
        match self.stage {
            Stage::Centrelines => "checkpoint centrelines",
            Stage::Strands => match &self.pending {
                None => "centreline",
                Some((_, None)) => "ribbon",
                Some(_) => "pieces",
            },
            Stage::Crossings => "crossings",
            Stage::Items => "items",
            Stage::Ornament => "ornament",
            Stage::Construction => "construction",
            Stage::Regions => "regions",
            Stage::Stencil => "stencil",
            Stage::Done => "done",
        }
    }

    /// Resume the next Strand's centreline.
    fn centre_step(&mut self, budget: usize) -> Option<Result<Centreline, Error>> {
        if let Some(build) = &mut self.warp_build {
            let w = &*self.warp.as_ref().unwrap().0;
            if !build.step(w, budget) {
                return None;
            }
            return Some(Ok(self.warp_build.take().unwrap().finish(w)));
        }
        let strand = &self.knot.strands()[self.next];
        let curves = Curves { knot: &self.knot, emb: &self.emb, rs: &self.rs };
        if self.centre_build.is_none() {
            self.centre_build = CentreBuild::new(strand, &self.knot);
        }
        if let Some(build) = &mut self.centre_build {
            if !build.step(&curves, strand, budget) {
                return None;
            }
            let result = self.centre_build.take().unwrap().finish();
            return self.prepare_warp(result);
        }
        let result = curves.strand(strand);
        self.prepare_warp(result)
    }

    fn prepare_warp(&mut self, result: Result<Centreline, Error>) -> Option<Result<Centreline, Error>> {
        match result {
            Ok(cl) if self.warp.is_some() => {
                self.warp_build = Some(WarpBuild::new(cl));
                None
            }
            other => Some(other),
        }
    }

    fn strand_step(&mut self, budget: usize) -> usize {
        let Some(strand) = self.knot.strands().get(self.next) else {
            self.stage = Stage::Crossings;
            self.next = 0;
            return 0;
        };
        let k = self.next;
        let units = strand.passes.len().max(1);
        match self.pending.take() {
            None => {
                if let Some(cl) = self.centrelines.pop_front() {
                    self.pending = Some((cl, None));
                    self.done += units / 2;
                    return units;
                }
                let Some(result) = self.centre_step(budget) else { return budget };
                match result {
                    Ok(cl) => {
                        self.pending = Some((cl, None));
                    }
                    Err(e) => self.error = Some(e),
                }
                self.done += units / 2;
            }
            Some((cl, None)) => {
                #[cfg(feature = "layout-profile")]
                let _profile = crate::profile::Scope(9, std::time::Instant::now());
                if self.ribbon_build.is_none() {
                    let s_rot = cl.crossings.first().map_or(0.0, |x| cl.path.s_of(x.pos));
                    let track = self.track(strand, &cl);
                    let hw = strand_half_width(track.as_ref(), self.rs.width_mm);
                    self.ribbon_build =
                        Some((RibbonBuild::new(&cl.path, hw, self.opts.tolerances.flatten_mm, s_rot), track));
                }
                if !self.ribbon_build.as_mut().unwrap().0.step(&cl.path, budget) {
                    self.pending = Some((cl, None));
                    return budget;
                }
                let (build, track) = self.ribbon_build.take().unwrap();
                let rib = build.finish();
                self.pending = Some((cl, Some((rib, track))));
                self.done += units / 4;
            }
            Some((mut cl, Some((rib, track)))) => {
                if !self.piece_build.step(&cl, k, &mut self.find, budget) {
                    self.pending = Some((cl, Some((rib, track))));
                    return budget;
                }
                let hw = rib.left.off.hw.clone();
                let mut glyphs = Vec::new();
                for i in 0..2 {
                    let Some(e) = cl.ends[i].clone() else { continue };
                    let s = if i == 1 { cl.path.len } else { 0.0 };
                    let end = crate::StrandEnd {
                        strand: strand.id.0,
                        at_end: i == 1,
                        kind: e.kind.clone(),
                        at: e.at,
                        tangent: e.out,
                        width_mm: 2.0 * hw.at(s),
                    };
                    if let crate::EndKind::Zoomorph { glyph } = &e.kind {
                        // The Ribbon ends square at the neck the glyph is fitted to.
                        match fit_end(self.opts.glyphs.as_deref(), &mut self.builtin_glyphs, glyph, &end) {
                            Some(f) => {
                                cl.caps[i] = Cap::Butt;
                                glyphs.push((i == 1, f));
                            }
                            None => {
                                if self.missing_glyphs.insert(glyph.clone()) {
                                    self.warnings.push(Warning::MissingGlyph { glyph: glyph.clone() });
                                }
                            }
                        }
                    }
                    self.ends.push(end);
                }
                let built = core::mem::take(&mut self.piece_build);
                let pieces = built.pieces;
                let whole = built.whole;
                self.strands.push(StrandInfo {
                    index: strand.id.0,
                    fingerprint: strand.fingerprint,
                    crossings: strand.passes.len() as u32,
                    closed: strand.closed,
                    length_mm: built.length,
                    width: track,
                });
                self.geoms.push(Some(StrandGeom {
                    cl,
                    rib,
                    pieces,
                    whole: Some(whole),
                    whole_bounds: built.whole_bounds.unwrap_or(Rect::ZERO),
                    whole_finite: !built.non_finite,
                    hw,
                    glyphs,
                }));
                self.next += 1;
                self.done += units - units / 2 - units / 4;
            }
        }
        units
    }

    /// The width track of a Strand, `None` at constant Width.
    fn track(&self, strand: &knotwork_core::Strand, cl: &Centreline) -> Option<crate::WidthTrack> {
        let (var, taper_mm) = self.var.as_ref()?;
        let mut xs: Vec<f64> = cl.crossings.iter().map(|x| cl.path.s_of(x.pos)).collect();
        xs.sort_by(f64::total_cmp);
        let fp = strand.fingerprint.to_string();
        let shape = StrandShape {
            len: cl.path.len,
            closed: cl.path.closed,
            crossings: &xs,
            ends: [cl.ends[0].as_ref().map(|e| &e.kind), cl.ends[1].as_ref().map(|e| &e.kind)],
            fingerprint: &fp,
        };
        build_track(var, self.rs.width_mm, self.rs.cell_mm, *taper_mm, &shape)
    }

    /// Gap, reach and (True mode) halo of the next Crossing.
    fn crossing_step(&mut self) -> usize {
        let Some(c) = self.knot.crossings().get(self.next) else {
            self.stage = Stage::Items;
            self.next = 0;
            self.piece = 0;
            return 0;
        };
        let slot = |over: bool| self.find.get(c.id.0 as usize).and_then(|f| f[usize::from(over)]).unwrap_or((0, 0));
        let (ov, un) = (slot(true), slot(false));
        let (Some(Some(go)), Some(Some(gu))) = (self.geoms.get(ov.0), self.geoms.get(un.0)) else {
            self.error = Some(Error::Unsupported("crossing without both passes"));
            return 1;
        };
        let (xo, xu) = (go.cl.crossings[ov.1], gu.cl.crossings[un.1]);
        #[cfg(feature = "layout-profile")]
        let started = std::time::Instant::now();
        let a = &mut self.asm;
        // The over Pass's local half-width sizes the gap and the halo.
        let path = &go.cl.path;
        let h = go.hw.at(path.s_of(xo.pos));
        let o = a.o;
        let dil = h + a.dil - a.h;
        let cos = xo.dir.dot(xu.dir).abs().min(1.0);
        let sin = libm::sqrt(1.0 - cos * cos);
        let sin = sin.max(0.2);
        let gap = dil / sin;
        // The reach two straight centrelines need; then what the under
        // Ribbon's actual edges need where the Strands curve (an under edge
        // that runs beside the over Pass before parting from it leaves the
        // halo late, and a halo that stops short of that cuts it with its
        // end cap). `over_range` keeps the result within the over piece.
        let straight = gap.max((h + dil * cos) / sin) + o;
        let shortcut = straight_reach_dominates(go, &go.pieces[ov.1], gu, &gu.pieces[un.1], straight, o);
        #[cfg(test)]
        let shortcut = shortcut && !self.trace_all;
        let local = self.local_reach;
        #[cfg(test)]
        let local = local && !self.reference_reach;
        let inputs = if !shortcut && local {
            ReachInputs::new(go, &go.pieces[ov.1], gu, &gu.pieces[un.1], dil, o)
        } else {
            None
        };
        let traced = if shortcut {
            [0.0; 2]
        } else if let Some(inputs) = inputs {
            if let Some(reuse) = &mut self.reuse {
                inputs.orient(reuse.reach_pair(|key| inputs.key(key), || inputs.compute_pair()))
            } else {
                inputs.compute_selected()
            }
        } else if let Some(reuse) = &mut self.reuse {
            let po = &go.pieces[ov.1];
            let pu = &gu.pieces[un.1];
            reuse.reach(|key| reach_key(go, po, gu, pu, dil, o, key), || traced_reach(go, po, gu, pu, dil, o))
        } else {
            traced_reach(go, &go.pieces[ov.1], gu, &gu.pieces[un.1], dil, o)
        };
        let mut reach = [straight.max(traced[0]), straight.max(traced[1])];
        // A wide ribbon can run alongside the over pass all the way around
        // a turn-back. An exit on the returning leg is not a longer crossing:
        // extending the halo that far cuts the adjacent loop out of the
        // under ribbon. Check the whole reach: past a second bend the end
        // tangent can face forward again even though the path doubled back.
        if reach[0] > straight && path.turns_back(path.backward(xo.pos, reach[0]), xo.pos, xo.dir) {
            reach[0] = straight;
        }
        if reach[1] > straight && path.turns_back(xo.pos, path.forward(xo.pos, reach[1], false), xo.dir) {
            reach[1] = straight;
        }
        a.cross.push(Cross { gap, reach });
        let (o0, o1, full, _, _) = over_range(path, &go.pieces[ov.1], xo.pos, reach);
        self.crossings.push(CrossingInfo {
            index: c.id.0,
            at: xo.at,
            over: ov.0 as u32,
            under: un.0 as u32,
            over_tangent: xo.dir,
            angle_deg: libm::acos(cos).to_degrees(),
            over_width_mm: 2.0 * h,
            over_s_mm: path.s_of(o0),
        });
        // The region the Painted halo erases; True-mode under cuts follow it.
        if a.true_mode {
            a.halo.push(Some(Halo::new(&flatten(&path.slice(o0, o1, full), OFFSET_TOL), dil)));
        }
        self.next += 1;
        self.done += 1;
        // A curved piece can require repeated exact offset and halo searches.
        #[cfg(feature = "layout-profile")]
        crate::profile::record(4, started);
        // Charge its work rather than treating 200 curved Crossings as a tiny
        // slice. Item emission remains independently budgeted.
        if piece_is_linear(go, &go.pieces[ov.1]) && piece_is_linear(gu, &gu.pieces[un.1]) { 1 } else { 32 }
    }

    /// The Scene items of the next piece, in canonical order: by piece, then
    /// Role, then emission order (Centreline first, Cusps after the piece's
    /// other items of lower Role).
    fn piece_step(&mut self, budget: usize) -> usize {
        let k = self.next;
        let Some(slot) = self.geoms.get_mut(k) else {
            self.stage = Stage::Ornament;
            return 0;
        };
        let Some(g) = slot.as_mut() else {
            self.error = Some(Error::Unsupported("strand geometry missing"));
            return 1;
        };
        let ku = k as u32;
        let j = self.piece;
        let cost = if !piece_is_linear(g, &g.pieces[j]) {
            32
        } else if self.asm.true_mode {
            4
        } else {
            1
        };
        if j == 0 {
            // Strand start: the Centreline item, the Cusps by piece, tight turns.
            let start = self.item_start.get_or_insert_with(|| ItemStart {
                index: PieceIndex::new(&g.pieces, &g.cl.path),
                next: 0,
                cusp_start: 0,
                cusp: None,
                cusps: Vec::new(),
                tight: 0,
                seen: BTreeSet::new(),
            });
            if !start.step(g, ku, &mut self.warnings, budget) {
                return budget;
            }
            let mut cusps = self.item_start.take().unwrap().cusps;
            // Stable: Cusps of one piece stay in emission order.
            cusps.sort_by_key(|c| c.0);
            self.cusps = cusps.into();
            if let Some(whole) = g.whole.take() {
                let prov = Provenance { strand: Some(ku), ..Default::default() };
                push(&mut self.batch, Role::Centreline, prov, whole, 0);
            }
        }
        let reduced = self.opts.detail == crate::ScreenDetail::Painted;
        self.asm.piece_items(g, ku, j, &mut self.batch, reduced);
        if let Some(x) = g.pieces[j].cross.map(|ci| g.cl.crossings[ci])
            && !x.over
            && let Some(h) = self.asm.halo.get_mut(x.crossing as usize)
        {
            *h = None;
        }
        while self.cusps.front().is_some_and(|c| c.0 as usize == j) {
            if let Some((_, it)) = self.cusps.pop_front() {
                self.batch.push(it);
            }
        }
        if j + 1 >= g.pieces.len() {
            // Zoomorph glyphs close the Strand's items.
            let prov = Provenance { strand: Some(ku), piece: j as u32, ..Default::default() };
            for (at_end, f) in &g.glyphs {
                let z = 3 + u32::from(*at_end);
                push(&mut self.batch, Role::Glyph, prov, f.body.clone(), z);
                push(&mut self.batch, Role::GlyphEdge, prov, f.edge.clone(), z);
            }
        }
        self.batch.sort_by_key(|it| it.role);
        let pad_cl = g.hw.max() + self.asm.o;
        for it in self.batch.drain(..) {
            let pad = match it.role {
                Role::Centreline => pad_cl,
                Role::RibbonEdge | Role::RibbonBody | Role::Glyph => self.asm.o,
                _ => -1.0,
            };
            let whole = it.role == Role::Centreline;
            if if whole { !g.whole_finite } else { !path_is_finite(&it.path) } {
                self.error = Some(Error::NonFinite);
            } else if pad >= 0.0 {
                let r = if whole { g.whole_bounds } else { it.path.bounding_box() }.inflate(pad, pad);
                self.bounds = Some(self.bounds.map_or(r, |u| u.union(r)));
            }
            if !(reduced && it.role == Role::RibbonEdge) {
                self.items.push(it);
            }
        }
        let units = self.knot.strands()[k].passes.len().max(1);
        let n = g.pieces.len();
        if j < units {
            self.done += 1;
        }
        if j + 1 >= n {
            self.done += units.saturating_sub(n);
            *slot = None;
            self.cusps.clear();
            self.next += 1;
            self.piece = 0;
        } else {
            self.piece += 1;
        }
        cost
    }

    fn construction_step(&mut self) -> usize {
        self.prepare_construction();
        self.stage = Stage::Regions;
        self.done += 1;
        1
    }

    fn prepare_construction(&mut self) {
        if let Some(g) = self.grid.take() {
            let mut c = construction(&g, self.rs.cell_mm);
            let k = self.rs.cell_mm / 2.0;
            for (p, brk) in self.seam_pivots.drain(..) {
                let at = Point::new(f64::from(p.x) * k, f64::from(p.y) * k);
                c.pivots.push(ConstructionPivot { at, x: p.x, y: p.y, brk });
            }
            if let Some(w) = &self.warp {
                for p in c.primary_dots.iter_mut().chain(c.secondary_dots.iter_mut()) {
                    *p = w.0.map(*p);
                }
                for p in &mut c.pivots {
                    p.at = w.0.map(p.at);
                }
            }
            self.construction = Some(c);
        }
    }

    /// The Ornament ring, once every Strand is drawn: an annulus
    /// centred on the drawing's bounds whose inner edge clears the drawing's
    /// circumcircle, appended after the Strands' items; it grows the bounds,
    /// which the Regions and the stencil stages read after it. Free: no unit
    /// of work is counted for it.
    fn ornament_step(&mut self) -> usize {
        self.stage = Stage::Construction;
        let (Some(ring), Some(b)) = (self.ring.take(), self.bounds) else { return 0 };
        let c = b.center();
        let circum = 0.5 * libm::hypot(b.width(), b.height());
        let r_in = match ring.radius {
            Some(r) => r.max(circum),
            None => circum + 0.5 * ring.width,
        };
        let path = annulus(c, r_in, r_in + ring.width, self.opts.tolerances.flatten_mm);
        if !path_is_finite(&path) {
            return 0;
        }
        let pad = self.asm.o;
        let r = path.bounding_box().inflate(pad, pad);
        self.bounds = Some(b.union(r));
        self.items.push(SceneItem {
            path,
            role: Role::Ornament,
            layer: Layer::Strands,
            prov: Provenance::default(),
            z: 0,
        });
        0
    }

    fn regions_step(&mut self) -> usize {
        if !self.region_build.step(&self.knot, &self.emb, self.bounds.unwrap_or(Rect::ZERO), &mut self.regions) {
            self.done += 1;
            return 1;
        }
        if let Some(w) = &self.warp {
            // Warp one centroid per step too; preserve the original order.
            if let Some(r) = self.regions.get_mut(self.region_build.warped) {
                if !r.outer {
                    r.centroid = w.0.map(r.centroid);
                }
                self.region_build.warped += 1;
                self.done += 1;
                return 1;
            }
        }
        if self.stencil_on {
            self.stage = Stage::Stencil;
            self.done += 1;
        } else {
            self.stage = Stage::Done;
            self.done = self.total;
        }
        1
    }

    /// One unit of the stencil stage: the windows, one Crossing's Bridges, or
    /// the Island graph (then the stencil items are appended).
    fn stencil_step(&mut self) -> usize {
        let bounds = self.bounds.unwrap_or(Rect::ZERO);
        let m = self.opts.frame_margin_mm.unwrap_or(0.0);
        let tol = self.opts.tolerances;
        let st = self.stencil.get_or_insert_with(|| StencilBuild::new(bounds.inflate(m, m), &tol));
        let inp = StencilInputs {
            items: &self.items,
            crossings: &self.crossings,
            width_mm: self.rs.width_mm,
            gap_mm: self.rs.gap_mm,
            outline_mm: self.rs.outline_mm.iter().sum(),
        };
        st.step(&inp);
        self.done += 1;
        if st.is_done()
            && let Some(st) = self.stencil.take()
        {
            let map = st.into_map();
            let (items, bridges, graph) = scene_parts(&map, self.items.len());
            self.items.extend(items);
            self.bridges = bridges;
            self.islands = Some(graph);
            self.stage = Stage::Done;
            self.done = self.total;
        }
        1
    }

    /// Completes any remaining work and moves the parts into the Scene.
    pub fn finish(mut self) -> Result<Scene, Error> {
        while !self.progress().is_finished() {
            self.step(usize::MAX);
        }
        if let Some(e) = self.error.take() {
            return Err(e);
        }
        if let Some(map) = self.unrolled.take() {
            map.apply(&mut self);
        }
        let bounds = self.bounds.unwrap_or(Rect::ZERO);
        let validity = match self.knot.validity() {
            Validity::Alternating => "alternating",
            Validity::NonAlternating { .. } => "non-alternating",
            Validity::Open { .. } => "open",
            Validity::NonAlternatingOpen { .. } => "non-alternating, open",
        };
        let summary = SceneSummary {
            source_label: self.source_label,
            validity: validity.to_string(),
            strands: self.knot.strands().len(),
            crossings: self.knot.crossings().len(),
            regions: self.knot.regions().len(),
        };
        let frame = match (self.opts.frame_margin_mm, self.purpose) {
            (Some(m), Purpose::CutStencil | Purpose::Laser) if m.is_finite() => Some(bounds.inflate(m, m)),
            _ => None,
        };
        let mut scene = Scene {
            detail: self.opts.detail,
            bounds,
            frame,
            purpose: self.purpose,
            mode: self.mode,
            items: self.items,
            strands: self.strands,
            crossings: self.crossings,
            regions: self.regions,
            construction: self.construction,
            summary,
            width_mm: self.rs.width_mm,
            gap_mm: self.rs.gap_mm,
            outline_mm: self.rs.outline_mm,
            bridges: self.bridges,
            islands: self.islands,
            lift: None,
            warnings: self.warnings,
            ends: self.ends,
        };
        // Solid: the lift at the default weave height, the Width (a
        // round section of ⌀ Width rests on the strand it crosses).
        if scene.purpose == Purpose::Solid {
            scene.lift = Some(crate::lift(&scene, scene.width_mm, crate::LiftProfile::default()));
        }
        Ok(scene)
    }
}

/// The glyph a Zoomorph reference names, fitted at an end: the
/// caller's library first, then the built-in one (parsed on first use).
fn fit_end(
    user: Option<&crate::GlyphLibrary>,
    builtin: &mut Option<crate::GlyphLibrary>,
    reference: &str,
    end: &crate::StrandEnd,
) -> Option<crate::FittedGlyph> {
    let r = crate::GlyphRef::parse(reference);
    if let Some(g) = user.and_then(|l| l.get(&r.id)) {
        return Some(crate::fit_glyph(g, end, &r));
    }
    let lib = builtin.get_or_insert_with(crate::GlyphLibrary::builtin);
    lib.get(&r.id).map(|g| crate::fit_glyph(g, end, &r))
}

/// The map from an unrolled drawing back to its wrapped Knot.
struct UnrollMap {
    strand_of: Vec<u32>,
    crossing_of: Vec<u32>,
    wrapped: Knot,
}

impl UnrollMap {
    /// Rewrites the laid-out drawing so that Strand and Crossing indices are the
    /// wrapped Knot's: the pieces of one wrapped Strand are renumbered in drawing
    /// order and share one Centreline item; a seam Crossing, drawn on both sides of
    /// the strip, is listed at its CrossingId and again after the Knot's Crossings.
    fn apply(self, b: &mut LayoutBuilder) {
        let ns = self.strand_of.len();
        let mut pieces = alloc::vec![0u32; ns];
        for it in &b.items {
            if let Some(s) = it.prov.strand {
                let s = s as usize;
                if s < ns {
                    pieces[s] = pieces[s].max(it.prov.piece + 1);
                }
            }
        }
        let mut offset = alloc::vec![0u32; ns];
        let mut used: alloc::collections::BTreeMap<u32, u32> = alloc::collections::BTreeMap::new();
        for k in 0..ns {
            let t = used.entry(self.strand_of[k]).or_insert(0);
            offset[k] = *t;
            *t += pieces[k];
        }
        let strand = |s: u32| self.strand_of.get(s as usize).copied().unwrap_or(s);
        // Seam cuts are drawing artefacts, not ends of the wrapped Strands.
        b.ends.retain(|e| e.kind != crate::EndKind::RunOff);
        for e in &mut b.ends {
            e.strand = strand(e.strand);
        }
        // Scene position of each drawn Crossing: the first drawing of a wrapped
        // Crossing sits at its CrossingId, the second drawing of a seam Crossing
        // after all of the Knot's Crossings.
        let nc = self.wrapped.crossings().len();
        let mut seen = alloc::vec![false; nc];
        let mut extra = nc as u32;
        let slot: Vec<u32> = self
            .crossing_of
            .iter()
            .map(|&w| {
                let w = w as usize;
                if w < nc && !seen[w] {
                    seen[w] = true;
                    w as u32
                } else {
                    extra += 1;
                    extra - 1
                }
            })
            .collect();
        let crossing = |c: u32| slot.get(c as usize).copied().unwrap_or(c);
        let n_strand_items = b.items.iter().take_while(|it| it.prov.strand.is_some()).count();
        for it in &mut b.items {
            if let Some(s) = it.prov.strand {
                it.prov.piece += offset.get(s as usize).copied().unwrap_or(0);
                it.prov.strand = Some(strand(s));
            }
            it.prov.crossing = it.prov.crossing.map(crossing);
        }
        b.items[..n_strand_items].sort_by_key(|it| (it.prov.strand, it.prov.piece));
        // One Centreline item per Strand (render draws the first): the pieces of a
        // wrapped Strand become sub-paths of one item.
        let mut first: alloc::collections::BTreeMap<u32, usize> = alloc::collections::BTreeMap::new();
        let mut keep = alloc::vec![true; b.items.len()];
        for i in 0..n_strand_items {
            if b.items[i].role != Role::Centreline {
                continue;
            }
            let Some(s) = b.items[i].prov.strand else { continue };
            match first.get(&s) {
                Some(&j) => {
                    let extra: Vec<PathEl> = b.items[i].path.elements().to_vec();
                    for el in extra {
                        b.items[j].path.push(el);
                    }
                    b.items[j].prov.piece = 0;
                    keep[i] = false;
                }
                None => {
                    first.insert(s, i);
                }
            }
        }
        let removed = keep.iter().filter(|k| !**k).count();
        if removed > 0 {
            let mut k = keep.into_iter();
            b.items.retain(|_| k.next().unwrap_or(true));
            // Stencil items follow the strand items; their indices move down.
            for br in &mut b.bridges {
                br.polygon_idx = br.polygon_idx.saturating_sub(removed);
            }
            if let Some(g) = b.islands.as_mut() {
                for n in &mut g.nodes {
                    n.polygon_idx = n.polygon_idx.saturating_sub(removed);
                }
            }
        }
        for w in &mut b.warnings {
            if let Warning::TightTurn { strand: s, piece } = w {
                *piece += offset.get(*s as usize).copied().unwrap_or(0);
                *s = strand(*s);
            }
        }
        let mut length = alloc::vec![0.0; self.wrapped.strands().len()];
        let mut drawn_closed = alloc::vec![true; self.wrapped.strands().len()];
        for info in &b.strands {
            let t = strand(info.index) as usize;
            if let Some(l) = length.get_mut(t) {
                *l += info.length_mm;
                drawn_closed[t] &= info.closed;
            }
        }
        b.strands = self
            .wrapped
            .strands()
            .iter()
            .map(|s| StrandInfo {
                index: s.id.0,
                fingerprint: s.fingerprint,
                crossings: s.passes.len() as u32,
                // As drawn: a Strand that crosses a seam is open (butt ends) there.
                closed: s.closed && drawn_closed[s.id.0 as usize],
                length_mm: length[s.id.0 as usize],
                width: None,
            })
            .collect();
        let mut crossings: Vec<Option<CrossingInfo>> = alloc::vec![None; extra as usize];
        for c in b.crossings.drain(..) {
            let at = crossing(c.index) as usize;
            let index = self.crossing_of.get(c.index as usize).copied().unwrap_or(c.index);
            if let Some(slot) = crossings.get_mut(at) {
                *slot = Some(CrossingInfo { index, over: strand(c.over), under: strand(c.under), ..c });
            }
        }
        b.crossings = crossings.into_iter().flatten().collect();
        for br in &mut b.bridges {
            br.crossing = crossing(br.crossing);
        }
        b.knot = self.wrapped;
    }
}

/// The Grid (and seam Pivots) whose Construction sheet is drawn: Grid Sources and
/// the unrolled strip of a wrapped square lattice.
fn construction_grid(
    design: &Design,
) -> (Option<knotwork_core::GridSource>, Vec<(knotwork_core::Pivot, knotwork_core::Break)>) {
    match &design.source {
        Source::Grid(g) => (Some(g.clone()), Vec::new()),
        Source::Lattice(l) if l.is_wrapped() => {
            let knotwork_core::LatticeExtent::Rect { cols, rows } = l.extent else { return (None, Vec::new()) };
            let mut g = knotwork_core::GridSource::new(cols, rows);
            g.masks = l.masks.clone();
            let mut seam = Vec::new();
            for p in design.source.user_pivots() {
                let b = design.source.break_at(p);
                if g.check_pivot(p).is_ok() {
                    if b != knotwork_core::Break::None {
                        g.breaks.insert(p, b);
                    }
                } else {
                    seam.push((p, b));
                }
            }
            (Some(g), seam)
        }
        _ => (None, Vec::new()),
    }
}

/// The nearer of a slid Grid crossing's distances to the two corner Dots of
/// its cell edge, as a fraction of the edge: ½ on the Pivot.
fn grid_slide_min(slide: f64) -> f64 {
    if !slide.is_finite() {
        return 0.5;
    }
    let t = slide.clamp(GRID_SLIDE_MIN, 1.0 - GRID_SLIDE_MIN);
    t.min(1.0 - t)
}

/// The Scene summary's description of a Source.
fn source_label(design: &Design, knot: &Knot) -> String {
    use knotwork_core::{LatticeExtent as E, LatticeKind as K, PolarKind, Wrap};
    match &design.source {
        Source::Grid(g) => format!("{}×{} grid", g.cols, g.rows),
        Source::Polar(p) => {
            let kind = match p.kind {
                PolarKind::Annulus => String::from("annulus"),
                PolarKind::Disc => String::from("disc"),
                PolarKind::Rosette { k } => format!("rosette ({k}-gon)"),
            };
            format!("{kind}, {} sectors × {} rings", p.sectors, p.rings)
        }
        Source::Lattice(l) => {
            let extent = match l.extent {
                E::Rect { cols, rows } => format!("{cols}×{rows}"),
                E::Triangle { side } => format!("triangle of side {side}"),
                E::Parallelogram { a, b } => format!("{a}×{b} parallelogram"),
                E::Hexagon { radius } => format!("hexagon of radius {radius}"),
            };
            match (&l.lattice, l.wrap()) {
                (_, Some(Wrap::Torus)) => format!("{extent} torus (unrolled)"),
                (_, Some(Wrap::Cylinder { .. })) => format!("{extent} cylinder (unrolled)"),
                (K::Tri, _) => format!("triangular lattice, {extent}"),
                (K::Hex, _) => format!("hexagonal lattice, {extent}"),
                (K::Tilted, _) => format!("tilted {extent} grid"),
                _ => format!("{extent} lattice"),
            }
        }
        Source::Border(b) => {
            let units = match b.layout(design) {
                Ok(l) => format!("{} Units, {} corners", l.repeats, l.corners.len()),
                Err(_) => String::from("unresolved"),
            };
            format!("{} border, {units}", b.path.kind_name())
        }
        _ => format!("free graph, {} vertices", knot.scaffold().vertex_count()),
    }
}

fn path_is_finite(p: &BezPath) -> bool {
    p.elements().iter().all(|el| el_points(el).all(|p| p.x.is_finite() && p.y.is_finite()))
}

/// The Ornament ring's measures in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RingMm {
    /// Inner radius; `None` fits the drawing.
    radius: Option<f64>,
    /// Band width.
    width: f64,
}

/// An annulus as two closed circles, the outer one first and the inner one
/// reversed, so it fills correctly under both fill rules.
fn annulus(c: Point, r_in: f64, r_out: f64, tol: f64) -> BezPath {
    let mut p = kurbo::Circle::new(c, r_out).to_path(tol);
    let mut inner = kurbo::Circle::new(c, r_in).to_path(tol);
    inner = inner.reverse_subpaths();
    p.extend(inner);
    p
}

fn construction(g: &knotwork_core::GridSource, cell_mm: f64) -> Construction {
    let k = cell_mm / 2.0;
    let at = |x: i32, y: i32| Point::new(f64::from(x) * k, f64::from(y) * k);
    let mut centres = Vec::new();
    for row in 0..g.cell_rows() {
        for col in 0..g.cols {
            let c = knotwork_core::Cell::new(col, row);
            if g.is_live(c) {
                centres.push(c.centre());
            }
        }
    }
    // Primary dots: the corners of the live cells, once each, in (y, x) order.
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(x, y) in &centres {
        (x0, y0, x1, y1) = (x0.min(x - 1), y0.min(y - 1), x1.max(x + 1), y1.max(y + 1));
    }
    let mut primary = Vec::new();
    if !centres.is_empty() {
        let w = (x1 - x0 + 1) as usize;
        let mut corner = alloc::vec![false; w * (y1 - y0 + 1) as usize];
        for &(x, y) in &centres {
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                corner[(y + dy - y0) as usize * w + (x + dx - x0) as usize] = true;
            }
        }
        for (i, _) in corner.iter().enumerate().filter(|c| *c.1) {
            primary.push(at(x0 + (i % w) as i32, y0 + (i / w) as i32));
        }
    }
    Construction {
        cell_mm,
        primary_dots: primary,
        secondary_dots: centres.into_iter().map(|(x, y)| at(x, y)).collect(),
        pivots: g
            .user_pivots()
            .map(|p| ConstructionPivot { at: at(p.x, p.y), x: p.x, y: p.y, brk: g.break_at(p) })
            .collect(),
    }
}

/// A piece of a Strand: from one inter-crossing midpoint to the next.
#[derive(Clone, Copy, Debug)]
struct Piece {
    a: Pos,
    b: Pos,
    full: bool,
    sa: f64,
    span: f64,
    /// Index into the Strand's crossings.
    cross: Option<usize>,
}

/// A Strand's pieces in route order.
#[cfg(test)]
fn pieces(path: &SegPath, cl: &Centreline) -> Vec<Piece> {
    let xs = &cl.crossings;
    let n = xs.len();
    let mk = |a: Pos, b: Pos, full: bool, cross: Option<usize>| Piece {
        a,
        b,
        full,
        sa: path.s_of(a),
        span: path.between(a, b, full, false),
        cross,
    };
    if n == 0 {
        return alloc::vec![mk(path.start(), if path.closed { path.start() } else { path.end() }, path.closed, None)];
    }
    let closed = path.closed;
    let nb = if closed { n } else { n - 1 };
    let bounds: Vec<Pos> = (0..nb)
        .map(|j| {
            let (c0, c1) = (xs[j].pos, xs[(j + 1) % n].pos);
            let d = path.between(c0, c1, closed && n == 1, true);
            path.forward(c0, 0.5 * d, true)
        })
        .collect();
    (0..n)
        .map(|j| {
            if closed {
                mk(bounds[(j + n - 1) % n], bounds[j], n == 1, Some(j))
            } else {
                let a = if j == 0 { path.start() } else { bounds[j - 1] };
                let b = if j == n - 1 { path.end() } else { bounds[j] };
                mk(a, b, false, Some(j))
            }
        })
        .collect()
}

#[derive(Default)]
struct PieceBuild {
    phase: u8,
    next: usize,
    bounds: Vec<Pos>,
    pieces: Vec<Piece>,
    whole: BezPath,
    length: f64,
    whole_bounds: Option<Rect>,
    non_finite: bool,
}

struct ItemStart {
    index: Option<PieceIndex>,
    next: usize,
    cusp_start: usize,
    cusp: Option<u32>,
    cusps: Vec<(u32, SceneItem)>,
    tight: usize,
    seen: BTreeSet<u32>,
}

impl ItemStart {
    fn step(&mut self, g: &StrandGeom, strand: u32, warnings: &mut Vec<Warning>, budget: usize) -> bool {
        let path = &g.cl.path;
        for _ in 0..budget.max(1) {
            if self.next <= path.n() {
                let cusp = path.segs.get(self.next).and_then(|s| s.cusp);
                if cusp != self.cusp {
                    if self.cusp.is_some() {
                        let ps: Vec<_> = path.segs[self.cusp_start..self.next].iter().map(|s| s.seg).collect();
                        let piece = piece_of(&g.pieces, path, path.cum[self.cusp_start], self.index.as_ref());
                        let path = crate::path::to_bezpath(&ps, false);
                        if path.elements().len() >= 2 {
                            self.cusps.push((
                                piece,
                                SceneItem {
                                    path,
                                    role: Role::Cusp,
                                    layer: Layer::Strands,
                                    prov: Provenance { strand: Some(strand), piece, ..Default::default() },
                                    z: 0,
                                },
                            ));
                        }
                    }
                    self.cusp = cusp;
                    self.cusp_start = self.next;
                }
                self.next += 1;
            } else if let Some(s) = g.rib.tight.get(self.tight) {
                let piece = piece_of(&g.pieces, path, *s, self.index.as_ref());
                if self.seen.insert(piece) {
                    warnings.push(Warning::TightTurn { strand, piece });
                }
                self.tight += 1;
            } else {
                return true;
            }
        }
        false
    }
}

impl PieceBuild {
    fn step(
        &mut self,
        cl: &Centreline,
        strand: usize,
        find: &mut [[Option<(usize, usize)>; 2]],
        budget: usize,
    ) -> bool {
        let path = &cl.path;
        let n = cl.crossings.len();
        #[cfg(feature = "layout-profile")]
        let _profile = (self.phase == 3).then(|| crate::profile::Scope(6, std::time::Instant::now()));
        let nb = if path.closed { n } else { n.saturating_sub(1) };
        let len = match self.phase {
            0 => n,
            1 => nb,
            2 => n.max(1),
            3 => path.n(),
            _ => return true,
        };
        let end = self.next.saturating_add(budget.max(1)).min(len);
        for i in self.next..end {
            match self.phase {
                0 => {
                    let x = cl.crossings[i];
                    if let Some(f) = find.get_mut(x.crossing as usize) {
                        f[usize::from(x.over)] = Some((strand, i));
                    }
                }
                1 => {
                    let (a, b) = (cl.crossings[i].pos, cl.crossings[(i + 1) % n].pos);
                    let d = path.between(a, b, path.closed && n == 1, true);
                    self.bounds.push(path.forward(a, 0.5 * d, true));
                }
                2 => {
                    let (a, b, full) = if n == 0 {
                        (path.start(), if path.closed { path.start() } else { path.end() }, path.closed)
                    } else if path.closed {
                        (self.bounds[(i + n - 1) % n], self.bounds[i], n == 1)
                    } else {
                        (
                            if i == 0 { path.start() } else { self.bounds[i - 1] },
                            if i + 1 == n { path.end() } else { self.bounds[i] },
                            false,
                        )
                    };
                    self.pieces.push(Piece {
                        a,
                        b,
                        full,
                        sa: path.s_of(a),
                        span: path.between(a, b, full, false),
                        cross: (n > 0).then_some(i),
                    });
                }
                3 => {
                    let seg = path.segs[i].seg;
                    if i == 0 {
                        self.whole.move_to(seg_start(seg));
                    }
                    let from = last_point(&self.whole).unwrap();
                    // BezPath::segments uses the previous endpoint, even when
                    // independently constructed spans differ by a rounding bit.
                    let measured = match seg {
                        PathSeg::Line(l) => {
                            self.whole.line_to(l.p1);
                            PathSeg::Line(kurbo::Line::new(from, l.p1))
                        }
                        PathSeg::Quad(q) => {
                            self.whole.quad_to(q.p1, q.p2);
                            PathSeg::Quad(kurbo::QuadBez::new(from, q.p1, q.p2))
                        }
                        PathSeg::Cubic(c) => {
                            self.whole.curve_to(c.p1, c.p2, c.p3);
                            PathSeg::Cubic(kurbo::CubicBez::new(from, c.p1, c.p2, c.p3))
                        }
                    };
                    self.length += measured.arclen(1e-3);
                    let r = measured.bounding_box();
                    self.whole_bounds = Some(self.whole_bounds.map_or(r, |b| b.union(r)));
                    self.non_finite |=
                        !el_points(self.whole.elements().last().unwrap()).all(|p| p.x.is_finite() && p.y.is_finite());
                    if i == 0 {
                        self.non_finite |= !from.x.is_finite() || !from.y.is_finite();
                    }
                }
                _ => unreachable!(),
            }
        }
        self.next = end;
        if end == len {
            if self.phase == 3 && path.closed {
                let (a, b) = (last_point(&self.whole).unwrap(), first_point(&self.whole).unwrap());
                if a != b {
                    self.length += kurbo::Line::new(a, b).arclen(1e-3);
                }
                self.whole.close_path();
            }
            self.phase += 1;
            self.next = 0;
        }
        false
    }
}

/// Conservative, bounded classification for scheduling; geometry is untouched.
fn piece_is_linear(g: &StrandGeom, p: &Piece) -> bool {
    let path = &g.cl.path;
    if p.full || !g.hw.is_const() {
        return false;
    }
    let count = if p.b.seg >= p.a.seg { p.b.seg - p.a.seg + 1 } else { path.n() - p.a.seg + p.b.seg + 1 };
    count <= 4 && (0..count).all(|j| matches!(path.segs[(p.a.seg + j) % path.n()].seg, PathSeg::Line(_)))
}

/// A deliberately conservative reach shortcut. For straight, constant-width
/// pieces every under-edge point (including the exact-offset refinement) is in
/// the strip about its centreline. Bound the projection of that *entire* strip
/// onto the over line, rather than solving for an exit. If even that bound plus
/// the reference's hair is below `straight`, tracing cannot affect either max.
fn straight_reach_dominates(
    go: &StrandGeom,
    po: &Piece,
    gu: &StrandGeom,
    pu: &Piece,
    straight: f64,
    outline: f64,
) -> bool {
    let (Some(io), Some(iu)) = (po.cross, pu.cross) else { return false };
    let xo = go.cl.crossings[io];
    let xu = gu.cl.crossings[iu];
    let straight_piece = |g: &StrandGeom, p: &Piece, x: crate::centre::XPos| {
        if !piece_is_linear(g, p) {
            return false;
        }
        let path = &g.cl.path;
        let count = if p.b.seg >= p.a.seg { p.b.seg - p.a.seg + 1 } else { path.n() - p.a.seg + p.b.seg + 1 };
        (0..count).all(|j| {
            let s = &path.segs[(p.a.seg + j) % path.n()];
            s.cusp.is_none()
                && (s.tangent(0.0) - x.dir).hypot2() < 1e-24
                && (seg_start(s.seg) - x.at).cross(x.dir).abs() < 1e-9
        })
    };
    if !straight_piece(go, po, xo) || !straight_piece(gu, pu, xu) {
        return false;
    }
    // Keep the roundoff allowance absolute and conservative by restricting this
    // shortcut to local pieces at ordinary document coordinates.
    if po.span > 100.0 || pu.span > 100.0 || xo.at.to_vec2().hypot2() > 1e12 {
        return false;
    }
    let path = &gu.cl.path;
    let projection =
        [path.point(pu.a), path.point(pu.b)].into_iter().map(|p| (p - xo.at).dot(xo.dir).abs()).fold(0.0, f64::max);
    let bound = projection + (gu.hw.max() + outline) * xu.dir.cross(xo.dir).abs() + 0.02 + 1e-6;
    if bound >= straight {
        return false;
    }
    // A join/cull can leave the ideal strip. Exclude it, including the endpoint
    // interpolation neighbours, before applying the bound.
    [&gu.rib.left, &gu.rib.right].into_iter().all(|e| {
        e.slice(pu.sa, pu.span)
            .iter()
            .all(|&(p, _, k)| k == VK::Reg && (p - xo.at).dot(xo.dir).abs() + outline + 0.02 + 1e-6 < straight)
    })
}

const PIECE_EPS: f64 = 1e-7;

/// True when arc length `s` lies in piece `p` (a position on a boundary
/// belongs to the piece that starts there; rounding of `s` is tolerated).
fn in_piece(p: &Piece, path: &SegPath, s: f64) -> bool {
    let mut d = s - p.sa + PIECE_EPS;
    if path.closed && path.len > 0.0 {
        d %= path.len;
        if d < 0.0 {
            d += path.len;
        }
    }
    d >= 0.0 && d < p.span
}

/// A search structure over a Strand's pieces for [`piece_of`]: the pieces
/// after the first on a closed path (all of them on an open one) start in
/// ascending order within the path, so the only pieces that can hold an arc
/// length are those whose start is at or before it and whose end is after it.
struct PieceIndex {
    /// Index of the first indexed piece (1 on a closed path, else 0).
    base: usize,
    /// Start of each indexed piece.
    sa: Vec<f64>,
    /// Running maximum of the indexed pieces' ends.
    end_max: Vec<f64>,
    len: f64,
    closed: bool,
}

impl PieceIndex {
    /// `None` when a linear scan is as cheap or the pieces are not ordered as
    /// expected (then [`piece_of`] scans).
    fn new(pieces: &[Piece], path: &SegPath) -> Option<PieceIndex> {
        if pieces.len() < 16 || !(path.len > 0.0 && path.len.is_finite()) {
            return None;
        }
        let base = usize::from(path.closed);
        let len = path.len;
        let mut sa = Vec::with_capacity(pieces.len() - base);
        let mut end_max = Vec::with_capacity(pieces.len() - base);
        let mut mx = f64::NEG_INFINITY;
        for p in &pieces[base..] {
            let ordered = sa.last().is_none_or(|l| *l <= p.sa);
            let sane = p.sa.is_finite() && p.span.is_finite() && p.sa >= 0.0 && p.sa <= len && p.span <= len;
            if !(ordered && sane) {
                return None;
            }
            mx = mx.max(p.sa + p.span);
            sa.push(p.sa);
            end_max.push(mx);
        }
        Some(PieceIndex { base, sa, end_max, len, closed: path.closed })
    }

    /// The first indexed piece, in index order, that holds `q` (with
    /// [`in_piece`] deciding), among the candidates for unwrapped arc length `q`.
    fn first_hit(&self, pieces: &[Piece], path: &SegPath, s: f64, q: f64) -> Option<usize> {
        // Generous against rounding: candidates are only filtered by `in_piece`.
        let margin = 1e-6 + 1e-9 * (s.abs() + self.len);
        let v = q + PIECE_EPS;
        let hi = self.sa.partition_point(|a| *a <= v + margin);
        let lo = self.end_max.partition_point(|e| *e <= v - margin);
        (lo..hi).map(|i| i + self.base).find(|&j| in_piece(&pieces[j], path, s))
    }
}

/// The piece containing arc length `s`: the first piece in index order that
/// holds it ([`in_piece`]), else the last piece.
fn piece_of(pieces: &[Piece], path: &SegPath, s: f64, index: Option<&PieceIndex>) -> u32 {
    let fallback = pieces.len().saturating_sub(1) as u32;
    let Some(ix) = index else {
        return pieces.iter().position(|p| in_piece(p, path, s)).map_or(fallback, |j| j as u32);
    };
    if !ix.closed {
        return ix.first_hit(pieces, path, s, s).map_or(fallback, |j| j as u32);
    }
    if in_piece(&pieces[0], path, s) {
        return 0;
    }
    // On a closed path `s` holds modulo the length: look one turn either way.
    // `f64::rem_euclid` is std-only; fmod + adjust is the same computation.
    let r = {
        let m = libm::fmod(s, ix.len);
        if m < 0.0 { m + ix.len.abs() } else { m }
    };
    [r - ix.len, r, r + ix.len]
        .into_iter()
        .filter_map(|q| ix.first_hit(pieces, path, s, q))
        .min()
        .map_or(fallback, |j| j as u32)
}

/// Assembly state shared by every piece: dimensions and the per-Crossing tables.
struct Assembler {
    h: f64,
    o: f64,
    /// Halo radius: half-width, Gap and outline.
    dil: f64,
    true_mode: bool,
    /// Per crossing (indexed by crossing id).
    cross: Vec<Cross>,
    /// Per crossing, the region its Painted halo erases (True mode only;
    /// dropped once its under piece is out).
    halo: Vec<Option<Halo>>,
    /// Flattening tolerance of `RibbonEdge` polylines.
    edge_tol: f64,
    /// Tolerance of a True-mode cut along a curved halo boundary.
    cut_tol: f64,
}

/// Appends a Strands-layer item unless its path is degenerate.
fn push(out: &mut Vec<SceneItem>, role: Role, prov: Provenance, path: BezPath, z: u32) {
    if path.elements().len() < 2 {
        return;
    }
    out.push(SceneItem { path, role, layer: Layer::Strands, prov, z });
}

fn polyline(pts: &[Point], close: bool) -> BezPath {
    let pts = simplify(pts);
    let mut p = BezPath::with_capacity(pts.len() + 1);
    for (i, q) in pts.into_iter().enumerate() {
        if i == 0 {
            p.move_to(q);
        } else {
            p.line_to(q);
        }
    }
    if close && p.elements().len() > 2 {
        p.close_path();
    }
    p
}

fn line_to(p: &mut BezPath, q: Point) {
    match p.elements().last().and_then(el_end) {
        None => p.move_to(q),
        Some(l) if (l - q).hypot2() < 1e-18 => {}
        Some(_) => p.line_to(q),
    }
}

fn push_seg(p: &mut BezPath, s: PathSeg) {
    line_to(p, seg_start(s));
    match s {
        PathSeg::Line(l) => p.line_to(l.p1),
        PathSeg::Quad(q) => p.quad_to(q.p1, q.p2),
        PathSeg::Cubic(c) => p.curve_to(c.p1, c.p2, c.p3),
    }
}

fn first_point(p: &BezPath) -> Option<Point> {
    p.elements().first().and_then(el_end)
}

fn last_point(p: &BezPath) -> Option<Point> {
    p.elements().iter().rev().find_map(el_end)
}

/// `p` with a straight lead-in from `tip`.
fn prepend(tip: Point, p: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    out.move_to(tip);
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(q) => line_to(&mut out, q),
            e => out.push(e),
        }
    }
    out
}

/// Flattening tolerance of the over piece when tracing a halo's reach.
const REACH_TOL: f64 = 0.01;

/// Complete numerical footprint of a local reach. Preparation is shared by the
/// cached and fresh paths: the key serialises exactly what `compute` reads.
/// Absolute XY geometry is retained. Smooth windows are sampled in a canonical
/// direction, but both over directions are computed independently: flattened
/// halo arc coordinates are not invariant under reversal.
#[derive(Debug)]
struct ReachInputs {
    over: BezPath,
    under: SegPath,
    bodies: [Vec<V>; 4],
    offsets: [Off; 2],
    s_cross: f64,
    dil: f64,
    outline: f64,
    reverse_output: bool,
    reverse_cross: Option<f64>,
}

impl ReachInputs {
    fn new(go: &StrandGeom, po: &Piece, gu: &StrandGeom, pu: &Piece, dil: f64, outline: f64) -> Option<Self> {
        let local = Self::local(go, po, gu, pu, dil, outline)?;
        // Keep all original joins/culls on the established exact-local path.
        if local.bodies.iter().flatten().any(|v| v.2 != VK::Reg) {
            return Some(local);
        }
        Some(Self::canonical(go, po, gu, pu, dil, outline).unwrap_or(local))
    }

    /// Rebuild smooth windows in a geometric direction before sampling or
    /// slicing. Do not reverse already-rounded arc addresses or edge payloads.
    fn canonical(go: &StrandGeom, po: &Piece, gu: &StrandGeom, pu: &Piece, dil: f64, outline: f64) -> Option<Self> {
        let (over, oa, ox, ob, reverse_output) = canonical_piece(go, po)?;
        let (under, ua, ux, ub, _) = canonical_piece(gu, pu)?;
        let rib = crate::ribbon::ribbon(&under, gu.hw.clone(), crate::Tolerances::default().flatten_mm, 0.0);
        // The original join/cull decisions are not interchangeable under a
        // reversal. Only plain smooth offsets admit this local reconstruction.
        if !rib.tight.is_empty() || rib.left.k.iter().chain(&rib.right.k).any(|k| *k != VK::Reg) {
            return None;
        }
        let slice = |edge: &Edge, a, b| edge.slice(under.s_of(a), under.between(a, b, false, false));
        let bodies =
            [slice(&rib.left, ua, ux), slice(&rib.left, ux, ub), slice(&rib.right, ua, ux), slice(&rib.right, ux, ub)];
        Some(Self {
            over: over.slice(oa, ob, false),
            s_cross: over.between(oa, ox, false, false),
            reverse_cross: Some(over.between(ox, ob, false, false)),
            under,
            bodies,
            offsets: [rib.left.off, rib.right.off],
            dil,
            outline,
            reverse_output,
        })
    }

    fn local(go: &StrandGeom, po: &Piece, gu: &StrandGeom, pu: &Piece, dil: f64, outline: f64) -> Option<Self> {
        if po.full || pu.full || !gu.hw.is_const() || !go.hw.is_const() || po.span > 100.0 || pu.span > 100.0 {
            return None;
        }
        if !gu.rib.left.off.hw.is_const() || !gu.rib.right.off.hw.is_const() {
            return None;
        }
        let (xo, xu) = (go.cl.crossings[po.cross?], gu.cl.crossings[pu.cross?]);
        // Also bound the over slice before allocating it.
        go.cl.path.local_window(po.a, po.b)?;
        let source = &gu.cl.path;
        // The global edge index is only a coarse locator (±1 µm). Stay well
        // within its precision; the original calculation handles larger paths.
        if !source.len.is_finite() || source.len > 1e8 {
            return None;
        }
        let (under, first) = source.local_window(pu.a, pu.b)?;
        let slice = |edge: &Edge, a, b| edge.local_slice(source, &under, first, a, b);
        let bodies = [
            slice(&gu.rib.left, pu.a, xu.pos)?,
            slice(&gu.rib.left, xu.pos, pu.b)?,
            slice(&gu.rib.right, pu.a, xu.pos)?,
            slice(&gu.rib.right, xu.pos, pu.b)?,
        ];
        Some(Self {
            over: go.cl.path.slice(po.a, po.b, false),
            under,
            bodies,
            offsets: [gu.rib.left.off.clone(), gu.rib.right.off.clone()],
            s_cross: go.cl.path.between(po.a, xo.pos, false, false),
            dil,
            outline,
            reverse_output: false,
            reverse_cross: None,
        })
    }

    fn orient(&self, reach: [f64; 4]) -> [f64; 2] {
        if self.reverse_output { [reach[2], reach[3]] } else { [reach[0], reach[1]] }
    }

    fn compute_pair(&self) -> [f64; 4] {
        let a = self.compute();
        let b = self.reverse_cross.map_or([0.0; 2], |sc| self.compute_over(&self.over.reverse_subpaths(), sc));
        [a[0], a[1], b[0], b[1]]
    }

    fn compute_selected(&self) -> [f64; 2] {
        if self.reverse_output {
            self.compute_over(&self.over.reverse_subpaths(), self.reverse_cross.unwrap())
        } else {
            self.compute()
        }
    }

    fn compute(&self) -> [f64; 2] {
        self.compute_over(&self.over, self.s_cross)
    }

    fn compute_over(&self, over: &BezPath, s_cross: f64) -> [f64; 2] {
        #[cfg(feature = "layout-profile")]
        let started = std::time::Instant::now();
        let halo = Halo::new(&flatten(over, REACH_TOL), self.dil);
        let mut reach = [0.0f64; 2];
        for (i, body) in self.bodies.iter().enumerate() {
            let off = &self.offsets[i / 2];
            let kerb = Off { sign: off.sign, hw: HalfWidth::constant(off.hw.max() + self.outline) };
            let outer: Vec<V> =
                body.iter().map(|&(_, s, _)| (offset_point(&self.under, s, &kerb), s, VK::Reg)).collect();
            for (pts, off) in [(body, off), (&outer, &kerb)] {
                let Some(s) = cut(&self.under, off, pts, &halo, i % 2 == 0) else { continue };
                let foot = halo.nearest_s(offset_point(&self.under, s, off));
                if foot <= REACH_TOL || foot >= halo.len() - REACH_TOL {
                    continue;
                }
                let d = foot - s_cross;
                let side = usize::from(d > 0.0);
                reach[side] = reach[side].max(d.abs() + 0.02);
            }
        }
        #[cfg(feature = "layout-profile")]
        crate::profile::record(3, started);
        reach
    }

    fn key(&self, key: &mut Vec<u64>) -> Option<()> {
        key.push(if self.reverse_cross.is_some() { 2 } else { 1 });
        let f = |key: &mut Vec<u64>, v: f64| -> Option<()> {
            if !v.is_finite() {
                return None;
            }
            key.push(v.to_bits());
            Some(())
        };
        let point = |key: &mut Vec<u64>, p: Point| -> Option<()> {
            f(key, p.x)?;
            f(key, p.y)
        };
        for v in [self.s_cross, self.dil, self.outline] {
            f(key, v)?;
        }
        if let Some(sc) = self.reverse_cross {
            f(key, sc)?;
        }
        key.push(self.over.elements().len() as u64);
        for el in self.over.elements() {
            match *el {
                PathEl::MoveTo(p) => {
                    key.push(0);
                    point(key, p)?;
                }
                PathEl::LineTo(p) => {
                    key.push(1);
                    point(key, p)?;
                }
                PathEl::QuadTo(a, b) => {
                    key.push(2);
                    point(key, a)?;
                    point(key, b)?;
                }
                PathEl::CurveTo(a, b, c) => {
                    key.push(3);
                    point(key, a)?;
                    point(key, b)?;
                    point(key, c)?;
                }
                PathEl::ClosePath => key.push(4),
            }
        }
        // cum/len are pure local sums of these exact segment lengths. The local
        // path is always open, so there is no hidden whole-Strand modulo input.
        key.push(self.under.n() as u64);
        for seg in &self.under.segs {
            f(key, seg.len)?;
            match seg.seg {
                PathSeg::Line(l) => {
                    key.push(0);
                    point(key, l.p0)?;
                    point(key, l.p1)?;
                }
                PathSeg::Quad(q) => {
                    key.push(1);
                    point(key, q.p0)?;
                    point(key, q.p1)?;
                    point(key, q.p2)?;
                }
                PathSeg::Cubic(c) => {
                    key.push(2);
                    point(key, c.p0)?;
                    point(key, c.p1)?;
                    point(key, c.p2)?;
                    point(key, c.p3)?;
                }
            }
        }
        for off in &self.offsets {
            f(key, off.sign)?;
            f(key, off.hw.max())?;
        }
        for body in &self.bodies {
            key.push(body.len() as u64);
            for &(p, s, k) in body {
                point(key, p)?;
                f(key, s)?;
                key.push(match k {
                    VK::Reg => 0,
                    VK::Tip => 1,
                    VK::Other => 2,
                });
            }
            if key.len() > crate::reuse::MAX_KEY_WORDS {
                return None;
            }
        }
        Some(())
    }
}

/// A canonical window from the previous to the next Crossing, with one full
/// neighbouring segment on both sides. Midpoints are recomputed in that frame.
/// The returned boolean maps canonical over reach back to Strand travel order.
fn canonical_piece(g: &StrandGeom, piece: &Piece) -> Option<(SegPath, Pos, Pos, Pos, bool)> {
    let path = &g.cl.path;
    let xs = &g.cl.crossings;
    if piece.full || !path.closed || xs.len() < 3 || !g.hw.is_const() {
        return None;
    }
    let i = piece.cross?;
    let (a, x, b) = (xs[(i + xs.len() - 1) % xs.len()].pos, xs[i].pos, xs[(i + 1) % xs.len()].pos);
    // Crossing anchors are segment starts in the eligible undeformed pipeline.
    if a.off != 0.0 || x.off != 0.0 || b.off != 0.0 {
        return None;
    }
    let count = (b.seg + path.n() - a.seg) % path.n();
    if count == 0 || count + 2 > 32 || count + 2 >= path.n() {
        return None;
    }
    let first = (a.seg + path.n() - 1) % path.n();
    let mut segs: Vec<_> = (0..count + 2).map(|j| path.segs[(first + j) % path.n()]).collect();
    if segs.iter().any(|s| s.cusp.is_some()) {
        return None;
    }
    let pa = path.point(a);
    let pb = path.point(b);
    let reverse = pa.x.total_cmp(&pb.x).then(pa.y.total_cmp(&pb.y)).is_gt();
    if pa == pb {
        return None;
    }
    let mut local = [1, (x.seg + path.n() - first) % path.n(), count + 1];
    if reverse {
        segs.reverse();
        for s in &mut segs {
            s.seg = s.seg.reverse();
        }
        for j in &mut local {
            *j = segs.len() - *j;
        }
        local.swap(0, 2);
    }
    for s in &mut segs {
        *s = crate::path::Seg::new(s.seg, None);
    }
    let path = SegPath::new(segs, false);
    let [a, x, b] = local.map(|seg| Pos { seg, off: 0.0 });
    let oa = path.forward(a, 0.5 * path.between(a, x, false, true), true);
    let ob = path.forward(x, 0.5 * path.between(x, b, false, true), true);
    Some((path, oa, x, ob, reverse))
}

/// Exact inputs read by traced_reach. Keep current global arc lengths: rebasing
/// them changes offset refinement rounding. Only non-wrapping local windows
/// are admitted, so pos_at's modulo/clamp and binary search see exactly the
/// keyed segments/cumulative values. A neighbour on each side protects segment
/// boundary selection. No Strand, Crossing or piece indices enter the key.
fn reach_key(
    go: &StrandGeom,
    po: &Piece,
    gu: &StrandGeom,
    pu: &Piece,
    dil: f64,
    outline: f64,
    key: &mut Vec<u64>,
) -> Option<()> {
    key.push(0); // Exact-global fallback namespace.
    if po.full || pu.full || !gu.hw.is_const() || !go.hw.is_const() {
        return None;
    }
    let bounded = |g: &StrandGeom, p: &Piece| {
        let count = if p.b.seg >= p.a.seg { p.b.seg - p.a.seg + 1 } else { g.cl.path.n() - p.a.seg + p.b.seg + 1 };
        count <= 32 && p.span.is_finite() && p.span <= 100.0
    };
    if !bounded(go, po) || !bounded(gu, pu) {
        return None;
    }
    let (xo, xu) = (go.cl.crossings[po.cross?], gu.cl.crossings[pu.cross?]);
    let path = &gu.cl.path;
    let before = path.between(pu.a, xu.pos, false, false);
    let after = path.between(xu.pos, pu.b, false, false);
    let sc = pu.sa + before;
    let f = |key: &mut Vec<u64>, v: f64| {
        key.push(v.to_bits());
    };
    let point = |key: &mut Vec<u64>, p: Point| {
        key.extend([p.x.to_bits(), p.y.to_bits()]);
    };
    for v in [dil, outline, REACH_TOL, go.cl.path.between(po.a, xo.pos, false, false)] {
        if !v.is_finite() {
            return None;
        }
        f(key, v);
    }
    let over = go.cl.path.slice(po.a, po.b, false);
    if !path_is_finite(&over) {
        return None;
    }
    key.push(over.elements().len() as u64);
    for el in over.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                key.push(0);
                point(key, p);
            }
            PathEl::LineTo(p) => {
                key.push(1);
                point(key, p);
            }
            PathEl::QuadTo(a, b) => {
                key.push(2);
                point(key, a);
                point(key, b);
            }
            PathEl::CurveTo(a, b, c) => {
                key.push(3);
                point(key, a);
                point(key, b);
                point(key, c);
            }
            PathEl::ClosePath => key.push(4),
        }
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for e in [&gu.rib.left, &gu.rib.right] {
        if !e.off.hw.is_const() {
            return None;
        }
        f(key, e.off.sign);
        f(key, e.off.hw.max());
        for backward in [true, false] {
            let body = if backward { e.slice(pu.sa, before) } else { e.slice(sc, after) };
            key.push(body.len() as u64);
            for (p, s, k) in body {
                if !s.is_finite() || !p.x.is_finite() || !p.y.is_finite() {
                    return None;
                }
                lo = lo.min(s);
                hi = hi.max(s);
                point(key, p);
                f(key, s);
                key.push(match k {
                    VK::Reg => 0,
                    VK::Tip => 1,
                    VK::Other => 2,
                });
            }
            if key.len() > crate::reuse::MAX_KEY_WORDS {
                return None;
            }
        }
    }
    // Every offset query in cut/outer/nearest_s lies between these sample
    // lengths. Reject wraps instead of approximating their arithmetic.
    if !(lo >= 1e-6 && hi < path.len - 1e-6 && hi < 1e8 && lo <= hi) {
        return None;
    }
    // Include a margin beyond the convex interpolation interval for rounding.
    let first = path.pos_at(lo - 1e-6).seg.saturating_sub(1);
    let end = (path.pos_at(hi + 1e-6).seg + 2).min(path.n());
    if end - first > 32 {
        return None;
    }
    key.push((end - first) as u64);
    for i in first..end {
        let seg = &path.segs[i];
        if !path.cum[i].is_finite() || !seg.len.is_finite() {
            return None;
        }
        f(key, path.cum[i]);
        f(key, seg.len);
        match seg.seg {
            PathSeg::Line(l) => {
                key.push(0);
                point(key, l.p0);
                point(key, l.p1);
            }
            PathSeg::Quad(q) => {
                key.push(1);
                point(key, q.p0);
                point(key, q.p1);
                point(key, q.p2);
            }
            PathSeg::Cubic(c) => {
                key.push(2);
                point(key, c.p0);
                point(key, c.p1);
                point(key, c.p2);
                point(key, c.p3);
            }
        }
    }
    (key.len() <= crate::reuse::MAX_KEY_WORDS).then_some(())
}

/// How far the over Pass's halo must reach before and after its crossing for
/// the under Ribbon to leave it through the halo's *sides*: each under edge
/// — the body's and, outside it, the kerb's — is walked from the crossing out
/// to where it is `dil` from the over centreline (the halo of the whole over
/// piece, so no end cap interferes), and the farthest such exit's foot on the
/// over centreline, plus a hair for anti-aliasing, is the reach on that side.
/// Zero on a side no edge leaves through (the piece's own end then bounds the
/// OverSegment). With straight centrelines this is what the trigonometric
/// reach gives; where the Strands curve together it is longer.
fn traced_reach(go: &StrandGeom, pc_o: &Piece, gu: &StrandGeom, pc_u: &Piece, dil: f64, o: f64) -> [f64; 2] {
    #[cfg(feature = "layout-profile")]
    let started = std::time::Instant::now();
    const HAIR: f64 = 0.02;
    let (po, pu) = (&go.cl.path, &gu.cl.path);
    let (Some(io), Some(iu)) = (pc_o.cross, pc_u.cross) else { return [0.0; 2] };
    let (xo, xu) = (go.cl.crossings[io], gu.cl.crossings[iu]);
    let halo = Halo::new(&flatten(&po.slice(pc_o.a, pc_o.b, pc_o.full), REACH_TOL), dil);
    let s_cross = po.between(pc_o.a, xo.pos, false, false);
    let before = pu.between(pc_u.a, xu.pos, false, false);
    let after = pu.between(xu.pos, pc_u.b, false, false);
    let sc = pc_u.sa + before;
    let mut reach = [0.0f64; 2];
    for e in [&gu.rib.left, &gu.rib.right] {
        // The kerb's outer edge: the body edge's vertices pushed out by `o`
        // (joins and culls are not re-derived; this is an estimate of where
        // the kerb leaves the halo, not emitted geometry).
        let kerb = Off { sign: e.off.sign, hw: HalfWidth::constant(e.off.hw.max() + o) };
        for backward in [true, false] {
            let body = if backward { e.slice(pc_u.sa, before) } else { e.slice(sc, after) };
            let outer: Vec<V> = body.iter().map(|&(_, s, _)| (offset_point(pu, s, &kerb), s, VK::Reg)).collect();
            for (pts, off) in [(&body, &e.off), (&outer, &kerb)] {
                let Some(s) = cut(pu, off, pts, &halo, backward) else { continue };
                let foot = halo.nearest_s(offset_point(pu, s, off));
                // An exit at the whole piece's end is through its cap: the edge
                // never parts from the over Pass within the piece (it runs
                // alongside it); no side reach follows from it.
                if foot <= REACH_TOL || foot >= halo.len() - REACH_TOL {
                    continue;
                }
                let d = foot - s_cross;
                let side = usize::from(d > 0.0);
                reach[side] = reach[side].max(d.abs() + HAIR);
            }
        }
    }
    #[cfg(feature = "layout-profile")]
    crate::profile::record(3, started);
    reach
}

/// Where an under edge leaves the over Pass's halo, walking away from the
/// crossing; `None` when it never leaves within the part. Plain offset stretches
/// are bisected on the exact offset, others on the polyline.
fn cut(path: &SegPath, off: &Off, pts: &[V], halo: &Halo, backward: bool) -> Option<f64> {
    let outside = |p: Point| !halo.contains(p);
    let n = pts.len();
    if n == 0 {
        return None;
    }
    let order: Vec<usize> = if backward { (0..n).rev().collect() } else { (0..n).collect() };
    if outside(pts[order[0]].0) {
        return Some(pts[order[0]].1);
    }
    let bisect = |at: &dyn Fn(f64) -> Point, mut lo: f64, mut hi: f64, steps: usize| {
        for _ in 0..steps {
            let mid = 0.5 * (lo + hi);
            if outside(at(mid)) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        hi
    };
    for w in order.windows(2) {
        let (inside, out) = (pts[w[0]], pts[w[1]]);
        if !outside(out.0) {
            continue;
        }
        let s_at = |t: f64| inside.1 + (out.1 - inside.1) * t;
        let t = halo
            .straight_exit(inside.0, out.0)
            // Preserve the old bisection's outside-side bracket and precision;
            // exact boundary points can round inside during later halo cuts.
            .map(|t| ((libm::floor(t * (1u64 << 40) as f64) + 1.0) / (1u64 << 40) as f64).min(1.0))
            .unwrap_or_else(|| bisect(&|t| inside.0.lerp(out.0, t), 0.0, 1.0, 40));
        // On a plain offset stretch, refine on the exact offset near the chord's
        // answer (the chord is within the flattening tolerance of it).
        let span = (out.1 - inside.1).abs();
        let curved = !off.hw.is_const() || !matches!(path.segs[path.pos_at(s_at(t)).seg].seg, PathSeg::Line(_));
        if inside.2 != VK::Other && out.2 != VK::Other && span > 1e-12 && curved {
            let exact = |t: f64| offset_point(path, s_at(t), off);
            let d = (0.1 / span).min(1.0);
            let (lo, hi) = ((t - d).max(0.0), (t + d).min(1.0));
            if !outside(exact(lo)) && outside(exact(hi)) {
                return Some(s_at(bisect(&exact, lo, hi, 30)));
            }
        }
        return Some(s_at(t));
    }
    None
}

impl Assembler {
    /// In Painted screen detail, regular offsets of interior line segments
    /// cannot extend the already padded centreline bounds. Every point on a
    /// segment is inside the endpoint hull, and offsetting moves either
    /// coordinate by at most half the width. Avoid building two throwaway
    /// paths; keep the exact side calculation for curves, joins and seams.
    fn interior_lines(g: &StrandGeom, pc: &Piece) -> bool {
        let path = &g.cl.path;
        if !g.whole_finite || !piece_is_linear(g, pc) || pc.b.seg < pc.a.seg {
            return false;
        }
        let b = g.whole_bounds;
        let inside = |p: Point| p.x > b.x0 + 1e-6 && p.x < b.x1 - 1e-6 && p.y > b.y0 + 1e-6 && p.y < b.y1 - 1e-6;
        if !path.segs[pc.a.seg..=pc.b.seg]
            .iter()
            .all(|s| matches!(s.seg, PathSeg::Line(l) if inside(l.p0) && inside(l.p1)))
        {
            return false;
        }
        // Check the actual arc lengths used by side_curve rather than assuming
        // a round trip through global lengths picks the same segments.
        let end = path.cum.get(pc.b.seg + 1).copied().unwrap_or(path.len);
        [&g.rib.left, &g.rib.right].iter().all(|edge| {
            edge.regular_run(pc.sa, pc.span)
                .is_some_and(|(a, b)| a >= path.cum[pc.a.seg] && b < end && b - a < path.len - 1e-9)
        })
    }

    /// A strict convex-hull containment proof: flattening a Bézier stays inside
    /// its control hull. The generous inward margin excludes rounding-sensitive
    /// boundary cases; those still emit the legacy polyline for bounds/finite
    /// evaluation and are discarded only afterwards. Never tighten Scene bounds.
    fn edges_inside_centreline(&self, g: &StrandGeom, l: &BezPath, r: &BezPath) -> bool {
        if !g.whole_finite || l.elements().len() < 2 || r.elements().len() < 2 {
            return false;
        }
        let b = g.whole_bounds.inflate(g.hw.max() - 1e-6, g.hw.max() - 1e-6);
        let inside = |p: Point| p.x > b.x0 && p.x < b.x1 && p.y > b.y0 && p.y < b.y1;
        l.iter().chain(r.iter()).all(|el| match el {
            kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) => inside(p),
            kurbo::PathEl::QuadTo(a, b) => inside(a) && inside(b),
            kurbo::PathEl::CurveTo(a, b, c) => inside(a) && inside(b) && inside(c),
            kurbo::PathEl::ClosePath => true,
        })
    }

    /// Both sides of a ribbon between `sa` and `sa + span` as curves, with
    /// pointed tips at open ends.
    fn sides(&self, g: &StrandGeom, sa: f64, span: f64) -> (BezPath, BezPath) {
        (self.side(g, &g.rib.left, sa, span), self.side(g, &g.rib.right, sa, span))
    }

    /// One side (`e` is `g.rib.left` or `g.rib.right`) of [`Self::sides`].
    fn side(&self, g: &StrandGeom, e: &Edge, sa: f64, span: f64) -> BezPath {
        let path = &g.cl.path;
        let mut c = side_curve(path, &e.off, &e.slice(sa, span));
        if !path.closed {
            if sa <= 1e-9 && g.cl.caps[0] == Cap::Point {
                let tip = path.point(path.start()) - path.tangent_at(path.start()) * g.hw.at(0.0);
                c = prepend(tip, &c);
            }
            if sa + span >= path.len - 1e-9 && g.cl.caps[1] == Cap::Point {
                line_to(&mut c, path.point(path.end()) + path.tangent_at(path.end()) * g.hw.at(path.len));
            }
        }
        c
    }

    /// Emits the two `RibbonEdge` polylines of a part and, with `body`, its
    /// `RibbonBody`: the left side, `end` (points from its end to the right
    /// side's end), the right side backwards, then `start` back to the beginning.
    fn emit_part(
        &self,
        out: &mut Vec<SceneItem>,
        prov: Provenance,
        z: u32,
        (l, r): (&BezPath, &BezPath),
        (end, start): (&[Point], &[Point]),
        body: bool,
    ) {
        if l.elements().len() < 2 || r.elements().len() < 2 {
            return;
        }
        if body {
            let mut poly =
                BezPath::with_capacity(l.elements().len() + r.elements().len() + end.len() + start.len() + 2);
            poly.extend(l.iter());
            for p in end {
                line_to(&mut poly, *p);
            }
            for s in reversed(r) {
                push_seg(&mut poly, s);
            }
            for p in start {
                line_to(&mut poly, *p);
            }
            poly.close_path();
            push(out, Role::RibbonBody, prov, poly, z);
        }
        push(out, Role::RibbonEdge, prov, polyline(&flatten(l, self.edge_tol), false), z);
        push(out, Role::RibbonEdge, prov, polyline(&flatten(r, self.edge_tol), false), z);
    }

    /// A part of which only one side `p` leaves the halo within the piece
    /// (oblique crossings near a piece end): the body runs along `p`, along the
    /// piece's end line towards the other side's end `other` until it meets the
    /// halo, and back along the halo boundary. `before`: `p` ends at its cut
    /// (the part precedes the gap); otherwise it starts there.
    fn emit_one_sided(
        &self,
        out: &mut Vec<SceneItem>,
        prov: Provenance,
        halo: &Halo,
        p: &BezPath,
        other: Option<Point>,
        before: bool,
    ) {
        let (Some(a), Some(b), Some(o)) = (first_point(p), last_point(p), other) else {
            return;
        };
        // The free end of `p` and where the end line from it enters the halo.
        let free = if before { a } else { b };
        let (mut lo, mut hi) = (0.0, 1.0);
        if halo.contains(free) {
            hi = 0.0;
        } else if !halo.contains(o) {
            lo = 1.0;
        } else {
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if halo.contains(free.lerp(o, mid)) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
        }
        let e = free.lerp(o, if lo >= 1.0 { 1.0 } else { hi });
        let mut poly = p.clone();
        if before {
            // p: start → cut; then the halo boundary to e; then e → start.
            let cut = halo.boundary(b, e, self.cut_tol);
            self.emit_gap_cut(out, prov, b, &cut, e);
            for q in cut {
                line_to(&mut poly, q);
            }
            line_to(&mut poly, e);
        } else {
            // p: cut → end; then end → e; then the halo boundary back to the cut.
            line_to(&mut poly, e);
            let cut = halo.boundary(e, a, self.cut_tol);
            self.emit_gap_cut(out, prov, e, &cut, a);
            for q in cut {
                line_to(&mut poly, q);
            }
        }
        poly.close_path();
        push(out, Role::RibbonBody, prov, poly, 1);
        // Renderers pair a piece's edges (left, right) per part; a lone edge breaks
        // that pairing for the whole piece, which is not worth it for a sliver.
        if measure(p) > 2.0 * self.o + 0.1 {
            push(out, Role::RibbonEdge, prov, polyline(&flatten(p, self.edge_tol), false), 1);
        }
    }

    /// The `GapCut` from `a` to `b` through the halo boundary points
    /// `between` them (see [`Role::GapCut`]).
    fn emit_gap_cut(&self, out: &mut Vec<SceneItem>, prov: Provenance, a: Point, between: &[Point], b: Point) {
        if (b - a).hypot2() < 1e-12 {
            return;
        }
        let mut pts = Vec::with_capacity(between.len() + 2);
        pts.push(a);
        pts.extend_from_slice(between);
        pts.push(b);
        push(out, Role::GapCut, prov, polyline(&pts, false), 1);
    }

    /// The `UnderHiddenBody` of an under piece: what the Gap trimmed away —
    /// each side from its cut before the crossing (or the piece's start, when
    /// that side never leaves the halo there) to its cut after it (or the
    /// piece's end), closed at both ends along the halo's boundary between the
    /// cuts, or, where only one side was cut, along the halo's boundary to the
    /// piece's end line and that line to the other side. The exact complement
    /// of the piece's `RibbonBody` parts, so the X-ray's translucent Ribbon
    /// meets the visible cuts.
    #[allow(clippy::too_many_arguments)]
    fn emit_hidden_body(
        &self,
        out: &mut Vec<SceneItem>,
        prov: Provenance,
        g: &StrandGeom,
        pc: &Piece,
        halo: &Halo,
        cuts: [[Option<f64>; 2]; 2],
        end: f64,
    ) {
        let path = &g.cl.path;
        let (lw, rw) = (&g.rib.left, &g.rib.right);
        let [[lb, rb], [la, ra]] = cuts;
        if lb.is_none() && rb.is_none() && la.is_none() && ra.is_none() {
            return;
        }
        let (l0s, r0s) = (lb.unwrap_or(pc.sa), rb.unwrap_or(pc.sa));
        let (l1s, r1s) = (la.unwrap_or(end), ra.unwrap_or(end));
        let l = self.side(g, lw, l0s, fwd(path, l0s, l1s));
        let r = self.side(g, rw, r0s, fwd(path, r0s, r1s));
        let (Some(l0), Some(l1), Some(r0), Some(r1)) =
            (first_point(&l), last_point(&l), first_point(&r), last_point(&r))
        else {
            return;
        };
        if l.elements().len() < 2 || r.elements().len() < 2 {
            return;
        }
        // Where the piece's end line from the uncut side's end towards the cut
        // side's end leaves the halo (the cut side's end is outside it).
        let entry = |inside: Point, outside: Point| {
            if halo.contains(outside) {
                return outside;
            }
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..40 {
                let m = 0.5 * (lo + hi);
                if halo.contains(inside.lerp(outside, m)) {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            inside.lerp(outside, lo)
        };
        // The closure from `a` (end of one side's hidden stretch) to `b` (the
        // other's), given which of them sit on a cut.
        let closure = |poly: &mut BezPath, a: Point, a_cut: bool, b: Point, b_cut: bool, a_end: Point, b_end: Point| {
            match (a_cut, b_cut) {
                (true, true) => {
                    for q in halo.boundary(a, b, self.cut_tol) {
                        line_to(poly, q);
                    }
                }
                (true, false) => {
                    // `b` is on the piece's end line; `a_end` is a's side there.
                    let e = entry(b, a_end);
                    for q in halo.boundary(a, e, self.cut_tol) {
                        line_to(poly, q);
                    }
                    line_to(poly, e);
                }
                (false, true) => {
                    let e = entry(a, b_end);
                    line_to(poly, e);
                    for q in halo.boundary(e, b, self.cut_tol) {
                        line_to(poly, q);
                    }
                }
                (false, false) => {}
            }
            line_to(poly, b);
        };
        let at = |e: &Edge, s: f64| offset_point(path, s, &e.off);
        let mut poly = BezPath::with_capacity(l.elements().len() + r.elements().len() + 16);
        poly.extend(l.iter());
        closure(&mut poly, l1, la.is_some(), r1, ra.is_some(), at(lw, end), at(rw, end));
        for s in reversed(&r) {
            push_seg(&mut poly, s);
        }
        closure(&mut poly, r0, rb.is_some(), l0, lb.is_some(), at(rw, pc.sa), at(lw, pc.sa));
        poly.close_path();
        push(out, Role::UnderHiddenBody, prov, poly, 1);
    }

    /// The items of piece `j` of Strand `ku` (all but the Centreline and
    /// Cusps), in emission order.
    fn piece_items(&self, g: &StrandGeom, ku: u32, j: usize, out: &mut Vec<SceneItem>, reduced: bool) {
        let path = &g.cl.path;
        let true_mode = self.true_mode;
        let pc = &g.pieces[j];
        let base = Provenance { strand: Some(ku), piece: j as u32, ..Default::default() };
        let Some(ci) = pc.cross else {
            // A crossing-free Strand: one piece, nothing trimmed.
            push(
                out,
                Role::UnderPiece,
                base,
                if pc.full { path.to_bezpath() } else { path.slice(pc.a, pc.b, false) },
                1,
            );
            if path.closed {
                let (le, re) = (&g.rib.left, &g.rib.right);
                let mut l = side_curve(path, &le.off, &le.slice(le.s0, path.len));
                let mut r = side_curve(path, &re.off, &re.slice(re.s0, path.len));
                l.close_path();
                r.close_path();
                if true_mode {
                    let mut body = l.clone();
                    let rr = reversed(&r);
                    let mut back = BezPath::new();
                    for s in rr {
                        push_seg(&mut back, s);
                    }
                    back.close_path();
                    body.extend(back);
                    push(out, Role::RibbonBody, base, body, 1);
                }
                push(out, Role::RibbonEdge, base, polyline(&flatten(&l, self.edge_tol), true), 1);
                push(out, Role::RibbonEdge, base, polyline(&flatten(&r, self.edge_tol), true), 1);
            } else {
                let (l, r) = self.sides(g, pc.sa, pc.span);
                self.emit_part(out, base, 1, (&l, &r), (&[], &[]), true_mode);
            }
            return;
        };
        let x = g.cl.crossings[ci];
        let prov = Provenance {
            crossing: Some(x.crossing),
            pass: Some(if x.over { PassKind::Over } else { PassKind::Under }),
            ..base
        };
        if x.over {
            // The redraw unit covers the Gap around the crossing but stops short of
            // turn-backs, whose returning legs a halo would otherwise erase.
            let reach = self.cross[x.crossing as usize].reach;
            let (o0, o1, full, before, after) = over_range(path, pc, x.pos, reach);
            if before > reach[0] {
                push(out, Role::UnderPiece, prov, path.slice(pc.a, o0, false), 2);
            }
            push(out, Role::OverSegment, prov, path.slice(o0, o1, full), 2);
            if after > reach[1] {
                push(out, Role::UnderPiece, prov, path.slice(o1, pc.b, false), 2);
            }
            if reduced && Self::interior_lines(g, pc) {
                return;
            }
            let (l, r) = self.sides(g, pc.sa, pc.span);
            if !(reduced && self.edges_inside_centreline(g, &l, &r)) {
                self.emit_part(out, prov, 2, (&l, &r), (&[], &[]), true_mode);
            }
            return;
        }
        let lgap = self.cross[x.crossing as usize].gap;
        let before = path.between(pc.a, x.pos, false, false);
        let after = path.between(x.pos, pc.b, false, false);
        let g0 = if before <= lgap { pc.a } else { path.backward(x.pos, lgap) };
        let g1 = if after <= lgap { pc.b } else { path.forward(x.pos, lgap, false) };
        if before > lgap {
            push(out, Role::UnderPiece, prov, path.slice(pc.a, g0, false), 1);
        }
        push(out, Role::UnderHidden, prov, path.slice(g0, g1, false), 1);
        if after > lgap {
            push(out, Role::UnderPiece, prov, path.slice(g1, pc.b, false), 1);
        }
        let sc = pc.sa + before;
        if !true_mode {
            if reduced && Self::interior_lines(g, pc) {
                return;
            }
            let (l, r) = self.sides(g, pc.sa, pc.span);
            if !(reduced && self.edges_inside_centreline(g, &l, &r)) {
                self.emit_part(out, prov, 1, (&l, &r), (&[], &[]), false);
            }
            return;
        }
        // True mode: cut each side where it leaves the over Pass's halo — the
        // region the Painted halo erases — and close the body along the halo's
        // boundary, so both modes trim the under Ribbon identically.
        let Some(halo) = self.halo.get(x.crossing as usize).and_then(Option::as_ref) else {
            return;
        };
        let side_cut = |e: &Edge, backward: bool| {
            let pts = if backward { e.slice(pc.sa, before) } else { e.slice(sc, after) };
            cut(path, &e.off, &pts, halo, backward)
        };
        let (lw, rw) = (&g.rib.left, &g.rib.right);
        let end = sc + after;
        // The cuts, per side and per end; the hidden body spans between them.
        let mut cuts: [[Option<f64>; 2]; 2] = [[None; 2]; 2];
        for before_gap in [true, false] {
            // One side of the part between the piece's end and the cut at `c`.
            let part = |e: &Edge, c: f64| {
                if before_gap {
                    self.side(g, e, pc.sa, fwd(path, pc.sa, c))
                } else {
                    self.side(g, e, c, fwd(path, c, end))
                }
            };
            let (cl, cr) = (side_cut(lw, before_gap), side_cut(rw, before_gap));
            cuts[usize::from(!before_gap)] = [cl, cr];
            match (cl, cr) {
                (Some(cl), Some(cr)) => {
                    let (l, r) = (part(lw, cl), part(rw, cr));
                    let ends =
                        if before_gap { (last_point(&l), last_point(&r)) } else { (first_point(&r), first_point(&l)) };
                    let close = match ends {
                        (Some(a), Some(b)) => halo.boundary(a, b, self.cut_tol),
                        _ => Vec::new(),
                    };
                    if let (Some(a), Some(b)) = ends {
                        self.emit_gap_cut(out, prov, a, &close, b);
                    }
                    let none: &[Point] = &[];
                    let closes = if before_gap { (&close[..], none) } else { (none, &close[..]) };
                    self.emit_part(out, prov, 1, (&l, &r), closes, true);
                }
                (Some(c), None) | (None, Some(c)) => {
                    // Only one side leaves the halo within the piece: the body is that
                    // side, the halo boundary and the piece's end line.
                    let (e, o) = if cl.is_some() { (lw, rw) } else { (rw, lw) };
                    let whole = if before_gap { self.side(g, o, pc.sa, before) } else { self.side(g, o, sc, after) };
                    let other = if before_gap { first_point(&whole) } else { last_point(&whole) };
                    self.emit_one_sided(out, prov, halo, &part(e, c), other, before_gap);
                }
                (None, None) => {}
            }
        }
        self.emit_hidden_body(out, prov, g, pc, halo, cuts, end);
    }
}

/// Forward arc length from `a` to `b` (modulo the length on closed paths).
/// The OverSegment of a piece around its over crossing at `at`: `reach[0]`
/// before and `reach[1]` after it, clamped to the piece. Returns (start, end,
/// whole loop, distance from the piece start to the crossing, from the
/// crossing to the piece end).
fn over_range(path: &SegPath, pc: &Piece, at: Pos, reach: [f64; 2]) -> (Pos, Pos, bool, f64, f64) {
    let before = path.between(pc.a, at, false, false);
    let after = path.between(at, pc.b, false, false);
    let o0 = if before > reach[0] { path.backward(at, reach[0]) } else { pc.a };
    let o1 = if after > reach[1] { path.forward(at, reach[1], false) } else { pc.b };
    (o0, o1, pc.full && before <= reach[0] && after <= reach[1], before, after)
}

fn fwd(path: &SegPath, a: f64, b: f64) -> f64 {
    let d = b - a;
    if path.closed && path.len > 0.0 {
        let mut r = d % path.len;
        if r < 0.0 {
            r += path.len;
        }
        if r > path.len - 1e-9 { 0.0 } else { r }
    } else {
        d.max(0.0)
    }
}

fn el_points(el: &kurbo::PathEl) -> impl Iterator<Item = Point> {
    use kurbo::PathEl::*;
    let v: [Option<Point>; 3] = match *el {
        MoveTo(p) | LineTo(p) => [Some(p), None, None],
        QuadTo(a, p) => [Some(a), Some(p), None],
        CurveTo(a, c, p) => [Some(a), Some(c), Some(p)],
        ClosePath => [None, None, None],
    };
    v.into_iter().flatten()
}

/// The same accumulation order as the synchronous Region calculation, with a
/// resumable face orbit so even a single enormous face yields between darts.
#[derive(Default)]
struct RegionBuild {
    acc: Vec<(Vec2, u32)>,
    vertex: usize,
    face: usize,
    orbit: Option<(knotwork_core::DartKey, knotwork_core::DartKey, Vec2, u32)>,
    warped: usize,
}

impl RegionBuild {
    fn step(&mut self, knot: &Knot, emb: &Embedding, bounds: Rect, out: &mut Vec<RegionInfo>) -> bool {
        let sc = knot.scaffold();
        // Grow in steps instead of zeroing a potentially huge array in one go.
        if self.acc.len() < knot.regions().len() {
            self.acc.push((Vec2::ZERO, 0));
            return false;
        }
        if self.vertex < sc.vertex_count() {
            let v = knotwork_core::VertexKey(self.vertex as u32);
            let r = knot.region_of_vertex(v).0 as usize;
            self.acc[r].0 += emb.pos(v).to_vec2();
            self.acc[r].1 += 1;
            self.vertex += 1;
            return false;
        }
        if self.face < sc.face_count() {
            let f = FaceId(self.face as u32);
            if sc.is_outer_face(f) {
                self.face += 1;
                return false;
            }
            let orbit = self.orbit.take().or_else(|| sc.face_darts(f).next().map(|d| (d, d, Vec2::ZERO, 0)));
            if let Some((first, d, mut sum, mut count)) = orbit {
                sum += emb.pos(sc.dart_vertex(d)).to_vec2();
                count += 1;
                let next = knotwork_core::DartKey(sc.ccw(d).0 ^ 1);
                if next != first {
                    self.orbit = Some((first, next, sum, count));
                    return false;
                }
                let r = knot.region_of_face(f).0 as usize;
                self.acc[r].0 += sum / f64::from(count);
                self.acc[r].1 += 1;
            }
            self.face += 1;
            return false;
        }
        if let Some(r) = knot.regions().get(out.len()) {
            let (sum, count) = self.acc[r.id.0 as usize];
            let centroid = if r.outer || count == 0 {
                Point::new(bounds.x0, bounds.y0)
            } else {
                (sum / f64::from(count)).to_point()
            };
            out.push(RegionInfo { index: r.id.0, parity: r.vertex, outer: r.outer, centroid });
            return false;
        }
        true
    }
}

/// Stable hash of all path data at `precision_decimals` (for embedding checksums):
/// FNV-1a 64 over each item's role, layer and SVG path data at 3 decimals, in item order.
pub fn scene_fingerprint(scene: &Scene) -> u64 {
    let mut h = knotwork_core::Fnv1a::new();
    let mut buf = String::new();
    for it in &scene.items {
        buf.clear();
        write_path_data(&mut buf, &it.path, Vec2::ZERO, 3);
        h.write(&[it.role as u8, it.layer as u8]);
        h.write(buf.as_bytes());
        h.write(b"\n");
    }
    h.finish()
}

/// Adaptive flattening within `tol` mm. Sub-paths are concatenated; a closed
/// sub-path repeats its first point.
pub fn flatten(path: &BezPath, tol: f64) -> Vec<Point> {
    #[cfg(feature = "layout-profile")]
    let started = std::time::Instant::now();
    let mut out = Vec::new();
    let mut first = None;
    kurbo::flatten(path.iter(), tol.max(1e-6), |el| match el {
        kurbo::PathEl::MoveTo(p) => {
            first = Some(p);
            out.push(p);
        }
        kurbo::PathEl::LineTo(p) => out.push(p),
        kurbo::PathEl::ClosePath => {
            if let Some(p) = first {
                out.push(p);
            }
        }
        _ => {}
    });
    #[cfg(feature = "layout-profile")]
    crate::profile::record(1, started);
    out
}

/// Arc length in mm (accuracy 1e-3 mm).
pub fn measure(path: &BezPath) -> f64 {
    path.segments().map(|s| s.arclen(1e-3)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Border, GridSource, Side, SideSet};

    #[test]
    fn same_site_reversal_compares_full_inputs_and_both_reaches() {
        let mut design = Design::grid(GridSource::new(29, 30));
        let mut old = alloc::collections::BTreeMap::new();
        for i in 0..5 {
            if i > 0 {
                design.set_break(knotwork_core::Pivot::new(4 + 2 * i, 3), knotwork_core::Break::Horizontal).unwrap();
            }
            let knot = design.weave().unwrap();
            let mut b =
                LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                    .unwrap();
            while b.stage == Stage::Strands {
                b.step(200);
            }
            for c in knot.crossings() {
                let [Some(un), Some(ov)] = b.find[c.id.0 as usize] else { panic!() };
                let (go, gu) = (b.geoms[ov.0].as_ref().unwrap(), b.geoms[un.0].as_ref().unwrap());
                let at = go.cl.crossings[ov.1].at;
                if at != Point::new(5.0, 40.0) {
                    continue;
                }
                let (po, pu) = (&go.pieces[ov.1], &gu.pieces[un.1]);
                let inp = ReachInputs::new(go, po, gu, pu, b.asm.dil, b.asm.o).unwrap();
                let mut key = Vec::new();
                inp.key(&mut key).unwrap();
                let local = ReachInputs::local(go, po, gu, pu, b.asm.dil, b.asm.o).unwrap();
                let mut local_key = Vec::new();
                local.key(&mut local_key).unwrap();
                let pair = inp.compute_pair();
                assert_eq!(inp.compute_selected(), inp.orient(pair));
                if let Some((words, old_local, old_pair, orientation)) =
                    old.insert(0, (key.clone(), local_key.clone(), pair, inp.reverse_output))
                    && i == 4
                {
                    assert_ne!(orientation, inp.reverse_output);
                    assert_ne!(old_local, local_key, "old body/address fields really change");
                    assert_eq!(words, key, "every canonical input bit, not just a hash");
                    assert_eq!(old_pair, pair, "both directions independently computed");
                    for (a, b) in
                        inp.compute_selected().into_iter().zip(traced_reach(go, po, gu, pu, b.asm.dil, b.asm.o))
                    {
                        assert!((a - b).abs() < OFFSET_TOL * 1e-3);
                    }
                }
            }
        }
    }

    #[test]
    fn local_keys_survive_long_strand_arc_origins_in_each_direction() {
        let mut design = Design::grid(GridSource::new(199, 200));
        let mut previous = alloc::collections::BTreeMap::new();
        let mut matched = 0;
        let mut max_reach_delta: f64 = 0.0;
        for i in 0..8 {
            if i > 0 {
                design.set_break(knotwork_core::Pivot::new(4 + 2 * i, 3), knotwork_core::Break::Horizontal).unwrap();
            }
            let knot = design.weave().unwrap();
            let mut b =
                LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
                    .unwrap();
            while b.stage == Stage::Strands {
                b.step(200);
            }
            for c in knot.crossings() {
                let [Some(un), Some(ov)] = b.find[c.id.0 as usize] else { panic!() };
                let go = b.geoms[ov.0].as_ref().unwrap();
                let gu = b.geoms[un.0].as_ref().unwrap();
                let (po, pu) = (&go.pieces[ov.1], &gu.pieces[un.1]);
                if piece_is_linear(go, po) && piece_is_linear(gu, pu) {
                    continue;
                }
                let at = go.cl.crossings[ov.1].at;
                let Some(inp) = ReachInputs::new(go, po, gu, pu, b.asm.dil, b.asm.o) else { continue };
                let old_reach = traced_reach(go, po, gu, pu, b.asm.dil, b.asm.o);
                let new_reach = inp.orient(inp.compute_pair());
                for (old, new) in old_reach.into_iter().zip(new_reach) {
                    let delta = (old - new).abs();
                    max_reach_delta = max_reach_delta.max(delta);
                    assert!(delta <= OFFSET_TOL * 1e-3, "reach delta {delta:e} at {at:?}");
                }
                let mut key = Vec::new();
                inp.key(&mut key).unwrap();
                let dirs = (go.cl.crossings[ov.1].dir, gu.cl.crossings[un.1].dir);
                if let Some(old) = previous.insert(
                    (
                        at.x as i32,
                        at.y as i32,
                        dirs.0.x.to_bits(),
                        dirs.0.y.to_bits(),
                        dirs.1.x.to_bits(),
                        dirs.1.y.to_bits(),
                    ),
                    key.clone(),
                ) {
                    // The edited Pivots are on y=15. Remote geometry in each
                    // direction must retain exact local inputs, despite joins,
                    // splits and changes to whole-Strand origins/lengths.
                    if at.y > 30.0 {
                        assert_eq!(old, key, "edit {i}, Crossing {at:?}");
                        matched += 1;
                    }
                }
            }
        }
        assert!(matched > 2000, "matched {matched} remote directional windows");
        std::println!("raw reach differential: max={max_reach_delta:e} mm");
    }

    /// Independent 8e7d342 reach oracle: retain its original global slicing,
    /// offset evaluation and bisection. Never substitute the new fresh path.
    fn baseline_scene(design: &Design) -> Scene {
        let knot = design.weave().unwrap();
        let mut b =
            LayoutBuilder::new(&knot, design, &Style::default(), Purpose::Screen, &LayoutOptions::default()).unwrap();
        b.reference_reach = true;
        b.finish().unwrap()
    }

    fn compare_baseline(scene: &Scene, baseline: &Scene) -> f64 {
        // 1 µm is the existing offset tolerance; this differential bound is
        // another thousand times tighter (1 nm), independent of Scene size.
        let tolerance = OFFSET_TOL * 1e-3;
        let mut max: f64 = 0.0;
        let mut normalised = scene.clone();
        assert_eq!(scene.items.len(), baseline.items.len());
        for (a, b) in normalised.items.iter_mut().zip(&baseline.items) {
            assert_eq!(a.path.elements().len(), b.path.elements().len(), "{:?}", a.prov);
            for (ea, eb) in a.path.elements().iter().zip(b.path.elements()) {
                assert_eq!(core::mem::discriminant(ea), core::mem::discriminant(eb));
                for (pa, pb) in el_points(ea).zip(el_points(eb)) {
                    let delta = (pa - pb).hypot();
                    max = max.max(delta);
                    assert!(delta <= tolerance, "delta {delta:e}, {:?}, {ea:?} / {eb:?}", a.prov);
                }
            }
            a.path = b.path.clone();
        }
        for (a, b) in normalised.crossings.iter_mut().zip(&baseline.crossings) {
            let delta = (a.over_s_mm - b.over_s_mm).abs();
            max = max.max(delta);
            assert!(delta <= tolerance, "over_s delta {delta:e}");
            a.over_s_mm = b.over_s_mm;
        }
        // All topology, metadata, ordering, warnings and unaffected numerical
        // fields must be exactly unchanged, not merely close.
        assert_eq!(&normalised, baseline);
        max
    }

    #[test]
    fn local_reach_matches_original_geometry_on_distinct_long_walk() {
        let mut design = Design::grid(GridSource::new(199, 200));
        let mut max: f64 = 0.0;
        let mut changed = 0;
        for i in 0..8 {
            if i > 0 {
                design.set_break(knotwork_core::Pivot::new(4 + 2 * i, 3), knotwork_core::Break::Horizontal).unwrap();
            }
            let baseline = baseline_scene(&design);
            let scene = layout(
                &design.weave().unwrap(),
                &design,
                &Style::default(),
                Purpose::Screen,
                &LayoutOptions::default(),
            )
            .unwrap();
            max = max.max(compare_baseline(&scene, &baseline));
            changed += usize::from(scene != baseline);
        }
        std::println!("baseline differential: max={max:e} mm, changed Scenes={changed}/8");
    }

    #[test]
    fn local_reach_matches_original_seeded_joins_splits_and_rendering() {
        let mut design = Design::grid(GridSource::new(9, 10));
        let pivots: Vec<_> = design.as_grid().unwrap().user_pivots().collect();
        let mut seed = 0x5eed_u64;
        let mut max: f64 = 0.0;
        for i in 0..40 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let pivot =
                if i < 9 { knotwork_core::Pivot::new(2, 1) } else { pivots[(seed >> 32) as usize % pivots.len()] };
            design
                .set_break(
                    pivot,
                    [knotwork_core::Break::Horizontal, knotwork_core::Break::Vertical, knotwork_core::Break::None]
                        [i % 3],
                )
                .unwrap();
            let baseline = baseline_scene(&design);
            let scene = layout(
                &design.weave().unwrap(),
                &design,
                &Style::default(),
                Purpose::Screen,
                &LayoutOptions::default(),
            )
            .unwrap();
            max = max.max(compare_baseline(&scene, &baseline));
            assert_eq!(scene_fingerprint(&scene), scene_fingerprint(&baseline));
            if i % 10 == 0 {
                use knotwork_render::{RasterOptions, svg_to_png};
                let raster = RasterOptions { dpi: 300.0, ..Default::default() };
                // Rasterise the changed OverSegment geometry directly. Unit
                // tests and knotwork-render link distinct copies of knotwork-geom, so
                // pass SVG bytes across that boundary rather than Scene types.
                let svg = |scene: &Scene| {
                    let mut svg = String::from(
                        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90mm\" height=\"100mm\" viewBox=\"0 0 90 100\">",
                    );
                    for it in scene.items.iter().filter(|it| it.role == Role::OverSegment) {
                        svg.push_str("<path fill=\"none\" stroke=\"black\" stroke-width=\"3\" d=\"");
                        write_path_data(&mut svg, &it.path, Vec2::ZERO, 9);
                        svg.push_str("\"/>");
                    }
                    svg.push_str("</svg>");
                    svg
                };
                let old = svg(&baseline);
                let new = svg(&scene);
                assert_eq!(new, old, "rendered SVG bytes, seeded edit {i}");
                assert_eq!(svg_to_png(&new, &raster).unwrap(), svg_to_png(&old, &raster).unwrap());
            }
        }
        std::println!("seeded baseline differential: max={max:e} mm");
    }

    #[test]
    fn straight_reach_preserves_complete_scenes() {
        let design = Design::grid(GridSource::new(29, 30));
        let knot = design.weave().unwrap();
        for mode in [GeometryMode::Painted, GeometryMode::True] {
            for angle in [30.0, 45.0, 60.0] {
                let style = Style { crossing_angle_deg: angle, ..Default::default() };
                let opts = LayoutOptions { mode: Some(mode), ..Default::default() };
                let mut reference = LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
                reference.trace_all = true;
                let reference = reference.finish().unwrap();
                let mut stepped = LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
                while !stepped.step(200).is_finished() {}
                assert_eq!(stepped.finish().unwrap(), reference);
            }
        }
    }

    #[test]
    fn resumed_strands_and_straight_reach_match_reference_exactly() {
        let mut free = Design::grid(GridSource::new(1, 1));
        free.source = Source::Free(knotwork_core::FreeSource::polygon(101, 100.0));
        let mut shortcuts = 0;
        for design in [Design::grid(GridSource::new(19, 20)), free] {
            let knot = design.weave().unwrap();
            for family in [
                CurveFamily::ArcLine(Default::default()),
                CurveFamily::TangentBezier(Default::default()),
                CurveFamily::Biarc(Default::default()),
            ] {
                for slide in [0.5, 0.3] {
                    let style = Style { family: Some(family), slide, ..Default::default() };
                    let opts = LayoutOptions::default();
                    let mut b = LayoutBuilder::new(&knot, &design, &style, Purpose::Screen, &opts).unwrap();
                    while b.stage == Stage::Strands {
                        b.step(7);
                    }
                    let curves = Curves { knot: &knot, emb: &b.emb, rs: &b.rs };
                    for (strand, g) in knot.strands().iter().zip(b.geoms.iter().flatten()) {
                        let cl = curves.strand(strand).unwrap();
                        // Debug includes segment lengths, cumulative lengths,
                        // anchors, crossing positions, and end frames: exact f64s.
                        assert_eq!(format!("{:?}", g.cl), format!("{cl:?}"));
                        let rotation = cl.crossings.first().map_or(0.0, |x| cl.path.s_of(x.pos));
                        let rib = crate::ribbon::ribbon(&cl.path, g.hw.clone(), opts.tolerances.flatten_mm, rotation);
                        assert_eq!(format!("{:?}", g.rib.left), format!("{:?}", rib.left));
                        assert_eq!(format!("{:?}", g.rib.right), format!("{:?}", rib.right));
                        assert_eq!(g.rib.tight, rib.tight);
                        assert_eq!(format!("{:?}", g.pieces), format!("{:?}", pieces(&cl.path, &cl)));
                        assert_eq!(g.whole.as_ref().unwrap(), &cl.path.to_bezpath());
                        assert_eq!(b.strands[strand.id.0 as usize].length_mm, measure(g.whole.as_ref().unwrap()));
                    }
                    for c in knot.crossings() {
                        let [Some(un), Some(ov)] = b.find[c.id.0 as usize] else { panic!("missing Pass") };
                        let go = b.geoms[ov.0].as_ref().unwrap();
                        let gu = b.geoms[un.0].as_ref().unwrap();
                        let (po, pu) = (&go.pieces[ov.1], &gu.pieces[un.1]);
                        let cos = go.cl.crossings[ov.1].dir.dot(gu.cl.crossings[un.1].dir).abs().min(1.0);
                        let sin = libm::sqrt(1.0 - cos * cos).max(0.2);
                        let straight = (b.asm.dil / sin).max((b.asm.h + b.asm.dil * cos) / sin) + b.asm.o;
                        if straight_reach_dominates(go, po, gu, pu, straight, b.asm.o) {
                            let traced = traced_reach(go, po, gu, pu, b.asm.dil, b.asm.o);
                            assert_eq!([straight.max(traced[0]), straight.max(traced[1])], [straight; 2]);
                            shortcuts += 1;
                        }
                    }
                }
            }
        }
        assert!(shortcuts > 500, "exercise the actual fast path: {shortcuts}");
    }

    #[test]
    fn long_strand_construction_yields_before_finishing_each_phase() {
        let design = Design::grid(GridSource::new(49, 50));
        let knot = design.weave().unwrap();
        assert_eq!(knot.strands().len(), 1);
        let mut b = LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &LayoutOptions::default())
            .unwrap()
            .with_skeleton_checkpoint();
        b.step(200);
        assert!(!b.skeleton_ready());
        assert!(b.centrelines.is_empty());
        assert_eq!(b.phase_name(), "embedding");
        assert!(b.emb.vertex_pos.len() <= 200);
        while b.embed_build.is_some() {
            b.step(200);
        }
        assert_eq!(b.emb, embed(&design, &knot, b.rs.cell_mm, 0.5).unwrap());
        b.step(200);
        assert_eq!(b.centre_build.as_ref().unwrap().phase_name(), "centreline pass slots");
        let mut steps = 1;
        while !b.skeleton_ready() {
            b.step(200);
            steps += 1;
        }
        assert!(steps > knot.strands()[0].route.len() / 200);
        let preview = b.take_skeleton().unwrap();
        b.step(200); // consume the checkpoint Centreline
        b.step(200); // sample part of the Ribbon
        assert!(b.ribbon_build.is_some());
        assert!(b.geoms.is_empty());
        while b.phase_name() != "pieces" {
            b.step(200);
        }
        b.step(200);
        assert!(b.geoms.is_empty(), "piece preparation must also yield");
        let scene = b.finish().unwrap();
        assert_eq!(preview.items[0].path, scene.items.iter().find(|i| i.role == Role::Centreline).unwrap().path);
    }

    #[test]
    fn open_runoffs_and_deformation_yield_and_match_original_centrelines() {
        let mut grid = GridSource::new(29, 30);
        grid.border = Border::Open { sides: SideSet::of(&[Side::E]) };
        for design in [Design::grid(grid), Design::grid(GridSource::new(29, 30))] {
            let knot = design.weave().unwrap();
            for slide in [0.5, 0.3] {
                let style = Style { slide, ..Default::default() };
                let rs = resolve_style(&style, Purpose::Screen).unwrap();
                let emb = embed(&design, &knot, rs.cell_mm, slide).unwrap();
                let curves = Curves { knot: &knot, emb: &emb, rs: &rs };
                let w = crate::Deformation::Arc { bend_deg: 30.0 }.warp(warp_frame(&emb.vertex_pos, rs.cell_mm));
                for strand in knot.strands() {
                    let reference = curves.strand(strand).unwrap();
                    let mut build = CentreBuild::new(strand, &knot).unwrap();
                    let mut steps = 0;
                    while !build.step(&curves, strand, 7) {
                        steps += 1;
                    }
                    assert!(steps > strand.route.len() / 7);
                    let cl = build.finish().unwrap();
                    assert_eq!(format!("{cl:?}"), format!("{reference:?}"));
                    let expected = crate::deform::warp_centreline(reference, &w);
                    let mut build = WarpBuild::new(cl);
                    assert!(!build.step(&w, 1));
                    while !build.step(&w, 7) {}
                    let actual = build.finish(&w);
                    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
                }
            }
        }
    }

    #[test]
    fn resumed_regions_preserve_accumulation_order_and_yield_inside_large_faces() {
        let mut free = Design::grid(GridSource::new(1, 1));
        free.source = Source::Free(knotwork_core::FreeSource::polygon(1000, 100.0));
        for design in [Design::grid(GridSource::new(19, 20)), free] {
            let knot = design.weave().unwrap();
            let emb = embed(&design, &knot, 10.0, 0.5).unwrap();
            let sc = knot.scaffold();
            let bounds = Rect::new(-1.0, -2.0, 3.0, 4.0);
            // Independent reference: the original whole-pass algorithm.
            let mut acc = alloc::vec![(Vec2::ZERO, 0u32); knot.regions().len()];
            for v in sc.vertices() {
                let r = knot.region_of_vertex(v).0 as usize;
                acc[r].0 += emb.pos(v).to_vec2();
                acc[r].1 += 1;
            }
            for f in (0..sc.face_count() as u32).map(FaceId).filter(|f| !sc.is_outer_face(*f)) {
                let (mut sum, mut count) = (Vec2::ZERO, 0u32);
                for d in sc.face_darts(f) {
                    sum += emb.pos(sc.dart_vertex(d)).to_vec2();
                    count += 1;
                }
                if count > 0 {
                    let r = knot.region_of_face(f).0 as usize;
                    acc[r].0 += sum / f64::from(count);
                    acc[r].1 += 1;
                }
            }
            let mut build = RegionBuild::default();
            let mut out = Vec::new();
            let mut steps = 0;
            while !build.step(&knot, &emb, bounds, &mut out) {
                steps += 1;
            }
            assert!(steps >= sc.vertex_count() + sc.dart_count() / 2);
            for r in &out {
                let (sum, count) = acc[r.index as usize];
                let expected = if r.outer || count == 0 {
                    Point::new(bounds.x0, bounds.y0)
                } else {
                    (sum / f64::from(count)).to_point()
                };
                assert_eq!(r.centroid, expected, "bit-identical accumulation order");
            }
        }
    }

    /// The indexed piece lookup answers exactly as the linear scan on closed
    /// and open Strands, at and around every piece boundary and beyond the path.
    #[test]
    fn piece_index_matches_linear_scan() {
        let mut open = GridSource::new(17, 6);
        open.border = Border::Open { sides: SideSet::of(&[Side::E]) };
        for (design, want_open) in [(Design::grid(GridSource::new(17, 5)), false), (Design::grid(open), true)] {
            let knot = design.weave().unwrap();
            let opts = LayoutOptions::default();
            let mut b = LayoutBuilder::new(&knot, &design, &Style::default(), Purpose::Screen, &opts).unwrap();
            while b.stage == Stage::Strands {
                b.step(1);
            }
            let mut checked = 0;
            for g in b.geoms.iter().flatten() {
                let (pieces, path) = (&g.pieces, &g.cl.path);
                let Some(ix) = PieceIndex::new(pieces, path) else { continue };
                assert_eq!(ix.closed, path.closed);
                let mut probes = alloc::vec![-path.len, 0.0, path.len, 1.5 * path.len];
                for p in pieces {
                    for d in [-1e-6, -1e-7, -5e-8, 0.0, 5e-8, 1e-7, 1e-6, 0.5 * p.span] {
                        probes.extend([p.sa + d, p.sa + p.span + d, p.sa + d + path.len, p.sa + d - path.len]);
                    }
                }
                for s in probes {
                    assert_eq!(piece_of(pieces, path, s, Some(&ix)), piece_of(pieces, path, s, None), "s = {s}");
                    checked += 1;
                }
                if want_open {
                    assert!(!path.closed);
                }
            }
            assert!(checked > 1000, "{checked}");
        }
    }
}
