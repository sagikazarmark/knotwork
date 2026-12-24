//! Laser export: operation layers
//! from a True Scene, kerf baking, cut order, bed fit, and the fabrication
//! SVG through render's fabrication mode with the Profile's layer map.
//!
//! **Layers.** *Cut*: the closed ribbon outlines — the Scene's `RibbonBody`
//! pieces joined per Strand piece along their straight joins (prepare's 1 µm
//! topology, so a shared edge is cut once and never double-burnt), plus the
//! Frame and windows of a through-cut stencil. *Score*: the Centrelines —
//! broken at every under-crossing exactly where the under Ribbon ends
//! (`(w/2 + g + o)/|sin φ|`) when `score_under_gaps`, else whole —
//! or the `RibbonEdge` lines chained per side ([`ScoreLines::Edges`], the
//! swivel-knife guide); *Engrave*: closed fill polygons — Regions (the
//! background between Ribbons, by chequerboard parity) and/or the ribbon
//! bodies, one compound path per layer; *Registration*: the Scene's marks,
//! routed by the Profile (`Cut`, tool layer, or omitted).
//!
//! **Kerf convention**. A beam of width `k` removes
//! `k/2` on each side of the drawn line, so an uncompensated 40 mm square
//! *part* comes out 39.8 mm and a 40 mm *hole* 40.2 mm at `k = 0.2`.
//! `KerfMode::Baked` pre-compensates: every cut contour that bounds kept
//! material from the outside (even nesting depth) grows by `k/2` and every
//! hole (odd depth) shrinks by `k/2` — the drawn square becomes 40.2 mm, the
//! drawn hole 39.8 mm, and both cut to 40.0. `KerfMode::Cam` leaves the
//! geometry at 40.0 and the report's note `fab-note-kerf-cam` tells the user
//! to set the kerf in the CAM (LightBurn's Kerf Offset). Only the Cut layer
//! is baked.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{BezPath, ParamCurve, PathEl, PathSeg, Point, Rect, Shape};
use knotwork_geom::{
    GeometryMode, IntOverlay, Layer, OffsetKind, Polygon, Polys, Provenance, Purpose, Role, Scene, SceneItem, Style,
    Tolerances, apply_offset, contour_contains, flatten, nesting_depths, scene_with_items,
};
use knotwork_render::{FillRule, Flavour, SvgBackground, SvgOptions, View};

use crate::Error;
use crate::engine::{BedFit, bed_fit, scan_forbidden};
use crate::material::Material;
use crate::plotter::{cut_centreline, push_seg};
use crate::prepare::{Layered, OpRules, prepare};
use crate::profile::{Bed, Construct, CutOrder, KerfMode, Profile, RegOutput};
use crate::settings::LaserSpec;

/// What the Score layer carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScoreLines {
    /// Centrelines (broken at under-crossings when `score_under_gaps`).
    #[default]
    Centrelines,
    /// The ribbon edges (`RibbonEdge`), chained per side: what a swivel
    /// knife or V-tool follows.
    Edges,
    /// Nothing is scored.
    None,
}

/// Which Regions are engraved, by chequerboard parity (CONTEXT: Regions
/// two-colour like a chequerboard; `RegionInfo::parity`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RegionParity {
    /// Parity `true` (vertex Regions).
    A,
    /// Parity `false`.
    B,
    /// Every enclosed Region.
    #[default]
    Both,
}

impl RegionParity {
    fn admits(self, parity: Option<bool>) -> bool {
        match self {
            RegionParity::Both => true,
            RegionParity::A => parity == Some(true),
            RegionParity::B => parity == Some(false),
        }
    }
}

/// Which operation layers an export writes (`--layers cut,score,engrave,registration`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerSelection {
    /// Cut.
    pub cut: bool,
    /// Score (pen in plotter Draw mode).
    pub score: bool,
    /// Engrave.
    pub engrave: bool,
    /// Registration.
    pub registration: bool,
}

impl Default for LayerSelection {
    fn default() -> Self {
        LayerSelection::ALL
    }
}

