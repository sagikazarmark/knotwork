//! Conversions between `knotwork-format`'s preset/report DTOs and `knotwork-fab`'s
//! domain types. This integration crate keeps fab and format independent.
//!
//! The `*_to_preset` functions destructure the fab types exhaustively, so a
//! new fab setting without a DTO field fails to compile here.
//!
//! The fab → DTO direction is exercised by that test (and is what the app
//! uses to write a calibrated Material); the binary itself only reads presets.
#![cfg_attr(not(test), allow(dead_code))]

use std::borrow::Cow;

use knotwork_fab::{
    Bed, Budget, Confidence, Construct, CutOrder, CutterLimits, DxfFlavour, Fabric, Format, Graded, KerfMode,
    LaserPolicy, LayerSpec, Material, MaterialClass, Printability, Profile, Protocol, Purpose, RegOutput, TestedBy,
    UnitDecl, ValidationReport,
};
use knotwork_format::fab::{
    BedDto, BudgetDto, ConfidenceDto, ConstructDto, CutOrderDto, CutterDto, DxfFlavourDto, FabricDto, FormatDto,
    GradedDto, GradedUnitDto, KerfModeDto, LaserPolicyDto, LayerDto, LengthDto, MaterialClassDto, OperationDto,
    PrintabilityDto, PurposeDto, REPORT_FORMAT, REPORT_FORMAT_VERSION, RegOutputDto, ReportDto, TestedByDto, UnitsDto,
};
use knotwork_format::presets::Preset;
use knotwork_format::{MaterialDto, ProfileDto};
use knotwork_geom::{Layer, Rgb};
use serde_json::{Map, Value};

/// Version stamped on the bundled Material/Profile presets.
pub const BUNDLED_PRESET_VERSION: &str = "1.0.0";

fn s(c: &str) -> String {
    c.to_string()
}

fn num(v: f64) -> knotwork_format::dto::Num {
    knotwork_format::dto::Num(v)
}

// ───────────────────────────── enums ─────────────────────────────

/// Purpose → its id spelling.
pub fn purpose_dto(p: Purpose) -> PurposeDto {
    match p {
        Purpose::Screen => PurposeDto::Screen,
        Purpose::Print => PurposeDto::Print,
        Purpose::TransferSheet => PurposeDto::TransferSheet,
        Purpose::CutStencil => PurposeDto::CutStencil,
        Purpose::Laser => PurposeDto::Laser,
        Purpose::Plotter => PurposeDto::Plotter,
        Purpose::Cnc => PurposeDto::Cnc,
        Purpose::Solid => PurposeDto::Solid,
        Purpose::Chart => PurposeDto::Chart,
    }
}

fn purpose(p: PurposeDto) -> Purpose {
    match p {
        PurposeDto::Screen => Purpose::Screen,
        PurposeDto::Print => Purpose::Print,
        PurposeDto::TransferSheet => Purpose::TransferSheet,
        PurposeDto::CutStencil => Purpose::CutStencil,
        PurposeDto::Laser => Purpose::Laser,
        PurposeDto::Plotter => Purpose::Plotter,
        PurposeDto::Cnc => Purpose::Cnc,
        PurposeDto::Solid => Purpose::Solid,
        PurposeDto::Chart => Purpose::Chart,
    }
}

/// The report/Document spelling of a Purpose (`cut_stencil`).
pub fn purpose_id(p: Purpose) -> &'static str {
    match p {
        Purpose::Screen => "screen",
        Purpose::Print => "print",
        Purpose::TransferSheet => "transfer_sheet",
        Purpose::CutStencil => "cut_stencil",
        Purpose::Laser => "laser",
        Purpose::Plotter => "plotter",
        Purpose::Cnc => "cnc",
        Purpose::Solid => "solid",
        Purpose::Chart => "chart",
    }
}

