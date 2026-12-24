//! `knotwork fill`: a closed outline → a boundary-following
//! Free-graph Design through `knotwork_core::shape_fill`.

use knotwork_core::{Design, FillLattice, shape_fill};
use knotwork_format::import::{outline_from_json, outline_from_svg};
use knotwork_format::{Document, Layout, write};
use knotwork_geom::{Quantity, Style};
use serde_json::json;

use crate::cli::{FillArgs, LatticeArg};
use crate::ctx::{Ctx, Outcome};
use crate::error::{CliError, CliResult};
use crate::io::Output;
use crate::units::num;

/// Runs `knotwork fill`.
pub fn run(ctx: &Ctx, a: &FillArgs) -> CliResult<Outcome> {
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, false, false)?;
    let label = a.outline.display().to_string();
    let text = std::fs::read_to_string(&a.outline)
        .map_err(|e| CliError::io("unreadable_input", format!("cannot read {label}: {e}")))?;
    let is_json = a.outline.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json"))
        || text.trim_start().starts_with(['[', '{']);
    let outline = if is_json { outline_from_json(&text) } else { outline_from_svg(&text) }
        .map_err(|e| CliError::io("bad_outline", format!("{label}: {e}")))?;
    let lattice = match a.lattice {
        LatticeArg::Square => FillLattice::Square,
        LatticeArg::Hex => FillLattice::Hex,
    };
    let graph = shape_fill(&outline, a.spacing, lattice).map_err(|e| match e {
        knotwork_core::Error::SizeLimit { .. } => {
            CliError::usage("fill_too_large", format!("{e}: use a larger --spacing or a smaller outline"))
        }
        _ => CliError::io("bad_outline", format!("{label}: {e}")),
    })?;
    let design = Design::free(graph);
    let knot =
        design.weave().map_err(|e| CliError::internal("fill_failed", format!("the fill does not weave: {e}")))?;
    // One fill cell is one Style cell, so the default Width (0.30 cell) suits the spacing.
    let style = Style { cell: Quantity::mm(a.spacing), ..Style::default() };
    let mut doc = Document::new(design.clone(), style);
    doc.meta.notes = Some(format!(
        "Shape fill of {} at {} mm ({:?} lattice).",
        a.outline.file_name().map_or(label.clone(), |f| f.to_string_lossy().into_owned()),
        num(a.spacing),
        lattice
    ));
    let bytes = write(&doc, Layout::Pretty).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    out.write(&bytes)?;
    let (v, e) = match &design.source {
        knotwork_core::Source::Free(g) => (g.vertices.len(), g.edges.len()),
        _ => (0, 0),
    };
    let validity = match knot.validity() {
        knotwork_core::Validity::Alternating => "alternating",
        _ => "non-alternating",
    };
    ctx.note(format!(
        "{}: free graph of {v} vertices, {e} edges — {} Strands, {} Crossings, {validity}",
        out.label(),
        knot.strands().len(),
        knot.crossings().len()
    ));
    Ok(Outcome::new(
        "knot.fill/1",
        json!({
            "output": out.label(),
            "outline_points": outline.len(),
            "spacing_mm": a.spacing,
            "lattice": match lattice { FillLattice::Square => "square", FillLattice::Hex => "hex" },
            "vertices": v,
            "edges": e,
            "strands": knot.strands().len(),
            "crossings": knot.crossings().len(),
            "validity": validity,
        }),
    ))
}
