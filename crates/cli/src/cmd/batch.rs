//! `knotwork batch`: one Artifact per
//! input × size × Profile × format, rendered in a `rayon` pool through the
//! same code path as `knotwork render`, written as each finishes, summarised in
//! input order.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use knotwork_fab::batch::{FilenameTemplate, Keep, NameContext, RunKind, SizeStep, size_run_cells};
use knotwork_fab::{Profile, Purpose};
use knotwork_format::Document;
use rayon::prelude::*;
use serde_json::json;

use crate::cli::{BatchArgs, PurposeArg, RenderArgs, RenderFormat};
use crate::cmd::presets::{find_profile, find_style};
use crate::cmd::render::{self, apply_size, apply_step, size_base, size_target};
use crate::ctx::{Ctx, Envelope, Outcome};
use crate::error::{CliError, CliResult, Exit};
use crate::io::{self, Input, Output};
use crate::units::{SizeItem, plural};

/// One output of the run.
struct Job {
    index: usize,
    input: String,
    /// The size as typed (`89mm`) or the ring size (`ISO 54`).
    size: String,
    /// The ring size of a `--ring` run.
    ring: Option<knotwork_fab::RingSize>,
    profile: Option<String>,
    format: RenderFormat,
    doc: Arc<Document>,
    step: Option<SizeStep>,
    strands: usize,
    path: PathBuf,
}

/// What a job produced.
struct Done {
    result: CliResult<Outcome>,
    ms: u128,
}

