//! `knotwork pack validate|list|thumbs` (`new`, `build`, `info`,
//! `install`, `uninstall` and the installed list are in `pack_share`): the CLI reads the pack
//! folder from disk and hands its files to `knotwork_format::pack` as entries.

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_format::Document;
use knotwork_format::pack::{self, Entry, IssueSeverity, PatternPack};
use knotwork_geom::{LayoutOptions, Purpose};
use knotwork_render::{Flavour, SvgOptions, View};
use serde_json::{Value, json};

use crate::cli::{PackCmd, PackDirArgs, PackThumbsArgs};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};

/// Runs `knotwork pack …`.
pub fn run(ctx: &Ctx, c: &PackCmd) -> CliResult<Outcome> {
    match c {
        PackCmd::New(a) => super::pack_share::new(ctx, a),
        PackCmd::Validate(a) => validate(ctx, a),
        PackCmd::List(a) => match &a.dir {
            Some(dir) => list(ctx, dir),
            None => super::pack_share::list_installed(ctx, a),
        },
        PackCmd::Thumbs(a) => thumbs(ctx, a),
        PackCmd::Build(a) => super::pack_share::build(ctx, a),
        PackCmd::Info(a) => super::pack_share::info(ctx, a),
        PackCmd::Install(a) => super::pack_share::install(ctx, a),
        PackCmd::Uninstall(a) => super::pack_share::uninstall(ctx, a),
    }
}

/// Every file under `dir` (dot files and dot folders skipped) as
/// `(relative /-separated path, bytes)`, sorted by path.
pub fn read_dir(dir: &Path) -> CliResult<Vec<(String, Vec<u8>)>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
        for e in fs::read_dir(dir)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = e.path();
            if e.file_type()?.is_dir() {
                walk(root, &path, out)?;
            } else {
                let rel = path.strip_prefix(root).unwrap_or(&path);
                let rel: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                out.push((rel.join("/"), fs::read(&path)?));
            }
        }
        Ok(())
    }
    if !dir.is_dir() {
        return Err(CliError::io("not_found", format!("{}: not a folder", dir.display())));
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out).map_err(|e| CliError::io("read_failed", format!("{}: {e}", dir.display())))?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Reads the pack folder `dir`.
pub fn load(dir: &Path) -> CliResult<PatternPack> {
    let files = read_dir(dir)?;
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    pack::read(&entries).map_err(|e| {
        CliError::io("pack_unreadable", format!("{}: {e}", dir.display()))
            .with_details(json!({ "dir": dir.display().to_string() }))
    })
}

fn summary(p: &PatternPack) -> Value {
    json!({
        "id": p.id(),
        "name": p.manifest.name,
        "version": p.manifest.version,
        "licence": p.manifest.licence,
        "languages": p.languages(),
        "templates": p.templates.len(),
        "presets": p.presets.len(),
        "lessons": p.lessons.len(),
        "exercises": p.exercises.len(),
        "corpus": p.corpus.len(),
        "messages": p.messages.len(),
        "extras": p.extras,
    })
}

fn validate(ctx: &Ctx, a: &PackDirArgs) -> CliResult<Outcome> {
    let p = load(&a.dir)?;
    for x in &p.extras {
        ctx.note(format!("{x}: not part of the pack (ignored)"));
    }
    let issues = pack::validate_pack(&p);
    let errors = issues.iter().filter(|i| i.severity == IssueSeverity::Error).count();
    let warnings = issues.len() - errors;
    let list: Vec<Value> = issues
        .iter()
        .map(|i| {
            json!({
                "severity": if i.severity == IssueSeverity::Error { "error" } else { "warning" },
                "code": i.code,
                "file": i.file,
                "path": i.path,
                "message": i.message,
            })
        })
        .collect();
    if !ctx.json {
        let mut s = String::new();
        for i in &issues {
            let sev = if i.severity == IssueSeverity::Error { "error" } else { "warning" };
            s.push_str(&format!("{sev:<7} {:<24} {}{} {}\n", i.code, i.file, i.path, i.message));
        }
        s.push_str(&format!(
            "{} {}: {} — {errors} error(s), {warnings} warning(s)\n",
            p.id(),
            p.manifest.version,
            if errors == 0 { "ok" } else { "INVALID" }
        ));
        print_stdout(&s);
    }
    let body = json!({
        "dir": a.dir.display().to_string(),
        "ok": errors == 0,
        "errors": errors,
        "warnings": warnings,
        "issues": list,
        "pack": summary(&p),
    });
    if errors > 0 {
        return Err(
            CliError::validation("pack_invalid", format!("{}: {errors} error(s)", a.dir.display())).with_details(body)
        );
    }
    Ok(Outcome::new("knot.pack.validate/1", body))
}

