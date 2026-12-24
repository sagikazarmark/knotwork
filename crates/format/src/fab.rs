//! Material, Profile and Validation-report DTOs.
//!
//! `knotwork-fab` owns the meaning of every field; this module owns the
//! spelling. `knotwork-format` may not depend on `knotwork-fab` nor vice versa, so
//! the conversions between these DTOs and fab's `Material`,
//! `Profile` and `ValidationReport` live in `knotwork-cli` (and the app), where a
//! conformance test checks that every fab setting has a DTO field and that
//! the bundled preset files carry exactly fab's shipped values.
//!
//! Lengths are `{ "value": n, "unit": "mm" | "in" }` (bare numbers are never
//! quantities); graded values add `"confidence"` (`verified`,
//! `supported`, `convention`, `unverified`) and an optional
//! `"tested_by"` record. Every object keeps unknown keys.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::dto::{Map, Num, is_false};

// ───────────────────────────── shared ─────────────────────────────

/// Unit of a length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "LengthUnit"))]
#[serde(rename_all = "snake_case")]
pub enum LengthUnitDto {
    /// Millimetres.
    #[default]
    Mm,
    /// Inches.
    In,
}

/// A length `{ "value", "unit" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Length"))]
pub struct LengthDto {
    /// The number.
    pub value: Num,
    /// Its unit.
    pub unit: LengthUnitDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

impl LengthDto {
    /// A length in millimetres.
    pub fn mm(value: f64) -> LengthDto {
        LengthDto { value: Num(value), unit: LengthUnitDto::Mm, ext: Map::new() }
    }

    /// The length in millimetres.
    pub fn to_mm(&self) -> f64 {
        match self.unit {
            LengthUnitDto::Mm => self.value.0,
            LengthUnitDto::In => self.value.0 * 25.4,
        }
    }
}

/// How far a value can be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Confidence"))]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceDto {
    /// V: a primary source agrees.
    Verified,
    /// S: a credible vendor source agrees, or a calibration was recorded.
    Supported,
    /// C: convention.
    Convention,
    /// U: unverified (the default for a value typed without a grade).
    #[default]
    Unverified,
}

/// Who tested a value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "TestedBy"))]
pub struct TestedByDto {
    /// Person or organisation.
    pub who: String,
    /// ISO date `YYYY-MM-DD`.
    pub date: String,
    /// Tool or machine.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tool: String,
    /// `tear_test`, `pencil_trace`, `kerf_vernier` or free text.
    pub method: String,
    /// Notes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A graded value: a length (`mm`/`in`) or a density (`g/cm3`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Graded"))]
pub struct GradedDto {
    /// The number.
    pub value: Num,
    /// `mm`, `in` or `g/cm3`.
    pub unit: GradedUnitDto,
    /// Grade; `unverified` when absent.
    #[serde(default)]
    pub confidence: ConfidenceDto,
    /// The test that produced the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tested_by: Option<TestedByDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Unit of a graded value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "GradedUnit"))]
pub enum GradedUnitDto {
    /// Millimetres.
    #[serde(rename = "mm")]
    Mm,
    /// Inches.
    #[serde(rename = "in")]
    In,
    /// Grams per cubic centimetre (density).
    #[serde(rename = "g/cm3")]
    GramsPerCm3,
}

impl GradedDto {
    /// A graded length in mm.
    pub fn mm(value: f64, confidence: ConfidenceDto) -> GradedDto {
        GradedDto { value: Num(value), unit: GradedUnitDto::Mm, confidence, tested_by: None, ext: Map::new() }
    }

