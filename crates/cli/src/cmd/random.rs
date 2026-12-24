//! `knotwork random`: seeded random Grid Designs, byte-identical
//! on every platform for the same seed and `knotwork-core` minor version.

use std::hash::{BuildHasher, Hasher};

use knotwork_core::{Border, ChaCha8Rng, Filters, RandomSpec, SeedableRng, SideSet, SymmetryOp, random};
use knotwork_format::{Document, Layout, write};
use knotwork_geom::Style;
use serde_json::json;

use crate::cli::{BorderArg, RandomArgs, SymmetryArg};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::io::Output;
use crate::units::plural;

/// A seed from OS entropy (std's randomly keyed hasher), mixed with time and pid.
fn entropy_seed() -> u64 {
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    if let Ok(d) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        h.write_u128(d.as_nanos());
    }
    h.write_u32(std::process::id());
    h.finish()
}

fn parse_filters(s: &str) -> CliResult<Filters> {
    let mut f = Filters::NONE;
    if s.trim() == "none" {
        return Ok(f);
    }
    for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match part {
            "tails" => f.tails = true,
            "ladders" => f.ladders = true,
            "donuts" => f.donuts = true,
            "twists" => f.twists = true,
            "sinks" => f.sinks = true,
            "all" => f = Filters::default(),
            other => {
                return Err(CliError::usage(
                    "bad_filter",
                    format!("unknown filter {other:?} (tails, ladders, donuts, twists, sinks, all or none)"),
                ));
            }
        }
    }
    Ok(f)
}

/// Runs `knotwork random`.
pub fn run(ctx: &Ctx, a: &RandomArgs) -> CliResult<Outcome> {
    let seed = a.seed.unwrap_or_else(entropy_seed);
    if a.print_seed {
        if !ctx.json {
            print_stdout(&format!("{seed}\n"));
        }
        return Ok(Outcome::new("knot.random/1", json!({ "seed": seed })));
    }
    let grid = a.grid.ok_or_else(|| CliError::usage("missing_grid", "--grid <CxR> is required"))?;
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, false, false)?;
    let symmetry = match a.symmetry {
        SymmetryArg::None => None,
        SymmetryArg::H => Some(SymmetryOp::MirrorH),
        SymmetryArg::V => Some(SymmetryOp::MirrorV),
        SymmetryArg::Hv => Some(SymmetryOp::MirrorHV),
        SymmetryArg::Rot2 => Some(SymmetryOp::Rot2),
        SymmetryArg::Rot4 => {
            if grid.cols != grid.rows {
                return Err(CliError::usage("bad_symmetry", "rot4 needs a square grid"));
            }
            Some(SymmetryOp::Rot4)
        }
    };
    let spec = RandomSpec {
        density: a.density,
        symmetry,
        filters: parse_filters(&a.filter)?,
        single_strand: a.single_strand,
        border: match a.border {
            BorderArg::Closed => Border::Closed,
            BorderArg::Open => Border::Open { sides: SideSet::ALL },
        },
        ..RandomSpec::new(grid.cols, grid.rows)
    };
    eprintln!("seed: {seed}");
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let design = random(&spec, &mut rng).map_err(|e| CliError::internal("generation_failed", e.to_string()))?;
    let knot = design.weave().map_err(|e| CliError::internal("generation_failed", e.to_string()))?;
    let breaks = design.as_grid().map_or(0, |g| g.breaks.len());
    let doc = Document::new(design, Style::default());
    let bytes = write(&doc, Layout::Pretty).map_err(|e| CliError::internal("write_failed", e.to_string()))?;
    out.write(&bytes)?;
    ctx.note(format!(
        "{}: random {}x{} grid, {}, {}, {}",
        out.label(),
        grid.cols,
        grid.rows,
        plural(breaks, "break"),
        plural(knot.strands().len(), "strand"),
        plural(knot.crossings().len(), "crossing")
    ));
    if a.single_strand && knot.strands().len() > 1 {
        ctx.warn(format!("could not join to a single Strand ({} remain)", knot.strands().len()));
    }
    Ok(Outcome::new(
        "knot.random/1",
        json!({
            "seed": seed,
            "output": out.label(),
            "cols": grid.cols,
            "rows": grid.rows,
            "density": a.density.to_string().parse::<f64>().unwrap_or(0.0),
            "breaks": breaks,
            "strands": knot.strands().len(),
            "crossings": knot.crossings().len(),
        }),
    ))
}
