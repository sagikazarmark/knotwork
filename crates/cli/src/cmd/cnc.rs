//! `knotwork render --purpose cnc`: the CNC
//! layers as SVG or DXF (`OUTLINE`, `VCARVE`, `INLAY_F`, `INLAY_M`), a PNG
//! preview of them, or the relief heightmap (`--format png --heightmap`),
//! through `knotwork_fab::export` with `--bit`, `--stock`, `--stop`, `--inlay`,
//! `--px-per-mm`, `--grey-bits`, `--rounded` and `--weave-height`.

use knotwork_fab::{CncSpec, ExportSettings, Format, Purpose, Severity, depth_table, shipped_profile};
use knotwork_format::Document;
use knotwork_render::RasterOptions;
use serde_json::{Value, json};

use crate::cli::{RenderArgs, RenderFormat, ViewArg};
use crate::cmd::check::{Selection, fab_scene, issue_lines, write_report};
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::fabconv::{purpose_id, report_json};
use crate::io::{self, Output};
use crate::units::{num, plural};

/// The CNC spec the flags ask for.
pub fn cnc_spec(a: &RenderArgs) -> CncSpec {
    a.cnc.spec()
}

/// Runs `knotwork render` for a CNC Selection.
pub fn run(
    ctx: &Ctx,
    a: &RenderArgs,
    doc: &Document,
    sel: Option<Selection>,
    out: &Output,
    format: RenderFormat,
) -> CliResult<Outcome> {
    let Some(mut sel) = sel else { return Err(CliError::internal("no_selection", "no Profile selected")) };
    // `--heightmap` applies to png output (a batch may mix it with svg and dxf).
    let heightmap = a.heightmap.heightmap && format == RenderFormat::Png;
    if a.heightmap.heightmap && !heightmap {
        ctx.warn(format!("--heightmap applies to png output; writing the {} layers", format.name()));
    }
    let fab_format = match format {
        RenderFormat::Svg => Format::Svg,
        RenderFormat::Dxf => Format::Dxf,
        RenderFormat::Png if heightmap => Format::Png,
        RenderFormat::Png => Format::Svg,
        other => {
            return Err(CliError::usage(
                "purpose_format_conflict",
                format!("{} output does not apply to the cnc purpose (svg, dxf, png)", other.name()),
            ));
        }
    };
    if !a.heightmap.heightmap
        && (a.heightmap.px_per_mm.is_some() || a.heightmap.grey_bits.is_some() || a.heightmap.rounded)
    {
        ctx.warn("--px-per-mm, --grey-bits and --rounded apply to --heightmap; ignored");
    }
    // Without --profile, the generic CNC Profile (OUTLINE/VCARVE layer names; svg, dxf, png).
    if a.profile.is_none()
        && !sel.profile.id.starts_with("generic_cnc")
        && let Some(p) = shipped_profile("generic_cnc")
    {
        sel.profile = p.clone();
    }
    if matches!(a.view, ViewArg::Construction | ViewArg::Xray | ViewArg::Stencil | ViewArg::Skeleton) {
        ctx.warn(format!("--view {} does not apply to cnc output; ignored", a.view.name()));
    }
    out.check(ctx, format != RenderFormat::Svg, a.force_tty)?;
    let scene = fab_scene(doc, Purpose::Cnc, None)?;
    let spec = cnc_spec(a);
    let hm = a.heightmap.spec(a.solid.weave_height);
    let settings = ExportSettings {
        style: doc.style.clone(),
        format: Some(fab_format),
        cnc: Some(spec.clone()),
        heightmap: Some(hm.clone()),
        force: a.force,
        tool: crate::cmd::fab_render::tool_of(ctx, a.tool.as_deref())?,
        ..ExportSettings::default()
    };
    let label = io::Input::parse(&a.input).label();
    let art = match knotwork_fab::export(&scene, Purpose::Cnc, &sel.profile, sel.material.as_ref(), &settings) {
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
        Err(e @ (knotwork_fab::Error::InvalidSetting(_) | knotwork_fab::Error::WrongGeometryMode { .. })) => {
            return Err(CliError::validation("cnc_invalid", e.to_string()));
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
    let bytes = match (format, heightmap) {
        (RenderFormat::Png, false) => {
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

    // The report body: layers, depths, inlay, heightmap.
    let stock = spec.stock_mm.or_else(|| sel.material.as_ref().and_then(knotwork_fab::Material::thickness));
    let depths: Vec<Value> = depth_table(&knotwork_fab::carved_widths(&scene, &spec), &spec, stock)
        .iter()
        .map(|r| {
            json!({
                "width_mm": r.width_mm, "bit_deg": r.bit_deg, "depth_mm": (r.depth_mm * 1000.0).round() / 1000.0,
                "selected": r.selected, "fits_stock": r.fits_stock,
            })
        })
        .collect();
    let layers = knotwork_fab::cnc_layers(&scene, &spec).ok();
    let counts = layers.as_ref().map(|l| {
        json!({ "outline": l.outline.len(), "vcarve": l.vcarve.len(), "inlay_f": l.inlay_f.len(), "inlay_m": l.inlay_m.len() })
    });
    let w = scene.width_mm;
    let inlay = spec.inlay.as_ref().map(|i| {
        json!({
            "glue_gap_mm": i.glue_gap_mm,
            "pocket_depth_mm": i.pocket_depth(w, spec.bit_deg),
            "start_depth_mm": i.start_depth(w, spec.bit_deg),
            "plug_width_mm": w - 2.0 * i.glue_gap_mm,
        })
    });
    let hm_json = heightmap.then(|| knotwork_fab::heightmap(&scene, &hm).ok()).flatten().map(|m| {
        json!({
            "size_px": [m.width_px, m.height_px], "px_per_mm": m.px_per_mm, "bits": hm.bit_depth.bits(),
            "max_height_mm": m.max_height_mm, "mm_per_level": m.mm_per_level(),
            "profile": if a.heightmap.rounded { "rounded" } else { "flat" },
        })
    });
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": purpose_id(Purpose::Cnc),
        "profile": sel.profile.id,
        "material": sel.material.as_ref().map(|m| m.id.to_string()),
        "mode": if heightmap { "heightmap" } else { "vectors" },
        "bit_deg": spec.bit_deg,
        "stock_mm": stock,
        "width_mm": w,
        "depths": depths,
        "layers": counts,
        "inlay": inlay,
        "heightmap": hm_json,
        "strands": scene.strands.len(),
        "size_mm": art.report.size_mm,
        "notes": art.notes,
        "report": report,
    });
    let d = knotwork_fab::vbit_depth(w, spec.bit_deg);
    let what = match (&layers, heightmap) {
        (_, true) => {
            let px = body["heightmap"]["size_px"]
                .as_array()
                .map_or(String::new(), |v| format!(", {} × {} px at {} px/mm", v[0], v[1], num(hm.px_per_mm)));
            format!("heightmap {}-bit{px}", hm.bit_depth.bits())
        }
        (Some(l), false) => {
            let mut s = format!(
                "{}, {}",
                plural(l.outline.len().max(l.inlay_f.len()), "outline"),
                plural(l.vcarve.len(), "v-carve path")
            );
            if !l.inlay_m.is_empty() {
                s.push_str(&format!(
                    ", inlay plug inset {} mm",
                    num(spec.inlay.as_ref().map_or(0.0, |i| i.glue_gap_mm))
                ));
            }
            s
        }
        (None, false) => String::from("no layers"),
    };
    ctx.note(format!(
        "{}: {} ({}), {} × {} mm, {what}; V-bit {}° depth {} mm{}",
        out.label(),
        format.name(),
        sel.profile.id,
        num(art.report.size_mm[0]),
        num(art.report.size_mm[1]),
        num(spec.bit_deg),
        num((d * 100.0).round() / 100.0),
        if forced { " (forced despite validation errors)" } else { "" }
    ));
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: crate::error::Exit::Ok })
}
