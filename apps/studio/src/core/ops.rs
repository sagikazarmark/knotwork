//! Commands on the Document: every mutation is an [`Op`] carrying its
//! inverse data, so `invert(op)` is mechanical and undo never re-derives anything.

use std::collections::{BTreeMap, BTreeSet};

use knotwork_core::{
    Anchor, Border, Break, Capsule, CapsulePlacement, Cell, Design, EdgeRef, Error, FreeEdge, FreeEdgeId, FreeSource,
    FreeVertex, FreeVertexId, GridSource, Half, Pivot, Source, StrandFingerprint, StrandOverride, Termination,
    WeaveMode,
};
use knotwork_format::Document;
use knotwork_geom::Style;
use serde_json::Value;

use super::borders::{UnitPart, part_grid_mut};

/// Where per-vertex overrides live in a Document: knotwork-format keeps
/// `design.overrides.vertices` verbatim under this preserved path.
pub const VERTEX_OVERRIDES: &str = "/design/overrides/vertices";

/// One Strand's colour override (`Design::strand_overrides`, keyed by
/// fingerprint) before and after (`None`: no override).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrandColourEdit {
    /// The Strand's fingerprint.
    pub fingerprint: StrandFingerprint,
    /// Before.
    pub before: Option<[u8; 4]>,
    /// After.
    pub after: Option<[u8; 4]>,
}

/// The Breaks of a Source with Pivots (Grid, Polar, lattices).
pub fn source_breaks(design: &Design) -> Result<&BTreeMap<Pivot, Break>, Error> {
    design.source.breaks().ok_or(Error::Unsupported("Breaks on a Source without Pivots"))
}

/// The Masks of a Source with cells (Grid, Polar, lattices).
pub fn source_masks(design: &Design) -> Option<&BTreeSet<Cell>> {
    source_masks_of(&design.source)
}

/// [`source_masks`] of a Source.
pub fn source_masks_of(source: &Source) -> Option<&BTreeSet<Cell>> {
    match source {
        Source::Grid(g) => Some(&g.masks),
        Source::Polar(p) => Some(&p.masks),
        Source::Lattice(l) => Some(&l.masks),
        _ => None,
    }
}

/// The per-vertex overrides stored in a Document.
pub fn vertex_overrides(doc: &Document) -> Vec<Value> {
    match doc.ext.unknown.get(VERTEX_OVERRIDES) {
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    }
}

/// One Pivot's Break before and after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakEdit {
    /// The Pivot.
    pub pivot: Pivot,
    /// Break before.
    pub before: Break,
    /// Break after.
    pub after: Break,
}

/// One cell's Mask before and after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaskEdit {
    /// The cell.
    pub cell: Cell,
    /// Masked before.
    pub before: bool,
    /// Masked after.
    pub after: bool,
}

/// One Free-graph vertex before and after (`None`: absent) for
/// `AddVertex` / `MoveVertex` / delete / pin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexEdit {
    /// The vertex.
    pub id: FreeVertexId,
    /// Before (`None`: did not exist).
    pub before: Option<FreeVertex>,
    /// After (`None`: removed).
    pub after: Option<FreeVertex>,
}

/// One Free-graph edge before and after (`None`: absent) for `AddEdge` /
/// `SetEdgeState` / delete.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeEdit {
    /// The edge.
    pub id: FreeEdgeId,
    /// Before (`None`: did not exist).
    pub before: Option<FreeEdge>,
    /// After (`None`: removed).
    pub after: Option<FreeEdge>,
}

/// One per-crossing Flip override (`Design::flips`) before and after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlipEdit {
    /// The edge whose Crossing is flipped.
    pub edge: EdgeRef,
    /// Flipped before.
    pub before: bool,
    /// Flipped after.
    pub after: bool,
}

