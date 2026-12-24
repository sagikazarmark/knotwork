//! `knotwork render` for the Cut stencil Purpose: lay out with the Frame and
//! geom's stencil analysis, validate,
//! gate and emit SVG or DXF through `knotwork_fab::export`; two-layer sets and mat
//! sections are written next to the output (`_overs`, `_unders`, `_s01`, …).
//! `--view stencil` (or png output) draws the Stencil preview instead: the
//! material, the cut windows with the design edge, Bridges and Islands.

use knotwork_fab::{ExportSettings, Format, MatTiling, Purpose, RegistrationKind, Severity, StencilSpec, TwoLayerSpec};
use knotwork_format::Document;
use knotwork_render::{RasterOptions, SvgOptions, View};
use serde_json::{Value, json};

use crate::cli::{RegistrationArg, RenderArgs, RenderFormat, ViewArg};
use crate::cmd::check::{Selection, fab_scene, issue_lines, write_report};
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::fabconv::{purpose_id, report_json};
use crate::io::{self, Output};
use crate::units::{num, plural};

/// The Cut-stencil settings the render flags ask for.
pub fn stencil_spec(a: &RenderArgs) -> StencilSpec {
    let d = StencilSpec::default();
    StencilSpec {
        frame_margin_mm: a.frame_margin.unwrap_or(d.frame_margin_mm),
        pencil_offset_mm: a.pencil_offset,
        repeat_mm: a.repeat,
        registration: match a.registration {
            Some(RegistrationArg::None) => RegistrationKind::None,
            Some(RegistrationArg::Tick) => RegistrationKind::PencilTick { dia_mm: 2.0 },
            Some(RegistrationArg::Crosshair) | None => RegistrationKind::default(),
        },
        // Asking for a mark kind without a repeat places a registration pair.
        registration_pair: matches!(a.registration, Some(RegistrationArg::Crosshair | RegistrationArg::Tick)),
        two_layer: a.two_layer.then(TwoLayerSpec::default),
        mat_tiling: a.mat_tiles.then(MatTiling::default),
        ..d
    }
}

/// The path of a part next to the main output: `out.svg` → `out_overs.svg`.
pub(crate) fn part_path(out: &Output, suffix: &str) -> Option<Output> {
    let Output::Path(p) = out else { return None };
    let stem = p.file_stem()?.to_string_lossy();
    let name = match p.extension() {
        Some(e) => format!("{stem}{suffix}.{}", e.to_string_lossy()),
        None => format!("{stem}{suffix}"),
    };
    Some(Output::Path(p.with_file_name(name)))
}

