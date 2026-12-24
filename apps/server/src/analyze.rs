//! `POST /v1/analyze`: the body of `knotwork analyze --json` (`knot.analyze/1`),
//! field for field.
//!
//! The CLI is a binary crate, so its body is reproduced here from the same
//! library calls. `tests/render.rs` checks it against the CLI's output.
//! `input` is `"-"`, the CLI's spelling of a Document read from standard input.

use knotwork_core::{Design, EdgeState, Fact, Knot, Source, Theorem, Validity, gcd};
use knotwork_geom::{LayoutOptions, Purpose, layout};
use serde_json::{Value, json};

use crate::api::{self, Error, Loaded};

fn validity_name(v: &Validity) -> &'static str {
    match v {
        Validity::Alternating => "alternating",
        Validity::NonAlternating { .. } => "non_alternating",
        Validity::Open { .. } => "open",
        Validity::NonAlternatingOpen { .. } => "non_alternating_open",
    }
}

/// The PD-code dialect of `pd_code=true` (`knotwork analyze --dialect`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialect {
    /// `PD[X[1,5,2,4],…]` (Mathematica KnotTheory`).
    #[default]
    KnotTheory,
    /// `[[1,5,2,4],…]` with `# …` comments (SnapPy).
    SnapPy,
    /// A SageMath snippet.
    Sage,
    /// `[[1,5,2,4],…]` only.
    Raw,
}

impl Dialect {
    /// Parses `knottheory`, `snappy`, `sage` or `raw`.
    pub fn parse(s: &str) -> api::Result<Dialect> {
        Ok(match s {
            "knottheory" => Dialect::KnotTheory,
            "snappy" => Dialect::SnapPy,
            "sage" => Dialect::Sage,
            "raw" => Dialect::Raw,
            other => {
                return Err(Error::usage(
                    "bad_dialect",
                    format!("unknown dialect {other:?} (knottheory, snappy, sage or raw)"),
                ));
            }
        })
    }
}

/// What to add to the report.
#[derive(Clone, Copy, Debug, Default)]
pub struct AnalyzeOptions {
    /// `pd_code` member (`--pd-code`), in this dialect.
    pub pd_code: Option<Dialect>,
    /// `symmetry` member (`--symmetry`).
    pub symmetry: bool,
}

fn half_json(h: knotwork_core::Half) -> Value {
    if h.is_integer() { json!(h.floor()) } else { json!(h.to_f64()) }
}

