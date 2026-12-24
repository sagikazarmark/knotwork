//! Per-element Style overrides: a colour per
//! Strand keyed by its fingerprint in `Design::strand_overrides` (the
//! Document's `design.overrides.strands`), orphan detection with a "drop"
//! command, identity carried across edits, and per-vertex Cusp overrides of
//! Free graphs (`design.overrides.vertices`, stored verbatim). Pure.
//!
//! **Which map wins.** Strand colours set in the editor go to
//! `Design::strand_overrides` (per-element override);
//! files may also carry `Colouring::PerStrand { overrides }` in the Style. Both
//! are honoured: [`with_strand_overrides`] folds the Design's
//! map into the Style used for drawing and exporting, the Design's entry
//! winning. They apply under Per Strand and Custom colouring; Single, Per
//! Braid and Region colouring ignore them (the Inspector says so).
//!
//! **Identity across edits.** A fingerprint hashes the Strand's crossing
//! sequence, so an edit that changes the Strand changes it. After every new
//! Knot the editor re-keys each override that no longer matches: the old
//! Strand with that fingerprint is followed through
//! `strand_identity_match` to the new Strand ([`rekey`]). Overrides
//! that match nothing are *orphaned* — kept and listed with a
//! **Drop** action ([`orphans`], [`drop_orphans`]).

use std::collections::{BTreeMap, BTreeSet};

use knotwork_core::{Design, Knot, StrandFingerprint, StrandId, strand_identity_match};
use knotwork_format::Document;
use knotwork_geom::{Colouring, Rgba, Style};
use serde_json::{Value, json};

use super::ops::{Op, StrandColourEdit, vertex_overrides};

/// The Style the Design is drawn and exported with: the Design's Strand
/// colours folded into Per Strand / Custom colouring (Design wins).
pub fn with_strand_overrides(style: &Style, design: &Design) -> Style {
    if design.strand_overrides.is_empty() {
        return style.clone();
    }
    let mut s = style.clone();
    let add = |map: &mut BTreeMap<String, Rgba>| {
        for (fp, o) in &design.strand_overrides {
            if let Some(c) = o.colour {
                map.insert(fp.to_string(), Rgba(c[0], c[1], c[2], c[3]));
            }
        }
    };
    match &mut s.colouring {
        Colouring::PerStrand { overrides } => add(overrides),
        Colouring::Custom { map, .. } => add(map),
        _ => {}
    }
    s
}

/// True when the Style's colouring honours per-Strand overrides.
pub fn colouring_takes_overrides(style: &Style) -> bool {
    matches!(style.colouring, Colouring::PerStrand { .. } | Colouring::Custom { .. })
}

/// The override colour of a Strand, if any (Design first, then Style).
pub fn strand_colour(doc: &Document, fp: StrandFingerprint) -> Option<Rgba> {
    if let Some(c) = doc.design.strand_overrides.get(&fp).and_then(|o| o.colour) {
        return Some(Rgba(c[0], c[1], c[2], c[3]));
    }
    match &doc.style.colouring {
        Colouring::PerStrand { overrides } => overrides.get(&fp.to_string()).copied(),
        _ => None,
    }
}

/// The command setting (or with `None` clearing) one Strand's colour.
pub fn colour_op(design: &Design, fp: StrandFingerprint, colour: Option<Rgba>) -> Op {
    let before = design.strand_overrides.get(&fp).and_then(|o| o.colour);
    Op::StrandColours(vec![StrandColourEdit { fingerprint: fp, before, after: colour.map(|c| [c.0, c.1, c.2, c.3]) }])
}

/// An orphaned override.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Orphan {
    /// In `Design::strand_overrides`.
    Design(StrandFingerprint),
    /// In the Style's Per Strand / Custom map (by key).
    Style(String),
}

/// Every override whose fingerprint matches no Strand of `knot` (which must
/// be the Knot of `doc.design`).
pub fn orphans(doc: &Document, knot: &Knot) -> Vec<Orphan> {
    let live: BTreeSet<StrandFingerprint> = knot.strands().iter().map(|s| s.fingerprint).collect();
    let live_keys: BTreeSet<String> = live.iter().map(ToString::to_string).collect();
    let mut out: Vec<Orphan> =
        doc.design.strand_overrides.keys().filter(|fp| !live.contains(fp)).map(|fp| Orphan::Design(*fp)).collect();
    let style_keys: Vec<&String> = match &doc.style.colouring {
        Colouring::PerStrand { overrides } => overrides.keys().collect(),
        Colouring::Custom { map, .. } => map.keys().collect(),
        _ => Vec::new(),
    };
    out.extend(style_keys.into_iter().filter(|k| !live_keys.contains(*k)).map(|k| Orphan::Style(k.clone())));
    out
}

