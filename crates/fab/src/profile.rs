//! Profiles: the conventions of one machine or program within a Purpose, and the mat/bed presets.
//!
//! Like Materials, the shipped data is Rust constants; `knotwork-format` ships the
//! same values as bundled `*.profile.json` files (conformance-tested in `knotwork-cli`).

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::string::ToString;

use knotwork_geom::{Layer, Purpose, Rgb};
use knotwork_render::{LayerColourMap, LayerPaint};

use crate::Format;
use crate::material::Confidence;

/// A mat, bed or job area.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Bed {
    /// Id (`"cricut_12x12"`).
    pub id: Cow<'static, str>,
    /// Display name.
    pub label: Cow<'static, str>,
    /// Usable width in mm.
    pub w_mm: f64,
    /// Usable height in mm.
    pub h_mm: f64,
    /// Grade of the size.
    pub confidence: Confidence,
}

impl Bed {
    /// True when `w × h` fits as given.
    pub fn fits(&self, w: f64, h: f64) -> bool {
        w <= self.w_mm + 1e-9 && h <= self.h_mm + 1e-9
    }
}

const fn bed(id: &'static str, label: &'static str, w_mm: f64, h_mm: f64, confidence: Confidence) -> Bed {
    Bed { id: Cow::Borrowed(id), label: Cow::Borrowed(label), w_mm, h_mm, confidence }
}

const GLOWFORGE_PERF: Bed =
    bed("glowforge_perf", "Glowforge Performance (11 × 19.5 in)", 279.0, 495.0, Confidence::Verified);
const GENERIC_12X20: Bed = bed("generic_12x20", "Laser bed 12 × 20 in", 305.0, 508.0, Confidence::Verified);
const CRICUT_12X12: Bed =
    bed("cricut_12x12", "Cricut 12 × 12 in mat (cut area 11.5 in)", 292.0, 292.0, Confidence::Verified);
const CRICUT_12X24: Bed = bed("cricut_12x24", "Cricut 12 × 24 in mat", 292.0, 595.0, Confidence::Verified);
const CAMEO_12X12: Bed = bed("cameo_12x12", "Silhouette Cameo 12 × 12 in mat", 304.8, 304.8, Confidence::Unverified);
const VCARVE_DESKTOP: Bed =
    bed("vcarve_desktop", "VCarve Desktop job (24 × 24 in)", 609.6, 609.6, Confidence::Verified);

static BEDS: [Bed; 9] = [
    GLOWFORGE_PERF,
    bed("aura", "Glowforge Aura (12 × 12 in)", 305.0, 305.0, Confidence::Verified),
    GENERIC_12X20,
    CRICUT_12X12,
    CRICUT_12X24,
    bed("cricut_joy", "Cricut Joy (4.5 × 6.5 in)", 114.0, 165.0, Confidence::Unverified),
    CAMEO_12X12,
    bed("cameo_12x24", "Silhouette Cameo 12 × 24 in mat", 304.8, 609.6, Confidence::Unverified),
    VCARVE_DESKTOP,
];

/// The shipped mats and beds: `glowforge_perf` 279 × 495,
/// `aura` 305 × 305, `generic_12x20` 305 × 508, `cricut_12x12` 292 × 292,
/// `cricut_12x24` 292 × 595, `cricut_joy` 114 × 165 (U), `cameo_12x12`,
/// `cameo_12x24` (U), and the `vcarve_desktop` 610 × 610 mm job limit.
pub fn shipped_beds() -> &'static [Bed] {
    &BEDS
}

/// A shipped bed by id.
pub fn shipped_bed(id: &str) -> Option<&'static Bed> {
    BEDS.iter().find(|b| b.id == id)
}

/// Units the Profile's file declares (C10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum UnitDecl {
    /// SVG `width`/`height` in mm plus a `viewBox` in mm; `note_72dpi` adds
    /// the Silhouette Designer Edition note.
    SvgMm {
        /// Add `fab-note-72dpi`.
        note_72dpi: bool,
    },
    /// DXF `$INSUNITS = 4`, `$MEASUREMENT = 1`.
    DxfMm,
    /// PDF points (mm × 72 / 25.4).
    PdfPt,
    /// Mesh in mm (3MF `unit="millimeter"`).
    MeshMm,
}

impl UnitDecl {
    /// True when the declaration suits the file type.
    pub fn suits(self, format: Format) -> bool {
        matches!(
            (self, format),
            (UnitDecl::SvgMm { .. }, Format::Svg | Format::Png)
                | (UnitDecl::DxfMm, Format::Dxf)
                | (UnitDecl::PdfPt, Format::Pdf)
                | (UnitDecl::MeshMm, Format::ThreeMf | Format::Stl | Format::Obj)
        )
    }
}