/// A command on the Document. Fields named `before`/`after` are the inverse data.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Breaks at Pivots (tap, drag run, marquee batch, symmetric orbit, Join).
    SetBreaks(Vec<BreakEdit>),
    /// Masks, plus the Breaks that masking removes (applied masks first, then
    /// breaks, so the inverse restores Breaks only after their cells are live).
    SetMasks {
        /// Cells.
        cells: Vec<MaskEdit>,
        /// Breaks removed (or restored) as a consequence.
        breaks: Vec<BreakEdit>,
    },
    /// `resize_grid`; the whole Grid Source is kept on both sides so dropped
    /// Breaks and Masks come back exactly on undo.
    Resize {
        /// The Anchor used.
        anchor: Anchor,
        /// Grid before.
        before: Box<GridSource>,
        /// Grid after.
        after: Box<GridSource>,
    },
    /// Border Open/Closed.
    SetBorder {
        /// Before.
        before: Border,
        /// After.
        after: Border,
    },
    /// `Design::global_flip`.
    SetGlobalFlip {
        /// Before.
        before: bool,
        /// After.
        after: bool,
    },
    /// A Style change (Style panel).
    SetStyle {
        /// Before.
        before: Box<Style>,
        /// After.
        after: Box<Style>,
    },
    /// Replace the Design wholesale (Random, Template into the same Document, later).
    ReplaceDesign {
        /// Before.
        before: Box<Design>,
        /// After.
        after: Box<Design>,
    },
    /// Several commands as one gesture (a wizard's resize plus cell change):
    /// applied in order, inverted in reverse order.
    Batch(Vec<Op>),
    /// Free-graph vertices added, moved, pinned or removed. A vertex
    /// is removed only once its edges are gone (a delete is a [`Op::Batch`]).
    FreeVertices(Vec<VertexEdit>),
    /// Free-graph edges added, re-stated or removed.
    FreeEdges(Vec<EdgeEdit>),
    /// Per-crossing Flips (sandbox).
    SetFlips(Vec<FlipEdit>),
    /// The Design's Terminations, whole (sandbox Cut, "Move Termination by
    /// one Pass").
    SetTerminations {
        /// Before.
        before: Vec<Termination>,
        /// After.
        after: Vec<Termination>,
    },
    /// The weave rule ("Make weave Plain").
    SetWeave {
        /// Before.
        before: WeaveMode,
        /// After.
        after: WeaveMode,
    },
    /// Per-Strand colour overrides. Colours only: the Knot is
    /// not re-woven, the Scene is re-coloured.
    StrandColours(Vec<StrandColourEdit>),
    /// Per-vertex overrides of a Free graph (`design.overrides.vertices`,
    /// e.g. `{ "at": "v3", "cusp": "round" }`), whole. Stored verbatim in the
    /// Document; knotwork-geom does not draw them yet.
    SetVertexOverrides {
        /// Before.
        before: Vec<Value>,
        /// After.
        after: Vec<Value>,
    },
    /// The whole Source replaced: a Border's path, Unit size, Corner style,
    /// fit, repeats or ends; a Polar or lattice resize.
    SetSource {
        /// Before.
        before: Box<Source>,
        /// After.
        after: Box<Source>,
    },
    /// Breaks of a Border's Unit or Corner unit at **local** Pivots (the
    /// library Capsule's Grid when the Unit is a Capsule): every repeat
    /// changes with it.
    UnitBreaks {
        /// Which Grid.
        part: UnitPart,
        /// The edits.
        edits: Vec<BreakEdit>,
    },
    /// Masks of a Border's Unit or Corner unit.
    UnitMasks {
        /// Which Grid.
        part: UnitPart,
        /// The edits.
        cells: Vec<MaskEdit>,
    },
    /// The Design's inline Capsule library, whole (Make Capsule, rename, delete).
    SetCapsuleLibrary {
        /// Before.
        before: Vec<Capsule>,
        /// After.
        after: Vec<Capsule>,
    },
    /// The Capsule placements, whole (place, move, turn, mirror, port joins, delete).
    SetPlacements {
        /// Before.
        before: Vec<CapsulePlacement>,
        /// After.
        after: Vec<CapsulePlacement>,
    },
}

fn grid(design: &Design) -> Result<&GridSource, Error> {
    design.as_grid().ok_or(Error::Unsupported("grid operation on a non-grid source"))
}

fn grid_mut(design: &mut Design) -> Result<&mut GridSource, Error> {
    design.as_grid_mut().ok_or(Error::Unsupported("grid operation on a non-grid source"))
}

