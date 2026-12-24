//! CNC: closed ribbon outlines,
//! V-carve centrelines stopped short of every under-crossing, the V-bit depth
//! table, inlay pairs, and the layered SVG / DXF a CAM program imports.
//!
//! **Outlines** are the True Scene's `RibbonBody` pieces joined per Strand
//! piece along their straight joins (prepare's 1 µm topology), so a boundary
//! shared by two pieces of one Strand disappears and every other boundary is
//! written once — Vectric's Vector Validator rejects overlaps.
//!
//! **Stopped centrelines.** Along the under Centreline of every Crossing the
//! open interval `|t − t_c| < (w/2 + g + o)/|sin φ| + stop` is removed:
//! geom's trim interval plus `stop`, by default `w/2` — half the
//! carved width of the V-groove, so the groove's surface edge ends exactly at
//! the Gap boundary. Over passes run through; a closed Strand with
//! no under-crossing stays one closed path. Curves stay curves (the cut is
//! made on the Scene's own segments), so the DXF gets arcs.
//!
//! **V-bit depth** `d = w / (2·tan(θ/2))` per ribbon width and bit angle
//! ([`depth_table`]); N01 warns when `d > stock − 1 mm`.
//!
//! **Inlay pairs.** Female = the outline polygons (the pocket). Male = the
//! same polygons mirrored about the vertical centre line of their bounds (it
//! is turned over into the pocket) and inset by the glue gap with
//! `apply_offset(.., PencilInset)`; in the layered file it is placed
//! [`INLAY_SPACING_MM`] to the right of the female. The pocket and plug
//! depths for a V-carve inlay toolpath are reported, not cut: the CAM owns
//! toolpaths.
//!
//! **Files.** DXF 2000 layered (`$ACADVER = AC1015`, mm) with layers
//! `OUTLINE`, `VCARVE`, `INLAY_F`, `INLAY_M`; SVG in mm (`width`/`height` in
//! mm, `viewBox` from 0) with one group per layer (`id` and Inkscape label =
//! the layer name), strokes only — Carbide Create, Easel and VCarve import
//! paths and ignore the groups' paint. With an inlay the female replaces the
//! `OUTLINE` layer (it is the same geometry; two coincident copies would be
//! duplicate vectors).

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, Point, Rect, Shape, Vec2};
use knotwork_geom::{
    GeometryMode, Layer, OffsetKind, Polygon, Polys, Purpose, Role, Scene, Tolerances, apply_offset, write_path_data,
};

use crate::Error;
use crate::engine::vbit_depth;
use crate::laser::{contour, is_closed, split_sub_paths};
use crate::plotter::{cut_centreline, sin_of};
use crate::prepare::{OpRules, prepare};
use crate::profile::Profile;
use crate::settings::CncSpec;

/// Distance between the female and the male of an inlay pair in the layered
/// file, mm.
pub const INLAY_SPACING_MM: f64 = 10.0;

/// The material left under the deepest cut that N01 asks for, mm (derived).
pub const STOCK_FLOOR_MM: f64 = 1.0;

/// The V-bit angles every depth table lists (90°, 60°, 30°).
pub const STANDARD_BITS: [f64; 3] = [90.0, 60.0, 30.0];

/// Default planar glue gap of an inlay plug, mm (0.05–0.1).
pub const DEFAULT_GLUE_GAP_MM: f64 = 0.05;

/// Inlay settings: the female pocket follows the ribbon outline. The male plug
/// mirrors the outline and offsets it inward by the glue gap. A V-carve inlay
/// can instead use Carbide Create's start-depth and flat-depth parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct InlaySpec {
    /// Planar clearance: the male is inset by this much on every side, mm
    /// (default 0.05; 0.05–0.1 usual).
    pub glue_gap_mm: f64,
    /// Female pocket depth, mm; `None` = the V-bit depth of the Width.
    pub pocket_depth_mm: Option<f64>,
    /// Male start depth for a V-carve inlay toolpath, mm; `None` = half the
    /// pocket depth.
    pub start_depth_mm: Option<f64>,
    /// Place the male beside the female in the layered file (default true);
    /// `false` keeps it mirrored in place, over the female.
    pub side_by_side: bool,
}

impl Default for InlaySpec {
    fn default() -> Self {
        InlaySpec { glue_gap_mm: DEFAULT_GLUE_GAP_MM, pocket_depth_mm: None, start_depth_mm: None, side_by_side: true }
    }
}

