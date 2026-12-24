//! The Validation engine and the export gate.
//!
//! [`check_registry`] lists the checks a (Purpose, Profile, Material) runs;
//! [`validate`] prepares the geometry once and runs them, producing a
//! [`ValidationReport`] — never `Err`, never a panic, whatever the Scene;
//! [`export`] validates, gates on errors unless `force`, and emits.
//!
//! Inputs that `knotwork-geom` provides (`Scene.bridges`, `Scene.islands`,
//! `Scene.frame`) are read when present: until then C01/C02 report that the
//! analysis is missing (a Warning) instead of passing silently.

use alloc::borrow::Cow;
use alloc::string::ToString;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Rect, Shape};
use knotwork_geom::{GeometryMode, Layer, Purpose, Scene, flatten};

use crate::material::{LaserPolicy, Material, MaterialClass};
use crate::prepare::{OpRules, Prepared, prepare};
use crate::profile::{Bed, Construct, KerfMode, Profile, shipped_profiles};
use crate::report::{
    CheckCode, Fix, FixAction, Issue, Location, Measure, Param, Params, Severity, ValidationReport, round3,
};
use crate::settings::{CncSpec, ExportSettings, LaserSpec, PlotterMode, PlotterSpec, StencilSpec, TracingTool};
use crate::validate::{fix, issue, mm, params, validate_print, validate_transfer};
use crate::{Artifact, Error, Format, Orientation};

/// Identifies a check; the code is the check.
pub type CheckId = CheckCode;

/// The ordered registry: (code, Purposes it runs for).
const REGISTRY: [(CheckCode, &[Purpose]); 22] = [
    (CheckCode::C01, &[Purpose::CutStencil, Purpose::Laser]),
    (CheckCode::C02, &[Purpose::CutStencil]),
    (CheckCode::S03, &[Purpose::CutStencil]),
    (CheckCode::C03, &[Purpose::CutStencil, Purpose::Laser]),
    (CheckCode::C04, &[Purpose::Laser]),
    (CheckCode::S05, &[Purpose::CutStencil, Purpose::Plotter]),
    (CheckCode::S06, &[Purpose::CutStencil, Purpose::Laser, Purpose::Plotter]),
    (CheckCode::S07, &[Purpose::CutStencil]),
    (
        CheckCode::C05,
        &[Purpose::Print, Purpose::TransferSheet, Purpose::CutStencil, Purpose::Laser, Purpose::Plotter, Purpose::Cnc],
    ),
    (CheckCode::C06, &[Purpose::CutStencil, Purpose::Laser, Purpose::Plotter, Purpose::Cnc]),
    (CheckCode::C07, &[Purpose::CutStencil, Purpose::Laser, Purpose::Plotter, Purpose::Cnc]),
    (CheckCode::C08, &[Purpose::CutStencil, Purpose::Laser, Purpose::Plotter, Purpose::Cnc]),
    (CheckCode::C09, &[Purpose::CutStencil, Purpose::Laser, Purpose::Plotter]),
    (
        CheckCode::C10,
        &[
            Purpose::Screen,
            Purpose::Print,
            Purpose::TransferSheet,
            Purpose::CutStencil,
            Purpose::Laser,
            Purpose::Plotter,
            Purpose::Cnc,
            Purpose::Solid,
            Purpose::Chart,
        ],
    ),
    (CheckCode::C11, &[Purpose::Laser, Purpose::Plotter]),
    (CheckCode::C12, &[Purpose::CutStencil]),
    (CheckCode::S09, &[Purpose::CutStencil, Purpose::Laser]),
    (CheckCode::C13, &[Purpose::Solid]),
    (CheckCode::T01, &[Purpose::TransferSheet]),
    (CheckCode::N01, &[Purpose::Cnc]),
    (CheckCode::M01, &[Purpose::Solid]),
    (
        CheckCode::S12,
        &[
            Purpose::Screen,
            Purpose::Print,
            Purpose::TransferSheet,
            Purpose::CutStencil,
            Purpose::Laser,
            Purpose::Plotter,
            Purpose::Cnc,
            Purpose::Solid,
            Purpose::Chart,
        ],
    ),
];

/// The checks that will run for a Purpose, Profile and Material, in report
/// order (the GUI's checklist). Always contains C10. Checks whose
/// inputs do not exist yet (C14 chart, C15 round-trip) are not listed; the
/// Solid checks (C13, M01, and C03 clearance/detail) run on the mesh.
pub fn check_registry(purpose: Purpose, profile: &Profile, material: Option<&Material>) -> Vec<CheckId> {
    REGISTRY
        .iter()
        .filter(|(_, ps)| ps.contains(&purpose))
        .filter(|(code, _)| match code {
            CheckCode::C02 => material.is_some_and(|m| m.min_bridge_mm.is_some()),
            CheckCode::C03 => material.is_some_and(|m| m.min_feature_mm.is_some()),
            CheckCode::S05 => profile.cutter.is_some_and(|c| c.min_piece_mm.is_some()),
            CheckCode::S06 => material.is_some(),
            CheckCode::C05 => {
                matches!(purpose, Purpose::Print | Purpose::TransferSheet | Purpose::Cnc) || profile.bed.is_some()
            }
            CheckCode::C08 => profile.format == Format::Svg || profile.forbidden.contains(Construct::StrokeAsGeometry),
            CheckCode::C09 => profile.budget.is_limited(),
            _ => true,
        })
        .map(|(code, _)| *code)
        .collect()
}

/// The V-bit depth for a ribbon `width_mm` and bit angle:
/// `w / (2·tan(θ/2))` — 90° → 0.5·w, 60° → 0.866·w, 30° → 1.866·w.
pub fn vbit_depth(width_mm: f64, bit_deg: f64) -> f64 {
    width_mm / (2.0 * libm::tan(bit_deg.to_radians() / 2.0))
}

/// How a rectangle sits on a bed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BedFit {
    /// Fits as is.
    Fits,
    /// Fits after a quarter turn.
    FitsRotated,
    /// Does not fit either way; `by` is the overhang `[w, h]` as given.
    Exceeds {
        /// Overhang in mm.
        by: [f64; 2],
    },
}

/// Fits `w × h` mm (already including kerf and marks) on a bed.
pub fn bed_fit(w: f64, h: f64, bed: &Bed) -> BedFit {
    if bed.fits(w, h) {
        BedFit::Fits
    } else if bed.fits(h, w) {
        BedFit::FitsRotated
    } else {
        BedFit::Exceeds { by: [(w - bed.w_mm).max(0.0), (h - bed.h_mm).max(0.0)] }
    }
}

/// The forbidden constructs found in an SVG string (C08 post-emit scan).
pub fn scan_forbidden(svg: &str, profile: &Profile) -> Vec<Construct> {
    profile.forbidden.iter().filter(|c| c.svg_tokens().iter().any(|t| svg.contains(t))).collect()
}

/// C08 as Issues over an emitted SVG string (an Internal error: render's
/// fabrication mode must never emit these).
pub fn check_svg(svg: &str, profile: &Profile) -> Vec<Issue> {
    scan_forbidden(svg, profile)
        .into_iter()
        .map(|c| {
            let mut i = issue(
                CheckCode::C08,
                Severity::Error,
                "fab-c08-forbidden",
                params(&[("construct", Param::Text(c.as_str().to_string()))]),
            );
            i.fixes.push(fix(
                "remove_construct",
                "fab-fix-remove-construct",
                Params::new(),
                FixAction::RemoveConstruct { construct: Cow::Borrowed(c.as_str()) },
            ));
            i
        })
        .collect()
}

fn layer_name(op: Layer) -> &'static str {
    match op {
        Layer::Cut => "cut",
        Layer::Score => "score",
        Layer::Engrave => "engrave",
        Layer::Registration => "registration",
        _ => "other",
    }
}

fn at(p: knotwork_geom::kurbo::Point) -> [f64; 2] {
    [round3(p.x), round3(p.y)]
}

fn count(v: usize) -> Param {
    Param::Int(i64::try_from(v).unwrap_or(i64::MAX))
}

fn u32_of(v: usize) -> u32 {
    u32::try_from(v).unwrap_or(u32::MAX)
}