fn free_mut(design: &mut Design) -> Result<&mut FreeSource, Error> {
    match &mut design.source {
        Source::Free(g) => Ok(g),
        _ => Err(Error::Unsupported("free-graph operation on another source")),
    }
}

/// Applies vertex edits to a copy of `g`; a vertex with edges cannot go.
fn apply_vertices(g: &FreeSource, edits: &[VertexEdit]) -> Result<FreeSource, Error> {
    let mut next = g.clone();
    for e in edits {
        match e.after {
            Some(v) => {
                if !(v.pos[0].is_finite() && v.pos[1].is_finite()) {
                    return Err(Error::Unsupported("non-finite vertex position"));
                }
                next.vertices.insert(e.id, v);
            }
            None => {
                next.vertices.remove(&e.id);
            }
        }
    }
    if next.edges.values().any(|x| !next.vertices.contains_key(&x.a) || !next.vertices.contains_key(&x.b)) {
        return Err(Error::Unsupported("a vertex with edges cannot be removed"));
    }
    Ok(next)
}

/// Applies edge edits to a copy of `g`; both ends must exist.
fn apply_edges(g: &FreeSource, edits: &[EdgeEdit]) -> Result<FreeSource, Error> {
    let mut next = g.clone();
    for e in edits {
        match e.after {
            Some(x) => {
                for v in [x.a, x.b] {
                    if !next.vertices.contains_key(&v) {
                        return Err(Error::MissingVertex(v.0));
                    }
                }
                next.edges.insert(e.id, x);
            }
            None => {
                next.edges.remove(&e.id);
            }
        }
    }
    Ok(next)
}

/// Collapses repeated Pivots (first `before`, last `after`) and drops no-ops.
fn normalise_breaks(edits: Vec<BreakEdit>) -> Vec<BreakEdit> {
    let mut out: Vec<BreakEdit> = Vec::with_capacity(edits.len());
    for e in edits {
        if let Some(prev) = out.iter_mut().find(|p| p.pivot == e.pivot) {
            prev.after = e.after;
        } else {
            out.push(e);
        }
    }
    out.retain(|e| e.before != e.after);
    out
}

impl Op {
    /// `SetBreaks` writing `after` at each Pivot, with `before` read from `design`.
    /// Pivots that cannot carry a Break are skipped; repeated Pivots keep the last value.
    /// Every Source with Pivots (Grid, Polar, lattices).
    pub fn set_breaks(design: &Design, writes: impl IntoIterator<Item = (Pivot, Break)>) -> Result<Op, Error> {
        let src = &design.source;
        source_breaks(design)?;
        let edits = writes
            .into_iter()
            .filter(|(p, b)| *b == Break::None || src.check_pivot(*p).is_ok())
            .map(|(pivot, after)| BreakEdit { pivot, before: src.break_at(pivot), after })
            .collect();
        Ok(Op::SetBreaks(normalise_breaks(edits)))
    }

    /// `SetMasks` setting every cell to `on` (any Source with cells; Breaks
    /// beside masked cells stay stored, inactive).
    pub fn set_masks(design: &Design, cells: impl IntoIterator<Item = Cell>, on: bool) -> Result<Op, Error> {
        let masks = source_masks(design).ok_or(Error::Unsupported("Masks on a Source without cells"))?;
        let mut edits: Vec<MaskEdit> = Vec::new();
        for cell in cells {
            design.source.check_cell(cell)?;
            let before = masks.contains(&cell);
            if before != on && !edits.iter().any(|e| e.cell == cell) {
                edits.push(MaskEdit { cell, before, after: on });
            }
        }
        // Breaks on the sides of masked cells are kept, inactive, and apply again when
        // the cell is unmasked (knotwork-core `set_mask`).
        Ok(Op::SetMasks { cells: edits, breaks: Vec::new() })
    }

    /// The `SetMasks` that `flood_mask(from, on, bounded_by_breaks)` performs.
    pub fn flood(design: &Design, from: Cell, on: bool, bounded_by_breaks: bool) -> Result<Op, Error> {
        let mut probe = design.clone();
        let changed = probe.flood_mask(from, on, bounded_by_breaks)?;
        Op::set_masks(design, changed, on)
    }

