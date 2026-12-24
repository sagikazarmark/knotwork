//! Global options, human output on stderr and the `--json` envelope.

use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Instant;

use serde_json::{Value, json};

use crate::cli::{ColorChoice, Global};
use crate::error::{CliError, Exit};

/// Crate version (all workspace crates share it).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What a successful command hands back to `main`.
#[derive(Debug)]
pub struct Outcome {
    /// Envelope schema id, `knot.<cmd>/1`.
    pub schema: &'static str,
    /// Report body.
    pub body: Value,
    /// `--force` let an Artifact with Validation errors through.
    pub forced: bool,
    /// Exit code: `Ok`, or `Validation` for a `check` whose report fails (the
    /// envelope is still the command's, with `ok: false`).
    pub exit: Exit,
}

impl Outcome {
    /// A non-forced outcome.
    pub fn new(schema: &'static str, body: Value) -> Outcome {
        Outcome { schema, body, forced: false, exit: Exit::Ok }
    }
}

/// Global context shared by every command.
#[derive(Debug)]
pub struct Ctx {
    /// `--json`.
    pub json: bool,
    /// `-q`.
    pub quiet: bool,
    /// `-v` count.
    pub verbose: u8,
    /// Colour stderr.
    pub color: bool,
    /// User preset directory.
    pub presets_dir: Option<PathBuf>,
    /// `--pack` folders (Zoomorph glyphs).
    pub packs: Vec<PathBuf>,
    start: Instant,
    envelope: AtomicU8,
}

/// How the final `--json` envelope is printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Envelope {
    /// Indented (one JSON document on stdout).
    Pretty = 0,
    /// One line, closing an NDJSON stream (`batch`).
    Line = 1,
    /// Not printed: the NDJSON events are the output (`watch`).
    Off = 2,
}

impl Ctx {
    /// From the parsed global flags.
    pub fn new(g: &Global) -> Ctx {
        Ctx {
            json: g.json,
            quiet: g.quiet,
            verbose: g.verbose,
            color: use_color(g.color),
            presets_dir: g.presets_dir.clone(),
            packs: g.packs.clone(),
            start: Instant::now(),
            envelope: AtomicU8::new(Envelope::Pretty as u8),
        }
    }

    fn paint(&self, code: &str, s: &str) -> String {
        if self.color { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }

    /// The default summary line (suppressed by `-q`).
    pub fn note(&self, msg: impl AsRef<str>) {
        if !self.quiet {
            eprintln!("{}", msg.as_ref());
        }
    }

    /// A warning (suppressed by `-q`).
    pub fn warn(&self, msg: impl AsRef<str>) {
        if !self.quiet {
            eprintln!("{} {}", self.paint("1;33", "warning:"), msg.as_ref());
        }
    }

    /// `-v`: info with the elapsed time.
    pub fn info(&self, msg: impl AsRef<str>) {
        if self.verbose >= 1 {
            let ms = self.start.elapsed().as_secs_f64() * 1000.0;
            eprintln!("{} [{ms:8.1} ms] {}", self.paint("2", "info:"), msg.as_ref());
        }
    }

    /// `-vv`: debug.
    pub fn debug(&self, msg: impl AsRef<str>) {
        if self.verbose >= 2 {
            eprintln!("{} {}", self.paint("2", "debug:"), msg.as_ref());
        }
    }

    /// Prints an error on stderr (always) and, with `--json`, the error envelope on stdout.
    pub fn report_error(&self, e: &CliError) {
        self.error_line(&e.message);
        if self.json {
            self.print_envelope(&error_envelope(e));
        }
    }

    /// Prints the success envelope (with `--json`).
    pub fn report_ok(&self, o: &Outcome) {
        if self.json {
            self.print_envelope(&json!({
                "schema": o.schema,
                "tool": tool_info(),
                "ok": o.exit == Exit::Ok,
                "exit": o.exit.code(),
                "forced": o.forced,
                "body": o.body,
            }));
        }
    }

    /// An `error:` line on stderr (always, even with `-q`).
    pub fn error_line(&self, msg: impl AsRef<str>) {
        eprintln!("{} {}", self.paint("1;31", "error:"), msg.as_ref());
    }

    /// Sets how the final envelope is printed (`batch` and `watch` stream NDJSON).
    pub fn set_envelope(&self, mode: Envelope) {
        self.envelope.store(mode as u8, Ordering::Relaxed);
    }

    fn print_envelope(&self, v: &Value) {
        match self.envelope.load(Ordering::Relaxed) {
            0 => print_json(v),
            1 => self.event(v),
            _ => {}
        }
    }

    /// Prints one NDJSON line on stdout (atomically with respect to other events).
    pub fn event(&self, v: &Value) {
        let mut s = serde_json::to_string(v).unwrap_or_else(|_| "{}".into());
        s.push('\n');
        print_stdout(&s);
    }
}

fn use_color(c: ColorChoice) -> bool {
    match c {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => {
            std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()) && std::io::stderr().is_terminal()
        }
    }
}

/// `tool` of the envelope.
pub fn tool_info() -> Value {
    json!({ "name": "knotwork", "version": VERSION, "core": VERSION, "prng": "chacha8" })
}

/// The `knot.error/1` envelope.
pub fn error_envelope(e: &CliError) -> Value {
    json!({
        "schema": "knot.error/1",
        "tool": tool_info(),
        "ok": false,
        "exit": e.exit.code(),
        "error": { "code": e.code, "message": e.message, "details": e.details },
    })
}

/// Prints a command's human result on stdout; a closed pipe is not an error.
pub fn print_stdout(s: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(s.as_bytes());
    let _ = out.flush();
}

fn print_json(v: &Value) {
    let mut s = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
    s.push('\n');
    print_stdout(&s);
}

/// `--version` text: every crate version and the PRNG.
pub fn long_version() -> String {
    format!(
        "{VERSION}\nknotwork-core {VERSION}\nknotwork-geom {VERSION}\nknotwork-render {VERSION}\nknotwork-fab {VERSION}\n\
         knotwork-format {VERSION} (document format {} through {})\nprng: chacha8",
        knotwork_format::FORMAT_VERSION,
        knotwork_format::FORMAT_VERSION_SUPPORTED
    )
}

impl Ctx {
    /// The Zoomorph glyphs of the `--pack` folders, `None` without
    /// packs; geom adds its built-in library behind them.
    pub fn glyphs(&self) -> crate::error::CliResult<Option<std::sync::Arc<knotwork_geom::GlyphLibrary>>> {
        if self.packs.is_empty() {
            return Ok(None);
        }
        let mut packs = Vec::with_capacity(self.packs.len());
        for dir in &self.packs {
            packs.push(crate::cmd::pack::load(dir)?);
        }
        Ok(Some(std::sync::Arc::new(knotwork_format::pack::glyph_library(&packs))))
    }
}

static GLYPHS: std::sync::OnceLock<std::sync::Arc<knotwork_geom::GlyphLibrary>> = std::sync::OnceLock::new();

/// Loads the `--pack` glyphs once for the whole run (see [`glyphs`]).
pub fn init_glyphs(ctx: &Ctx) -> crate::error::CliResult<()> {
    if let Some(lib) = ctx.glyphs()? {
        let _ = GLYPHS.set(lib);
    }
    Ok(())
}

/// The `--pack` glyphs for `LayoutOptions::glyphs` (`None` without packs).
pub fn glyphs() -> Option<std::sync::Arc<knotwork_geom::GlyphLibrary>> {
    GLYPHS.get().cloned()
}