impl LayerSelection {
    /// Every layer.
    pub const ALL: LayerSelection = LayerSelection { cut: true, score: true, engrave: true, registration: true };
    /// No layer.
    pub const NONE: LayerSelection = LayerSelection { cut: false, score: false, engrave: false, registration: false };

    /// True when the operation is selected.
    pub fn contains(self, op: Layer) -> bool {
        match op {
            Layer::Cut | Layer::Frame => self.cut,
            Layer::Score => self.score,
            Layer::Engrave => self.engrave,
            Layer::Registration => self.registration,
            _ => false,
        }
    }

    /// Parses a comma list of `cut`, `score`, `engrave`, `registration`
    /// (`draw`/`pen` = score, `reg` = registration); `None` on an unknown name
    /// or an empty list.
    pub fn parse(s: &str) -> Option<LayerSelection> {
        let mut out = LayerSelection::NONE;
        for name in s.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            match name {
                "cut" => out.cut = true,
                "score" | "draw" | "pen" => out.score = true,
                "engrave" => out.engrave = true,
                "registration" | "reg" => out.registration = true,
                _ => return None,
            }
        }
        (out != LayerSelection::NONE).then_some(out)
    }
}

/// The kerf handling and width an export uses: `spec.kerf` else the Profile's
/// default; `spec.kerf_mm` else the Material's kerf else 0 (0 for
/// `KerfMode::None`).
pub fn kerf_for(spec: &LaserSpec, profile: &Profile, material: Option<&Material>) -> (KerfMode, f64) {
    let mode = spec.kerf.unwrap_or(profile.kerf_default);
    let mm = match mode {
        KerfMode::None => 0.0,
        _ => spec.kerf_mm.or_else(|| material.and_then(|m| m.kerf_mm.as_ref()).map(|g| g.value)).unwrap_or(0.0),
    };
    (mode, if mm.is_finite() { mm.max(0.0) } else { 0.0 })
}

// ───────────────────────────── geometry helpers ─────────────────────────────

/// µm key of a point.
fn key(p: Point) -> (i64, i64) {
    (libm::round(p.x * 1000.0) as i64, libm::round(p.y * 1000.0) as i64)
}

/// The sub-paths of a path as separate paths.
pub(crate) fn split_sub_paths(p: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    for el in p.elements() {
        if matches!(el, PathEl::MoveTo(_)) || out.is_empty() {
            out.push(BezPath::new());
        }
        if let Some(cur) = out.last_mut() {
            cur.push(*el);
        }
    }
    out.retain(|p| p.elements().len() > 1);
    out
}

pub(crate) fn is_closed(p: &BezPath) -> bool {
    matches!(p.elements().last(), Some(PathEl::ClosePath))
}

/// A closed sub-path flattened to a contour (closing point dropped).
pub(crate) fn contour(p: &BezPath, tol: f64) -> Vec<Point> {
    let mut c = flatten(p, tol);
    while c.len() > 1 && key(c[0]) == key(c[c.len() - 1]) {
        c.pop();
    }
    c
}

fn signed_area(c: &[Point]) -> f64 {
    let n = c.len();
    if n < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    for i in 0..n {
        let (p, q) = (c[i], c[(i + 1) % n]);
        a += p.x * q.y - q.x * p.y;
    }
    0.5 * a
}

/// A point strictly inside contour `c` near its first vertex (for nesting
/// tests that must not sit on a shared boundary).
fn probe(c: &[Point]) -> Point {
    let Some(&p0) = c.first() else { return Point::ZERO };
    // The midpoint of the first edge nudged towards the interior.
    let p1 = c.get(1).copied().unwrap_or(p0);
    let m = p0.midpoint(p1);
    let d = p1 - p0;
    let len = d.hypot();
    if len < 1e-12 {
        return p0;
    }
    let n = knotwork_geom::kurbo::Vec2::new(-d.y, d.x) / len * 1e-3;
    if contour_contains(c, m + n) { m + n } else { m - n }
}

/// Containment depth of every contour among the others.
fn depths(contours: &[Vec<Point>]) -> Vec<usize> {
    let probes: Vec<Point> = contours.iter().map(|c| probe(c)).collect();
    let slices: Vec<&[Point]> = contours.iter().map(Vec::as_slice).collect();
    nesting_depths(&slices, &probes)
}

