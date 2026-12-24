//! `knotwork render --purpose chart`: a Grid Design as a
//! cross-stitch, knitting or bead chart — PDF (key page and chart pages), SVG
//! or PNG (the whole chart), or a word chart as text.

use knotwork_core::Source;
use knotwork_fab::{
    BeadKind, BeadSpec, ChartMode, ChartModel, ChartSpec, ExportSettings, Format, Gauge, Material, Purpose, Severity,
};
use knotwork_format::Document;
use knotwork_render::RasterOptions;
use serde_json::{Value, json};

use crate::cli::{ChartModeArg, RenderArgs, RenderFormat};
use crate::cmd::check::{Selection, fab_scene, issue_lines, write_report};
use crate::cmd::presets::find_material;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult, Exit};
use crate::fabconv::report_json;
use crate::io::{self, Output};
use crate::units::num;

/// The chart mode the flags ask for.
pub(crate) fn mode_of(ctx: &Ctx, a: &RenderArgs) -> ChartMode {
    let mode = a.mode.unwrap_or(ChartModeArg::Cross);
    if a.gauge.is_some() && mode != ChartModeArg::Knit {
        ctx.warn("--gauge applies to --mode knit; ignored");
    }
    if a.bead_size.is_some()
        && !matches!(mode, ChartModeArg::BeadPeyote | ChartModeArg::BeadBrick | ChartModeArg::BeadLoom)
    {
        ctx.warn("--bead-size applies to the bead modes; ignored");
    }
    let bead = |kind| {
        let mut b = BeadSpec::delica(kind);
        if let Some((d, l)) = a.bead_size {
            b.diameter_mm = d;
            b.length_mm = l;
        }
        ChartMode::Bead(b)
    };
    match mode {
        ChartModeArg::Cross => ChartMode::Cross,
        ChartModeArg::Knit => {
            let (st, rows) = a.gauge.unwrap_or((22.0, 30.0));
            ChartMode::Knit(Gauge::new(st, rows))
        }
        ChartModeArg::BeadPeyote => bead(BeadKind::Peyote),
        ChartModeArg::BeadBrick => bead(BeadKind::Brick),
        ChartModeArg::BeadLoom => bead(BeadKind::Loom),
    }
}

fn paper(a: &RenderArgs) -> CliResult<knotwork_fab::Paper> {
    let mut p = crate::cmd::render::parse_paper(a.paper.as_deref().unwrap_or("A4"))?;
    if let Some(m) = a.margin {
        p = p.with_margin(m);
    }
    Ok(p)
}

/// The chart's JSON summary (`knot.render/1` body members).
pub fn chart_json(m: &ChartModel) -> Value {
    let legend: Vec<Value> = m
        .legend
        .iter()
        .map(|r| {
            json!({
                "key": r.key.to_string(),
                "symbol": r.symbol.map(|s| knotwork_fab::SYMBOL_NAMES[s as usize]),
                "background": r.background,
                "colour": format!("#{:02x}{:02x}{:02x}", r.colour.0, r.colour.1, r.colour.2),
                "thread": r.thread.map(|t| json!({ "brand": t.brand, "code": t.code, "name": t.name })),
                "strands": r.strands,
                "count": r.count,
                "skeins": r.skeins,
            })
        })
        .collect();
    let r3 = |v: f64| (v * 1000.0).round() / 1000.0;
    json!({
        "mode": m.mode.name(),
        "cols": m.cols_st,
        "rows": m.rows_st,
        "pitch_mm": [r3(m.pitch_mm[0]), r3(m.pitch_mm[1])],
        "finished_mm": [r3(m.finished_mm[0]), r3(m.finished_mm[1])],
        "fabric_cut_mm": [r3(m.fabric_cut_mm[0]), r3(m.fabric_cut_mm[1])],
        "count_per_in": m.count_per_in,
        "fabric_table": m.fabric_table.iter().map(|f| json!({
            "count": f.count,
            "finished_mm": [r3(f.finished_mm[0]), r3(f.finished_mm[1])],
            "cut_mm": [r3(f.cut_mm[0]), r3(f.cut_mm[1])],
        })).collect::<Vec<_>>(),
        "legend": legend,
        "backstitch_segments": m.backstitch.len(),
        "backstitch_m": r3(m.backstitch_m),
        "chart_pages": m.pages.len(),
        "page_grid": m.page_grid,
    })
}

