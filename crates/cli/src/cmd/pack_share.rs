//! `knotwork pack new|build|info|install|uninstall` and `knotwork pack list` of the
//! installed packs (docs/reference/packs.md): a pack is a
//! plain folder; `build` seals and zips it into one `.knotpack` to share;
//! `install` unpacks one into the packs folder (`pack_store`), where
//! `render --style/--material/--profile/--tool` find its Presets.

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_format::pack::archive;
use knotwork_format::pack::{self, Integrity, IssueSeverity, PackIssue, PatternPack};
use knotwork_format::presets::{bundled_materials, bundled_profiles, bundled_styles, bundled_tools, is_valid_id};
use knotwork_format::{Layout, write_value};
use serde_json::{Value, json};

use super::pack_store::{self, Installed};
use crate::cli::{PackBuildArgs, PackInfoArgs, PackInstallArgs, PackListArgs, PackNewArgs, PackUninstallArgs};
use crate::ctx::{Ctx, Outcome, VERSION, print_stdout};
use crate::error::{CliError, CliResult};

/// One issue as JSON.
pub fn issue_json(i: &PackIssue) -> Value {
    json!({
        "severity": if i.severity == IssueSeverity::Error { "error" } else { "warning" },
        "code": i.code,
        "file": i.file,
        "path": i.path,
        "message": i.message,
    })
}

fn errors(issues: &[PackIssue]) -> usize {
    issues.iter().filter(|i| i.severity == IssueSeverity::Error).count()
}

fn write_failed(path: &Path, e: std::io::Error) -> CliError {
    CliError::io("write_failed", format!("{}: {e}", path.display()))
}

// ───────────────────────────── new ─────────────────────────────

const CC0: &str = "CC0 1.0 Universal (CC0-1.0)

To the extent possible under law, the authors of this Pattern pack have
waived all copyright and related or neighboring rights to its Templates,
Presets, glyphs, messages and other files. The full legal code is at
https://creativecommons.org/publicdomain/zero/1.0/legalcode
";

fn display_name(id: &str) -> String {
    let rest: Vec<&str> = id.split('.').skip(1).collect();
    let words = rest.join(" ").replace(['-', '_'], " ");
    let mut c = words.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_else(|| id.to_string())
}