/// The command dropping every orphan (one undo entry); `None` when there is none.
pub fn drop_orphans(doc: &Document, knot: &Knot) -> Option<Op> {
    let o = orphans(doc, knot);
    if o.is_empty() {
        return None;
    }
    let mut ops = Vec::new();
    let edits: Vec<StrandColourEdit> = o
        .iter()
        .filter_map(|x| match x {
            Orphan::Design(fp) => doc
                .design
                .strand_overrides
                .get(fp)
                .and_then(|v| v.colour)
                .map(|c| StrandColourEdit { fingerprint: *fp, before: Some(c), after: None }),
            Orphan::Style(_) => None,
        })
        .collect();
    if !edits.is_empty() {
        ops.push(Op::StrandColours(edits));
    }
    // Overrides without a colour (other keys only) go with the whole map.
    let colourless = o.iter().any(
        |x| matches!(x, Orphan::Design(fp) if doc.design.strand_overrides.get(fp).is_some_and(|v| v.colour.is_none())),
    );
    if colourless {
        let mut after = doc.design.clone();
        let live: BTreeSet<StrandFingerprint> = knot.strands().iter().map(|s| s.fingerprint).collect();
        after.strand_overrides.retain(|fp, v| live.contains(fp) || v.colour.is_some());
        let mut before = doc.design.clone();
        // The colour edits above run first.
        for x in &o {
            if let Orphan::Design(fp) = x
                && before.strand_overrides.get(fp).is_some_and(|v| v.colour.is_some())
            {
                before.strand_overrides.remove(fp);
                after.strand_overrides.remove(fp);
            }
        }
        ops.push(Op::ReplaceDesign { before: Box::new(before), after: Box::new(after) });
    }
    let keys: BTreeSet<&String> = o
        .iter()
        .filter_map(|x| match x {
            Orphan::Style(k) => Some(k),
            Orphan::Design(_) => None,
        })
        .collect();
    if !keys.is_empty() {
        let mut after = doc.style.clone();
        match &mut after.colouring {
            Colouring::PerStrand { overrides } => overrides.retain(|k, _| !keys.contains(k)),
            Colouring::Custom { map, .. } => map.retain(|k, _| !keys.contains(k)),
            _ => {}
        }
        ops.push(Op::SetStyle { before: Box::new(doc.style.clone()), after: Box::new(after) });
    }
    Some(Op::Batch(ops))
}

/// The re-keying that keeps Strand overrides attached across an edit: for
/// each override of `design` matching no Strand of `new` but a Strand of
/// `prev`, the fingerprint of the Strand that `strand_identity_match` pairs
/// it with in `new` (skipped when that one already has an override).
pub fn rekey(design: &Design, prev: &Knot, new: &Knot) -> Vec<(StrandFingerprint, StrandFingerprint)> {
    let live: BTreeSet<StrandFingerprint> = new.strands().iter().map(|s| s.fingerprint).collect();
    let lost: Vec<StrandFingerprint> =
        design.strand_overrides.keys().filter(|fp| !live.contains(fp)).copied().collect();
    if lost.is_empty() {
        return Vec::new();
    }
    let m: BTreeMap<StrandId, StrandId> = strand_identity_match(prev, new);
    let mut taken: BTreeSet<StrandFingerprint> =
        design.strand_overrides.keys().filter(|fp| live.contains(fp)).copied().collect();
    let mut out = Vec::new();
    for fp in lost {
        let Some(old) = prev.strands().iter().find(|s| s.fingerprint == fp) else { continue };
        let Some(to) = m.get(&old.id).and_then(|j| new.strands().get(j.0 as usize)) else { continue };
        if taken.insert(to.fingerprint) {
            out.push((fp, to.fingerprint));
        }
    }
    out
}

/// Applies [`rekey`]'s pairs to a Design (not an undo entry: the override
/// follows its Strand; undoing the edit re-keys it back the same way).
pub fn apply_rekey(design: &mut Design, pairs: &[(StrandFingerprint, StrandFingerprint)]) {
    for (from, to) in pairs {
        if let Some(o) = design.strand_overrides.remove(from) {
            design.strand_overrides.insert(*to, o);
        }
    }
}

/// The Cusp override of a Free-graph vertex (`"v3"`), if stored.
pub fn vertex_cusp(doc: &Document, vertex: &str) -> Option<String> {
    vertex_overrides(doc)
        .iter()
        .find_map(|v| (v.get("at")?.as_str()? == vertex).then(|| v.get("cusp")?.as_str().map(str::to_owned)).flatten())
}

