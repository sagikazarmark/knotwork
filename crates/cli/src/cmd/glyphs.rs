//! `knotwork glyphs`: the Zoomorph glyphs a Design can name —
//! built in, or from `--pack` folders (`heads/*.json`).

use std::fmt::Write as _;

use knotwork_geom::kurbo::Shape;
use knotwork_geom::{GlyphLibrary, GlyphRef, builtin_glyph_ids};
use serde_json::{Value, json};

use crate::cli::{GlyphShowArgs, GlyphsCmd};
use crate::ctx::{Ctx, Outcome, print_stdout};
use crate::error::{CliError, CliResult};
use crate::io::Output;

/// Runs `knotwork glyphs`.
pub fn run(ctx: &Ctx, c: &GlyphsCmd) -> CliResult<Outcome> {
    match c {
        GlyphsCmd::List => list(ctx),
        GlyphsCmd::Show(a) => show(ctx, a),
    }
}

/// Every glyph with where it comes from: pack glyphs (later packs first) shadow built-ins.
fn all(ctx: &Ctx) -> CliResult<Vec<(knotwork_geom::Glyph, String)>> {
    let mut out: Vec<(knotwork_geom::Glyph, String)> = Vec::new();
    for dir in ctx.packs.iter().rev() {
        let p = crate::cmd::pack::load(dir)?;
        for g in &p.glyphs {
            if !out.iter().any(|(x, _)| x.id == g.glyph.id) {
                out.push((g.glyph.clone(), format!("{} ({})", p.id(), g.file)));
            }
        }
    }
    let builtin = GlyphLibrary::builtin();
    for (id, _, _) in builtin_glyph_ids() {
        if let Some(g) = builtin.get(id)
            && !out.iter().any(|(x, _)| x.id == id)
        {
            out.push((g.clone(), "built-in".to_string()));
        }
    }
    out.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    Ok(out)
}

fn list(ctx: &Ctx) -> CliResult<Outcome> {
    let gs = all(ctx)?;
    let items: Vec<Value> = gs
        .iter()
        .map(|(g, from)| json!({ "id": g.id, "kind": g.kind.as_str(), "title": g.title, "from": from }))
        .collect();
    if !ctx.json {
        let mut s = String::new();
        for (g, from) in &gs {
            let _ = writeln!(s, "{:<24} {:<5} {:<20} {from}", g.id, g.kind.as_str(), g.title);
        }
        print_stdout(&s);
    }
    Ok(Outcome::new("knot.glyphs/1", json!({ "glyphs": items })))
}

fn show(ctx: &Ctx, a: &GlyphShowArgs) -> CliResult<Outcome> {
    let r = GlyphRef::parse(&a.id);
    let gs = all(ctx)?;
    let Some((g, from)) = gs.iter().find(|(g, _)| g.id == r.id) else {
        return Err(CliError::io("unknown_glyph", format!("no glyph {:?} (built in or in --pack folders)", r.id))
            .with_details(json!({ "known": gs.iter().map(|(g, _)| g.id.clone()).collect::<Vec<_>>() })));
    };
    let out = Output::parse(a.output.as_deref());
    out.check(ctx, false, false)?;
    let json_file = out.ext().as_deref() == Some("json");
    let bytes = if json_file {
        knotwork_format::glyph::write_glyph(g).map_err(|e| CliError::internal("write_failed", e.to_string()))?
    } else {
        preview(g, &r).into_bytes()
    };
    out.write(&bytes)?;
    if out != Output::Stdout {
        ctx.note(format!("{}: {} ({}, {from})", out.label(), g.id, g.kind.as_str()));
    }
    Ok(Outcome::new(
        "knot.glyphs/1",
        json!({ "id": g.id, "kind": g.kind.as_str(), "title": g.title, "from": from, "output": out.label(),
                "format": if json_file { "json" } else { "svg" } }),
    ))
}

/// An SVG preview: the glyph fitted to a 10 mm neck pointing right, the neck
/// opening in red with an arrow along the Strand's tangent.
fn preview(g: &knotwork_geom::Glyph, r: &GlyphRef) -> String {
    let end = knotwork_geom::StrandEnd {
        strand: 0,
        at_end: true,
        kind: knotwork_geom::EndKind::Zoomorph { glyph: r.to_string() },
        at: knotwork_geom::kurbo::Point::new(20.0, 0.0),
        tangent: knotwork_geom::kurbo::Vec2::new(1.0, 0.0),
        width_mm: 10.0,
    };
    let f = knotwork_geom::fit_glyph(g, &end, r);
    let b = f.body.bounding_box().union(knotwork_geom::kurbo::Rect::new(0.0, -5.0, 20.0, 5.0)).inflate(3.0, 3.0);
    let d = |p: &knotwork_geom::kurbo::BezPath| knotwork_format::glyph::glyph_path_data(p, 3);
    let n = &f.neck;
    let half = knotwork_geom::kurbo::Vec2::new(n.direction.y, -n.direction.x) * (0.5 * n.width);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.1}mm\" height=\"{h:.1}mm\" viewBox=\"{x:.3} {y:.3} {w:.3} {h:.3}\">\n\
         <title>{id}</title>\n\
         <rect x=\"0\" y=\"-5\" width=\"20\" height=\"10\" fill=\"#e69f00\" stroke=\"#000\" stroke-width=\"0.6\"/>\n\
         <path d=\"{edge}\" fill=\"none\" stroke=\"#000\" stroke-width=\"1.2\" stroke-linejoin=\"round\"/>\n\
         <path d=\"{body}\" fill=\"#e69f00\" fill-rule=\"evenodd\"/>\n\
         <line x1=\"{ax:.3}\" y1=\"{ay:.3}\" x2=\"{bx:.3}\" y2=\"{by:.3}\" stroke=\"#d00\" stroke-width=\"0.4\"/>\n\
         <line x1=\"{cx:.3}\" y1=\"{cy:.3}\" x2=\"{tx:.3}\" y2=\"{ty:.3}\" stroke=\"#d00\" stroke-width=\"0.4\"/>\n\
         </svg>\n",
        x = b.x0,
        y = b.y0,
        w = b.width(),
        h = b.height(),
        id = g.id,
        edge = d(&f.edge),
        body = d(&f.body),
        ax = (n.at + half).x,
        ay = (n.at + half).y,
        bx = (n.at - half).x,
        by = (n.at - half).y,
        cx = n.at.x,
        cy = n.at.y,
        tx = (n.at + n.direction * 4.0).x,
        ty = (n.at + n.direction * 4.0).y,
    )
}