/// A construct a Profile's importer rejects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Construct {
    /// `<clipPath>`.
    Clip,
    /// `<mask>`.
    Mask,
    /// `<pattern>`.
    Pattern,
    /// `<text>`.
    Text,
    /// `<image>`.
    Image,
    /// `<linearGradient>` / `<radialGradient>`.
    Gradient,
    /// `transform` attributes.
    Transform,
    /// `<use>`.
    Use,
    /// `<filter>`.
    Filter,
    /// A stroked centreline standing in for a ribbon outline (cutters cut one
    /// slit, not two edges).
    StrokeAsGeometry,
    /// `<metadata>` and comments (the embedded Document).
    Metadata,
}

impl Construct {
    /// Every construct, in declaration order.
    pub const ALL: [Construct; 11] = [
        Construct::Clip,
        Construct::Mask,
        Construct::Pattern,
        Construct::Text,
        Construct::Image,
        Construct::Gradient,
        Construct::Transform,
        Construct::Use,
        Construct::Filter,
        Construct::StrokeAsGeometry,
        Construct::Metadata,
    ];

    /// The preset-file spelling (`"stroke_as_geometry"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Construct::Clip => "clip",
            Construct::Mask => "mask",
            Construct::Pattern => "pattern",
            Construct::Text => "text",
            Construct::Image => "image",
            Construct::Gradient => "gradient",
            Construct::Transform => "transform",
            Construct::Use => "use",
            Construct::Filter => "filter",
            Construct::StrokeAsGeometry => "stroke_as_geometry",
            Construct::Metadata => "metadata",
        }
    }

    /// Parses the preset-file spelling.
    pub fn parse(s: &str) -> Option<Construct> {
        Construct::ALL.into_iter().find(|c| c.as_str() == s)
    }

    /// The SVG markup that betrays the construct (`None` for constructs that
    /// are not a single token).
    pub const fn svg_tokens(self) -> &'static [&'static str] {
        match self {
            Construct::Clip => &["<clipPath", "clip-path="],
            Construct::Mask => &["<mask", "mask="],
            Construct::Pattern => &["<pattern"],
            Construct::Text => &["<text", "<tspan"],
            Construct::Image => &["<image"],
            Construct::Gradient => &["<linearGradient", "<radialGradient"],
            Construct::Transform => &[" transform="],
            Construct::Use => &["<use"],
            Construct::Filter => &["<filter", "filter="],
            Construct::StrokeAsGeometry => &[],
            Construct::Metadata => &["<metadata", "<!--"],
        }
    }
}

/// The set of constructs a Profile forbids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ForbiddenSet(u16);

impl ForbiddenSet {
    /// Nothing forbidden.
    pub const NONE: ForbiddenSet = ForbiddenSet(0);
    /// The fabrication-SVG baseline: clip, mask, pattern, text,
    /// image, gradient, transform, use, filter.
    pub const FABRICATION: ForbiddenSet = ForbiddenSet::NONE
        .with(Construct::Clip)
        .with(Construct::Mask)
        .with(Construct::Pattern)
        .with(Construct::Text)
        .with(Construct::Image)
        .with(Construct::Gradient)
        .with(Construct::Transform)
        .with(Construct::Use)
        .with(Construct::Filter);

    /// This set plus `c`.
    pub const fn with(self, c: Construct) -> ForbiddenSet {
        ForbiddenSet(self.0 | (1 << c as u16))
    }

    /// True when `c` is forbidden.
    pub const fn contains(self, c: Construct) -> bool {
        self.0 & (1 << c as u16) != 0
    }

    /// The forbidden constructs in declaration order.
    pub fn iter(self) -> impl Iterator<Item = Construct> {
        Construct::ALL.into_iter().filter(move |c| self.contains(*c))
    }

    /// True when nothing is forbidden.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl FromIterator<Construct> for ForbiddenSet {
    fn from_iter<I: IntoIterator<Item = Construct>>(iter: I) -> Self {
        iter.into_iter().fold(ForbiddenSet::NONE, ForbiddenSet::with)
    }
}

/// Path and node limits of an importer (C09).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Budget {
    /// Most top-level sub-paths (Cricut 5,000).
    pub max_paths: Option<u32>,
    /// Most nodes after flattening (Ponoko 3,000).
    pub max_nodes: Option<u32>,
    /// Flattening tolerance for node counts and the first simplify step, mm
    /// (LightBurn's 0.05).
    pub simplify_start_mm: f64,
}