/// Closed contours as kept material: even nesting depth = outer boundary,
/// odd = hole (the laser's view of what falls out), normalised on geom's
/// 1 µm grid.
fn nest(contours: &[Vec<Point>]) -> Polys {
    let d = depths(contours);
    let oriented: Vec<Vec<Point>> = contours
        .iter()
        .zip(&d)
        .map(|(c, depth)| {
            let positive = signed_area(c) > 0.0;
            if positive == (depth % 2 == 0) { c.clone() } else { c.iter().rev().copied().collect() }
        })
        .collect();
    Polys::from_contours(&oriented, &Tolerances::default())
}

fn polygon_paths(g: &Polygon, out: &mut Vec<BezPath>) {
    for c in g.contours() {
        if c.len() < 3 {
            continue;
        }
        let mut p = BezPath::new();
        p.move_to(c[0]);
        for q in &c[1..] {
            p.line_to(*q);
        }
        p.close_path();
        out.push(p);
    }
}

/// Bakes the kerf into the Cut layer:
/// `apply_offset(cut, kerf/2, KerfOuter)` — outer contours (even nesting
/// depth) grow by `kerf/2`, holes (odd depth) shrink by `kerf/2`, so parts and
/// holes cut to their drawn size. Score, Engrave and Registration are left as
/// they are; open cut paths (a C06 error) pass through unchanged. Curves come
/// back as polylines on geom's 1 µm grid (flattened within 0.02 mm).
///
/// Errors: [`Error::KerfTooLarge`] when a hole (or a neck of one) is narrower
/// than the kerf and would vanish, or two parts are closer than the kerf and
/// would merge; [`Error::InvalidGeometry`] for a negative or non-finite kerf.
pub fn bake_kerf(layered: &Layered, kerf_mm: f64) -> Result<Layered, Error> {
    if !kerf_mm.is_finite() || kerf_mm < 0.0 {
        return Err(Error::InvalidGeometry("kerf must be a finite, non-negative length"));
    }
    if kerf_mm == 0.0 || layered.cut.is_empty() {
        return Ok(layered.clone());
    }
    let tol = Tolerances::default().flatten_mm;
    let mut closed: Vec<Vec<Point>> = Vec::new();
    let mut open: Vec<BezPath> = Vec::new();
    for p in &layered.cut {
        for sp in split_sub_paths(p) {
            if is_closed(&sp) {
                let c = contour(&sp, tol);
                if c.len() >= 3 {
                    closed.push(c);
                }
            } else {
                open.push(sp);
            }
        }
    }
    let polys = nest(&closed);
    let grown = apply_offset(&polys, kerf_mm / 2.0, OffsetKind::KerfOuter).map_err(|e| match e {
        knotwork_geom::Error::OffsetTooLarge { max_mm, .. } => Error::KerfTooLarge { kerf_mm, max_mm: 2.0 * max_mm },
        _ => Error::InvalidGeometry("kerf offset failed"),
    })?;
    // Parts closer than the kerf merge: the material between them would burn
    // away and neither part could be cut to size (geom guards holes only).
    if grown.len() < polys.len() {
        let (mut lo, mut hi) = (0.0, kerf_mm / 2.0);
        while hi - lo > 1e-3 {
            let mid = 0.5 * (lo + hi);
            if polys.buffer(mid).len() < polys.len() {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        return Err(Error::KerfTooLarge { kerf_mm, max_mm: 2.0 * lo });
    }
    let mut cut = Vec::new();
    for g in &grown.polygons {
        polygon_paths(g, &mut cut);
    }
    cut.extend(open);
    Ok(Layered { cut, ..layered.clone() }.with_bounds())
}

/// Orders cut contours: `InnerFirst` — nesting
/// depth descending, then area ascending (holes and small inner pieces before
/// the material around them is freed; an enclosing Frame last); `SmallFirst`
/// — area ascending; `AsIs` — unchanged. Open paths keep their relative order
/// after the closed ones. Stable and deterministic.
pub fn order_cut(paths: Vec<BezPath>, order: CutOrder) -> Vec<BezPath> {
    if order == CutOrder::AsIs || paths.len() < 2 {
        return paths;
    }
    let tol = 0.05;
    let contours: Vec<Vec<Point>> =
        paths.iter().map(|p| if is_closed(p) { contour(p, tol) } else { Vec::new() }).collect();
    let d = depths(&contours);
    let area: Vec<f64> = contours.iter().map(|c| signed_area(c).abs()).collect();
    let mut idx: Vec<usize> = (0..paths.len()).collect();
    idx.sort_by(|&a, &b| {
        let open = |i: usize| contours[i].len() < 3;
        open(a).cmp(&open(b)).then_with(|| match order {
            CutOrder::InnerFirst => d[b].cmp(&d[a]).then(area[a].total_cmp(&area[b])),
            _ => area[a].total_cmp(&area[b]),
        })
    });
    let mut slots: Vec<Option<BezPath>> = paths.into_iter().map(Some).collect();
    idx.into_iter().filter_map(|i| slots[i].take()).collect()
}

/// Chains open paths whose ends coincide (1 µm) into longer paths, closing
/// those that return to their start. Deterministic: input order decides.
fn chain_open(paths: &[&BezPath]) -> Vec<BezPath> {
    let segs: Vec<Vec<PathSeg>> =
        paths.iter().map(|p| p.segments().collect()).filter(|s: &Vec<_>| !s.is_empty()).collect();
    let mut ends: alloc::collections::BTreeMap<(i64, i64), Vec<(usize, bool)>> = alloc::collections::BTreeMap::new();
    for (i, s) in segs.iter().enumerate() {
        ends.entry(key(s[0].start())).or_default().push((i, true));
        ends.entry(key(s[s.len() - 1].end())).or_default().push((i, false));
    }
    let mut used = alloc::vec![false; segs.len()];
    let mut out = Vec::new();
    let reversed = |s: &[PathSeg]| -> Vec<PathSeg> { s.iter().rev().map(|x| x.reverse()).collect() };
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut chain: Vec<PathSeg> = segs[start].clone();
        // Extend forwards, then backwards.
        for forward in [true, false] {
            loop {
                let at = if forward { key(chain[chain.len() - 1].end()) } else { key(chain[0].start()) };
                if key(chain[0].start()) == key(chain[chain.len() - 1].end()) {
                    break;
                }
                let next = ends.get(&at).and_then(|v| v.iter().find(|(i, _)| !used[*i]).copied());
                let Some((i, at_start)) = next else { break };
                used[i] = true;
                let piece = if forward == at_start { segs[i].clone() } else { reversed(&segs[i]) };
                if forward {
                    chain.extend(piece);
                } else {
                    let mut p = piece;
                    p.extend(chain);
                    chain = p;
                }
            }
        }
        let mut p = BezPath::new();
        p.move_to(chain[0].start());
        let closed = chain.len() > 1 && key(chain[0].start()) == key(chain[chain.len() - 1].end());
        for s in chain {
            push_seg(&mut p, s);
        }
        if closed {
            p.close_path();
        }
        out.push(p);
    }
    out
}

/// Score lines of a Scene.
fn score_lines(scene: &Scene, spec: &LaserSpec) -> Vec<BezPath> {
    match spec.score {
        ScoreLines::None => Vec::new(),
        ScoreLines::Edges => {
            let edges: Vec<&BezPath> =
                scene.items.iter().filter(|i| i.role == Role::RibbonEdge).map(|i| &i.path).collect();
            chain_open(&edges)
        }
        ScoreLines::Centrelines => {
            let o: f64 = scene.outline_mm.iter().filter(|v| v.is_finite()).sum();
            let clearance = 0.5 * scene.width_mm + scene.gap_mm + o;
            let mut out = Vec::new();
            for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
                let Some(s) = it.prov.strand else { continue };
                let p = if spec.score_under_gaps && clearance.is_finite() && clearance > 0.0 {
                    cut_centreline(scene, s, &it.path, &|_| clearance)
                } else {
                    it.path.clone()
                };
                // One path per piece, so LightBurn sees separate open shapes.
                out.extend(split_sub_paths(&p));
            }
            out
        }
    }
}

