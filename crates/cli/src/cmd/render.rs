//! `knotwork render`: Document → Knot → Scene → SVG | PNG | PDF | DXF.

use knotwork_core::Source;
use knotwork_fab::batch::{Keep, SizeBase, SizeStep, SizeTarget};
use knotwork_fab::{Orientation, Paper, PrintSpec, TilingSpec, TransferSheetSpec};
use knotwork_format::Document;
use knotwork_format::embed::{EmbedError, EmbedOptions, inject_png, inject_svg, png_chunk, svg_payload};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Quantity, Scene, Style, UnitContext, Warning, layout};
use knotwork_render::{RasterOptions, SvgOptions, UnderGap, View, display_list, to_png, write_svg};
use serde_json::{Value, json};

use crate::cli::{BoxLayoutArg, KeepArg, PurposeArg, RenderArgs, RenderFormat, UnderGapArg, ViewArg};
use crate::cmd::check::{purpose_of, select, write_report};
use crate::cmd::presets::find_style;
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::fabconv::report_json;
use crate::io::{self, Output};
use crate::units::{Length, SizeSpec, num, parse_size, plural};

/// Runs `knotwork render`.
pub fn run(ctx: &Ctx, a: &RenderArgs) -> CliResult<Outcome> {
    let out = Output::parse(a.output.as_deref());
    let format = preflight(ctx, a, &out)?;
    // Load and apply --style / --size / --cell / --keep.
    let mut doc = io::load(ctx, &a.input)?.doc;
    if let Some(s) = &a.style {
        let (style, id) = find_style(ctx, s)?;
        ctx.info(format!("style {id}"));
        doc.style = style;
        doc.style_preset = Some(id);
    }
    resize(&mut doc, a.size, a.cell, a.keep.and_then(KeepArg::fab), a.dpi)?;
    render_document(ctx, a, &doc, &out, format)
}

/// The output format of a render and the checks that need no input: `tex`
/// and the Solid, CNC and Chart formats, `px` sizes, the stencil view's Purpose.
pub(crate) fn preflight(ctx: &Ctx, a: &RenderArgs, out: &Output) -> CliResult<RenderFormat> {
    let format = match a.format {
        Some(f) => f,
        None => match out.ext() {
            Some(e) => RenderFormat::from_ext(&e).unwrap_or_else(|| {
                ctx.warn(format!("unknown output extension .{e}; writing svg (use --format)"));
                RenderFormat::Svg
            }),
            None => RenderFormat::Svg,
        },
    };
    match format {
        RenderFormat::Tex => {
            return Err(CliError::usage(
                "format_not_renderable",
                "tex (TikZ) is a Document-level export; use `knotwork convert --format tex`",
            ));
        }
        RenderFormat::Glb => {
            return Err(CliError::not_in_build("glb output (use 3mf, stl or obj)"));
        }
        RenderFormat::Stl | RenderFormat::ThreeMf | RenderFormat::Obj | RenderFormat::Blender
            if a.purpose.is_some_and(|p| p != PurposeArg::Solid) =>
        {
            return Err(CliError::usage(
                "purpose_format_conflict",
                format!("{} output needs --purpose solid", format.name()),
            ));
        }
        RenderFormat::Stl | RenderFormat::ThreeMf | RenderFormat::Obj | RenderFormat::Blender => {}
        RenderFormat::Txt if a.purpose != Some(PurposeArg::Chart) => {
            return Err(CliError::usage("purpose_format_conflict", "txt (a word chart) needs --purpose chart"));
        }
        RenderFormat::Svg | RenderFormat::Png | RenderFormat::Pdf | RenderFormat::Dxf | RenderFormat::Txt => {}
        RenderFormat::Psd | RenderFormat::Zip | RenderFormat::Gif | RenderFormat::Apng => {
            if a.purpose.is_some_and(|p| !matches!(p, PurposeArg::Screen | PurposeArg::Print)) {
                return Err(CliError::usage(
                    "purpose_format_conflict",
                    format!("{} output draws the Finished knot (--purpose screen or print)", format.name()),
                ));
            }
        }
    }
    crate::cmd::art::preflight(ctx, a, format)?;
    if format != RenderFormat::Png && a.size.is_some_and(SizeSpec::is_px) {
        return Err(CliError::usage("px_size_not_png", "pixel sizes (px) apply to png output only; use mm or in"));
    }
    if a.view == ViewArg::Stencil && a.purpose.is_some_and(|p| p != PurposeArg::Stencil) {
        return Err(CliError::usage("view_purpose_conflict", "the stencil preview view needs --purpose stencil"));
    }
    let solid = a.purpose == Some(PurposeArg::Solid)
        || matches!(format, RenderFormat::Stl | RenderFormat::ThreeMf | RenderFormat::Obj | RenderFormat::Blender);
    if !solid {
        let s = &a.solid;
        for (given, flag) in [
            (a.ring.is_some(), "--ring"),
            (s.section.is_some(), "--section"),
            (s.thickness.is_some(), "--thickness"),
            (s.weave_height.is_some() && !a.heightmap.heightmap, "--weave-height"),
            (s.base_band.is_some(), "--base-band"),
            (s.mesh_resolution.is_some(), "--mesh-resolution"),
        ] {
            if given {
                ctx.warn(format!("{flag} applies to --purpose solid; ignored"));
            }
        }
    }
    if a.purpose != Some(PurposeArg::Chart) {
        for (given, flag) in [
            (a.mode.is_some(), "--mode"),
            (a.gauge.is_some(), "--gauge"),
            (a.bead_size.is_some(), "--bead-size"),
            (a.stitches.is_some(), "--stitches"),
            (a.no_backstitch, "--no-backstitch"),
        ] {
            if given {
                ctx.warn(format!("{flag} applies to --purpose chart; ignored"));
            }
        }
    }
    if a.depth_annotations.is_some() || a.box_wrap.is_some() {
        let flag = if a.box_wrap.is_some() { "--box-wrap" } else { "--depth-annotations" };
        if format != RenderFormat::Pdf
            || a.purpose.is_some_and(|p| !matches!(p, PurposeArg::Print | PurposeArg::Transfer))
        {
            return Err(CliError::usage(
                "print_only_flag",
                format!("{flag} applies to pdf output with --purpose print or transfer"),
            ));
        }
        if a.box_wrap.is_some() && a.tile {
            return Err(CliError::usage("box_wrap_tile", "--box-wrap lays out its own pages; drop --tile"));
        }
    }
    Ok(format)
}