/// The `knot.analyze/1` body of a loaded Document whose Knot is `knot`.
pub fn analyze_body(loaded: &Loaded, knot: &Knot, o: AnalyzeOptions) -> api::Result<Value> {
    let doc = &loaded.doc;
    let design = loaded.design()?;
    let counts = knot.counts();
    let closed = knot.validity().is_closed();

    let (design_json, grid) = match &design.source {
        Source::Grid(g) => (
            json!({
                "kind": "grid",
                "cols": g.cols,
                "rows": half_json(g.rows),
                "breaks": g.breaks.values().filter(|b| **b != knotwork_core::Break::None).count(),
                "masks": g.masks.len(),
                "border": if g.border.open_sides() == knotwork_core::SideSet::NONE { "closed" } else { "open" },
            }),
            Some(g),
        ),
        Source::Free(f) => (
            json!({
                "kind": "free",
                "cols": null,
                "rows": null,
                "breaks": null,
                "masks": null,
                "vertices": f.vertices.len(),
                "edges": f.edges.len(),
            }),
            None,
        ),
        Source::Polar(p) => (
            json!({
                "kind": "polar",
                "shape": match p.kind {
                    knotwork_core::PolarKind::Annulus => "annulus",
                    knotwork_core::PolarKind::Disc => "disc",
                    knotwork_core::PolarKind::Rosette { .. } => "rosette",
                },
                "sectors": p.sectors,
                "rings": half_json(p.rings),
                "breaks": p.breaks.values().filter(|b| **b != knotwork_core::Break::None).count(),
                "masks": p.masks.len(),
            }),
            None,
        ),
        Source::Lattice(l) => (
            json!({
                "kind": "lattice",
                "lattice": lattice_name(l),
                "extent": extent_json(l.extent),
                "breaks": l.breaks.values().filter(|b| **b != knotwork_core::Break::None).count(),
                "masks": l.masks.len(),
            }),
            None,
        ),
        Source::Border(b) => (border_json(design, b), None),
        _ => (json!({ "kind": "unknown" }), None),
    };
    let mut design_json = design_json;
    if !design.capsules.is_empty() {
        design_json["capsules"] = json!({
            "placements": design.capsules.len(),
            "library": design.capsule_library.len(),
            "reversing": design.placements_reversing(),
        });
    }

    // gcd prediction: a Plait (no Breaks, no Masks, whole rows, closed border).
    let plait = grid.filter(|g| {
        g.breaks.values().all(|b| *b == knotwork_core::Break::None)
            && g.masks.is_empty()
            && g.rows.is_integer()
            && g.border.open_sides() == knotwork_core::SideSet::NONE
            && design.terminations.is_empty()
    });
    let gcd_json = match (plait, knotwork_core::applicable_theorem(design)) {
        (Some(g), _) => {
            let (c, r) = (u64::from(g.cols), u64::from(g.rows.floor()));
            let d = gcd(c, r);
            json!({ "cols": c, "rows": r, "gcd": d, "predicted_strands": d, "matches": counts.strands as u64 == d })
        }
        (None, Some(Fact::StrandCountTheorem { theorem: Theorem::AnnulusGcd, q, n: Some(p), value, .. })) => json!({
            "theorem": "annulus", "rings": half_json(p), "sectors": q, "gcd": value,
            "predicted_strands": value, "matches": counts.strands as u64 == u64::from(value),
        }),
        (None, Some(Fact::StrandCountTheorem { theorem: Theorem::TriangleCount, p, value, .. })) => json!({
            "theorem": "triangle", "side": p, "gcd": null,
            "predicted_strands": value, "matches": counts.strands as u64 == u64::from(value),
        }),
        _ => Value::Null,
    };

    // Parity law #strands ≡ gcd(p, q) + #breaks (mod 2) on type-0 Grids.
    let sc = knot.scaffold();
    let along = sc.edges().filter(|e| sc.edge_state(*e) == EdgeState::WallAlong).count();
    let parity_ok = match grid {
        Some(g)
            if along == 0
                && g.masks.is_empty()
                && g.rows.is_integer()
                && g.border.open_sides() == knotwork_core::SideSet::NONE
                && design.terminations.is_empty() =>
        {
            let breaks = g.breaks.values().filter(|b| **b != knotwork_core::Break::None).count() as u64;
            let expect = (gcd(u64::from(g.cols), u64::from(g.rows.floor())) + breaks) % 2;
            json!(counts.strands as u64 % 2 == expect)
        }
        _ => Value::Null,
    };

    // Euler: Regions = Crossings + 1 + shadow components (closed planar Knots).
    let euler_ok = if closed && knot.scaffold().genus() == 0 {
        json!(counts.regions == counts.crossings + 1 + counts.shadow_components)
    } else {
        Value::Null
    };

    let square = grid.is_some()
        || design.as_lattice().is_some_and(|l| matches!(l.extent, knotwork_core::LatticeExtent::Rect { .. }));
    let strand_list = strands(doc, design, knot, square);

    let pd = o.pd_code.map(|d| pd_code_json(knot, d)).transpose()?;
    let mut body = json!({
        "input": "-",
        "design": design_json,
        "knot": {
            "strands": counts.strands,
            "open_strands": counts.open_strands,
            "crossings": counts.crossings,
            "regions": counts.regions,
            "shadow_components": counts.shadow_components,
            "validity": validity_name(knot.validity()),
            "gcd": gcd_json,
            "parity_ok": parity_ok,
            "euler_ok": euler_ok,
            "strand_list": strand_list,
        },
    });
    if o.symmetry {
        body["symmetry"] = symmetry_json(design);
    }
    if let Some(pd) = pd {
        body["pd_code"] = pd;
    }
    Ok(body)
}

fn strands(doc: &knotwork_format::Document, design: &Design, knot: &Knot, grid: bool) -> Vec<Value> {
    let scene = layout(knot, design, &doc.style, Purpose::Screen, &LayoutOptions::default()).ok();
    let steps = knot.counts().route_len.clone();
    knot.strands()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let route = steps.get(i).copied().unwrap_or(s.route.len() as u32);
            // A route step joins two neighbouring crossing sites: half a cell diagonal on a Grid.
            let cells = if grid {
                json!((f64::from(route) * std::f64::consts::FRAC_1_SQRT_2 * 1000.0).round() / 1000.0)
            } else {
                Value::Null
            };
            let mm = scene
                .as_ref()
                .and_then(|sc| sc.strands.iter().find(|x| x.index == s.id.0))
                .map_or(Value::Null, |x| json!((x.length_mm * 1000.0).round() / 1000.0));
            json!({
                "id": s.id.0,
                "crossings": s.passes.iter().map(|p| p.crossing).collect::<std::collections::BTreeSet<_>>().len(),
                "passes": s.passes.len(),
                "closed": s.closed,
                "route_steps": route,
                "length_cells": cells,
                "length_mm": mm,
                "fingerprint": format!("{}:{:016x}", s.fingerprint.crossings, s.fingerprint.hash),
            })
        })
        .collect()
}