/// Runs `knotwork render` for a Cut stencil Selection.
pub fn run(
    ctx: &Ctx,
    a: &RenderArgs,
    doc: &Document,
    sel: Option<Selection>,
    out: &Output,
    format: RenderFormat,
) -> CliResult<Outcome> {
    let Some(sel) = sel else { return Err(CliError::internal("no_selection", "no Profile selected")) };
    let spec = stencil_spec(a);
    if !(spec.frame_margin_mm.is_finite() && spec.frame_margin_mm >= 0.0) {
        return Err(CliError::usage("bad_margin", "--frame-margin must be ≥ 0"));
    }
    let scene = fab_scene(doc, Purpose::CutStencil, Some(spec.frame_margin_mm))?;
    let preview = a.view == ViewArg::Stencil || format == RenderFormat::Png;
    if !matches!(a.view, ViewArg::Finished | ViewArg::Stencil) {
        ctx.warn(format!("--view {} does not apply to stencil output; ignored", a.view.name()));
    }
    if preview {
        return run_preview(ctx, a, &sel, &scene, &spec, out, format);
    }
    let fab_format = match format {
        RenderFormat::Dxf => Format::Dxf,
        RenderFormat::Svg => Format::Svg,
        other => return Err(CliError::not_in_build(format!("{} output for the stencil purpose", other.name()))),
    };
    if (spec.two_layer.is_some() || spec.mat_tiling.is_some()) && *out == Output::Stdout {
        return Err(CliError::usage(
            "parts_to_stdout",
            "--two-layer and --mat-tiles write several files; give the output a path with -o",
        ));
    }
    let settings = ExportSettings {
        style: doc.style.clone(),
        format: Some(fab_format),
        stencil: Some(spec.clone()),
        force: a.force,
        ..ExportSettings::default()
    };
    let label = io::Input::parse(&a.input).label();
    let art = match knotwork_fab::export(&scene, Purpose::CutStencil, &sel.profile, sel.material.as_ref(), &settings) {
        Ok(art) => art,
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
            .with_details(json!({ "report": json })));
        }
        Err(e @ knotwork_fab::Error::UnsupportedFormat { .. }) => {
            return Err(CliError::usage("profile_format_conflict", e.to_string()));
        }
        Err(e @ knotwork_fab::Error::WrongGeometryMode { .. }) => {
            return Err(CliError::validation("view_not_applicable", e.to_string()));
        }
        Err(knotwork_fab::Error::FeatureDisabled(f)) => return Err(CliError::not_in_build(format!("{f} output"))),
        Err(e) => return Err(CliError::internal("export_failed", e.to_string())),
    };
    let warnings = art.report.issues.iter().any(|i| i.severity == Severity::Warning);
    if a.strict && warnings && !a.force {
        let json = report_json(&art.report, Some(&label), false).unwrap_or(Value::Null);
        return Err(CliError::validation(
            "validation_failed",
            "the Validation report has warnings (--strict); nothing written (use --force to write anyway)",
        )
        .with_details(json!({ "report": json })));
    }
    let forced = art.report.has_errors();
    for i in &art.report.issues {
        let line = format!("{} {}", i.code.as_str(), i.message_id);
        match i.severity {
            Severity::Error => ctx.warn(format!("{line} (forced)")),
            Severity::Warning => ctx.warn(line),
            Severity::Note => ctx.info(line),
        }
    }
    let report = report_json(&art.report, Some(&label), forced).map_err(|e| CliError::internal("report_failed", e))?;
    if let Some(path) = &a.report {
        write_report(path, &report)?;
    }
    // Cutting plotters reject metadata: the Document is embedded only where the
    // Profile tolerates it (generic SVG).
    let mut embedded = false;
    let bytes = if fab_format == Format::Svg
        && !a.no_embed
        && !sel.profile.forbidden.contains(knotwork_fab::Construct::Metadata)
    {
        let svg = String::from_utf8(art.bytes).map_err(|e| CliError::internal("export_failed", e.to_string()))?;
        match knotwork_format::embed::svg_payload(
            doc,
            Some(&scene),
            &svg,
            &knotwork_format::embed::EmbedOptions::default(),
        ) {
            Ok(p) => {
                embedded = true;
                knotwork_format::embed::inject_svg(&svg, &p).into_bytes()
            }
            Err(e) => {
                ctx.warn(format!("Document not embedded: {e}"));
                svg.into_bytes()
            }
        }
    } else {
        art.bytes
    };
    out.write(&bytes)?;
    let parts = knotwork_fab::stencil_parts(&scene, &sel.profile, sel.material.as_ref(), &settings)
        .map_err(|e| CliError::internal("export_failed", e.to_string()))?;
    let mut written = Vec::new();
    for p in &parts {
        let Some(o) = part_path(out, &p.name_suffix) else { continue };
        o.write(&p.bytes)?;
        ctx.info(format!(
            "{}: {} × {} mm, {}",
            o.label(),
            num(p.size_mm[0]),
            num(p.size_mm[1]),
            plural(p.paths as usize, "path")
        ));
        written.push(json!({ "output": o.label(), "suffix": p.name_suffix, "size_mm": p.size_mm, "paths": p.paths }));
    }
    if spec.mat_tiling.is_some() && parts.is_empty() {
        ctx.info("the stencil fits the mat; no sections written");
    }
    let s = &art.report.summary;
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": purpose_id(Purpose::CutStencil),
        "profile": sel.profile.id,
        "material": sel.material.as_ref().map(|m| m.id.to_string()),
        "dxf": (fab_format == Format::Dxf).then(|| sel.profile.dxf.map(|d| d.as_str())),
        "size_mm": art.report.size_mm,
        "crossings": scene.crossings.len(),
        "bridges": scene.bridges.len(),
        "islands": s.islands,
        "min_bridge_mm": s.min_bridge_mm,
        "paths": s.paths,
        "embedded": embedded,
        "parts": written,
        "notes": art.notes,
        "report": report,
    });
    ctx.note(format!(
        "{}: {} stencil ({}), {} × {} mm, {}, {}, {}{}{}",
        out.label(),
        format.name(),
        sel.profile.id,
        num(art.report.size_mm[0]),
        num(art.report.size_mm[1]),
        plural(s.paths as usize, "path"),
        plural(scene.bridges.len(), "bridge"),
        plural(s.islands as usize, "island"),
        if parts.is_empty() { String::new() } else { format!(", +{}", plural(parts.len(), "part")) },
        if forced { " (forced despite validation errors)" } else { "" }
    ));
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: crate::error::Exit::Ok })
}