/// Renders a loaded (and resized) Document per the render flags: Purpose,
/// Profile and Material selection, layout, emission, validation gate and
/// write. `a.input` only labels the reports; `a.size`, `a.cell`, `a.style`
/// and `a.keep` are not applied here. `render`, `batch` and `watch` share it.
pub(crate) fn render_document(
    ctx: &Ctx,
    a: &RenderArgs,
    doc: &Document,
    out: &Output,
    format: RenderFormat,
) -> CliResult<Outcome> {
    // The thermal-transfer preset (also implied by its Profile below).
    if a.art.thermal {
        return crate::cmd::art::thermal(ctx, a, doc, out, format);
    }
    // Purpose, Profile, Material: a Profile implies its Purpose.
    let fallback = match format {
        RenderFormat::Pdf => Purpose::Print,
        RenderFormat::Dxf => Purpose::Laser,
        RenderFormat::Stl | RenderFormat::ThreeMf | RenderFormat::Obj | RenderFormat::Blender => Purpose::Solid,
        _ => Purpose::Screen,
    };
    let fab_purpose_flag = matches!(
        a.purpose,
        Some(
            PurposeArg::Stencil
                | PurposeArg::Laser
                | PurposeArg::Plotter
                | PurposeArg::Cnc
                | PurposeArg::Solid
                | PurposeArg::Chart
        )
    );
    let fab_format = match format {
        RenderFormat::Dxf => Some(knotwork_fab::Format::Dxf),
        RenderFormat::ThreeMf | RenderFormat::Blender => Some(knotwork_fab::Format::ThreeMf),
        RenderFormat::Stl => Some(knotwork_fab::Format::Stl),
        RenderFormat::Obj => Some(knotwork_fab::Format::Obj),
        _ => None,
    };
    let selection = if a.profile.is_some() || a.material.is_some() || fab_purpose_flag || fab_format.is_some() {
        // render ignores the Document's own fabrication block: flags only.
        let mut flags_only = doc.clone();
        flags_only.fabrication = None;
        Some(select(ctx, &flags_only, a.purpose, a.profile.as_deref(), a.material.as_deref(), fallback, fab_format)?)
    } else {
        None
    };
    let purpose = selection.as_ref().map_or_else(|| a.purpose.map_or(fallback, purpose_of), |s| s.purpose);
    if selection.as_ref().is_some_and(|s| s.profile.id == knotwork_fab::THERMAL_PROFILE) {
        if !matches!(format, RenderFormat::Png | RenderFormat::Pdf) {
            return Err(CliError::usage("thermal_format", "the thermal_transfer Profile writes png or pdf"));
        }
        return crate::cmd::art::thermal(ctx, a, doc, out, format);
    }
    let purpose_arg = a.purpose.unwrap_or(match purpose {
        Purpose::Screen => PurposeArg::Screen,
        Purpose::Print => PurposeArg::Print,
        Purpose::TransferSheet => PurposeArg::Transfer,
        Purpose::CutStencil => PurposeArg::Stencil,
        Purpose::Laser => PurposeArg::Laser,
        Purpose::Plotter => PurposeArg::Plotter,
        Purpose::Cnc => PurposeArg::Cnc,
        Purpose::Solid => PurposeArg::Solid,
        Purpose::Chart => PurposeArg::Chart,
    });
    if purpose != Purpose::Cnc && (a.cnc.any() || a.heightmap.any()) {
        ctx.warn("--bit, --stock, --stop, --inlay and --heightmap apply to --purpose cnc; ignored");
    }
    if purpose != Purpose::Laser && a.shading.any() {
        ctx.warn("--shading and --hatch-* apply to laser output; ignored");
    }
    match purpose {
        // Meshes (3mf, stl, obj) and Blender curves.
        Purpose::Solid => return crate::cmd::solid::run(ctx, a, doc, selection, out, format),
        // Stitch, knitting and bead charts from the Grid Source.
        Purpose::Chart => return crate::cmd::chart::run(ctx, a, doc, selection, out, format),
        // Laser and Plotter write svg, png and dxf.
        Purpose::Laser | Purpose::Plotter => {
            out.check(ctx, format != RenderFormat::Svg, a.force_tty)?;
            return crate::cmd::fab_render::run(ctx, a, doc, selection, out, format);
        }
        // Cut stencils write svg and dxf (and the Stencil preview as svg or png).
        Purpose::CutStencil => {
            out.check(ctx, format != RenderFormat::Svg, a.force_tty)?;
            return crate::cmd::stencil::run(ctx, a, doc, selection, out, format);
        }
        // CNC layers (svg, dxf, a png preview) and the heightmap png.
        Purpose::Cnc => return crate::cmd::cnc::run(ctx, a, doc, selection, out, format),
        Purpose::Screen | Purpose::Print | Purpose::TransferSheet => {}
    }
    if format == RenderFormat::Dxf {
        return Err(CliError::usage(
            "purpose_format_conflict",
            "dxf output needs --purpose stencil, laser, plotter or cnc",
        ));
    }
    if format == RenderFormat::Pdf && purpose == Purpose::Screen {
        return Err(CliError::usage("purpose_format_conflict", "pdf output needs --purpose print or transfer"));
    }
    if format != RenderFormat::Pdf {
        for (given, flag) in [
            (a.paper.is_some(), "--paper"),
            (a.margin.is_some(), "--margin"),
            (a.mirror, "--mirror"),
            (a.no_scale_bar, "--no-scale-bar"),
            (a.report.is_some(), "--report"),
            (a.strict, "--strict"),
        ] {
            if given {
                ctx.warn(format!("{flag} applies to pdf and dxf output only; ignored"));
            }
        }
        if a.tile {
            return Err(CliError::not_in_build("--tile for svg/png (periodic tiles)"));
        }
    } else if a.embed {
        ctx.warn("--embed applies to svg and png; pdf output carries no embedded Document");
    }
    if a.kerf.is_some() {
        ctx.warn("--kerf applies to laser output only; ignored");
    }
    if a.view != ViewArg::Skeleton && a.under_gap.is_some_and(|g| g != UnderGapArg::None) {
        ctx.warn("--under-gap applies to --view skeleton only; ignored");
    }
    if a.view == ViewArg::Skeleton && matches!(a.under_gap, Some(UnderGapArg::Mm(_))) {
        ctx.warn("--under-gap <mm> applies to --purpose plotter; breaking at the Ribbon's own under-gaps");
    }
    for (given, flag) in
        [(a.layers.is_some(), "--layers"), (a.order.is_some_and(|o| o != crate::cli::OrderArg::Strand), "--order")]
    {
        if given {
            ctx.warn(format!("{flag} applies to laser and plotter output only; ignored"));
        }
    }
    let binary = format != RenderFormat::Svg;
    out.check(ctx, binary, a.force_tty)?;

    // Build: Design → Knot → Scene.
    let design = io::design(doc)?.clone();
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    ctx.info(format!("woven: {} strands, {} crossings", knot.strands().len(), knot.crossings().len()));
    let mode = (a.view == ViewArg::Xray || purpose == Purpose::TransferSheet).then_some(GeometryMode::True);
    let opts = LayoutOptions { mode, glyphs: crate::ctx::glyphs(), ..LayoutOptions::default() };
    let scene = layout(&knot, &design, &doc.style, purpose, &opts).map_err(geom_error)?;
    let scene = crate::cmd::art::with_regions(scene, doc);
    ctx.info(format!("laid out: {} items, {:?} mode", scene.items.len(), scene.mode));
    for w in &scene.warnings {
        // The default Style (0.30 cell) sits just above the touching threshold
        // (≈ 0.293 cell), so this one is informational unless asked for.
        if matches!(w, Warning::TouchingWidth { .. }) {
            ctx.info(geom_warning(w));
        } else {
            ctx.warn(geom_warning(w));
        }
    }

    let view = match a.view {
        ViewArg::Finished => View::finished(),
        ViewArg::Skeleton => View::skeleton(match a.under_gap {
            None | Some(UnderGapArg::None) => UnderGap::None,
            Some(UnderGapArg::Break | UnderGapArg::Mm(_)) => UnderGap::Break,
        }),
        ViewArg::Construction => View::construction_from(&doc.style.construction),
        ViewArg::Xray => View::xray(),
        ViewArg::Stencil => {
            return Err(CliError::usage("view_purpose_conflict", "the stencil preview view needs --purpose stencil"));
        }
    };
    let embed = !a.no_embed;
    let mut body = json!({
        "input": a.input,
        "output": out.label(),
        "format": format.name(),
        "purpose": purpose_arg.name(),
        "view": a.view.name(),
        "cell_mm": scene_cell(&doc.style),
        "strands": knot.strands().len(),
        "crossings": knot.crossings().len(),
        "validity": scene.summary.validity,
        "warnings": scene.warnings.iter().map(geom_warning).collect::<Vec<_>>(),
    });
    crate::cmd::fab_render::tool_warnings(ctx, a, &scene, &mut body)?;
    if crate::cmd::art::wants(a, format) {
        return crate::cmd::art::run(ctx, a, doc, &scene, &view, out, format, body);
    }
    let mut forced = false;
    let bytes = match format {
        RenderFormat::Svg => {
            let svg_opts = SvgOptions::default();
            let list = display_list(&scene, &view, &doc.style, &svg_opts).map_err(render_error)?;
            render_warnings(ctx, &list.warnings, &mut body);
            let svg = write_svg(&list, &svg_opts);
            body["size_mm"] = json!([list.size.width, list.size.height]);
            let svg = if embed { embed_svg(ctx, doc, &scene, svg, &mut body)? } else { svg };
            body["embedded"] = json!(embed && body["embed_skipped"].is_null());
            ctx.note(format!(
                "{}: svg {} × {} mm, {}, {}",
                out.label(),
                num(list.size.width),
                num(list.size.height),
                plural(knot.strands().len(), "strand"),
                plural(knot.crossings().len(), "crossing")
            ));
            svg.into_bytes()
        }
        RenderFormat::Png => {
            let svg_opts = SvgOptions::default();
            let list = display_list(&scene, &view, &doc.style, &svg_opts).map_err(render_error)?;
            render_warnings(ctx, &list.warnings, &mut body);
            let raster = RasterOptions { dpi: a.dpi, background: doc.style.background, ..RasterOptions::default() };
            let (w, h) = knotwork_render::png_size(list.size, a.dpi);
            let png = to_png(&scene, &view, &doc.style, &svg_opts, &raster).map_err(render_error)?;
            body["size_mm"] = json!([list.size.width, list.size.height]);
            body["size_px"] = json!([w, h]);
            body["dpi"] = json!(a.dpi);
            let png = if embed { embed_png(ctx, doc, &scene, png, &mut body)? } else { png };
            body["embedded"] = json!(embed && body["embed_skipped"].is_null());
            ctx.note(format!(
                "{}: png {w} × {h} px at {} dpi ({} × {} mm)",
                out.label(),
                num(a.dpi),
                num(list.size.width),
                num(list.size.height)
            ));
            png
        }
        RenderFormat::Pdf => {
            let (bytes, f) = pdf(ctx, a, doc, &scene, view, purpose, out, &mut body)?;
            forced = f;
            bytes
        }
        _ => unreachable!("rejected above"),
    };
    out.write(&bytes)?;
    ctx.info(format!("wrote {} bytes to {}", bytes.len(), out.label()));
    Ok(Outcome { schema: "knot.render/1", body, forced, exit: crate::error::Exit::Ok })
}