impl Budget {
    /// No limits, 0.05 mm tolerance.
    pub const NONE: Budget = Budget { max_paths: None, max_nodes: None, simplify_start_mm: 0.05 };

    /// True when any limit is set.
    pub const fn is_limited(&self) -> bool {
        self.max_paths.is_some() || self.max_nodes.is_some()
    }
}

/// Who compensates the laser kerf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum KerfMode {
    /// Knotwork offsets closed cut contours by kerf/2.
    Baked,
    /// The CAM program does (LightBurn's Kerf Offset); geometry untouched.
    Cam,
    /// No kerf (plotters).
    None,
}

impl KerfMode {
    /// The preset-file spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            KerfMode::Baked => "baked",
            KerfMode::Cam => "cam",
            KerfMode::None => "none",
        }
    }
}

/// Order of cut contours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum CutOrder {
    /// Deepest contained first, then small before large; Frame last.
    InnerFirst,
    /// Area ascending.
    SmallFirst,
    /// Scene order.
    AsIs,
}

impl CutOrder {
    /// The preset-file spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            CutOrder::InnerFirst => "inner_first",
            CutOrder::SmallFirst => "small_first",
            CutOrder::AsIs => "as_is",
        }
    }
}

/// Where registration marks go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RegOutput {
    /// Cut with the stencil.
    Cut,
    /// A tool layer that does not output (LightBurn T1).
    ToolLayer,
    /// Not emitted.
    Omit,
}

impl RegOutput {
    /// The preset-file spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            RegOutput::Cut => "cut",
            RegOutput::ToolLayer => "tool_layer",
            RegOutput::Omit => "omit",
        }
    }
}

/// DXF dialect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum DxfFlavour {
    /// `$ACADVER = AC1012` (R13) for Silhouette: everything on layer `0`, no
    /// blocks, LINE/ARC/LWPOLYLINE only.
    R13Flat,
    /// `$ACADVER = AC1015` (2000) for CAM: one layer per operation with ACI
    /// colours.
    R2000Layered,
}

impl DxfFlavour {
    /// The preset-file spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            DxfFlavour::R13Flat => "r13_flat",
            DxfFlavour::R2000Layered => "r2000_layered",
        }
    }

    /// The `$ACADVER` value.
    pub const fn acadver(self) -> &'static str {
        match self {
            DxfFlavour::R13Flat => "AC1012",
            DxfFlavour::R2000Layered => "AC1015",
        }
    }
}

/// Hard limits of a cutter (hard constraints, all V).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CutterLimits {
    /// Thickest stock (Cricut Knife Blade 2.4 mm).
    pub max_thickness_mm: Option<f64>,
    /// Widest stock (Knife Blade 279 mm).
    pub max_width_mm: Option<f64>,
    /// Smallest waste piece or interior cut (Knife Blade 19 mm).
    pub min_piece_mm: Option<f64>,
    /// Roller clearance (Silhouette 1/2/3/5 mm by model).
    pub clearance_mm: Option<f64>,
    /// Blade exposure (Silhouette 1/2/3 mm by blade).
    pub blade_exposure_mm: Option<f64>,
    /// This Profile drives a laser.
    pub laser: bool,
}

/// How one operation layer is written.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LayerSpec {
    /// The operation: [`Layer::Cut`], [`Layer::Score`], [`Layer::Engrave`]
    /// or [`Layer::Registration`].
    pub layer: Layer,
    /// Label in the SVG (`inkscape:label`; LightBurn `C02`).
    pub label: Cow<'static, str>,
    /// Stroke colour.
    pub stroke: Option<Rgb>,
    /// Fill colour.
    pub fill: Option<Rgb>,
    /// Stroke width in mm (hairline 0.1).
    pub stroke_width_mm: f64,
    /// DXF layer name (`CUT`; `0` for R13 flat).
    pub dxf_name: Cow<'static, str>,
    /// DXF AutoCAD Colour Index (1 red, 5 blue, 7 white/black, 30 orange).
    pub aci: u8,
    /// False for tool layers that never output (LightBurn T1).
    pub output: bool,
}

/// The operation layers, in emission order.
pub const OPERATIONS: [Layer; 4] = [Layer::Cut, Layer::Score, Layer::Engrave, Layer::Registration];

