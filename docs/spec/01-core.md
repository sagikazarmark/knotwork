# 01 — `knotwork-core`: Source → Scaffold → Knot

Status: v1.0. Binding context: `CONTEXT.md` (terms), `00-architecture.md` (pipeline, crate rules, seam S1, conventions), `docs/archive/requirements/brief.md` FR-01…FR-16, FR-50, FR-102, TR-02, TR-24, TR-30. Algorithms cite `docs/archive/research/` by file and section. Items marked **(derived)** are this spec's own derivations from cited sources.

## 1. Problem statement

A maker lays out a knot and discovers halfway through carving that the strand count is wrong, or that the weave stopped alternating at a corner; an artist wants to break the rules deliberately and be told, not stopped; a developer wants a crate that turns a grid or a hand-drawn graph into strands with over/under that is provably right, the same bytes on every machine, with no I/O and no surprises. Today's tools each hard-code one lattice and one set of corner cases, so circles, free shapes, borders and meshes need new engines, and none of them predicts what a single edit will do before it is made.

## 2. Solution

`knotwork-core` holds one model — the **Scaffold**, a planar graph with a rotation system and an Edge state per edge — and treats every layout as a **Source** that constructs it (ADR 0001). From the Scaffold it derives the **Knot**: Strands traced by a single medial traversal that handles Cross, Flip, Wall-along and Wall-across uniformly; over/under decided locally from the face 2-colouring so alternation holds by construction; Regions; counts; and a reported **Validity** that is never enforced (ADR 0002). On top of the model it provides the operations the editor and generators need: ±1 prediction of a Break toggle without re-tracing, single-strand join and repair, symmetry orbits with the turned-over-weave rule and one Global flip, seeded random generation with the published rejection filters, border fit candidates, capsule ports and terminations, stable Strand identity across edits, and structured Explain facts for the education panel. The crate is `#![no_std] + alloc`, kurbo-free, takes its RNG by injection, pins ChaCha8 (ADR 0006), and exposes incremental `step()` forms for anything that may exceed a frame.

## 3. User stories

1. As a wood carver, I want to set a Grid of `cols × rows` cells and place Horizontal or Vertical Breaks at Pivots, so that I can lay out Bain-style knotwork exactly as I would on paper.
2. As a carver, I want the Strand count to update after every Break, so that I never finish a layout with the wrong number of strands.
3. As a carver, I want to switch cells off (Mask) to make L-shapes, frames and holes, so that the knot fits the board.
4. As a carver, I want odd cell counts and an open or closed border, so that a border can be 13 units long and run off the panel where it meets another piece.
5. As a stencil maker, I want to know the number of Regions and Crossings, so that I can judge density before I cut.
6. As a leatherworker, I want a "1 strand" confirmation and a one-action join, so that I can sell an endless belt border honestly.
7. As a jeweller, I want a cylinder-identified Source whose repeat count around the ring I control, so that the seam of a ring band weaves correctly.
8. As a jeweller, I want the Strand count reported per repeat count, so that I can pick a size run that keeps one strand.
9. As a tattoo artist, I want to draw a Free graph (vertices, edges, states) and get a correct knot from it, so that knots can follow a body contour instead of a grid.
10. As a tattoo artist, I want to Flip one Crossing by hand and be told the Knot is now Non-alternating rather than be refused, so that I can break the rule on purpose.
11. As a teacher, I want pupils to predict the Strand count of a Plait and have the model confirm `gcd(cols, rows)`, so that the maths lesson has a checkable answer.
12. As a teacher, I want a pupil's deliberately broken weave to be allowed and explained, so that errors are teachable.
13. As a teacher, I want Explain facts (why this Pass is over, what this Break did, which theorem applies), so that the UI can show reasons, not just results.
14. As a stencil maker, I want live symmetry (mirror H, V, four-fold) that writes one Break to all its images, so that borders tile.
15. As a designer, I want rotational symmetry on square Grids and n-fold on Polar Sources, so that rosettes and crosses come out even.
16. As any user, I want to be told that a mirrored Break set yields the turned-over weave and be offered one Global flip, so that the result matches what I expected.
17. As a developer, I want `random(spec, &mut rng)` to produce byte-identical Designs for the same seed on x86, ARM and wasm32, so that CI and Compact codes are reproducible.
18. As a developer, I want random generation to reject tails, donuts, twists, sinks and ladders by default, so that generated knots look like knotwork.
19. As a developer, I want a `--single-strand` constraint on generation, so that every output is unicursal.
20. As a developer, I want to fill a masked shape with random Breaks, so that I can knot an arbitrary silhouette coarsely.
21. As an editor author, I want `toggle_break` to return the predicted Strand-count delta and the affected Strands without a full re-trace, so that hover previews cost under a millisecond on a 20×20 Grid.
22. As an editor author, I want Strand identities to stay stable across small edits, so that colours and selections do not jump.
23. As an editor author, I want an incremental `KnotBuilder::step()`, so that a 200×200 Grid never freezes the UI.
24. As a stencil maker, I want Border fit candidates for an exact length (integer repeats within a tolerance, or a spacer), so that a 300 mm border has whole units.
25. As a leatherworker, I want Terminations (buckle end, point, loop) that end a Strand legally, so that strap ends are part of the model.
26. As a designer, I want Capsules with ports that snap into a larger Design, so that I can reuse a corner or a motif.
27. As a textile designer, I want a Grid Source to carry integer stitch parameters, so that the chart engine can select tiles while the topology stays proven.
28. As a developer, I want all of this behind `serde` so that the format crate stores Designs without a second model.
29. As a developer, I want the crate to build `--no-default-features` for `wasm32-unknown-unknown`, so that browser builds can use the same core.
30. As a developer, I want a `Lattice` trait, so that I can add a hexagonal or custom lattice without forking.
31. As an analyst, I want knot invariants (PD code) exported from the Knot, so that SageMath can identify it (later).
32. As a researcher, I want twill and other periodic weave modes, so that non-Celtic weaves can be explored (later).
33. As a carver, I want the Compact model (size, Breaks and border, optionally Masks and Global flip — never Style) derived from any Grid Design, so that I can share a knot in a URL.

## 4. Domain model

Rust-flavoured pseudocode; signatures and invariants only. Keys are `slotmap` generational keys; maps that reach outputs are `BTreeMap`/`IndexMap` (determinism). All types derive `Clone, Debug, PartialEq`; `Serialize/Deserialize` behind `feature = "serde"`.