fn readme(id: &str, name: &str, licence: &str) -> String {
    let vendor = id.split('.').next().unwrap_or(id);
    format!(
        "# {name} (`{id}`)

A Knotwork Pattern pack: a plain folder of files that anyone can copy, read and
share without tooling (see Knotwork's docs/reference/packs.md).

| Folder | What goes in it |
|---|---|
| `templates/` | Template Documents (`*.knot`, saved with `meta.template = true`); ids default to `{id}.<file name>` |
| `presets/` | Style, Material, Profile and Tool presets (`*.style.json`, `*.material.json`, …) with ids `{vendor}.…` |
| `heads/` | Zoomorph glyphs (`*.json`, `knotwork glyphs show knot.heads.hound -o heads/x.json` is a start) |
| `thumbs/` | Thumbnails: `knotwork pack thumbs .` |

Check the pack with `knotwork pack validate .` and share it as one file with
`knotwork pack build . -o {id}.knotpack`; `knotwork pack install {id}.knotpack` or the
app's Packs page installs it. Licence: {licence} (see `LICENSE`).
"
    )
}

/// `knotwork pack new`.
pub fn new(ctx: &Ctx, a: &PackNewArgs) -> CliResult<Outcome> {
    if !is_valid_id(&a.id) {
        return Err(CliError::usage(
            "bad_id",
            format!("{:?} is not a pack id: want vendor.name (lowercase a-z, 0-9, _ and -)", a.id),
        ));
    }
    if a.id == "knot" || a.id.starts_with("knot.") {
        return Err(CliError::usage("reserved_id", "knot.* ids are reserved for the bundled packs"));
    }
    if !pack::is_spdx_expression(&a.licence) {
        return Err(CliError::usage(
            "bad_licence",
            format!("{:?} is not an SPDX licence expression (CC0-1.0, CC-BY-4.0, …)", a.licence),
        ));
    }
    if a.dir.exists() && fs::read_dir(&a.dir).map(|mut d| d.next().is_some()).unwrap_or(true) {
        return Err(CliError::usage("dir_not_empty", format!("{}: exists and is not empty", a.dir.display())));
    }
    let name = a.name.clone().unwrap_or_else(|| display_name(&a.id));
    let mut m = json!({
        "format": pack::PACK_FORMAT,
        "format_version": pack::PACK_FORMAT_VERSION,
        "id": a.id,
        "name": name,
        "version": "0.1.0",
    });
    if let Some(author) = &a.author {
        m["author"] = json!(author);
    }
    m["licence"] = json!(a.licence);
    m["description"] = json!("");
    m["min_app_version"] = json!(VERSION);
    let manifest = write_value(&m, Layout::Pretty).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    let licence_text = if a.licence == "CC0-1.0" {
        CC0.to_string()
    } else {
        format!(
            "This Pattern pack is licensed under {}.\nThe licence texts are at https://spdx.org/licenses/\n",
            a.licence
        )
    };
    let mut written = Vec::new();
    for folder in ["templates", "presets", "heads", "thumbs"] {
        let d = a.dir.join(folder);
        fs::create_dir_all(&d).map_err(|e| write_failed(&d, e))?;
    }
    for (rel, bytes) in [
        (pack::MANIFEST, manifest),
        ("README.md", readme(&a.id, &name, &a.licence).into_bytes()),
        ("LICENSE", licence_text.into_bytes()),
    ] {
        let path = a.dir.join(rel);
        fs::write(&path, &bytes).map_err(|e| write_failed(&path, e))?;
        written.push(rel);
    }
    if !ctx.json {
        print_stdout(&format!(
            "created {} ({}) in {}\n  add Templates to templates/, Presets to presets/; then `knotwork pack validate {}`\n",
            a.id,
            a.licence,
            a.dir.display(),
            a.dir.display()
        ));
    }
    Ok(Outcome::new(
        "knot.pack.new/1",
        json!({ "dir": a.dir.display().to_string(), "id": a.id, "name": name, "licence": a.licence, "files": written }),
    ))
}

// ───────────────────────────── build ─────────────────────────────

/// `knotwork pack build`.
pub fn build(ctx: &Ctx, a: &PackBuildArgs) -> CliResult<Outcome> {
    let files = super::pack::read_dir(&a.dir)?;
    let built =
        archive::build(&files).map_err(|e| CliError::io("pack_unreadable", format!("{}: {e}", a.dir.display())))?;
    let issues = pack::validate_pack(&built.pack);
    let n_err = errors(&issues);
    let list: Vec<Value> = issues.iter().map(issue_json).collect();
    let no_licence = built.pack.manifest.licence.as_deref().is_none_or(|l| l.trim().is_empty());
    if n_err > 0 || no_licence {
        let details = json!({ "dir": a.dir.display().to_string(), "issues": list });
        if no_licence && n_err == 0 {
            return Err(CliError::validation(
                "licence_missing",
                format!(
                    "{}: a shared pack needs a \"licence\" in pack.json (an SPDX id such as CC0-1.0)",
                    a.dir.display()
                ),
            )
            .with_details(details));
        }
        for i in issues.iter().filter(|i| i.severity == IssueSeverity::Error) {
            ctx.warn(format!("{} {}{}: {}", i.code, i.file, i.path, i.message));
        }
        return Err(CliError::validation("pack_invalid", format!("{}: {n_err} error(s)", a.dir.display()))
            .with_details(details));
    }
    for i in &issues {
        ctx.warn(format!("{} {}{}: {}", i.code, i.file, i.path, i.message));
    }
    let p = &built.pack;
    let out: PathBuf =
        a.output.clone().unwrap_or_else(|| PathBuf::from(archive::file_name(p.id(), &p.manifest.version)));
    if let Some(parent) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| write_failed(parent, e))?;
    }
    fs::write(&out, &built.bytes).map_err(|e| write_failed(&out, e))?;
    let n_files = files.iter().filter(|(p, _)| !pack::is_junk(p)).count();
    if !ctx.json {
        print_stdout(&format!(
            "built {} {} → {} ({n_files} files, {} bytes)\n  content_sha256 {}\n",
            p.id(),
            p.manifest.version,
            out.display(),
            built.bytes.len(),
            built.hash
        ));
    }
    Ok(Outcome::new(
        "knot.pack.build/1",
        json!({
            "file": out.display().to_string(),
            "id": p.id(),
            "version": p.manifest.version,
            "bytes": built.bytes.len(),
            "files": n_files,
            "content_sha256": built.hash,
            "warnings": issues.len(),
            "issues": list,
        }),
    ))
}

