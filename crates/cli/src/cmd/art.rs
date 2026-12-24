//! `knotwork render` art outputs: layered PSD and per-layer
//! PNGs, mock previews (`--preview wall|stitched|engraved`), animations
//! (`--format gif|apng --anim …`) and the thermal-transfer preset
//! (`--thermal`, Profile `thermal_transfer`).

use knotwork_core::Source;
use knotwork_fab::{
    ChartMode, ChartSpec, EngraveFinish, EngravePreview, HeightmapSpec, Purpose, StitchPreview, ThermalMedia,
    ThermalSpec, TransferSheetSpec,
};
use knotwork_format::Document;
use knotwork_geom::{GeometryMode, LayoutOptions, Scene, layout};
use knotwork_render::{
    Anim, AnimationSpec, LayeredOptions, RasterOptions, RevealOrder, SvgOptions, View, WallPreview, encode_png,
};
use serde_json::{Value, json};

use crate::cli::{AnimArg, FinishArg, PreviewArg, RenderArgs, RenderFormat, ThermalMediaArg};
use crate::cmd::check::fab_scene;
use crate::cmd::presets::find_material;
use crate::cmd::render::geom_error;
use crate::cmd::stencil::part_path;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult, Exit};
use crate::fabconv::report_json;
use crate::io::{self, Output};
use crate::units::{num, plural};

fn render_error(e: knotwork_render::Error) -> CliError {
    match e {
        knotwork_render::Error::RasterTooLarge { .. } => {
            CliError::usage("raster_too_large", format!("{e}; lower --dpi or --size"))
        }
        e => CliError::internal("render_failed", e.to_string()),
    }
}

/// True when the flags ask for an art output of a Screen/Print render.
pub fn wants(a: &RenderArgs, format: RenderFormat) -> bool {
    matches!(format, RenderFormat::Psd | RenderFormat::Zip | RenderFormat::Gif | RenderFormat::Apng)
        || (format == RenderFormat::Png && (a.art.layered || a.art.preview.is_some()))
}

/// Flag checks that need no input.
pub fn preflight(ctx: &Ctx, a: &RenderArgs, format: RenderFormat) -> CliResult<()> {
    let art = &a.art;
    let animated = matches!(format, RenderFormat::Gif | RenderFormat::Apng);
    if art.anim_any() && !animated {
        return Err(CliError::usage("anim_needs_gif", "--anim, --marker and --no-loop apply to gif and apng output"));
    }
    if art.preview.is_some() && format != RenderFormat::Png {
        return Err(CliError::usage("preview_needs_png", "--preview writes png"));
    }
    if art.layered && format != RenderFormat::Png {
        ctx.warn("--layered applies to png output (psd and zip are always layered); ignored");
    }
    if art.layered && art.preview.is_some() {
        return Err(CliError::usage("preview_layered", "--preview and --layered do not combine"));
    }
    if art.finish.is_some() && art.preview != Some(PreviewArg::Engraved) {
        ctx.warn("--finish applies to --preview engraved; ignored");
    }
    if art.thermal_any() && !art.thermal {
        ctx.warn("--thermal-media, --line-weight and --no-mirror apply with --thermal; ignored");
    }
    if art.thermal {
        if !matches!(format, RenderFormat::Png | RenderFormat::Pdf) {
            return Err(CliError::usage("thermal_format", "--thermal writes png (1-bit pieces) or pdf"));
        }
        if a.purpose.is_some_and(|p| p != crate::cli::PurposeArg::Transfer) {
            return Err(CliError::usage(
                "purpose_format_conflict",
                "--thermal is a Transfer sheet (--purpose transfer)",
            ));
        }
        if art.preview.is_some() || art.layered {
            return Err(CliError::usage("thermal_art", "--thermal does not combine with --preview or --layered"));
        }
    }
    Ok(())
}

/// The Scene with Region fills when the Style draws Regions (Region
/// colouring or a Region pattern).
pub fn with_regions(scene: Scene, doc: &Document) -> Scene {
    let s = &doc.style;
    if matches!(s.colouring, knotwork_geom::Colouring::Region { .. }) || s.effects.region_pattern.is_some() {
        knotwork_geom::with_region_fills(scene)
    } else {
        scene
    }
}

