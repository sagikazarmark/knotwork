//! `knotwork fit`: the repeat counts that fill a target length
//! with a Border's Units — `knotwork-core`'s model-level candidates (`fit_border`)
//! converted to millimetres by `knotwork-fab` (`fit_to_length`).

use knotwork_core::{FitPolicy, fit_border};
use knotwork_fab::{Exclusion, LengthFit, UnitRepeat, fit_to_length};
use knotwork_geom::Unit;
use serde_json::{Value, json};

use crate::cli::{FitArgs, FitPolicyArg};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::io;
use crate::units::{Length, SizeSpec, num, parse_size};

/// A physical length in mm (`300mm`, `30cm`, `11.8in`).
fn length_mm(s: &str, flag: &str) -> CliResult<f64> {
    match parse_size(s) {
        Ok(SizeSpec::Longest(Length::Mm(v))) => Ok(v),
        Ok(_) => Err(CliError::usage("bad_length", format!("{flag} {s:?}: one physical length (mm, cm or in)"))),
        Err(e) => Err(CliError::usage("bad_length", format!("{flag}: {e}"))),
    }
}

/// What is being fitted, in cells and millimetres.
struct Subject {
    cells: u32,
    unit_mm: f64,
    corners: u32,
    corner_cells: f64,
    label: String,
}

fn subject(ctx: &Ctx, a: &FitArgs) -> CliResult<Subject> {
    let Some(input) = &a.input else {
        let unit = a.unit.as_deref().ok_or_else(|| CliError::usage("missing_unit", "--unit is required without IN"))?;
        if a.cells == 0 {
            return Err(CliError::usage("bad_cells", "--cells must be at least 1"));
        }
        return Ok(Subject {
            cells: a.cells,
            unit_mm: length_mm(unit, "--unit")?,
            corners: a.corners,
            corner_cells: f64::from(a.corner_cells),
            label: format!("{}-cell Unit", a.cells),
        });
    };
    let loaded = io::load(ctx, input)?;
    let doc = &loaded.doc;
    let design = io::design(doc)?;
    let b = design.as_border().ok_or_else(|| CliError::usage("not_a_border", "IN is not a Border Design"))?;
    let bad = |e: knotwork_core::Error| CliError::io("invalid_design", format!("cannot resolve the Border: {e}"));
    let unit = b.unit.resolve(design).map_err(bad)?;
    let corners = b.corners(design).map_err(bad)?;
    let cell_mm = match doc.style.cell.unit {
        Unit::Mm => doc.style.cell.value,
        Unit::In => doc.style.cell.value * 25.4,
        Unit::Pt => doc.style.cell.value * 25.4 / 72.0,
        _ => return Err(CliError::usage("bad_cell", "the Style's cell size is not a physical length")),
    };
    let unit_mm = match &a.unit {
        Some(u) => length_mm(u, "--unit")?,
        None => cell_mm * f64::from(unit.cols),
    };
    let corner_cells = corners.iter().map(|c| c.length).sum::<f64>() / (corners.len().max(1) as f64);
    Ok(Subject {
        cells: unit.cols,
        unit_mm,
        corners: corners.len() as u32,
        corner_cells,
        label: format!("{} border, {}×{} Unit", b.path.kind_name(), unit.cols, unit.cell_rows()),
    })
}