/// The Stencil preview: material, cut windows and design edge,
/// Bridges (narrow ones dashed red against the Material's minimum) and
/// Islands, as SVG or PNG. Not a cutting file: never gated.
fn run_preview(
    ctx: &Ctx,
    a: &RenderArgs,
    sel: &Selection,
    scene: &knotwork_geom::Scene,
    spec: &StencilSpec,
    out: &Output,
    format: RenderFormat,
) -> CliResult<Outcome> {
    let build = || -> Result<(knotwork_geom::Scene, f64), knotwork_fab::Error> {
        let fallback;
        let material = match sel.material.as_ref() {
            Some(m) => m,
            None => {
                fallback = knotwork_fab::shipped_material("pet_190")
                    .cloned()
                    .ok_or(knotwork_fab::Error::Internal("pet_190"))?;
                &fallback
            }
        };
        let g = match knotwork_fab::stencil(scene, spec, material, &sel.profile) {
            Ok(g) => g,
            Err(knotwork_fab::Error::InvalidGeometry(_)) => {
                ctx.warn("the pencil offset would close a window; previewing without it");
                let no = StencilSpec { pencil_offset_mm: Some(0.0), ..spec.clone() };
                knotwork_fab::stencil(scene, &no, material, &sel.profile)?
            }
            Err(e) => return Err(e),
        };
        let min = material.min_bridge_mm.as_ref().map_or(1.5, |m| m.value);
        Ok((knotwork_fab::stencil_preview_scene(scene, &g), min))
    };
    let (preview, min_bridge) = build().map_err(|e| CliError::internal("export_failed", e.to_string()))?;
    let View::StencilPreview { material, paper, highlight_islands, highlight_bridges, .. } = View::stencil_preview()
    else {
        unreachable!()
    };
    let view =
        View::StencilPreview { material, paper, highlight_islands, highlight_bridges, min_bridge_mm: Some(min_bridge) };
    let opts = SvgOptions::default();
    let bytes = match format {
        RenderFormat::Svg => knotwork_render::to_svg(&preview, &view, &doc_style(scene), &opts)
            .map_err(|e| CliError::internal("render_failed", e.to_string()))?
            .into_bytes(),
        RenderFormat::Png => {
            let raster = RasterOptions { dpi: a.dpi, ..RasterOptions::default() };
            knotwork_render::to_png(&preview, &view, &doc_style(scene), &opts, &raster)
                .map_err(|e| CliError::internal("render_failed", e.to_string()))?
        }
        other => {
            return Err(CliError::usage(
                "format_not_renderable",
                format!("the stencil preview is svg or png, not {}", other.name()),
            ));
        }
    };
    out.write(&bytes)?;
    let f = preview.frame.unwrap_or(preview.bounds);
    ctx.note(format!(
        "{}: stencil preview {} ({}), {} × {} mm",
        out.label(),
        format.name(),
        sel.profile.id,
        num(f.width()),
        num(f.height())
    ));
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": purpose_id(Purpose::CutStencil),
        "view": "stencil",
        "profile": sel.profile.id,
        "material": sel.material.as_ref().map(|m| m.id.to_string()),
        "size_mm": [f.width(), f.height()],
    });
    Ok(Outcome { schema: "knot.render/1", body, forced: false, exit: crate::error::Exit::Ok })
}

/// The preview's Style: the default one (the preview paints material, not Strands).
fn doc_style(_scene: &knotwork_geom::Scene) -> knotwork_geom::Style {
    knotwork_geom::Style::default()
}