fn lattice_name(l: &knotwork_core::LatticeSource) -> &'static str {
    use knotwork_core::{Axis, LatticeKind, Wrap};
    match (&l.lattice, l.wrap()) {
        (_, Some(Wrap::Torus)) => "torus",
        (_, Some(Wrap::Cylinder { axis: Axis::X })) => "cylinder-x",
        (_, Some(Wrap::Cylinder { axis: Axis::Y })) => "cylinder-y",
        (LatticeKind::Square, _) => "square",
        (LatticeKind::Tri, _) => "tri",
        (LatticeKind::Hex, _) => "hex",
        (LatticeKind::Tilted, _) => "tilted",
        _ => "unknown",
    }
}

fn extent_json(e: knotwork_core::LatticeExtent) -> Value {
    use knotwork_core::LatticeExtent as E;
    match e {
        E::Rect { cols, rows } => {
            json!({ "kind": "rect", "cols": cols, "rows": rows, "label": format!("{cols}×{rows}") })
        }
        E::Triangle { side } => {
            json!({ "kind": "triangle", "side": side, "label": format!("triangle of side {side}") })
        }
        E::Parallelogram { a, b } => {
            json!({ "kind": "parallelogram", "a": a, "b": b, "label": format!("{a}×{b} parallelogram") })
        }
        E::Hexagon { radius } => {
            json!({ "kind": "hexagon", "radius": radius, "label": format!("hexagon of radius {radius}") })
        }
    }
}

fn border_json(design: &Design, b: &knotwork_core::BorderSource) -> Value {
    use knotwork_core::CornerStyle;
    let r6 = |v: f64| (v * 1e6).round() / 1e6;
    let unit = b.unit.resolve(design).ok();
    let lay = b.layout(design).ok();
    json!({
        "kind": "border",
        "path": b.path.kind_name(),
        "closed": b.path.is_closed(),
        "path_length_cells": r6(b.path.length()),
        "unit": unit.map(|u| json!({
            "cols": u.cols,
            "rows": u.cell_rows(),
            "breaks": u.breaks.values().filter(|x| **x != knotwork_core::Break::None).count(),
        })),
        "corner": match &b.corner {
            CornerStyle::Plait => "plait",
            CornerStyle::Mitre => "mitre",
            CornerStyle::Bend => "bend",
            CornerStyle::Unit(_) => "unit",
        },
        "corners": lay.as_ref().map(|l| l.corners.len()),
        "repeats": lay.as_ref().map(|l| l.repeats),
        "stretch_pct": lay.as_ref().map(|l| (l.mean_stretch() * 1000.0).round() / 10.0),
        "runs": lay.as_ref().map(|l| l.runs.iter().map(|r| json!({
            "length_cells": r6(r.length),
            "repeats": r.repeats,
            "stretch": r6(r.stretch),
            "spacer_cells": r6(r.spacer),
        })).collect::<Vec<_>>()),
        "cols": null,
        "rows": null,
        "breaks": null,
        "masks": null,
    })
}

fn pd_code_json(knot: &Knot, dialect: Dialect) -> api::Result<Value> {
    use knotwork_format::export::{PdDialect, pd_code, sage_snippet};
    let pd = knot.pd_code().map_err(|e| {
        let why = match e {
            knotwork_core::Error::Unsupported(m) => m.to_string(),
            e => e.to_string(),
        };
        Error::validation("pd_code_unsupported", format!("no PD code: {why}"))
            .with_details(json!({ "validity": validity_name(knot.validity()) }))
    })?;
    let (name, text) = match dialect {
        Dialect::KnotTheory => ("knottheory", pd_code(&pd, PdDialect::KnotTheory)),
        Dialect::SnapPy => ("snappy", pd_code(&pd, PdDialect::SnapPy)),
        Dialect::Sage => ("sage", sage_snippet(&pd)),
        Dialect::Raw => ("raw", pd_code(&pd, PdDialect::Raw)),
    };
    let n = pd.components.len();
    let mut linking = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            linking.push(json!({ "a": i, "b": j, "linking_number": pd.linking_number(i, j) }));
        }
    }
    Ok(json!({
        "dialect": name,
        "text": text,
        "crossings": pd.crossings,
        "components": pd.components.iter().map(|c| json!({
            "strand": c.strand.0, "first": c.first, "arcs": c.arcs,
        })).collect::<Vec<_>>(),
        "omitted_strands": pd.omitted.iter().map(|s| s.0).collect::<Vec<_>>(),
        "writhe": pd.writhe(),
        "linking": linking,
        "validity": validity_name(&pd.validity),
    }))
}

fn symmetry_json(design: &Design) -> Value {
    let r = knotwork_core::classify_symmetry(design);
    json!({
        "break_set": r.break_set.map(|c| c.as_str()),
        "ops": r.knot.iter().map(|s| json!({ "op": s.op.as_str(), "weave": s.weave.as_str() })).collect::<Vec<_>>(),
        "frieze": r.frieze.map(|f| json!({
            "class": f.class.iuc(),
            "conway": f.class.conway(),
            "period_cells": f.period_cells,
        })),
    })
}