/// The Regions of a Scene as fill polygons with their parity: the bounding
/// box minus the full (untrimmed) Ribbons — each Centreline stroked at
/// `w/2` with round joins, united with the `RibbonBody` pieces so pointed
/// Cusps stay pointed — without the outer component. Parity comes from the
/// `RegionInfo` whose representative point lies inside (`None` if none does).
fn region_polys(scene: &Scene) -> Vec<(Polygon, Option<bool>)> {
    let tol = Tolerances::default();
    let ov = IntOverlay::new(&tol);
    let r = 0.5 * scene.width_mm;
    if !(r.is_finite() && r > 0.0) {
        return Vec::new();
    }
    let mut parts: Vec<Polys> = Vec::new();
    for it in &scene.items {
        match it.role {
            Role::Centreline => {
                let mut pts = flatten(&it.path, tol.flatten_mm);
                if is_closed(&it.path) && pts.len() > 2 {
                    // Run past the seam so the butt caps overlap.
                    let p1 = pts[1];
                    pts.push(p1);
                }
                parts.push(ov.stroke(&pts, r));
            }
            Role::RibbonBody | Role::Glyph => parts.push(Polys::from_path(&it.path, &tol)),
            _ => {}
        }
    }
    let ribbons = knotwork_geom::Booleans::union_all(&ov, &parts);
    let Some(b) = ribbons.bounds() else { return Vec::new() };
    let frame = b.inflate(2.0, 2.0);
    let bg = Polys::from_rect(frame).difference(&ribbons);
    let corner = Point::new(frame.x0 + 0.5, frame.y0 + 0.5);
    let mut out = Vec::new();
    for g in bg.polygons {
        if g.contains(corner) || g.area() < 1e-6 {
            continue;
        }
        let parity = scene.regions.iter().find(|ri| !ri.outer && g.contains(ri.centroid)).map(|ri| ri.parity);
        out.push((g, parity));
    }
    out
}