/// The cell pitch in mm (for the report).
fn scene_cell(style: &Style) -> Value {
    knotwork_geom::resolve(style.cell, &UnitContext::default()).map_or(Value::Null, |v| json!(v))
}

/// The numbers a size run scales from (`knotwork_fab::batch::SizeBase`): the
/// Document's cell, Width and Gap in mm and its extent in cells.
pub(crate) fn size_base(doc: &Document) -> CliResult<SizeBase> {
    let r = knotwork_geom::resolve_style(&doc.style, Purpose::Screen)
        .map_err(|e| CliError::io("invalid_style", format!("cannot resolve the Style: {e}")))?;
    let (cols, rows) = match &doc.design.source {
        Source::Grid(g) => (f64::from(g.cols), g.rows.to_f64()),
        Source::Free(f) => {
            let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for v in f.vertices.values() {
                x0 = x0.min(v.pos[0]);
                y0 = y0.min(v.pos[1]);
                x1 = x1.max(v.pos[0]);
                y1 = y1.max(v.pos[1]);
            }
            let tiny = 1e-9;
            (((x1 - x0) / r.cell_mm).max(tiny), ((y1 - y0) / r.cell_mm).max(tiny))
        }
        _ => return Err(CliError::not_in_build("resizing this Source kind")),
    };
    Ok(SizeBase { cell_mm: r.cell_mm, cols, rows, width_mm: r.width_mm, gap_mm: r.gap_mm, surface_dia_mm: None })
}