/// Runs `knotwork fit`.
pub fn run(ctx: &Ctx, a: &FitArgs) -> CliResult<Outcome> {
    let target = length_mm(&a.length, "--length")?;
    let s = subject(ctx, a)?;
    let exclusions = a
        .exclude
        .iter()
        .enumerate()
        .map(|(i, e)| Ok(Exclusion { label: format!("exclusion {}", i + 1), length_mm: length_mm(e, "--exclude")? }))
        .collect::<CliResult<Vec<_>>>()?;
    let usable = target - exclusions.iter().map(|e| e.length_mm).sum::<f64>();
    if usable <= 0.0 {
        return Err(CliError::usage("bad_length", "the exclusions cover the whole length"));
    }
    if !(0.0..100.0).contains(&a.tolerance) {
        return Err(CliError::usage("bad_tolerance", "--tolerance is a percentage in 0..100"));
    }
    let policy = match a.policy {
        FitPolicyArg::Stretch => FitPolicy::Stretch { tolerance: a.tolerance / 100.0 },
        FitPolicyArg::Spacer => FitPolicy::Spacer,
        FitPolicyArg::Exact => FitPolicy::Exact,
    };
    // Model units are nominal cells.
    let cell = s.unit_mm / f64::from(s.cells);
    let candidates = fit_border(usable / cell, f64::from(s.cells), s.corner_cells, s.corners, policy);
    let unit = UnitRepeat {
        cells_per_repeat: s.cells,
        repeat_nominal_mm: s.unit_mm,
        corner_cells: s.corner_cells.round() as u32,
    };
    let mut fits = fit_to_length(target, &exclusions, &unit, &candidates, a.tolerance);
    match a.policy {
        FitPolicyArg::Stretch => {}
        // Nominal Units, the remainder left as a spacer.
        FitPolicyArg::Spacer => {
            fits = candidates
                .iter()
                .map(|c| {
                    let resulting = f64::from(c.repeats) * s.unit_mm + f64::from(s.corners) * s.corner_cells * cell;
                    let spacer = (usable - resulting).max(0.0);
                    LengthFit {
                        repeats: c.repeats,
                        corner_count: c.corner_count,
                        cell_mm: cell,
                        resulting_mm: resulting,
                        stretch_pct: 0.0,
                        spacer_mm: (spacer > 1e-9).then_some(spacer),
                        closes_within_mm: spacer,
                    }
                })
                .collect();
        }
        FitPolicyArg::Exact => fits.retain(|f| f.stretch_pct.abs() < 1e-9 && f.spacer_mm.is_none()),
    }
    let fit_json = |f: &LengthFit| {
        let f = f.rounded();
        json!({
            "repeats": f.repeats,
            "corner_count": f.corner_count,
            "cell_mm": f.cell_mm,
            "resulting_mm": f.resulting_mm,
            "stretch_pct": f.stretch_pct,
            "spacer_mm": f.spacer_mm,
            "closes_within_mm": f.closes_within_mm,
        })
    };
    let body = json!({
        "input": a.input,
        "subject": s.label,
        "target_mm": target,
        "usable_mm": usable,
        "unit": { "cells": s.cells, "nominal_mm": s.unit_mm, "cell_mm": cell },
        "corners": { "count": s.corners, "cells": s.corner_cells },
        "policy": match a.policy {
            FitPolicyArg::Stretch => "stretch",
            FitPolicyArg::Spacer => "spacer",
            FitPolicyArg::Exact => "exact",
        },
        "tolerance_pct": a.tolerance,
        "candidates": candidates.iter().map(|c| json!({
            "repeats": c.repeats,
            "stretch": (c.stretch * 1e6).round() / 1e6,
            "spacer_cells": (c.spacer_units * 1e6).round() / 1e6,
            "corner_count": c.corner_count,
        })).collect::<Vec<_>>(),
        "fits": fits.iter().map(fit_json).collect::<Vec<_>>(),
    });
    if !ctx.json {
        print_stdout(&human(&body));
    }
    Ok(Outcome::new("knot.fit/1", body))
}

fn human(b: &Value) -> String {
    let f = |v: &Value| v.as_f64().map_or_else(|| "–".to_string(), num);
    let cells = b["unit"]["cells"].as_u64().unwrap_or(1) as usize;
    let mut s = format!(
        "fit        {} into {} mm ({} mm usable), Unit {} mm = {} of {} mm",
        b["subject"].as_str().unwrap_or(""),
        f(&b["target_mm"]),
        f(&b["usable_mm"]),
        f(&b["unit"]["nominal_mm"]),
        crate::units::plural(cells, "cell"),
        f(&b["unit"]["cell_mm"]),
    );
    if b["corners"]["count"].as_u64().unwrap_or(0) > 0 {
        s.push_str(&format!(", {} Corner units of {} cells", b["corners"]["count"], f(&b["corners"]["cells"])));
    }
    s.push('\n');
    let fits = b["fits"].as_array().cloned().unwrap_or_default();
    if fits.is_empty() {
        s.push_str("no fit     no repeat count fills the length within the tolerance\n");
        return s;
    }
    s.push_str("repeats  cell mm  stretch %  spacer mm  length mm\n");
    for x in fits {
        s.push_str(&format!(
            "{:>7}  {:>7}  {:>9}  {:>9}  {:>9}\n",
            x["repeats"].to_string(),
            f(&x["cell_mm"]),
            f(&x["stretch_pct"]),
            f(&x["spacer_mm"]),
            f(&x["resulting_mm"]),
        ));
    }
    s
}