/// The engrave polygons: Regions of the chosen parity and/or the ribbon bodies.
fn engrave_polygons(scene: &Scene, spec: &LaserSpec) -> Vec<Polygon> {
    let mut out = Vec::new();
    if spec.engrave_regions {
        for (g, parity) in region_polys(scene) {
            if spec.engrave_parity.admits(parity) {
                out.push(g);
            }
        }
    }
    if spec.engrave_ribbons {
        let tol = Tolerances::default();
        let bodies: Vec<Polys> = scene
            .items
            .iter()
            .filter(|i| crate::prepare::is_cut_body(i.role))
            .map(|i| Polys::from_path(&i.path, &tol))
            .collect();
        let all = knotwork_geom::Booleans::union_all(&IntOverlay::new(&tol), &bodies);
        out.extend(all.polygons);
    }
    out
}

/// The engrave layer: closed fill polygons, or — with `spec.shading` — hatch
/// lines clipped to them ([`crate::hatch`]).
fn engrave_fills(scene: &Scene, spec: &LaserSpec) -> Result<Vec<BezPath>, Error> {
    let polys = engrave_polygons(scene, spec);
    match &spec.shading {
        Some(sh) => crate::engrave::hatch(&Polys { polygons: polys }, sh),
        None => Ok(polys.iter().map(Polygon::to_bezpath).collect()),
    }
}

/// The Profile with its Engrave layer stroked instead of filled (hatch lines
/// are open: a fill would show nothing). Same colour, hairline.
pub fn shading_profile(profile: &Profile) -> Profile {
    let mut p = profile.clone();
    let layers: Vec<crate::profile::LayerSpec> = p
        .layers
        .iter()
        .map(|l| {
            let mut l = l.clone();
            if l.layer == Layer::Engrave {
                l.stroke = l.fill.or(l.stroke).or(Some(knotwork_geom::Rgb(0, 0, 0)));
                l.fill = None;
            }
            l
        })
        .collect();
    p.layers = Cow::Owned(layers);
    p
}

