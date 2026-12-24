//! `knotwork analyze`: counts, Validity, the gcd prediction and
//! per-Strand lengths.

use knotwork_core::{EdgeState, Fact, Knot, Source, Theorem, Validity, gcd};
use knotwork_geom::{LayoutOptions, Purpose, layout};
use serde_json::{Value, json};

use crate::cli::{AnalyzeArgs, PdDialectArg};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::io;
use crate::units::num;

/// The Validity name used in reports and fixtures.
pub fn validity_name(v: &Validity) -> &'static str {
    match v {
        Validity::Alternating => "alternating",
        Validity::NonAlternating { .. } => "non_alternating",
        Validity::Open { .. } => "open",
        Validity::NonAlternatingOpen { .. } => "non_alternating_open",
    }
}

/// A whole number as an integer, a half as `n.5`.
pub fn half_json(h: knotwork_core::Half) -> Value {
    if h.is_integer() { json!(h.floor()) } else { json!(h.to_f64()) }
}

/// Runs `knotwork analyze`.
pub fn run(ctx: &Ctx, a: &AnalyzeArgs) -> CliResult<Outcome> {
    let loaded = io::load(ctx, &a.input)?;
    let doc = &loaded.doc;
    let design = io::design(doc)?;
    let knot = design.weave().map_err(|e| CliError::io("invalid_design", format!("cannot build the Design: {e}")))?;
    let counts = knot.counts();
    let closed = knot.validity().is_closed();

    // Design.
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
        // Polar annulus or disc, cylinder (F&M Thm 2), triangle (Mercat).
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

    // Parity law #strands ≡ gcd(p, q) + #breaks (mod 2): Grids whose Breaks are
    // all edge deletions (type 0), whole rows, closed border, no Masks.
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

    // Euler: Regions = Crossings + 1 + shadow components (closed planar Knots). Not
    // checked on a torus: Breaks may leave a Region that wraps round it (not a disc).
    let euler_ok = if closed && knot.scaffold().genus() == 0 {
        json!(counts.regions == counts.crossings + 1 + counts.shadow_components)
    } else {
        Value::Null
    };

    // Square cells: Grids and square, tilted or wrapped lattices.
    let square = grid.is_some()
        || design.as_lattice().is_some_and(|l| matches!(l.extent, knotwork_core::LatticeExtent::Rect { .. }));
    let strand_list = strands(ctx, doc, design, &knot, square);

    let pd = if a.pd_code { Some(pd_code_json(&knot, a.dialect)?) } else { None };
    let symmetry = a.symmetry.then(|| symmetry_json(design));

    let mut body = json!({
        "input": a.input,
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
    if let Some(s) = symmetry {
        body["symmetry"] = s;
    }
    if let Some(pd) = pd {
        if !ctx.json {
            print_stdout(pd["text"].as_str().unwrap_or(""));
        }
        body["pd_code"] = pd;
    } else if !ctx.json {
        print_stdout(&human(&body, a.strands));
    }
    Ok(Outcome::new("knot.analyze/1", body))
}

fn strands(
    ctx: &Ctx,
    doc: &knotwork_format::Document,
    design: &knotwork_core::Design,
    knot: &Knot,
    grid: bool,
) -> Vec<Value> {
    let scene = match layout(knot, design, &doc.style, Purpose::Screen, &LayoutOptions::default()) {
        Ok(s) => Some(s),
        Err(e) => {
            ctx.warn(format!("no strand lengths in mm: cannot lay out ({e})"));
            None
        }
    };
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

/// The lattice kind as reported: `square`, `tri`, `hex`, `tilted`, `torus`,
/// `cylinder-x` (top and bottom glued) or `cylinder-y` (left and right glued).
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

fn human(b: &Value, list: bool) -> String {
    let d = &b["design"];
    let k = &b["knot"];
    let mut s = String::new();
    match d["kind"].as_str() {
        Some("grid") => s.push_str(&format!(
            "design     grid {}×{}, {} breaks, {} masks, {} border\n",
            d["cols"],
            d["rows"],
            d["breaks"],
            d["masks"],
            d["border"].as_str().unwrap_or("")
        )),
        Some("free") => {
            s.push_str(&format!("design     free graph, {} vertices, {} edges\n", d["vertices"], d["edges"]))
        }
        Some("polar") => s.push_str(&format!(
            "design     polar {}, {} sectors × {} rings, {} breaks, {} masks\n",
            d["shape"].as_str().unwrap_or(""),
            d["sectors"],
            d["rings"],
            d["breaks"],
            d["masks"]
        )),
        Some("lattice") => s.push_str(&format!(
            "design     {} lattice, {}, {} breaks, {} masks\n",
            d["lattice"].as_str().unwrap_or(""),
            d["extent"]["label"].as_str().unwrap_or(""),
            d["breaks"],
            d["masks"]
        )),
        Some("border") => {
            s.push_str(&format!(
                "design     {} border, {} Units of {}×{} cells, {} corners ({}), stretch {} %\n",
                d["path"].as_str().unwrap_or(""),
                d["repeats"],
                d["unit"]["cols"],
                d["unit"]["rows"],
                d["corners"],
                d["corner"].as_str().unwrap_or(""),
                d["stretch_pct"],
            ));
        }
        _ => s.push_str("design     unknown source\n"),
    }
    if let Some(c) = d.get("capsules") {
        s.push_str(&format!(
            "capsules   {} placed from a library of {}{}\n",
            c["placements"],
            c["library"],
            if c["reversing"] == json!(true) { " (a mirrored placement is turned over)" } else { "" }
        ));
    }
    s.push_str(&format!("strands    {} ({} open)\n", k["strands"], k["open_strands"]));
    s.push_str(&format!("crossings  {}\n", k["crossings"]));
    s.push_str(&format!("regions    {}\n", k["regions"]));
    s.push_str(&format!("validity   {}\n", k["validity"].as_str().unwrap_or("")));
    let g = &k["gcd"];
    let verdict = |g: &Value| if g["matches"] == json!(true) { "matches" } else { "MISMATCH" };
    if g.is_null() {
        s.push_str("gcd        n/a (not a plain Plait)\n");
    } else if g["theorem"] == json!("annulus") {
        s.push_str(&format!(
            "gcd        gcd(2·{}, {}) = {} predicted strands: {}\n",
            g["rings"],
            g["sectors"],
            g["gcd"],
            verdict(g)
        ));
    } else if g["theorem"] == json!("triangle") {
        s.push_str(&format!(
            "count      ⌊({} + 1)/2⌋ = {} predicted strands: {}\n",
            g["side"],
            g["predicted_strands"],
            verdict(g)
        ));
    } else {
        s.push_str(&format!(
            "gcd        gcd({}, {}) = {} predicted strands: {}\n",
            g["cols"],
            g["rows"],
            g["gcd"],
            if g["matches"] == json!(true) { "matches" } else { "MISMATCH" }
        ));
    }
    let tri = |v: &Value| match v.as_bool() {
        Some(true) => "ok",
        Some(false) => "FAILED",
        None => "n/a",
    };
    s.push_str(&format!("parity     {}\n", tri(&k["parity_ok"])));
    s.push_str(&format!("euler      {}\n", tri(&k["euler_ok"])));
    if let Some(sym) = b.get("symmetry") {
        s.push_str(&symmetry_human(sym));
    }
    if list && let Some(arr) = k["strand_list"].as_array() {
        for st in arr {
            let mm = st["length_mm"].as_f64().map_or_else(|| "?".into(), num);
            s.push_str(&format!(
                "strand {:<3} {:>4} crossings  {}  {} mm\n",
                st["id"].as_u64().unwrap_or(0) + 1,
                st["crossings"],
                if st["closed"] == json!(true) { "closed" } else { "open  " },
                mm
            ));
        }
    }
    s
}

/// The Border part of `knotwork analyze`: path, Unit, corners, repeats and stretch.
fn border_json(design: &knotwork_core::Design, b: &knotwork_core::BorderSource) -> Value {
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

/// The `pd_code` member of `knotwork analyze --pd-code`: the text in the
/// chosen dialect plus the code as data.
fn pd_code_json(knot: &Knot, dialect: PdDialectArg) -> CliResult<Value> {
    use knotwork_format::export::{PdDialect, pd_code, sage_snippet};
    let pd = knot.pd_code().map_err(|e| {
        let why = match e {
            knotwork_core::Error::Unsupported(m) => m.to_string(),
            e => e.to_string(),
        };
        CliError::validation("pd_code_unsupported", format!("no PD code: {why}"))
            .with_details(json!({ "validity": validity_name(knot.validity()) }))
    })?;
    let (name, text) = match dialect {
        PdDialectArg::Knottheory => ("knottheory", pd_code(&pd, PdDialect::KnotTheory)),
        PdDialectArg::Snappy => ("snappy", pd_code(&pd, PdDialect::SnapPy)),
        PdDialectArg::Sage => ("sage", sage_snippet(&pd)),
        PdDialectArg::Raw => ("raw", pd_code(&pd, PdDialect::Raw)),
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

/// The `symmetry` member of `knotwork analyze --symmetry`.
pub fn symmetry_json(design: &knotwork_core::Design) -> Value {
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

fn symmetry_human(s: &Value) -> String {
    let mut out = String::new();
    if let Some(class) = s["break_set"].as_str() {
        let ops: Vec<String> = s["ops"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|o| {
                format!("{} {}", o["op"].as_str().unwrap_or(""), o["weave"].as_str().unwrap_or("").replace('_', " "))
            })
            .collect();
        let ops = if ops.is_empty() { "no symmetry".to_string() } else { ops.join(", ") };
        out.push_str(&format!("symmetry   {class}: {ops}\n"));
    }
    if let Some(f) = s["frieze"].as_object() {
        out.push_str(&format!(
            "frieze     {} ({}), period {} cell(s)\n",
            f["class"].as_str().unwrap_or(""),
            f["conway"].as_str().unwrap_or(""),
            f["period_cells"]
        ));
    }
    if out.is_empty() {
        out.push_str("symmetry   n/a (Grid and Border Sources only)\n");
    }
    out
}
