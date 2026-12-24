//! `knotwork`: a thin command-line wrapper over the Knotwork crates.
//!
//! Every arrow of the pipeline is one call into the owning crate; this binary
//! holds no topology, geometry or validation code. Exit codes are stable:
//! 0 ok, 1 usage, 2 validation, 3 I/O or input, 4 internal.

// Doc comments in this crate double as clap help text (`--help`), where brackets
// such as `[:STEP]` are literal grammar, not intra-doc links.
#![allow(rustdoc::broken_intra_doc_links, rustdoc::invalid_html_tags)]

mod cli;
mod cmd;
mod ctx;
mod error;
mod fabconv;
mod io;
mod toolconv;
mod units;

use std::ffi::OsString;
use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;
use std::sync::Mutex;

use clap::{CommandFactory, FromArgMatches};

use crate::cli::{Cli, Command};
use crate::ctx::{Ctx, Outcome, VERSION};
use crate::error::{CliError, CliResult, Exit};

static PANIC: Mutex<Option<String>> = Mutex::new(None);

fn dispatch(ctx: &Ctx, cmd: &Command) -> CliResult<Outcome> {
    match cmd {
        Command::Render(a) => cmd::render::run(ctx, a),
        Command::Convert(a) => cmd::convert::run(ctx, a),
        Command::Random(a) => cmd::random::run(ctx, a),
        Command::Analyze(a) => cmd::analyze::run(ctx, a),
        Command::Fit(a) => cmd::fit::run(ctx, a),
        Command::Check(a) => cmd::check::run(ctx, a),
        Command::Schema(a) => cmd::schema::run(ctx, a),
        Command::Compact(c) => cmd::compact::run(ctx, c),
        Command::Presets(c) => cmd::presets::run(ctx, c),
        Command::Import(a) => cmd::import::run(ctx, a),
        Command::Batch(a) => cmd::batch::run(ctx, a),
        Command::Nest(a) => cmd::nest::run(ctx, a),
        Command::Watch(a) => cmd::watch::run(ctx, a),
        Command::Worksheet(a) => cmd::worksheet::run(ctx, a),
        Command::Pack(c) => cmd::pack::run(ctx, c),
        Command::Glyphs(c) => cmd::glyphs::run(ctx, c),
        Command::Fill(a) => cmd::fill::run(ctx, a),
        Command::Licences => cmd::licences::run(ctx),
    }
}

/// Clap errors: help and version exit 0; every usage error exits 1 (not clap's 2).
fn clap_error(e: clap::Error, json: bool) -> ExitCode {
    use clap::error::ErrorKind;
    match e.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            let _ = e.print();
            ExitCode::SUCCESS
        }
        _ => {
            let _ = e.print();
            if json {
                let text = e.render().to_string();
                let first = text.lines().next().unwrap_or("usage error").trim_start_matches("error: ").to_string();
                let err = CliError::usage("usage", first).with_details(serde_json::json!({ "clap": text }));
                // The clap message is already on stderr; print only the envelope.
                println!("{}", serde_json::to_string_pretty(&ctx::error_envelope(&err)).unwrap_or_default());
            }
            ExitCode::from(Exit::Usage.code())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    let json_hint = args.iter().skip(1).take_while(|a| *a != "--").any(|a| a == "--json");
    let command = Cli::command().version(VERSION).long_version(ctx::long_version());
    let cli = match command.try_get_matches_from(&args).and_then(|m| Cli::from_arg_matches(&m)) {
        Ok(c) => c,
        Err(e) => return clap_error(e, json_hint),
    };
    let ctx = Ctx::new(&cli.global);

    panic::set_hook(Box::new(|info| {
        let msg = match (info.payload().downcast_ref::<&str>(), info.payload().downcast_ref::<String>()) {
            (Some(s), _) => (*s).to_string(),
            (_, Some(s)) => s.clone(),
            _ => "panic".to_string(),
        };
        let at = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
        if let Ok(mut p) = PANIC.lock() {
            *p = Some(format!("{msg}{at}"));
        }
    }));
    let result =
        panic::catch_unwind(AssertUnwindSafe(|| ctx::init_glyphs(&ctx).and_then(|()| dispatch(&ctx, &cli.cmd))));
    let result = result.unwrap_or_else(|_| {
        let msg = PANIC.lock().ok().and_then(|mut p| p.take()).unwrap_or_else(|| "panic".into());
        Err(CliError::internal("panic", format!("internal error (this is a bug, please report it): {msg}")))
    });
    match result {
        Ok(o) => {
            ctx.report_ok(&o);
            ExitCode::from(o.exit.code())
        }
        Err(e) => {
            ctx.report_error(&e);
            ExitCode::from(e.exit.code())
        }
    }
}