```rust
// ---------- Design and Sources ----------
pub struct Design {
    pub source: Source,
    pub global_flip: bool,                         // inverts every Crossing's over/under
    pub weave: WeaveMode,                          // Plain by default
    pub flips: BTreeSet<EdgeRef>,                  // explicit per-crossing Flip overrides (Free & grid)
    pub terminations: Vec<Termination>,
    pub capsules: Vec<CapsulePlacement>,
    pub strand_overrides: BTreeMap<StrandFingerprint, StrandOverride>, // opaque to core; carried for format/geom
}

pub enum Source { Grid(GridSource), Polar(PolarSource), Lattice(LatticeSource), Free(FreeSource), Border(BorderSource) }

/// Doubled integer coordinates: primary dots (even,even), secondary dots (odd,odd), Pivots at x+y odd.
pub struct Pivot { pub x: i32, pub y: i32 }      // invariant: (x + y) is odd; 0 < x < 2·cols, 0 < y < 2·rows for interior pivots
pub struct Cell  { pub col: u32, pub row: u32 }  // centre at (2·col+1, 2·row+1)
pub enum Break { None, Horizontal, Vertical }

pub struct GridSource {
    pub cols: u32, pub rows: Half,                // cols ≥ 1; rows ≥ ½ in half-cell steps (Half(2·n) for n rows, Half(2·n+1) for n½) — decided 2026-10-24 (08 Q5); no parity restriction
    pub border: Border,                            // Closed | Open { sides: EnumSet<Side> }
    pub breaks: BTreeMap<Pivot, Break>,            // absent == None; any interior Pivot not fixed by a half row (§6.1 item 6: next to a Mask it is stored but inactive)
    pub masks: BTreeSet<Cell>,                     // cells switched off
    pub stitch: Option<StitchParams>,              // Chart Purpose: cell_stitches, width_stitches, gap_stitches (topology ignores)
}
pub enum Border { Closed, Open { sides: SideSet } }

pub struct PolarSource {
    pub sectors: u32,                              // ≥ 3
    pub rings: Half,                               // integer or half-integer ring count (Half(2·n)); whole for Disc/Rosette
    pub kind: PolarKind,                           // Annulus | Disc | Rosette { k }   (implemented M3-02; no `inner` flag, see §6.11)
    pub breaks: BTreeMap<PolarPivot, Break>,       // PolarPivot = Pivot in doubled polar coordinates (x = sector2, y = ring2); Horizontal = tangential, Vertical = radial
    pub masks: BTreeSet<PolarCell>,                // PolarCell = Cell { col: sector, row: ring }
}

pub struct LatticeSource {                          // triangular / hexagonal / tilted / wrapped (implemented M3-03, M3-13)
    pub lattice: LatticeKind,                      // Square | Tri | Hex | Tilted | Wrapped { base: Box<LatticeKind> /* Square */, wrap: Wrap }
    pub extent: LatticeExtent,                     // Rect { cols, rows } | Triangle { side } | Parallelogram { a, b } | Hexagon { radius }
    pub breaks: BTreeMap<Pivot, Break>,            // Tri/Hex: Pivot = doubled axial edge midpoint; Horizontal = along, Vertical = across
    pub masks: BTreeSet<Cell>,                     // Grid cells; Tri points (i, j); Hex hexagons around points
}
pub enum Wrap { Cylinder { axis: Axis }, Torus }    // identifications of opposite borders; the cylinder's axis stays open (Axis::Y glues left/right)

pub struct FreeSource {
    pub vertices: SlotMap<VertexKey, FreeVertex>,  // FreeVertex { pos: (f64, f64) /* abstract units */, pinned: bool }
    pub edges: SlotMap<EdgeKey, FreeEdge>,         // FreeEdge { a, b: VertexKey, state: EdgeState, bend: i8 /* −1,0,+1 for multi-edge disambiguation */ }
}

pub struct BorderSource {
    pub path: BorderPath,                          // Straight { length_units: f64 } | Rectangle { w, h } | Polyline(Vec<(f64,f64)>) | Closed(Vec<(f64,f64)>)
    pub unit: UnitRef,                             // a GridSource (rows = Border width in cells) or a Capsule id
    pub corner: Option<UnitRef>,                   // Corner unit
    pub fit: FitPolicy,                            // Stretch { tolerance: f64 } | Spacer | Exact
    pub terminations: (Option<TerminationKind>, Option<TerminationKind>), // open ends
}

pub struct Capsule { pub id: CapsuleId, pub design: Box<Design>, pub ports: Vec<Port> }   // Port { dart: DartRef, name }
pub struct CapsulePlacement { pub capsule: CapsuleId, pub at: Placement /* rotation k·90°, mirror, anchor pivot */, pub port_map: BTreeMap<PortName, DartRef> }

pub struct Termination { pub at: DartRef, pub kind: TerminationKind /* Point | Loop | Merge { with: DartRef } | Zoomorph { glyph: GlyphId } */ }
// invariant: terminations pair up so that the number of Passes between paired ends is even (6.13)

pub enum WeaveMode { Plain, Twill { over: u8, under: u8 }, Free }   // Free = no automatic rule; all crossings explicit

// ---------- Scaffold ----------
pub enum EdgeState { Cross, Flip, WallAlong, WallAcross }
pub struct Scaffold {
    vertices: SlotMap<VertexKey, Vertex>,          // Vertex { darts: Vec<DartKey> /* CCW rotation order */, origin: Origin }
    edges:    SlotMap<EdgeKey, Edge>,              // Edge { a: DartKey, b: DartKey, state: EdgeState, origin: Origin }
    darts:    SlotMap<DartKey, Dart>,              // Dart { vertex, edge, twin: DartKey, next_ccw: DartKey }
    faces:    Vec<Face>,                           // computed; Face { darts: Vec<DartKey>, colour: bool, outer: bool }
}
pub enum Origin { Pivot(Pivot), Cell(Cell), Stub(Pivot), Hub(Cell) /* merged ring cells */, Triangle { x, y } /* honeycomb vertex */, FreeVertex(..), FreeEdge(..), Capsule { id, inner: Box<Origin> } /* later */ }
// invariants: twin(twin(d)) == d; next_ccw cycles cover each vertex's darts exactly once; the graph is connected per component and planar by construction; faces 2-colourable (bipartite dual) — asserted in debug

// ---------- Knot ----------
pub struct Knot {
    pub strands:   IndexMap<StrandId, Strand>,     // insertion order = canonical order (6.14)
    pub crossings: IndexMap<CrossingId, Crossing>, // one per edge in state Cross|Flip
    pub regions:   IndexMap<RegionId, Region>,
    pub validity:  Validity,
    pub stats:     Stats,                          // strands, crossings, regions, passes per strand, lengths in darts
    pub scaffold:  Arc<Scaffold>,                  // shared, immutable
}
pub struct Strand { pub id: StrandId, pub passes: Vec<Pass>, pub closed: bool, pub fingerprint: StrandFingerprint, pub route: Vec<DartKey> }
pub struct Pass { pub crossing: CrossingId, pub over: bool, pub entering: DartKey }
pub struct Crossing { pub edge: EdgeKey, pub over: PassRef, pub under: PassRef, pub sign: Sign /* from face colouring */, pub flipped: bool }
pub struct Region { pub face: usize, pub colour: bool, pub boundary: Vec<RegionEdge> }
pub enum Validity { Alternating, NonAlternating { violations: Vec<CrossingId> }, Open { strands: Vec<StrandId> }, NonAlternatingOpen { .. } }
pub struct StrandFingerprint { pub crossings: u32, pub hash: u64 }   // Display = "{crossings}:{hash:016x}"; hash of the canonical crossing sequence (6.14); 05 serialises the Display form

// ---------- Operations ----------
pub enum SymmetryOp { MirrorH, MirrorV, MirrorHV, Rot2, Rot4, PolarRot(u32), Translate { dx_cells: i32, dy_cells: i32 } }
pub struct Orbit(pub SmallVec<[Pivot; 4]>);
pub struct ToggleEffect { pub delta: i8 /* −1 | 0 | +1 */, pub exact: bool, pub merged: Option<(StrandId, StrandId)>, pub split: Option<StrandId>, pub new_validity: Validity }
pub struct RandomSpec { pub cols: u32, pub rows: u32, pub density: f32 /* 0..1 */, pub wall_len: RangeInclusive<u8> /* 1..=3 */, pub symmetry: Option<SymmetryOp>, pub filters: Filters, pub single_strand: bool, pub mask: Option<BTreeSet<Cell>>, pub border: Border }
pub struct Filters { pub tails: bool, pub donuts: bool, pub twists: bool, pub sinks: bool, pub ladders: bool }   // all true by default
pub struct FitCandidate { pub repeats: u32, pub stretch: f64 /* ratio */, pub spacer_units: f64, pub corner_count: u32 }
pub struct CompactModel { pub cols: u32, pub rows: u32, pub border: Border, pub global_flip: bool, pub breaks: Vec<(Pivot, Break)>, pub masks: Vec<Cell> }
pub struct Explain { pub facts: Vec<Fact> }         // Fact::{StrandCountTheorem{formula, p, q, value}, PassOverBecause{crossing, face_colour}, BreakEffect{pivot, delta}, Parity{..}, ValidityReason{..}} — a sketch; the variants are normative in 08 §4.1 (review G11)

pub trait Lattice { fn build(&self, into: &mut ScaffoldBuilder) -> Result<(), Error>; fn pivots(&self) -> Box<dyn Iterator<Item = GenericPivot>>; fn orbit(&self, op: SymmetryOp, p: GenericPivot) -> Orbit; }
pub trait SourceBuilder { fn scaffold(&self) -> Result<Scaffold, Error>; }

pub enum Error { EmptySource, InvalidPivot(Pivot), NonPlanar { edge: EdgeKey }, UnpairedTermination(DartRef), PortMismatch { .. }, SizeLimit { .. }, Unsupported(&'static str) }
```

Invariants worth stating once: a `GridSource.breaks` entry at a Pivot whose adjacent cell is masked is kept but inactive (§6.1 item 6; it applies again when the cell is unmasked); `Scaffold` is immutable after `build`; `Knot` holds an `Arc<Scaffold>` so toggle prediction can compare; `Design` is the only mutable object.

## 5. Interfaces

Public functions (free functions or methods on the types above). Priority: **M0** = first library release; **M2/M3/M4** per `brief.md` §8.