/// The Cut layer and registration marks of a True Scene without kerf: the
/// joined ribbon outlines (or stencil windows and Frame), as prepare builds
/// them for validation.
pub(crate) fn kerf_free_cut(scene: &Scene, profile: &Profile, layers: LayerSelection) -> Result<Layered, Error> {
    let rules = OpRules { score_under_gaps: false, engrave_regions: false, draw: false, frame: scene.frame.is_some() };
    let prep = prepare(scene, scene.purpose, rules);
    let mut l = Layered::default();
    for p in &prep.paths {
        match p.op {
            Layer::Cut if layers.cut => l.cut.push(p.path.clone()),
            Layer::Registration if layers.registration && profile.registration_output != RegOutput::Omit => {
                l.registration.push(p.path.clone());
            }
            _ => {}
        }
    }
    Ok(l)
}

/// The operation layers of a Laser export.
///
/// Cut: closed ribbon outlines joined per Strand piece (shared edges once),
/// plus the Frame and windows when the Scene is a stencil (`spec.stencil`
/// with a Frame); Score per [`LaserSpec::score`]; Engrave per
/// `engrave_regions`/`engrave_parity`/`engrave_ribbons`; Registration per the
/// Profile's `registration_output`. Only the layers in `spec.layers` are
/// filled. With `KerfMode::Baked` (spec, else the Profile's default) and a
/// positive kerf (spec, else the Material's) the Cut layer is baked
/// ([`bake_kerf`]); `Cam` leaves it untouched (the report notes the kerf to
/// set). The Cut layer is then ordered by `spec.cut_order` (else the
/// Profile's). Bounds cover every layer.
///
/// Errors: [`Error::WrongGeometryMode`] for a Painted Scene;
/// [`Error::KerfTooLarge`] from baking.
pub fn laser_layers(
    scene: &Scene,
    spec: &LaserSpec,
    profile: &Profile,
    material: Option<&Material>,
) -> Result<Layered, Error> {
    crate::require_full_scene(scene)?;
    if scene.mode != GeometryMode::True {
        return Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode });
    }
    let rules = OpRules {
        score_under_gaps: false,
        engrave_regions: false,
        draw: false,
        frame: spec.stencil || scene.purpose == Purpose::CutStencil,
    };
    let prep = prepare(scene, Purpose::Laser, rules);
    let mut l = Layered::default();
    for p in &prep.paths {
        match p.op {
            Layer::Cut if spec.layers.cut => l.cut.push(p.path.clone()),
            Layer::Registration if spec.layers.registration && profile.registration_output != RegOutput::Omit => {
                l.registration.push(p.path.clone());
            }
            _ => {}
        }
    }
    if spec.layers.score {
        l.score = score_lines(scene, spec);
    }
    if spec.layers.engrave {
        l.engrave = engrave_fills(scene, spec)?;
    }
    let (mode, kerf) = kerf_for(spec, profile, material);
    if mode == KerfMode::Baked && kerf > 0.0 {
        l = bake_kerf(&l, kerf)?;
    }
    l.cut = order_cut(l.cut, spec.cut_order.unwrap_or(profile.cut_order));
    Ok(l.with_bounds())
}

/// Bed fit of prepared layers: the extent of every layer — registration marks included — plus
/// `kerf_mm` (the beam's half-width on each side; pass 0 when the kerf is
/// already baked into the Cut layer), against the bed as given and turned
/// a quarter. Feeds C05.
pub fn layered_bed_fit(layered: &Layered, bed: &Bed, kerf_mm: f64) -> BedFit {
    let b = layered.bounds;
    let k = if kerf_mm.is_finite() { kerf_mm.max(0.0) } else { 0.0 };
    bed_fit(b.width() + k, b.height() + k, bed)
}

// ───────────────────────────── SVG ─────────────────────────────

/// The SVG flavour a Profile wants: Plain for Glowforge ("Plain SVG") and the
/// cutting plotters (which reject unknown content: `Metadata`
/// forbidden); Inkscape otherwise, so LightBurn, xTool and Inkscape see the
/// layer labels (`C02`, `C01`, `C00`).
fn flavour(profile: &Profile) -> Flavour {
    if profile.id == "glowforge" || profile.forbidden.contains(Construct::Metadata) {
        Flavour::Plain
    } else {
        Flavour::Inkscape
    }
}

