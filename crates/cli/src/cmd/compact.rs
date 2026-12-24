//! `knotwork compact encode|decode`.

use knotwork_format::{Document, Layout, compact, write};
use knotwork_geom::Style;
use serde_json::json;

use crate::cli::{CompactCmd, CompactDecodeArgs, CompactEncodeArgs};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::io::{self, Input, Output};

/// Runs `knotwork compact …`.
pub fn run(ctx: &Ctx, cmd: &CompactCmd) -> CliResult<Outcome> {
    match cmd {
        CompactCmd::Encode(a) => encode(ctx, a),
        CompactCmd::Decode(a) => decode(ctx, a),
    }
}

fn encode(ctx: &Ctx, a: &CompactEncodeArgs) -> CliResult<Outcome> {
    let loaded = io::load(ctx, &a.input)?;
    let doc = &loaded.doc;
    let design = io::design(doc)?;
    let Some(model) = design.compact_model() else {
        let why = if design.as_grid().is_some() { "a Grid with half-integer rows" } else { "not a Grid Design" };
        return Err(CliError::validation(
            "not_compactable",
            format!("{}: {why}; Compact codes carry Grid Designs with whole rows only", a.input),
        )
        .with_details(json!({ "losses": design.compact_losses() })));
    };
    let code = compact::encode(&model).map_err(|e| CliError::validation("not_compactable", format!("{e}")))?;
    let mut losses: Vec<String> = design.compact_losses().into_iter().map(String::from).collect();
    if doc.style != Style::default() {
        losses.push("style".into());
    }
    if !doc.meta.is_empty() {
        losses.push("metadata".into());
    }
    for l in &losses {
        ctx.warn(format!("not carried by the Compact code: {l}"));
    }
    let text = if a.url { compact::url(&code, &a.base) } else { code.clone() };
    if !ctx.json {
        print_stdout(&format!("{text}\n"));
    }
    let mut body = json!({ "input": a.input, "code": code, "losses": losses });
    if a.url {
        body["url"] = json!(text);
    }
    Ok(Outcome::new("knot.compact.encode/1", body))
}

fn decode(ctx: &Ctx, a: &CompactDecodeArgs) -> CliResult<Outcome> {
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, false, false)?;
    let text = if a.code == "-" {
        let bytes = io::read_bytes(&Input::Stdin)?;
        String::from_utf8(bytes).map_err(|_| CliError::io("bad_compact_code", "stdin is not UTF-8 text"))?
    } else {
        a.code.clone()
    };
    let text = text.trim();
    let text = text.strip_prefix("compact:").unwrap_or(text);
    let code = if text.contains('#') {
        compact::from_url(text)
            .ok_or_else(|| CliError::io("bad_url", format!("{text:?} has no #k=<code> fragment")))?
            .to_string()
    } else {
        text.to_string()
    };
    let design = io::design_from_compact(&code)?;
    let g = design.as_grid().map(|g| (g.cols, g.rows.floor(), g.breaks.len()));
    let doc = Document::new(design, Style::default());
    let bytes = write(&doc, Layout::Pretty).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    out.write(&bytes)?;
    let (cols, rows, breaks) = g.unwrap_or_default();
    ctx.note(format!("{}: {cols}×{rows} grid, {breaks} breaks (Style defaults)", out.label()));
    Ok(Outcome::new(
        "knot.compact.decode/1",
        json!({ "code": code, "output": out.label(), "cols": cols, "rows": rows, "breaks": breaks }),
    ))
}