impl InlaySpec {
    /// An inlay with this glue gap and the other defaults.
    pub fn with_gap(glue_gap_mm: f64) -> InlaySpec {
        InlaySpec { glue_gap_mm, ..InlaySpec::default() }
    }

    /// The pocket depth for a ribbon `width_mm` cut with a `bit_deg` V-bit.
    pub fn pocket_depth(&self, width_mm: f64, bit_deg: f64) -> f64 {
        self.pocket_depth_mm.unwrap_or_else(|| vbit_depth(width_mm, bit_deg))
    }

    /// The plug's start depth.
    pub fn start_depth(&self, width_mm: f64, bit_deg: f64) -> f64 {
        self.start_depth_mm.unwrap_or_else(|| 0.5 * self.pocket_depth(width_mm, bit_deg))
    }
}

/// One row of the V-bit depth table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthRow {
    /// Ribbon width, mm.
    pub width_mm: f64,
    /// Bit angle, degrees.
    pub bit_deg: f64,
    /// `w / (2·tan(θ/2))`, mm.
    pub depth_mm: f64,
    /// The bit the export uses.
    pub selected: bool,
    /// `depth ≤ stock − 1 mm` (`None` without a stock thickness).
    pub fits_stock: Option<bool>,
}

/// The V-bit depth table: every width × (90°, 60°, 30° and the spec's bit),
/// widths in the order given, bits widest first. `stock_mm` fills
/// [`DepthRow::fits_stock`] against [`STOCK_FLOOR_MM`].
pub fn depth_table(widths_mm: &[f64], spec: &CncSpec, stock_mm: Option<f64>) -> Vec<DepthRow> {
    let mut bits: Vec<f64> = STANDARD_BITS.to_vec();
    if spec.bit_deg.is_finite() && !bits.iter().any(|b| (b - spec.bit_deg).abs() < 1e-9) {
        bits.push(spec.bit_deg);
    }
    bits.retain(|b| *b > 0.0 && *b < 180.0);
    bits.sort_by(|a, b| b.total_cmp(a));
    let mut out = Vec::new();
    for &w in widths_mm.iter().filter(|w| w.is_finite() && **w > 0.0) {
        for &b in &bits {
            let d = vbit_depth(w, b);
            out.push(DepthRow {
                width_mm: w,
                bit_deg: b,
                depth_mm: d,
                selected: (b - spec.bit_deg).abs() < 1e-9,
                fits_stock: stock_mm.map(|s| d <= s - STOCK_FLOOR_MM),
            });
        }
    }
    out
}

/// The ribbon widths a CNC export carves: the Width, plus the male's
/// `w − 2·glue gap` with an inlay.
pub fn carved_widths(scene: &Scene, spec: &CncSpec) -> Vec<f64> {
    let mut v = alloc::vec![scene.width_mm];
    if let Some(i) = &spec.inlay {
        let m = scene.width_mm - 2.0 * i.glue_gap_mm;
        if m > 0.0 && i.glue_gap_mm > 0.0 {
            v.push(m);
        }
    }
    v
}

fn require_true(scene: &Scene) -> Result<(), Error> {
    crate::require_full_scene(scene)?;
    if scene.mode == GeometryMode::True {
        Ok(())
    } else {
        Err(Error::WrongGeometryMode { expected: GeometryMode::True, got: scene.mode })
    }
}

/// The closed ribbon outlines of a True Scene: one
/// contour per connected ribbon piece, shared edges once, curves kept. A
/// Painted Scene has no outlines (empty).
pub fn cnc_outlines(scene: &Scene) -> Vec<BezPath> {
    let rules = OpRules { score_under_gaps: false, engrave_regions: false, draw: false, frame: false };
    prepare(scene, Purpose::Cnc, rules)
        .paths
        .into_iter()
        .filter(|p| p.op == Layer::Cut && p.closed)
        .map(|p| p.path)
        .collect()
}

/// Half the length removed from the under Centreline around Crossing `c`
/// (measured along it): `(w/2 + g + o)/|sin φ| + stop`, `stop` = `spec.stop_mm`
/// or `w/2`.
pub fn stop_half_length(scene: &Scene, spec: &CncSpec, c: &knotwork_geom::CrossingInfo) -> f64 {
    let (base, stop) = clearances(scene, spec);
    base / sin_of(c) + stop
}

