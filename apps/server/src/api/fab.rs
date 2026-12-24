//! [`validate`] and [`export`]: a Document checked and emitted for a
//! Purpose, Profile and Material through `knotwork_fab` (`knotwork check`, and
//! `knotwork render` for the fabrication Purposes).

use knotwork_fab::{
    ExportSettings, Format, LaserSpec, Material, Orientation, Paper, PrintSpec, Profile, Purpose, StencilSpec,
    ValidationReport, default_profile, shipped_material, shipped_profile,
};
use knotwork_format::Document;
use knotwork_format::fab::{REPORT_FORMAT, REPORT_FORMAT_VERSION, ReportDto};
use knotwork_geom::{GeometryMode, LayoutOptions, Quantity, Scene, layout};
use serde_json::{Map, Value, json};

use super::error::{self, Error, Result};
use super::input::load;

const PURPOSES: &[(Purpose, &str)] = &[
    (Purpose::Screen, "screen"),
    (Purpose::Print, "print"),
    (Purpose::TransferSheet, "transfer_sheet"),
    (Purpose::CutStencil, "cut_stencil"),
    (Purpose::Laser, "laser"),
    (Purpose::Plotter, "plotter"),
    (Purpose::Cnc, "cnc"),
    (Purpose::Solid, "solid"),
    (Purpose::Chart, "chart"),
];

/// The report spelling of a Purpose (`cut_stencil`, `transfer_sheet`, …).
pub fn purpose_id(p: Purpose) -> &'static str {
    PURPOSES.iter().find(|(q, _)| *q == p).map_or("screen", |(_, id)| id)
}

/// Parses a Purpose: the report spelling, or the CLI's `stencil` and
/// `transfer`.
pub fn parse_purpose(s: &str) -> Result<Purpose> {
    let s = match s {
        "stencil" => "cut_stencil",
        "transfer" => "transfer_sheet",
        s => s,
    };
    PURPOSES.iter().find(|(_, id)| *id == s).map(|(p, _)| *p).ok_or_else(|| {
        Error::usage(
            "bad_purpose",
            format!(
                "unknown Purpose {s:?} (screen, print, transfer_sheet, cut_stencil, laser, plotter, cnc, solid, chart)"
            ),
        )
    })
}

fn parse_format(s: &str) -> Result<Format> {
    Ok(match s.to_ascii_lowercase().as_str() {
        "svg" => Format::Svg,
        "png" => Format::Png,
        "pdf" => Format::Pdf,
        "dxf" => Format::Dxf,
        "3mf" => Format::ThreeMf,
        "stl" => Format::Stl,
        "obj" => Format::Obj,
        "json" => Format::Json,
        other => {
            return Err(Error::usage(
                "bad_format",
                format!("unknown format {other:?} (svg, png, pdf, dxf, 3mf, stl, obj or json)"),
            ));
        }
    })
}

/// A shipped Material by id (`pet_190`, `birch_ply_3`, …).
pub fn material_of(id: &str) -> Result<Material> {
    shipped_material(id).cloned().ok_or_else(|| {
        Error::usage("unknown_material", format!("no shipped Material {id:?}")).with_details(json!({ "id": id }))
    })
}

fn profile_of(id: &str) -> Result<Profile> {
    shipped_profile(id).cloned().ok_or_else(|| {
        Error::usage("unknown_profile", format!("no shipped Profile {id:?}")).with_details(json!({ "id": id }))
    })
}

/// Fabrication settings of [`validate`] and [`export`].
#[derive(Clone, Debug, Default)]
pub struct FabOptions {
    /// File type: `svg`, `png`, `pdf`, `dxf`, `3mf`, `stl`, `obj` (default:
    /// the Profile's primary format).
    pub format: Option<String>,
    /// Emit even when the Validation report has errors.
    pub force: bool,
    /// Overrides the Style's cell pitch, mm.
    pub cell_mm: Option<f64>,
    /// Print and Transfer sheet: paper (`A4` default, `A3`, `Letter`, …).
    pub paper: Option<String>,
}

struct Selection {
    purpose: Purpose,
    profile: Profile,
    material: Option<Material>,
}