/// The fab target of a CLI size (px at `dpi`).
pub(crate) fn size_target(size: SizeSpec, dpi: f64) -> SizeTarget {
    match size {
        SizeSpec::Longest(l) => SizeTarget::Longest { mm: l.mm(dpi) },
        SizeSpec::Fit(w, h) => SizeTarget::Fit { w_mm: w.mm(dpi), h_mm: h.mm(dpi) },
    }
}

/// Applies one size step: the geometry through [`apply_size`] (or the cell
/// for `--cell`), then — unless `keep` is `None` — Width and Gap in mm from
/// the step.
pub(crate) fn apply_step(
    doc: &mut Document,
    size: Option<SizeSpec>,
    step: &SizeStep,
    keep: Option<Keep>,
    dpi: f64,
) -> CliResult<()> {
    match size {
        Some(s) => apply_size(doc, s, dpi)?,
        None => doc.style.cell = Quantity::mm(step.cell_mm),
    }
    if keep.is_some() {
        doc.style.width = Quantity::mm(step.width_mm);
        doc.style.gap = Quantity::mm(step.gap_mm);
    }
    Ok(())
}

/// `--size` / `--cell` with `--keep` for a single render.
pub(crate) fn resize(
    doc: &mut Document,
    size: Option<SizeSpec>,
    cell: Option<f64>,
    keep: Option<Keep>,
    dpi: f64,
) -> CliResult<Option<SizeStep>> {
    if size.is_none() && cell.is_none() {
        return Ok(None);
    }
    let Some(keep_rule) = keep else {
        // No --keep: the Document's units as stored.
        if let Some(c) = cell {
            doc.style.cell = Quantity::mm(c);
        }
        if let Some(s) = size {
            apply_size(doc, s, dpi)?;
        }
        return Ok(None);
    };
    let base = size_base(doc)?;
    let target = match (size, cell) {
        (Some(s), _) => size_target(s, dpi),
        (None, Some(c)) => SizeTarget::Longest { mm: c * base.cols.max(base.rows) },
        (None, None) => unreachable!("checked above"),
    };
    let step = knotwork_fab::batch::size_run_cells(&base, target, keep_rule)
        .ok_or_else(|| CliError::usage("bad_size", "the size gives no usable cell pitch"))?;
    apply_step(doc, size, &step, keep, dpi)?;
    Ok(Some(step))
}