/// The render options of a fabrication SVG for a Profile:
/// fabrication mode with the Profile's layer map, transparent background, no
/// a11y title/desc (text-like in some importers), no ids, no generator.
pub fn svg_options(profile: &Profile) -> SvgOptions {
    SvgOptions {
        flavour: flavour(profile),
        fabrication: true,
        layer_colours: Some(profile.layer_colours()),
        background: SvgBackground::Transparent,
        a11y: false,
        lang: None,
        pretty: true,
        xml_decl: true,
        ids: false,
        generator: None,
        ..SvgOptions::default()
    }
}

fn compound(paths: &[BezPath]) -> BezPath {
    let mut p = BezPath::new();
    for q in paths {
        for el in q.elements() {
            p.push(*el);
        }
    }
    p
}

/// A Scene holding only the operation layers of `layered` (built with
/// `knotwork_geom::scene_with_items`): Cut contours as `Window` items, Score,
/// Engrave and Registration as `Mark` items, each on its operation layer.
/// Registration goes to the Cut layer when the Profile cuts it, to its own
/// (tool) layer otherwise, and is dropped when the Profile omits it. Fill
/// layers (Engrave; Cut on fill-only Profiles such as Cricut) are one
/// compound path each, so nested contours fill even-odd. Layers the Profile
/// has no paint for are dropped (C11 reports them).
pub fn layered_scene(base: &Scene, layered: &Layered, profile: &Profile) -> Scene {
    let mut items: Vec<SceneItem> = Vec::new();
    let item = |path: BezPath, role: Role, layer: Layer, z: u32| SceneItem {
        path,
        role,
        layer,
        prov: Provenance::default(),
        z,
    };
    let fills = |op: Layer| profile.layer(op).is_some_and(|l| l.fill.is_some() && l.stroke.is_none());
    let mut cut: Vec<BezPath> = Vec::new();
    if profile.registration_output == RegOutput::Cut {
        cut.extend(layered.registration.iter().cloned());
    }
    cut.extend(layered.cut.iter().cloned());
    let mut push = |op: Layer, role: Role, paths: &[BezPath]| {
        if paths.is_empty() || profile.layer(op).is_none() {
            return;
        }
        if fills(op) {
            items.push(item(compound(paths), role, op, 0));
        } else {
            for (z, p) in paths.iter().enumerate() {
                items.push(item(p.clone(), role, op, u32::try_from(z).unwrap_or(u32::MAX)));
            }
        }
    };
    push(Layer::Cut, Role::Window, &cut);
    push(Layer::Score, Role::Mark, &layered.score);
    push(Layer::Engrave, Role::Mark, &layered.engrave);
    if profile.registration_output == RegOutput::ToolLayer {
        push(Layer::Registration, Role::Mark, &layered.registration);
    }
    let bounds = items.iter().fold(None::<Rect>, |acc, it| {
        let r = it.path.bounding_box();
        Some(acc.map_or(r, |a| a.union(r)))
    });
    let mut s = scene_with_items(base, items, bounds.unwrap_or(layered.bounds));
    s.strands.clear();
    s.crossings.clear();
    s.regions.clear();
    s.bridges.clear();
    s.islands = None;
    s.frame = None;
    s.construction = None;
    s.lift = None;
    s.warnings.clear();
    s
}

/// Draws a [`layered_scene`] through `knotwork_render` in fabrication mode:
/// Finished view, the Profile's layer paints, fill
/// layers `evenodd`; then the forbidden-construct scan (C08) — a hit is
/// [`Error::Internal`], render's fabrication mode must never emit one.
pub fn laser_svg(scene: &Scene, profile: &Profile, opts: &SvgOptions) -> Result<String, Error> {
    render_svg(scene, profile, opts)
}

pub(crate) fn render_svg(scene: &Scene, profile: &Profile, opts: &SvgOptions) -> Result<String, Error> {
    crate::require_full_scene(scene)?;
    let mut list =
        knotwork_render::display_list(scene, &View::finished(), &Style::default(), opts).map_err(Error::Render)?;
    // Compound fill paths fill even-odd.
    for it in list.items.iter_mut().filter(|i| i.paint.fill.is_some()) {
        it.paint.fill_rule = FillRule::EvenOdd;
    }
    for g in &mut list.groups {
        for (k, v) in g.attrs.iter_mut().chain(g.inherited.iter_mut()) {
            if *k == "fill-rule" {
                *v = String::from("evenodd");
            }
        }
    }
    let svg = knotwork_render::write_svg(&list, opts);
    if !scan_forbidden(&svg, profile).is_empty() {
        return Err(Error::Internal("fabrication SVG contains a forbidden construct"));
    }
    Ok(svg)
}