fn clearances(scene: &Scene, spec: &CncSpec) -> (f64, f64) {
    let o: f64 = scene.outline_mm.iter().filter(|v| v.is_finite()).sum();
    let base = 0.5 * scene.width_mm + scene.gap_mm.max(0.0) + o;
    let stop = spec.stop_mm.filter(|s| s.is_finite()).unwrap_or(0.5 * scene.width_mm).max(0.0);
    (base, stop)
}

/// The V-carve centrelines: every Strand's
/// Centreline cut at each under-crossing over the interval of half-length
/// [`stop_half_length`], one path per piece (open), in Strand order; a
/// Strand without under-crossings keeps its Centreline (closed when closed).
pub fn cnc_centrelines(scene: &Scene, spec: &CncSpec) -> Vec<BezPath> {
    let (base, stop) = clearances(scene, spec);
    let mut out = Vec::new();
    for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
        let Some(s) = it.prov.strand else { continue };
        let cut = if base.is_finite() && base > 0.0 {
            cut_centreline(scene, s, &it.path, &|c| base + stop * sin_of(c))
        } else {
            it.path.clone()
        };
        out.extend(split_sub_paths(&cut));
    }
    out
}

/// An inlay pair.
#[derive(Clone, Debug, PartialEq)]
pub struct InlayPair {
    /// The pocket: the outline polygons, as they lie in the design.
    pub female: Polys,
    /// The plug: the female mirrored about `x = axis_x_mm` and inset by the
    /// glue gap — in place (over the female's footprint).
    pub male: Polys,
    /// The mirror axis (the vertical centre line of the female's bounds), mm.
    pub axis_x_mm: f64,
    /// Planar glue gap, mm.
    pub glue_gap_mm: f64,
}

/// Mirrors polygons about `x = axis` (contours reversed so orientation holds).
pub fn mirror_x(p: &Polys, axis: f64) -> Polys {
    let flip = |c: &Vec<Point>| -> Vec<Point> { c.iter().rev().map(|q| Point::new(2.0 * axis - q.x, q.y)).collect() };
    Polys {
        polygons: p
            .polygons
            .iter()
            .map(|g| Polygon { outer: flip(&g.outer), holes: g.holes.iter().map(flip).collect() })
            .collect(),
    }
}

/// The outline polygons of a True Scene, normalised (non-zero union of the
/// flattened outlines).
pub fn outline_polys(scene: &Scene) -> Polys {
    let tol = Tolerances::default();
    let contours: Vec<Vec<Point>> = cnc_outlines(scene)
        .iter()
        .flat_map(split_sub_paths)
        .filter(is_closed)
        .map(|p| contour(&p, tol.flatten_mm))
        .filter(|c| c.len() >= 3)
        .collect();
    Polys::from_contours(&contours, &tol)
}

/// The inlay pair of a True Scene. Errors: [`Error::WrongGeometryMode`];
/// [`Error::InvalidSetting`] for a negative or non-finite glue gap or one so
/// large that a plug would vanish or split (≥ half the narrowest ribbon).
pub fn cnc_inlay(scene: &Scene, spec: &InlaySpec) -> Result<InlayPair, Error> {
    require_true(scene)?;
    let g = spec.glue_gap_mm;
    if !g.is_finite() || g < 0.0 {
        return Err(Error::InvalidSetting("the inlay glue gap must be a finite, non-negative length"));
    }
    let female = outline_polys(scene);
    let b = female.bounds().unwrap_or(Rect::ZERO);
    let axis = 0.5 * (b.x0 + b.x1);
    let mirrored = mirror_x(&female, axis);
    let male = apply_offset(&mirrored, g, OffsetKind::PencilInset)
        .map_err(|_| Error::InvalidSetting("the inlay glue gap would close a plug (≥ half the narrowest ribbon)"))?;
    Ok(InlayPair { female, male, axis_x_mm: axis, glue_gap_mm: g })
}

/// The four CNC layers, in Scene mm (+y down).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CncLayers {
    /// `OUTLINE`: closed ribbon outlines (empty with an inlay, see `inlay_f`).
    pub outline: Vec<BezPath>,
    /// `VCARVE`: stopped centrelines.
    pub vcarve: Vec<BezPath>,
    /// `INLAY_F`: the pocket (female).
    pub inlay_f: Vec<BezPath>,
    /// `INLAY_M`: the plug (male), mirrored, inset and — with
    /// `side_by_side` — moved right of the female.
    pub inlay_m: Vec<BezPath>,
    /// Extent of every layer.
    pub bounds: Rect,
    /// Translation applied to the male (zero in place).
    pub male_offset: Vec2,
}