| Function | Contract | Pri |
|---|---|---|
| `Design::scaffold(&self) -> Result<Scaffold>` | Builds the Scaffold from the Source, applies Masks, Flips, Capsules and Terminations. Deterministic; O(V+E). | M0 |
| `Scaffold::weave(&self, design: &Design) -> Knot` | Traces Strands, assigns over/under, computes Regions, Validity, Stats. O(E). Never fails (an empty Scaffold gives an empty Knot). | M0 |
| `KnotBuilder::new(scaffold, design) -> KnotBuilder`; `step(&mut self, budget: usize) -> Progress`; `finish(self) -> Knot` | Incremental form of `weave`: `budget` darts per call; identical result to `weave`. | M0 |
| `Design::toggle_break(&self, knot: &Knot, pivot: Pivot, to: Break) -> ToggleEffect` | Predicts the Strand-count delta and affected Strands of setting `pivot` to `to`, without re-tracing when `exact == true`; otherwise falls back to a local re-trace of the two affected Strands. ≤ 1 ms on 20×20. | M0 |
| `Design::set_break(&mut self, pivot, Break) -> Result<()>` | Mutates; validates the Pivot (interior, not fixed by a half row). A Pivot next to a Masked cell is accepted and stored inactive (§6.1 item 6). | M0 |
| `Design::set_mask(&mut self, cell, on: bool)`; `flood_mask(&mut self, from: Cell, bounded_by_breaks: bool)` | Mask editing; flood fill stops at Breaks when asked (ckt behaviour). | M0 / M1 |
| `Design::resize_grid(&mut self, cols: u32, rows: Half, anchor: Anchor)` | Keeps Breaks that still fit, shifted by an even number of half-cells so parity is preserved; a half-row change re-staggers one perimeter. | M0 |
| `orbits(source: &Source, op: SymmetryOp) -> Vec<Orbit>` | Partitions interior Pivots into symmetry orbits. | M0 |
| `Design::apply_symmetric(&mut self, ops: &BTreeSet<SymmetryOp>, pivot, Break) -> SymmetricWrite { written: Vec<(Pivot, Break)>, reversing: bool }` | Writes `Break` to every Pivot in the combined orbit of `ops`; `reversing` is true when any op is orientation-reversing (mirror) so the UI can offer Global flip. | M0 |
| `symmetry_preserves_weave(op) -> bool` | True for rotations and translations; false for mirrors/glides (6.9). | M0 |
| `join_strands(design: &mut Design, knot: &Knot, policy: JoinPolicy, rng) -> JoinOutcome` | Brute-force orbit search (symmetric) or union-find repair (fast) until one Strand or no improvement. | M0 |
| `repair_single_strand(design, knot, RepairPolicy) -> RepairOutcome` | hanzi-style repair with candidate costs; reports the edit list. | M1 |
| `split_strand(design, knot, strand) -> Option<Pivot>` | Finds a self-crossing whose split-smoothing adds a Strand. | M3 |
| `random(spec: &RandomSpec, rng: &mut ChaCha8Rng) -> Design` | Seeded generation with filters and optional single-strand constraint (6.10). Byte-identical across targets. | M0 |
| `Knot::counts(&self) -> Stats`; `Knot::validity(&self) -> &Validity` | Strand/Crossing/Region counts, per-Strand pass counts and dart lengths. | M0 |
| `Knot::explain(&self, design) -> Explain` | Structured facts for the UI (6.6, 6.4). | M1 |
| `Design::compact_model(&self) -> Option<CompactModel>` | Grid Designs only; `None` for other Sources. | M0 |
| `strand_identity_match(old: &Knot, new: &Knot) -> BTreeMap<StrandId, StrandId>` | Stable identity across an edit (6.14). | M0 |
| `fit_border(path_len_units, unit_len_units, corner_len_units, policy) -> Vec<FitCandidate>` | Model-level candidates; geom/fab add mm. | M2 |
| `Knot::pd_code(&self) -> Result<PdCode>` (`Error::Unsupported` for open Strands, 08 §5.11) | Planar-diagram code for SageMath/KnotTheory. | M4 |
| `Scaffold::check_invariants(&self) -> Vec<InvariantFailure>` | Debug/test aid: twins, rotation cycles, bipartite dual, Euler. | M0 |

**Implementation notes (M1/M2, 2026-10-26).** What `knotwork-core` added for the editor, beyond the table:

- *Pivot classes.* `GridSource::check_pivot(p)` accepts every interior Pivot that a half row does not fix (`is_fixed_pivot`); `is_user_pivot(p)` = editable (at least one adjacent cell live — what the app hit-tests and selects, 07 §5.2); `is_active_pivot(p)` = both cells live, i.e. a Scaffold edge exists and a Break changes the Knot (what `random`, toggle prediction and the Explain counts use). `user_pivots()`, `active_pivots()` and `interior_pivots()` (the Compact-code enumeration, Masks ignored) iterate them in `(y, x)` order.
- *Resize anchors.* `Anchor` has nine values (`TopLeft`, `Top`, `TopRight`, `Left`, `Centre`, `Right`, `BottomLeft`, `Bottom`, `BottomRight`; `Anchor::ALL`), matching 07 §5.2's nine-position picker; centred anchors shift by whole cells so parity is preserved.
- *Explain* (`explain.rs`, M1) implements 08 §4.1 with the names recorded in 08 §6's implementation notes: `Knot::explain(design)`, `Knot::validity_facts`, `Knot::explain_pass`, `Knot::explain_strand`, free functions `explain_break(design, knot, pivot)`, `applicable_theorem(design)`, `known_knot(knot, design)`, `symmetry_fact(op)`, and `Design::without_breaks()`. `repair_single_strand` (M1 in the table) is not implemented; the app's Join uses `join_strands`.
- *Identity.* `strand_identity_match` has a fast path for two Knots on the same Scaffold shape (a Break toggle, a Flip; no Terminations): corners are matched by dart key instead of by origin keys. Either way a Strand whose route is unchanged maps to itself, so it keeps its colour in the app.

**Implementation notes (M3, 2026-10-26: Polar and lattice Sources).** `Source` gained `Polar(PolarSource)` and `Lattice(LatticeSource)` (it is `#[non_exhaustive]`). Every Source with Pivots addresses them with the same `Pivot` type in its own doubled coordinates, so the Grid API generalises without a `PivotRef`: `Design::set_break`, `set_mask`, `toggle_break` and `apply_symmetric` work on Grid, Polar and lattice Designs, through `Source::check_pivot`, `is_user_pivot`, `is_active_pivot`, `user_pivots`, `break_at`, `breaks`, `break_state` and `check_cell` (Free graphs answer `Unsupported`). `resize_grid`, `flood_mask`, `explain_break`, `join_strands(Minimal)`, `random` and the Compact model stay Grid-only. Constructors: `PolarSource::{annulus, disc, rosette}`, `LatticeSource::{triangle, hexagon, tilted, wrapped, new}`, `Design::{polar, lattice}`, `as_polar`, `as_lattice`. The Scaffold reports `genus()` (1 on a torus) and `outer_vertex()` (the half-ring hub at infinity, whose Region is the unbounded one); `Scaffold::build_unrolled` / `Design::unrolled_scaffold` cut a wrap's seams into open-border stubs for drawing, and `Knot::unrolled(design) -> Option<Unrolled { knot, strand_of, crossing_of }>` maps that drawing back. Bad parameters (fewer than 3 sectors, a rosette `k` not dividing the sectors, a half-integer disc, an extent the lattice does not support) are `Error::InvalidSource`.