/// Purpose, Profile and Material as `knotwork check` resolves them: a Profile
/// implies its Purpose; without arguments the Document's `fabrication` block
/// is used, then Screen.
fn select(
    doc: &Document,
    purpose: Option<&str>,
    profile: Option<&str>,
    material: Option<&str>,
    format: Option<Format>,
) -> Result<Selection> {
    let fab = doc.fabrication.as_ref();
    let flag_purpose = purpose.map(parse_purpose).transpose()?;
    let mut chosen = profile.map(profile_of).transpose()?;
    if chosen.is_none()
        && flag_purpose.is_none()
        && let Some(id) = fab.and_then(|f| f.profile.as_deref())
    {
        chosen = shipped_profile(id).cloned();
    }
    let doc_purpose = fab.and_then(|f| f.purpose.as_deref()).and_then(|p| parse_purpose(p).ok());
    let purpose = match (flag_purpose, &chosen) {
        (Some(p), _) => p,
        (None, Some(pr)) => match doc_purpose {
            Some(p) if pr.serves(p) => p,
            _ => pr.implied_purpose().unwrap_or(Purpose::Screen),
        },
        (None, None) => doc_purpose.unwrap_or(Purpose::Screen),
    };
    let profile = match chosen {
        Some(p) => p,
        None if format == Some(Format::Dxf) && !matches!(purpose, Purpose::Print | Purpose::TransferSheet) => {
            shipped_profile("generic_dxf2000").cloned().unwrap_or_else(|| default_profile(purpose).clone())
        }
        None => default_profile(purpose).clone(),
    };
    if !profile.serves(purpose) {
        return Err(Error::usage(
            "purpose_profile_conflict",
            format!("the {} Profile does not serve the {} Purpose", profile.id, purpose_id(purpose)),
        ));
    }
    let material = match material {
        Some(id) => Some(material_of(id)?),
        None => fab.and_then(|f| f.material.as_deref()).and_then(|id| shipped_material(id).cloned()),
    };
    let material = match (purpose, material) {
        // The default casting material, as in `knotwork check`.
        (Purpose::Solid, None) => Some(material_of("silver_925")?),
        (_, m) => m,
    };
    Ok(Selection { purpose, profile, material })
}

/// The Scene for a fabrication Purpose: the Purpose's geometry mode, plus the
/// Frame and the stencil analysis when `frame_margin` is given.
pub(crate) fn framed_scene(doc: &Document, purpose: Purpose, frame_margin: Option<f64>) -> Result<Scene> {
    let design = doc.design().map_err(|e| Error::input("unbuildable_design", e.to_string()))?;
    let knot = design.weave().map_err(error::weave)?;
    // The Transfer sheet draws True geometry (as `knotwork render --purpose transfer`).
    let mode = (purpose == Purpose::TransferSheet).then_some(GeometryMode::True);
    let opts = LayoutOptions {
        mode,
        frame_margin_mm: frame_margin,
        with_islands: frame_margin.is_some(),
        ..LayoutOptions::default()
    };
    layout(&knot, design, &doc.style, purpose, &opts).map_err(error::geom)
}

struct Prepared {
    sel: Selection,
    scene: Scene,
    settings: ExportSettings,
}

fn prepare(
    input: &[u8],
    purpose: Option<&str>,
    profile: Option<&str>,
    material: Option<&str>,
    o: &FabOptions,
) -> Result<Prepared> {
    let mut doc = load(input)?.doc;
    if let Some(c) = o.cell_mm {
        if !(c.is_finite() && c > 0.0) {
            return Err(Error::usage("bad_cell", format!("cell_mm must be > 0, not {c}")));
        }
        doc.style.cell = Quantity::mm(c);
    }
    let format = o.format.as_deref().map(parse_format).transpose()?;
    let sel = select(&doc, purpose, profile, material, format)?;
    if sel.purpose == Purpose::Chart {
        return Err(Error::internal(
            "not_available",
            "the Chart Purpose is not available on the server; use `knotwork render --purpose chart`",
        ));
    }
    let stencil = StencilSpec::default();
    let frame = (sel.purpose == Purpose::CutStencil).then_some(stencil.frame_margin_mm);
    let scene = framed_scene(&doc, sel.purpose, frame)?;
    let print = (matches!(sel.purpose, Purpose::Print | Purpose::TransferSheet)).then(|| {
        let mut paper = o
            .paper
            .as_deref()
            .and_then(|p| Paper::preset(&p.to_ascii_lowercase()))
            .unwrap_or_else(|| PrintSpec::default().paper);
        if scene.bounds.width() > scene.bounds.height() {
            paper = paper.with_orientation(Orientation::Landscape);
        }
        PrintSpec { paper, title: doc.meta.title.clone(), ..PrintSpec::default() }
    });
    if let Some(p) = o.paper.as_deref()
        && Paper::preset(&p.to_ascii_lowercase()).is_none()
    {
        return Err(Error::usage("bad_paper", format!("unknown paper {p:?} (A5, A4, A3, Letter, Legal, Tabloid)")));
    }
    let settings = ExportSettings {
        style: doc.style.clone(),
        format,
        print,
        stencil: Some(stencil),
        laser: Some(LaserSpec::default()),
        force: o.force,
        ..ExportSettings::default()
    };
    Ok(Prepared { sel, scene, settings })
}