impl CncLayers {
    /// The layers with their DXF names, in emission order.
    pub fn named(&self) -> [(&'static str, &[BezPath]); 4] {
        [("OUTLINE", &self.outline), ("VCARVE", &self.vcarve), ("INLAY_F", &self.inlay_f), ("INLAY_M", &self.inlay_m)]
    }

    /// Number of paths over all layers.
    pub fn path_count(&self) -> usize {
        self.outline.len() + self.vcarve.len() + self.inlay_f.len() + self.inlay_m.len()
    }

    fn with_bounds(mut self) -> CncLayers {
        let mut b: Option<Rect> = None;
        for (_, paths) in self.named() {
            for p in paths.iter().filter(|p| !p.elements().is_empty()) {
                let r = p.bounding_box();
                b = Some(b.map_or(r, |b| b.union(r)));
            }
        }
        self.bounds = b.unwrap_or(Rect::ZERO);
        self
    }
}

/// The CNC layers of a True Scene under `spec`.
/// Errors: [`Error::WrongGeometryMode`]; inlay errors from [`cnc_inlay`].
pub fn cnc_layers(scene: &Scene, spec: &CncSpec) -> Result<CncLayers, Error> {
    require_true(scene)?;
    let mut l = CncLayers::default();
    let outlines = cnc_outlines(scene);
    if spec.centrelines {
        l.vcarve = cnc_centrelines(scene, spec);
    }
    match &spec.inlay {
        Some(inlay) => {
            let pair = cnc_inlay(scene, inlay)?;
            l.inlay_f = outlines;
            let fb = pair.female.bounds().unwrap_or(Rect::ZERO);
            let shift = if inlay.side_by_side { Vec2::new(fb.width() + INLAY_SPACING_MM, 0.0) } else { Vec2::ZERO };
            let t = Affine::translate(shift);
            l.inlay_m = pair
                .male
                .polygons
                .iter()
                .map(|g| {
                    let mut p = g.to_bezpath();
                    p.apply_affine(t);
                    p
                })
                .collect();
            l.male_offset = shift;
        }
        None if spec.outlines => l.outline = outlines,
        None => {}
    }
    Ok(l.with_bounds())
}

/// SVG colours of the CNC layers (stroke only): `OUTLINE` black, `VCARVE`
/// blue, `INLAY_F` red, `INLAY_M` green — or the Profile's Cut and Score
/// strokes for the first two.
fn stroke_of(profile: Option<&Profile>, name: &str) -> String {
    let from = |op: Layer| profile.and_then(|p| p.layer(op)).and_then(|l| l.stroke.or(l.fill));
    let rgb = match name {
        "OUTLINE" => from(Layer::Cut).unwrap_or(knotwork_geom::Rgb(0, 0, 0)),
        "VCARVE" => from(Layer::Score).unwrap_or(knotwork_geom::Rgb(0, 0, 0xFF)),
        "INLAY_F" => knotwork_geom::Rgb(0xFF, 0, 0),
        _ => knotwork_geom::Rgb(0, 0x80, 0),
    };
    alloc::format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2)
}

/// The layered CNC SVG: root `width`/`height`
/// in mm and `viewBox="0 0 w h"` (1 unit = 1 mm, origin at the layers'
/// top-left), one `<g>` per non-empty layer with `id` and `inkscape:label`
/// = the layer name and a hairline stroke, absolute path data at 3 decimals.
/// No text, transforms, clips or images (C08).
pub fn cnc_svg(layers: &CncLayers, profile: Option<&Profile>) -> String {
    let b = layers.bounds;
    let (w, h) = (b.width().max(0.0), b.height().max(0.0));
    let f = |v: f64| knotwork_geom::format_number(v, 3);
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s.push_str(&alloc::format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" width=\"{}mm\" height=\"{}mm\" viewBox=\"0 0 {} {}\">\n",
        f(w),
        f(h),
        f(w),
        f(h)
    ));
    let offset = Vec2::new(-b.x0, -b.y0);
    for (name, paths) in layers.named() {
        if paths.is_empty() {
            continue;
        }
        s.push_str(&alloc::format!(
            "<g id=\"{name}\" inkscape:label=\"{name}\" inkscape:groupmode=\"layer\" fill=\"none\" stroke=\"{}\" stroke-width=\"0.1\">\n",
            stroke_of(profile, name)
        ));
        for p in paths {
            s.push_str("<path d=\"");
            write_path_data(&mut s, p, offset, 3);
            s.push_str("\"/>\n");
        }
        s.push_str("</g>\n");
    }
    s.push_str("</svg>\n");
    s
}