/// Parses the report/Document spelling of a Purpose.
pub fn purpose_from_id(s: &str) -> Option<Purpose> {
    [
        Purpose::Screen,
        Purpose::Print,
        Purpose::TransferSheet,
        Purpose::CutStencil,
        Purpose::Laser,
        Purpose::Plotter,
        Purpose::Cnc,
        Purpose::Solid,
        Purpose::Chart,
    ]
    .into_iter()
    .find(|p| purpose_id(*p) == s)
}

fn format_dto(f: Format) -> FormatDto {
    match f {
        Format::Svg => FormatDto::Svg,
        Format::Png => FormatDto::Png,
        Format::Pdf => FormatDto::Pdf,
        Format::Dxf => FormatDto::Dxf,
        Format::ThreeMf => FormatDto::ThreeMf,
        Format::Stl => FormatDto::Stl,
        Format::Obj => FormatDto::Obj,
        Format::Json => FormatDto::Json,
    }
}

fn format(f: FormatDto) -> Format {
    match f {
        FormatDto::Svg => Format::Svg,
        FormatDto::Png => Format::Png,
        FormatDto::Pdf => Format::Pdf,
        FormatDto::Dxf => Format::Dxf,
        FormatDto::ThreeMf => Format::ThreeMf,
        FormatDto::Stl => Format::Stl,
        FormatDto::Obj => Format::Obj,
        FormatDto::Json => Format::Json,
    }
}

fn confidence_dto(c: Confidence) -> ConfidenceDto {
    match c {
        Confidence::Verified => ConfidenceDto::Verified,
        Confidence::Supported => ConfidenceDto::Supported,
        Confidence::Convention => ConfidenceDto::Convention,
        Confidence::Unverified => ConfidenceDto::Unverified,
    }
}

fn confidence(c: ConfidenceDto) -> Confidence {
    match c {
        ConfidenceDto::Verified => Confidence::Verified,
        ConfidenceDto::Supported => Confidence::Supported,
        ConfidenceDto::Convention => Confidence::Convention,
        ConfidenceDto::Unverified => Confidence::Unverified,
    }
}

fn class_dto(c: MaterialClass) -> MaterialClassDto {
    match c {
        MaterialClass::Film => MaterialClassDto::Film,
        MaterialClass::Sheet => MaterialClassDto::Sheet,
        MaterialClass::Board => MaterialClassDto::Board,
        MaterialClass::Vinyl => MaterialClassDto::Vinyl,
        MaterialClass::Metal => MaterialClassDto::Metal,
        MaterialClass::Polymer => MaterialClassDto::Polymer,
        MaterialClass::Resin => MaterialClassDto::Resin,
        MaterialClass::Fabric => MaterialClassDto::Fabric,
        MaterialClass::Paper => MaterialClassDto::Paper,
    }
}

fn class(c: MaterialClassDto) -> MaterialClass {
    match c {
        MaterialClassDto::Film => MaterialClass::Film,
        MaterialClassDto::Sheet => MaterialClass::Sheet,
        MaterialClassDto::Board => MaterialClass::Board,
        MaterialClassDto::Vinyl => MaterialClass::Vinyl,
        MaterialClassDto::Metal => MaterialClass::Metal,
        MaterialClassDto::Polymer => MaterialClass::Polymer,
        MaterialClassDto::Resin => MaterialClass::Resin,
        MaterialClassDto::Fabric => MaterialClass::Fabric,
        MaterialClassDto::Paper => MaterialClass::Paper,
    }
}

fn laser_dto(l: LaserPolicy) -> LaserPolicyDto {
    match l {
        LaserPolicy::Allowed => LaserPolicyDto::Allowed,
        LaserPolicy::Only => LaserPolicyDto::Only,
        LaserPolicy::Never => LaserPolicyDto::Never,
    }
}

fn laser(l: LaserPolicyDto) -> LaserPolicy {
    match l {
        LaserPolicyDto::Allowed => LaserPolicy::Allowed,
        LaserPolicyDto::Only => LaserPolicy::Only,
        LaserPolicyDto::Never => LaserPolicy::Never,
    }
}