    /// `Resize` via `resize_grid`.
    pub fn resize(design: &Design, cols: u32, rows: Half, anchor: Anchor) -> Result<Op, Error> {
        let before = grid(design)?.clone();
        let mut probe = design.clone();
        probe.resize_grid(cols, rows, anchor)?;
        let after = grid(&probe)?.clone();
        Ok(Op::Resize { anchor, before: Box::new(before), after: Box::new(after) })
    }

    /// `SetBorder`.
    pub fn border(design: &Design, after: Border) -> Result<Op, Error> {
        Ok(Op::SetBorder { before: grid(design)?.border, after })
    }

    /// `SetGlobalFlip`.
    pub fn global_flip(design: &Design, after: bool) -> Op {
        Op::SetGlobalFlip { before: design.global_flip, after }
    }

    /// True when applying changes nothing.
    pub fn is_noop(&self) -> bool {
        match self {
            Op::SetBreaks(e) => e.is_empty(),
            Op::SetMasks { cells, breaks } => cells.is_empty() && breaks.is_empty(),
            Op::Resize { before, after, .. } => before == after,
            Op::SetBorder { before, after } => before == after,
            Op::SetGlobalFlip { before, after } => before == after,
            Op::SetStyle { before, after } => before == after,
            Op::ReplaceDesign { before, after } => before == after,
            Op::Batch(ops) => ops.iter().all(Op::is_noop),
            Op::FreeVertices(e) => e.iter().all(|e| e.before == e.after),
            Op::FreeEdges(e) => e.iter().all(|e| e.before == e.after),
            Op::SetFlips(e) => e.iter().all(|e| e.before == e.after),
            Op::SetTerminations { before, after } => before == after,
            Op::SetWeave { before, after } => before == after,
            Op::StrandColours(e) => e.iter().all(|e| e.before == e.after),
            Op::SetVertexOverrides { before, after } => before == after,
            Op::SetSource { before, after } => before == after,
            Op::UnitBreaks { edits, .. } => edits.iter().all(|e| e.before == e.after),
            Op::UnitMasks { cells, .. } => cells.iter().all(|e| e.before == e.after),
            Op::SetCapsuleLibrary { before, after } => before == after,
            Op::SetPlacements { before, after } => before == after,
        }
    }

    /// True when the Design changes (Knot must be re-woven).
    pub fn touches_design(&self) -> bool {
        match self {
            Op::SetStyle { .. } | Op::StrandColours(_) | Op::SetVertexOverrides { .. } => false,
            Op::Batch(ops) => ops.iter().any(Op::touches_design),
            _ => true,
        }
    }

    /// True when the Style changes (Scene must be re-laid-out).
    pub fn touches_style(&self) -> bool {
        match self {
            Op::SetStyle { .. } | Op::StrandColours(_) => true,
            Op::Batch(ops) => ops.iter().any(Op::touches_style),
            _ => false,
        }
    }