/// A Validation report as `knot-report` JSON (the CLI's `--report` file).
fn report_json(r: &ValidationReport) -> Result<Value> {
    let fail = |e: String| Error::internal("report_failed", e);
    let fab = serde_json::to_value(r).map_err(|e| fail(e.to_string()))?;
    let Value::Object(fields) = fab else { return Err(fail("report is not an object".into())) };
    let mut m = Map::new();
    m.insert("format".into(), Value::from(REPORT_FORMAT));
    m.insert("format_version".into(), Value::from(REPORT_FORMAT_VERSION));
    m.insert("ok".into(), Value::from(r.ok()));
    m.insert("forced".into(), Value::Bool(false));
    m.extend(fields);
    let dto: ReportDto = serde_json::from_value(Value::Object(m)).map_err(|e| fail(format!("report shape: {e}")))?;
    serde_json::to_value(&dto).map_err(|e| fail(e.to_string()))
}

/// The Validation report of a Document for a Purpose, Profile and Material
/// (`knotwork check --json`'s report): `knot-report` JSON. A report with errors
/// is returned, not raised; check its `ok`.
pub fn validate(
    input: &[u8],
    purpose: Option<&str>,
    profile: Option<&str>,
    material: Option<&str>,
    o: &FabOptions,
) -> Result<Value> {
    let p = prepare(input, purpose, profile, material, o)?;
    let report = knotwork_fab::validate(&p.scene, p.sel.purpose, &p.sel.profile, p.sel.material.as_ref(), &p.settings);
    report_json(&report)
}

/// Exports a Document for a Purpose, Profile and Material as `knotwork_fab`
/// does: Print and Transfer sheet PDF, Cut stencil SVG/DXF, Laser and
/// Plotter SVG/DXF, CNC SVG/DXF/PNG heightmap, Solid 3MF/STL/OBJ. Blocked
/// by Validation errors unless `force` (a `validation_failed` error whose
/// details carry the report).
pub fn export(
    input: &[u8],
    purpose: Option<&str>,
    profile: Option<&str>,
    material: Option<&str>,
    o: &FabOptions,
) -> Result<knotwork_fab::Artifact> {
    let p = prepare(input, purpose, profile, material, o)?;
    match knotwork_fab::export(&p.scene, p.sel.purpose, &p.sel.profile, p.sel.material.as_ref(), &p.settings) {
        Ok(a) => Ok(a),
        Err(knotwork_fab::Error::Blocked(report)) => {
            let json = report_json(&report)?;
            Err(Error::validation(
                "validation_failed",
                format!(
                    "export blocked by {} validation error(s); nothing written (set force to write anyway)",
                    report.summary.errors
                ),
            )
            .with_details(json!({ "report": json })))
        }
        Err(e @ (knotwork_fab::Error::UnsupportedFormat { .. } | knotwork_fab::Error::UnsupportedPurpose { .. })) => {
            Err(Error::usage("profile_format_conflict", e.to_string()))
        }
        Err(e @ knotwork_fab::Error::WrongGeometryMode { .. }) => {
            Err(Error::validation("view_not_applicable", e.to_string()))
        }
        Err(e @ (knotwork_fab::Error::FeatureDisabled(_) | knotwork_fab::Error::NotImplemented(_))) => {
            Err(Error::internal("not_available", e.to_string()))
        }
        Err(e) => Err(Error::internal("export_failed", e.to_string())),
    }
}