/// Runs `knotwork render --purpose chart`.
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
        RenderFormat::Pdf => Some(Format::Pdf),
        RenderFormat::Svg | RenderFormat::Png => Some(Format::Svg),
        RenderFormat::Txt => None,
        other => {
            return Err(CliError::usage(
                "purpose_format_conflict",
                format!("chart output is pdf, svg, png or txt, not {}", other.name()),
            ));
        }
    };
    out.check(ctx, matches!(format, RenderFormat::Pdf | RenderFormat::Png), a.force_tty)?;
    let design = io::design(doc)?;
    let Source::Grid(grid) = &design.source else {
        return Err(CliError::validation(
            "chart_needs_grid",
            "charts are drawn from Grid Designs (rows and columns of cells); this Document has another Source",
        ));
    };
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    let mode = mode_of(ctx, a);
    let material: Option<Material> = match (&mode, sel.material.clone()) {
        (ChartMode::Cross, Some(m)) if m.fabric.is_none() => {
            return Err(CliError::usage(
                "material_not_fabric",
                format!("{} is not a chart fabric; use aida_11, aida_14, aida_16 or aida_18", m.id),
            ));
        }
        (ChartMode::Cross, Some(m)) => Some(m),
        (ChartMode::Cross, None) => {
            ctx.info("no --material: 14-count Aida (aida_14)");
            Some(find_material(ctx, "aida_14")?.0)
        }
        (_, Some(m)) => {
            ctx.warn(format!("--material {} applies to cross stitch; ignored for --mode {}", m.id, mode.name()));
            None
        }
        (_, None) => None,
    };
    let mut spec = ChartSpec::for_grid(grid);
    if let Some((c, r, g)) = a.stitches {
        (spec.cell_st, spec.ribbon_st, spec.gap_st) = (c, r, g);
    }
    spec.mode = mode;
    spec.backstitch = !a.no_backstitch;
    spec.paper = paper(a)?;
    if let Some(t) = &doc.meta.title {
        spec.title = Some(t.clone());
    }
    let model = knotwork_fab::chart(grid, &knot, &spec, material.as_ref()).map_err(|e| match e {
        knotwork_fab::Error::InvalidSetting(m) | knotwork_fab::Error::MissingSetting(m) => {
            CliError::usage("chart_settings", m.to_string())
        }
        e => CliError::internal("chart_failed", e.to_string()),
    })?;
    let label = io::Input::parse(&a.input).label();
    // Validate and emit: pdf/svg through `export` (the gate), txt and png from the same report.
    let (bytes, report) = match fab_format {
        Some(f) => {
            let scene = fab_scene(doc, Purpose::Chart, None)?;
            let settings = ExportSettings {
                style: doc.style.clone(),
                format: Some(f),
                force: a.force,
                chart: Some(model.clone()),
                ..ExportSettings::default()
            };
            match knotwork_fab::export(&scene, Purpose::Chart, &sel.profile, material.as_ref(), &settings) {
                Ok(art) => (art.bytes, art.report),
                Err(knotwork_fab::Error::Blocked(report)) => return Err(blocked(ctx, a, &label, &report)?),
                Err(e @ knotwork_fab::Error::UnsupportedFormat { .. }) => {
                    return Err(CliError::usage("profile_format_conflict", e.to_string()));
                }
                Err(knotwork_fab::Error::FeatureDisabled(f)) => {
                    return Err(CliError::not_in_build(format!("{f} output")));
                }
                Err(e) => return Err(CliError::internal("export_failed", e.to_string())),
            }
        }
        None => {
            let report = knotwork_fab::chart_report(&model, material.as_ref());
            if report.has_errors() && !a.force {
                return Err(blocked(ctx, a, &label, &report)?);
            }
            (knotwork_fab::word_chart(&model).into_bytes(), report)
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
    let forced = report.has_errors();
    for i in &report.issues {
        let line = format!("{} {}", i.code.as_str(), i.message_id);
        match i.severity {
            Severity::Error => ctx.warn(format!("{line} (forced)")),
            Severity::Warning => ctx.warn(line),
            Severity::Note => ctx.info(line),
        }
    }
    let report_value =
        report_json(&report, Some(&label), forced).map_err(|e| CliError::internal("report_failed", e))?;
    if let Some(path) = &a.report {
        write_report(path, &report_value)?;
    }
    let bytes = if format == RenderFormat::Png {
        let svg = String::from_utf8(bytes).map_err(|e| CliError::internal("export_failed", e.to_string()))?;
        let raster = RasterOptions {
            dpi: a.dpi,
            background: Some(knotwork_geom::Rgba(255, 255, 255, 255)),
            ..Default::default()
        };
        knotwork_render::svg_to_png(&svg, &raster).map_err(|e| CliError::internal("render_failed", e.to_string()))?
    } else {
        bytes
    };
    out.write(&bytes)?;
    let mut body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": "chart",
        "profile": sel.profile.id,
        "material": material.as_ref().map(|m| m.id.to_string()),
        "stitches": { "cell": spec.cell_st, "ribbon": spec.ribbon_st, "gap": spec.gap_st },
        "strands": knot.strands().len(),
        "size_mm": report.size_mm,
        "notes": report.notes,
        "report": report_value,
    });
    body["chart"] = chart_json(&model);
    let unit = match model.mode {
        ChartMode::Bead(_) => "beads",
        _ => "stitches",
    };
    ctx.note(format!(
        "{}: {} chart ({}{}), {} × {} {unit}, {} × {} cm, {} colour{}, {} chart page{}{}",
        out.label(),
        format.name(),
        model.mode.name(),
        material.as_ref().map_or(String::new(), |m| format!(" on {}", m.id)),
        model.cols_st,
        model.rows_st,
        num(model.finished_mm[0].round() / 10.0),
        num(model.finished_mm[1].round() / 10.0),
        model.legend.iter().filter(|r| !r.background).count(),
        if model.legend.iter().filter(|r| !r.background).count() == 1 { "" } else { "s" },
        model.pages.len(),
        if model.pages.len() == 1 { "" } else { "s" },
        if forced { " (forced despite validation errors)" } else { "" }
    ));
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: Exit::Ok })
}

fn blocked(ctx: &Ctx, a: &RenderArgs, label: &str, report: &knotwork_fab::ValidationReport) -> CliResult<CliError> {
    let json = report_json(report, Some(label), false).unwrap_or(Value::Null);
    if let Some(path) = &a.report {
        write_report(path, &json)?;
    }
    ctx.note(issue_lines(report).trim_end());
    Ok(CliError::validation(
        "validation_failed",
        format!(
            "export blocked by {} validation error(s); nothing written (use --force to write anyway)",
            report.summary.errors
        ),
    )
    .with_details(json!({ "report": json })))
}
