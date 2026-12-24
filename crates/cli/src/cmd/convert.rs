//! `knotwork convert`: migrate or rewrite a Document; extract one
//! embedded in an SVG or PNG; export a Grid Design as a TikZ `celtic` picture.

use knotwork_format::{Layout, export, write};
use serde_json::json;

use crate::cli::{ConvertArgs, ConvertFormat};
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::io::{self, Output};

/// Runs `knotwork convert`.
pub fn run(ctx: &Ctx, a: &ConvertArgs) -> CliResult<Outcome> {
    let out = Output::parse(Some(&a.output));
    let format = match a.format {
        Some(f) => f,
        None => match out.ext().as_deref() {
            Some("tex") => ConvertFormat::Tex,
            Some("json") => ConvertFormat::Json,
            _ => ConvertFormat::Knot,
        },
    };
    out.check(ctx, false, false)?;
    let loaded = io::load(ctx, &a.input)?;
    if format == ConvertFormat::Tex {
        return tex(ctx, a, &out, &loaded);
    }
    let layout = if a.compact { Layout::Canonical } else { Layout::Pretty };
    let bytes = write(&loaded.doc, layout)
        .map_err(|e| CliError::internal("write_failed", format!("cannot write the Document: {e}")))?;
    out.write(&bytes)?;
    ctx.note(format!(
        "{}: Document {} from {} ({})",
        out.label(),
        loaded.doc.format_version,
        a.input,
        loaded.origin.name()
    ));
    Ok(Outcome::new(
        "knot.convert/1",
        json!({
            "input": a.input,
            "from": loaded.origin.name(),
            "output": out.label(),
            "format": "knot",
            "format_version": loaded.doc.format_version.to_string(),
            "layout": if a.compact { "canonical" } else { "pretty" },
            "bytes": bytes.len(),
            "losses": [],
        }),
    ))
}

/// `--format tex`: the TikZ `celtic` picture of a Grid Design.
fn tex(ctx: &Ctx, a: &ConvertArgs, out: &Output, loaded: &io::Loaded) -> CliResult<Outcome> {
    let design = io::design(&loaded.doc)?;
    let (text, losses) = export::tikz_celtic(design).map_err(|e| {
        CliError::validation("not_exportable", format!("{}: {e}; TikZ `celtic` carries Grid Designs only", a.input))
    })?;
    out.write(text.as_bytes())?;
    let losses: Vec<String> = losses.iter().map(ToString::to_string).collect();
    for l in &losses {
        ctx.warn(format!("tex: {l}"));
    }
    if loaded.doc.style != knotwork_geom::Style::default() {
        ctx.note("tex: Style is not exported; style the picture with the library's `celtic path` keys");
    }
    ctx.note(format!("{}: TikZ celtic picture from {} ({})", out.label(), a.input, loaded.origin.name()));
    Ok(Outcome::new(
        "knot.convert/1",
        json!({
            "input": a.input,
            "from": loaded.origin.name(),
            "output": out.label(),
            "format": "tex",
            "format_version": loaded.doc.format_version.to_string(),
            "layout": null,
            "bytes": text.len(),
            "losses": losses,
        }),
    ))
}