/// The conventions of a machine or program within a Purpose.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Profile {
    /// Bare id for shipped presets (`"lightburn"`).
    pub id: Cow<'static, str>,
    /// Display name.
    pub label: Cow<'static, str>,
    /// The Purposes this Profile serves; the first is the one it implies.
    pub purposes: Cow<'static, [Purpose]>,
    /// Primary file type.
    pub format: Format,
    /// Other file types it accepts.
    pub alt_formats: Cow<'static, [Format]>,
    /// Operation layers: colours, labels, DXF names.
    pub layers: Cow<'static, [LayerSpec]>,
    /// Unit declaration of the primary format.
    pub units: UnitDecl,
    /// Rejected constructs.
    pub forbidden: ForbiddenSet,
    /// Path/node budget.
    pub budget: Budget,
    /// Mat or bed.
    pub bed: Option<Bed>,
    /// Default kerf handling.
    pub kerf_default: KerfMode,
    /// Default cut order.
    pub cut_order: CutOrder,
    /// Where registration marks go.
    pub registration_output: RegOutput,
    /// DXF dialect.
    pub dxf: Option<DxfFlavour>,
    /// Cutter gates.
    pub cutter: Option<CutterLimits>,
    /// Fluent ids of export notes (S12).
    pub notes: Cow<'static, [Cow<'static, str>]>,
}

impl Profile {
    /// The Purpose this Profile implies: its first Purpose.
    pub fn implied_purpose(&self) -> Option<Purpose> {
        self.purposes.first().copied()
    }

    /// True when the Profile serves `p`.
    pub fn serves(&self, p: Purpose) -> bool {
        self.purposes.contains(&p)
    }

    /// True when the Profile drives a laser.
    pub fn is_laser(&self) -> bool {
        self.cutter.is_some_and(|c| c.laser)
    }

    /// True when the Profile drives a cutting plotter (a blade).
    pub fn is_plotter(&self) -> bool {
        self.cutter.is_some_and(|c| !c.laser)
    }

    /// The spec of an operation layer.
    pub fn layer(&self, op: Layer) -> Option<&LayerSpec> {
        self.layers.iter().find(|l| l.layer == op)
    }

    /// True when `format` is the primary or an alternative format.
    pub fn accepts(&self, format: Format) -> bool {
        self.format == format || self.alt_formats.contains(&format)
    }

    /// The render-side colour map. The Frame is
    /// cut, so it takes the Cut layer's paint.
    pub fn layer_colours(&self) -> LayerColourMap {
        let mut entries = BTreeMap::new();
        for l in self.layers.iter() {
            let paint = LayerPaint {
                label: l.label.to_string(),
                stroke: l.stroke,
                stroke_width_mm: l.stroke_width_mm,
                fill: l.fill,
            };
            if l.layer == Layer::Cut {
                entries.insert(Layer::Frame, paint.clone());
            }
            entries.insert(l.layer, paint);
        }
        LayerColourMap { entries }
    }
}

// ───────────────────────────── shipped data ─────────────────────────────

const RED: Option<Rgb> = Some(Rgb(0xFF, 0, 0));
const BLUE: Option<Rgb> = Some(Rgb(0, 0, 0xFF));
const BLACK: Option<Rgb> = Some(Rgb(0, 0, 0));
const LB_T1: Option<Rgb> = Some(Rgb(0xF3, 0x69, 0x26));
const HAIRLINE: f64 = 0.1;

const fn ls(
    layer: Layer,
    label: &'static str,
    stroke: Option<Rgb>,
    fill: Option<Rgb>,
    dxf_name: &'static str,
    aci: u8,
    output: bool,
) -> LayerSpec {
    LayerSpec {
        layer,
        label: Cow::Borrowed(label),
        stroke,
        fill,
        stroke_width_mm: HAIRLINE,
        dxf_name: Cow::Borrowed(dxf_name),
        aci,
        output,
    }
}