/// DXF layer names and ACI colours of the CNC layers:
/// `OUTLINE` 7, `VCARVE` 5, `INLAY_F` 1, `INLAY_M` 3; a Profile's Cut and
/// Score layers rename the first two.
#[cfg(feature = "dxf")]
fn dxf_layer(profile: Option<&Profile>, name: &str) -> crate::dxf::DxfLayer {
    let from = |op: Layer| profile.and_then(|p| p.layer(op));
    let (n, aci): (Cow<'_, str>, u8) = match name {
        "OUTLINE" => from(Layer::Cut).map_or((Cow::Borrowed("OUTLINE"), 7), |l| (l.dxf_name.clone(), l.aci)),
        "VCARVE" => from(Layer::Score).map_or((Cow::Borrowed("VCARVE"), 5), |l| (l.dxf_name.clone(), l.aci)),
        "INLAY_F" => (Cow::Borrowed("INLAY_F"), 1),
        _ => (Cow::Borrowed("INLAY_M"), 3),
    };
    crate::dxf::DxfLayer { name: n.into_owned(), aci }
}

/// Writes CNC layers as DXF 2000 layered (`AC1015`, `$INSUNITS = 4`): one
/// LWPOLYLINE per path, arcs as bulges within `tol_mm`, closed flag on
/// closed contours.
#[cfg(feature = "dxf")]
pub fn cnc_layers_dxf(layers: &CncLayers, profile: Option<&Profile>, tol_mm: f64) -> Result<Vec<u8>, Error> {
    let named: Vec<(crate::dxf::DxfLayer, Vec<knotwork_geom::ArcPolyline>)> = layers
        .named()
        .iter()
        .map(|(name, paths)| {
            (dxf_layer(profile, name), paths.iter().flat_map(|p| knotwork_geom::to_arc_polyline(p, tol_mm)).collect())
        })
        .collect();
    crate::dxf::write_dxf(
        &named,
        layers.bounds,
        crate::profile::DxfFlavour::R2000Layered,
        crate::dxf::DxfEntities::Polylines,
    )
}

/// The CNC DXF of a Scene: [`cnc_layers`] →
/// [`cnc_layers_dxf`] with the default layer names, arcs within 0.02 mm.
#[cfg(feature = "dxf")]
pub fn cnc_dxf(scene: &Scene, spec: &CncSpec) -> Result<Vec<u8>, Error> {
    cnc_layers_dxf(&cnc_layers(scene, spec)?, None, 0.02)
}

/// Emits a CNC Artifact (the gate already ran): SVG or DXF
/// of [`cnc_layers`], or the heightmap PNG.
pub(crate) fn emit(
    scene: &Scene,
    profile: &Profile,
    settings: &crate::ExportSettings,
    format: crate::Format,
    report: &crate::ValidationReport,
) -> Result<crate::Artifact, Error> {
    use crate::Format;
    let spec = settings.cnc.clone().unwrap_or_default();
    let bytes = match format {
        Format::Png => return crate::heightmap::emit(scene, settings, report),
        Format::Svg => {
            let layers = cnc_layers(scene, &spec)?;
            let svg = cnc_svg(&layers, Some(profile));
            if !crate::engine::scan_forbidden(&svg, profile).is_empty() {
                return Err(Error::Internal("CNC SVG contains a forbidden construct"));
            }
            svg.into_bytes()
        }
        Format::Dxf => dxf_bytes(&cnc_layers(scene, &spec)?, profile, settings.arc_tolerance_mm.unwrap_or(0.02))?,
        _ => return Err(Error::NotImplemented("CNC output other than SVG, DXF and the heightmap PNG")),
    };
    let mut notes = Vec::new();
    if spec.inlay.is_some() {
        notes.push(Cow::Borrowed("fab-note-inlay"));
    }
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
fn dxf_bytes(layers: &CncLayers, profile: &Profile, tol: f64) -> Result<Vec<u8>, Error> {
    cnc_layers_dxf(layers, Some(profile), tol)
}

#[cfg(not(feature = "dxf"))]
fn dxf_bytes(_: &CncLayers, _: &Profile, _: f64) -> Result<Vec<u8>, Error> {
    Err(Error::FeatureDisabled("dxf"))
}