fn finite_rect(r: Rect) -> bool {
    [r.x0, r.y0, r.x1, r.y1].iter().all(|v| v.is_finite())
}

/// Everything the checks read, computed once.
struct Cx<'a> {
    scene: &'a Scene,
    purpose: Purpose,
    profile: &'a Profile,
    material: Option<&'a Material>,
    format: Format,
    stencil: StencilSpec,
    laser: LaserSpec,
    plotter: PlotterSpec,
    cnc: CncSpec,
    prep: Prepared,
    /// Outer rectangle of what is cut (Frame, else bounds).
    outer: Rect,
    pencil_mm: f64,
    kerf_mode: KerfMode,
    kerf_mm: f64,
    /// Width of a window after the pencil inset.
    window_mm: f64,
    /// Scale that makes every bridge and feature legal (≥ 1).
    s_legal: f64,
}

impl Cx<'_> {
    fn size(&self) -> [f64; 2] {
        [self.outer.width(), self.outer.height()]
    }

    fn is_laser(&self) -> bool {
        self.profile.is_laser() || (self.profile.cutter.is_none() && self.purpose == Purpose::Laser)
    }

    fn is_blade(&self) -> bool {
        self.profile.is_plotter() || (self.profile.cutter.is_none() && self.purpose == Purpose::Plotter)
    }

    fn bed(&self) -> Option<Bed> {
        match self.purpose {
            Purpose::Laser => self.laser.bed.clone().or_else(|| self.profile.bed.clone()),
            Purpose::Plotter => self.plotter.mat.clone().or_else(|| self.profile.bed.clone()),
            Purpose::Cnc => self.cnc.bed.clone().or_else(|| self.profile.bed.clone()),
            _ => self.profile.bed.clone(),
        }
    }

    fn bridge_k(&self) -> f64 {
        let k = self.stencil.bridge_k.or(self.material.map(|m| m.bridge_k)).unwrap_or(0.25);
        if k.is_finite() { k.clamp(0.0, 0.5) } else { 0.25 }
    }

    fn required_bridge(&self) -> Option<f64> {
        let min = self.material?.min_bridge_mm.as_ref()?.value;
        Some(min.max(self.bridge_k() * self.scene.width_mm))
    }

    fn min_feature(&self) -> Option<f64> {
        self.material?.min_feature_mm.as_ref().map(|g| g.value)
    }

    /// Features compared with the Material's minimum: the window (ribbon
    /// minus the pencil inset) and, on a laser, the Gap as breathing room.
    fn features(&self) -> Vec<(&'static str, f64)> {
        let mut f = alloc::vec![("window", self.window_mm)];
        if self.purpose == Purpose::Laser && self.scene.gap_mm > 0.0 {
            f.push(("gap", self.scene.gap_mm));
        }
        f.retain(|(_, v)| v.is_finite());
        f
    }

    fn scale_fix(&self, s: f64) -> Fix {
        let s = libm::ceil(s * 1000.0) / 1000.0;
        let [w, h] = self.size();
        let new = [round3(w * s), round3(h * s)];
        let fits = self.bed().is_none_or(|b| !matches!(bed_fit(new[0], new[1], &b), BedFit::Exceeds { .. }));
        fix(
            "scale_to_legal",
            "fab-fix-scale-to-legal",
            params(&[
                ("s", Param::Number(s)),
                ("w", mm(new[0])),
                ("h", mm(new[1])),
                ("fits", Param::Int(i64::from(fits))),
            ]),
            FixAction::ScaleToLegal { s, new_size_mm: new },
        )
    }
}

fn resolve<'a>(
    scene: &'a Scene,
    purpose: Purpose,
    profile: &'a Profile,
    material: Option<&'a Material>,
    settings: &ExportSettings,
) -> Cx<'a> {
    let stencil = settings.stencil.clone().unwrap_or_default();
    let laser = settings.laser.clone().unwrap_or_default();
    let plotter = settings.plotter.clone().unwrap_or_default();
    let cnc = settings.cnc.clone().unwrap_or_default();
    let rules = OpRules {
        score_under_gaps: laser.score_under_gaps,
        engrave_regions: laser.engrave_regions,
        draw: purpose == Purpose::Plotter && plotter.mode == PlotterMode::Draw,
        frame: purpose == Purpose::CutStencil || (purpose == Purpose::Laser && laser.stencil),
    };
    let prep = prepare(scene, purpose, rules);
    let outer = match scene.frame {
        Some(f) if rules.frame && finite_rect(f) => f,
        _ => scene.bounds,
    };
    let pencil_mm = if purpose == Purpose::CutStencil {
        stencil
            .pencil_offset_mm
            .or_else(|| material.and_then(|m| m.pencil_offset_mm.as_ref()).map(|g| g.value))
            .unwrap_or(stencil.tool.offset_mm())
    } else {
        0.0
    };
    let kerf_mode = laser.kerf.unwrap_or(profile.kerf_default);
    let kerf_mm = match kerf_mode {
        KerfMode::None => 0.0,
        _ => laser.kerf_mm.or_else(|| material.and_then(|m| m.kerf_mm.as_ref()).map(|g| g.value)).unwrap_or(0.0),
    };
    let window_mm = scene.width_mm - 2.0 * pencil_mm.max(0.0);
    let mut cx = Cx {
        scene,
        purpose,
        profile,
        material,
        format: settings.format.unwrap_or(profile.format),
        stencil,
        laser,
        plotter,
        cnc,
        prep,
        outer,
        pencil_mm,
        kerf_mode,
        kerf_mm: if kerf_mm.is_finite() { kerf_mm.max(0.0) } else { 0.0 },
        window_mm,
        s_legal: 1.0,
    };
    // Scale-to-legal: s = max(min_bridge / bridge_i, min_feature / feature_i).
    let mut s: f64 = 1.0;
    if purpose == Purpose::CutStencil
        && let Some(req) = cx.required_bridge()
    {
        for b in &scene.bridges {
            if b.min_width_mm > 0.0 && b.min_width_mm < req {
                s = s.max(req / b.min_width_mm);
            }
        }
    }
    if matches!(purpose, Purpose::CutStencil | Purpose::Laser)
        && let Some(min) = cx.min_feature()
    {
        for (_, f) in cx.features() {
            if f > 0.0 && f < min {
                s = s.max(min / f);
            }
        }
    }
    cx.s_legal = if s.is_finite() { s } else { 1.0 };
    cx
}

// ───────────────────────────── checks ─────────────────────────────

/// One physical Island: the nodes of an [`IslandGraph`] component that does
/// not reach the Frame.
struct IslandInfo {
    /// The component id (index of its first node).
    id: u32,
    area_mm2: f64,
    /// Area-weighted centroid of its pieces.
    centroid: knotwork_geom::kurbo::Point,
    /// Where an added Bridge reaches material connected to the Frame.
    nearest: knotwork_geom::kurbo::Point,
}

/// The number of physical pieces (components across Bridges) and the
/// Islands among them, in node order.
fn physical_pieces(graph: &knotwork_geom::IslandGraph) -> (usize, Vec<IslandInfo>) {
    let mut components: Vec<usize> = graph.nodes.iter().map(|n| n.component).collect();
    components.sort_unstable();
    components.dedup();
    let mut out: Vec<IslandInfo> = Vec::new();
    for node in &graph.nodes {
        if node.touches_frame {
            continue;
        }
        let id = u32_of(node.component);
        let area = if node.area_mm2.is_finite() { node.area_mm2.max(0.0) } else { 0.0 };
        match out.iter_mut().find(|i| i.id == id) {
            Some(i) => {
                let total = i.area_mm2 + area;
                if total > 0.0 {
                    i.centroid = (i.centroid.to_vec2() * (i.area_mm2 / total)
                        + node.centroid.to_vec2() * (area / total))
                        .to_point();
                }
                i.area_mm2 = total;
            }
            None => {
                out.push(IslandInfo { id, area_mm2: area, centroid: node.centroid, nearest: node.nearest_material })
            }
        }
    }
    (components.len(), out)
}