fn op_dto(l: Layer) -> Result<OperationDto, String> {
    Ok(match l {
        Layer::Cut => OperationDto::Cut,
        Layer::Score => OperationDto::Score,
        Layer::Engrave => OperationDto::Engrave,
        Layer::Registration => OperationDto::Registration,
        other => return Err(format!("layer {other:?} is not an operation")),
    })
}

fn op(o: OperationDto) -> Layer {
    match o {
        OperationDto::Cut => Layer::Cut,
        OperationDto::Score => Layer::Score,
        OperationDto::Engrave => Layer::Engrave,
        OperationDto::Registration => Layer::Registration,
    }
}

fn construct_dto(c: Construct) -> ConstructDto {
    match c {
        Construct::Clip => ConstructDto::Clip,
        Construct::Mask => ConstructDto::Mask,
        Construct::Pattern => ConstructDto::Pattern,
        Construct::Text => ConstructDto::Text,
        Construct::Image => ConstructDto::Image,
        Construct::Gradient => ConstructDto::Gradient,
        Construct::Transform => ConstructDto::Transform,
        Construct::Use => ConstructDto::Use,
        Construct::Filter => ConstructDto::Filter,
        Construct::StrokeAsGeometry => ConstructDto::StrokeAsGeometry,
        Construct::Metadata => ConstructDto::Metadata,
    }
}

fn construct(c: ConstructDto) -> Construct {
    match c {
        ConstructDto::Clip => Construct::Clip,
        ConstructDto::Mask => Construct::Mask,
        ConstructDto::Pattern => Construct::Pattern,
        ConstructDto::Text => Construct::Text,
        ConstructDto::Image => Construct::Image,
        ConstructDto::Gradient => Construct::Gradient,
        ConstructDto::Transform => Construct::Transform,
        ConstructDto::Use => Construct::Use,
        ConstructDto::Filter => Construct::Filter,
        ConstructDto::StrokeAsGeometry => Construct::StrokeAsGeometry,
        ConstructDto::Metadata => Construct::Metadata,
    }
}

fn units_dto(u: UnitDecl) -> UnitsDto {
    match u {
        UnitDecl::SvgMm { note_72dpi } => UnitsDto::SvgMm { note_72dpi },
        UnitDecl::DxfMm => UnitsDto::DxfMm,
        UnitDecl::PdfPt => UnitsDto::PdfPt,
        UnitDecl::MeshMm => UnitsDto::MeshMm,
    }
}

fn units(u: UnitsDto) -> UnitDecl {
    match u {
        UnitsDto::SvgMm { note_72dpi } => UnitDecl::SvgMm { note_72dpi },
        UnitsDto::DxfMm => UnitDecl::DxfMm,
        UnitsDto::PdfPt => UnitDecl::PdfPt,
        UnitsDto::MeshMm => UnitDecl::MeshMm,
    }
}

fn kerf_dto(k: KerfMode) -> KerfModeDto {
    match k {
        KerfMode::Baked => KerfModeDto::Baked,
        KerfMode::Cam => KerfModeDto::Cam,
        KerfMode::None => KerfModeDto::None,
    }
}

fn kerf(k: KerfModeDto) -> KerfMode {
    match k {
        KerfModeDto::Baked => KerfMode::Baked,
        KerfModeDto::Cam => KerfMode::Cam,
        KerfModeDto::None => KerfMode::None,
    }
}

fn cut_order_dto(c: CutOrder) -> CutOrderDto {
    match c {
        CutOrder::InnerFirst => CutOrderDto::InnerFirst,
        CutOrder::SmallFirst => CutOrderDto::SmallFirst,
        CutOrder::AsIs => CutOrderDto::AsIs,
    }
}

fn cut_order(c: CutOrderDto) -> CutOrder {
    match c {
        CutOrderDto::InnerFirst => CutOrder::InnerFirst,
        CutOrderDto::SmallFirst => CutOrder::SmallFirst,
        CutOrderDto::AsIs => CutOrder::AsIs,
    }
}

