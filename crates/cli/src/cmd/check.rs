//! `knotwork check`: the Validation report of a Design
//! for a Purpose, Profile and Material, as human text or the `knot-report`
//! JSON document. Also the Purpose/Profile/Material resolution `render`
//! shares.

use std::borrow::Cow;

use knotwork_fab::{
    ExportSettings, Format, LaserSpec, Material, Profile, Purpose, Severity, StencilSpec, ValidationReport,
    default_profile, shipped_profile,
};
use knotwork_format::Document;
use knotwork_geom::{LayoutOptions, Quantity, Scene, layout};
use serde_json::{Value, json};

use crate::cli::{CheckArgs, PurposeArg};
use crate::cmd::presets::{Source, find_material, find_profile, find_style};
use crate::cmd::render::{apply_size, geom_error};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult, Exit};
use crate::fabconv::{purpose_from_id, purpose_id, report_json};
use crate::io;
use crate::units::{num, plural};

/// The resolved Purpose, Profile and Material of a command.
pub struct Selection {
    /// Purpose.
    pub purpose: Purpose,
    /// Profile.
    pub profile: Profile,
    /// Where the Profile came from.
    pub profile_source: Source,
    /// Material.
    pub material: Option<Material>,
}

/// The fab Purpose of a CLI spelling.
pub fn purpose_of(p: PurposeArg) -> Purpose {
    match p {
        PurposeArg::Screen => Purpose::Screen,
        PurposeArg::Print => Purpose::Print,
        PurposeArg::Transfer => Purpose::TransferSheet,
        PurposeArg::Stencil => Purpose::CutStencil,
        PurposeArg::Laser => Purpose::Laser,
        PurposeArg::Plotter => Purpose::Plotter,
        PurposeArg::Cnc => Purpose::Cnc,
        PurposeArg::Solid => Purpose::Solid,
        PurposeArg::Chart => Purpose::Chart,
    }
}

/// Resolves Purpose, Profile and Material: a
/// Profile implies its Purpose; `--purpose` must be one the Profile serves
/// (else exit 1); without flags the Document's `fabrication` block is used;
/// `fallback` is the Purpose when nothing else says (format-driven for
/// `render`, Screen for `check`).
pub fn select(
    ctx: &Ctx,
    doc: &Document,
    purpose: Option<PurposeArg>,
    profile: Option<&str>,
    material: Option<&str>,
    fallback: Purpose,
    format: Option<Format>,
) -> CliResult<Selection> {
    let fab = doc.fabrication.as_ref();
    let mut chosen: Option<(Profile, Source)> = match profile {
        Some(id) => Some(find_profile(ctx, id)?),
        None => None,
    };
    let flag_purpose = purpose.map(purpose_of);
    if chosen.is_none()
        && flag_purpose.is_none()
        && let Some(id) = fab.and_then(|f| f.profile.as_deref())
    {
        // The version policy: the Document's snapshot wins over an
        // installed Profile of another version, and stands in for a missing one.
        match (super::presets::snapshot_profile(ctx, doc, id)?, find_profile(ctx, id)) {
            (Some(snap), _) => chosen = Some((snap, Source::Document)),
            (None, Ok(p)) => chosen = Some(p),
            (None, Err(_)) => ctx.warn(format!("the Document's Profile {id:?} is not installed; ignored")),
        }
    }
    let doc_purpose = fab.and_then(|f| f.purpose.as_deref()).and_then(purpose_from_id);
    let purpose = match (flag_purpose, &chosen) {
        (Some(p), Some((pr, _))) => {
            if !pr.serves(p) {
                return Err(CliError::usage(
                    "purpose_profile_conflict",
                    format!("the {} Profile does not serve the {} Purpose", pr.id, purpose_id(p)),
                ));
            }
            p
        }
        (Some(p), None) => p,
        (None, Some((pr, _))) => match doc_purpose {
            Some(p) if pr.serves(p) => p,
            _ => pr.implied_purpose().unwrap_or(fallback),
        },
        (None, None) => doc_purpose.unwrap_or(fallback),
    };
    let (profile, profile_source) = match chosen {
        Some(c) => c,
        None => {
            let p = if format == Some(Format::Dxf) && !matches!(purpose, Purpose::Print | Purpose::TransferSheet) {
                shipped_profile("generic_dxf2000").unwrap_or_else(|| default_profile(purpose))
            } else {
                default_profile(purpose)
            };
            (p.clone(), Source::Bundled)
        }
    };
    if !profile.serves(purpose) {
        return Err(CliError::usage(
            "purpose_profile_conflict",
            format!("the {} Profile does not serve the {} Purpose", profile.id, purpose_id(purpose)),
        ));
    }
    let doc_material = fab.and_then(|f| f.material.as_deref()).filter(|_| material.is_none());
    let snapshot = match doc_material {
        Some(id) => super::presets::snapshot_material(ctx, doc, id)?,
        None => None,
    };
    let material = match material.or(doc_material) {
        Some(_) if snapshot.is_some() => snapshot,
        Some(id) => match find_material(ctx, id) {
            Ok((m, _, _)) => Some(m),
            Err(e) if material.is_some() => return Err(e),
            Err(_) => {
                ctx.warn(format!("the Document's Material {id:?} is not installed; ignored"));
                None
            }
        },
        None => None,
    };
    Ok(Selection { purpose, profile, profile_source, material })
}

