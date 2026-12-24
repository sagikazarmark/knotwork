//! `knotwork nest`: several Designs and copies laid out
//! on a laser bed or cutter mat — each rendered for its Purpose, validated,
//! packed by `knotwork_fab::nest` and written one file per sheet.

use knotwork_fab::{
    ExportSettings, Layered, Nest, NestPart, NestSpec, NestStrategy, PlotterSpec, Purpose, Severity, Shading, kerf_for,
    laser_layers, nest, nest_layered, plotter_layers, sheet_svg, shipped_bed, shipped_profile,
};
use knotwork_geom::Scene;
use knotwork_render::RasterOptions;
use serde_json::{Value, json};

use crate::cli::{EngraveArg, NestArgs, NestFormat, NestStrategyArg, ScoreArg};
use crate::cmd::check::{fab_scene, issue_lines};
use crate::cmd::presets::{find_material, find_profile};
use crate::cmd::render::resize;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::fabconv::{purpose_id, report_json};
use crate::io::{self, Output};
use crate::units::{SizeSpec, num, parse_size, plural};

/// The sheet: a shipped bed id or `WxH` with a unit.
fn sheet_of(s: &str) -> CliResult<(String, f64, f64)> {
    if let Some(b) = shipped_bed(s) {
        return Ok((b.id.to_string(), b.w_mm, b.h_mm));
    }
    match parse_size(s) {
        Ok(SizeSpec::Fit(w, h)) => Ok((s.to_string(), w.mm(96.0), h.mm(96.0))),
        _ => Err(CliError::usage(
            "bad_bed",
            format!("unknown bed {s:?} (a bed id such as glowforge_perf, or WxH like 600x400mm)"),
        )),
    }
}

/// The path of sheet `i` of `n`: the output itself for one sheet, else `OUT_s01`, ….
fn sheet_path(out: &Output, i: u32, n: u32) -> Output {
    if n <= 1 {
        return out.clone();
    }
    let Output::Path(p) = out else { return out.clone() };
    let stem = p.file_stem().map_or_else(|| "nest".into(), |s| s.to_string_lossy().into_owned());
    let name = match p.extension() {
        Some(e) => format!("{stem}_s{:02}.{}", i + 1, e.to_string_lossy()),
        None => format!("{stem}_s{:02}", i + 1),
    };
    Output::Path(p.with_file_name(name))
}

/// One rendered input.
struct Part {
    input: String,
    scene: Scene,
    layered: Layered,
}

