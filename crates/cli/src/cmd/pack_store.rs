//! The installed-packs folder: `knotwork pack install` unpacks a pack
//! into `<packs-dir>/<pack id>/`, and `render --style/--material/--profile/
//! --tool` find their Presets there (after loose files in `--presets-dir`,
//! before the bundled ones). `<packs-dir>` defaults to `<presets-dir>/packs`.
//!
//! **Load order** (user packs latest first): `installed.json` lists
//! the ids in install order; folders copied in by hand (no tooling needed — a
//! pack is a plain folder) come first, by name. Dot folders are ignored.

use std::fs;
use std::path::{Path, PathBuf};

use knotwork_format::pack::{self, Entry, Integrity, PatternPack};
use serde_json::{Value, json};

use crate::ctx::Ctx;
use crate::error::{CliError, CliResult};

/// The index of install order, in the packs folder.
pub const INDEX: &str = "installed.json";

/// The default packs folder, `<presets-dir>/packs`.
pub fn default_dir(ctx: &Ctx) -> Option<PathBuf> {
    ctx.presets_dir.as_ref().map(|d| d.join("packs"))
}

/// `--packs-dir`, else `<presets-dir>/packs`, else a usage error.
pub fn packs_dir(ctx: &Ctx, arg: Option<&Path>) -> CliResult<PathBuf> {
    arg.map(Path::to_path_buf).or_else(|| default_dir(ctx)).ok_or_else(|| {
        CliError::usage(
            "no_packs_dir",
            "no packs folder: pass --packs-dir, or --presets-dir (KNOTWORK_PRESETS) to use <presets-dir>/packs",
        )
    })
}

/// An installed pack.
#[derive(Debug)]
pub struct Installed {
    /// Its folder.
    pub dir: PathBuf,
    /// The pack.
    pub pack: PatternPack,
    /// The seal check of its files.
    pub integrity: Integrity,
}

/// Reads a pack folder: its files (sorted, dot files skipped) and the pack.
pub fn load_with_files(dir: &Path) -> CliResult<(Vec<(String, Vec<u8>)>, PatternPack)> {
    let files = super::pack::read_dir(dir)?;
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    let p = pack::read(&entries).map_err(|e| {
        CliError::io("pack_unreadable", format!("{}: {e}", dir.display()))
            .with_details(json!({ "dir": dir.display().to_string() }))
    })?;
    Ok((files, p))
}

fn read_index(dir: &Path) -> Vec<String> {
    let Ok(bytes) = fs::read(dir.join(INDEX)) else { return Vec::new() };
    let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    v.get("order")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn write_index(dir: &Path, order: &[String]) -> CliResult<()> {
    let v = json!({ "format": "knot-packs-installed", "order": order });
    let text = serde_json::to_string_pretty(&v).unwrap_or_default() + "\n";
    fs::write(dir.join(INDEX), text)
        .map_err(|e| CliError::io("write_failed", format!("{}: {e}", dir.join(INDEX).display())))
}

/// The pack folder names under `dir` in load order (see the module docs).
pub fn load_order(dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join(pack::MANIFEST).is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    let index = read_index(dir);
    let mut out: Vec<String> = names.iter().filter(|n| !index.contains(n)).cloned().collect();
    out.extend(index.into_iter().filter(|i| names.contains(i)));
    out
}

/// Every installed pack under `dir`, in load order; unreadable ones are
/// reported and skipped.
pub fn installed(ctx: &Ctx, dir: &Path) -> Vec<Installed> {
    let mut out = Vec::new();
    for name in load_order(dir) {
        let d = dir.join(&name);
        match load_with_files(&d) {
            Ok((files, p)) => {
                let integrity = pack::integrity(&files).unwrap_or(Integrity::Unsealed { hash: String::new() });
                out.push(Installed { dir: d, pack: p, integrity });
            }
            Err(e) => ctx.warn(format!("skipping installed pack {}: {}", d.display(), e.message)),
        }
    }
    out
}

/// The installed packs of the default folder (none without `--presets-dir`).
pub fn installed_default(ctx: &Ctx) -> Vec<Installed> {
    match default_dir(ctx) {
        Some(d) if d.is_dir() => installed(ctx, &d),
        _ => Vec::new(),
    }
}

fn io(path: &Path, e: std::io::Error) -> CliError {
    CliError::io("write_failed", format!("{}: {e}", path.display()))
}

/// Writes `files` as the pack `id` under `dir` (replacing an installed copy
/// through a temporary folder) and moves it last in the load order.
pub fn install_files(dir: &Path, id: &str, files: &[(String, Vec<u8>)]) -> CliResult<()> {
    fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
    let target = dir.join(id);
    let tmp = dir.join(format!(".{id}.installing-{}", std::process::id()));
    if tmp.exists() {
        fs::remove_dir_all(&tmp).map_err(|e| io(&tmp, e))?;
    }
    for (rel, bytes) in files {
        // Paths come from archive::read or read_dir: relative, no `..`.
        let mut path = tmp.clone();
        for seg in rel.split('/') {
            if seg.is_empty() || seg == "." || seg == ".." {
                let _ = fs::remove_dir_all(&tmp);
                return Err(CliError::io("pack_unsafe_path", format!("refusing member path {rel:?}")));
            }
            path.push(seg);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        fs::write(&path, bytes).map_err(|e| io(&path, e))?;
    }
    if target.exists() {
        fs::remove_dir_all(&target).map_err(|e| io(&target, e))?;
    }
    fs::rename(&tmp, &target).map_err(|e| io(&target, e))?;
    let mut order: Vec<String> = read_index(dir).into_iter().filter(|i| i != id).collect();
    order.push(id.to_string());
    write_index(dir, &order)
}

/// Removes the installed pack `id` in `folder` (and its index entry).
pub fn remove(dir: &Path, folder: &Path, id: &str) -> CliResult<()> {
    fs::remove_dir_all(folder).map_err(|e| io(folder, e))?;
    let order: Vec<String> = read_index(dir).into_iter().filter(|i| i != id).collect();
    write_index(dir, &order)
}