/// True when the Purpose cuts material around a Frame (Cut stencil, or a
/// Laser through-cut stencil).
pub fn framed(purpose: Purpose, laser_stencil: bool) -> bool {
    purpose == Purpose::CutStencil || (purpose == Purpose::Laser && laser_stencil)
}

/// Lays the Document out for a fabrication Purpose: the Purpose's geometry
/// mode, plus the Frame and geom's stencil analysis (windows, Bridges, Island
/// graph) when framed.
pub fn fab_scene(doc: &Document, purpose: Purpose, frame_margin: Option<f64>) -> CliResult<Scene> {
    let design = io::design(doc)?.clone();
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    let opts = LayoutOptions {
        frame_margin_mm: frame_margin,
        with_islands: frame_margin.is_some(),
        glyphs: crate::ctx::glyphs(),
        ..LayoutOptions::default()
    };
    layout(&knot, &design, &doc.style, purpose, &opts).map_err(geom_error)
}

/// One line per issue (human output).
pub fn issue_lines(r: &ValidationReport) -> String {
    let mut s = String::new();
    for i in &r.issues {
        let sev = match i.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        };
        let loc = match &i.location {
            knotwork_fab::Location::Global => String::new(),
            knotwork_fab::Location::Point { at } => format!(" at ({}, {}) mm", num(at[0]), num(at[1])),
            knotwork_fab::Location::Island { id, at } => format!(" at island {id} ({}, {}) mm", num(at[0]), num(at[1])),
            knotwork_fab::Location::Bridge { crossing, at } => {
                format!(" at crossing {crossing} ({}, {}) mm", num(at[0]), num(at[1]))
            }
            knotwork_fab::Location::Path { layer, index } => format!(" at {layer} path {index}"),
            knotwork_fab::Location::Layer { layer } => format!(" on layer {layer}"),
            knotwork_fab::Location::Strand { id } => format!(" at strand {id}"),
            knotwork_fab::Location::Crossing { id } => format!(" at crossing {id}"),
            knotwork_fab::Location::Page { page } => format!(" on page {page}"),
            _ => String::new(),
        };
        let what = match (&i.measured, &i.limit) {
            (Some(m), Some(l)) => format!(": {} {} vs {} {}", num(m.value), m.unit, num(l.value), l.unit),
            (Some(m), None) => format!(": {} {}", num(m.value), m.unit),
            _ => String::new(),
        };
        let note = match i.params.get("note") {
            Some(knotwork_fab::Param::Text(n)) => format!(" {n}"),
            _ => String::new(),
        };
        let fixes: Vec<&str> = i.fixes.iter().map(|f| f.id.as_ref()).collect();
        let fixes = if fixes.is_empty() { String::new() } else { format!("  [fix: {}]", fixes.join(", ")) };
        s.push_str(&format!("  {sev:<7} {} {}{note}{loc}{what}{fixes}\n", i.code.as_str(), i.message_id));
    }
    s
}

/// Writes `--report <path>`.
pub fn write_report(path: &str, report: &Value) -> CliResult<()> {
    let mut text =
        serde_json::to_string_pretty(report).map_err(|e| CliError::internal("report_failed", e.to_string()))?;
    text.push('\n');
    let out = io::Output::parse(Some(path));
    out.write(text.as_bytes())
}

