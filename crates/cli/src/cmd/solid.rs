//! `knotwork render --purpose solid`: a Design as a
//! printable mesh — 3MF (unit millimeter, the Document embedded), binary STL
//! or OBJ — or as Blender curves; ring sizing for cylinder Sources, shared with
//! `knotwork batch --ring` and `knotwork check --purpose solid`.

use knotwork_core::{Axis, LatticeExtent, Source, Wrap};
use knotwork_fab::batch::{Keep, SizeBase, SizeStep, ring_run_cells};
use knotwork_fab::{
    CrossSection, EmbeddingPayload, ExportSettings, Format, Issue, Material, MeshMeta, Param, RingSize, Severity,
    SolidSpec, Surface, ValidationReport, ring_inner_diameter, ring_size_from_diameter, shipped_profile,
};
use knotwork_format::{Document, Layout};
use knotwork_geom::{LayoutOptions, Purpose, Quantity, Scene, layout};
use serde_json::{Value, json};

use crate::cli::{RenderArgs, RenderFormat, SectionArg, SolidFlags};
use crate::cmd::check::{Selection, issue_lines, write_report};
use crate::cmd::presets::find_material;
use crate::cmd::render::geom_error;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult, Exit};
use crate::fabconv::report_json;
use crate::io::{self, Output};
use crate::units::{num, plural};

/// The MIME type of the Document embedded in a 3MF.
pub const KNOT_MIME: &str = "application/vnd.knot+json";

/// A Document made ready for the Solid Purpose.
pub struct SolidPlan {
    /// The Document, its cylinder resized to the ring when one was asked for.
    pub doc: Document,
    /// The Solid settings.
    pub spec: SolidSpec,
    /// The ring size asked for (flag or Document).
    pub ring: Option<RingSize>,
    /// The ring step (columns, cell, Width, Gap) when the Source was resized.
    pub step: Option<SizeStep>,
}

/// The `(cols, rows)` of a cylinder-wrapped square lattice whose `x` wraps
/// (the horizontal band bent into a ring).
fn cylinder(doc: &Document) -> Option<(u32, u32)> {
    let Source::Lattice(l) = &doc.design.source else { return None };
    match (l.wrap(), l.extent) {
        (Some(Wrap::Cylinder { axis: Axis::Y }), LatticeExtent::Rect { cols, rows }) => Some((cols, rows)),
        _ => None,
    }
}

fn mm_of(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.get("unit").and_then(Value::as_str).is_none_or(|u| u == "mm") => {
            o.get("value").and_then(Value::as_f64)
        }
        _ => None,
    }
}