    /// The inverse command.
    pub fn invert(&self) -> Op {
        let swap_b = |e: &BreakEdit| BreakEdit { pivot: e.pivot, before: e.after, after: e.before };
        match self {
            Op::SetBreaks(e) => Op::SetBreaks(e.iter().rev().map(swap_b).collect()),
            Op::SetMasks { cells, breaks } => Op::SetMasks {
                cells: cells.iter().map(|e| MaskEdit { cell: e.cell, before: e.after, after: e.before }).collect(),
                breaks: breaks.iter().map(swap_b).collect(),
            },
            Op::Resize { anchor, before, after } => {
                Op::Resize { anchor: *anchor, before: after.clone(), after: before.clone() }
            }
            Op::SetBorder { before, after } => Op::SetBorder { before: *after, after: *before },
            Op::SetGlobalFlip { before, after } => Op::SetGlobalFlip { before: *after, after: *before },
            Op::SetStyle { before, after } => Op::SetStyle { before: after.clone(), after: before.clone() },
            Op::ReplaceDesign { before, after } => Op::ReplaceDesign { before: after.clone(), after: before.clone() },
            Op::Batch(ops) => Op::Batch(ops.iter().rev().map(Op::invert).collect()),
            Op::FreeVertices(e) => Op::FreeVertices(
                e.iter().rev().map(|e| VertexEdit { id: e.id, before: e.after, after: e.before }).collect(),
            ),
            Op::FreeEdges(e) => {
                Op::FreeEdges(e.iter().rev().map(|e| EdgeEdit { id: e.id, before: e.after, after: e.before }).collect())
            }
            Op::SetFlips(e) => Op::SetFlips(
                e.iter().rev().map(|e| FlipEdit { edge: e.edge, before: e.after, after: e.before }).collect(),
            ),
            Op::SetTerminations { before, after } => {
                Op::SetTerminations { before: after.clone(), after: before.clone() }
            }
            Op::SetWeave { before, after } => Op::SetWeave { before: *after, after: *before },
            Op::StrandColours(e) => Op::StrandColours(
                e.iter()
                    .rev()
                    .map(|e| StrandColourEdit { fingerprint: e.fingerprint, before: e.after, after: e.before })
                    .collect(),
            ),
            Op::SetVertexOverrides { before, after } => {
                Op::SetVertexOverrides { before: after.clone(), after: before.clone() }
            }
            Op::SetSource { before, after } => Op::SetSource { before: after.clone(), after: before.clone() },
            Op::UnitBreaks { part, edits } => {
                Op::UnitBreaks { part: *part, edits: edits.iter().rev().map(swap_b).collect() }
            }
            Op::UnitMasks { part, cells } => Op::UnitMasks {
                part: *part,
                cells: cells
                    .iter()
                    .rev()
                    .map(|e| MaskEdit { cell: e.cell, before: e.after, after: e.before })
                    .collect(),
            },
            Op::SetCapsuleLibrary { before, after } => {
                Op::SetCapsuleLibrary { before: after.clone(), after: before.clone() }
            }
            Op::SetPlacements { before, after } => Op::SetPlacements { before: after.clone(), after: before.clone() },
        }
    }

    /// Applies to a Document atomically: on error the Document is unchanged.
    pub fn apply(&self, doc: &mut Document) -> Result<(), Error> {
        match self {
            Op::SetBreaks(edits) => {
                source_breaks(&doc.design)?;
                for e in edits {
                    if e.after != Break::None {
                        doc.design.source.check_pivot(e.pivot)?;
                    }
                }
                for e in edits {
                    doc.design.set_break(e.pivot, e.after)?;
                }
                Ok(())
            }
            Op::SetMasks { cells, breaks } => {
                let mut next = doc.design.clone();
                for e in cells {
                    next.set_mask(e.cell, e.after)?;
                }
                for e in breaks {
                    next.set_break(e.pivot, e.after)?;
                }
                doc.design = next;
                Ok(())
            }
            Op::Resize { after, .. } => {
                after.validate()?;
                *grid_mut(&mut doc.design)? = (**after).clone();
                Ok(())
            }
            Op::SetBorder { after, .. } => {
                grid_mut(&mut doc.design)?.border = *after;
                Ok(())
            }
            Op::SetGlobalFlip { after, .. } => {
                doc.design.global_flip = *after;
                Ok(())
            }
            Op::SetStyle { after, .. } => {
                doc.style = (**after).clone();
                Ok(())
            }
            Op::ReplaceDesign { after, .. } => {
                doc.design = (**after).clone();
                Ok(())
            }
            Op::Batch(ops) => {
                let mut next = doc.clone();
                for op in ops {
                    op.apply(&mut next)?;
                }
                *doc = next;
                Ok(())
            }
            Op::FreeVertices(edits) => {
                let g = free_mut(&mut doc.design)?;
                *g = apply_vertices(g, edits)?;
                Ok(())
            }
            Op::FreeEdges(edits) => {
                let g = free_mut(&mut doc.design)?;
                *g = apply_edges(g, edits)?;
                Ok(())
            }
            Op::SetFlips(edits) => {
                for e in edits {
                    if e.after {
                        doc.design.flips.insert(e.edge);
                    } else {
                        doc.design.flips.remove(&e.edge);
                    }
                }
                Ok(())
            }
            Op::SetTerminations { after, .. } => {
                doc.design.terminations = after.clone();
                Ok(())
            }
            Op::SetWeave { after, .. } => {
                doc.design.weave = *after;
                Ok(())
            }
            Op::StrandColours(edits) => {
                for e in edits {
                    match e.after {
                        Some(c) => {
                            doc.design.strand_overrides.insert(e.fingerprint, StrandOverride { colour: Some(c) });
                        }
                        None => {
                            doc.design.strand_overrides.remove(&e.fingerprint);
                        }
                    }
                }
                Ok(())
            }
            Op::SetVertexOverrides { after, .. } => {
                if after.is_empty() {
                    doc.ext.unknown.remove(VERTEX_OVERRIDES);
                } else {
                    doc.ext.unknown.insert(VERTEX_OVERRIDES.into(), Value::Array(after.clone()));
                }
                Ok(())
            }
            Op::SetSource { after, .. } => {
                doc.design.source = (**after).clone();
                Ok(())
            }
            Op::UnitBreaks { part, edits } => {
                let mut next = doc.design.clone();
                let g = part_grid_mut(&mut next, *part)?;
                for e in edits {
                    if e.after == Break::None {
                        g.breaks.remove(&e.pivot);
                    } else {
                        g.check_pivot(e.pivot)?;
                        g.breaks.insert(e.pivot, e.after);
                    }
                }
                doc.design = next;
                Ok(())
            }
            Op::UnitMasks { part, cells } => {
                let mut next = doc.design.clone();
                let g = part_grid_mut(&mut next, *part)?;
                for e in cells {
                    if !g.contains(e.cell) {
                        return Err(Error::InvalidCell(e.cell));
                    }
                    if e.after {
                        g.masks.insert(e.cell);
                    } else {
                        g.masks.remove(&e.cell);
                    }
                }
                doc.design = next;
                Ok(())
            }
            Op::SetCapsuleLibrary { after, .. } => {
                doc.design.capsule_library = after.clone();
                Ok(())
            }
            Op::SetPlacements { after, .. } => {
                doc.design.capsules = after.clone();
                Ok(())
            }
        }
    }

