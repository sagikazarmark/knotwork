//! Post-build step of the web release: fills `sw.js`'s precache
//! list and build id from what `dx build --platform web --release` wrote.
//!
//! ```text
//! dx build --platform web --release --debug-symbols false --wasm-split --features wasm-split
//! cargo run -p knotwork-studio --example pwa_precache -- <target>/dx/knotwork-studio/release/web/public [--prune]
//! ```
//!
//! The list is the current build only: every `bundled_path` in dx's asset
//! manifest (`../.manifest.json` next to `public/`: the wasm and its split
//! chunks, the JS glue, CSS; `public/` files appear there as `../*`) plus the
//! files copied from `public/` (`index.html`, `manifest.webmanifest`,
//! `icons/*`), never `sw.js` itself or the `.br` siblings. dx does not clear
//! `assets/` between builds; `--prune` deletes hashed files a previous build
//! left behind so they are not deployed. The build id is an FNV-1a hash of
//! the list, the bytes of the unhashed files and the worker's code, so it
//! changes exactly when what the worker serves does. `just build-web`
//! runs both steps.
//!
//! Std only, deterministic and idempotent: `sw.js` is rewritten from the
//! template `apps/studio/public/sw.js` (dx minifies its own copy).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ID_MARK: &str = "// @@BUILD_ID@@";
const LIST_MARK: &str = "// @@PRECACHE@@";

fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= u64::from(*b);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// Every `"bundled_path": "<name>"` in dx's `.manifest.json`.
fn bundled_paths(manifest: &str) -> BTreeSet<String> {
    let key = "\"bundled_path\"";
    let mut out = BTreeSet::new();
    let mut rest = manifest;
    while let Some(i) = rest.find(key) {
        rest = &rest[i + key.len()..];
        let Some(open) = rest.find('"') else { break };
        let Some(len) = rest[open + 1..].find('"') else { break };
        let name = &rest[open + 1..open + 1 + len];
        // `public/` files appear as `../<path>`; they are walked separately.
        if !name.starts_with("../") {
            out.insert(name.to_owned());
        }
        rest = &rest[open + 1 + len..];
    }
    out
}

fn walk(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            walk(&path, root, out)?;
        } else {
            out.push(path.strip_prefix(root).expect("under root").to_path_buf());
        }
    }
    Ok(())
}

fn run(public: &Path, prune: bool) -> Result<String, String> {
    // Hash the unmarked index so this step remains idempotent. The resulting
    // marker identifies the bytes a tab loaded, not whichever worker controls it.
    let index_path = public.join("index.html");
    let index = std::fs::read_to_string(&index_path).map_err(|e| format!("index.html: {e}"))?;
    let mut index = index;
    if let Some(start) = index.find("\n<meta name=\"knot-build\"") {
        let end = index[start + 1..].find('\n').ok_or("unterminated knot-build marker")? + start + 2;
        index.replace_range(start..end, "");
    }
    if !index.contains("</head>") {
        return Err("index.html has no </head> for the build marker".into());
    }
    std::fs::write(&index_path, &index).map_err(|e| format!("index.html: {e}"))?;
    let manifest_path = public.parent().ok_or("no parent directory")?.join(".manifest.json");
    let manifest = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("{}: {e} (run `dx build --platform web --release` first)", manifest_path.display()))?;
    let assets = bundled_paths(&manifest);
    if assets.is_empty() {
        return Err(format!("{}: no bundled assets", manifest_path.display()));
    }
    let mut files = Vec::new();
    walk(public, public, &mut files).map_err(|e| format!("{}: {e}", public.display()))?;
    files.sort();

    let mut list: Vec<String> = Vec::new();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut stale = Vec::new();
    for rel in &files {
        let name = rel.to_string_lossy().replace('\\', "/");
        if name == "sw.js" || name.ends_with(".br") || name.ends_with(".gz") || name.starts_with('.') {
            continue;
        }
        if let Some(asset) = name.strip_prefix("assets/") {
            if !assets.contains(asset) {
                stale.push(rel.clone());
                continue;
            }
            fnv1a(&mut hash, name.as_bytes());
        } else {
            fnv1a(&mut hash, name.as_bytes());
            fnv1a(&mut hash, &std::fs::read(public.join(rel)).map_err(|e| format!("{name}: {e}"))?);
        }
        list.push(name);
    }
    for a in &assets {
        if !list.iter().any(|n| n.strip_prefix("assets/") == Some(a.as_str())) {
            return Err(format!("assets/{a} is in the dx manifest but not in {}", public.display()));
        }
    }
    if !list.iter().any(|n| n == "index.html") {
        return Err("index.html missing".into());
    }
    // `index.html` first: it is what a cold offline start needs.
    list.sort_by_key(|n| (n != "index.html", n.clone()));

    // The template, not dx's copy: dx minifies `public/*.js`, which drops the
    // marker comments and folds `knot-${BUILD_ID}` into a constant.
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("public/sw.js");
    let sw = std::fs::read_to_string(&template).map_err(|e| format!("{}: {e}", template.display()))?;
    let sw_path = public.join("sw.js");
    // The worker's own code is part of the build id too (marker lines excluded).
    for line in sw.lines().filter(|l| !l.ends_with(ID_MARK) && !l.ends_with(LIST_MARK)) {
        fnv1a(&mut hash, line.as_bytes());
    }
    let id = format!("{:016x}", hash);
    let marked = index.replace("</head>", &format!("\n<meta name=\"knot-build\" content=\"{id}\">\n</head>"));
    std::fs::write(&index_path, marked).map_err(|e| format!("index.html: {e}"))?;
    let _ = std::fs::remove_file(public.join("index.html.br"));
    let _ = std::fs::remove_file(public.join("index.html.gz"));
    // One line per marker, so a second run replaces the first one's output.
    let json: Vec<String> = list.iter().map(|n| format!("{n:?}")).collect();
    let mut out = String::with_capacity(sw.len() + 4096);
    let (mut saw_id, mut saw_list) = (false, false);
    for line in sw.lines() {
        if line.trim_end().ends_with(ID_MARK) {
            out.push_str(&format!("const BUILD_ID = {id:?}; {ID_MARK}\n"));
            saw_id = true;
        } else if line.trim_end().ends_with(LIST_MARK) {
            out.push_str(&format!("const PRECACHE = [{}]; {LIST_MARK}\n", json.join(", ")));
            saw_list = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !(saw_id && saw_list) {
        return Err(format!("{}: markers {ID_MARK} / {LIST_MARK} not found", template.display()));
    }
    std::fs::write(&sw_path, out).map_err(|e| format!("{}: {e}", sw_path.display()))?;
    // dx pre-compressed the template; a stale `sw.js.br` would be served instead.
    let _ = std::fs::remove_file(public.join("sw.js.br"));

    let mut report = format!("sw.js: cache knot-{id}, {} files precached\n", list.len());
    for rel in &stale {
        if prune {
            std::fs::remove_file(public.join(rel)).map_err(|e| format!("{}: {e}", rel.display()))?;
            let _ = std::fs::remove_file(public.join(format!("{}.br", rel.display())));
            report.push_str(&format!("pruned stale {}\n", rel.display()));
        } else {
            report.push_str(&format!("stale (not precached; --prune deletes) {}\n", rel.display()));
        }
    }
    Ok(report)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let prune = args.iter().any(|a| a == "--prune");
    let Some(dir) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: pwa_precache <dx public dir> [--prune]");
        return ExitCode::from(1);
    };
    match run(Path::new(dir), prune) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("pwa_precache: {e}");
            ExitCode::from(2)
        }
    }
}