/// Runs `knotwork batch`.
pub fn run(ctx: &Ctx, a: &BatchArgs) -> CliResult<Outcome> {
    if ctx.json {
        // Progress events are NDJSON; the closing envelope is one line too.
        ctx.set_envelope(Envelope::Line);
    }
    let rings = a.ring.is_some();
    let template = match &a.name {
        Some(s) => {
            FilenameTemplate::parse(s).map_err(|e| CliError::usage("bad_template", format!("--name {s:?}: {e}")))?
        }
        None => {
            FilenameTemplate::default_for(if rings { RunKind::Rings } else { RunKind::Sizes }, !a.profiles.is_empty())
        }
    };
    let formats = formats(a)?;
    let sizes: &[SizeItem] = a.sizes.as_ref().map_or(&[], |s| &s.0);
    if sizes.iter().any(|s| s.spec.is_px()) && formats.iter().any(|f| *f != RenderFormat::Png) {
        return Err(CliError::usage("px_size_not_png", "pixel sizes (px) apply to png output only; use mm or in"));
    }
    if let Some(p @ PurposeArg::Chart) = a.purpose {
        return Err(CliError::usage(
            "purpose_not_batchable",
            format!("the {} purpose is rendered one Document at a time (knotwork render --purpose chart)", p.name()),
        ));
    }
    if rings && a.purpose.is_some_and(|p| p != PurposeArg::Solid) {
        return Err(CliError::usage("purpose_ring_conflict", "--ring runs are Solid: drop --purpose or use solid"));
    }
    let mut profiles: Vec<(Option<String>, Option<Profile>)> = Vec::new();
    for id in &a.profiles {
        let (p, _) = find_profile(ctx, id)?;
        profiles.push((Some(id.clone()), Some(p)));
    }
    if profiles.is_empty() {
        profiles.push((None, None));
    }
    let keep = match a.keep {
        Some(k) => k.fab(),
        None if sizes.len() > 1 => Some(Keep::Gap),
        None => None,
    };

    // Load every input once (topology is size-independent).
    let mut loaded = Vec::new();
    for input in &a.inputs {
        let mut doc = io::load(ctx, input)?.doc;
        if let Some(s) = &a.style {
            let (style, id) = find_style(ctx, s)?;
            doc.style = style;
            doc.style_preset = Some(id);
        }
        let design = io::design(&doc)?;
        let knot = design
            .weave()
            .map_err(|e| CliError::io("invalid_design", format!("{input}: cannot build the Design: {e}")))?;
        loaded.push((input.clone(), doc, knot.strands().len()));
    }
    let date = today();
    let mut jobs = Vec::new();
    if let Some(ring) = &a.ring {
        // One Solid per ring size; the cylinder is resized so its
        // strip is the circumference, the strand count re-derived per size.
        let keep = a.keep.and_then(crate::cli::KeepArg::fab);
        for (input, doc, _) in &loaded {
            for size in knotwork_fab::ring::size_run(&ring.0) {
                let plan = crate::cmd::solid::plan(ctx, doc, Some(size), &a.solid, keep, false)?;
                let strands = io::design(&plan.doc)?
                    .weave()
                    .map_err(|e| CliError::io("invalid_design", format!("{input}: cannot build the Design: {e}")))?
                    .strands()
                    .len();
                let sized = Arc::new(plan.doc);
                for &format in &formats {
                    let index = jobs.len() + 1;
                    let label = format!("{} {}", size.system.as_str(), size.label());
                    let name = NameContext {
                        design: design_name(doc, input),
                        profile: None,
                        purpose: Some("solid".to_string()),
                        material: a.material.clone(),
                        view: None,
                        format: Some(format.name().to_string()),
                        ext: Some(format.ext().to_string()),
                        size: Some(size.label()),
                        w_mm: plan.step.map(|s| s.resulting_mm.width),
                        h_mm: plan.step.map(|s| s.resulting_mm.height),
                        cell_mm: plan.step.map(|s| s.cell_mm),
                        system: Some(size.system.as_str().to_string()),
                        ring: Some(size.label()),
                        seed: None,
                        index: Some(index as u64),
                        strands: Some(strands as u64),
                        date: Some(date.clone()),
                    };
                    jobs.push(Job {
                        index,
                        input: input.clone(),
                        size: label,
                        ring: Some(size),
                        profile: None,
                        format,
                        doc: Arc::clone(&sized),
                        step: plan.step,
                        strands,
                        path: a.out_dir.join(template.expand(&name)),
                    });
                }
            }
        }
    }
    for (input, doc, strands) in loaded.iter().filter(|_| !rings) {
        let base = size_base(doc);
        if keep.is_some() {
            base.as_ref().map_err(Clone::clone)?;
        }
        for size in sizes {
            let step = base
                .as_ref()
                .ok()
                .and_then(|b| size_run_cells(b, size_target(size.spec, a.dpi), keep.unwrap_or(Keep::Cells)));
            let mut sized = doc.clone();
            match &step {
                Some(st) => apply_step(&mut sized, Some(size.spec), st, keep, a.dpi)?,
                None => apply_size(&mut sized, size.spec, a.dpi)?,
            }
            let sized = Arc::new(sized);
            for (profile_id, profile) in &profiles {
                for &format in &formats {
                    let index = jobs.len() + 1;
                    let name = NameContext {
                        design: design_name(doc, input),
                        profile: profile_id.clone(),
                        purpose: Some(purpose_name(a, profile.as_ref(), format).to_string()),
                        material: a.material.clone(),
                        view: Some(a.view.name().to_string()),
                        format: Some(format.name().to_string()),
                        ext: Some(format.ext().to_string()),
                        size: Some(size.typed.clone()),
                        w_mm: step.map(|s| s.resulting_mm.width),
                        h_mm: step.map(|s| s.resulting_mm.height),
                        cell_mm: resolved(&sized).map(|r| r.0),
                        system: None,
                        ring: None,
                        seed: None,
                        index: Some(index as u64),
                        strands: Some(*strands as u64),
                        date: Some(date.clone()),
                    };
                    jobs.push(Job {
                        index,
                        input: input.clone(),
                        size: size.typed.clone(),
                        ring: None,
                        profile: profile_id.clone(),
                        format,
                        doc: Arc::clone(&sized),
                        step,
                        strands: *strands,
                        path: a.out_dir.join(template.expand(&name)),
                    });
                }
            }
        }
    }
    let mut seen: BTreeMap<&Path, usize> = BTreeMap::new();
    for j in &jobs {
        if let Some(first) = seen.insert(&j.path, j.index) {
            return Err(CliError::usage(
                "duplicate_output",
                format!(
                    "outputs {first} and {} would both be written to {}; add {{index}}, {{profile}} or {{format}} to --name",
                    j.index,
                    j.path.display()
                ),
            ));
        }
    }
    std::fs::create_dir_all(&a.out_dir).map_err(|e| {
        CliError::io("write_failed", format!("cannot create the output directory {}: {e}", a.out_dir.display()))
    })?;
    ctx.info(format!("batch: {} outputs, keep {}", jobs.len(), keep.map_or("none", Keep::as_str)));

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(a.jobs.map_or(0, usize::from))
        .build()
        .map_err(|e| CliError::internal("thread_pool", e.to_string()))?;
    let total = jobs.len();
    let done: Vec<Done> = pool.install(|| jobs.par_iter().map(|j| run_job(ctx, a, j, total)).collect());

    // Summary, in input order.
    let mut exit = Exit::Ok;
    let mut forced = false;
    let mut written = 0;
    let mut outputs = Vec::new();
    for (j, d) in jobs.iter().zip(&done) {
        let mut entry = json!({
            "index": j.index,
            "input": j.input,
            "output": j.path.display().to_string(),
            "size": j.size,
            "profile": j.profile,
            "format": j.format.name(),
            "strands": j.strands,
            "ms": d.ms as u64,
        });
        if let Some((cell, width, gap)) = resolved(&j.doc) {
            entry["cell_mm"] = json!(cell);
            entry["width_mm"] = json!(width);
            entry["gap_mm"] = json!(gap);
        }
        if let Some(s) = j.step {
            entry["resulting_mm"] = json!([s.resulting_mm.width, s.resulting_mm.height]);
        }
        if let Some(r) = j.ring {
            entry["ring"] = json!({
                "system": r.system.as_str(),
                "size": r.label(),
                "inner_dia_mm": (knotwork_fab::ring_inner_diameter(r) * 1000.0).round() / 1000.0,
            });
            if let Some(s) = j.step {
                entry["cols"] = json!(s.cols);
            }
        }
        match &d.result {
            Ok(o) => {
                written += 1;
                forced |= o.forced;
                entry["ok"] = json!(true);
                entry["exit"] = json!(0);
                entry["forced"] = json!(o.forced);
                if let Some(r) = o.body.get("report") {
                    entry["report"] = r.clone();
                }
                if let Some(s) = o.body.get("size_mm") {
                    entry["size_mm"] = s.clone();
                }
                if let Some(s) = o.body.get("solid") {
                    entry["solid"] = s.clone();
                }
            }
            Err(e) => {
                if e.exit.code() > exit.code() {
                    exit = e.exit;
                }
                entry["ok"] = json!(false);
                entry["exit"] = json!(e.exit.code());
                entry["error"] = json!({ "code": e.code, "message": e.message, "details": e.details });
            }
        }
        outputs.push(entry);
    }
    let failed = total - written;
    ctx.note(format!(
        "batch: {} of {} written to {}{}",
        written,
        plural(total, "output"),
        a.out_dir.display(),
        if failed > 0 { format!(", {failed} failed") } else { String::new() }
    ));
    let body = json!({
        "inputs": a.inputs,
        "out_dir": a.out_dir.display().to_string(),
        "template": template.as_str(),
        "keep": keep.map(Keep::as_str),
        "sizes": if rings {
            let mut v: Vec<String> = jobs.iter().map(|j| j.size.clone()).collect();
            v.dedup();
            v
        } else {
            sizes.iter().map(|s| s.typed.clone()).collect::<Vec<_>>()
        },
        "ring": a.ring.map(|r| json!({
            "system": r.0.system.as_str(),
            "from": r.0.system.format_value(r.0.from),
            "to": r.0.system.format_value(r.0.to),
            "step": r.0.step,
        })),
        "profiles": a.profiles,
        "formats": formats.iter().map(|f| f.name()).collect::<Vec<_>>(),
        "written": written,
        "failed": failed,
        "outputs": outputs,
    });
    Ok(Outcome { schema: "knot.batch/1", body, forced, exit })
}

