//! `knotwork import --from …`: other tools' formats → Document,
//! with an honest report of what was lost or assumed.

use knotwork_format::import::{
    ImportError, ImportReport, Keymap, ascii, celtic_knot_maker_url, font_tiles, knotter, tikz_celtic,
};
use knotwork_format::{Layout, write};
use serde_json::{Value, json};

use crate::cli::{ImportArgs, ImportFrom, KeymapArg};
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::io::{self, Input, Output};

/// The input text; `literal` lets a non-existent path be the text itself (a link or code).
fn text_input(input: &str, literal: bool) -> CliResult<String> {
    let i = Input::parse(input);
    let bytes = match &i {
        // A URL or bare code typed on the command line is the input itself.
        Input::Url(u) => return Ok(u.clone()),
        Input::Compact(c) => return Ok(c.clone()),
        Input::Path(p) if literal && !p.exists() => {
            return Ok(input.to_string());
        }
        _ => io::read_bytes(&i)?,
    };
    String::from_utf8(bytes).map_err(|_| CliError::io("not_text", format!("{} is not UTF-8 text", i.label())))
}

fn import_error(e: ImportError) -> CliError {
    CliError::io("import_failed", format!("cannot import: {e}"))
}

/// Runs `knotwork import`.
pub fn run(ctx: &Ctx, a: &ImportArgs) -> CliResult<Outcome> {
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, false, false)?;
    let imported = |r: Result<knotwork_format::import::Imported, ImportError>| {
        r.map(|imp| (imp.document, Some(imp.report))).map_err(import_error)
    };
    let (doc, report): (_, Option<ImportReport>) = match a.from {
        ImportFrom::CkmUrl => imported(celtic_knot_maker_url(text_input(&a.input, true)?.trim()))?,
        ImportFrom::Ascii => imported(ascii(&text_input(&a.input, false)?))?,
        // A snippet typed on the command line (`size={4,4}, …`) is the input itself.
        ImportFrom::Tikz => imported(tikz_celtic(&text_input(&a.input, a.input.contains(['{', '=', '\\']))?))?,
        ImportFrom::Font => {
            let keymap = match a.keymap {
                KeymapArg::KnotsZoo => Keymap::KnotsZoo,
                KeymapArg::Clanbadge => Keymap::ClanBadge,
            };
            imported(font_tiles(&text_input(&a.input, false)?, keymap))?
        }
        ImportFrom::Knotter => imported(knotter(&io::read_bytes(&Input::parse(&a.input))?))?,
        ImportFrom::Compact => {
            let text = text_input(&a.input, true)?;
            (io::from_text(text.trim())?.doc, None)
        }
        ImportFrom::Knot => (io::load(ctx, &a.input)?.doc, None),
    };
    let bytes = write(&doc, Layout::Pretty).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    out.write(&bytes)?;
    let (source, losses, assumptions) = match &report {
        Some(r) => (r.source, r.losses.iter().map(ToString::to_string).collect::<Vec<_>>(), r.assumptions.clone()),
        None => (if a.from == ImportFrom::Compact { "compact" } else { "knot" }, Vec::new(), Vec::new()),
    };
    for l in &losses {
        ctx.warn(format!("import: {l}"));
    }
    for s in &assumptions {
        ctx.note(format!("assumed: {s}"));
    }
    let grid = doc.design.as_grid().map_or(
        Value::Null,
        |g| json!({ "cols": g.cols, "rows": crate::cmd::analyze::half_json(g.rows), "breaks": g.breaks.len() }),
    );
    let free = match &doc.design.source {
        knotwork_core::Source::Free(g) => json!({ "vertices": g.vertices.len(), "edges": g.edges.len() }),
        _ => Value::Null,
    };
    ctx.note(format!("{}: imported from {source}", out.label()));
    Ok(Outcome::new(
        "knot.import/1",
        json!({
            "source": source,
            "output": out.label(),
            "grid": grid,
            "free": free,
            "losses": losses,
            "assumptions": assumptions,
        }),
    ))
}