fn reg_dto(r: RegOutput) -> RegOutputDto {
    match r {
        RegOutput::Cut => RegOutputDto::Cut,
        RegOutput::ToolLayer => RegOutputDto::ToolLayer,
        RegOutput::Omit => RegOutputDto::Omit,
    }
}

fn reg(r: RegOutputDto) -> RegOutput {
    match r {
        RegOutputDto::Cut => RegOutput::Cut,
        RegOutputDto::ToolLayer => RegOutput::ToolLayer,
        RegOutputDto::Omit => RegOutput::Omit,
    }
}

fn dxf_dto(d: DxfFlavour) -> DxfFlavourDto {
    match d {
        DxfFlavour::R13Flat => DxfFlavourDto::R13Flat,
        DxfFlavour::R2000Layered => DxfFlavourDto::R2000Layered,
    }
}

fn dxf(d: DxfFlavourDto) -> DxfFlavour {
    match d {
        DxfFlavourDto::R13Flat => DxfFlavour::R13Flat,
        DxfFlavourDto::R2000Layered => DxfFlavour::R2000Layered,
    }
}

// ───────────────────────────── values ─────────────────────────────

fn tested_dto(t: &TestedBy) -> TestedByDto {
    let TestedBy { who, date, tool, method, notes } = t;
    TestedByDto {
        who: who.clone(),
        date: date.clone(),
        tool: tool.clone(),
        method: method.as_str().to_string(),
        notes: notes.clone(),
        ext: Map::new(),
    }
}

fn tested(t: &TestedByDto) -> TestedBy {
    TestedBy {
        who: t.who.clone(),
        date: t.date.clone(),
        tool: t.tool.clone(),
        method: Protocol::parse(&t.method),
        notes: t.notes.clone(),
    }
}

pub(crate) fn graded_dto(g: &Option<Graded<f64>>, unit: GradedUnitDto) -> Option<GradedDto> {
    g.as_ref().map(|g| {
        let Graded { value, confidence, tested_by } = g;
        GradedDto {
            value: num(*value),
            unit,
            confidence: confidence_dto(*confidence),
            tested_by: tested_by.as_ref().map(tested_dto),
            ext: Map::new(),
        }
    })
}

pub(crate) fn graded(g: &Option<GradedDto>, what: &str, density: bool) -> Result<Option<Graded<f64>>, String> {
    let Some(g) = g else { return Ok(None) };
    let ok_unit = if density { g.unit == GradedUnitDto::GramsPerCm3 } else { g.unit != GradedUnitDto::GramsPerCm3 };
    if !ok_unit {
        return Err(format!("{what}: wrong unit"));
    }
    let v = g.to_base();
    if !v.is_finite() || v < 0.0 {
        return Err(format!("{what}: {v} is not a non-negative number"));
    }
    Ok(Some(Graded { value: v, confidence: confidence(g.confidence), tested_by: g.tested_by.as_ref().map(tested) }))
}

pub(crate) fn len_dto(v: f64) -> LengthDto {
    LengthDto::mm(v)
}

pub(crate) fn len(l: &LengthDto, what: &str) -> Result<f64, String> {
    let v = l.to_mm();
    if v.is_finite() && v >= 0.0 { Ok(v) } else { Err(format!("{what}: {v} is not a non-negative length")) }
}

fn opt_len(l: &Option<LengthDto>, what: &str) -> Result<Option<f64>, String> {
    l.as_ref().map(|l| len(l, what)).transpose()
}