fn formats(a: &BatchArgs) -> CliResult<Vec<RenderFormat>> {
    let mut out: Vec<RenderFormat> = Vec::new();
    let given = if a.formats.is_empty() {
        vec![if a.ring.is_some() { RenderFormat::ThreeMf } else { RenderFormat::Svg }]
    } else {
        a.formats.clone()
    };
    for f in given {
        match f {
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
                if a.ring.is_none() && a.purpose != Some(PurposeArg::Solid) =>
            {
                return Err(CliError::usage(
                    "purpose_format_conflict",
                    format!("{} output needs --purpose solid or --ring", f.name()),
                ));
            }
            _ => {}
        }
        if !out.contains(&f) {
            out.push(f);
        }
    }
    Ok(out)
}

fn run_job(ctx: &Ctx, a: &BatchArgs, j: &Job, total: usize) -> Done {
    let t = Instant::now();
    let args = render_args(a, j);
    let out = Output::Path(j.path.clone());
    let result = catch_unwind(AssertUnwindSafe(|| render::render_document(ctx, &args, &j.doc, &out, j.format)))
        .unwrap_or_else(|_| {
            Err(CliError::internal("panic", "internal error while rendering (this is a bug, please report it)"))
        });
    let ms = t.elapsed().as_millis();
    if let Err(e) = &result {
        ctx.error_line(format!("[{}/{total}] {}: {}", j.index, out.label(), e.message));
    }
    if ctx.json {
        let mut ev = json!({
            "event": "rendered",
            "index": j.index,
            "of": total,
            "input": j.input,
            "output": out.label(),
            "size": j.size,
            "profile": j.profile,
            "format": j.format.name(),
            "ok": result.is_ok(),
            "exit": result.as_ref().map_or_else(|e| e.exit.code(), |_| 0),
            "forced": result.as_ref().is_ok_and(|o| o.forced),
            "ms": ms as u64,
        });
        if let Err(e) = &result {
            ev["error"] = json!({ "code": e.code, "message": e.message });
        }
        ctx.event(&ev);
    }
    Done { result, ms }
}