/// Writes the art output of a laid-out Screen/Print render.
pub fn run(
    ctx: &Ctx,
    a: &RenderArgs,
    doc: &Document,
    scene: &Scene,
    view: &View,
    out: &Output,
    format: RenderFormat,
    mut body: Value,
) -> CliResult<Outcome> {
    let style = &doc.style;
    let svg_opts = SvgOptions { generator: None, ..SvgOptions::default() };
    match (format, a.art.preview) {
        (RenderFormat::Png, Some(kind)) => {
            let (img, name) = match kind {
                PreviewArg::Wall => {
                    let raster = RasterOptions { dpi: a.dpi, background: None, ..RasterOptions::default() };
                    let paint = knotwork_render::to_image(scene, &View::finished(), style, &svg_opts, &raster)
                        .map_err(render_error)?;
                    (knotwork_render::wall_preview(&paint, &WallPreview::default()), "wall")
                }
                PreviewArg::Stitched => (stitched(ctx, a, doc)?, "stitched"),
                PreviewArg::Engraved => {
                    let cnc = fab_scene(doc, Purpose::Cnc, None)?;
                    let spec = HeightmapSpec { px_per_mm: a.dpi / 25.4, ..HeightmapSpec::default() };
                    let map = knotwork_fab::heightmap(&cnc, &spec)
                        .map_err(|e| CliError::usage("heightmap_failed", format!("cannot build the relief: {e}")))?;
                    let finish = match a.art.finish.unwrap_or(FinishArg::Wood) {
                        FinishArg::Wood => EngraveFinish::Wood,
                        FinishArg::Metal => EngraveFinish::Metal,
                    };
                    (
                        knotwork_fab::engraved_preview(&map, &EngravePreview { finish, ..EngravePreview::default() }),
                        "engraved",
                    )
                }
            };
            let png = encode_png(&img).map_err(render_error)?;
            body["preview"] = json!(name);
            body["size_px"] = json!([img.width, img.height]);
            body["dpi"] = json!(img.dpi);
            body["embedded"] = json!(false);
            ctx.note(format!("{}: {name} preview, png {} × {} px", out.label(), img.width, img.height));
            out.write(&png)?;
        }
        (RenderFormat::Png | RenderFormat::Psd | RenderFormat::Zip, _) => {
            let lo = LayeredOptions {
                raster: RasterOptions { dpi: a.dpi, ..RasterOptions::default() },
                ..LayeredOptions::default()
            };
            let (layers, merged) =
                knotwork_render::layered_images(scene, style, &svg_opts, &lo).map_err(render_error)?;
            body["layers"] =
                json!(layers.iter().map(|l| json!({ "name": l.name, "visible": l.visible })).collect::<Vec<_>>());
            body["size_px"] = json!([merged.width, merged.height]);
            body["dpi"] = json!(a.dpi);
            body["embedded"] = json!(false);
            match format {
                RenderFormat::Psd => {
                    let bytes = knotwork_render::write_psd(&layers, &merged);
                    ctx.note(format!("{}: psd, {}", out.label(), plural(layers.len(), "layer")));
                    out.write(&bytes)?;
                }
                RenderFormat::Zip => {
                    let files = knotwork_render::layer_pngs(&layers).map_err(render_error)?;
                    ctx.note(format!("{}: zip of {}", out.label(), plural(files.len(), "layer PNG")));
                    out.write(&stored_zip(&files))?;
                }
                _ => {
                    let files = knotwork_render::layer_pngs(&layers).map_err(render_error)?;
                    let mut written = Vec::new();
                    for (name, png) in &files {
                        let stem = name.trim_end_matches(".png");
                        let o = part_path(out, &format!("-{stem}")).ok_or_else(|| {
                            CliError::usage("layered_needs_file", "--layered writes several files; give -o <path>.png")
                        })?;
                        o.write(png)?;
                        written.push(json!(o.label()));
                    }
                    ctx.note(format!("{}: {} layer PNGs", out.label(), files.len()));
                    body["files"] = json!(written);
                }
            }
        }
        (RenderFormat::Gif | RenderFormat::Apng, _) => {
            let (kind, order) = match a.art.anim.unwrap_or(AnimArg::RevealStrand) {
                AnimArg::RevealStrand => (Anim::Reveal, RevealOrder::ByStrand),
                AnimArg::RevealCrossing => (Anim::Reveal, RevealOrder::ByCrossing),
                AnimArg::Travel => {
                    (Anim::Travel { marker_mm: a.art.marker.unwrap_or(2.0 * scene.width_mm) }, RevealOrder::ByStrand)
                }
            };
            let spec = AnimationSpec {
                kind,
                order,
                duration_s: a.art.duration,
                fps: a.art.fps,
                loop_: !a.art.no_loop,
                hold_last_s: a.art.hold,
            };
            let frames: Vec<_> = knotwork_render::frames(scene, view, style, &svg_opts, &spec)
                .collect::<Result<_, _>>()
                .map_err(render_error)?;
            let raster = RasterOptions { dpi: a.dpi, background: style.background, ..RasterOptions::default() };
            let n = frames.len();
            let bytes = if format == RenderFormat::Gif {
                knotwork_render::to_gif(frames.into_iter(), &svg_opts, &raster, &spec)
            } else {
                knotwork_render::to_apng(frames.into_iter(), &svg_opts, &raster, &spec)
            }
            .map_err(render_error)?;
            body["frames"] = json!(n);
            body["fps"] = json!(spec.fps);
            if format == RenderFormat::Gif {
                body["delay_cs"] = json!(knotwork_render::gif_delay_cs(spec.fps));
            }
            body["dpi"] = json!(a.dpi);
            body["embedded"] = json!(false);
            ctx.note(format!("{}: {}, {} at {} fps", out.label(), format.name(), plural(n, "frame"), spec.fps));
            out.write(&bytes)?;
        }
        _ => unreachable!("checked by wants()"),
    }
    Ok(Outcome { schema: "knot.render/1", body, forced: false, exit: Exit::Ok })
}