/// `--size`: rewrites the cell pitch (Grid) or scales the vertices (Free graph)
/// so the Scaffold's longest side, or its box, matches.
pub(crate) fn apply_size(doc: &mut Document, size: SizeSpec, dpi: f64) -> CliResult<()> {
    let target = |w: f64, h: f64| -> f64 {
        match size {
            SizeSpec::Longest(l) => l.mm(dpi) / w.max(h),
            SizeSpec::Fit(lw, lh) => (lw.mm(dpi) / w).min(lh.mm(dpi) / h),
        }
    };
    match &mut doc.design.source {
        Source::Grid(g) => {
            let cell = target(f64::from(g.cols), g.rows.to_f64());
            if !(cell.is_finite() && cell > 0.0) {
                return Err(CliError::usage("bad_size", format!("--size {size} gives no usable cell pitch")));
            }
            doc.style.cell = Quantity::mm(cell);
        }
        Source::Free(f) => {
            let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for v in f.vertices.values() {
                x0 = x0.min(v.pos[0]);
                y0 = y0.min(v.pos[1]);
                x1 = x1.max(v.pos[0]);
                y1 = y1.max(v.pos[1]);
            }
            let (w, h) = (x1 - x0, y1 - y0);
            if !(w.is_finite() && h.is_finite()) || w.max(h) <= 0.0 {
                return Err(CliError::usage("bad_size", "--size needs a Free graph with extent"));
            }
            // A zero-extent axis must not limit a WxH fit.
            let k = match size {
                SizeSpec::Fit(lw, lh) => {
                    let kw = if w > 0.0 { lw.mm(dpi) / w } else { f64::INFINITY };
                    let kh = if h > 0.0 { lh.mm(dpi) / h } else { f64::INFINITY };
                    kw.min(kh)
                }
                SizeSpec::Longest(_) => target(w, h),
            };
            for v in f.vertices.values_mut() {
                v.pos = [v.pos[0] * k, v.pos[1] * k];
            }
            let cell = knotwork_geom::resolve(doc.style.cell, &UnitContext::default())
                .map_err(|e| CliError::io("invalid_style", format!("style cell: {e}")))?;
            doc.style.cell = Quantity::mm(cell * k);
        }
        _ => return Err(CliError::not_in_build("--size for this Source kind")),
    }
    Ok(())
}