**Implementation note (M4-09, 2026-10-26: PD code).** `Knot::pd_code() -> Result<PdCode, Error>` (`pd.rs`) returns `PdCode { crossings: Vec<[u32; 4]>, components: Vec<PdComponent { strand, first, arcs }>, omitted: Vec<StrandId>, validity }` with helpers `sign`, `writhe`, `linking_number` and `component_of`. *Arcs* — the pieces between consecutive Crossings, whichever Pass is over — are labelled from 1 along each Strand's route, Strands in canonical order, so each component owns a run of consecutive labels and its last arc returns to its first; the arc arriving at Pass *k* of a component is `first + k`. *Crossings* are listed in Crossing order, each `[a, b, c, d]` starting at the incoming under arc and going counter-clockwise **as seen on screen**: the rotation system is already counter-clockwise on screen (`screen_angle` negates y), so the four ports of an edge's midpoint are, counter-clockwise, (A dart, its ccw corner), (A dart, its cw corner), (B dart, its ccw corner), (B dart, its cw corner); a Left-hand Pass enters at its dart's ccw corner and leaves diagonally opposite. No geometry is read. A Crossing is positive when the over strand runs `d → b` (KnotTheory`'s `PositiveQ`). *Unsupported*: open or terminated Strands (`"open strands have no PD code"`, 08 §5.11), torus wraps (genus > 0), Knots without Crossings. *Crossing-free components* (a circle round an isolated vertex, a Strand closed by Walls alone) cannot be written in PD form; they are left out and listed in `omitted`, and the text exporters say so in a comment. Checked against SnapPy 3.3.2: the 2×3 Plait identifies as 7_4 (K7a6) and the 1.5×3 annulus as L6a4; the free triangle is the right-handed trefoil (writhe +3; knot Floer homology of rank 3 and genus 1, fibred) and the 2×2 Plait is L4a1 (its Jones polynomial with one component reversed equals SnapPy's `Link('L4a1')`). The core tests compare every sign with the drawing (Pass directions from vertex positions, mirrored to y-up) and compute the Jones polynomial from a Kauffman bracket.

## 6. Algorithms

### 6.1 Grid → Scaffold

Source: `literature-supplement.md` §1.2 (Gross & Tucker Thm 3.6 dictionary), §1.5 (boundary).

1. **Vertices.** One vertex per unmasked Cell, placed (abstractly) at the cell centre `(2·col+1, 2·row+1)`. This is the *inner* grid graph; corner dots are faces, not vertices.
2. **Edges.** One edge between every pair of 4-adjacent unmasked Cells. Its midpoint is the Pivot between them: the Pivot `(2·col+2, 2·row+1)` for a horizontal adjacency (crossing on a *vertical* cell side), `(2·col+1, 2·row+2)` for a vertical adjacency.
3. **Rotation order.** Darts around a vertex in CCW order E, N, W, S (skipping absent neighbours). Combinatorial; no angles.
4. **Edge state from Break.** For the Pivot of edge `e`:
   - `Break::None` → `Cross`.
   - A Break *perpendicular* to `e` (joins the two primary dots on either side of the Pivot; i.e. `Vertical` on a horizontal adjacency, `Horizontal` on a vertical adjacency) → `WallAcross` (edge deletion).
   - A Break *parallel* to `e` (joins the two secondary dots = the cell centres `e` connects) → `WallAlong` (edge contraction).
   Proof pointer: G&T Thm 3.6 steps 2–3; the deletion/contraction duality is why the corner-dot ("outer") grid gives the same Knot with the roles swapped (`literature-supplement.md` §1.2, §1.4).
5. **Border.** `Closed`: nothing is added — the outer face of the inner grid graph makes strands turn at every perimeter Pivot, exactly as Bain's perimeter breaklines would (G&T Cor. 3.7; `literature-supplement.md` §1.5). `Open { sides }`: for each perimeter Pivot on an open side, add a **stub**: a degree-1 vertex outside the panel joined by an edge in state `Cross`, whose far dart is marked `Origin::Synthetic` and is a Termination of kind `Point` unless a neighbouring Design (Border unit, Capsule port) claims it. Strands therefore run off the panel and the Knot is `Open` (derived; matches colerehbein's "open border" and A&T's "curves allowed to escape").
6. **Masks.** Removing a vertex removes its edges. A Break stored at a Pivot adjacent to a masked cell is kept but inactive (no edge exists there) and applies again when the cell is unmasked — 07 §5.2. Such a Pivot stays editable while at least one of its cells is live (`GridSource::is_user_pivot`); `is_active_pivot` means both cells are live. Flood-fill masking bounded by Breaks follows ckt (`impl-grid-tools-source.md` §3.7).
7. **Odd sizes.** Allowed. With odd `cols` or `rows` a rectangle corner coincides with a Pivot's parity class; in the inner-grid model this is harmless (the corner cell simply has degree 2). The TikZ library's even-size requirement is an artefact of its cell-array tracer (`impl-grid-tools-source.md` §6.1) and does not apply here (derived).
8. **Half-integer rows** (`rows = Half(2n+1)`). The strip has `n` full cell rows plus a half row: one of the two long perimeters is staggered by half a cell, so an **odd** number of Strand segments (Passes) cross each vertical line (the Grid analogue of a half-integer Polar ring, F&M Thm 2; `ornament-layouts-symmetry.md` §3.1). Construction: build the `n+1`-row inner grid graph, then on the staggered side keep only every other perimeter vertex's edge-pair so turn-backs alternate between the two rows — equivalently, the staggered perimeter's Pivots are shifted by one unit in doubled coordinates. Needed for J. Romilly Allen's 3-cord elementary knots Nos. 1–2 (08 §5.9); `gcd` theorems do not apply to half-row Grids and `Explain` says so. Columns stay integer.
9. **Crossing count** of an unbroken `p×q` Grid is `|E| = (p−1)q + (q−1)p = 2pq − p − q`; with Breaks, `|{e : state ∈ {Cross, Flip}}| = 2pq − p − q − #breaks` (G&T Prop. 4.1).

### 6.2 Rotation system for Free graphs

Source: `impl-graph-tools-source.md` §7(a), §8.2 (Knotter atan2; Mercat sorted darts; loops as two darts; multi-edges by bent midpoints).

1. For each vertex, sort outgoing darts by `atan2(dy, dx)` of the direction toward the *control point* of the edge near that vertex, not the far vertex: for a straight edge the far vertex; for an edge with `bend = ±1` the point offset from the midpoint by `bend · |e|/4` along the edge normal. This disambiguates parallel edges deterministically.
2. A loop contributes two darts at its vertex, with directions from the loop's two control points (midpoint ± normal·|e|/4 around a nominal circle); they are adjacent in rotation order with the `+` dart first.
3. Ties (equal angle to 1e-9) are broken by `EdgeKey` order. Angles are computed in `f64` with `libm`; the sort is stable; result is a `Vec<DartKey>` per vertex.
4. Planarity is *assumed* for Free graphs (the editor prevents crossing edges); `check_invariants` detects a non-bipartite dual and reports `Error::NonPlanar`.

### 6.3 Medial traversal

Source: `impl-graph-tools-source.md` §1.4–1.6 (Knotter), §8.3; `impl-grid-tools-source.md` §1.3 (reverse-partner marking); CelticGraph threaded-circuit partition (`celtic-knot-algorithms.md` §6).

A Strand is a sequence of **half-passes**: a position on a dart `d` at the vertex end, on side `s ∈ {Left, Right}` of `d` (looking along `d` away from the vertex). Each (dart, side) is visited at most once per direction. The traversal state is `(d, s)`.

```
fn next(d, s):
    e = edge(d); t = twin(d)              // we are about to pass the midpoint of e
    match state(e):
      Cross | Flip =>                     // crossing: continue to the far vertex, switch side
          d' = t; s' = other(s)
      WallAlong =>                        // run along e on side s, do not cross: arrive at far vertex on same side
          d' = t; s' = s
      WallAcross =>                       // turn back across e's line: stay at this vertex, switch side
          d' = d; s' = other(s)
    // now turn the corner at vertex(d') on side s':
    //   on side Left we take the next dart CCW after d'; on side Right the next dart CW
    d'' = if s' == Left { next_ccw(d') } else { next_cw(d') }
    return (d'', s')
```

Hand-side bookkeeping: a Cross flips the side, Walls preserve it, so the walk alternates left/right turns at successive vertices — this is what makes the local over/under rule consistent (`impl-graph-tools-source.md` §1.4, verified by trace). Equivalently, on the medial graph this is "go straight through at every degree-4 vertex" (CelticGraph Thm 4.1), with Walls realised as the two smoothings.

Tracing all Strands:

```
visited: BitSet over (dart, side)
for each dart d (in EdgeKey, then a/b order), for each side s:
    if visited[(d,s)]: continue
    strand = []; cur = (d,s)
    loop:
        mark visited[cur] and visited[reverse(cur)]   // reverse(d,s) = (twin(d), other(s)) traversed backwards: the same physical strand
        if state(edge(cur.d)) ∈ {Cross, Flip}: record Pass at crossing(edge) with entering dart cur.d
        cur = next(cur)
        if cur == (d,s): closed = true; break
        if termination_at(cur): closed = false; break      // 6.13
    emit Strand(strand, closed)
```

Marking the reverse partner (hanzi-knot technique) guarantees each physical Strand is emitted once without a post-hoc pairing pass. Degree-1 vertices (stubs, Free-graph leaves) produce a turn-back: `next_ccw(d) == d` so the walk returns along the same dart on the other side — a Cusp for geom. Degree-2 vertices pass straight through. Isolated vertices (degree 0, e.g. the single cell of a 1×1 Grid) yield one closed Strand with no Passes — a circle — so that `gcd(1, 1) = 1` holds (M0 implementation; jamis's crash case stays excluded because the walk never dereferences a missing dart).

Complexity O(E); each (dart, side) visited once.

### 6.4 Over/under

Source: CelticGraph Thm 4.1 and Mercat–Artigue (`celtic-knot-algorithms.md` §6, §9); grid shortcut per `impl-grid-tools-source.md` §7(b).

1. **Face 2-colouring.** Compute faces of the Scaffold (orbits of `next_ccw ∘ twin`); build the dual adjacency (faces sharing an edge in state Cross|Flip|WallAlong — a WallAcross edge is *deleted* for this purpose and its two sides are the same face; a WallAlong edge is *contracted*, which does not change faces). BFS 2-colours the dual; the outer face is `false`. The dual of the medial shadow is bipartite, so this always succeeds for a planar Scaffold (CelticGraph Thm 4.1 proof; Mercat–Artigue via Jordan).
2. **Sign.** For a Crossing on edge `e` with the two Passes `P₁` (travelling along dart `a`) and `P₂` (along dart `b`), the over Pass is the one whose **left face is coloured `true`**, under `design.global_flip == false`; `global_flip` inverts all; `Flip` on `e` (or `EdgeState::Flip`) inverts that one Crossing. Under `WeaveMode::Twill{o,u}` the sign is instead taken from a periodic assignment along each Strand (later; Blender/Akleman voting is a heuristic, out of M0).
3. **Grid shortcut (oracle).** On a Grid with default chirality, at a Pivot with even `x` the `"\"` Pass is over; odd `x`, the `"/"` Pass is over (`impl-grid-tools-source.md` §7(b)). The shortcut and the face colouring must agree on every Grid Design — this is a mandatory oracle test, not an implementation choice.
4. **Validity.** `Alternating` iff along every Strand consecutive Passes alternate over/under and, for closed Strands, the last and first differ. With Plain weave and no Flips this holds by construction (theorem); violations arise only from `Flip`, `WeaveMode::Free` or Terminations placed with odd parity; each violating Crossing is listed.

**Implementation notes (M0, 2026-10-25).** What `knotwork-core` 0.1 actually does, where it refines §6.1, §6.3 and §6.4:

- *Half-passes.* The traversal state is a half-pass `(dart, hand)` with `Hand::Left` = the counter-clockwise side of the dart (looking away from its vertex). `Cross`/`Flip` flip the hand, `WallAlong` keeps it (continue to the twin on the same hand), `WallAcross` keeps it as well and turns on the **same** dart (the walk bounces back across the edge's line). The pseudocode of §6.3 is equivalent up to this naming.
- *Over rule.* At a Crossing the over Pass is the one that runs along the **Left-hand diagonal** by default; this equals the Grid parity rule of item 3 on every Grid Design (oracle test) and is what `global_flip` and `Flip` invert.
- *“Face 2-colouring”.* Scaffold faces are not 2-colourable in general (a triangle Free graph is the counter-example), so item 1 is realised on the **shadow**: the vertex-region / face-region chequerboard of §6.5 (one Region class per Scaffold vertex, the other per Scaffold face) is the 2-colouring whose left-hand Region decides the over Pass. The §4 invariant “faces 2-colourable (bipartite dual)” reads accordingly.
- *Half-integer rows* (§6.1 item 8) are built as ⌈rows⌉ cell rows with the horizontal edges of the last row fixed `WallAlong`; e.g. a 1.5 × 2 strip is a trefoil.
- *Validity.* `NonAlternating` lists, for each failing shadow component, its flipped Crossings (the Crossings whose sign differs from the default rule), so a single `Flip` reports exactly one CrossingId.

### 6.5 Regions

Regions are the faces of the **knot shadow** (the medial graph), not of the Scaffold: there is one Region per Scaffold vertex ("vertex regions"), one per Scaffold face ("face regions"), and the two classes are the chequerboard colours (`literature-supplement.md` §1.4; Mercat Extraction). Count = `V + F_scaffold`. Euler check on the shadow: `V_shadow − E_shadow + F_shadow = 1 + components`, with `V_shadow = #crossings`, `E_shadow = 2·#crossings` for closed knots (each crossing has degree 4). Open Strands add their endpoints as degree-1 shadow vertices. Boundary lists are kept as dart sequences for geom to turn into polygons.

### 6.6 Theorems used as invariants

| Statement | Applies to | Source |
|---|---|---|
| Plait `p×q`, Closed border, no Breaks: `#strands = gcd(p, q)` | Grid | Fisher & Mellor Thm 1 (`celtic-knots.md` §3.8c) |
| Annulus (cylinder-wrapped strip) `p` rings × `q` sectors: `gcd(2p, q)`, `p` may be half-integer | Polar/Wrapped | F&M Thm 2 |
| Rectangular frame of width `n`: `2·gcd(|p−q|, n)` (integer `n`), `gcd(|p−q|, 2n)` (half-integer) | Grid + Mask | F&M Thm 3 |
| L-shape of width `n`: `gcd(|p−q|, n)` | Grid + Mask | F&M Thm 4 |
| Crossings `= 2pq − p − q − #breaks` | Grid | G&T Prop. 4.1 |
| Toggling one Break changes `#strands` by exactly ±1 when all Breaks are of one parity class (type-0-only); hence `#strands ≡ gcd(p,q) + #breaks (mod 2)` | Grid | `literature-supplement.md` §2.4 (derived there), hanzi-knot tested law |
| Equilateral triangle with `p` vertices per side: `⌊(p+1)/2⌋` strands | Lattice(Tri) | Mercat "How many strings?" (`literature-supplement.md` §4) |

`Explain` emits the applicable row with its parameters whenever a Design matches a theorem's hypothesis.

### 6.7 Toggle prediction without re-tracing

Source: hanzi-knot passage-state union-find (`impl-grid-tools-source.md` §1.5); Wackrill/Glassner arrow rule and Jablan's rules unified in `literature-supplement.md` §2.3.

Given the current Knot (with a union-find over (dart, side) states built during tracing, so `find` returns the StrandId in O(α)) and a proposed change at edge `e`:

1. Identify the **two passage states** through `e` under the *current* state and under the *proposed* state (for a Cross they are the two Passes; for a Wall they are the two turn-backs).
2. If the two current passage states belong to **different** Strands → the change **merges** them: `delta = −1`, `exact = true` (both smoothings of an inter-Strand Crossing join the two Strands).
3. If they belong to the **same** Strand → the change either **splits** it (`+1`) or leaves the count unchanged (`0`, reversing the orientation of one lobe). Decide by the arrow rule: orient the Strand; at `e`, if the proposed reconnection turns *with* the arrow (the two reconnected ends have compatible orientation) it splits, if *against* it does not (Wackrill 2006; Glassner's "arrowhead to arrowhead keeps one band"). This needs only the two Passes' directions, which the Knot stores — still O(1).
4. **Exactness.** On a Grid whose Breaks are all perpendicular-type (type-0) the Tait graph is bipartite and the `0` case cannot occur: every toggle is exactly ±1 (`literature-supplement.md` §2.4). The implementation still runs step 3 and sets `exact = true`; the ±1 law is an oracle test. For Free graphs and mixed Breaks the prediction is exact as well under the arrow rule, but `new_validity` requires re-walking the two affected Strands; `ToggleEffect.exact` is `false` only when a Termination or Capsule port lies on an affected Strand (then a local re-trace of those Strands is performed).

### 6.8 Single-strand join and repair

**Fast repair** (hanzi-knot, `impl-grid-tools-source.md` §1.5): candidates in ascending cost — `open` (remove a mid-run Break), `retract` (remove a leaf Break), `extend` (add a collinear Break at a leaf), `fill` (join two leaves), `bridge` (add a Break between low-degree points), `flip` (toggle all four Breaks of a cell; needs re-trace). Precheck parity: on a type-0-only Grid, `#strands ≡ gcd + #breaks (mod 2)`, so if the parity of the current count is wrong for 1, one Break must be removed or added first (`parityOK` in hanzi). Accept a candidate only if the passage-state test says **merge**; apply, `union`, `strands −= 1`, no re-trace. Fallback to `flip` with a tentative trace, choosing the minimum resulting count then minimum `added·10 + removed`; de-duplicate visited Break-set signatures; `max_flips = 200`; return `RepairOutcome::Failed(reason)` otherwise. Invariant kept on the Break graph: every lattice point has Break-degree ≤ 2 and no Break cycles (a cycle isolates a region; degree 3 has nowhere to go).

**Symmetric join** (celtic-knot-maker, `impl-grid-tools-source.md` §2.4): for `pass in 1..=4`, for each symmetry orbit in RNG order, for each of the two other Break states, write the state to the orbit; keep if the (full) Strand count decreased, else revert; stop at 1. First with the active symmetry, then with `none`. O(orbits × 2 × trace) per pass; acceptable to 32×32. This variant preserves symmetry; the fast repair does not.

**Constructive** (Jablan's monolinear construction, `literature-supplement.md` §2.1–2.2): place the first `k−1` Breaks at crossings between *different* Strands of the Plait, each merging two — produces a single Strand from a `k = gcd(p,q)` Plait in exactly `k−1` edits. Offered as `JoinPolicy::Minimal`.

### 6.9 Symmetry

Source: `ornament-layouts-symmetry.md` §4.2–4.4; `impl-grid-tools-source.md` §2.5.

- **Orbits.** `MirrorH: (x,y) ↦ (2·cols − x, y)`; `MirrorV: (x,y) ↦ (x, 2·rows − y)`; `MirrorHV`: both; `Rot2: (x,y) ↦ (2·cols − x, 2·rows − y)`; `Rot4` (square only): `(x,y) ↦ (2·cols − y, x)`; `PolarRot(k)`: sector shift by `sectors/k`; `Translate`: by whole cells. Breaks are axis-aligned, so under mirrors and `Rot2` the Break orientation is unchanged; under `Rot4` `Horizontal ↔ Vertical`. The orbit of a Pivot is the set of its images; writing a Break writes the (possibly swapped) orientation to each.
- **Weave statement.** The parity rule commutes with orientation-preserving isometries that map the lattice to itself (rotations by 90°/180°, whole-cell translations) and **anti-commutes** with mirrors and glides. Hence a mirror-symmetric Break set yields a Knot that is the *turned-over* image (a 3D half-turn about the mirror axis), not the in-plane mirror image: strands are mirrored, over/under is swapped relative to a true reflection. This is correct knotwork and what Bain's manuscripts do; `apply_symmetric` returns `reversing = true` so the UI can explain it and offer **Global flip**, which makes the two halves' chirality match the user's expectation (`ornament-layouts-symmetry.md` §4.4, worked 2×2 and 3×3 examples).
- Capsule placements with `mirror = true` carry the same flag.

### 6.10 Random generation

Source: `literature-supplement.md` §5.1 (A&T definitions), §5.5 (procedure with provenance); `impl-grid-tools-source.md` §2.7.

```
fn random(spec, rng: &mut ChaCha8Rng) -> Design:
    g = GridSource { cols, rows, border, masks: spec.mask }
    n_walls = round(density · interior_pivots(g) / 10)            // celtic-knot-maker scaling
    orbits = orbits(g, spec.symmetry)  (or singletons)
    attempts = 0
    while placed < n_walls and attempts < 50·n_walls:
        pick an orbit uniformly; pick orientation {H,V} uniformly; pick length L ∈ wall_len uniformly
        candidate = L consecutive collinear Breaks starting at the orbit's representative, stepping 2 in doubled coords
        if any pivot invalid/masked/already set → attempts += 1; continue
        write candidate to all orbit images; placed += L
    if filters.any(): remove offending configurations (below) and retry placement for the freed budget (≤ 3 rounds)
    if single_strand: join_strands(Symmetric then Fast)
    return Design { source: Grid(g), .. }
```

Filters (Antonsen & Taalman 2021, exact definitions): consider the four Pivots around one grid square (a primary-dot cell of the doubled lattice). **Donut** = all four carry Breaks (encloses a 1-cell region). **Twist** = exactly three carry Breaks (any orientation combination). **Tail** = "at least three breaks start forming a square" — i.e. twist or donut; A&T discard tails because the strand doubles back on itself. **Sink** = a square where exactly one Break of the four has the *other* type than the rest (a flipped one). **Ladder** = a run of alternating type-0/type-1 Breaks spanning the whole Grid top-to-bottom or left-to-right (splits the design). Default: reject tails (hence donuts/twists), sinks and ladders. Statistics for sanity tests: 3×2 type-1 designs → 128 total, 48 classes, 41 connected, 35 reduced; 4×3 type-1 → 184 reduced single-band symmetric (`literature-supplement.md` §5.1).

Seed handling: the caller constructs `ChaCha8Rng::seed_from_u64(seed)`; `random` never reseeds; the CLI echoes the seed. Determinism contract per ADR 0006.

### 6.11 Polar, lattice, cylinder and torus constructors

Source: `ornament-layouts-symmetry.md` §3.1–3.6; F&M Thm 2.

- **Annulus (`Polar::Annulus`)**: a `p × q` strip (rings × sectors) with its left and right sides identified: vertices `(r, s)` for `r ∈ 0..p`, `s ∈ 0..q`, edges to `(r, s±1 mod q)` and `(r±1, s)`. Strand count `gcd(2p, q)`. **Half-integer rings** (`rings = Half(2p+1)`): the inner and outer turning points are staggered by half a sector — implemented by shifting the inner boundary stubs by one Pivot so an odd number of Strand segments (Passes) cross each radial line (Jo Edkins' polar grids; F&M "1.5 × 3 is the Borromean rings").
- **Disc / Rosette**: an annulus whose innermost ring collapses to a centre vertex of degree `q` (disc) or to a `k`-gon (rosette); the centre vertex's rotation order is the sector order.
- **Triangular / hexagonal lattices**: vertices on the triangular lattice; the medial of a triangular-lattice region is the kagome weave; Mercat's triangle count `⌊(p+1)/2⌋` serves as a test. Rotation order from the six lattice directions.
- **Tilted**: a Grid whose cells are rotated 45° relative to the panel (Jo Edkins "tilted knots"); combinatorially the same Grid with a different embedding — handled entirely in geom's `Embedding`; core stores only the flag.
- **Cylinder / torus wraps (`LatticeKind::Wrapped`)**: identify opposite borders of the base Source: cylinder glues one pair (seam column: Pivots on the seam become ordinary interior Pivots), torus glues both. The resulting Scaffold is still a rotation system (it is embedded on a cylinder/torus); face 2-colouring remains well-defined for the cylinder (planar after cutting) and for the torus when `cols` and `rows` are both even (otherwise the dual may be non-bipartite and `weave` reports `NonAlternating` with the seam Crossings listed — derived; test).

**Implementation notes (M3-02, M3-03, M3-13; 2026-10-26).** What `knotwork-core` does, where it refines the list above (tests: `crates/core/tests/lattices.rs`):

- *One engine for rings and wraps.* Polar and wrapped Sources are a cell array with an optional wrap in `x` (Polar, cylinder, torus) and/or `y` (cylinder, torus), plus **merged runs**: cells of one ring merged into one vertex (`Origin::Hub`), whose Pivots between them carry no edge and no Break. A merged run's rotation is its boundary walked counter-clockwise: the E dart, the N darts in decreasing sector order, the W dart, the S darts in increasing order. Edge `A` ends are the west/north cell as on a Grid (for a seam edge, the last column/row). Abstract positions use the polar map `θ = π·x/q`, `ρ = R_in + y` (one ring = 2 units; `R_in = max(q/π − 1, 1)` so the innermost ring's cells are square), counter-clockwise on screen.
- *Half-integer rings* (`rings = n + ½`, Annulus only): the outermost cell ring is the half ring and **all its cells merge into one hub** of degree `q` — the hub of a wheel. Equivalent to "the turning points of one boundary staggered by half a sector": the hub's corners are the outer turning points, at even `x`, while the inner ones are at odd `x`. (A literal transfer of the Grid's half row, the last ring's tangential edges fixed Wall-along, fails on a ring: the closed cycle of Wall-along edges leaves an extra crossing-free Strand outside it.) The hub lies at infinity: the Scaffold has no outer face and its Region is the unbounded one (`Scaffold::outer_vertex`). `1 × 3` is the triangle (trefoil), `1.5 × 3` the wheel `W₃ = K₄` (Borromean rings); the S1 tests check `gcd(2p, q)` for `p = 1 … 6`, `q = 3 … 12` and for `p = n + ½`, `n = 0 … 5`.
- *Disc / Rosette*: ring 0 is merged into one run (disc centre, degree `q`) or `k` runs of `q/k` cells (rosette `k`-gon, `k ≥ 3`, `k | q`). A disc of `r` rings is the annulus of `r − ½` turned inside out (centre hub instead of outer hub), so `gcd(2r − 1, q)` Strands (tested); `applicable_theorem` reports it as `AnnulusGcd` with `n = Some(r − ½)`. Disc and Rosette take whole ring counts only (a half ring would add a second hub).
- *Triangular / hexagonal.* Points `(i, j)` of the triangular lattice (axial, directions `(1, 0)` at 0° and `(0, 1)` at 60°), extents triangle / parallelogram / hexagon. Tri: one vertex per live point, edges between neighbours. Hex: one vertex per triangle having a live corner (`Origin::Triangle` in tripled coordinates), one edge per lattice edge next to a live hexagon, joining the up and down triangles beside it (`A` = up). Both use the lattice edge's doubled midpoint as Pivot and derive rotations from positions (angles). Breaks are relative: `Horizontal` = Wall-along, `Vertical` = Wall-across. Mercat's `⌊(p + 1)/2⌋` holds for `p = 1 … 10` (tested); the radius-0 honeycomb is the 6-cycle (2 Strands), radius 1 has 30 edges.
- *Tilted* builds exactly the closed Grid's Scaffold (equal fingerprints, tested) with positions rotated 45°.
- *Wraps.* Seam Pivots are `(0, y)` and `(x, 0)`; `(2·cols, y)` is not a separate Pivot. A cylinder is planar (its outer face is chosen beside the open border, `OuterRule::Face`); an unbroken cylinder of `rows` around and `cols` along has `gcd(2·rows, cols)` Strands. A torus has genus 1, no outer face, `V + F` Regions, and an unbroken `c × r` torus `2·gcd(c, r)` Strands (each diagonal family closes into `gcd(c, r)` loops; tested).
- ***Torus with odd sides alternates*** — the "non-bipartite dual, Non-alternating at the seam" expectation above (and Q4) does not hold for this model, and no seam violation is ever reported. The over Pass is decided locally (the Left-hand Pass, §6.4 notes) from the rotation system; along a Strand a Crossing flips the hand and a corner keeps it, so consecutive Passes alternate on any **orientable** surface, and a torus is orientable. Equivalently, the chequerboard is vertex Regions against face Regions, which exists for every cellularly embedded graph; it is the *cell-parity* colouring `(col + row) mod 2` that fails for odd sides, and the model never uses it (the Grid parity rule depends on `x mod 2` of the Pivot, which a wrap by `2·cols` preserves). Tested for every `c, r ∈ 1 … 7`; a Flip on a seam edge is reported like any other (`fact-validity-flip`). Only a non-orientable gluing (a Möbius or Klein wrap, `ornament-layouts-symmetry.md` §3.1 "parity caveat") could break alternation; it is not offered. `fact-validity-seam` therefore stays unused.
- *Unrolled drawing.* For geom, `Scaffold::build_unrolled` replaces each seam edge in state Cross, Flip or Wall-along by two open-border stubs (at `(0, y)` from column 0 and at the copy `(2·cols, y)` from the last column; likewise in `y`), each ending in a `Point` Termination, and drops a Wall-across seam edge; `Knot::unrolled` maps the cut Knot's Strands and Crossings back (seam Crossings appear twice).
- *Symmetry.* `SymmetryOp::PolarRot(k)` rotates a Polar Source by `q/k` sectors; on Polar, `Rot2` is `PolarRot(2)`, `MirrorH` mirrors across the radial line `x = 0` and `Translate { dx, 0 }` turns by `dx` sectors; tangential and radial Breaks keep their orientation. Square, tilted and wrapped lattices use the Grid's ops (a wrap reduces images modulo the period); Tri and Hex have no symmetry ops yet (singleton orbits).
- *Euler.* `check_invariants` expects `V − E + F = 2` per component and also accepts `0` on a torus. On a torus with Breaks a contracted cycle may wrap around, leaving an annular Region, so the shadow Euler count is only asserted on planar Sources.

### 6.12 Border model

A `BorderSource` is a Grid strip (the Unit, `rows` = Border width in cells) repeated `n` times along the path, with Corner units inserted at path corners, and its ends either closed (turn-backs), terminated, or joined to themselves when the path is `Closed`. `fit_border` enumerates `n` such that `n · unit_len + corners · corner_len` matches the path length within `FitPolicy::Stretch{tolerance}` (reporting the per-unit stretch ratio, default tolerance ±5 %), or exactly with a `spacer_units` remainder (`FitPolicy::Spacer`), sorted by |stretch| then by `n`. Corner strategies (`ornament-layouts-symmetry.md` §2.4): mitre with Breaks, dedicated Corner unit, or F&M's constant-width frame (strand count `2·gcd(|p−q|, n)` becomes a test). The Scaffold is built by concatenating Unit Scaffolds along the path with port darts identified (6.13); the geometric path is irrelevant to core beyond its length in units and its corner count.

### 6.13 Capsules and Terminations

- A **Capsule** is a Design with named **ports**: boundary darts (stubs from an Open border, or Free-graph leaves) that may be identified with ports of the host. Placement rotates/mirrors the Capsule's Pivot lattice (6.9 rules apply to the embedded Breaks) and unifies each mapped port pair into one edge in state `Cross` (a straight join) or `WallAlong` (a sealed join). Unmapped ports become Terminations of kind `Point`.
- A **Termination** ends a Strand at a dart. During traversal, arriving at a terminated dart ends the Strand (6.3). **Parity rule** (Kaplan & Cohen §4.1; `ornament-layouts-symmetry.md` §1.6): the two ends of an open Strand must be an **even** number of Passes apart along the Strand for alternation to survive; `Validity::Open` is reported for any open Strand, and `NonAlternatingOpen` when the parity is odd. `Merge { with }` identifies two ends (a strand flowing into another — zoomorph bodies). `Zoomorph { glyph }` is a `Point` with a glyph reference for geom.

**Implementation notes (M3-04, M3-05; 2026-10-26).** What `knotwork-core` does (module `border`, `capsule`, `terminate`; tests `crates/core/tests/border.rs`):

- *`BorderSource { path, unit, corner, fit, repeats, terminations }`.* `path: BorderPath::{Straight { length_units }, Rectangle { w, h }, Polyline(points), Closed(points)}` is the band's **centre line in cells** (+y down; a rectangle runs clockwise from its top-left corner; an imported outline is a `Closed` polygon the caller supplies). `unit: UnitRef::{Grid(GridSource), Capsule(id)}` — `cols` is the repeat length, `rows` (whole) the Border width `n`, its `border` ignored. `corner: CornerStyle::{Plait (default), Mitre, Bend, Unit(UnitRef)}` replaces `Option<UnitRef>`: Plait is F&M's constant-width frame (an unbroken `n × n` square), Mitre the square with Wall-across Breaks on the east side of its diagonal cells, Unit a dedicated `n × n` Corner unit, Bend no Corner units. `repeats: Option<u32>` fixes the count; otherwise the first `fit_border` candidate is used (`BorderSource::fit_candidates`). `terminations: (start, end)` of an open path: `None` turns the strands back, `Some(Point | Loop | Zoomorph)` adds stubs ending in that kind (Merge is refused).
- *Corners and runs.* A path vertex is a corner when it turns by at least `CORNER_TURN_DEG` = 75° (all four of a rectangle) unless `Bend`. A corner takes `n·tan(θ/2)` of the centre line; the runs between corners (or path ends) share the repeats in proportion to their lengths (largest remainder, at least one each) and each run's Units are stretched to fill it exactly, so `BorderRun::stretch` may differ slightly per run (`BorderLayout::mean_stretch`). `FitPolicy::Spacer` keeps nominal Units only in the last run of an open path and leaves the remainder at its end; elsewhere the band must close and is stretched.
- *Scaffold (§6.12–6.13).* `BorderSource::layout(design) -> BorderLayout` lays the Units and Corner units out in one **strip** of `n` rows; a block's cell `(u, v)` is the strip cell `(x₀ + u, v)` and its edges the strip Pivots `local + (2·x₀, 0)`, so `EdgeRef::Pivot` Flips and `DartRef` Terminations address a Border like a Grid (no new `EdgeRef`/`Origin` variants). Consecutive blocks are joined row by row with one Cross edge at the later block's in-face Pivot `(2·x₀, 2r + 1)` (a closed path closes at `(0, 2r + 1)`); a Corner unit's in-face is its west side and its out-face its south side (right turn) or north side (left turn; its Breaks mirrored top to bottom), joined with strip row `r` ↔ column `n − 1 − r` resp. `r` so the rotation system stays planar. Vertex positions are the strip mapped along the path in doubled units (`BorderLayout::point`): runs by arc length with perpendicular cross-sections blended into the mitre near bend vertices, Corner units bilinearly onto the quadrilateral between the two runs' end cross-sections and the outer mitre point. A straight Border of `k` Units is the tiled `k·cols × n` Grid (equal fingerprints); a `Rectangle` of width `n` around a `p × q` outline with Plait corners and a 1-column plait Unit is the masked Grid frame and has `2·gcd(|p − q|, n)` Strands (tested for `n = 1…3`, `p, q ≤ 2n + 7`). `applicable_theorem` reports it for an unbroken Border (Unit without Breaks or Masks): `PlaitGcd` for a straight band with turned-back ends, `AnnulusGcd` (`gcd(2n, L)`) for a closed band without Corner units, `FrameGcd` for a rectangle with Plait corners whose opposite runs match. Breaks and Masks live in the Unit: `Source::check_pivot` and `check_cell` answer `Unsupported` for a Border.
- *Capsules (§6.13).* `Capsule { id, design: Box<Design>, ports: Vec<Port { name, at: DartRef }> }`, `CapsulePlacement { capsule: id, at: Placement { anchor, rotate, mirror }, port_map: BTreeMap<name, PortLink { to: DartRef, join: PortJoin::{Straight, Sealed} }> }`. **Decision:** the library is **inline in the Design** (`Design::capsule_library: Vec<Capsule>`, placements in `Design::capsules`), not a registry passed to `scaffold` — a Document is self-contained and the format stores the definitions with it; Pack-provided Capsules are a later resolver that fills the library. This release places **Grid** Capsules into **Grid** hosts (others: `Unsupported`); nested placements are refused. A placement maps Capsule doubled coordinates by mirror (`x → −x`), `rotate` quarter turns clockwise, then a translation putting the placed bounding box's top-left primary dot at `anchor` (even, even); placed edges are addressed by their **host** Pivots (overlap with the host or another placement is `InvalidSource`). A port is a stub of the Capsule's Open border; a link re-targets the host stub (or an earlier placement's) onto the Capsule cell: one edge in state Cross (straight) or Wall-along (sealed), addressed at the host stub's Pivot (the port's placed Pivot resolves to it too). Unmapped ports stay stubs (run-offs, §6.1 item 5). A mirrored placement reverses its vertices' rotation (the geometric mirror), so the left-hand over rule yields the **turned-over** weave; `CapsulePlacement::reversing()` / `Design::placements_reversing()` carry the §6.9 flag. The Capsule's Flips, Global flip and Terminations are placed with it (a Termination's hand swaps under a mirror). Crossed port links are not detected unless they make the rotation system non-planar (`NonPlanar` from the Euler check run after placement). New errors: `UnknownCapsule(id)`, `PortMismatch { capsule, port }`.
- *Terminations library.* `Point`, `Loop` and `Zoomorph` cut a corner into two ends (geom draws them differently). **`Merge { with }`** cuts the corners `at` and `with` and joins the four ends crosswise: the walk's successor is composed with an involution σ that swaps the half-pass `α` (corner `at`, leaving along its dart) with `β` (corner `with`, chosen from its two orientations so the two connectors — entry edge of one corner to exit edge of the other — are shorter) and their reverses; `Scaffold::walk_next_half_pass` follows it, `next_half_pass` stays natural, and `KnotBuilder` marks half-pass orientations (`h` and `σ(rev h)`) instead of corners. A Merge leaves no ends: merging two Strands' corners joins them, merging two open-border run-offs closes them; a corner takes part in one Merge only. `Scaffold::merges()`, `is_run_off(corner)` (open-border stubs, as opposed to Terminations of the Design and Border ends).
- *Parity rule.* An open Strand whose two ends are both Terminations (not run-offs) and an **odd** number of Passes apart makes the Validity `NonAlternatingOpen` — with `violations` possibly empty when no Crossing itself breaks alternation; `Knot::termination_parity()` lists them and `validity_facts` emits one `TerminationParity` per such Strand (run-off ends of open-border Grids are exempt, as before in the Validity). `move_termination_by_one_pass(design, knot, index, PassStep::{Forward, Back})` moves a Termination one Pass along its strand piece, and `fix_termination_parity(design, knot, strand)` is the canonical *Move Termination by one Pass* fix of 08 §5.3 (the app's sandbox has its own copy). Toggle prediction falls back to a re-weave when Merges exist.

**Implementation notes (M5-06, M5-07; 2026-10-27).**

- *Zoomorph references.* `TerminationKind::Zoomorph { glyph }` keeps one string, now read as a **glyph reference** `id[;mirror][;rotate=<degrees>]` (`knot.heads.hound;mirror`; parsed by `knotwork_geom::GlyphRef`, 02 §6.15 notes). Mirror and rotate need no new fields, so a Document with them is still format 1.0. Core only stores and traverses the Termination; geom fits the glyph (both ends of the cut get it).
- *Boundary-following shape fill* (§9's "later, a Free-graph constructor"; brief D12). `shape_fill(outline: &[[f64; 2]], spacing: f64, lattice: FillLattice::{Square, Hex}) -> Result<FreeSource, Error>` — pure, `no_std`, deterministic: (1) the outline (a simple polygon in mm, either orientation, a closing repeat dropped; self-crossings, fewer than three points or no area → `Error::InvalidSource`) is resampled at `round(L/s)` points evenly along its perimeter — the **pinned boundary ring**; (2) a square or triangular point lattice of pitch `s`, centred on the outline's box, keeps the points inside and at least `0.6·s` from the outline and the ring, each nudged by a deterministic `10⁻⁴·s` (no co-circular quadruples); (3) Bowyer–Watson Delaunay of all points (boundary first), triangles kept when their centroid and edge midpoints (pulled a hair inwards) lie inside the ring, and only the largest edge-connected group; (4) `Square` merges triangle pairs into strictly convex quads, longest shared edge first, never making a corner wider than ~160°; (5) every remaining edge becomes a `Cross` Free edge. A triangulation never crosses itself, so the Scaffold is planar (`check_invariants` empty), Alternating and closed by construction. More than `MAX_FILL_VERTICES` (5 000) → `Error::SizeLimit`. Positions are mm (a Free graph's unit), so a Style cell equal to `s` gives the default Width; the CLI writes it that way. Tests (`tests/shape_fill.rs`): circle, heart and L at 10 mm, both lattices — no crossing edges, invariants, Alternating, closed Strands, determinism, ≥ 90 % of the ring joined, and refusals.

### 6.14 Stable Strand identity

StrandId is assigned in canonical order (lowest `EdgeKey` of the Strand's Crossings, then route direction with the smaller first dart). Across an edit, `strand_identity_match(old, new)` pairs Strands greedily by the length of their **maximal shared subsequence of CrossingIds** (Crossings keep their EdgeKey across Grid edits because the Scaffold is rebuilt with the same keys for unchanged edges), tie-breaking by route length then lowest CrossingId. The `fingerprint` is a 64-bit hash of the canonical Crossing sequence (rotated to its lexicographically smallest rotation; direction chosen to minimise) and is what `strand_overrides` and the Document key on (format spec §4).

### 6.15 Complexity and incremental build

Targets (TR-12, I4): `scaffold + weave` on a 1000×1000 Grid in < 1 s native (≈ 2·10⁶ darts, O(E)); `toggle_break` on 20×20 in < 1 ms; `KnotBuilder::step(budget)` visits at most `budget` darts per call and yields a `Progress { done, total }`. Memory: Scaffold ≈ 64 bytes per dart. Re-tracing after an edit is incremental only through `toggle_break`; a full `weave` is O(E) and is the fallback.

## 7. Implementation decisions

- `#![no_std]` with `extern crate alloc`; `std` feature only adds `std::error::Error` impls. No `f64` beyond the Free-graph rotation sort, which uses `libm`.
- Half-edge ("dart") representation with `twin` and `next_ccw`; `next_cw` derived. Faces computed lazily and cached in the Scaffold.
- The Scaffold of a Grid reuses `EdgeKey`s for unchanged Pivots across rebuilds (keys derived from Pivot coordinates through a stable allocator) so Crossing identity survives edits.
- `Design` is the only mutable type; `Scaffold` and `Knot` are immutable and cheap to share (`Arc`).
- Union-find over (dart, side) states is built during `weave` and kept in the Knot (private) for `toggle_break`.
- All maps/sets that influence output are `BTreeMap`/`BTreeSet`/`IndexMap`; no `HashMap` iteration reaches outputs (TR-24).
- `rand` is not a dependency; only `rand_core` + `rand_chacha`. The public API takes `&mut ChaCha8Rng` for `random` and `impl RngCore` elsewhere.
- Errors are a single `Error` enum per crate; validation-type results (`Validity`, `ToggleEffect`) are values, never errors.
- `pub` surface: the types in §4, functions in §5, the `Lattice` and `SourceBuilder` traits. Dart/face internals are `pub(crate)` with read-only accessors for geom (`darts_of_vertex`, `edge_endpoints`, `strand_route`).
- `serde` derives on Design/Source types only; Scaffold and Knot are never serialised (re-derived).

## 8. Testing decisions (seam S1)

Tests assert external behaviour of `Design → Knot` and the operations; no test inspects darts except `check_invariants`.

**Fixtures** (`docs/spec/fixtures/<format_version>/<name>/fixture.knot`, 09 §2; shared with S2–S4): `plait-2x3` (1 strand, 7 crossings, 7₄), `solomon-2x2` (2 strands, 4 crossings), `frame-8x8-n2` (frame width 2 → 4 strands), `annulus-1x3-trefoil` (1 strand), `annulus-1.5x3-borromean` (3 strands), `free-triangle-trefoil` (Free graph triangle → trefoil), `masked-L-6x6`, `open-border-4x4`, `with-terminations-pair`, `flip-one-crossing`, `random-seed-42-12x8` (the named determinism fixture of 09 §2 and 06 §8, in addition to seeds 0..32 below).

**Property tests** (`proptest`, generators for `cols, rows ∈ 1..=24`, random Break maps respecting masks, random Free planar graphs via Delaunay-free grid perturbation):
- Plait strand count `== gcd(cols, rows)`; frame and L-shape formulas; annulus `gcd(2p, q)` incl. half-integer.
- Crossings `== 2pq − p − q − #breaks`.
- Every closed Knot under Plain weave with no Flips is `Alternating`.
- Grid parity shortcut `==` face-colouring sign at every Crossing (oracle).
- `toggle_break` prediction `==` count difference from a full re-weave (oracle); on type-0-only Grids `|delta| == 1` always; parity law holds.
- `strand_identity_match` is a bijection on unchanged Strands after a toggle.
- `apply_symmetric` then `weave`: the Break set is invariant under the op; for mirrors the Knot's Crossing signs equal the mirrored Knot's signs *inverted* (turned-over statement); for rotations equal.
- `random(seed)` twice → identical Design. CI compares the seed-42 Document across Linux, macOS and Windows (09 §5).
- Filters: no tail/donut/twist/sink/ladder configuration survives when enabled (checker implemented independently of the generator).
- `KnotBuilder::step` result `==` `weave` result for all fixtures and random Designs.
- `check_invariants` empty for every generated Scaffold; Euler check on the shadow.
- Enumeration sanity: all 3×2 type-1 Break sets → 128 Designs; counting dihedral classes gives 48 (A&T).

**Golden tests** (`insta`): Strand routes (as Crossing sequences) and Validity for each fixture.

## 9. Out of scope

Coordinates in mm, curves, ribbons, cusps (02-geom); SVG/PNG (03-render); presets, validation of material rules, print/stencil/laser (04-fab); JSON schema, Compact code *text*, importers (05-format); file I/O (06); UI (07); knot invariants beyond PD code export; twill assignment heuristics (later). (Boundary-following shape fill, once listed here, is `shape_fill` since M5-07; §6.13 notes.)

## 10. Open questions

1. **Open-border stubs vs "no edge".** Proposed: stubs with `Point` Terminations (keeps one traversal; Knot reports `Open`). Alternative: omit the stub and mark the perimeter dart as open — simpler Scaffold, but geom then needs a special case.
2. **Twill in M0?** Proposed: no; `WeaveMode::Twill` is parsed and rejected with `Unsupported` until M4.
3. **Fingerprint hash.** Proposed: FNV-1a 64 over the canonical Crossing sequence of `EdgeKey` *origins* (Pivot coordinates for Grids) so fingerprints survive a re-open; alternative: SipHash with a fixed key.
4. ~~**Torus with odd dimensions.** Proposed: allowed, reported `NonAlternating` at the seam (test), rather than rejected.~~ **Resolved 2026-10-26 (M3-03):** allowed, and it alternates — the over/under rule is local to the rotation system and a torus is orientable, so no seam violation exists (§6.11 implementation notes; tested for all sides 1 … 7).
5. **Default `wall_len`** in random generation: proposed `1..=3` (celtic-knot-maker); A&T single-Pivot Breaks would be `1..=1`.
6. **Symmetric join pass count.** Proposed 4 (celtic-knot-maker); make it a `JoinPolicy` field.
7. **Maximum Grid size.** Proposed 1024×1024 (`Error::SizeLimit`) to bound memory in the browser.
8. ~~Half-integer rows?~~ **Decided 2026-10-24 (from 08 Q5):** `GridSource.rows: Half`, see §6.1 item 8; `cols` stays `u32`.