fn items(p: &PatternPack) -> Vec<Value> {
    p.items()
        .into_iter()
        .map(|(id, kind, index, file)| {
            let mut v = json!({ "id": id, "kind": kind.as_str(), "file": file });
            match kind {
                pack::ItemKind::Template => {
                    let t = &p.templates[index];
                    v["title"] = json!(t.entry.title.clone().or_else(|| t.document.meta.title.clone()));
                    v["title_id"] = json!(t.entry.title_id);
                    v["repeat"] = json!(t.entry.repeat);
                    v["unverified"] = json!(t.entry.unverified);
                }
                pack::ItemKind::Lesson => {
                    let f = &p.lessons[index].flow;
                    v["title_id"] = json!(f.title_id);
                    v["steps"] = json!(f.steps.len());
                }
                pack::ItemKind::Exercise => v["title_id"] = json!(p.exercises[index].exercise.title_id),
                pack::ItemKind::Corpus => {
                    let c = &p.corpus[index].entry;
                    v["title_id"] = json!(c.title_id);
                    v["design"] = json!(c.design);
                    v["confidence"] = serde_json::to_value(c.reconstruction_confidence).unwrap_or(Value::Null);
                }
                pack::ItemKind::Glyph => {
                    let g = &p.glyphs[index].glyph;
                    v["title"] = json!(g.title);
                    v["glyph_kind"] = json!(g.kind.as_str());
                }
                pack::ItemKind::Preset => {}
            }
            v
        })
        .collect()
}

fn list(ctx: &Ctx, dir: &Path) -> CliResult<Outcome> {
    let p = load(dir)?;
    let items = items(&p);
    if !ctx.json {
        let mut s = format!(
            "{} {} — {} ({})\n",
            p.id(),
            p.manifest.version,
            p.manifest.name,
            p.manifest.licence.as_deref().unwrap_or("no licence")
        );
        for it in &items {
            s.push_str(&format!(
                "{:<9} {:<44} {}{}\n",
                it["kind"].as_str().unwrap_or(""),
                it["id"].as_str().unwrap_or(""),
                it["file"].as_str().unwrap_or(""),
                if it["unverified"] == json!(true) { "  (unverified)" } else { "" }
            ));
        }
        for x in &p.extras {
            s.push_str(&format!("{:<9} {:<44} {x}\n", "extra", "-"));
        }
        print_stdout(&s);
    }
    Ok(Outcome::new("knot.pack.list/1", json!({ "pack": summary(&p), "items": items })))
}

/// A Finished-View SVG thumbnail (no ids, no XML declaration), as the app's
/// Templates page draws them.
pub fn thumbnail_svg(doc: &Document) -> Result<String, String> {
    let design = doc.design().map_err(|e| e.to_string())?;
    let knot = design.weave().map_err(|e| e.to_string())?;
    let scene = knotwork_geom::layout(&knot, design, &doc.style, Purpose::Screen, &LayoutOptions::default())
        .map_err(|e| e.to_string())?;
    let opts = SvgOptions {
        flavour: Flavour::Plain,
        a11y: false,
        pretty: false,
        xml_decl: false,
        ids: false,
        generator: None,
        ..SvgOptions::default()
    };
    knotwork_render::to_svg(&scene, &View::finished(), &doc.style, &opts).map(|s| s + "\n").map_err(|e| e.to_string())
}

/// Every design of the pack that gets a thumbnail: `(thumbnail path, Document)`.
pub fn thumb_targets(p: &PatternPack) -> Vec<(String, &Document)> {
    let stem = |file: &str, suffix: &str| {
        let name = file.rsplit('/').next().unwrap_or(file);
        name.strip_suffix(suffix).unwrap_or(name).to_string()
    };
    let mut out: Vec<(String, &Document)> = p
        .templates
        .iter()
        .map(|t| {
            let path =
                t.entry.thumbnail.clone().unwrap_or_else(|| format!("thumbs/{}.svg", stem(&t.entry.file, ".knot")));
            (path, &t.document)
        })
        .collect();
    out.extend(p.corpus.iter().map(|c| (format!("thumbs/{}.svg", stem(&c.entry.design, ".knot")), &c.document)));
    out
}

fn thumbs(ctx: &Ctx, a: &PackThumbsArgs) -> CliResult<Outcome> {
    let p = load(&a.dir)?;
    let out_dir: PathBuf = a.output.clone().unwrap_or_else(|| a.dir.clone());
    let mut written = Vec::new();
    let mut failed = Vec::new();
    for (rel, doc) in thumb_targets(&p) {
        match thumbnail_svg(doc) {
            Ok(svg) => {
                let path = out_dir.join(&rel);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| CliError::io("write_failed", format!("{}: {e}", parent.display())))?;
                }
                fs::write(&path, svg.as_bytes())
                    .map_err(|e| CliError::io("write_failed", format!("{}: {e}", path.display())))?;
                ctx.note(format!("wrote {}", path.display()));
                written.push(json!({ "file": rel, "bytes": svg.len() }));
            }
            Err(e) => {
                ctx.warn(format!("{rel}: no thumbnail ({e})"));
                failed.push(json!({ "file": rel, "error": e }));
            }
        }
    }
    if !ctx.json {
        print_stdout(&format!("{} thumbnails written to {}\n", written.len(), out_dir.display()));
    }
    Ok(Outcome::new(
        "knot.pack.thumbs/1",
        json!({ "dir": out_dir.display().to_string(), "written": written, "failed": failed }),
    ))
}