/// The `render` flags of one job.
fn render_args(a: &BatchArgs, j: &Job) -> RenderArgs {
    RenderArgs {
        input: j.input.clone(),
        output: Some(j.path.to_string_lossy().into_owned()),
        format: Some(j.format),
        purpose: if j.ring.is_some() { Some(PurposeArg::Solid) } else { a.purpose },
        profile: j.profile.clone(),
        material: a.material.clone(),
        kerf: a.kerf,
        order: a.order,
        layers: a.layers,
        engrave: a.engrave,
        score: a.score,
        pen_width: a.pen_width,
        tool: a.tool.clone(),
        frame_margin: a.frame_margin,
        pencil_offset: a.pencil_offset,
        repeat: None,
        registration: a.registration,
        two_layer: false,
        mat_tiles: false,
        style: None,
        view: a.view,
        size: None,
        cell: None,
        keep: None,
        under_gap: a.under_gap,
        dpi: a.dpi,
        paper: a.paper.clone(),
        margin: a.margin,
        tile: false,
        mirror: a.mirror,
        no_scale_bar: a.no_scale_bar,
        depth_annotations: None,
        box_wrap: None,
        box_layout: crate::cli::BoxLayoutArg::Net,
        box_fit: false,
        mode: None,
        gauge: None,
        bead_size: None,
        stitches: None,
        no_backstitch: false,
        ring: j.ring.map(crate::cli::RingSizeArg),
        solid: a.solid.clone(),
        cnc: a.cnc.clone(),
        heightmap: a.heightmap.clone(),
        shading: a.shading.clone(),
        art: crate::cli::ArtFlags::default(),
        embed: false,
        no_embed: a.no_embed,
        force: a.force,
        strict: a.strict,
        report: None,
        force_tty: false,
    }
}

/// `{design}`: the Document title, else the input file stem.
fn design_name(doc: &Document, input: &str) -> String {
    if let Some(t) = doc.meta.title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        return t.to_string();
    }
    match Input::parse(input) {
        Input::Path(p) => p.file_stem().map_or_else(|| "design".into(), |s| s.to_string_lossy().into_owned()),
        Input::Stdin => "stdin".into(),
        Input::Compact(_) | Input::Url(_) => "design".into(),
    }
}

/// `{purpose}` before rendering: the flag, the Profile's, else the format's default.
fn purpose_name(a: &BatchArgs, profile: Option<&Profile>, format: RenderFormat) -> &'static str {
    if let Some(p) = a.purpose {
        return p.name();
    }
    let purpose = profile.and_then(Profile::implied_purpose).unwrap_or(match format {
        RenderFormat::Pdf => Purpose::Print,
        RenderFormat::Dxf => Purpose::Laser,
        _ => Purpose::Screen,
    });
    match purpose {
        Purpose::Screen => "screen",
        Purpose::Print => "print",
        Purpose::TransferSheet => "transfer",
        Purpose::CutStencil => "stencil",
        Purpose::Laser => "laser",
        Purpose::Plotter => "plotter",
        Purpose::Cnc => "cnc",
        Purpose::Solid => "solid",
        Purpose::Chart => "chart",
    }
}

/// The resolved cell, Width and Gap of a (resized) Document, mm.
fn resolved(doc: &Document) -> Option<(f64, f64, f64)> {
    knotwork_geom::resolve_style(&doc.style, Purpose::Screen).ok().map(|r| (r.cell_mm, r.width_mm, r.gap_mm))
}

/// `{date}`: today (UTC) as `YYYYMMDD`. Names only — never the bytes.
fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    format!("{y:04}{m:02}{d:02}")
}

/// Days since 1970-01-01 → (year, month, day), proleptic Gregorian
/// (H. Hinnant's `civil_from_days`).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_752), (2026, 10, 26));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}