    /// Retained size for the history byte cap: inline Op storage plus owned
    /// allocations, recursively. Vec/String capacities are exact; BTree nodes
    /// use a conservative per-entry allowance (allocator overhead is estimated).
    /// Callers count this once per retained Op, including nested Batches.
    pub fn approx_bytes(&self) -> usize {
        retained::op(self)
    }
}

/// Retained Design storage without cloning it, for bounded thumbnail caches.
pub fn design_approx_bytes(design: &Design) -> usize {
    size_of::<Design>() + retained::design(design)
}

mod retained {
    use super::*;

    fn vec<T>(v: &Vec<T>) -> usize {
        v.capacity() * size_of::<T>()
    }
    fn map<K, V>(m: &BTreeMap<K, V>) -> usize {
        tree(m.len(), size_of::<(K, V)>())
    }
    fn set<T>(s: &BTreeSet<T>) -> usize {
        tree(s.len(), size_of::<T>())
    }
    fn tree(len: usize, item: usize) -> usize {
        // Rust BTree nodes hold up to 11 entries, with at least 5 in
        // non-root nodes. Even one entry retains a full root allocation.
        if len == 0 { 0 } else { (1 + len / 5) * (11 * item + 16 * size_of::<usize>()) }
    }
    fn grid(g: &GridSource) -> usize {
        map(&g.breaks) + set(&g.masks)
    }
    fn term(t: &knotwork_core::TerminationKind) -> usize {
        match t {
            knotwork_core::TerminationKind::Zoomorph { glyph } => glyph.capacity(),
            _ => 0,
        }
    }
    fn terms(ts: &Vec<Termination>) -> usize {
        vec(ts) + ts.iter().map(|t| term(&t.kind)).sum::<usize>()
    }
    fn unit(u: &knotwork_core::UnitRef) -> usize {
        match u {
            knotwork_core::UnitRef::Grid(g) => grid(g),
            knotwork_core::UnitRef::Capsule(id) => id.capacity(),
        }
    }
    fn lattice(k: &knotwork_core::LatticeKind) -> usize {
        match k {
            knotwork_core::LatticeKind::Wrapped { base, .. } => size_of::<knotwork_core::LatticeKind>() + lattice(base),
            _ => 0,
        }
    }
    fn source(s: &Source) -> usize {
        match s {
            Source::Grid(g) => grid(g),
            Source::Free(g) => map(&g.vertices) + map(&g.edges),
            Source::Polar(p) => map(&p.breaks) + set(&p.masks),
            Source::Lattice(l) => map(&l.breaks) + set(&l.masks) + lattice(&l.lattice),
            Source::Border(b) => {
                let path = match &b.path {
                    knotwork_core::BorderPath::Polyline(p) | knotwork_core::BorderPath::Closed(p) => vec(p),
                    _ => 0,
                };
                path + unit(&b.unit)
                    + match &b.corner {
                        knotwork_core::CornerStyle::Unit(u) => unit(u),
                        _ => 0,
                    }
                    + b.terminations.0.as_ref().map_or(0, term)
                    + b.terminations.1.as_ref().map_or(0, term)
            }
            _ => 0,
        }
    }
    fn placements(ps: &Vec<CapsulePlacement>) -> usize {
        vec(ps)
            + ps.iter()
                .map(|p| {
                    p.capsule.capacity() + map(&p.port_map) + p.port_map.keys().map(String::capacity).sum::<usize>()
                })
                .sum::<usize>()
    }
    fn capsules(cs: &Vec<Capsule>) -> usize {
        vec(cs)
            + cs.iter()
                .map(|c| {
                    c.id.capacity()
                        + size_of::<Design>()
                        + design(&c.design)
                        + vec(&c.ports)
                        + c.ports.iter().map(|p| p.name.capacity()).sum::<usize>()
                })
                .sum::<usize>()
    }
    pub(super) fn design(d: &Design) -> usize {
        source(&d.source)
            + set(&d.flips)
            + terms(&d.terminations)
            + placements(&d.capsules)
            + capsules(&d.capsule_library)
            + map(&d.strand_overrides)
    }
    fn style(s: &Style) -> usize {
        use knotwork_geom::{Colouring, Deformation, Palette, StrokeStyle};
        let colours = match &s.colouring {
            Colouring::PerStrand { overrides: m } | Colouring::Custom { map: m, .. } => {
                map(m) + m.keys().map(String::capacity).sum::<usize>()
            }
            _ => 0,
        };
        colours
            + match &s.stroke {
                StrokeStyle::Stacked { outlines } => vec(outlines),
                _ => 0,
            }
            + match &s.palette {
                Palette::Custom(p) => vec(p),
                _ => 0,
            }
            + map(&s.variable_width.strands)
            + s.variable_width.strands.iter().map(|(k, p)| k.capacity() + vec(&p.stops)).sum::<usize>()
            + match &s.deformation {
                Some(Deformation::Flow(f)) => vec(&f.displacement_mm),
                _ => 0,
            }
    }
    fn json(v: &Value) -> usize {
        match v {
            Value::String(s) => s.capacity(),
            Value::Array(a) => vec(a) + a.iter().map(json).sum::<usize>(),
            Value::Object(m) => {
                tree(m.len(), size_of::<(String, Value)>())
                    + m.iter().map(|(k, v)| k.capacity() + json(v)).sum::<usize>()
            }
            _ => 0,
        }
    }
    pub(super) fn op(value: &Op) -> usize {
        size_of::<Op>()
            + match value {
                Op::SetBreaks(e) => vec(e),
                Op::SetMasks { cells, breaks } => vec(cells) + vec(breaks),
                Op::Resize { before, after, .. } => 2 * size_of::<GridSource>() + grid(before) + grid(after),
                Op::SetStyle { before, after } => 2 * size_of::<Style>() + style(before) + style(after),
                Op::ReplaceDesign { before, after } => 2 * size_of::<Design>() + design(before) + design(after),
                Op::Batch(ops) => vec(ops) + ops.iter().map(|o| o.approx_bytes() - size_of::<Op>()).sum::<usize>(),
                Op::FreeVertices(e) => vec(e),
                Op::FreeEdges(e) => vec(e),
                Op::SetFlips(e) => vec(e),
                Op::SetTerminations { before, after } => terms(before) + terms(after),
                Op::StrandColours(e) => vec(e),
                Op::SetVertexOverrides { before, after } => {
                    vec(before) + vec(after) + before.iter().chain(after).map(json).sum::<usize>()
                }
                Op::SetSource { before, after } => 2 * size_of::<Source>() + source(before) + source(after),
                Op::UnitBreaks { edits, .. } => vec(edits),
                Op::UnitMasks { cells, .. } => vec(cells),
                Op::SetCapsuleLibrary { before, after } => capsules(before) + capsules(after),
                Op::SetPlacements { before, after } => placements(before) + placements(after),
                Op::SetBorder { .. } | Op::SetGlobalFlip { .. } | Op::SetWeave { .. } => 0,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{GridSource, Side, SideSet};

    fn doc(cols: u32, rows: u32) -> Document {
        Document::new(Design::grid(GridSource::new(cols, rows)), Style::default())
    }

    #[test]
    fn set_breaks_round_trip() {
        let mut d = doc(4, 4);
        let orig = d.clone();
        let op =
            Op::set_breaks(&d.design, [(Pivot::new(2, 1), Break::Horizontal), (Pivot::new(3, 2), Break::Vertical)])
                .unwrap();
        op.apply(&mut d).unwrap();
        assert_eq!(d.design.as_grid().unwrap().break_at(Pivot::new(2, 1)), Break::Horizontal);
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, orig);
    }

    #[test]
    fn invalid_pivots_are_skipped_and_noops_dropped() {
        let d = doc(3, 3);
        // (0,1) is on the perimeter; (2,2) has no Pivot parity.
        let op =
            Op::set_breaks(&d.design, [(Pivot::new(0, 1), Break::Horizontal), (Pivot::new(2, 2), Break::Vertical)])
                .unwrap();
        assert!(op.is_noop());
        let op = Op::set_breaks(&d.design, [(Pivot::new(2, 1), Break::None)]).unwrap();
        assert!(op.is_noop());
    }

    #[test]
    fn mask_keeps_breaks_inactive_and_undo_restores() {
        let mut d = doc(4, 4);
        Op::set_breaks(&d.design, [(Pivot::new(2, 1), Break::Vertical)]).unwrap().apply(&mut d).unwrap();
        let before = d.clone();
        let op = Op::set_masks(&d.design, [Cell::new(0, 0)], true).unwrap();
        op.apply(&mut d).unwrap();
        // The Break stays stored (inactive) next to the masked cell.
        assert_eq!(d.design.as_grid().unwrap().break_at(Pivot::new(2, 1)), Break::Vertical);
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, before);
    }