pub(crate) fn geom_error(e: knotwork_geom::Error) -> CliError {
    use knotwork_geom::Error as E;
    match e {
        E::WidthTooLarge { .. } => CliError::validation("style_invalid", format!("cannot lay out: {e}")),
        E::MissingContext(_) | E::NonFinite | E::DegenerateEdge(_) => {
            CliError::io("invalid_input", format!("cannot lay out: {e}"))
        }
        _ => CliError::internal("layout_failed", format!("cannot lay out: {e}")),
    }
}

fn render_error(e: knotwork_render::Error) -> CliError {
    use knotwork_render::Error as E;
    match e {
        E::RasterTooLarge { .. } => CliError::usage("raster_too_large", format!("{e}; lower --dpi or --size")),
        E::ViewNotApplicable { .. } | E::EmptyScene => CliError::validation("view_not_applicable", e.to_string()),
        _ => CliError::internal("render_failed", e.to_string()),
    }
}

fn geom_warning(w: &Warning) -> String {
    match w {
        Warning::TightTurn { strand, piece } => {
            format!("tight turn on strand {} (piece {piece}): the inner ribbon edge was culled", strand + 1)
        }
        Warning::TouchingWidth { width_mm, cell_mm } => {
            format!("ribbon width {} mm on a {} mm cell: neighbouring ribbons touch", num(*width_mm), num(*cell_mm))
        }
        Warning::GapOverlap { width_mm, gap_mm, outline_mm, limit_mm, .. } => format!(
            "half the width ({} mm) + gap ({} mm) + outline ({} mm) exceed {} mm, half the distance between crossings: under-gaps cut into the next crossing's turn-backs; reduce the gap or the outline so they stay within {} mm together",
            num(0.5 * width_mm),
            num(*gap_mm),
            num(*outline_mm),
            num(*limit_mm),
            num((limit_mm - 0.5 * width_mm).max(0.0))
        ),
        Warning::WallOverlap { width_mm, outline_mm, spacing_mm, cell_mm } => format!(
            "width {} mm + outlines {} mm exceed the {} mm between the two strands at a Wall: ribbons overlap there; raise the turn offset above {} of the cell or reduce the width",
            num(*width_mm),
            num(2.0 * outline_mm),
            num(*spacing_mm),
            num((width_mm + 2.0 * outline_mm) / (2.0 * cell_mm.max(1e-9)))
        ),
        Warning::ModeForced { reason } => format!("geometry mode forced: {reason}"),
        Warning::RingRatio { ratio } => {
            format!("outer rings are {}× as wide as the innermost: the Width fits the innermost ring", num(*ratio))
        }
        Warning::WarpFolds { probes } => {
            format!("the deformation folds the plane over itself at {probes} of 289 probe points: ribbons may overlap")
        }
        Warning::MissingGlyph { glyph } => {
            format!("Zoomorph glyph {glyph} is not installed (built-in or --pack): its ends are drawn as points")
        }
        #[allow(unreachable_patterns)]
        _ => format!("{w:?}"),
    }
}

