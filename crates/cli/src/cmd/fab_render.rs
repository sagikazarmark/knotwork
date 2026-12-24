//! `knotwork render` for the Laser and Plotter Purposes: validate, gate and emit
//! SVG, PNG or DXF through `knotwork_fab::export`,
//! with `--kerf`, `--order`, `--layers`, `--engrave`, `--score`,
//! `--under-gap none|break|<mm>`, `--pen-width` and `--tool`.

use knotwork_fab::{
    CutOrder, ExportSettings, Format, LaserSpec, LayerSelection, PathOrder, PenGap, PlotterMode, PlotterSpec, Purpose,
    RegionParity, ScoreLines, Severity, Tool,
};
use knotwork_format::Document;
use knotwork_format::embed::{EmbedOptions, inject_svg, svg_payload};
use knotwork_geom::Scene;
use knotwork_render::RasterOptions;
use serde_json::{Value, json};

use crate::cli::{EngraveArg, OrderArg, RenderArgs, RenderFormat, ScoreArg, UnderGapArg, ViewArg};
use crate::cmd::check::{Selection, fab_scene, issue_lines, write_report};
use crate::cmd::presets::find_tool;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::fabconv::{purpose_id, report_json};
use crate::io::{self, Output};
use crate::units::{num, plural};

/// The Laser settings the render flags ask for: Regions engraved and
/// Centrelines scored by default, so a LightBurn file has its three layers;
/// `--under-gap none` scores whole Centrelines.
pub fn laser_spec(a: &RenderArgs) -> LaserSpec {
    let (engrave_regions, engrave_parity, engrave_ribbons) = match a.engrave {
        EngraveArg::Regions => (true, RegionParity::Both, false),
        EngraveArg::RegionsA => (true, RegionParity::A, false),
        EngraveArg::RegionsB => (true, RegionParity::B, false),
        EngraveArg::Ribbons => (false, RegionParity::Both, true),
        EngraveArg::None => (false, RegionParity::Both, false),
    };
    LaserSpec {
        kerf_mm: a.kerf,
        score_under_gaps: a.under_gap != Some(UnderGapArg::None),
        engrave_regions,
        engrave_parity,
        engrave_ribbons,
        score: match a.score {
            ScoreArg::Centrelines => ScoreLines::Centrelines,
            ScoreArg::Edges => ScoreLines::Edges,
            ScoreArg::None => ScoreLines::None,
        },
        layers: a.layers.unwrap_or(LayerSelection::ALL),
        shading: a.shading.spec(),
        cut_order: a.order.map(|o| match o {
            OrderArg::InnerFirst => CutOrder::InnerFirst,
            OrderArg::Strand | OrderArg::Layer => CutOrder::AsIs,
        }),
        ..LaserSpec::default()
    }
}

/// The Plotter settings the render flags ask for: pen centrelines (Draw)
/// unless `--layers` selects the cut layer without score/draw (knife).
pub fn plotter_spec(a: &RenderArgs, scene: &Scene) -> PlotterSpec {
    let knife = a.layers.is_some_and(|l| l.cut && !l.score);
    let o: f64 = scene.outline_mm.iter().filter(|v| v.is_finite()).sum();
    PlotterSpec {
        mode: if knife { PlotterMode::Cut } else { PlotterMode::Draw },
        order: match a.order {
            Some(OrderArg::InnerFirst) => PathOrder::InnerFirst,
            Some(OrderArg::Layer) => PathOrder::Layer,
            Some(OrderArg::Strand) | None => PathOrder::Strand,
        },
        under_gap: match a.under_gap {
            None | Some(UnderGapArg::None) => PenGap::None,
            // `break`: where the Ribbon's own under-gap ends.
            Some(UnderGapArg::Break) => PenGap::Mm(0.5 * scene.width_mm + scene.gap_mm + o),
            Some(UnderGapArg::Mm(d)) => PenGap::Mm(d),
        },
        pen_width_mm: a.pen_width,
        ..PlotterSpec::default()
    }
}

/// Resolves `--tool`.
pub fn tool_of(ctx: &Ctx, tool: Option<&str>) -> CliResult<Option<Tool>> {
    tool.map(|t| find_tool(ctx, t).map(|(t, _)| t)).transpose()
}

/// `--tool` on a non-fabrication render: the K01 findings as warnings and in
/// the JSON body (`tool`, `tool_issues`).
pub fn tool_warnings(ctx: &Ctx, a: &RenderArgs, scene: &Scene, body: &mut Value) -> CliResult<()> {
    let Some(tool) = tool_of(ctx, a.tool.as_deref())? else { return Ok(()) };
    let issues = knotwork_fab::tool_issues(scene, &tool);
    let mut report =
        knotwork_fab::ValidationReport::new(scene.purpose, "", [scene.bounds.width(), scene.bounds.height()]);
    report.issues = issues;
    for line in issue_lines(&report).lines() {
        ctx.warn(line.trim());
    }
    body["tool"] = json!(tool.id);
    body["tool_issues"] = serde_json::to_value(&report.issues).unwrap_or(Value::Null);
    Ok(())
}