/// LightBurn palette: cut `#FF0000` (C02), score `#0000FF` (C01),
/// engrave fill `#000000` (C00), registration on tool layer T1 `#F36926`.
const LIGHTBURN_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "C02", RED, None, "CUT", 1, true),
    ls(Layer::Score, "C01", BLUE, None, "SCORE", 5, true),
    ls(Layer::Engrave, "C00", None, BLACK, "ENGRAVE", 7, true),
    ls(Layer::Registration, "T1", LB_T1, None, "REG", 30, false),
];
/// Generic CAM layers (`CUT/SCORE/ENGRAVE/REG`, ACI 1/5/7/30).
const GENERIC_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "cut", RED, None, "CUT", 1, true),
    ls(Layer::Score, "score", BLUE, None, "SCORE", 5, true),
    ls(Layer::Engrave, "engrave", None, BLACK, "ENGRAVE", 7, true),
    ls(Layer::Registration, "registration", BLACK, None, "REG", 30, true),
];
/// Glowforge: strokes cut, fills engrave, one colour per step; registration omitted.
const GLOWFORGE_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "cut", RED, None, "CUT", 1, true),
    ls(Layer::Score, "score", BLUE, None, "SCORE", 5, true),
    ls(Layer::Engrave, "engrave", None, BLACK, "ENGRAVE", 7, true),
];
/// Cricut: filled compound paths per layer, no strokes; Draw in blue.
const CRICUT_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "cut", None, BLACK, "CUT", 7, true),
    ls(Layer::Score, "draw", BLUE, None, "DRAW", 5, true),
    ls(Layer::Registration, "registration", None, BLACK, "REG", 7, true),
];
/// Silhouette SVG: black strokes (red strokes vanish on Studio's SVG save).
const SILHOUETTE_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "cut", BLACK, None, "CUT", 7, true),
    ls(Layer::Score, "sketch", BLUE, None, "SKETCH", 5, true),
    ls(Layer::Registration, "registration", BLACK, None, "REG", 7, true),
];
/// Silhouette DXF R13: everything on layer `0`.
const SILHOUETTE_DXF_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "cut", BLACK, None, "0", 7, true),
    ls(Layer::Score, "sketch", BLUE, None, "0", 7, true),
    ls(Layer::Registration, "registration", BLACK, None, "0", 7, true),
];
/// Generic plotter: black strokes.
const PLOTTER_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "cut", BLACK, None, "CUT", 7, true),
    ls(Layer::Score, "draw", BLUE, None, "DRAW", 5, true),
    ls(Layer::Registration, "registration", BLACK, None, "REG", 30, true),
];
/// CNC: `OUTLINE` (pocket / V-carve between vectors) and `VCARVE` (centrelines).
const CNC_LAYERS: &[LayerSpec] = &[
    ls(Layer::Cut, "outline", BLACK, None, "OUTLINE", 7, true),
    ls(Layer::Score, "vcarve", BLUE, None, "VCARVE", 5, true),
];

const FAB_PURPOSES: &[Purpose] = &[Purpose::CutStencil, Purpose::Laser, Purpose::Plotter, Purpose::Cnc];
const LASER: &[Purpose] = &[Purpose::Laser];
const PLOTTER: &[Purpose] = &[Purpose::CutStencil, Purpose::Plotter];
const CNC: &[Purpose] = &[Purpose::Cnc];
const NO_FORMATS: &[Format] = &[];
const DXF_ALT: &[Format] = &[Format::Dxf];
const SVG_ALT: &[Format] = &[Format::Svg];
/// CNC programs that also take a heightmap PNG (Carbide Create Pro).
const DXF_PNG_ALT: &[Format] = &[Format::Dxf, Format::Png];
const SVG_PNG_ALT: &[Format] = &[Format::Svg, Format::Png];
const NO_NOTES: &[Cow<'static, str>] = &[];

const LASER_CUTTER: Option<CutterLimits> = Some(CutterLimits {
    max_thickness_mm: None,
    max_width_mm: None,
    min_piece_mm: None,
    clearance_mm: None,
    blade_exposure_mm: None,
    laser: true,
});
const BLADE: Option<CutterLimits> = Some(CutterLimits {
    max_thickness_mm: None,
    max_width_mm: None,
    min_piece_mm: None,
    clearance_mm: None,
    blade_exposure_mm: None,
    laser: false,
});
/// Cricut Fine-Point Blade: films up to the 0.4 mm "Stencil Film" setting.
const CRICUT_FINE_POINT: Option<CutterLimits> = Some(CutterLimits {
    max_thickness_mm: Some(0.4),
    max_width_mm: None,
    min_piece_mm: None,
    clearance_mm: None,
    blade_exposure_mm: None,
    laser: false,
});
/// Cricut Knife Blade (Maker only): ≤ 2.4 mm thick, ≤ 279 mm wide, pieces ≥ 19 mm (V).
const CRICUT_KNIFE: Option<CutterLimits> = Some(CutterLimits {
    max_thickness_mm: Some(2.4),
    max_width_mm: Some(279.0),
    min_piece_mm: Some(19.0),
    clearance_mm: None,
    blade_exposure_mm: None,
    laser: false,
});
/// Silhouette Cameo 4/5 with a standard blade: 3 mm clearance, 1 mm exposure (V).
const SILHOUETTE_CAMEO: Option<CutterLimits> = Some(CutterLimits {
    max_thickness_mm: None,
    max_width_mm: None,
    min_piece_mm: None,
    clearance_mm: Some(3.0),
    blade_exposure_mm: Some(1.0),
    laser: false,
});

const FAB_SVG: ForbiddenSet = ForbiddenSet::FABRICATION;
/// Cutting plotters import every vector as a cut and Cricut flags
/// unknown content; no embedded Document either.
const PLOTTER_SVG: ForbiddenSet = ForbiddenSet::FABRICATION.with(Construct::StrokeAsGeometry).with(Construct::Metadata);
const CUT_GEOMETRY: ForbiddenSet = ForbiddenSet::NONE.with(Construct::StrokeAsGeometry);

#[allow(clippy::too_many_arguments)]
const fn profile(
    id: &'static str,
    label: &'static str,
    purposes: &'static [Purpose],
    format: Format,
    alt_formats: &'static [Format],
    layers: &'static [LayerSpec],
    units: UnitDecl,
    forbidden: ForbiddenSet,
    budget: Budget,
    bed: Option<Bed>,
    kerf_default: KerfMode,
    registration_output: RegOutput,
    dxf: Option<DxfFlavour>,
    cutter: Option<CutterLimits>,
    notes: &'static [Cow<'static, str>],
) -> Profile {
    Profile {
        id: Cow::Borrowed(id),
        label: Cow::Borrowed(label),
        purposes: Cow::Borrowed(purposes),
        format,
        alt_formats: Cow::Borrowed(alt_formats),
        layers: Cow::Borrowed(layers),
        units,
        forbidden,
        budget,
        bed,
        kerf_default,
        cut_order: CutOrder::InnerFirst,
        registration_output,
        dxf,
        cutter,
        notes: Cow::Borrowed(notes),
    }
}