fn render_warnings(ctx: &Ctx, ws: &[knotwork_render::Warning], body: &mut Value) {
    for w in ws {
        ctx.warn(w.to_string());
        if let Some(a) = body["warnings"].as_array_mut() {
            a.push(json!(w.to_string()));
        }
    }
}

fn embed_skipped(ctx: &Ctx, e: EmbedError, body: &mut Value) -> CliResult<()> {
    match e {
        EmbedError::TooLarge { size, max } => {
            ctx.warn(format!("Document not embedded: payload of {size} bytes exceeds {max}"));
            body["embed_skipped"] = json!({ "size": size, "max": max });
            Ok(())
        }
        e => Err(CliError::internal("embed_failed", format!("cannot embed the Document: {e}"))),
    }
}

fn embed_svg(ctx: &Ctx, doc: &Document, scene: &Scene, svg: String, body: &mut Value) -> CliResult<String> {
    match svg_payload(doc, Some(scene), &svg, &EmbedOptions::default()) {
        Ok(p) => Ok(inject_svg(&svg, &p)),
        Err(e) => embed_skipped(ctx, e, body).map(|()| svg),
    }
}

fn embed_png(ctx: &Ctx, doc: &Document, scene: &Scene, png: Vec<u8>, body: &mut Value) -> CliResult<Vec<u8>> {
    match png_chunk(doc, Some(scene), &EmbedOptions::default()) {
        Ok(chunk) => inject_png(&png, &chunk).map_err(|e| CliError::internal("embed_failed", e.to_string())),
        Err(e) => embed_skipped(ctx, e, body).map(|()| png),
    }
}