/// The stitched preview of a Grid Design's chart (`--mode`, `--stitches`,
/// `--material`; 14-count Aida by default).
fn stitched(ctx: &Ctx, a: &RenderArgs, doc: &Document) -> CliResult<knotwork_render::RgbaImage> {
    let design = io::design(doc)?;
    let Source::Grid(grid) = &design.source else {
        return Err(CliError::validation("chart_needs_grid", "--preview stitched needs a Grid Design"));
    };
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    let mode = crate::cmd::chart::mode_of(ctx, a);
    let material = match (&mode, &a.material) {
        (ChartMode::Cross, Some(m)) => Some(find_material(ctx, m)?.0),
        (ChartMode::Cross, None) => Some(find_material(ctx, "aida_14")?.0),
        _ => None,
    };
    let mut spec = ChartSpec::for_grid(grid);
    if let Some((c, r, g)) = a.stitches {
        (spec.cell_st, spec.ribbon_st, spec.gap_st) = (c, r, g);
    }
    spec.mode = mode;
    spec.backstitch = !a.no_backstitch;
    let model = knotwork_fab::chart(grid, &knot, &spec, material.as_ref())
        .map_err(|e| CliError::usage("chart_settings", e.to_string()))?;
    let px = ((a.dpi / 300.0) * 14.0).round().clamp(6.0, 64.0) as u32;
    Ok(knotwork_fab::stitched_preview(&model, &StitchPreview { px_per_stitch: px, ..StitchPreview::default() }))
}