const SVG_MM: UnitDecl = UnitDecl::SvgMm { note_72dpi: false };
const CRICUT_BUDGET: Budget = Budget { max_paths: Some(5000), max_nodes: None, simplify_start_mm: 0.05 };
const PONOKO_BUDGET: Budget = Budget { max_paths: None, max_nodes: Some(3000), simplify_start_mm: 0.05 };

static PROFILES: [Profile; 25] = [
    // ── documents ──
    profile(
        "screen",
        "Screen",
        &[Purpose::Screen],
        Format::Svg,
        &[Format::Png],
        &[],
        SVG_MM,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        NO_NOTES,
    ),
    profile(
        "print",
        "Print (PDF)",
        &[Purpose::Print],
        Format::Pdf,
        NO_FORMATS,
        &[],
        UnitDecl::PdfPt,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        NO_NOTES,
    ),
    profile(
        "transfer",
        "Transfer sheet (PDF)",
        &[Purpose::TransferSheet],
        Format::Pdf,
        NO_FORMATS,
        &[],
        UnitDecl::PdfPt,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        NO_NOTES,
    ),
    // Direct-thermal stencil printers (Brother PJ, tattoo stencil
    // printers): a 1-bit PNG per piece at the printer dpi, or a PDF.
    profile(
        "thermal_transfer",
        "Thermal transfer (1-bit PNG, mirrored)",
        &[Purpose::TransferSheet],
        Format::Png,
        &[Format::Pdf],
        &[],
        SVG_MM,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        &[Cow::Borrowed("fab-note-thermal-dpi")],
    ),
    // ── generic ──
    profile(
        "generic_svg",
        "Generic fabrication SVG",
        FAB_PURPOSES,
        Format::Svg,
        NO_FORMATS,
        GENERIC_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        None,
        KerfMode::Baked,
        RegOutput::Cut,
        None,
        None,
        NO_NOTES,
    ),
    profile(
        "generic_dxf2000",
        "Generic DXF 2000 (layered)",
        FAB_PURPOSES,
        Format::Dxf,
        NO_FORMATS,
        GENERIC_LAYERS,
        UnitDecl::DxfMm,
        CUT_GEOMETRY,
        Budget::NONE,
        None,
        KerfMode::Baked,
        RegOutput::Cut,
        Some(DxfFlavour::R2000Layered),
        None,
        NO_NOTES,
    ),
    // ── laser ──
    profile(
        "lightburn",
        "LightBurn",
        LASER,
        Format::Svg,
        DXF_ALT,
        LIGHTBURN_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        None,
        KerfMode::Cam,
        RegOutput::ToolLayer,
        Some(DxfFlavour::R2000Layered),
        LASER_CUTTER,
        NO_NOTES,
    ),
    profile(
        "xtool",
        "xTool Creative Space",
        LASER,
        Format::Svg,
        DXF_ALT,
        LIGHTBURN_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        None,
        KerfMode::Cam,
        RegOutput::ToolLayer,
        Some(DxfFlavour::R2000Layered),
        LASER_CUTTER,
        &[Cow::Borrowed("fab-note-xtool-unverified")],
    ),
    profile(
        "glowforge",
        "Glowforge",
        LASER,
        Format::Svg,
        NO_FORMATS,
        GLOWFORGE_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        Some(GLOWFORGE_PERF),
        KerfMode::Baked,
        RegOutput::Omit,
        None,
        LASER_CUTTER,
        &[Cow::Borrowed("fab-note-glowforge-score")],
    ),
    profile(
        "generic_laser",
        "Generic laser (12 × 20 in bed)",
        LASER,
        Format::Svg,
        DXF_ALT,
        GENERIC_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        Some(GENERIC_12X20),
        KerfMode::Baked,
        RegOutput::Cut,
        Some(DxfFlavour::R2000Layered),
        LASER_CUTTER,
        NO_NOTES,
    ),
    profile(
        "ponoko",
        "Ponoko laser bureau",
        LASER,
        Format::Svg,
        NO_FORMATS,
        GENERIC_LAYERS,
        SVG_MM,
        FAB_SVG,
        PONOKO_BUDGET,
        None,
        KerfMode::Baked,
        RegOutput::Cut,
        None,
        LASER_CUTTER,
        &[Cow::Borrowed("fab-note-bureau-test-cut")],
    ),
    // ── cutting plotters ──
    profile(
        "cricut_12x12",
        "Cricut Design Space, 12 × 12 in mat",
        PLOTTER,
        Format::Svg,
        NO_FORMATS,
        CRICUT_LAYERS,
        SVG_MM,
        PLOTTER_SVG,
        CRICUT_BUDGET,
        Some(CRICUT_12X12),
        KerfMode::None,
        RegOutput::Cut,
        None,
        CRICUT_FINE_POINT,
        NO_NOTES,
    ),
    profile(
        "cricut_12x24",
        "Cricut Design Space, 12 × 24 in mat",
        PLOTTER,
        Format::Svg,
        NO_FORMATS,
        CRICUT_LAYERS,
        SVG_MM,
        PLOTTER_SVG,
        CRICUT_BUDGET,
        Some(CRICUT_12X24),
        KerfMode::None,
        RegOutput::Cut,
        None,
        CRICUT_FINE_POINT,
        NO_NOTES,
    ),
    profile(
        "cricut_knife",
        "Cricut Maker, Knife Blade",
        PLOTTER,
        Format::Svg,
        NO_FORMATS,
        CRICUT_LAYERS,
        SVG_MM,
        PLOTTER_SVG,
        CRICUT_BUDGET,
        Some(CRICUT_12X24),
        KerfMode::None,
        RegOutput::Cut,
        None,
        CRICUT_KNIFE,
        &[Cow::Borrowed("fab-note-knife-tape")],
    ),
    profile(
        "silhouette_svg",
        "Silhouette Studio (Designer Edition SVG)",
        PLOTTER,
        Format::Svg,
        NO_FORMATS,
        SILHOUETTE_LAYERS,
        UnitDecl::SvgMm { note_72dpi: true },
        PLOTTER_SVG,
        Budget::NONE,
        Some(CAMEO_12X12),
        KerfMode::None,
        RegOutput::Cut,
        None,
        SILHOUETTE_CAMEO,
        &[Cow::Borrowed("fab-note-72dpi")],
    ),
    profile(
        "silhouette_dxf",
        "Silhouette Studio (Basic Edition DXF R13)",
        PLOTTER,
        Format::Dxf,
        NO_FORMATS,
        SILHOUETTE_DXF_LAYERS,
        UnitDecl::DxfMm,
        CUT_GEOMETRY,
        Budget::NONE,
        Some(CAMEO_12X12),
        KerfMode::None,
        RegOutput::Cut,
        Some(DxfFlavour::R13Flat),
        SILHOUETTE_CAMEO,
        &[Cow::Borrowed("fab-note-dxf-size")],
    ),
    profile(
        "generic_plotter",
        "Generic cutting plotter",
        PLOTTER,
        Format::Svg,
        DXF_ALT,
        PLOTTER_LAYERS,
        SVG_MM,
        PLOTTER_SVG,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Cut,
        Some(DxfFlavour::R2000Layered),
        BLADE,
        NO_NOTES,
    ),
    // ── CNC ──
    profile(
        "carbide_create",
        "Carbide Create",
        CNC,
        Format::Svg,
        DXF_PNG_ALT,
        CNC_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        Some(DxfFlavour::R2000Layered),
        None,
        NO_NOTES,
    ),
    profile(
        "vcarve",
        "Vectric VCarve Desktop",
        CNC,
        Format::Dxf,
        SVG_ALT,
        CNC_LAYERS,
        UnitDecl::DxfMm,
        CUT_GEOMETRY,
        Budget::NONE,
        Some(VCARVE_DESKTOP),
        KerfMode::None,
        RegOutput::Omit,
        Some(DxfFlavour::R2000Layered),
        None,
        NO_NOTES,
    ),
    profile(
        "easel",
        "Inventables Easel",
        CNC,
        Format::Svg,
        DXF_ALT,
        CNC_LAYERS,
        SVG_MM,
        FAB_SVG,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        Some(DxfFlavour::R2000Layered),
        None,
        &[Cow::Borrowed("fab-note-easel-dxf")],
    ),
    profile(
        "generic_cnc",
        "Generic CNC (DXF 2000)",
        CNC,
        Format::Dxf,
        SVG_PNG_ALT,
        CNC_LAYERS,
        UnitDecl::DxfMm,
        CUT_GEOMETRY,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        Some(DxfFlavour::R2000Layered),
        None,
        NO_NOTES,
    ),
    // ── solid ──
    profile(
        "mesh_3mf",
        "3MF mesh (mm)",
        &[Purpose::Solid],
        Format::ThreeMf,
        &[Format::Stl, Format::Obj],
        &[],
        UnitDecl::MeshMm,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        NO_NOTES,
    ),
    profile(
        "mesh_stl",
        "STL mesh (binary, mm)",
        &[Purpose::Solid],
        Format::Stl,
        &[Format::ThreeMf, Format::Obj],
        &[],
        UnitDecl::MeshMm,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        &[Cow::Borrowed("fab-note-stl-units")],
    ),
    profile(
        "mesh_obj",
        "OBJ mesh (mm)",
        &[Purpose::Solid],
        Format::Obj,
        &[Format::ThreeMf, Format::Stl],
        &[],
        UnitDecl::MeshMm,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        &[Cow::Borrowed("fab-note-obj-units")],
    ),
    // ── chart ──
    profile(
        "chart_pdf",
        "Stitch chart (PDF)",
        &[Purpose::Chart],
        Format::Pdf,
        &[Format::Svg],
        &[],
        UnitDecl::PdfPt,
        ForbiddenSet::NONE,
        Budget::NONE,
        None,
        KerfMode::None,
        RegOutput::Omit,
        None,
        None,
        NO_NOTES,
    ),
];

