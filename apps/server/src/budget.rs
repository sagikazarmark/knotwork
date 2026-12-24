//! The render work budget: Designs too large for a shared server are
//! refused (422 `design_too_large`) before any layout or drawing, from
//! numbers that cost nothing to read (Source sizes), then from the woven
//! Knot's Crossing count.

use axum::http::StatusCode;
use knotwork_core::{CornerStyle, Design, Knot, LatticeExtent, Source, UnitRef};
use serde_json::json;

use crate::api::ErrorKind;
use crate::config::Limits;
use crate::error::{ApiError, ApiResult};

fn too_large(what: &str, value: f64, limit: f64) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorKind::Input,
        "design_too_large",
        format!("the Design's {what} ({value}) exceeds this server's limit ({limit})"),
    )
    .with_details(json!({ "what": what, "value": value, "limit": limit }))
}

fn side(what: &str, v: u32, l: &Limits) -> ApiResult<()> {
    if v > l.max_grid_side { Err(too_large(what, f64::from(v), f64::from(l.max_grid_side))) } else { Ok(()) }
}

fn unit(u: &UnitRef, l: &Limits) -> ApiResult<()> {
    if let UnitRef::Grid(g) = u {
        side("unit columns", g.cols, l)?;
        side("unit rows", g.rows.ceil(), l)?;
    }
    Ok(())
}

/// Checks a Design's Source sizes (recursively into its Capsule library)
/// without building anything.
pub fn check_source(design: &Design, l: &Limits) -> ApiResult<()> {
    check_source_at(design, l, 0)
}

fn check_source_at(design: &Design, l: &Limits, depth: u32) -> ApiResult<()> {
    if depth > 4 {
        return Err(too_large("Capsule nesting depth", f64::from(depth), 4.0));
    }
    let max_side = f64::from(l.max_grid_side);
    match &design.source {
        Source::Grid(g) => {
            side("columns", g.cols, l)?;
            side("rows", g.rows.ceil(), l)?;
        }
        Source::Polar(p) => {
            side("sectors", p.sectors, l)?;
            side("rings", p.cell_rings(), l)?;
        }
        Source::Lattice(t) => match t.extent {
            LatticeExtent::Rect { cols, rows } => {
                side("columns", cols, l)?;
                side("rows", rows, l)?;
            }
            LatticeExtent::Triangle { side: s } => side("triangle side", s, l)?,
            LatticeExtent::Parallelogram { a, b } => {
                side("parallelogram side", a, l)?;
                side("parallelogram side", b, l)?;
            }
            LatticeExtent::Hexagon { radius } => side("hexagon diameter", radius.saturating_mul(2) + 1, l)?,
        },
        Source::Border(b) => {
            let len = b.path.length();
            // A Border may run round a square of the largest side.
            if !(len.is_finite() && len <= 4.0 * max_side) {
                return Err(too_large("Border path length in cells", len, 4.0 * max_side));
            }
            if let Some(r) = b.repeats
                && f64::from(r) > 4.0 * max_side
            {
                return Err(too_large("Border repeats", f64::from(r), 4.0 * max_side));
            }
            unit(&b.unit, l)?;
            if let CornerStyle::Unit(u) = &b.corner {
                unit(u, l)?;
            }
        }
        Source::Free(f) if f.edges.len() > l.max_crossings => {
            return Err(too_large("Free graph edges", f.edges.len() as f64, l.max_crossings as f64));
        }
        // A Source kind this build does not know cannot be built anyway.
        _ => {}
    }
    if design.capsules.len() > 4096 {
        return Err(too_large("Capsule placements", design.capsules.len() as f64, 4096.0));
    }
    for c in &design.capsule_library {
        check_source_at(&c.design, l, depth + 1)?;
    }
    Ok(())
}

/// Checks the woven Knot's Crossing count.
pub fn check_knot(knot: &Knot, l: &Limits) -> ApiResult<()> {
    let n = knot.counts().crossings;
    if n > l.max_crossings {
        return Err(too_large("Crossing count", n as f64, l.max_crossings as f64));
    }
    Ok(())
}