    /// The value in mm (lengths) or g/cm³ (densities).
    pub fn to_base(&self) -> f64 {
        match self.unit {
            GradedUnitDto::In => self.value.0 * 25.4,
            _ => self.value.0,
        }
    }
}

// ───────────────────────────── material ─────────────────────────────

/// Stock class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "MaterialClass"))]
#[serde(rename_all = "snake_case")]
pub enum MaterialClassDto {
    /// Plastic film.
    Film,
    /// Plastic sheet.
    Sheet,
    /// Rigid board.
    Board,
    /// Adhesive vinyl.
    Vinyl,
    /// Cast metal.
    Metal,
    /// Printed polymer.
    Polymer,
    /// Printed resin.
    Resin,
    /// Textile.
    Fabric,
    /// Paper or card.
    Paper,
}

/// Laser compatibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "LaserPolicy"))]
#[serde(rename_all = "snake_case")]
pub enum LaserPolicyDto {
    /// Lasers and blades.
    #[default]
    Allowed,
    /// Laser only.
    Only,
    /// Never laser (PVC).
    Never,
}

/// Solid printability limits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Printability"))]
pub struct PrintabilityDto {
    /// Minimum wall.
    pub min_wall: LengthDto,
    /// Minimum wire.
    pub min_wire: LengthDto,
    /// Smallest detail.
    pub detail: LengthDto,
    /// Clearance.
    pub clearance: LengthDto,
    /// Shrink in percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shrink_pct: Option<Num>,
    /// Grade of the limits.
    #[serde(default)]
    pub confidence: ConfidenceDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A textile ground.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Fabric"))]
pub struct FabricDto {
    /// Stitches per inch.
    pub count_per_in: Num,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

fn default_k() -> Num {
    Num(0.25)
}

fn is_default_k(k: &Num) -> bool {
    k.0 == 0.25
}

/// The `values` of a Material preset (`id` and `label` are the preset file's `id` and `name`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Material"))]
pub struct MaterialDto {
    /// Stock class.
    pub class: MaterialClassDto,
    /// Thickness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<GradedDto>,
    /// Minimum Bridge width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_bridge: Option<GradedDto>,
    /// Minimum feature / slot / breathing room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_feature: Option<GradedDto>,
    /// Minimum free piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_piece: Option<GradedDto>,
    /// Maximum Bridge length (absent = check off).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bridge_length: Option<GradedDto>,
    /// `k` of `bridge ≥ max(min_bridge, k·width)`, 0..0.5 (default 0.25).
    #[serde(default = "default_k", skip_serializing_if = "is_default_k")]
    pub bridge_k: Num,
    /// Laser kerf.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kerf: Option<GradedDto>,
    /// Laser compatibility (default `allowed`).
    #[serde(default)]
    pub laser: LaserPolicyDto,
    /// Compatible cutter Profile ids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cutters: Vec<String>,
    /// Solid printability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printability: Option<PrintabilityDto>,
    /// Density (`g/cm3`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<GradedDto>,
    /// Chart ground.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fabric: Option<FabricDto>,
    /// Calibrated pencil offset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pencil_offset: Option<GradedDto>,
    /// Hidden from pickers until tested.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    /// Fluent ids of notes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

// ───────────────────────────── profile ─────────────────────────────

/// A Purpose id (`fabrication.purpose` spelling).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Purpose"))]
#[serde(rename_all = "snake_case")]
pub enum PurposeDto {
    /// Screen.
    Screen,
    /// Print.
    Print,
    /// Transfer sheet.
    TransferSheet,
    /// Cut stencil.
    CutStencil,
    /// Laser.
    Laser,
    /// Plotter.
    Plotter,
    /// CNC.
    Cnc,
    /// Solid.
    Solid,
    /// Chart.
    Chart,
}

/// A file type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FileFormat"))]
#[serde(rename_all = "snake_case")]
pub enum FormatDto {
    /// SVG.
    Svg,
    /// PNG.
    Png,
    /// PDF.
    Pdf,
    /// DXF.
    Dxf,
    /// 3MF.
    #[serde(rename = "3mf")]
    ThreeMf,
    /// STL.
    Stl,
    /// OBJ.
    Obj,
    /// JSON.
    Json,
}

/// An operation layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Operation"))]
#[serde(rename_all = "snake_case")]
pub enum OperationDto {
    /// Cut.
    Cut,
    /// Score.
    Score,
    /// Engrave.
    Engrave,
    /// Registration.
    Registration,
}

/// How one operation layer is written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "ProfileLayer"))]
pub struct LayerDto {
    /// The operation.
    pub layer: OperationDto,
    /// SVG label.
    pub label: String,
    /// Stroke `#RRGGBB`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^#[0-9A-Fa-f]{6}$")))]
    pub stroke: Option<String>,
    /// Fill `#RRGGBB`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^#[0-9A-Fa-f]{6}$")))]
    pub fill: Option<String>,
    /// Stroke width (hairline 0.1 mm).
    pub stroke_width: LengthDto,
    /// DXF layer name.
    pub dxf_name: String,
    /// DXF colour index (ACI).
    pub aci: u8,
    /// False for tool layers that never output.
    #[serde(default = "yes")]
    pub output: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

fn yes() -> bool {
    true
}

/// Unit declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "UnitDecl"))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UnitsDto {
    /// SVG in mm with a viewBox.
    SvgMm {
        /// Add the Silhouette 72-DPI note.
        #[serde(default)]
        note_72dpi: bool,
    },
    /// DXF `$INSUNITS = 4`.
    DxfMm,
    /// PDF points.
    PdfPt,
    /// Mesh in mm.
    MeshMm,
}

/// A construct an importer rejects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Construct"))]
#[serde(rename_all = "snake_case")]
pub enum ConstructDto {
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
    /// Gradients.
    Gradient,
    /// `transform`.
    Transform,
    /// `<use>`.
    Use,
    /// `<filter>`.
    Filter,
    /// Stroked lines standing in for outlines.
    StrokeAsGeometry,
    /// `<metadata>` and comments.
    Metadata,
}

/// Path/node limits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Budget"))]
pub struct BudgetDto {
    /// Most top-level paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_paths: Option<u32>,
    /// Most nodes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_nodes: Option<u32>,
    /// Flattening tolerance / first simplify step.
    pub simplify_start: LengthDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A mat or bed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Bed"))]
pub struct BedDto {
    /// Bed id.
    pub id: String,
    /// Display name.
    pub label: String,
    /// Usable width.
    pub width: LengthDto,
    /// Usable height.
    pub height: LengthDto,
    /// Grade of the size.
    #[serde(default)]
    pub confidence: ConfidenceDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Kerf handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "KerfMode"))]
#[serde(rename_all = "snake_case")]
pub enum KerfModeDto {
    /// Knotwork offsets cut contours.
    Baked,
    /// The CAM program does.
    Cam,
    /// No kerf.
    None,
}

/// Cut order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "CutOrder"))]
#[serde(rename_all = "snake_case")]
pub enum CutOrderDto {
    /// Inner first.
    InnerFirst,
    /// Small first.
    SmallFirst,
    /// Scene order.
    AsIs,
}

/// Where registration marks go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "RegistrationOutput"))]
#[serde(rename_all = "snake_case")]
pub enum RegOutputDto {
    /// Cut.
    Cut,
    /// Tool layer.
    ToolLayer,
    /// Omitted.
    Omit,
}

/// DXF dialect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "DxfFlavour"))]
#[serde(rename_all = "snake_case")]
pub enum DxfFlavourDto {
    /// R13, flat.
    R13Flat,
    /// 2000, layered.
    R2000Layered,
}

/// Cutter hard limits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Cutter"))]
pub struct CutterDto {
    /// Thickest stock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_thickness: Option<LengthDto>,
    /// Widest stock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<LengthDto>,
    /// Smallest waste piece.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_piece: Option<LengthDto>,
    /// Roller clearance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<LengthDto>,
    /// Blade exposure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blade_exposure: Option<LengthDto>,
    /// Drives a laser.
    #[serde(default, skip_serializing_if = "is_false")]
    pub laser: bool,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// The `values` of a Profile preset (`id`
/// and `label` are the preset file's `id` and `name`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Profile"))]
pub struct ProfileDto {
    /// Purposes served; the first is the one the Profile implies.
    pub purposes: Vec<PurposeDto>,
    /// Primary file type.
    pub format: FormatDto,
    /// Other accepted file types.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alt_formats: Vec<FormatDto>,
    /// Operation layers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<LayerDto>,
    /// Unit declaration.
    pub units: UnitsDto,
    /// Rejected constructs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forbidden: Vec<ConstructDto>,
    /// Path/node budget.
    pub budget: BudgetDto,
    /// Mat or bed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bed: Option<BedDto>,
    /// Default kerf handling.
    pub kerf: KerfModeDto,
    /// Default cut order.
    pub cut_order: CutOrderDto,
    /// Where registration marks go.
    pub registration: RegOutputDto,
    /// DXF dialect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dxf: Option<DxfFlavourDto>,
    /// Cutter gates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutter: Option<CutterDto>,
    /// Fluent ids of export notes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

// ───────────────────────────── report ─────────────────────────────

/// The Validation-report document: fab's
/// `ValidationReport` with the `format` envelope. Codes, message ids and fix
/// actions are open vocabularies defined by `knotwork-fab`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Report"))]
pub struct ReportDto {
    /// Always `"knot-report"`.
    #[cfg_attr(feature = "schemars", schemars(extend("const" = "knot-report")))]
    pub format: String,
    /// `1.x.y`.
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^1\.[0-9]+\.[0-9]+")))]
    pub format_version: String,
    /// The checked Document (path or label), when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// No errors.
    pub ok: bool,
    /// `--force` let errors through.
    #[serde(default, skip_serializing_if = "is_false")]
    pub forced: bool,
    /// Purpose id.
    pub purpose: String,
    /// Profile id.
    pub profile: String,
    /// Material id.
    #[serde(default)]
    pub material: Option<String>,
    /// Drawn size `[w, h]`, mm.
    pub size_mm: [Num; 2],
    /// Counts.
    pub summary: SummaryDto,
    /// Findings, sorted by severity then code.
    pub issues: Vec<IssueDto>,
    /// Export notes (Fluent ids).
    #[serde(default)]
    pub notes: Vec<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Report counts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "ReportSummary"))]
#[serde(default)]
pub struct SummaryDto {
    /// Errors.
    pub errors: u32,
    /// Warnings.
    pub warnings: u32,
    /// Notes.
    pub notes: u32,
    /// Pages.
    pub pages: u32,
    /// Fits the page, bed or mat.
    pub bed_fit: bool,
    /// Pieces of material.
    pub pieces: u32,
    /// Islands.
    pub islands: u32,
    /// Narrowest Bridge, mm.
    pub min_bridge_mm: Option<Num>,
    /// Smallest feature, mm.
    pub min_feature_mm: Option<Num>,
    /// Output paths.
    pub paths: u32,
    /// Nodes.
    pub nodes: u32,
    /// Open paths on closure layers.
    pub open_paths: u32,
    /// Duplicate segments.
    pub duplicate_segments: u32,
    /// Scale that makes everything legal.
    pub scale_to_legal: Option<Num>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// Severity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Severity"))]
#[serde(rename_all = "snake_case")]
pub enum SeverityDto {
    /// Blocks export unless forced.
    Error,
    /// Never blocks.
    Warning,
    /// Information.
    Note,
}

/// A measured value or limit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Measure"))]
pub struct MeasureDto {
    /// The number.
    pub value: Num,
    /// Unit symbol (`mm`, `mm2`, `paths`, `nodes`, `pages`).
    pub unit: String,
}

/// Where an issue is: `{ "kind": "global" | "point" | "strand" | "crossing" |
/// "page" | "island" | "bridge" | "path" | "layer", … }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Location"))]
pub struct LocationDto {
    /// Location kind (open vocabulary).
    pub kind: String,
    /// Point in mm (`point`, `island`, `bridge`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[Num; 2]>,
    /// Index (`strand`, `crossing`, `island`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// Page number (`page`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// Crossing index (`bridge`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crossing: Option<u32>,
    /// Operation layer (`path`, `layer`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    /// Path index (`path`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// An offered fix.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Fix"))]
pub struct FixDto {
    /// Stable fix id (`scale_to_legal`).
    pub id: String,
    /// Fluent id of the label.
    pub label_id: String,
    /// Label parameters.
    #[serde(default)]
    pub params: Map,
    /// Applicable without further input.
    #[serde(default)]
    pub auto: bool,
    /// The action: `{ "action": "<snake_case name>", …fields }`.
    pub action: FixActionDto,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// A fix action, tagged by `action` (open vocabulary defined by `knotwork-fab`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "FixAction"))]
pub struct FixActionDto {
    /// Action name.
    pub action: String,
    /// The action's fields.
    #[serde(flatten)]
    pub fields: Map,
}

/// One finding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Issue"))]
pub struct IssueDto {
    /// Check code: `C01`…`C15`, `S03`…`S12`, `T01`, `N01`, `M01`, `K01` (open).
    #[cfg_attr(feature = "schemars", schemars(regex(pattern = r"^[A-Z][0-9]{2}$")))]
    pub code: String,
    /// Severity.
    pub severity: SeverityDto,
    /// Fluent message id (`fab-c01-island`).
    pub message_id: String,
    /// Message parameters (numbers, `{ value, unit }` quantities, text).
    #[serde(default)]
    pub params: Map,
    /// Where.
    pub location: LocationDto,
    /// Measured value.
    #[serde(default)]
    pub measured: Option<MeasureDto>,
    /// Limit compared with.
    #[serde(default)]
    pub limit: Option<MeasureDto>,
    /// Fixes, best first.
    #[serde(default)]
    pub fixes: Vec<FixDto>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}

/// The `format` of a report.
pub const REPORT_FORMAT: &str = "knot-report";
/// The `format_version` this build writes.
pub const REPORT_FORMAT_VERSION: &str = "1.0.0";

// ───────────────────────────── tool ─────────────────────────────

/// Kind of a tool preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "ToolKind"))]
#[serde(rename_all = "snake_case")]
pub enum ToolKindDto {
    /// Leather swivel knife.
    SwivelKnife,
    /// Leather beveller.
    Beveller,
    /// Woodcarving V-tool.
    VTool,
    /// Woodcarving gouge.
    Gouge,
    /// Chip-carving knife.
    ChipKnife,
    /// Pyrography pen.
    PyrographyPen,
    /// CNC V-bit.
    VBit,
    /// Anything else.
    Other,
}

/// The `values` of a Tool preset (`*.tool.json`, kind `tool`):
/// the limits a hand or machine tool puts on a Design. `id` and
/// `label` are the preset file's `id` and `name`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(rename = "Tool"))]
pub struct ToolDto {
    /// Kind.
    pub kind: ToolKindDto,
    /// Cutting width (V-tool or gouge width, blade, nib).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<LengthDto>,
    /// Included angle of a V-tool or V-bit, degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle_deg: Option<Num>,
    /// Narrowest Ribbon (Width) the tool can work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_width: Option<GradedDto>,
    /// Narrowest Gap (space between parallel cuts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_gap: Option<GradedDto>,
    /// Tightest inside radius of a ribbon edge it follows cleanly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_radius: Option<GradedDto>,
    /// Fluent ids of notes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Preserved unknown keys.
    #[serde(flatten)]
    pub ext: Map,
}