/// The shipped Profiles: `screen`, `print`,
/// `transfer`; `generic_svg`, `generic_dxf2000`; lasers `lightburn`, `xtool`
/// (LightBurn's palette), `glowforge`, `generic_laser`, `ponoko`; cutting
/// plotters `cricut_12x12`, `cricut_12x24`, `cricut_knife`, `silhouette_svg`,
/// `silhouette_dxf`, `generic_plotter`; CNC `carbide_create`, `vcarve`,
/// `easel`, `generic_cnc`; Solid `mesh_3mf`, `mesh_stl`, `mesh_obj`;
/// Chart `chart_pdf`.
pub fn shipped_profiles() -> &'static [Profile] {
    &PROFILES
}

/// A shipped Profile by id.
pub fn shipped_profile(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.id == id)
}

/// The shipped Profile used when only a Purpose is given:
/// `screen`, `print`, `transfer`, `mesh_3mf` (Solid), `chart_pdf`; `generic_svg`
/// for the other fabrication Purposes.
pub fn default_profile(purpose: Purpose) -> &'static Profile {
    let id = match purpose {
        Purpose::Screen => "screen",
        Purpose::Print => "print",
        Purpose::TransferSheet => "transfer",
        Purpose::Solid => "mesh_3mf",
        Purpose::Chart => "chart_pdf",
        _ => "generic_svg",
    };
    shipped_profile(id).unwrap_or(&PROFILES[0])
}

#[cfg(feature = "serde")]
impl serde::Serialize for ForbiddenSet {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.iter())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ForbiddenSet {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let list = alloc::vec::Vec::<Construct>::deserialize(d)?;
        Ok(list.into_iter().collect())
    }
}