fn hex(c: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

fn rgb(s: &Option<String>, what: &str) -> Result<Option<Rgb>, String> {
    s.as_deref().map(|h| Rgb::parse_hex(h).ok_or_else(|| format!("{what}: bad colour {h:?}"))).transpose()
}

pub(crate) fn strings(v: &[Cow<'static, str>]) -> Vec<String> {
    v.iter().map(|c| s(c)).collect()
}

pub(crate) fn cows(v: &[String]) -> Cow<'static, [Cow<'static, str>]> {
    Cow::Owned(v.iter().map(|x| Cow::Owned(x.clone())).collect())
}

// ───────────────────────────── material ─────────────────────────────

/// A fab Material as a preset (id/label → file id/name).
pub fn material_to_preset(m: &Material) -> Preset<MaterialDto> {
    let Material {
        id,
        label,
        class,
        thickness_mm,
        min_bridge_mm,
        min_feature_mm,
        min_piece_mm,
        max_bridge_length_mm,
        bridge_k,
        kerf_mm,
        laser,
        cutters,
        printability,
        density_g_cm3,
        fabric,
        pencil_offset_mm,
        hidden,
        notes,
    } = m;
    let mm = GradedUnitDto::Mm;
    let values = MaterialDto {
        class: class_dto(*class),
        thickness: graded_dto(thickness_mm, mm),
        min_bridge: graded_dto(min_bridge_mm, mm),
        min_feature: graded_dto(min_feature_mm, mm),
        min_piece: graded_dto(min_piece_mm, mm),
        max_bridge_length: graded_dto(max_bridge_length_mm, mm),
        bridge_k: num(*bridge_k),
        kerf: graded_dto(kerf_mm, mm),
        laser: laser_dto(*laser),
        cutters: strings(cutters),
        printability: printability.as_ref().map(|p| {
            let Printability { min_wall_mm, min_wire_mm, detail_mm, clearance_mm, shrink_pct, confidence } = p;
            PrintabilityDto {
                min_wall: len_dto(*min_wall_mm),
                min_wire: len_dto(*min_wire_mm),
                detail: len_dto(*detail_mm),
                clearance: len_dto(*clearance_mm),
                shrink_pct: shrink_pct.map(num),
                confidence: confidence_dto(*confidence),
                ext: Map::new(),
            }
        }),
        density: graded_dto(density_g_cm3, GradedUnitDto::GramsPerCm3),
        fabric: fabric.as_ref().map(|f| {
            let Fabric { count_per_in } = f;
            FabricDto { count_per_in: num(*count_per_in), ext: Map::new() }
        }),
        pencil_offset: graded_dto(pencil_offset_mm, mm),
        hidden: *hidden,
        notes: strings(notes),
        ext: Map::new(),
    };
    Preset {
        id: s(id),
        name: s(label),
        version: BUNDLED_PRESET_VERSION.into(),
        description: None,
        author: None,
        licence: Some("CC0-1.0".into()),
        tested_by: Vec::new(),
        values,
        ext: Map::new(),
        values_ext: Default::default(),
    }
}

/// A Material preset as a fab Material (validating ranges).
pub fn material_from_preset(p: &Preset<MaterialDto>) -> Result<Material, String> {
    let v = &p.values;
    let k = v.bridge_k.0;
    if !(0.0..=0.5).contains(&k) {
        return Err(format!("bridge_k {k} is outside 0..0.5"));
    }
    Ok(Material {
        id: Cow::Owned(p.id.clone()),
        label: Cow::Owned(p.name.clone()),
        class: class(v.class),
        thickness_mm: graded(&v.thickness, "thickness", false)?,
        min_bridge_mm: graded(&v.min_bridge, "min_bridge", false)?,
        min_feature_mm: graded(&v.min_feature, "min_feature", false)?,
        min_piece_mm: graded(&v.min_piece, "min_piece", false)?,
        max_bridge_length_mm: graded(&v.max_bridge_length, "max_bridge_length", false)?,
        bridge_k: k,
        kerf_mm: graded(&v.kerf, "kerf", false)?,
        laser: laser(v.laser),
        cutters: cows(&v.cutters),
        printability: v
            .printability
            .as_ref()
            .map(|p| -> Result<Printability, String> {
                Ok(Printability {
                    min_wall_mm: len(&p.min_wall, "min_wall")?,
                    min_wire_mm: len(&p.min_wire, "min_wire")?,
                    detail_mm: len(&p.detail, "detail")?,
                    clearance_mm: len(&p.clearance, "clearance")?,
                    shrink_pct: p
                        .shrink_pct
                        .map(|n| {
                            if n.0.is_finite() && (0.0..100.0).contains(&n.0) {
                                Ok(n.0)
                            } else {
                                Err("shrink_pct must be finite and in 0..100".to_string())
                            }
                        })
                        .transpose()?,
                    confidence: confidence(p.confidence),
                })
            })
            .transpose()?,
        density_g_cm3: graded(&v.density, "density", true)?,
        fabric: v
            .fabric
            .as_ref()
            .map(|f| {
                if f.count_per_in.0.is_finite() && f.count_per_in.0 > 0.0 {
                    Ok(Fabric { count_per_in: f.count_per_in.0 })
                } else {
                    Err("fabric.count_per_in must be > 0".to_string())
                }
            })
            .transpose()?,
        pencil_offset_mm: graded(&v.pencil_offset, "pencil_offset", false)?,
        hidden: v.hidden,
        notes: cows(&v.notes),
    })
}

// ───────────────────────────── profile ─────────────────────────────

fn bed_dto(b: &Bed) -> BedDto {
    let Bed { id, label, w_mm, h_mm, confidence } = b;
    BedDto {
        id: s(id),
        label: s(label),
        width: len_dto(*w_mm),
        height: len_dto(*h_mm),
        confidence: confidence_dto(*confidence),
        ext: Map::new(),
    }
}

/// A bed DTO as a fab Bed.
pub fn bed_from_dto(b: &BedDto) -> Result<Bed, String> {
    Ok(Bed {
        id: Cow::Owned(b.id.clone()),
        label: Cow::Owned(b.label.clone()),
        w_mm: len(&b.width, "bed.width")?,
        h_mm: len(&b.height, "bed.height")?,
        confidence: confidence(b.confidence),
    })
}

/// A fab Profile as a preset.
pub fn profile_to_preset(p: &Profile) -> Result<Preset<ProfileDto>, String> {
    let Profile {
        id,
        label,
        purposes,
        format,
        alt_formats,
        layers,
        units,
        forbidden,
        budget,
        bed,
        kerf_default,
        cut_order,
        registration_output,
        dxf,
        cutter,
        notes,
    } = p;
    let layers = layers
        .iter()
        .map(|l| {
            let LayerSpec { layer, label, stroke, fill, stroke_width_mm, dxf_name, aci, output } = l;
            Ok(LayerDto {
                layer: op_dto(*layer)?,
                label: s(label),
                stroke: stroke.map(hex),
                fill: fill.map(hex),
                stroke_width: len_dto(*stroke_width_mm),
                dxf_name: s(dxf_name),
                aci: *aci,
                output: *output,
                ext: Map::new(),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let Budget { max_paths, max_nodes, simplify_start_mm } = budget;
    let values = ProfileDto {
        purposes: purposes.iter().map(|p| purpose_dto(*p)).collect(),
        format: format_dto(*format),
        alt_formats: alt_formats.iter().map(|f| format_dto(*f)).collect(),
        layers,
        units: units_dto(*units),
        forbidden: forbidden.iter().map(construct_dto).collect(),
        budget: BudgetDto {
            max_paths: *max_paths,
            max_nodes: *max_nodes,
            simplify_start: len_dto(*simplify_start_mm),
            ext: Map::new(),
        },
        bed: bed.as_ref().map(bed_dto),
        kerf: kerf_dto(*kerf_default),
        cut_order: cut_order_dto(*cut_order),
        registration: reg_dto(*registration_output),
        dxf: dxf.map(dxf_dto),
        cutter: cutter.map(|c| {
            let CutterLimits { max_thickness_mm, max_width_mm, min_piece_mm, clearance_mm, blade_exposure_mm, laser } =
                c;
            CutterDto {
                max_thickness: max_thickness_mm.map(len_dto),
                max_width: max_width_mm.map(len_dto),
                min_piece: min_piece_mm.map(len_dto),
                clearance: clearance_mm.map(len_dto),
                blade_exposure: blade_exposure_mm.map(len_dto),
                laser,
                ext: Map::new(),
            }
        }),
        notes: strings(notes),
        ext: Map::new(),
    };
    Ok(Preset {
        id: s(id),
        name: s(label),
        version: BUNDLED_PRESET_VERSION.into(),
        description: None,
        author: None,
        licence: Some("CC0-1.0".into()),
        tested_by: Vec::new(),
        values,
        ext: Map::new(),
        values_ext: Default::default(),
    })
}

/// A Profile preset as a fab Profile (validating ranges and colours).
pub fn profile_from_preset(p: &Preset<ProfileDto>) -> Result<Profile, String> {
    let v = &p.values;
    if v.purposes.is_empty() {
        return Err("a Profile serves at least one Purpose".into());
    }
    let layers = v
        .layers
        .iter()
        .map(|l| {
            Ok(LayerSpec {
                layer: op(l.layer),
                label: Cow::Owned(l.label.clone()),
                stroke: rgb(&l.stroke, "stroke")?,
                fill: rgb(&l.fill, "fill")?,
                stroke_width_mm: len(&l.stroke_width, "stroke_width")?,
                dxf_name: Cow::Owned(l.dxf_name.clone()),
                aci: l.aci,
                output: l.output,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let simplify = len(&v.budget.simplify_start, "budget.simplify_start")?;
    Ok(Profile {
        id: Cow::Owned(p.id.clone()),
        label: Cow::Owned(p.name.clone()),
        purposes: Cow::Owned(v.purposes.iter().map(|p| purpose(*p)).collect()),
        format: format(v.format),
        alt_formats: Cow::Owned(v.alt_formats.iter().map(|f| format(*f)).collect()),
        layers: Cow::Owned(layers),
        units: units(v.units),
        forbidden: v.forbidden.iter().map(|c| construct(*c)).collect(),
        budget: Budget { max_paths: v.budget.max_paths, max_nodes: v.budget.max_nodes, simplify_start_mm: simplify },
        bed: v.bed.as_ref().map(bed_from_dto).transpose()?,
        kerf_default: kerf(v.kerf),
        cut_order: cut_order(v.cut_order),
        registration_output: reg(v.registration),
        dxf: v.dxf.map(dxf),
        cutter: v
            .cutter
            .as_ref()
            .map(|c| -> Result<CutterLimits, String> {
                Ok(CutterLimits {
                    max_thickness_mm: opt_len(&c.max_thickness, "cutter.max_thickness")?,
                    max_width_mm: opt_len(&c.max_width, "cutter.max_width")?,
                    min_piece_mm: opt_len(&c.min_piece, "cutter.min_piece")?,
                    clearance_mm: opt_len(&c.clearance, "cutter.clearance")?,
                    blade_exposure_mm: opt_len(&c.blade_exposure, "cutter.blade_exposure")?,
                    laser: c.laser,
                })
            })
            .transpose()?,
        notes: cows(&v.notes),
    })
}

// ───────────────────────────── report ─────────────────────────────

/// A fab report as the `knot-report` 1.0.0 document: fab's
/// serialisation plus the `format`, `format_version`, `document`, `ok` and
/// `forced` envelope keys, round-tripped through [`ReportDto`] so the output
/// always matches `knotwork schema report`.
pub fn report_json(r: &ValidationReport, document: Option<&str>, forced: bool) -> Result<Value, String> {
    let fab = serde_json::to_value(r).map_err(|e| e.to_string())?;
    let Value::Object(fields) = fab else { return Err("report is not an object".into()) };
    let mut m = Map::new();
    m.insert("format".into(), Value::from(REPORT_FORMAT));
    m.insert("format_version".into(), Value::from(REPORT_FORMAT_VERSION));
    if let Some(d) = document {
        m.insert("document".into(), Value::from(d));
    }
    m.insert("ok".into(), Value::from(r.ok()));
    m.insert("forced".into(), Value::from(forced));
    m.extend(fields);
    let dto: ReportDto = serde_json::from_value(Value::Object(m)).map_err(|e| format!("report shape: {e}"))?;
    serde_json::to_value(&dto).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    //! S4 conformance: every fab setting has a DTO field, and the bundled
    //! preset files in `knotwork-format` carry exactly fab's shipped values.
    //! `KNOTWORK_BLESS=1 cargo test -p knotwork-presets fabconv` rewrites the files.

    use std::path::PathBuf;

    use knotwork_fab::{shipped_materials, shipped_profiles};
    use knotwork_format::presets::{
        BUNDLED_MATERIAL_FILES, BUNDLED_PROFILE_FILES, bundled_materials, bundled_profiles, write_material,
        write_profile,
    };

    use super::*;

    fn bless() -> bool {
        std::env::var_os("KNOTWORK_BLESS").is_some_and(|v| v == "1")
    }

    fn presets_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../format/presets")
    }

    #[test]
    fn every_fab_setting_round_trips_through_its_dto() {
        for m in shipped_materials() {
            let p = material_to_preset(m);
            assert_eq!(&material_from_preset(&p).unwrap(), m, "{}", m.id);
            // Through JSON too.
            let bytes = write_material(&p).unwrap();
            let back = knotwork_format::presets::parse_material(&bytes).unwrap();
            assert_eq!(&material_from_preset(&back).unwrap(), m, "{}", m.id);
        }
        for pr in shipped_profiles() {
            let p = profile_to_preset(pr).unwrap();
            assert_eq!(&profile_from_preset(&p).unwrap(), pr, "{}", pr.id);
            let bytes = write_profile(&p).unwrap();
            let back = knotwork_format::presets::parse_profile(&bytes).unwrap();
            assert_eq!(&profile_from_preset(&back).unwrap(), pr, "{}", pr.id);
        }
    }

    #[test]
    fn bundled_files_equal_shipped_values() {
        let dir = presets_dir();
        let mut materials = Vec::new();
        for m in shipped_materials() {
            let name = format!("{}.material.json", m.id);
            let text = String::from_utf8(write_material(&material_to_preset(m)).unwrap()).unwrap();
            if bless() {
                std::fs::write(dir.join(&name), &text).unwrap();
            }
            materials.push((name, text));
        }
        let mut profiles = Vec::new();
        for p in shipped_profiles() {
            let name = format!("{}.profile.json", p.id);
            let text = String::from_utf8(write_profile(&profile_to_preset(p).unwrap()).unwrap()).unwrap();
            if bless() {
                std::fs::write(dir.join(&name), &text).unwrap();
            }
            profiles.push((name, text));
        }
        if bless() {
            for (n, _) in materials.iter().chain(&profiles) {
                println!("    (\"{n}\", include_str!(\"../presets/{n}\")),");
            }
            return;
        }
        // Same files, same order, same bytes.
        let bundled: Vec<(String, String)> =
            BUNDLED_MATERIAL_FILES.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
        assert_eq!(
            bundled, materials,
            "bundled Material files differ from knotwork_fab::shipped_materials (KNOTWORK_BLESS=1)"
        );
        let bundled: Vec<(String, String)> =
            BUNDLED_PROFILE_FILES.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
        assert_eq!(
            bundled, profiles,
            "bundled Profile files differ from knotwork_fab::shipped_profiles (KNOTWORK_BLESS=1)"
        );
        // And they parse back to the shipped values.
        for (p, m) in bundled_materials().iter().zip(shipped_materials()) {
            assert_eq!(&material_from_preset(p).unwrap(), m);
        }
        for (p, pr) in bundled_profiles().iter().zip(shipped_profiles()) {
            assert_eq!(&profile_from_preset(p).unwrap(), pr);
        }
    }
}