pub(crate) fn parse_paper(s: &str) -> CliResult<Paper> {
    if let Some(p) = Paper::preset(&s.to_ascii_lowercase()) {
        return Ok(p);
    }
    match parse_size(s) {
        Ok(SizeSpec::Fit(Length::Mm(w), Length::Mm(h))) => Ok(Paper::custom(w, h)),
        _ => Err(CliError::usage(
            "bad_paper",
            format!("unknown paper {s:?} (A5, A4, A3, Letter, Legal, Tabloid or WxHmm)"),
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn pdf(
    ctx: &Ctx,
    a: &RenderArgs,
    doc: &Document,
    scene: &Scene,
    view: View,
    purpose: Purpose,
    out: &Output,
    body: &mut Value,
) -> CliResult<(Vec<u8>, bool)> {
    let mut paper = parse_paper(a.paper.as_deref().unwrap_or("A4"))?;
    if let Some(m) = a.margin {
        paper = paper.with_margin(m);
    }
    // Landscape for designs wider than tall (for a box wrap: for the net,
    // or for strips longer than the portrait page is wide).
    let b = scene.bounds;
    let box_wrap = a.box_wrap.map(|bx| knotwork_fab::BoxWrap {
        layout: match a.box_layout {
            BoxLayoutArg::Net => knotwork_fab::BoxLayout::Net,
            BoxLayoutArg::Strips => knotwork_fab::BoxLayout::Strips,
        },
        scale_to_fit: a.box_fit,
        ..knotwork_fab::BoxWrap::new(bx.w, bx.d, bx.h)
    });
    let wide = match &box_wrap {
        Some(w) if w.layout == knotwork_fab::BoxLayout::Net => w.width_mm > w.depth_mm,
        Some(w) => w.width_mm.max(w.depth_mm) > paper.printable().width(),
        None => b.width() > b.height(),
    };
    if wide {
        paper = paper.with_orientation(Orientation::Landscape);
    }
    let spec = PrintSpec {
        paper: paper.clone(),
        tiling: if a.tile { TilingSpec::on() } else { TilingSpec::default() },
        scale_bar: !a.no_scale_bar,
        mirror: a.mirror,
        view,
        title: doc.meta.title.clone(),
        force: a.force,
        depth_annotations: a.depth_annotations.map(|d| {
            let per = if d.per_crossing { knotwork_fab::DepthPer::Crossing } else { knotwork_fab::DepthPer::Strand };
            knotwork_fab::DepthAnnotations::new(d.bit_deg, per)
        }),
        box_wrap,
        ..PrintSpec::default()
    };
    let labels = knotwork_fab::Labels::default();
    let res = if purpose == Purpose::TransferSheet {
        let t = TransferSheetSpec { print: spec, ..TransferSheetSpec::default() };
        knotwork_fab::transfer_pdf(scene, &doc.style, &t, &labels)
    } else {
        knotwork_fab::print_pdf(scene, &doc.style, &spec, &labels)
    };
    let art = match res {
        Ok(art) => art,
        Err(knotwork_fab::Error::Blocked(report)) => {
            let details = json!({ "report": report_json(&report, Some(&a.input), false).unwrap_or(Value::Null) });
            for i in &report.issues {
                ctx.note(format!("  {:?} {}: {}", i.severity, i.code.as_str(), i.message_id));
            }
            return Err(CliError::validation(
                "validation_failed",
                format!(
                    "{}; nothing written (use --force to write anyway)",
                    knotwork_fab::Error::Blocked(report.clone())
                ),
            )
            .with_details(details));
        }
        Err(e) => return Err(CliError::internal("export_failed", e.to_string())),
    };
    if a.strict && !a.force && art.report.issues.iter().any(|i| i.severity == knotwork_fab::Severity::Warning) {
        let details = json!({ "report": report_json(&art.report, Some(&a.input), false).unwrap_or(Value::Null) });
        return Err(CliError::validation(
            "validation_failed",
            "the Validation report has warnings (--strict); nothing written (use --force to write anyway)",
        )
        .with_details(details));
    }
    let forced = art.report.has_errors();
    for i in &art.report.issues {
        let line = format!("{} {}", i.code.as_str(), i.message_id);
        match i.severity {
            knotwork_fab::Severity::Error => ctx.warn(format!("{line} (forced)")),
            knotwork_fab::Severity::Warning => ctx.warn(line),
            _ => ctx.info(line),
        }
    }
    let size = paper.size();
    body["paper"] = json!({
        "id": paper.id,
        "w_mm": size.width,
        "h_mm": size.height,
        "orientation": if paper.orientation == Orientation::Landscape { "landscape" } else { "portrait" },
    });
    body["pages"] = json!(art.pages);
    body["size_mm"] = json!(art.report.size_mm);
    let report =
        report_json(&art.report, Some(&a.input), forced).map_err(|e| CliError::internal("report_failed", e))?;
    if let Some(path) = &a.report {
        write_report(path, &report)?;
    }
    body["report"] = report;
    body["embedded"] = json!(false);
    ctx.note(format!(
        "{}: pdf ({}), {} on {} {}, design {} × {} mm{}",
        out.label(),
        if purpose == Purpose::TransferSheet { "transfer sheet" } else { "print" },
        plural(art.pages.unwrap_or(1) as usize, "page"),
        paper.id,
        if paper.orientation == Orientation::Landscape { "landscape" } else { "portrait" },
        num(art.report.size_mm[0]),
        num(art.report.size_mm[1]),
        if forced { " (forced despite validation errors)" } else { "" }
    ));
    Ok((art.bytes, forced))
}
