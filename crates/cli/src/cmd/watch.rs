//! `knotwork watch`: re-render on every save of the input, with a
//! 200 ms debounce; errors are printed and watching continues. With `--json`
//! each run is one NDJSON event on stdout.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use notify::{EventKind, RecursiveMode, Watcher};
use serde_json::json;

use crate::cli::WatchArgs;
use crate::cmd::render;
use crate::ctx::{Ctx, Envelope, Outcome};
use crate::error::{CliError, CliResult, Exit};
use crate::io::Input;

/// Quiet time after the last file event before re-rendering.
pub const DEBOUNCE: Duration = Duration::from_millis(200);

/// Runs `knotwork watch`.
pub fn run(ctx: &Ctx, a: &WatchArgs) -> CliResult<Outcome> {
    let Input::Path(path) = Input::parse(&a.render.input) else {
        return Err(CliError::usage("watch_needs_file", "watch needs an input file (not `-`, a code or a URL)"));
    };
    if ctx.json && crate::io::Output::parse(a.render.output.as_deref()) == crate::io::Output::Stdout {
        return Err(CliError::usage(
            "stdout_conflict",
            "--json prints NDJSON events on stdout; write the output to a file with -o <path>",
        ));
    }
    if ctx.json {
        // The NDJSON events are the output.
        ctx.set_envelope(Envelope::Off);
    }
    if a.once {
        let exit = render_once(ctx, a, 1);
        return Ok(Outcome { schema: "knot.watch/1", body: json!({ "runs": 1 }), forced: false, exit });
    }
    let name = path
        .file_name()
        .map(|n| n.to_os_string())
        .ok_or_else(|| CliError::usage("watch_needs_file", format!("{} is not a file", path.display())))?;
    let dir = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => PathBuf::from("."),
    };
    // Watch the directory, not the file: editors save by renaming over it.
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |ev| {
        let _ = tx.send(ev);
    })
    .map_err(|e| CliError::io("watch_failed", format!("cannot watch {}: {e}", dir.display())))?;
    watcher
        .watch(&dir, RecursiveMode::NonRecursive)
        .map_err(|e| CliError::io("watch_failed", format!("cannot watch {}: {e}", dir.display())))?;
    ctx.note(format!("watching {} (Ctrl-C to stop)", path.display()));
    let relevant = |ev: &notify::Event| {
        !matches!(ev.kind, EventKind::Access(_)) && ev.paths.iter().any(|p| p.file_name() == Some(name.as_os_str()))
    };
    let mut runs = 1;
    render_once(ctx, a, runs);
    loop {
        // Wait for a change to the input.
        match rx.recv() {
            Ok(Ok(ev)) if relevant(&ev) => {}
            Ok(Ok(_)) => continue,
            Ok(Err(e)) => {
                ctx.warn(format!("watch: {e}"));
                continue;
            }
            Err(_) => break,
        }
        // Debounce: wait until the directory has been quiet for 200 ms.
        loop {
            match rx.recv_timeout(DEBOUNCE) {
                Ok(_) => continue,
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return Err(watch_ended(&path)),
            }
        }
        runs += 1;
        render_once(ctx, a, runs);
    }
    Err(watch_ended(&path))
}

fn watch_ended(path: &Path) -> CliError {
    CliError::io("watch_failed", format!("stopped watching {}: the file watcher closed", path.display()))
}

/// One render; errors are printed (and reported as an event), never fatal.
fn render_once(ctx: &Ctx, a: &WatchArgs, run: u64) -> Exit {
    if a.clear {
        eprint!("\x1b[2J\x1b[H");
    }
    let t = Instant::now();
    let result = catch_unwind(AssertUnwindSafe(|| render::run(ctx, &a.render))).unwrap_or_else(|_| {
        Err(CliError::internal("panic", "internal error while rendering (this is a bug, please report it)"))
    });
    let ms = t.elapsed().as_millis() as u64;
    let output = a.render.output.clone().unwrap_or_else(|| "-".into());
    let exit = match &result {
        Ok(o) => o.exit,
        Err(e) => {
            ctx.error_line(&e.message);
            e.exit
        }
    };
    if ctx.json {
        let mut ev = json!({
            "event": "rendered",
            "run": run,
            "input": a.render.input,
            "output": output,
            "ok": result.is_ok(),
            "exit": exit.code(),
            "forced": result.as_ref().is_ok_and(|o| o.forced),
            "ms": ms,
        });
        if let Err(e) = &result {
            ev["error"] = json!({ "code": e.code, "message": e.message });
        }
        ctx.event(&ev);
    }
    exit
}