/// Runs `knotwork check`.
pub fn run(ctx: &Ctx, a: &CheckArgs) -> CliResult<Outcome> {
    let mut doc = io::load(ctx, &a.input)?.doc;
    if let Some(s) = &a.style {
        let (style, id) = find_style(ctx, s)?;
        doc.style = style;
        doc.style_preset = Some(id);
    }
    if let Some(cell) = a.cell {
        doc.style.cell = Quantity::mm(cell);
    }
    if let Some(size) = a.size {
        if size.is_px() {
            return Err(CliError::usage("px_size_not_png", "pixel sizes (px) apply to png output only; use mm or in"));
        }
        apply_size(&mut doc, size, 300.0)?;
    }
    let sel = select(ctx, &doc, a.purpose, a.profile.as_deref(), a.material.as_deref(), Purpose::Screen, None)?;
    ctx.info(format!(
        "purpose {}, profile {} ({}), material {}",
        purpose_id(sel.purpose),
        sel.profile.id,
        match &sel.profile_source {
            Source::Bundled => "bundled".to_string(),
            Source::User(p) => p.display().to_string(),
            Source::Document => "the Document's copy".to_string(),
        },
        sel.material.as_ref().map_or(Cow::Borrowed("none"), |m| m.id.clone())
    ));
    let margin = framed(sel.purpose, a.stencil).then_some(a.frame_margin);
    // Solid: the ring size from the flags or the Document sizes a cylinder Source.
    let solid = if sel.purpose == Purpose::Solid {
        Some(crate::cmd::solid::plan(ctx, &doc, a.ring.map(|r| r.0), &a.solid, None, true)?)
    } else {
        for (given, flag) in [(a.ring.is_some(), "--ring"), (a.solid.section.is_some(), "--section")] {
            if given {
                ctx.warn(format!("{flag} applies to --purpose solid; ignored"));
            }
        }
        None
    };
    let material = match &solid {
        Some(_) => Some(crate::cmd::solid::material_or_default(ctx, sel.material.clone())?),
        None => sel.material.clone(),
    };
    let scene = match &solid {
        Some(p) => crate::cmd::solid::solid_scene(&p.doc)?,
        None => fab_scene(&doc, sel.purpose, margin)?,
    };
    let settings = ExportSettings {
        solid: solid.as_ref().map(|p| p.spec.clone()),
        style: doc.style.clone(),
        stencil: Some(StencilSpec {
            frame_margin_mm: a.frame_margin,
            pencil_offset_mm: a.pencil_offset,
            ..StencilSpec::default()
        }),
        laser: Some(LaserSpec { kerf_mm: a.kerf, stencil: a.stencil, ..LaserSpec::default() }),
        cnc: Some(a.cnc.spec()),
        force: a.force,
        tool: crate::cmd::fab_render::tool_of(ctx, a.tool.as_deref())?,
        ..ExportSettings::default()
    };
    let report = knotwork_fab::validate(&scene, sel.purpose, &sel.profile, material.as_ref(), &settings);
    let errors = report.has_errors();
    let warnings = report.issues.iter().any(|i| i.severity == Severity::Warning);
    let fails = errors || (a.strict && warnings);
    let forced = fails && a.force;
    let label = io::Input::parse(&a.input).label();
    let json = report_json(&report, Some(&label), forced).map_err(|e| CliError::internal("report_failed", e))?;
    if let Some(path) = &a.report {
        write_report(path, &json)?;
    }
    if !ctx.json {
        let s = &report.summary;
        let mut text = format!(
            "{label}: {} / {} / {} — {}, {}, {}\n",
            purpose_id(sel.purpose),
            report.profile,
            report.material.as_deref().unwrap_or("no material"),
            plural(s.errors as usize, "error"),
            plural(s.warnings as usize, "warning"),
            plural(s.notes as usize, "note"),
        );
        text.push_str(&issue_lines(&report));
        let mut facts = vec![format!("size {} × {} mm", num(report.size_mm[0]), num(report.size_mm[1]))];
        if matches!(sel.purpose, Purpose::CutStencil | Purpose::Laser | Purpose::Plotter | Purpose::Cnc) {
            facts.push(plural(s.paths as usize, "path"));
            if s.pieces > 0 {
                facts.push(format!("{}, {}", plural(s.pieces as usize, "piece"), plural(s.islands as usize, "island")));
            }
            if let Some(b) = s.min_bridge_mm {
                facts.push(format!("min bridge {} mm", num(b)));
            }
            if let Some(k) = s.scale_to_legal {
                facts.push(format!("scale to legal ×{}", num(k)));
            }
        }
        if let Some(p) = &solid {
            let v = crate::cmd::solid::solid_json(p, &report, scene.strands.len());
            if let Some(id) = v["measured_inner_dia_mm"].as_f64() {
                facts.push(format!("inner diameter {} mm", num(id)));
            }
            facts.push(plural(scene.strands.len(), "strand"));
            if let Some(t) = v["triangles"].as_u64() {
                facts.push(format!("{t} triangles"));
            }
            if let Some(g) = v["weight_g"].as_f64() {
                facts.push(format!("{} g", num((g * 100.0).round() / 100.0)));
            }
        }
        text.push_str(&format!("  {}\n", facts.join(", ")));
        print_stdout(&text);
    }
    let exit = if fails && !a.force { Exit::Validation } else { Exit::Ok };
    if exit != Exit::Ok {
        let why = if errors { "the report has errors" } else { "the report has warnings (--strict)" };
        eprintln!("error: {why} (use --force to exit 0)");
    }
    Ok(Outcome { schema: "knot.check/1", body: json!(json), forced, exit })
}