/// C01 Islands, one per
/// physical piece that does not reach the Frame.
fn c01(cx: &Cx, r: &mut ValidationReport) {
    if cx.purpose == Purpose::Laser && !cx.laser.stencil {
        return;
    }
    let Some(graph) = &cx.scene.islands else {
        r.issues.push(issue(CheckCode::C01, Severity::Warning, "fab-c01-not-computed", Params::new()));
        return;
    };
    let (pieces, islands) = physical_pieces(graph);
    r.summary.pieces = u32_of(pieces);
    r.summary.islands = u32_of(islands.len());
    let width = cx.required_bridge().unwrap_or(1.0);
    for isl in islands {
        let id = isl.id;
        let mut i = issue(
            CheckCode::C01,
            Severity::Error,
            "fab-c01-island",
            params(&[("area", Param::Quantity(Measure { value: round3(isl.area_mm2), unit: Cow::Borrowed("mm2") }))]),
        );
        i.location = Location::Island { id, at: at(isl.centroid) };
        let mut add = fix(
            "add_bridge",
            "fab-fix-add-bridge",
            params(&[("width", mm(width))]),
            FixAction::AddBridge { island: id, at: at(isl.nearest), width_mm: round3(width) },
        );
        add.auto = false;
        let mut merge =
            fix("merge_island", "fab-fix-merge-island", Params::new(), FixAction::MergeIsland { island: id });
        merge.auto = false;
        i.fixes.push(add);
        i.fixes.push(merge);
        r.issues.push(i);
    }
}

/// C02 Bridge width per Material and S03 Bridge length.
fn c02_s03(cx: &Cx, r: &mut ValidationReport, run_c02: bool, run_s03: bool) {
    let bridges = &cx.scene.bridges;
    r.summary.min_bridge_mm =
        bridges.iter().map(|b| b.min_width_mm).filter(|v| v.is_finite()).min_by(f64::total_cmp).map(round3);
    let crossing_at = |c: u32| cx.scene.crossings.get(c as usize).map_or([0.0, 0.0], |x| at(x.at));
    if run_c02 && let Some(req) = cx.required_bridge() {
        if bridges.is_empty() && !cx.scene.crossings.is_empty() {
            r.issues.push(issue(CheckCode::C02, Severity::Warning, "fab-c02-not-measured", Params::new()));
        }
        let failing: Vec<_> = bridges.iter().filter(|b| b.min_width_mm < req).collect();
        let all = failing.len() * 4 > bridges.len();
        let g = cx.scene.gap_mm;
        let widen_to = |b: &knotwork_geom::BridgeMetric| {
            let sin = cx
                .scene
                .crossings
                .get(b.crossing as usize)
                .map_or(1.0, |c| libm::sin(c.angle_deg.to_radians()).abs())
                .max(0.1);
            round3(g + (req - b.min_width_mm).max(0.0) / sin)
        };
        let widen_all = failing.iter().map(|b| widen_to(b)).fold(g, f64::max);
        for b in &failing {
            let mut i = issue(
                CheckCode::C02,
                Severity::Error,
                "fab-c02-bridge",
                params(&[("width", mm(b.min_width_mm)), ("required", mm(req))]),
            );
            i.location = Location::Bridge { crossing: b.crossing, at: crossing_at(b.crossing) };
            i.measured = Some(Measure::mm(b.min_width_mm));
            i.limit = Some(Measure::mm(req));
            i.fixes.push(cx.scale_fix(cx.s_legal));
            if all {
                i.fixes.push(fix(
                    "widen_gap_all",
                    "fab-fix-widen-gap-all",
                    params(&[("gap", mm(widen_all))]),
                    FixAction::WidenGapAll { to_mm: widen_all },
                ));
            } else {
                let to = widen_to(b);
                i.fixes.push(fix(
                    "widen_gap",
                    "fab-fix-widen-gap",
                    params(&[("gap", mm(to))]),
                    FixAction::WidenGap { crossing: b.crossing, to_mm: to },
                ));
            }
            r.issues.push(i);
        }
    }
    let max_len = cx
        .stencil
        .max_bridge_length_mm
        .or_else(|| cx.material.and_then(|m| m.max_bridge_length_mm.as_ref()).map(|g| g.value));
    if run_s03 && let Some(max) = max_len {
        for b in bridges.iter().filter(|b| b.length_mm > max) {
            let mut i = issue(
                CheckCode::S03,
                Severity::Warning,
                "fab-s03-bridge-length",
                params(&[("length", mm(b.length_mm)), ("max", mm(max))]),
            );
            i.location = Location::Bridge { crossing: b.crossing, at: crossing_at(b.crossing) };
            i.measured = Some(Measure::mm(b.length_mm));
            i.limit = Some(Measure::mm(max));
            r.issues.push(i);
        }
    }
}

/// C03 Minimum feature / breathing room (laser 1 mm V; film C).
fn c03(cx: &Cx, r: &mut ValidationReport) {
    let features = cx.features();
    r.summary.min_feature_mm = features.iter().map(|(_, v)| *v).min_by(f64::total_cmp).map(round3);
    let Some(min) = cx.min_feature() else { return };
    for (what, v) in features {
        if v < min {
            let mut i = issue(
                CheckCode::C03,
                Severity::Error,
                "fab-c03-feature",
                params(&[("feature", Param::Text(what.to_string())), ("width", mm(v)), ("min", mm(min))]),
            );
            i.measured = Some(Measure::mm(v));
            i.limit = Some(Measure::mm(min));
            if v > 0.0 {
                i.fixes.push(cx.scale_fix(cx.s_legal));
            }
            r.issues.push(i);
        }
    }
}

/// C04 Minimum part size for free pieces (laser 6 mm).
fn c04(cx: &Cx, r: &mut ValidationReport) {
    let Some(graph) = &cx.scene.islands else { return };
    let min = cx.material.and_then(|m| m.min_piece_mm.as_ref()).map_or(6.0, |g| g.value);
    for isl in physical_pieces(graph).1 {
        let size = libm::sqrt(isl.area_mm2.max(0.0));
        if size.is_nan() || size >= min {
            continue;
        }
        let id = isl.id;
        let mut i = issue(CheckCode::C04, Severity::Warning, "fab-c04-small-part", params(&[("min", mm(min))]));
        i.location = Location::Island { id, at: at(isl.centroid) };
        i.measured = Some(Measure::mm(size));
        i.limit = Some(Measure::mm(min));
        let mut merge =
            fix("merge_island", "fab-fix-merge-island", Params::new(), FixAction::MergeIsland { island: id });
        merge.auto = false;
        i.fixes.push(merge);
        r.issues.push(i);
    }
}

/// S05 Minimum waste piece for a knife blade (19 mm).
fn s05(cx: &Cx, r: &mut ValidationReport) {
    let Some(min) = cx.profile.cutter.and_then(|c| c.min_piece_mm) else { return };
    let mut small = 0usize;
    let mut worst: Option<(usize, f64)> = None;
    for (idx, p) in cx.prep.paths.iter().enumerate() {
        if p.op != Layer::Cut || !p.closed || p.path.elements().is_empty() {
            continue;
        }
        let b = p.path.bounding_box();
        let size = b.width().max(b.height());
        if size < min {
            small += 1;
            if worst.is_none_or(|(_, s)| size < s) {
                worst = Some((idx, size));
            }
        }
    }
    if let Some((idx, size)) = worst {
        let mut i = issue(
            CheckCode::S05,
            Severity::Warning,
            "fab-s05-small-piece",
            params(&[("count", count(small)), ("min", mm(min))]),
        );
        i.location = Location::Path { layer: Cow::Borrowed("cut"), index: u32_of(idx) };
        i.measured = Some(Measure::mm(size));
        i.limit = Some(Measure::mm(min));
        if size > 0.0 {
            i.fixes.push(cx.scale_fix(min / size));
        }
        r.issues.push(i);
    }
}

fn switch_profile(id: &'static str) -> Fix {
    fix(
        "switch_profile",
        "fab-fix-switch-profile",
        params(&[("profile", Param::Text(id.to_string()))]),
        FixAction::SwitchProfile { profile: Cow::Borrowed(id) },
    )
}

fn switch_material(id: &'static str) -> Fix {
    fix(
        "switch_material",
        "fab-fix-switch-material",
        params(&[("material", Param::Text(id.to_string()))]),
        FixAction::SwitchMaterial { material: Cow::Borrowed(id) },
    )
}