/// Solid settings from the flags, else from the Document's
/// `fabrication.specs.solid` (`use_doc`), and the Document sized for them: a
/// cylinder Source with a ring size gets `ring_run_cells`' columns and cell
/// so its strip is exactly the circumference at the section
/// centroid; without one, the inner diameter is what the strip gives.
pub fn plan(
    ctx: &Ctx,
    doc: &Document,
    ring: Option<RingSize>,
    flags: &SolidFlags,
    keep: Option<Keep>,
    use_doc: bool,
) -> CliResult<SolidPlan> {
    let stored = if use_doc { doc.fabrication.as_ref().and_then(|f| f.specs.get("solid")).cloned() } else { None };
    let stored = stored.unwrap_or(Value::Null);
    let ring = match (ring, stored.get("ring").and_then(Value::as_str)) {
        (Some(r), _) => Some(r),
        (None, Some(s)) => Some(
            crate::cli::parse_ring_size(s)
                .map_err(|e| CliError::usage("bad_ring", format!("the Document's solid ring: {e}")))?
                .0,
        ),
        (None, None) => None,
    };
    let section = flags.section.or_else(|| match stored.get("cross_section").and_then(Value::as_str) {
        Some("half_round") => Some(SectionArg::HalfRound),
        Some("d") => Some(SectionArg::D),
        Some("flat" | "rect") => Some(SectionArg::Rect),
        Some("rounded_rect") => Some(SectionArg::RoundedRect),
        Some("round") => Some(SectionArg::Round),
        _ => None,
    });
    let section = section.unwrap_or(SectionArg::Round);
    let thickness = flags.thickness.or_else(|| stored.get("thickness").and_then(mm_of));
    let weave = flags.weave_height.or_else(|| stored.get("weave_height").and_then(mm_of));
    let band = flags.base_band.or_else(|| stored.get("base_band").and_then(mm_of));
    let keep = keep.or_else(|| match stored.get("keep").and_then(Value::as_str) {
        Some("width") => Some(Keep::Width),
        Some("cells") => Some(Keep::Cells),
        Some("gap") => Some(Keep::Gap),
        _ => None,
    });
    let mut doc = doc.clone();
    let r = knotwork_geom::resolve_style(&doc.style, Purpose::Solid)
        .map_err(|e| CliError::io("invalid_style", format!("cannot resolve the Style: {e}")))?;
    let spec_for = |w: f64, surface: Surface| SolidSpec {
        surface,
        cross_section: section.fab(thickness, w),
        weave_height_mm: weave,
        base_band_mm: band,
        ring_size: ring,
        resolution_mm: flags.mesh_resolution,
        ..SolidSpec::default()
    };
    let Some((cols, rows)) = cylinder(&doc) else {
        if let Some(rs) = ring {
            return Err(CliError::usage(
                "ring_needs_cylinder",
                format!(
                    "--ring {}:{}: ring sizes need a cylinder Source (a lattice wrapped round its y axis); this \
                     Document's Source is {}",
                    rs.system.as_str(),
                    rs.label(),
                    source_kind(&doc)
                ),
            ));
        }
        return Ok(SolidPlan { spec: spec_for(r.width_mm, Surface::Flat), doc, ring: None, step: None });
    };
    let Some(rs) = ring else {
        // The inner diameter the strip gives: W = 2π·r_c.
        let probe = spec_for(r.width_mm, Surface::Cylinder { inner_dia_mm: 1.0 });
        let rc = f64::from(cols) * r.cell_mm / (2.0 * std::f64::consts::PI);
        let id = 2.0 * (rc - probe.centroid_radius_mm(r.width_mm).unwrap_or(0.5) + 0.5);
        if !(id.is_finite() && id > 1.0) {
            return Err(CliError::usage(
                "ring_too_small",
                format!(
                    "a {} mm strip is too short for this section to make a ring",
                    num(2.0 * std::f64::consts::PI * rc)
                ),
            ));
        }
        ctx.info(format!(
            "cylinder Source: inner diameter {} mm from its {} mm strip (≈ ISO {}); use --ring to size it",
            num(id),
            num(2.0 * std::f64::consts::PI * rc),
            num(ring_size_from_diameter(id, knotwork_fab::RingSystem::Iso))
        ));
        let spec = spec_for(r.width_mm, Surface::Cylinder { inner_dia_mm: id });
        return Ok(SolidPlan { spec, doc, ring: None, step: None });
    };
    let id = ring_inner_diameter(rs);
    let keep = keep.unwrap_or(Keep::Gap);
    let mut width = r.width_mm;
    let mut step = None;
    // Keep::Cells scales the Width with the cell, which moves r_c: a few rounds settle it.
    for _ in 0..4 {
        let spec = spec_for(width, Surface::Cylinder { inner_dia_mm: id });
        let d = spec.surface_diameter_mm(width).unwrap_or(id);
        let base = SizeBase {
            cell_mm: r.cell_mm,
            cols: f64::from(cols),
            rows: f64::from(rows),
            width_mm: r.width_mm,
            gap_mm: r.gap_mm,
            surface_dia_mm: Some(d),
        };
        let s = ring_run_cells(&base, d, keep).ok_or_else(|| CliError::usage("bad_ring", "no usable ring repeat"))?;
        let settled = (s.width_mm - width).abs() < 1e-12;
        width = s.width_mm;
        step = Some(s);
        if settled {
            break;
        }
    }
    let step = step.expect("at least one round");
    if let Source::Lattice(l) = &mut doc.design.source {
        l.extent = LatticeExtent::Rect { cols: step.cols as u32, rows };
    }
    doc.style.cell = Quantity::mm(step.cell_mm);
    doc.style.width = Quantity::mm(step.width_mm);
    doc.style.gap = Quantity::mm(step.gap_mm);
    let spec = spec_for(step.width_mm, Surface::Cylinder { inner_dia_mm: id });
    Ok(SolidPlan { doc, spec, ring: Some(rs), step: Some(step) })
}