// ───────────────────────────── info ─────────────────────────────

/// A pack from a `.knotpack` file or a folder: its files, seal check and pack.
pub fn open_any(path: &Path) -> CliResult<(Vec<(String, Vec<u8>)>, Integrity, PatternPack, bool)> {
    if path.is_dir() {
        let (files, p) = pack_store::load_with_files(path)?;
        let integrity =
            pack::integrity(&files).map_err(|e| CliError::io("pack_unreadable", format!("{}: {e}", path.display())))?;
        return Ok((files, integrity, p, false));
    }
    let bytes = fs::read(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::NotFound { "input_not_found" } else { "read_failed" };
        CliError::io(code, format!("{}: {e}", path.display()))
    })?;
    let unreadable = |e: pack::PackError| {
        CliError::io("pack_unreadable", format!("{}: {e}", path.display()))
            .with_details(json!({ "file": path.display().to_string() }))
    };
    let opened = archive::open(&bytes).map_err(unreadable)?;
    let p = opened.read().map_err(unreadable)?;
    Ok((opened.files, opened.integrity, p, true))
}

fn compatibility(p: &PatternPack, issues: &[PackIssue]) -> Value {
    let has = |code: &str| issues.iter().any(|i| i.code == code);
    json!({
        "format_version": p.manifest.format_version,
        "format_reads": pack::PACK_FORMAT_VERSION,
        "format_newer": has("format-newer"),
        "min_app_version": p.manifest.min_app_version,
        "app_version": VERSION,
        "app_ok": !has("app-too-old"),
    })
}

fn counts(p: &PatternPack) -> Value {
    json!({
        "templates": p.templates.len(),
        "presets": p.presets.len(),
        "lessons": p.lessons.len(),
        "exercises": p.exercises.len(),
        "corpus": p.corpus.len(),
        "glyphs": p.glyphs.len(),
        "messages": p.messages.len(),
    })
}

fn integrity_json(i: &Integrity) -> Value {
    match i {
        Integrity::Mismatch { expected, found } => {
            json!({ "status": i.as_str(), "expected": expected, "content_sha256": found })
        }
        _ => json!({ "status": i.as_str(), "content_sha256": i.hash() }),
    }
}

/// `knotwork pack info`.
pub fn info(ctx: &Ctx, a: &PackInfoArgs) -> CliResult<Outcome> {
    let (files, integrity, p, is_archive) = open_any(&a.pack)?;
    let issues = pack::validate_pack(&p);
    let n_err = errors(&issues);
    let m = &p.manifest;
    let compat = compatibility(&p, &issues);
    let bytes: usize = files.iter().map(|(_, b)| b.len()).sum();
    if !ctx.json {
        let opt = |s: &Option<String>| s.clone().unwrap_or_else(|| "—".into());
        let mut s = format!("{} {} — {}\n", p.id(), m.version, m.name);
        s.push_str(&format!(
            "  licence          {}\n",
            m.licence.clone().unwrap_or_else(|| "none (cannot be shared)".into())
        ));
        s.push_str(&format!("  author           {}\n", opt(&m.author)));
        s.push_str(&format!("  homepage         {}\n", opt(&m.homepage)));
        if let Some(d) = m.description.as_deref().filter(|d| !d.is_empty()) {
            s.push_str(&format!("  description      {d}\n"));
        }
        s.push_str(&format!(
            "  contents         {} templates, {} presets, {} lessons, {} exercises, {} corpus, {} glyphs, {} message files\n",
            p.templates.len(),
            p.presets.len(),
            p.lessons.len(),
            p.exercises.len(),
            p.corpus.len(),
            p.glyphs.len(),
            p.messages.len()
        ));
        s.push_str(&format!("  files            {} ({bytes} bytes)\n", files.len()));
        s.push_str(&format!("  content_sha256   {} ({})\n", integrity.hash(), integrity.as_str()));
        s.push_str(&format!(
            "  format           {}{}\n",
            m.format_version,
            if compat["format_newer"] == json!(true) { " (newer than this build; unknown fields ignored)" } else { "" }
        ));
        s.push_str(&format!(
            "  needs Knotwork   {}{}\n",
            opt(&m.min_app_version),
            if compat["app_ok"] == json!(true) { String::new() } else { format!(" (this is {VERSION})") }
        ));
        s.push_str(&format!("  issues           {n_err} error(s), {} warning(s)\n", issues.len() - n_err));
        print_stdout(&s);
    }
    if let Integrity::Mismatch { .. } = integrity {
        ctx.warn("the files do not match content_sha256: edited after it was built, or damaged");
    }
    Ok(Outcome::new(
        "knot.pack.info/1",
        json!({
            "path": a.pack.display().to_string(),
            "archive": is_archive,
            "id": p.id(),
            "name": m.name,
            "version": m.version,
            "author": m.author,
            "licence": m.licence,
            "homepage": m.homepage,
            "description": m.description,
            "counts": counts(&p),
            "files": files.len(),
            "bytes": bytes,
            "integrity": integrity_json(&integrity),
            "compatibility": compat,
            "errors": n_err,
            "warnings": issues.len() - n_err,
            "issues": issues.iter().map(issue_json).collect::<Vec<_>>(),
        }),
    ))
}