/// S06 Material ↔ cutter compatibility.
fn s06(cx: &Cx, r: &mut ValidationReport) {
    let Some(m) = cx.material else { return };
    let gate = |id: &'static str, p: Params, fixes: Vec<Fix>, measured: Option<(f64, f64)>| {
        let mut i = issue(CheckCode::S06, Severity::Error, id, p);
        if let Some((v, l)) = measured {
            i.measured = Some(Measure::mm(v));
            i.limit = Some(Measure::mm(l));
        }
        i.fixes = fixes;
        i
    };
    let name =
        || params(&[("material", Param::Text(m.id.to_string())), ("profile", Param::Text(cx.profile.id.to_string()))]);
    if cx.is_laser() && m.laser == LaserPolicy::Never {
        r.issues.push(gate(
            "fab-s06-never-laser",
            name(),
            alloc::vec![switch_profile("cricut_12x12"), switch_material("pet_190")],
            None,
        ));
    }
    let blade = cx.is_blade() || (cx.purpose == Purpose::CutStencil && !cx.is_laser() && cx.profile.cutter.is_some());
    if blade && m.laser == LaserPolicy::Only {
        r.issues.push(gate(
            "fab-s06-laser-only",
            name(),
            alloc::vec![switch_profile("lightburn"), switch_material("pet_190")],
            None,
        ));
    }
    if let (Some(c), Some(t)) = (cx.profile.cutter, m.thickness()) {
        let laser_ok = m.laser != LaserPolicy::Never;
        let alt = || {
            let mut f = alloc::vec![switch_material("pet_190")];
            if laser_ok && !c.laser {
                f.push(switch_profile("lightburn"));
            }
            f
        };
        for (limit, id) in [
            (c.max_thickness_mm, "fab-s06-thickness"),
            (c.clearance_mm, "fab-s06-clearance"),
            (c.blade_exposure_mm, "fab-s06-blade-exposure"),
        ] {
            if let Some(l) = limit
                && t > l + 1e-9
            {
                r.issues.push(gate(id, name(), alt(), Some((t, l))));
            }
        }
    }
    if let Some(maxw) = cx.profile.cutter.and_then(|c| c.max_width_mm) {
        let [w, h] = cx.size();
        let narrow = w.min(h);
        if narrow > maxw + 1e-9 {
            r.issues.push(gate(
                "fab-s06-width",
                name(),
                alloc::vec![fix("split_pages", "fab-fix-split-pages", Params::new(), FixAction::SplitPages)],
                Some((narrow, maxw)),
            ));
        }
    }
    if m.hidden {
        r.issues.push(issue(
            CheckCode::S06,
            Severity::Warning,
            "fab-s06-untested-material",
            params(&[("material", Param::Text(m.id.to_string()))]),
        ));
    }
}

/// S07 Frame present and margin ≥ 10 mm.
fn s07(cx: &Cx, r: &mut ValidationReport) {
    let set_margin = || {
        fix(
            "set_frame_margin",
            "fab-fix-set-frame-margin",
            params(&[("margin", mm(15.0))]),
            FixAction::SetFrameMargin { mm: 15.0 },
        )
    };
    let requested = cx.stencil.frame_margin_mm;
    if requested.is_nan() || requested < 10.0 {
        let mut i = issue(CheckCode::S07, Severity::Error, "fab-s07-margin-setting", Params::new());
        i.measured = Some(Measure::mm(if requested.is_finite() { requested } else { 0.0 }));
        i.limit = Some(Measure::mm(10.0));
        i.fixes.push(set_margin());
        r.issues.push(i);
    }
    match cx.scene.frame {
        None => {
            let mut i = issue(CheckCode::S07, Severity::Error, "fab-s07-no-frame", Params::new());
            i.fixes.push(set_margin());
            r.issues.push(i);
        }
        Some(f) => {
            let b = cx.scene.bounds;
            let margin = (b.x0 - f.x0).min(b.y0 - f.y0).min(f.x1 - b.x1).min(f.y1 - b.y1);
            if margin.is_nan() || margin < 10.0 - 1e-6 {
                let mut i = issue(CheckCode::S07, Severity::Error, "fab-s07-margin", Params::new());
                i.measured = Some(Measure::mm(if margin.is_finite() { margin } else { 0.0 }));
                i.limit = Some(Measure::mm(10.0));
                i.fixes.push(set_margin());
                r.issues.push(i);
            }
        }
    }
}

fn larger_bed_profile(cx: &Cx, w: f64, h: f64) -> Option<&'static Profile> {
    shipped_profiles().iter().find(|p| {
        p.id != cx.profile.id
            && p.serves(cx.purpose)
            && p.is_laser() == cx.profile.is_laser()
            && p.bed.as_ref().is_some_and(|b| !matches!(bed_fit(w, h, b), BedFit::Exceeds { .. }))
    })
}

/// C05 Bed / mat / job fit including kerf.
fn c05(cx: &Cx, r: &mut ValidationReport) {
    let Some(bed) = cx.bed() else {
        r.summary.bed_fit = true;
        return;
    };
    let grow = if cx.kerf_mode == KerfMode::Baked { cx.kerf_mm } else { 0.0 };
    let [w0, h0] = cx.size();
    let (w, h) = (w0 + grow, h0 + grow);
    let fit = bed_fit(w, h, &bed);
    r.summary.bed_fit = fit == BedFit::Fits;
    if fit == BedFit::Fits {
        return;
    }
    let cnc = cx.purpose == Purpose::Cnc;
    let mut i = issue(
        CheckCode::C05,
        if cnc { Severity::Warning } else { Severity::Error },
        if cnc { "fab-c05-job-size" } else { "fab-c05-bed-fit" },
        params(&[
            ("w", mm(w)),
            ("h", mm(h)),
            ("bed", Param::Text(bed.id.to_string())),
            ("bed_w", mm(bed.w_mm)),
            ("bed_h", mm(bed.h_mm)),
        ]),
    );
    let (m, l) = if w / bed.w_mm.max(1e-9) >= h / bed.h_mm.max(1e-9) { (w, bed.w_mm) } else { (h, bed.h_mm) };
    i.measured = Some(Measure::mm(m));
    i.limit = Some(Measure::mm(l));
    if fit == BedFit::FitsRotated {
        let orientation = if h > w { Orientation::Landscape } else { Orientation::Portrait };
        i.fixes.push(fix(
            "rotate_to_fit",
            "fab-fix-rotate-to-fit",
            Params::new(),
            FixAction::RotateToFit { orientation },
        ));
    } else {
        if let Some(p) = larger_bed_profile(cx, w, h) {
            i.fixes.push(fix(
                "switch_profile",
                "fab-fix-switch-profile",
                params(&[("profile", Param::Text(p.id.to_string()))]),
                FixAction::SwitchProfile { profile: p.id.clone() },
            ));
        }
        i.fixes.push(fix("split_pages", "fab-fix-split-pages", Params::new(), FixAction::SplitPages));
    }
    r.issues.push(i);
}

/// C06 open paths on the Cut layer (closure layers: cut, fill, kerf, V-carve pockets).
fn c06(cx: &Cx, r: &mut ValidationReport) {
    let open: Vec<usize> = cx
        .prep
        .paths
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p.op == Layer::Cut && !p.closed && !(cx.purpose == Purpose::Plotter && cx.plotter.mode == PlotterMode::Draw)
        })
        .map(|(i, _)| i)
        .collect();
    r.summary.open_paths = u32_of(open.len());
    if let Some(&first) = open.first() {
        let mut i = issue(CheckCode::C06, Severity::Error, "fab-c06-open", params(&[("count", count(open.len()))]));
        i.location = Location::Path { layer: Cow::Borrowed("cut"), index: u32_of(first) };
        i.measured = Some(Measure::count(u32_of(open.len()), "paths"));
        i.limit = Some(Measure::count(0, "paths"));
        i.fixes.push(fix(
            "auto_close",
            "fab-fix-auto-close",
            params(&[("tol", mm(0.05))]),
            FixAction::AutoClose { tol_mm: 0.05 },
        ));
        r.issues.push(i);
    }
}