fn source_kind(doc: &Document) -> &'static str {
    match &doc.design.source {
        Source::Grid(_) => "a Grid",
        Source::Free(_) => "a Free graph",
        Source::Polar(_) => "a Polar Source",
        Source::Lattice(_) => "a lattice that is not a cylinder round y",
        _ => "another kind",
    }
}

/// The Solid Scene of a planned Document.
pub fn solid_scene(doc: &Document) -> CliResult<Scene> {
    let design = io::design(doc)?;
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    layout(&knot, design, &doc.style, Purpose::Solid, &LayoutOptions::default()).map_err(geom_error)
}

/// The Material of a Solid: the selection's, else 925 silver.
pub fn material_or_default(ctx: &Ctx, sel: Option<Material>) -> CliResult<Material> {
    match sel {
        Some(m) => {
            if m.printability.is_none() {
                ctx.warn(format!("{} has no printability limits; only the mesh is checked", m.id));
            }
            Ok(m)
        }
        None => {
            ctx.info("no --material: printability for 925 silver (silver_925)");
            Ok(find_material(ctx, "silver_925")?.0)
        }
    }
}

fn param_f(i: &Issue, key: &str) -> Option<f64> {
    match i.params.get(key)? {
        Param::Number(v) => Some(*v),
        Param::Quantity(m) => Some(m.value),
        Param::Int(n) => Some(*n as f64),
        Param::Text(_) => None,
    }
}

/// The `solid` member of a render/check body: what was built, from the
/// report's C13 notes.
pub fn solid_json(plan: &SolidPlan, report: &ValidationReport, strands: usize) -> Value {
    let mesh = report.issues.iter().find(|i| i.message_id == "fab-c13-mesh");
    let weight = report.issues.iter().find(|i| i.message_id == "fab-c13-weight");
    let get = |k: &str| mesh.and_then(|i| param_f(i, k));
    let spec = &plan.spec;
    let mut v = json!({
        "surface": match spec.surface { Surface::Flat => "flat", Surface::Cylinder { .. } => "cylinder" },
        "section": spec.cross_section.as_str(),
        "width_mm": get("width"),
        "thickness_mm": get("thickness"),
        "weave_height_mm": get("weave_height"),
        "base_band_mm": spec.base_band_mm,
        "strands": strands,
        "triangles": get("triangles").map(|t| t as u64),
        "shells": get("shells").map(|t| t as u64),
        "volume_mm3": get("volume"),
        "weight_g": weight.and_then(|i| param_f(i, "grams")),
        "manifold": !report.issues.iter().any(|i| i.message_id == "fab-c13-manifold" || i.message_id == "fab-c13-build"),
    });
    if let Surface::Cylinder { inner_dia_mm } = spec.surface {
        v["inner_dia_mm"] = json!((inner_dia_mm * 1000.0).round() / 1000.0);
        v["measured_inner_dia_mm"] = json!(get("inner_dia"));
        v["outer_dia_mm"] = json!(get("outer_dia"));
        if let Some(r) = plan.ring {
            v["ring"] = json!({ "system": r.system.as_str(), "size": r.label(), "value": r.value });
        }
        v["iso_size"] =
            json!((ring_size_from_diameter(inner_dia_mm, knotwork_fab::RingSystem::Iso) * 100.0).round() / 100.0);
        if let Some(s) = plan.step {
            v["cols"] = json!(s.cols);
            v["cell_mm"] = json!((s.cell_mm * 1e6).round() / 1e6);
            v["circumference_mm"] = json!((s.resulting_mm.width * 1000.0).round() / 1000.0);
        }
    }
    v
}