/// The command setting (or with `None` clearing) a vertex's Cusp override.
/// Other keys of the vertex's entry are kept.
pub fn vertex_cusp_op(doc: &Document, vertex: &str, cusp: Option<&str>) -> Op {
    let before = vertex_overrides(doc);
    let mut after: Vec<Value> = Vec::with_capacity(before.len() + 1);
    let mut found = false;
    for v in &before {
        if v.get("at").and_then(Value::as_str) == Some(vertex) {
            found = true;
            let mut e = v.clone();
            if let Some(o) = e.as_object_mut() {
                match cusp {
                    Some(c) => {
                        o.insert("cusp".into(), Value::String(c.to_owned()));
                    }
                    None => {
                        o.remove("cusp");
                    }
                }
                if o.len() <= 1 {
                    continue; // only "at" left
                }
            }
            after.push(e);
        } else {
            after.push(v.clone());
        }
    }
    if !found && let Some(c) = cusp {
        after.push(json!({ "at": vertex, "cusp": c }));
    }
    Op::SetVertexOverrides { before, after }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Break, FreeSource, GridSource, Pivot};

    fn doc(d: Design) -> Document {
        Document::new(d, Style::default())
    }

    #[test]
    fn colour_ops_and_drawing_style() {
        let mut d = doc(Design::grid(GridSource::new(2, 2)));
        let knot = d.design.weave().unwrap();
        let fp = knot.strands()[0].fingerprint;
        let op = colour_op(&d.design, fp, Some(Rgba(10, 20, 30, 255)));
        assert!(!op.touches_design() && op.touches_style());
        op.apply(&mut d).unwrap();
        assert_eq!(strand_colour(&d, fp), Some(Rgba(10, 20, 30, 255)));
        let s = with_strand_overrides(&d.style, &d.design);
        let Colouring::PerStrand { overrides } = &s.colouring else { panic!() };
        assert_eq!(overrides.get(&fp.to_string()), Some(&Rgba(10, 20, 30, 255)));
        // Undo.
        op.invert().apply(&mut d).unwrap();
        assert!(d.design.strand_overrides.is_empty());
        // The Document keeps it through save and load.
        op.apply(&mut d).unwrap();
        let bytes = knotwork_format::write(&d, knotwork_format::Layout::Pretty).unwrap();
        assert!(String::from_utf8_lossy(&bytes).contains(&fp.to_string()));
        let back = knotwork_format::parse(&bytes).unwrap().document;
        assert_eq!(back.design.strand_overrides, d.design.strand_overrides);
    }

    #[test]
    fn orphans_are_found_and_dropped_in_one_command() {
        let mut d = doc(Design::grid(GridSource::new(2, 2)));
        let knot = d.design.weave().unwrap();
        let live = knot.strands()[0].fingerprint;
        let ghost: StrandFingerprint = "9:00000000deadbeef".parse().unwrap();
        colour_op(&d.design, live, Some(Rgba(1, 2, 3, 255))).apply(&mut d).unwrap();
        colour_op(&d.design, ghost, Some(Rgba(4, 5, 6, 255))).apply(&mut d).unwrap();
        if let Colouring::PerStrand { overrides } = &mut d.style.colouring {
            overrides.insert("3:0000000000000001".into(), Rgba::BLACK);
        }
        let o = orphans(&d, &knot);
        assert_eq!(o, vec![Orphan::Design(ghost), Orphan::Style("3:0000000000000001".into())]);
        let before = d.clone();
        let op = drop_orphans(&d, &knot).unwrap();
        op.apply(&mut d).unwrap();
        assert!(orphans(&d, &knot).is_empty());
        assert!(d.design.strand_overrides.contains_key(&live), "live overrides stay");
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, before);
    }

    #[test]
    fn overrides_follow_their_strand_across_an_edit() {
        // A 3×3 Plait has 3 Strands; a Break changes some of them.
        let mut d = doc(Design::grid(GridSource::new(4, 3)));
        let k0 = d.design.weave().unwrap();
        let fp0 = k0.strands()[0].fingerprint;
        colour_op(&d.design, fp0, Some(Rgba(200, 0, 0, 255))).apply(&mut d).unwrap();
        d.design.set_break(Pivot::new(2, 1), Break::Horizontal).unwrap();
        let k1 = d.design.weave().unwrap();
        let pairs = rekey(&d.design, &k0, &k1);
        if k1.strands().iter().any(|s| s.fingerprint == fp0) {
            assert!(pairs.is_empty());
        } else {
            assert_eq!(pairs.len(), 1, "the edited Strand's override is re-keyed");
            apply_rekey(&mut d.design, &pairs);
            assert!(orphans(&d, &k1).is_empty());
            // And back on undo.
            d.design.set_break(Pivot::new(2, 1), Break::None).unwrap();
            let k2 = d.design.weave().unwrap();
            let back = rekey(&d.design, &k1, &k2);
            apply_rekey(&mut d.design, &back);
            assert!(d.design.strand_overrides.contains_key(&fp0));
        }
    }

    #[test]
    fn vertex_cusps_are_stored_verbatim() {
        let mut g = FreeSource::new();
        g.add_vertex([0.0, 0.0]);
        let mut d = doc(Design::free(g));
        let op = vertex_cusp_op(&d, "v0", Some("round"));
        op.apply(&mut d).unwrap();
        assert_eq!(vertex_cusp(&d, "v0").as_deref(), Some("round"));
        let bytes = knotwork_format::write(&d, knotwork_format::Layout::Pretty).unwrap();
        let back = knotwork_format::parse(&bytes).unwrap().document;
        assert_eq!(vertex_cusp(&back, "v0").as_deref(), Some("round"));
        let clear = vertex_cusp_op(&d, "v0", None);
        clear.apply(&mut d).unwrap();
        assert_eq!(vertex_cusp(&d, "v0"), None);
        assert!(vertex_overrides(&d).is_empty());
        clear.invert().apply(&mut d).unwrap();
        assert_eq!(vertex_cusp(&d, "v0").as_deref(), Some("round"));
    }
}