/// C07 duplicate segments (Ponoko "double lines"; Vectric's validator).
fn c07(cx: &Cx, r: &mut ValidationReport) {
    r.summary.duplicate_segments = u32_of(cx.prep.duplicates.len());
    for d in cx.prep.duplicates.iter().take(50) {
        let mut i = issue(CheckCode::C07, Severity::Error, "fab-c07-duplicate", Params::new());
        i.location = Location::Point { at: at(d.at) };
        i.fixes.push(fix(
            "remove_duplicate",
            "fab-fix-remove-duplicate",
            Params::new(),
            FixAction::RemoveDuplicate { path: d.path },
        ));
        r.issues.push(i);
    }
}

/// C08 forbidden constructs: here, stroked lines standing in for outlines.
fn c08(cx: &Cx, r: &mut ValidationReport) {
    if cx.prep.stroke_only_cut && cx.profile.forbidden.contains(Construct::StrokeAsGeometry) {
        let mut i = issue(
            CheckCode::C08,
            Severity::Error,
            "fab-c08-stroke-as-geometry",
            params(&[("construct", Param::Text("stroke_as_geometry".into()))]),
        );
        i.location = Location::Layer { layer: Cow::Borrowed("cut") };
        i.fixes.push(fix(
            "remove_construct",
            "fab-fix-remove-construct",
            Params::new(),
            FixAction::RemoveConstruct { construct: Cow::Borrowed("stroke_as_geometry") },
        ));
        r.issues.push(i);
    }
}

/// Paths and nodes on output layers (budget counting).
fn budget_counts(cx: &Cx) -> (u32, u32) {
    let tol = cx.profile.budget.simplify_start_mm.max(0.001);
    let mut paths = 0usize;
    let mut nodes = 0usize;
    for p in &cx.prep.paths {
        if cx.profile.layer(p.op).is_some_and(|l| !l.output) {
            continue;
        }
        paths += p.path.elements().iter().filter(|e| matches!(e, knotwork_geom::kurbo::PathEl::MoveTo(_))).count();
        nodes += flatten(&p.path, tol).len();
    }
    (u32_of(paths), u32_of(nodes))
}

/// C09 path / node budget (Cricut 5,000 paths; bureaus 3,000 nodes).
fn c09(cx: &Cx, r: &mut ValidationReport) {
    let (paths, nodes) = (r.summary.paths, r.summary.nodes);
    let tol = cx.stencil.simplify_mm.unwrap_or(cx.profile.budget.simplify_start_mm);
    let simplify = || {
        fix("simplify_paths", "fab-fix-simplify", params(&[("tol", mm(tol))]), FixAction::SimplifyPaths { tol_mm: tol })
    };
    for (n, max, id, unit) in [
        (paths, cx.profile.budget.max_paths, "fab-c09-paths", "paths"),
        (nodes, cx.profile.budget.max_nodes, "fab-c09-nodes", "nodes"),
    ] {
        if let Some(max) = max
            && n > max
        {
            let mut i = issue(
                CheckCode::C09,
                Severity::Error,
                id,
                params(&[("count", Param::Int(i64::from(n))), ("max", Param::Int(i64::from(max)))]),
            );
            i.measured = Some(Measure::count(n, unit));
            i.limit = Some(Measure::count(max, unit));
            // Only paths can't be reduced by simplifying; still the first step for nodes.
            if unit == "nodes" {
                i.fixes.push(simplify());
            } else {
                i.fixes.push(fix("split_pages", "fab-fix-split-pages", Params::new(), FixAction::SplitPages));
                i.fixes.push(simplify());
            }
            r.issues.push(i);
        }
    }
}

/// C10 Units declared and sane.
fn c10(cx: &Cx, r: &mut ValidationReport) {
    // The Profile's declaration is for its primary format; an alternative
    // format is written with that format's own mm declaration.
    let fmt = || params(&[("format", Param::Text(cx.format.ext().to_string()))]);
    if !cx.profile.accepts(cx.format) {
        r.issues.push(issue(CheckCode::C10, Severity::Error, "fab-c10-format-not-accepted", fmt()));
    } else if cx.format == cx.profile.format && !cx.profile.units.suits(cx.format) {
        r.issues.push(issue(CheckCode::C10, Severity::Error, "fab-c10-unit-decl", fmt()));
    }
    let b = cx.scene.bounds;
    if !finite_rect(b) || b.width() <= 0.0 || b.height() <= 0.0 {
        r.issues.push(issue(CheckCode::C10, Severity::Error, "fab-c10-empty", Params::new()));
        return;
    }
    let longest = b.width().max(b.height());
    if longest > 3000.0 || longest < 2.0 {
        let mut i =
            issue(CheckCode::C10, Severity::Warning, "fab-c10-implausible-size", params(&[("size", mm(longest))]));
        i.measured = Some(Measure::mm(longest));
        r.issues.push(i);
    }
}

/// C11 Layer map matches the Profile.
fn c11(cx: &Cx, r: &mut ValidationReport) {
    let mut used: Vec<Layer> = cx.prep.paths.iter().map(|p| p.op).collect();
    used.sort();
    used.dedup();
    for op in used {
        if cx.profile.layer(op).is_none()
            && !(op == Layer::Registration && cx.profile.registration_output == crate::profile::RegOutput::Omit)
        {
            let mut i = issue(
                CheckCode::C11,
                Severity::Error,
                "fab-c11-layer-missing",
                params(&[("layer", Param::Text(layer_name(op).into()))]),
            );
            i.location = Location::Layer { layer: Cow::Borrowed(layer_name(op)) };
            r.issues.push(i);
        }
    }
    // Registration routed to the Cut layer shares its colour on purpose.
    let reg_is_cut = cx.profile.registration_output == crate::profile::RegOutput::Cut;
    let outs: Vec<_> =
        cx.profile.layers.iter().filter(|l| l.output && !(reg_is_cut && l.layer == Layer::Registration)).collect();
    for (k, a) in outs.iter().enumerate() {
        if outs[..k].iter().any(|b| b.stroke == a.stroke && b.fill == a.fill) {
            let mut i = issue(
                CheckCode::C11,
                Severity::Error,
                "fab-c11-colour-clash",
                params(&[("layer", Param::Text(layer_name(a.layer).into()))]),
            );
            i.location = Location::Layer { layer: Cow::Borrowed(layer_name(a.layer)) };
            r.issues.push(i);
        }
    }
}

/// C12 Pencil-offset sanity.
fn c12(cx: &Cx, r: &mut ValidationReport) {
    let d = cx.pencil_mm;
    let smallest = cx.scene.gap_mm.min(cx.scene.width_mm);
    let set = |v: f64| {
        fix(
            "set_pencil_offset",
            "fab-fix-set-pencil-offset",
            params(&[("offset", mm(v))]),
            FixAction::SetPencilOffset { mm: round3(v) },
        )
    };
    if !d.is_finite() || d < 0.0 {
        let mut i = issue(CheckCode::C12, Severity::Error, "fab-c12-negative", Params::new());
        i.fixes.push(set(0.0));
        r.issues.push(i);
        return;
    }
    if d > 0.0 && smallest.is_finite() && d >= 0.5 * smallest {
        let mut i = issue(
            CheckCode::C12,
            Severity::Error,
            "fab-c12-offset-too-large",
            params(&[("offset", mm(d)), ("gap", mm(smallest))]),
        );
        i.measured = Some(Measure::mm(d));
        i.limit = Some(Measure::mm(0.5 * smallest));
        i.fixes.push(set(0.45 * smallest));
        r.issues.push(i);
    }
    if d > 0.0 && cx.stencil.tool == TracingTool::Paint {
        let mut i = issue(CheckCode::C12, Severity::Warning, "fab-c12-offset-with-paint", params(&[("offset", mm(d))]));
        i.fixes.push(set(0.0));
        r.issues.push(i);
    }
}

/// S09 Scale-to-legal computed.
fn s09(cx: &Cx, r: &mut ValidationReport) {
    if cx.s_legal > 1.0 + 1e-9 {
        let f = cx.scale_fix(cx.s_legal);
        let s = match &f.action {
            FixAction::ScaleToLegal { s, .. } => *s,
            _ => cx.s_legal,
        };
        r.summary.scale_to_legal = Some(s);
        let mut i = issue(CheckCode::S09, Severity::Note, "fab-s09-scale-to-legal", params(&[("s", Param::Number(s))]));
        i.fixes.push(f);
        r.issues.push(i);
    }
}