/// The Laser SVG of a Scene in one call: [`laser_layers`] →
/// [`layered_scene`] → [`laser_svg`] with [`svg_options`].
pub fn layered_svg(
    scene: &Scene,
    spec: &LaserSpec,
    profile: &Profile,
    material: Option<&Material>,
) -> Result<String, Error> {
    let l = laser_layers(scene, spec, profile, material)?;
    let shaded;
    let profile = if spec.shading.is_some() {
        shaded = shading_profile(profile);
        &shaded
    } else {
        profile
    };
    let fab = layered_scene(scene, &l, profile);
    laser_svg(&fab, profile, &svg_options(profile))
}

/// Notes a Laser export adds beyond the report's (Fluent ids).
pub(crate) fn notes(mode: KerfMode, kerf_mm: f64) -> Vec<Cow<'static, str>> {
    let mut v = Vec::new();
    if mode == KerfMode::Baked && kerf_mm > 0.0 {
        v.push(Cow::Borrowed("fab-note-kerf-baked"));
    }
    v
}

/// Emits a Laser or Plotter Artifact (the gate already ran): SVG through
/// [`layered_scene`] and render's fabrication mode, DXF
/// through the Profile's DXF writer; both from [`laser_layers`] /
/// [`crate::plotter_layers`], so kerf, layer selection and cut order apply.
pub(crate) fn emit(
    scene: &Scene,
    purpose: Purpose,
    profile: &Profile,
    material: Option<&Material>,
    settings: &crate::ExportSettings,
    format: crate::Format,
    report: &crate::ValidationReport,
) -> Result<crate::Artifact, Error> {
    use crate::Format;
    let laser = settings.laser.clone().unwrap_or_default();
    let plotter = settings.plotter.clone().unwrap_or_default();
    let (layered, notes) = if purpose == Purpose::Plotter {
        (crate::plotter::plotter_layers(scene, &plotter, profile, material)?, Vec::new())
    } else {
        let (mode, kerf) = kerf_for(&laser, profile, material);
        (laser_layers(scene, &laser, profile, material)?, notes(mode, kerf))
    };
    let bytes = match format {
        Format::Svg => {
            // Hatch lines are open: the Engrave layer is stroked.
            let shaded;
            let profile = if purpose == Purpose::Laser && laser.shading.is_some() {
                shaded = shading_profile(profile);
                &shaded
            } else {
                profile
            };
            let fab = layered_scene(scene, &layered, profile);
            let mut opts = svg_options(profile);
            if purpose == Purpose::Plotter
                && plotter.mode == crate::PlotterMode::Draw
                && let Some(p) = opts.layer_colours.as_mut().and_then(|m| m.entries.get_mut(&Layer::Score))
                && plotter.pen_width_mm.is_finite()
                && plotter.pen_width_mm > 0.0
            {
                p.stroke_width_mm = plotter.pen_width_mm;
            }
            render_svg(&fab, profile, &opts)?.into_bytes()
        }
        Format::Dxf => dxf_bytes(&layered, profile, settings.arc_tolerance_mm.unwrap_or(0.02))?,
        _ => return Err(Error::NotImplemented("this Purpose and format")),
    };
    Ok(crate::Artifact {
        format,
        mime: format.mime(),
        ext: format.ext(),
        bytes,
        report: report.clone(),
        pages: None,
        notes,
    })
}

#[cfg(feature = "dxf")]
fn dxf_bytes(layered: &Layered, profile: &Profile, tol: f64) -> Result<Vec<u8>, Error> {
    crate::dxf::profile_dxf(layered, profile, tol)
}

#[cfg(not(feature = "dxf"))]
fn dxf_bytes(_: &Layered, _: &Profile, _: f64) -> Result<Vec<u8>, Error> {
    Err(Error::FeatureDisabled("dxf"))
}