/// `--thermal` (or the `thermal_transfer` Profile): the Transfer sheet as
/// 1-bit PNG pieces at the printer dpi (OUT, or OUT_p01.png, … when split)
/// or as a PDF of the pieces.
pub fn thermal(ctx: &Ctx, a: &RenderArgs, doc: &Document, out: &Output, format: RenderFormat) -> CliResult<Outcome> {
    out.check(ctx, true, a.force_tty)?;
    let design = io::design(doc)?.clone();
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    let opts =
        LayoutOptions { mode: Some(GeometryMode::True), glyphs: crate::ctx::glyphs(), ..LayoutOptions::default() };
    let scene = layout(&knot, &design, &doc.style, Purpose::TransferSheet, &opts).map_err(geom_error)?;
    let dpi = a.dpi.round();
    if !(dpi == 203.0 || dpi == 300.0) {
        ctx.warn(format!("thermal printers print at 203 or 300 dpi; writing {} dpi", num(dpi)));
    }
    let media = match a.art.thermal_media.unwrap_or(ThermalMediaArg::Roll) {
        ThermalMediaArg::Roll => ThermalMedia::roll_8in5(),
        ThermalMediaArg::Letter => ThermalMedia::letter(),
        ThermalMediaArg::A4 => ThermalMedia::a4(),
    };
    let t = ThermalSpec {
        media,
        dpi: dpi.clamp(50.0, 2400.0) as u32,
        mirror: !a.art.no_mirror,
        line_mm: a.art.line_weight.unwrap_or(0.35),
        ..ThermalSpec::default()
    };
    let mut spec: TransferSheetSpec = t.clone().transfer();
    spec.print.force = a.force;
    spec.print.title = doc.meta.title.clone();
    let label = io::Input::parse(&a.input).label();
    let blocked = |r: &knotwork_fab::ValidationReport| -> CliError {
        for i in &r.issues {
            ctx.note(format!("  {:?} {}: {}", i.severity, i.code.as_str(), i.message_id));
        }
        let details = json!({ "report": report_json(r, Some(&label), false).unwrap_or(Value::Null) });
        CliError::validation(
            "validation_failed",
            format!(
                "{}; nothing written (use --force to write anyway)",
                knotwork_fab::Error::Blocked(Box::new(r.clone()))
            ),
        )
        .with_details(details)
    };
    let (files, report): (Vec<(Output, Vec<u8>)>, knotwork_fab::ValidationReport) = if format == RenderFormat::Pdf {
        let title = doc.meta.title.clone().unwrap_or_else(|| format!("Celtic knot — {}", scene.summary.source_label));
        match knotwork_fab::thermal_pdf(&scene, &spec, &title) {
            Ok(art) => (vec![(out.clone(), art.bytes)], art.report),
            Err(knotwork_fab::Error::Blocked(r)) => return Err(blocked(&r)),
            Err(e) => return Err(CliError::internal("export_failed", e.to_string())),
        }
    } else {
        match knotwork_fab::thermal_png(&scene, &spec) {
            Ok((pngs, plan)) => {
                let n = pngs.len();
                let mut files = Vec::with_capacity(n);
                for (k, png) in pngs.into_iter().enumerate() {
                    let o = if n == 1 {
                        out.clone()
                    } else {
                        part_path(out, &format!("_p{:02}", k + 1)).ok_or_else(|| {
                            CliError::usage("pieces_need_file", "the design splits into pieces; give -o <path>.png")
                        })?
                    };
                    files.push((o, png));
                }
                (files, plan.report)
            }
            Err(knotwork_fab::Error::Blocked(r)) => return Err(blocked(&r)),
            Err(e) => return Err(CliError::internal("export_failed", e.to_string())),
        }
    };
    let forced = report.has_errors();
    for i in &report.issues {
        let line = format!("{} {}", i.code.as_str(), i.message_id);
        match i.severity {
            knotwork_fab::Severity::Error => ctx.warn(format!("{line} (forced)")),
            knotwork_fab::Severity::Warning => ctx.warn(line),
            _ => ctx.info(line),
        }
    }
    for (o, bytes) in &files {
        o.write(bytes)?;
    }
    let report_v = report_json(&report, Some(&label), forced).map_err(|e| CliError::internal("report_failed", e))?;
    if let Some(path) = &a.report {
        crate::cmd::check::write_report(path, &report_v)?;
    }
    ctx.note(format!(
        "{}: thermal transfer {}, {} at {} dpi on {}, {} × {} mm{}",
        out.label(),
        format.name(),
        plural(
            files.len().max(report.summary.pages as usize),
            if format == RenderFormat::Pdf { "page" } else { "piece" }
        ),
        num(dpi),
        t.media.id,
        num(report.size_mm[0]),
        num(report.size_mm[1]),
        if t.mirror { ", mirrored" } else { "" }
    ));
    let body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": "transfer",
        "profile": knotwork_fab::THERMAL_PROFILE,
        "dpi": dpi,
        "media": t.media.id,
        "mirror": t.mirror,
        "line_mm": t.line_mm,
        "files": files.iter().map(|(o, _)| o.label()).collect::<Vec<_>>(),
        "pages": report.summary.pages,
        "size_mm": report.size_mm,
        "report": report_v,
        "embedded": false,
    });
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: Exit::Ok })
}

/// A ZIP of stored (uncompressed) files: PNGs are compressed already.
pub fn stored_zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    fn crc32(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for b in data {
            c ^= u32::from(*b);
            for _ in 0..8 {
                c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
            }
        }
        !c
    }
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let header = |sig: u32, central: bool, buf: &mut Vec<u8>| {
            buf.extend_from_slice(&sig.to_le_bytes());
            if central {
                buf.extend_from_slice(&20u16.to_le_bytes()); // made by
            }
            buf.extend_from_slice(&20u16.to_le_bytes()); // needed
            buf.extend_from_slice(&0u16.to_le_bytes()); // flags
            buf.extend_from_slice(&0u16.to_le_bytes()); // stored
            buf.extend_from_slice(&0u16.to_le_bytes()); // time
            buf.extend_from_slice(&0x21u16.to_le_bytes()); // date 1980-01-01
            buf.extend_from_slice(&crc.to_le_bytes());
            buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
            buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
            buf.extend_from_slice(&(name.len() as u16).to_le_bytes());
            buf.extend_from_slice(&0u16.to_le_bytes()); // extra
        };
        header(0x0403_4b50, false, &mut out);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        header(0x0201_4b50, true, &mut central);
        central.extend_from_slice(&[0; 6]); // comment len, disk, internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}