/// N01 V-bit depth vs stock.
fn n01(cx: &Cx, r: &mut ValidationReport) {
    let bit = cx.cnc.bit_deg;
    if bit.is_nan() || bit <= 0.0 || bit >= 180.0 || cx.scene.width_mm.is_nan() || cx.scene.width_mm <= 0.0 {
        return;
    }
    let depth = vbit_depth(cx.scene.width_mm, bit);
    let mut note = issue(
        CheckCode::N01,
        Severity::Note,
        "fab-n01-depth",
        params(&[("depth", mm(depth)), ("width", mm(cx.scene.width_mm)), ("bit", Param::Number(bit))]),
    );
    note.measured = Some(Measure::mm(depth));
    r.issues.push(note);
    let stock = cx.cnc.stock_mm.or_else(|| cx.material.and_then(Material::thickness));
    if let Some(stock) = stock
        && depth > stock - 1.0
    {
        let mut i = issue(
            CheckCode::N01,
            Severity::Warning,
            "fab-n01-depth-stock",
            params(&[("depth", mm(depth)), ("stock", mm(stock))]),
        );
        i.measured = Some(Measure::mm(depth));
        i.limit = Some(Measure::mm(stock - 1.0));
        let wider = [30.0, 60.0, 90.0, 120.0].into_iter().find(|b| *b > bit + 1e-9);
        if let Some(b) = wider {
            i.fixes.push(fix(
                "reduce_depth",
                "fab-fix-reduce-depth",
                params(&[("bit", Param::Number(b))]),
                FixAction::ReduceDepth { bit_deg: b },
            ));
        }
        r.issues.push(i);
    }
    // Inlay pair: the depths a V-carve inlay toolpath needs.
    if let Some(inlay) = &cx.cnc.inlay {
        let w = cx.scene.width_mm;
        let pocket = inlay.pocket_depth(w, bit);
        let start = inlay.start_depth(w, bit);
        let mut i = issue(
            CheckCode::N01,
            Severity::Note,
            "fab-n01-inlay",
            params(&[
                ("pocket", mm(pocket)),
                ("start", mm(start)),
                ("gap", mm(inlay.glue_gap_mm)),
                ("plug_width", mm(w - 2.0 * inlay.glue_gap_mm)),
            ]),
        );
        i.measured = Some(Measure::mm(pocket));
        r.issues.push(i);
        if let Some(stock) = stock
            && pocket > stock - 1.0
        {
            let mut i = issue(
                CheckCode::N01,
                Severity::Warning,
                "fab-n01-pocket-stock",
                params(&[("depth", mm(pocket)), ("stock", mm(stock))]),
            );
            i.measured = Some(Measure::mm(pocket));
            i.limit = Some(Measure::mm(stock - 1.0));
            r.issues.push(i);
        }
    }
}