/// Runs `knotwork render` for a Laser or Plotter Selection.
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
        RenderFormat::Dxf => Format::Dxf,
        RenderFormat::Svg | RenderFormat::Png => Format::Svg,
        other => return Err(CliError::not_in_build(format!("{} output for this purpose", other.name()))),
    };
    if matches!(a.view, ViewArg::Construction | ViewArg::Xray | ViewArg::Stencil) {
        ctx.warn(format!("--view {} does not apply to {} output; ignored", a.view.name(), purpose_id(sel.purpose)));
    }
    let scene = fab_scene(doc, sel.purpose, None)?;
    let tool = tool_of(ctx, a.tool.as_deref())?;
    let laser = laser_spec(a);
    let plotter = plotter_spec(a, &scene);
    if sel.purpose == Purpose::Laser && matches!(a.under_gap, Some(UnderGapArg::Mm(_))) {
        ctx.warn("--under-gap <mm> applies to plotter pens; the laser score breaks where the Ribbon's under-gap ends");
    }
    if sel.purpose == Purpose::Laser && laser.score == ScoreLines::Edges && laser.layers.cut && laser.layers.score {
        ctx.warn("--score edges runs along the cut outlines; add --layers score,engrave to score without cutting");
    }
    let settings = ExportSettings {
        style: doc.style.clone(),
        format: Some(fab_format),
        laser: Some(laser.clone()),
        plotter: Some(plotter.clone()),
        force: a.force,
        tool,
        ..ExportSettings::default()
    };
    let label = io::Input::parse(&a.input).label();
    let art = match knotwork_fab::export(&scene, sel.purpose, &sel.profile, sel.material.as_ref(), &settings) {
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
        Err(e @ knotwork_fab::Error::KerfTooLarge { .. }) => {
            return Err(CliError::validation("kerf_too_large", format!("{e}; lower --kerf or enlarge the design")));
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
    let mut embedded = false;
    let bytes = match format {
        RenderFormat::Svg => {
            let svg = String::from_utf8(art.bytes).map_err(|e| CliError::internal("export_failed", e.to_string()))?;
            // Embed the Document only where the Profile tolerates metadata (lasers; never cutting plotters).
            let may_embed = !a.no_embed && !sel.profile.forbidden.contains(knotwork_fab::Construct::Metadata);
            let svg = if may_embed {
                match svg_payload(doc, Some(&scene), &svg, &EmbedOptions::default()) {
                    Ok(p) => {
                        embedded = true;
                        inject_svg(&svg, &p)
                    }
                    Err(e) => {
                        ctx.warn(format!("Document not embedded: {e}"));
                        svg
                    }
                }
            } else {
                svg
            };
            svg.into_bytes()
        }
        RenderFormat::Png => {
            let svg = String::from_utf8(art.bytes).map_err(|e| CliError::internal("export_failed", e.to_string()))?;
            let raster = RasterOptions {
                dpi: a.dpi,
                background: Some(knotwork_geom::Rgba(255, 255, 255, 255)),
                ..Default::default()
            };
            knotwork_render::svg_to_png(&svg, &raster)
                .map_err(|e| CliError::internal("render_failed", e.to_string()))?
        }
        _ => art.bytes,
    };
    out.write(&bytes)?;
    let mode = match sel.purpose {
        Purpose::Plotter if plotter.mode == PlotterMode::Draw => "pen",
        Purpose::Plotter => "knife",
        _ => "laser",
    };
    let (kerf_mode, kerf_mm) = knotwork_fab::kerf_for(&laser, &sel.profile, sel.material.as_ref());
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": purpose_id(sel.purpose),
        "profile": sel.profile.id,
        "material": sel.material.as_ref().map(|m| m.id.to_string()),
        "mode": mode,
        "kerf": (sel.purpose == Purpose::Laser).then(|| json!({ "mode": kerf_mode.as_str(), "mm": kerf_mm })),
        "strands": scene.strands.len(),
        "size_mm": art.report.size_mm,
        "embedded": embedded,
        "notes": art.notes,
        "report": report,
    });
    let kerf = if sel.purpose == Purpose::Laser && kerf_mm > 0.0 {
        format!(", kerf {} mm {}", num(kerf_mm), kerf_mode.as_str())
    } else {
        String::new()
    };
    ctx.note(format!(
        "{}: {} ({}, {mode}), {} × {} mm, {}{kerf}{}",
        out.label(),
        format.name(),
        sel.profile.id,
        num(art.report.size_mm[0]),
        num(art.report.size_mm[1]),
        plural(scene.strands.len(), "strand"),
        if forced { " (forced despite validation errors)" } else { "" }
    ));
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: crate::error::Exit::Ok })
}