    #[test]
    fn resize_keeps_breaks_and_undo_restores_dropped() {
        let mut d = doc(6, 6);
        let writes = [(Pivot::new(2, 1), Break::Horizontal), (Pivot::new(10, 9), Break::Vertical)];
        Op::set_breaks(&d.design, writes).unwrap().apply(&mut d).unwrap();
        let before = d.clone();
        let op = Op::resize(&d.design, 4, Half::int(4), Anchor::TopLeft).unwrap();
        op.apply(&mut d).unwrap();
        let g = d.design.as_grid().unwrap();
        assert_eq!((g.cols, g.rows), (4, Half::int(4)));
        assert_eq!(g.break_at(Pivot::new(2, 1)), Break::Horizontal, "a Break that still fits is kept");
        assert_eq!(g.breaks.len(), 1);
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, before);
    }

    #[test]
    fn border_and_flip() {
        let mut d = doc(3, 3);
        let op = Op::border(&d.design, Border::Open { sides: SideSet::of(&[Side::N]) }).unwrap();
        op.apply(&mut d).unwrap();
        assert_eq!(d.design.as_grid().unwrap().border.open_sides(), SideSet::of(&[Side::N]));
        let f = Op::global_flip(&d.design, true);
        f.apply(&mut d).unwrap();
        assert!(d.design.global_flip);
        f.invert().apply(&mut d).unwrap();
        op.invert().apply(&mut d).unwrap();
        assert_eq!(d, doc(3, 3));
    }
}