/// S12 export notes and Validity notes.
fn s12(cx: &Cx, r: &mut ValidationReport, validity_note: bool) {
    let mut notes: Vec<(Cow<'static, str>, Params)> = Vec::new();
    for n in cx.profile.notes.iter() {
        notes.push((n.clone(), Params::new()));
    }
    if let Some(m) = cx.material {
        if cx.is_laser() && m.is_plastic_film() {
            notes.push((Cow::Borrowed("fab-note-one-sheet"), Params::new()));
        }
        let blade = cx.is_blade() || (cx.purpose == Purpose::CutStencil && cx.profile.is_plotter());
        if blade && matches!(m.class, MaterialClass::Film | MaterialClass::Vinyl | MaterialClass::Sheet) {
            notes.push((Cow::Borrowed("fab-note-weed-negatives"), Params::new()));
        }
    }
    if cx.purpose == Purpose::Laser {
        if cx.kerf_mode == KerfMode::Cam && cx.kerf_mm > 0.0 {
            notes.push((Cow::Borrowed("fab-note-kerf-cam"), params(&[("kerf", mm(cx.kerf_mm))])));
        }
        if cx.laser.stencil && cx.profile.registration_output == crate::profile::RegOutput::ToolLayer {
            notes.push((Cow::Borrowed("fab-note-tabs"), Params::new()));
        }
    }
    if cx.format == Format::Dxf && cx.profile.dxf == Some(crate::profile::DxfFlavour::R13Flat) {
        let id = Cow::Borrowed("fab-note-dxf-size");
        if !notes.iter().any(|(n, _)| *n == id) {
            notes.push((id, Params::new()));
        }
    }
    // Zoomorph glyphs geom could not find are drawn as Points.
    for w in &cx.scene.warnings {
        if let knotwork_geom::Warning::MissingGlyph { glyph } = w {
            notes.push((Cow::Borrowed("fab-note-missing-glyph"), params(&[("glyph", Param::Text(glyph.clone()))])));
        }
    }
    for (id, p) in notes {
        if !r.notes.contains(&id) {
            r.notes.push(id.clone());
        }
        let mut i = issue(CheckCode::S12, Severity::Note, "fab-s12-note", p);
        i.params.insert(Cow::Borrowed("note"), Param::Text(id.to_string()));
        r.issues.push(i);
    }
    let validity = &cx.scene.summary.validity;
    if validity_note && !validity.is_empty() && validity != "alternating" {
        r.issues.push(issue(
            CheckCode::S12,
            Severity::Note,
            "fab-s12-validity",
            params(&[("validity", Param::Text(validity.clone()))]),
        ));
    }
}

/// Runs the check registry over the prepared geometry:
/// never `Err`, never panics; the same function [`export`] gates with.
///
/// Print and Transfer sheet run the page checks of [`validate_print`] /
/// [`validate_transfer`] (C05, T01, S12) plus C10; the fabrication Purposes run
/// the registry of [`check_registry`].
pub fn validate(
    scene: &Scene,
    purpose: Purpose,
    profile: &Profile,
    material: Option<&Material>,
    settings: &ExportSettings,
) -> ValidationReport {
    validate_staged(scene, purpose, profile, material, settings).0
}

/// [`validate`] plus the Solid it built (Purpose::Solid), so [`export`]
/// emits the mesh it checked without building it twice.
fn validate_staged(
    scene: &Scene,
    purpose: Purpose,
    profile: &Profile,
    material: Option<&Material>,
    settings: &ExportSettings,
) -> (ValidationReport, Option<Result<crate::solid::Solid, Error>>) {
    if let Some(report) = crate::validate::detail_report(scene, purpose, &profile.id) {
        return (report, None);
    }
    let paged = matches!(purpose, Purpose::Print | Purpose::TransferSheet);
    // Cut stencil: the checks run on the stencil geometry.
    let staged =
        if purpose == Purpose::CutStencil { crate::stencil::staged(scene, profile, material, settings) } else { None };
    let vscene = staged.as_ref().map_or(scene, |s| &s.scene);
    let mut r = match purpose {
        Purpose::Print => validate_print(scene, &settings.style, &settings.print.clone().unwrap_or_default()),
        Purpose::TransferSheet => {
            let spec = transfer_spec(settings, profile);
            match &spec.thermal {
                Some(_) => crate::thermal::thermal_plan(scene, &spec)
                    .map_or_else(|_| validate_transfer(scene, &spec), |(_, p)| p.report),
                None => validate_transfer(scene, &spec),
            }
        }
        _ => {
            let size = match vscene.frame {
                Some(f) if purpose == Purpose::CutStencil && finite_rect(f) => f.size(),
                _ => vscene.bounds.size(),
            };
            let w = if size.width.is_finite() { size.width } else { 0.0 };
            let h = if size.height.is_finite() { size.height } else { 0.0 };
            ValidationReport::new(purpose, "", [w, h])
        }
    };
    r.profile = profile.id.clone();
    r.material = material.map(|m| m.id.clone());
    let mut cx = resolve(vscene, purpose, profile, material, settings);
    // CNC: the job is the extent of every layer,
    // the male of an inlay pair included (a heightmap is the design alone).
    let mut cnc_error = None;
    if purpose == Purpose::Cnc && scene.mode == GeometryMode::True && cx.format != Format::Png {
        match crate::cnc::cnc_layers(scene, &cx.cnc) {
            Ok(l) if finite_rect(l.bounds) && l.bounds.area() > 0.0 => cx.outer = l.bounds,
            Ok(_) => {}
            Err(e) => cnc_error = Some(e),
        }
    }
    if !paged {
        // No bed, mat or job limit means nothing to overflow (C05 decides otherwise).
        r.summary.bed_fit = true;
        r.size_mm = [round3(cx.size()[0]), round3(cx.size()[1])];
        let (paths, nodes) = budget_counts(&cx);
        r.summary.paths = paths;
        r.summary.nodes = nodes;
    }
    let registry = check_registry(purpose, profile, material);
    let has = |c: CheckCode| registry.contains(&c);
    for code in &registry {
        match code {
            CheckCode::C01 => c01(&cx, &mut r),
            CheckCode::C02 => c02_s03(&cx, &mut r, true, false),
            CheckCode::S03 => c02_s03(&cx, &mut r, false, true),
            CheckCode::C03 => c03(&cx, &mut r),
            CheckCode::C04 => c04(&cx, &mut r),
            CheckCode::S05 => s05(&cx, &mut r),
            CheckCode::S06 => s06(&cx, &mut r),
            CheckCode::S07 => s07(&cx, &mut r),
            CheckCode::C05 if !paged => c05(&cx, &mut r),
            CheckCode::C06 => c06(&cx, &mut r),
            CheckCode::C07 => c07(&cx, &mut r),
            CheckCode::C08 => c08(&cx, &mut r),
            CheckCode::C09 => c09(&cx, &mut r),
            CheckCode::C10 => c10(&cx, &mut r),
            CheckCode::C11 => c11(&cx, &mut r),
            CheckCode::C12 => c12(&cx, &mut r),
            CheckCode::S09 => s09(&cx, &mut r),
            CheckCode::N01 => n01(&cx, &mut r),
            CheckCode::S12 => s12(&cx, &mut r, !paged),
            _ => {}
        }
    }
    if !has(CheckCode::C02) && purpose == Purpose::CutStencil {
        // Still report the narrowest Bridge in the summary.
        c02_s03(&cx, &mut r, false, false);
    }
    if !has(CheckCode::C03) && matches!(purpose, Purpose::CutStencil | Purpose::Laser) {
        r.summary.min_feature_mm = cx.features().iter().map(|(_, v)| *v).min_by(f64::total_cmp).map(round3);
    }
    if cx.s_legal > 1.0 + 1e-9 {
        r.summary.scale_to_legal = r.summary.scale_to_legal.or(Some(libm::ceil(cx.s_legal * 1000.0) / 1000.0));
    }
    // K01 tool constraints: any Purpose, when a tool is given.
    if let Some(tool) = &settings.tool {
        r.issues.extend(crate::tools::tool_issues(scene, tool));
    }
    if let Some(st) = &staged {
        crate::stencil::stencil_checks(st, &mut r);
    }
    if let Some(e) = cnc_error {
        let mut i =
            issue(CheckCode::N01, Severity::Error, "fab-n01-layers", params(&[("error", Param::Text(e.to_string()))]));
        i.location = crate::report::Location::Global;
        r.issues.push(i);
    }
    // Solid: C13, C03 clearance/detail and M01 on the mesh.
    let solid = (purpose == Purpose::Solid).then(|| {
        let spec = settings.solid.clone().unwrap_or_default();
        let built = crate::solid::solid(scene, &spec);
        match &built {
            Ok(s) => {
                let bb = s.mesh.bbox;
                r.size_mm = [round3(bb[1][0] - bb[0][0]), round3(bb[1][1] - bb[0][1])];
                r.summary.pieces = s.mesh.manifold.shells;
                r.issues.extend(crate::solid::solid_issues(s, &spec, material));
            }
            Err(e) => {
                let mut i = issue(
                    CheckCode::C13,
                    Severity::Error,
                    "fab-c13-build",
                    params(&[("error", Param::Text(e.to_string()))]),
                );
                i.location = crate::report::Location::Global;
                r.issues.push(i);
            }
        }
        for n in crate::solid::solid_notes(material) {
            if !r.notes.contains(&n) {
                r.notes.push(n);
            }
        }
        built
    });
    r.finish();
    (r, solid)
}

/// The Purposes that need True geometry.
fn needs_true(p: Purpose) -> bool {
    matches!(p, Purpose::CutStencil | Purpose::Laser | Purpose::Plotter | Purpose::Cnc | Purpose::Solid)
}

/// Validates, gates and emits: `Err` only for
/// [`Error::UnsupportedPurpose`], [`Error::UnsupportedFormat`],
/// [`Error::WrongGeometryMode`], [`Error::FeatureDisabled`],
/// [`Error::NotImplemented`], [`Error::Blocked`] (errors and no `force`) and
/// emitter failures. With `force` the Artifact is written and its notes gain
/// `fab-note-forced`; its report always equals [`validate`]'s.
pub fn export(
    scene: &Scene,
    purpose: Purpose,
    profile: &Profile,
    material: Option<&Material>,
    settings: &ExportSettings,
) -> Result<Artifact, Error> {
    crate::require_full_scene(scene)?;
    if !profile.serves(purpose) {
        return Err(Error::UnsupportedPurpose { purpose, profile: profile.id.to_string() });
    }
    let format = settings.format.unwrap_or(profile.format);
    if !profile.accepts(format) {
        return Err(Error::UnsupportedFormat { format, profile: profile.id.to_string() });
    }
    if needs_true(purpose) && scene.mode != GeometryMode::True {
        return Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode });
    }
    if purpose == Purpose::Chart {
        return export_chart(scene, profile, material, settings, format);
    }
    let (report, solid) = validate_staged(scene, purpose, profile, material, settings);
    if report.has_errors() && !settings.force {
        return Err(Error::Blocked(alloc::boxed::Box::new(report)));
    }
    let mut art = match purpose {
        // The mesh validation built, as 3MF, STL or OBJ.
        Purpose::Solid => match solid {
            Some(Ok(s)) => emit_mesh(&s.mesh, settings, format, &report)?,
            Some(Err(e)) => return Err(e),
            None => return Err(Error::Internal("the Solid was not built")),
        },
        // Laser and Plotter emit from `laser_layers` / `plotter_layers`.
        Purpose::Laser | Purpose::Plotter => {
            crate::laser::emit(scene, purpose, profile, material, settings, format, &report)?
        }
        // Cut stencil emits the stencil geometry it was validated on.
        Purpose::CutStencil => crate::stencil::emit_stencil(scene, profile, material, settings, format, &report)?,
        // CNC layers (SVG, DXF) and the heightmap PNG.
        Purpose::Cnc => crate::cnc::emit(scene, profile, settings, format, &report)?,
        _ => emit(scene, purpose, profile, settings, format, &report)?,
    };
    art.report = report;
    let mut notes = art.report.notes.clone();
    for n in core::mem::take(&mut art.notes) {
        if !notes.contains(&n) {
            notes.push(n);
        }
    }
    if art.report.has_errors() && !notes.iter().any(|n| n == "fab-note-forced") {
        notes.push(Cow::Borrowed("fab-note-forced"));
    }
    art.notes = notes;
    Ok(art)
}

fn emit(
    scene: &Scene,
    purpose: Purpose,
    profile: &Profile,
    settings: &ExportSettings,
    format: Format,
    report: &ValidationReport,
) -> Result<Artifact, Error> {
    match (purpose, format) {
        (Purpose::Print | Purpose::TransferSheet, Format::Pdf) => emit_pdf(scene, purpose, profile, settings),
        (Purpose::TransferSheet, Format::Png) => emit_thermal_png(scene, profile, settings),
        (Purpose::CutStencil | Purpose::Laser | Purpose::Plotter | Purpose::Cnc, Format::Dxf) => {
            emit_dxf(scene, purpose, profile, settings, report)
        }
        (Purpose::CutStencil | Purpose::Laser | Purpose::Plotter | Purpose::Cnc, Format::Svg) => {
            Err(Error::NotImplemented("fabrication SVG"))
        }
        _ => Err(Error::NotImplemented("this Purpose and format")),
    }
}