/// The Profile for a Solid format when none was given.
fn profile_for(sel: &Selection, given: bool, format: Format) -> knotwork_fab::Profile {
    if given {
        return sel.profile.clone();
    }
    let id = match format {
        Format::Stl => "mesh_stl",
        Format::Obj => "mesh_obj",
        _ => "mesh_3mf",
    };
    shipped_profile(id).cloned().unwrap_or_else(|| sel.profile.clone())
}

/// Runs `knotwork render --purpose solid`.
pub fn run(
    ctx: &Ctx,
    a: &RenderArgs,
    doc: &Document,
    sel: Option<Selection>,
    out: &Output,
    format: RenderFormat,
) -> CliResult<Outcome> {
    let Some(sel) = sel else { return Err(CliError::internal("no_selection", "no Profile selected")) };
    let fab_format = match format {
        RenderFormat::ThreeMf | RenderFormat::Blender => Format::ThreeMf,
        RenderFormat::Stl => Format::Stl,
        RenderFormat::Obj => Format::Obj,
        other => {
            return Err(CliError::usage(
                "purpose_format_conflict",
                format!("solid output is 3mf, stl, obj or blender, not {}", other.name()),
            ));
        }
    };
    out.check(ctx, matches!(format, RenderFormat::ThreeMf | RenderFormat::Stl), a.force_tty)?;
    let plan = plan(ctx, doc, a.ring.map(|r| r.0), &a.solid, a.keep.and_then(crate::cli::KeepArg::fab), false)?;
    let scene = solid_scene(&plan.doc)?;
    let strands = scene.strands.len();
    let material = material_or_default(ctx, sel.material.clone())?;
    let profile = profile_for(&sel, a.profile.is_some(), fab_format);
    let label = io::Input::parse(&a.input).label();
    let title = plan.doc.meta.title.clone().unwrap_or_else(|| match io::Input::parse(&a.input) {
        io::Input::Path(p) => p.file_stem().map_or_else(|| "knot".into(), |s| s.to_string_lossy().into_owned()),
        _ => "knot".into(),
    });
    let mut vendor = vec![("purpose".to_string(), "solid".to_string())];
    vendor.push(("section".into(), plan.spec.cross_section.as_str().into()));
    if let Some(r) = plan.ring {
        vendor.push(("ring".into(), format!("{}:{}", r.system.as_str(), r.label())));
    }
    let meta = MeshMeta {
        title,
        designer: plan.doc.meta.author.clone(),
        description: plan.doc.meta.notes.clone(),
        vendor,
        ..MeshMeta::default()
    };
    let embedding = (!a.no_embed && fab_format == Format::ThreeMf)
        .then(|| knotwork_format::write(&plan.doc, Layout::Canonical).ok())
        .flatten()
        .map(|bytes| EmbeddingPayload { bytes, mime: KNOT_MIME.into() });
    let settings = ExportSettings {
        style: plan.doc.style.clone(),
        format: Some(fab_format),
        force: a.force,
        solid: Some(plan.spec.clone()),
        mesh_meta: Some(meta.clone()),
        embedding,
        ..ExportSettings::default()
    };
    let (bytes, report, notes) = if format == RenderFormat::Blender {
        // A hand-off, not a print: the report is informative, never a gate.
        let report = knotwork_fab::validate(&scene, Purpose::Solid, &profile, Some(&material), &settings);
        let script = knotwork_fab::blender_script(&scene, &plan.spec, &meta).map_err(solid_error)?;
        (script.into_bytes(), report, Vec::new())
    } else {
        match knotwork_fab::export(&scene, Purpose::Solid, &profile, Some(&material), &settings) {
            Ok(art) => (art.bytes, art.report, art.notes),
            Err(knotwork_fab::Error::Blocked(report)) => {
                let json = report_json(&report, Some(&label), false).unwrap_or(Value::Null);
                if let Some(path) = &a.report {
                    write_report(path, &json)?;
                }
                ctx.note(issue_lines(&report).trim_end());
                return Err(CliError::validation(
                    "validation_failed",
                    format!(
                        "export blocked by {} validation error(s); nothing written (use --force to write anyway)",
                        report.summary.errors
                    ),
                )
                .with_details(json!({ "report": json, "solid": solid_json(&plan, &report, strands) })));
            }
            Err(e @ knotwork_fab::Error::UnsupportedFormat { .. }) => {
                return Err(CliError::usage("profile_format_conflict", e.to_string()));
            }
            Err(e) => return Err(solid_error(e)),
        }
    };
    let warnings = report.issues.iter().any(|i| i.severity == Severity::Warning);
    if a.strict && warnings && !a.force {
        let json = report_json(&report, Some(&label), false).unwrap_or(Value::Null);
        return Err(CliError::validation(
            "validation_failed",
            "the Validation report has warnings (--strict); nothing written (use --force to write anyway)",
        )
        .with_details(json!({ "report": json })));
    }
    let forced = report.has_errors() && format != RenderFormat::Blender;
    for i in &report.issues {
        let line = format!("{} {}", i.code.as_str(), i.message_id);
        match i.severity {
            Severity::Error if forced => ctx.warn(format!("{line} (forced)")),
            Severity::Error | Severity::Warning => ctx.warn(line),
            Severity::Note => ctx.info(line),
        }
    }
    let report_value =
        report_json(&report, Some(&label), forced).map_err(|e| CliError::internal("report_failed", e))?;
    if let Some(path) = &a.report {
        write_report(path, &report_value)?;
    }
    out.write(&bytes)?;
    let solid = solid_json(&plan, &report, strands);
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": "solid",
        "profile": profile.id,
        "material": material.id,
        "size_mm": report.size_mm,
        "notes": if notes.is_empty() { json!(report.notes) } else { json!(notes) },
        "solid": solid,
        "report": report_value,
    });
    let what = match plan.spec.surface {
        Surface::Cylinder { inner_dia_mm } => match plan.ring {
            Some(r) => format!("ring {} {} (ID {} mm)", r.system.as_str(), r.label(), num(inner_dia_mm)),
            None => format!("ring ID {} mm", num(inner_dia_mm)),
        },
        Surface::Flat => format!("{} × {} mm", num(report.size_mm[0]), num(report.size_mm[1])),
    };
    let section = match plan.spec.cross_section {
        CrossSection::Round => "round".to_string(),
        s => s.as_str().replace('_', "-"),
    };
    ctx.note(format!(
        "{}: {} {what}, {}, {section} {} mm{}{}{}",
        out.label(),
        format.name(),
        plural(strands, "strand"),
        num(scene.width_mm),
        solid["triangles"].as_u64().map_or(String::new(), |t| format!(", {t} triangles")),
        solid["weight_g"].as_f64().map_or(String::new(), |g| format!(
            ", {} g in {}",
            num((g * 100.0).round() / 100.0),
            material.id
        )),
        if forced { " (forced despite validation errors)" } else { "" }
    ));
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: Exit::Ok })
}

/// A fab error of the Solid path as a CLI error.
pub fn solid_error(e: knotwork_fab::Error) -> CliError {
    match e {
        knotwork_fab::Error::RequiresClosedStrands => CliError::validation(
            "requires_closed_strands",
            "a ring needs closed Strands; this Knot has open ones (close the border or join the ends)",
        ),
        knotwork_fab::Error::InvalidSetting(m) | knotwork_fab::Error::InvalidGeometry(m) => {
            CliError::usage("solid_settings", m.to_string())
        }
        knotwork_fab::Error::FeatureDisabled(f) => CliError::not_in_build(format!("{f} output")),
        e => CliError::internal("export_failed", e.to_string()),
    }
}