// ───────────────────────────── install / uninstall / installed ─────────────────────────────

/// What each item of `p` shadows: bundled presets and earlier installed packs.
fn shadows(p: &PatternPack, others: &[&Installed]) -> Vec<Value> {
    let mut bundled: Vec<String> = bundled_styles().into_iter().map(|x| x.id).collect();
    bundled.extend(bundled_materials().into_iter().map(|x| x.id));
    bundled.extend(bundled_profiles().into_iter().map(|x| x.id));
    bundled.extend(bundled_tools().into_iter().map(|x| x.id));
    let mut out = Vec::new();
    for (id, kind, _, _) in p.items() {
        let mut by: Vec<String> = Vec::new();
        if kind == pack::ItemKind::Preset && bundled.iter().any(|b| b == id) {
            by.push("bundled".into());
        }
        for o in others {
            if o.pack.items().iter().any(|(i, ..)| *i == id) {
                by.push(o.pack.id().to_string());
            }
        }
        if !by.is_empty() {
            out.push(json!({ "id": id, "kind": kind.as_str(), "shadows": by }));
        }
    }
    out
}

/// `knotwork pack install`.
pub fn install(ctx: &Ctx, a: &PackInstallArgs) -> CliResult<Outcome> {
    let dir = pack_store::packs_dir(ctx, a.packs.packs_dir.as_deref())?;
    let (files, integrity, p, _) = open_any(&a.pack)?;
    if let Integrity::Mismatch { expected, found } = &integrity {
        let msg = format!(
            "{}: the files do not match the pack's content_sha256 (edited after it was built, or damaged); \
             --force installs it anyway",
            a.pack.display()
        );
        if !a.force {
            return Err(CliError::validation("pack_damaged", msg)
                .with_details(json!({ "expected": expected, "content_sha256": found })));
        }
        ctx.warn(msg);
    }
    let existing = pack_store::installed(ctx, &dir);
    let others: Vec<&Installed> = existing.iter().filter(|i| i.pack.id() != p.id()).collect();
    let other_packs: Vec<PatternPack> = others.iter().map(|i| i.pack.clone()).collect();
    let issues = pack::validate_pack_with(&p, &other_packs);
    let n_err = errors(&issues);
    if n_err > 0 {
        for i in issues.iter().filter(|i| i.severity == IssueSeverity::Error) {
            ctx.warn(format!("{} {}{}: {}", i.code, i.file, i.path, i.message));
        }
        return Err(CliError::validation("pack_invalid", format!("{}: {n_err} error(s)", a.pack.display()))
            .with_details(json!({ "issues": issues.iter().map(issue_json).collect::<Vec<_>>() })));
    }
    for i in &issues {
        ctx.warn(format!("{} {}{}: {}", i.code, i.file, i.path, i.message));
    }
    let previous = existing.iter().find(|i| i.pack.id() == p.id());
    let replaced = previous.map(|i| i.pack.manifest.version.clone());
    // A copy of the same pack under another folder name (copied by hand) goes.
    if let Some(prev) = previous
        && prev.dir != dir.join(p.id())
    {
        fs::remove_dir_all(&prev.dir).map_err(|e| write_failed(&prev.dir, e))?;
    }
    let shadowed = shadows(&p, &others);
    let shadowed_by: Vec<Value> = super::presets::loose_presets(ctx)
        .into_iter()
        .filter(|u| p.presets.iter().any(|x| x.id == u.preset.id()))
        .map(|u| json!({ "id": u.preset.id(), "file": u.path.display().to_string() }))
        .collect();
    let files: Vec<(String, Vec<u8>)> = files.into_iter().filter(|(p, _)| !pack::is_junk(p)).collect();
    pack_store::install_files(&dir, p.id(), &files)?;
    let target = dir.join(p.id());
    if !ctx.json {
        let mut s = format!("installed {} {} into {}", p.id(), p.manifest.version, target.display());
        if let Some(v) = &replaced {
            s.push_str(&format!(" (replaced {v})"));
        }
        s.push('\n');
        for x in &shadowed {
            let by: Vec<&str> = x["shadows"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            s.push_str(&format!(
                "  {} {} shadows {}\n",
                x["kind"].as_str().unwrap_or(""),
                x["id"].as_str().unwrap_or(""),
                by.join(", ")
            ));
        }
        for x in &shadowed_by {
            s.push_str(&format!(
                "  preset {} is shadowed by {}\n",
                x["id"].as_str().unwrap_or(""),
                x["file"].as_str().unwrap_or("")
            ));
        }
        print_stdout(&s);
    }
    Ok(Outcome::new(
        "knot.pack.install/1",
        json!({
            "id": p.id(),
            "version": p.manifest.version,
            "dir": target.display().to_string(),
            "replaced": replaced,
            "integrity": integrity_json(&integrity),
            "shadows": shadowed,
            "shadowed_by": shadowed_by,
            "issues": issues.iter().map(issue_json).collect::<Vec<_>>(),
        }),
    ))
}

/// `knotwork pack uninstall`.
pub fn uninstall(ctx: &Ctx, a: &PackUninstallArgs) -> CliResult<Outcome> {
    if !is_valid_id(&a.id) {
        return Err(CliError::usage("bad_id", format!("{:?} is not a pack id", a.id)));
    }
    let dir = pack_store::packs_dir(ctx, a.packs.packs_dir.as_deref())?;
    let installed = pack_store::installed(ctx, &dir);
    let Some(found) = installed.iter().find(|i| i.pack.id() == a.id) else {
        return Err(CliError::usage(
            "not_installed",
            format!("no installed pack {:?} in {} (see `knotwork pack list`)", a.id, dir.display()),
        ));
    };
    pack_store::remove(&dir, &found.dir, &a.id)?;
    if !ctx.json {
        print_stdout(&format!("removed {} {}\n", a.id, found.pack.manifest.version));
    }
    Ok(Outcome::new(
        "knot.pack.uninstall/1",
        json!({ "id": a.id, "version": found.pack.manifest.version, "dir": found.dir.display().to_string() }),
    ))
}

/// `knotwork pack list` without a folder: the installed packs in load order.
pub fn list_installed(ctx: &Ctx, a: &PackListArgs) -> CliResult<Outcome> {
    let dir = pack_store::packs_dir(ctx, a.packs.packs_dir.as_deref())?;
    let installed = pack_store::installed(ctx, &dir);
    let rows: Vec<Value> = installed
        .iter()
        .map(|i| {
            let m = &i.pack.manifest;
            json!({
                "id": i.pack.id(),
                "name": m.name,
                "version": m.version,
                "licence": m.licence,
                "dir": i.dir.display().to_string(),
                "counts": counts(&i.pack),
                "integrity": i.integrity.as_str(),
            })
        })
        .collect();
    if !ctx.json {
        let mut s = String::new();
        for i in &installed {
            let m = &i.pack.manifest;
            s.push_str(&format!(
                "{:<28} {:<9} {:<14} {:>3} templates {:>3} presets  {:<9} {}\n",
                i.pack.id(),
                m.version,
                m.licence.as_deref().unwrap_or("no licence"),
                i.pack.templates.len(),
                i.pack.presets.len(),
                i.integrity.as_str(),
                m.name
            ));
        }
        print_stdout(&s);
        if installed.is_empty() {
            ctx.note(format!("no packs installed in {}", dir.display()));
        }
    }
    Ok(Outcome::new("knot.pack.installed/1", json!({ "dir": dir.display().to_string(), "packs": rows })))
}