#[cfg(feature = "pdf")]
fn emit_pdf(scene: &Scene, purpose: Purpose, profile: &Profile, settings: &ExportSettings) -> Result<Artifact, Error> {
    // The gate already ran; the PDF emitter must not block again.
    if purpose == Purpose::TransferSheet {
        let mut spec = transfer_spec(settings, profile);
        spec.print.force = true;
        if spec.thermal.is_some() {
            let title = spec
                .print
                .title
                .clone()
                .unwrap_or_else(|| settings.labels.title.replace("{source}", &scene.summary.source_label));
            return crate::thermal::thermal_pdf(scene, &spec, &title);
        }
        crate::transfer_pdf(scene, &settings.style, &spec, &settings.labels)
    } else {
        let spec = crate::PrintSpec { force: true, ..settings.print.clone().unwrap_or_default() };
        crate::print_pdf(scene, &settings.style, &spec, &settings.labels)
    }
}

#[cfg(not(feature = "pdf"))]
fn emit_pdf(_: &Scene, _: Purpose, _: &Profile, _: &ExportSettings) -> Result<Artifact, Error> {
    Err(Error::FeatureDisabled("pdf"))
}

#[cfg(feature = "dxf")]
fn emit_dxf(
    scene: &Scene,
    purpose: Purpose,
    profile: &Profile,
    settings: &ExportSettings,
    report: &ValidationReport,
) -> Result<Artifact, Error> {
    let layered = resolve(scene, purpose, profile, None, settings).prep.layered();
    let tol = settings.arc_tolerance_mm.unwrap_or(0.02);
    let bytes = crate::dxf::profile_dxf(&layered, profile, tol)?;
    Ok(Artifact {
        format: Format::Dxf,
        mime: Format::Dxf.mime(),
        ext: Format::Dxf.ext(),
        bytes,
        report: report.clone(),
        pages: None,
        notes: Vec::new(),
    })
}

#[cfg(not(feature = "dxf"))]
fn emit_dxf(_: &Scene, _: Purpose, _: &Profile, _: &ExportSettings, _: &ValidationReport) -> Result<Artifact, Error> {
    Err(Error::FeatureDisabled("dxf"))
}

/// The prepared operation layers of a Scene (Cut contours with the pieces of
/// each Strand joined, Score, Engrave, Registration) — what the DXF emitter
/// writes. Interim until `laser_layers` adds kerf baking and Region
/// parity; the Frame is included for Cut stencils and Laser stencils.
/// Returns [`Error::NeedsFullScene`] for editor-only Screen detail, before
/// conversion to operation paths loses the Scene's representation metadata.
pub fn layered(scene: &Scene, purpose: Purpose, settings: &ExportSettings) -> Result<crate::prepare::Layered, Error> {
    crate::require_full_scene(scene)?;
    let profile = crate::profile::default_profile(purpose);
    Ok(resolve(scene, purpose, profile, None, settings).prep.layered())
}

/// The Chart arm of [`export`]: the report is
/// [`validate`]'s plus C14 over `settings.chart`, gated like every Purpose;
/// PDF through [`crate::chart_pdf`], SVG through [`crate::chart_svg`].
fn export_chart(
    scene: &Scene,
    profile: &Profile,
    material: Option<&Material>,
    settings: &ExportSettings,
    format: Format,
) -> Result<Artifact, Error> {
    let model = settings
        .chart
        .as_ref()
        .ok_or(Error::MissingSetting("ExportSettings::chart (build it with knotwork_fab::chart)"))?;
    let mut report = validate(scene, Purpose::Chart, profile, material, settings);
    report.size_mm = [round3(model.finished_mm[0]), round3(model.finished_mm[1])];
    report.issues.extend(crate::chart::chart_issues(model));
    for n in &model.notes {
        if !report.notes.contains(n) {
            report.notes.push(n.clone());
        }
    }
    report.summary.pages = model.pages.len() as u32 + 1;
    report.finish();
    if report.has_errors() && !settings.force {
        return Err(Error::Blocked(alloc::boxed::Box::new(report)));
    }
    let bytes_svg = || crate::chart::chart_svg(model).into_bytes();
    let mut art = match format {
        Format::Pdf => chart_pdf_or_disabled(model, material)?,
        Format::Svg => Artifact {
            format,
            mime: format.mime(),
            ext: format.ext(),
            bytes: bytes_svg(),
            report: report.clone(),
            pages: None,
            notes: Vec::new(),
        },
        _ => return Err(Error::NotImplemented("chart output other than PDF and SVG (rasterise chart_svg for PNG)")),
    };
    if report.has_errors() {
        report.notes.push(Cow::Borrowed("fab-note-forced"));
    }
    art.notes = report.notes.clone();
    art.report = report;
    Ok(art)
}

#[cfg(feature = "pdf")]
fn chart_pdf_or_disabled(model: &crate::chart::ChartModel, material: Option<&Material>) -> Result<Artifact, Error> {
    crate::chart_pdf(model, material)
}

#[cfg(not(feature = "pdf"))]
fn chart_pdf_or_disabled(_: &crate::chart::ChartModel, _: Option<&Material>) -> Result<Artifact, Error> {
    Err(Error::FeatureDisabled("pdf"))
}

/// Writes a Solid's mesh: 3MF with the metadata and the
/// embedded Document, binary STL, or OBJ.
#[cfg(feature = "mesh")]
fn emit_mesh(
    mesh: &crate::mesh::Mesh,
    settings: &ExportSettings,
    format: Format,
    report: &ValidationReport,
) -> Result<Artifact, Error> {
    let meta = settings.mesh_meta.clone().unwrap_or_default();
    let (bytes, embedded) = match format {
        Format::ThreeMf => (crate::threemf::mesh_3mf(mesh, &meta, settings.embedding.as_ref())?, true),
        Format::Stl => (crate::mesh::mesh_stl(mesh), false),
        Format::Obj => (crate::mesh::mesh_obj(mesh, &meta.title), false),
        _ => return Err(Error::NotImplemented("Solid output other than 3MF, STL and OBJ")),
    };
    let mut notes = Vec::new();
    if embedded && settings.embedding.is_some() {
        notes.push(Cow::Borrowed("fab-note-document-embedded"));
    }
    Ok(Artifact { format, mime: format.mime(), ext: format.ext(), bytes, report: report.clone(), pages: None, notes })
}

#[cfg(not(feature = "mesh"))]
fn emit_mesh(_: &crate::mesh::Mesh, _: &ExportSettings, _: Format, _: &ValidationReport) -> Result<Artifact, Error> {
    Err(Error::FeatureDisabled("mesh"))
}

/// The Transfer-sheet settings of an export: `settings.transfer`, with the
/// thermal defaults when the Profile is [`crate::THERMAL_PROFILE`].
pub(crate) fn transfer_spec(settings: &ExportSettings, profile: &Profile) -> crate::TransferSheetSpec {
    let mut spec = settings.transfer.clone().unwrap_or_default();
    if spec.thermal.is_none() && profile.id == crate::THERMAL_PROFILE {
        spec.thermal = Some(crate::ThermalSpec::default());
        spec.stop_cut_ticks = false;
    }
    spec
}

/// A Transfer-sheet PNG is the thermal raster: the first piece's
/// 1-bit PNG; `pages` counts the pieces (`thermal_png` returns them all).
#[cfg(feature = "raster")]
fn emit_thermal_png(scene: &Scene, profile: &Profile, settings: &ExportSettings) -> Result<Artifact, Error> {
    let mut spec = transfer_spec(settings, profile);
    spec.thermal.get_or_insert_with(Default::default);
    spec.print.force = true;
    let (pngs, plan) = crate::thermal::thermal_png(scene, &spec)?;
    let pages = pngs.len() as u32;
    let bytes = pngs.into_iter().next().ok_or(Error::Internal("no thermal piece"))?;
    Ok(Artifact {
        format: Format::Png,
        mime: Format::Png.mime(),
        ext: Format::Png.ext(),
        bytes,
        report: plan.report.clone(),
        pages: Some(pages),
        notes: plan.report.notes,
    })
}

#[cfg(not(feature = "raster"))]
fn emit_thermal_png(_: &Scene, _: &Profile, _: &ExportSettings) -> Result<Artifact, Error> {
    Err(Error::FeatureDisabled("raster"))
}