/// Runs `knotwork nest`.
pub fn run(ctx: &Ctx, a: &NestArgs) -> CliResult<Outcome> {
    let out = Output::parse(a.output.as_deref());
    let format = match a.format {
        Some(f) => f,
        None => match out.ext().as_deref() {
            Some("dxf") => NestFormat::Dxf,
            Some("png") => NestFormat::Png,
            _ => NestFormat::Svg,
        },
    };
    let profile = match &a.profile {
        Some(id) => find_profile(ctx, id)?.0,
        None => {
            shipped_profile("generic_laser").ok_or_else(|| CliError::internal("no_profile", "generic_laser"))?.clone()
        }
    };
    let purpose = if profile.serves(Purpose::Laser) {
        Purpose::Laser
    } else if profile.serves(Purpose::Plotter) {
        Purpose::Plotter
    } else {
        return Err(CliError::usage(
            "purpose_profile_conflict",
            format!("nest lays out laser and cutting-plotter jobs; the {} Profile serves neither", profile.id),
        ));
    };
    let material = a.material.as_deref().map(|m| find_material(ctx, m).map(|r| r.0)).transpose()?;
    let (bed_id, sw, sh) = match &a.bed {
        Some(b) => sheet_of(b)?,
        None => match &profile.bed {
            Some(b) => (b.id.to_string(), b.w_mm, b.h_mm),
            None => {
                return Err(CliError::usage(
                    "bed_needed",
                    format!("the {} Profile has no bed; give --bed (an id or WxH)", profile.id),
                ));
            }
        },
    };
    if format == NestFormat::Dxf && !profile.accepts(knotwork_fab::Format::Dxf) && profile.dxf.is_none() {
        return Err(CliError::usage(
            "profile_format_conflict",
            format!("the {} Profile does not write dxf", profile.id),
        ));
    }
    if purpose != Purpose::Laser && a.shading.any() {
        ctx.warn("--shading and --hatch-* apply to laser output; ignored");
    }
    out.check(ctx, format != NestFormat::Svg, a.force_tty)?;

    let shading: Option<Shading> = if purpose == Purpose::Laser { a.shading.spec() } else { None };
    let (engrave_regions, engrave_parity, engrave_ribbons) = match a.engrave {
        EngraveArg::Regions => (true, knotwork_fab::RegionParity::Both, false),
        EngraveArg::RegionsA => (true, knotwork_fab::RegionParity::A, false),
        EngraveArg::RegionsB => (true, knotwork_fab::RegionParity::B, false),
        EngraveArg::Ribbons => (false, knotwork_fab::RegionParity::Both, true),
        EngraveArg::None => (false, knotwork_fab::RegionParity::Both, false),
    };
    let laser = knotwork_fab::LaserSpec {
        kerf_mm: a.kerf,
        engrave_regions,
        engrave_parity,
        engrave_ribbons,
        score: match a.score {
            ScoreArg::Centrelines => knotwork_fab::ScoreLines::Centrelines,
            ScoreArg::Edges => knotwork_fab::ScoreLines::Edges,
            ScoreArg::None => knotwork_fab::ScoreLines::None,
        },
        shading,
        ..knotwork_fab::LaserSpec::default()
    };
    let plotter = PlotterSpec { mode: knotwork_fab::PlotterMode::Cut, ..PlotterSpec::default() };
    let (kerf_mode, kerf) = if purpose == Purpose::Laser {
        kerf_for(&laser, &profile, material.as_ref())
    } else {
        (knotwork_fab::KerfMode::None, 0.0)
    };
    // A baked kerf is in the geometry; a CAM kerf widens what the beam takes.
    let allowance = if kerf_mode == knotwork_fab::KerfMode::Cam { kerf } else { 0.0 };

    // Render and validate every input.
    let mut parts: Vec<Part> = Vec::new();
    let mut failed: Vec<Value> = Vec::new();
    for input in &a.inputs {
        let mut doc = io::load(ctx, input)?.doc;
        resize(&mut doc, a.size, None, a.keep.and_then(crate::cli::KeepArg::fab), 96.0)?;
        let scene = fab_scene(&doc, purpose, None)?;
        let settings = ExportSettings {
            style: doc.style.clone(),
            laser: Some(laser.clone()),
            plotter: Some(plotter.clone()),
            format: Some(knotwork_fab::Format::Svg),
            ..ExportSettings::default()
        };
        let report = knotwork_fab::validate(&scene, purpose, &profile, material.as_ref(), &settings);
        // The part's own bed fit is not the question here: the sheet is.
        let errors: Vec<_> = report
            .issues
            .iter()
            .filter(|i| i.severity == Severity::Error && i.code != knotwork_fab::CheckCode::C05)
            .collect();
        if !errors.is_empty() {
            ctx.note(format!("{input}:\n{}", issue_lines(&report).trim_end()));
            failed.push(
                json!({ "input": input, "report": report_json(&report, Some(input), a.force).unwrap_or(Value::Null) }),
            );
        }
        let layered = match purpose {
            Purpose::Plotter => plotter_layers(&scene, &plotter, &profile, material.as_ref()),
            _ => laser_layers(&scene, &laser, &profile, material.as_ref()),
        }
        .map_err(|e| CliError::validation("export_failed", format!("{input}: {e}")))?;
        parts.push(Part { input: input.clone(), scene, layered });
    }
    if !failed.is_empty() && !a.force {
        return Err(CliError::validation(
            "validation_failed",
            format!(
                "{} validation error(s); nothing written (use --force to write anyway)",
                plural(failed.len(), "input with")
            ),
        )
        .with_details(json!({ "failed": failed })));
    }

    // Pack.
    let spacing = a.spacing.unwrap_or(2.0).max(2.0 * kerf);
    if a.spacing.is_some_and(|s| s < 2.0 * kerf) {
        ctx.warn(format!("--spacing raised to {} mm (twice the kerf)", num(spacing)));
    }
    let spec = NestSpec {
        spacing_mm: spacing,
        margin_mm: a.margin,
        rotate: !a.no_rotate,
        strategy: match a.strategy {
            NestStrategyArg::Shelf => NestStrategy::Shelf,
            NestStrategyArg::BottomLeft => NestStrategy::BottomLeft,
        },
        ..NestSpec::sheet(sw, sh)
    };
    let copies = a.copies as usize;
    let index: Vec<usize> = (0..parts.len()).flat_map(|i| std::iter::repeat_n(i, copies)).collect();
    let nest_parts: Vec<NestPart> = index.iter().map(|&i| NestPart::of_layered(&parts[i].layered, allowance)).collect();
    let n: Nest = nest(&nest_parts, &spec).map_err(|e| CliError::usage("bad_sheet", e.to_string()))?;
    if !n.unplaced.is_empty() && !a.force {
        let names: Vec<&str> = n.unplaced.iter().map(|&k| parts[index[k]].input.as_str()).collect();
        return Err(CliError::validation(
            "part_too_large",
            format!(
                "{} do not fit a {} × {} mm sheet with a {} mm margin: {} (use --force to write the rest)",
                plural(n.unplaced.len(), "part"),
                num(sw),
                num(sh),
                num(a.margin),
                names.join(", ")
            ),
        ));
    }
    if matches!(out, Output::Stdout) && n.sheets > 1 {
        return Err(CliError::usage(
            "several_sheets",
            format!("{} sheets need -o OUT (written as OUT_s01, …)", n.sheets),
        ));
    }

    // Write one file per sheet.
    let layered: Vec<&Layered> = index.iter().map(|&i| &parts[i].layered).collect();
    let mut sheets_json = Vec::new();
    for s in 0..n.sheets {
        let laid = nest_layered(&layered, &n, s, &spec, allowance);
        let bytes = match format {
            NestFormat::Dxf => knotwork_fab::profile_dxf(&laid, &profile, 0.02)
                .map_err(|e| CliError::internal("export_failed", e.to_string()))?,
            NestFormat::Svg | NestFormat::Png => {
                let svg = sheet_svg(&parts[0].scene, &laid, &profile, shading.is_some())
                    .map_err(|e| CliError::internal("export_failed", e.to_string()))?;
                if format == NestFormat::Png {
                    let raster = RasterOptions {
                        dpi: a.dpi,
                        background: Some(knotwork_geom::Rgba(255, 255, 255, 255)),
                        ..Default::default()
                    };
                    knotwork_render::svg_to_png(&svg, &raster)
                        .map_err(|e| CliError::internal("render_failed", e.to_string()))?
                } else {
                    svg.into_bytes()
                }
            }
        };
        let o = sheet_path(&out, s, n.sheets);
        o.write(&bytes)?;
        sheets_json.push(json!({
            "output": o.label(),
            "parts": n.on_sheet(s).count(),
            "utilisation": (n.utilisation[s as usize] * 1000.0).round() / 1000.0,
        }));
    }
    let placements: Vec<Value> = n
        .placements
        .iter()
        .map(|p| {
            json!({
                "input": parts[index[p.part]].input,
                "copy": p.part % copies + 1,
                "sheet": p.sheet + 1,
                "x_mm": (p.x_mm * 1000.0).round() / 1000.0,
                "y_mm": (p.y_mm * 1000.0).round() / 1000.0,
                "w_mm": (p.w_mm * 1000.0).round() / 1000.0,
                "h_mm": (p.h_mm * 1000.0).round() / 1000.0,
                "rotated": p.rotated,
            })
        })
        .collect();
    let unplaced: Vec<&str> = n.unplaced.iter().map(|&k| parts[index[k]].input.as_str()).collect();
    let forced = !failed.is_empty() || !unplaced.is_empty();
    let body = json!({
        "inputs": a.inputs,
        "output": out.label(),
        "format": format.name(),
        "purpose": purpose_id(purpose),
        "profile": profile.id,
        "material": material.as_ref().map(|m| m.id.to_string()),
        "bed": { "id": bed_id, "w_mm": sw, "h_mm": sh },
        "strategy": match spec.strategy { NestStrategy::Shelf => "shelf", NestStrategy::BottomLeft => "bottom-left" },
        "spacing_mm": spacing,
        "margin_mm": a.margin,
        "kerf": { "mode": kerf_mode.as_str(), "mm": kerf },
        "sheets": sheets_json,
        "placements": placements,
        "unplaced": unplaced,
        "failed": failed,
    });
    let util: Vec<String> = n.utilisation.iter().map(|u| format!("{} %", num((u * 1000.0).round() / 10.0))).collect();
    ctx.note(format!(
        "{}: {} on {} {} × {} mm ({}), {} of {}, utilisation {}{}",
        out.label(),
        plural(n.placements.len(), "part"),
        plural(n.sheets as usize, "sheet"),
        num(sw),
        num(sh),
        bed_id,
        format.name(),
        profile.id,
        util.join(", "),
        if forced { " (forced)" } else { "" }
    ));
    Ok(Outcome { schema: "knot.nest/1", body, forced, exit: crate::error::Exit::Ok })
}
