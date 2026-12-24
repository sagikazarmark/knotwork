# 08 — Analysis and education (across core / geom / fab / format / app)

Status: v1.0. Binding context: `CONTEXT.md` (terms), `00-architecture.md` (pipeline, seams, conventions), `01-core.md` §4–§6 (Explain, Validity, counts, theorems, over/under, symmetry statement), `02-geom.md` §6.13 (construction-sheet geometry), `docs/archive/requirements/brief.md` FR-50…FR-54, FR-35, UC-17, and the teacher–illuminator persona §5, §8. Research citations: `celtic-knots.md` §3.1, §3.8, §4; `ornament-layouts-symmetry.md` §2.2, §4.5, §6; `literature-supplement.md` §2.2, §4. This spec is cross-cutting: it owns *content and behaviour*; the crate that implements each piece is named in §6.

## 1. Problem statement

**Release update (2026-12-20):** the editor offers English only, including
worksheets. The [worksheet CLI](../reference/cli.md#knotwork-worksheet) accepts
the other six draft translations for review. Worksheet text uses an embedded
[subset font](../adr/0011-pdf-typeface.md).

The maths of knotwork is small, exact and teachable — `gcd(p, q)` strands for a plait, one crossing per interior cell side, over/under forced by a chequerboard, every Break changing the strand count by exactly one — yet no existing tool states it. Generators print a number; books print a method; neither says *why*. A teacher in a Welsh-medium school wants pupils to predict a strand count, place a Break, see the prediction fail by one and understand the rule; she wants a dot-grid worksheet at a true 10 mm pitch with an answer key, in Welsh and English, without accounts or network calls on a 4 GB Chromebook; she wants to replay a Lindisfarne panel step by step with a citation beside it. An adult learner wants to know what "p × q" means when one book counts dots, another cords and a third cells. A carver wants the construction lines Bain drew, printable at any step. None of this is topology or geometry work — it is the explanation layer over both, and it has to say the same thing in the Counts panel, on the construction sheet and on the worksheet (FR-50).

## 2. Solution

Explanation is **data derived from the Knot, never prose written against a picture**. `knotwork-core` emits structured `Fact`s (theorem instances with their parameters, the reason a Pass is over, what a Break did, why Validity is what it is). Every Fact has one Fluent message id with English and Welsh templates; UI panels, construction-sheet captions and worksheet answer keys render the *same* Facts through the *same* messages, so the gcd convention (**p × q counted in cells**) cannot drift. On top of Facts sit four data-driven education objects stored in Pattern packs by `knotwork-format`: **LessonFlow** (a sequence of steps with locked Templates, predict-then-reveal prompts and local checkpoints), **WorksheetSpec** (dot grid at a mm pitch, Bain steps 1–n pre-drawn, three differentiation levels, answer key, 10 mm check bar, produced as a `Purpose::Print` Artifact by `knotwork-fab`), **ExerciseTemplate** (Mercat-style graphs with hidden answers and hints) and **CorpusEntry** (historical reconstructions as grid files with citation and licence note, never photographs). `knotwork-geom` exposes Bain's eight steps as layers so the app can play construction forward, pause, step back and print at any step. Symmetry classification and knot-invariant export are specified as later work with their data shapes fixed now.

## 3. User stories

1. As a teacher, I want the Counts panel to show "5 × 7 cells → gcd(5, 7) = 1 strand" with the formula and its inputs, so that the number is a lesson, not a readout.
2. As a teacher, I want the same wording on the construction sheet and the worksheet answer key, so that pupils meet one convention.
3. As a pupil, I want to hover a Break and read "this Break joined two Strands into one (−1)", so that I see cause and effect.
4. As a pupil, I want to click a Crossing and read why that Pass is over, so that over/under stops being magic.
5. As a teacher, I want a deliberately flipped Crossing to be allowed and the Validity panel to say which crossings break alternation and why, so that errors are teachable (error sandbox).
6. As a teacher, I want the parity rule (`#strands ≡ gcd + #breaks mod 2`) shown with a tick or cross after each edit, so that pupils can check their own work.
7. As an adult learner, I want to play Bain's eight steps as an animation over the construction sheet, pause, step back and print at any step, so that I can follow the method by hand.
8. As an illuminator, I want the construction layers at a settable light grey with finals in black on the printed step, so that a traced sheet reads correctly.
9. As a teacher, I want a worksheet with a dot grid at 10 mm pitch on A4, so that pupils draw at a size that fits their hands.
10. As a teacher, I want three differentiation levels of the same worksheet, so that one lesson serves a mixed-ability class.
11. As a teacher, I want the answer key on a separate page, so that I can print the set and withhold the answers.
12. As a Welsh-medium teacher, I want Welsh headers and prompts (with English as an option), so that the worksheet meets the curriculum's language requirement.
13. As a teacher, I want a 10 mm check bar printed on every worksheet, so that a mis-scaled print is caught at a glance.
14. As a teacher on a US exchange, I want Letter paper, so that the layout fits the printer.
15. As a teacher, I want a six-step lesson flow (plait → gcd → breaks → symmetry → single strand → history) I can run from one URL, so that I don't have to build the lesson myself.
16. As a pupil, I want to type my prediction before the reveal, so that I commit to an answer.
17. As a pupil, I want the reveal to colour each Strand with a colour-blind-safe palette, so that I can count them.
18. As a teacher, I want checkpoints saved on the device only, so that pupils can resume without accounts or any data leaving the room.
19. As a self-learner, I want Mercat's exercises as Templates with hidden answers and hints, so that I can practise the graph method.
20. As a self-learner, I want "Check" to compare my strand count, crossing count or whole knot with the answer, so that I know when I'm done.
21. As an adult learner, I want a historical corpus — Kells, Durrow, Lindisfarne, Lichfield, Nevern, Carew, Penmon, Margam, Pictish stones — each a reconstructed grid file with a citation, so that I learn from real objects.
22. As a museum educator, I want every corpus entry to carry a licence note explaining that it is a reconstruction and not an image of the object, so that I can use it without rights anxiety.
23. As a designer, I want Allen's eight elementary knots as Templates with their break recipes, so that authentic border units are a click away.
24. As a learner, I want to resume a lesson on this device.
25. As a pupil, I want to share a Grid as a Compact code without an account.
26. As a pupil using a screen reader, I want every Fact to be readable text and every worksheet figure to carry a description, so that the lesson is not visual-only.
27. As a SENCo, I want a dyslexia preset (sans-serif, off-white, left-aligned, 1.5 spacing) that also applies to printed worksheets, so that materials are consistent.
28. As a teacher, I want plain-language wording by default and a "show the maths" toggle that adds formulas and sources, so that the panel suits both Year 5 and A-level.
29. As a researcher, I want the frieze group of a Border's break set and the dihedral class of a panel reported, so that I can classify designs the way Cromwell and Antonsen & Taalman do (later).
30. As an analyst, I want a PD code with a SageMath snippet exported from a closed Knot, so that I can identify it (later).
31. As a developer, I want Facts to be plain serde values with stable ids, so that a web front-end can render them without the Rust UI.
32. As a translator, I want every education string in one Fluent resource per language with plural selectors, so that Welsh plurals are correct.

## 4. Content and data model

Rust-flavoured pseudocode. All types derive `Clone, Debug, PartialEq, Serialize, Deserialize`. Fluent ids are the public contract between core/fab and the app; parameters are passed as Fluent arguments with the names shown.

### 4.1 Fact catalogue

`knotwork-core` emits `Explain { facts: Vec<Fact> }` (01-core §4). This spec fixes the full variant set; 01's sketch (`StrandCountTheorem, PassOverBecause, BreakEffect, Parity, ValidityReason`) is a subset. Each Fact has a `kind: FactKind` and a `detail: Option<FactDetail>` (formula string + source citation) rendered only when "show the maths" is on. English templates are normative; Welsh (`cy`) templates are translations of the same ids.

| Variant | Fluent id | English template | Parameters |
|---|---|---|---|
| `GridSize` | `fact-grid-size` | `{ $cols } × { $rows } cells ({ $cols } columns, { $rows } rows): { $primary } primary dots, { $secondary } secondary dots, { $pivots } pivots.` | `cols, rows: u32; primary = (cols+1)(rows+1); secondary = cols·rows; pivots = 2·cols·rows − cols − rows` |
| `StrandCountTheorem { theorem: PlaitGcd }` | `fact-strands-plait` | `A plait of { $p } × { $q } cells has gcd({ $p }, { $q }) = { $value } { $value -> [one] strand *[other] strands }.` | `p = cols, q = rows, value` |
| `StrandCountTheorem { theorem: AnnulusGcd }` | `fact-strands-annulus` | `A ring of { $p } rings × { $q } sectors has gcd(2·{ $p }, { $q }) = gcd({ $twop }, { $q }) = { $value } strands.` | `p: Half (shown "1½"), q, twop = 2p, value` |
| `StrandCountTheorem { theorem: FrameGcd }` | `fact-strands-frame` / `fact-strands-frame-half` | `A frame of { $p } × { $q } cells, width { $n }, has 2·gcd(\|{ $p } − { $q }\|, { $n }) = { $value } strands.` / `… gcd(\|{ $p } − { $q }\|, 2·{ $n }) = { $value } …` | `p, q, n: Half, value` |
| `StrandCountTheorem { theorem: LShapeGcd }` | `fact-strands-lshape` | `An L-shape { $p } × { $q } cells, width { $n }, has gcd(\|{ $p } − { $q }\|, { $n }) = { $value } strands.` | `p, q, n, value` |
| `StrandCountTheorem { theorem: TriangleCount }` | `fact-strands-triangle` | `A triangle with { $p } vertices per side has ⌊({ $p } + 1)/2⌋ = { $value } strands.` | `p, value` |
| `StrandCountObserved` | `fact-strands-observed` | `This knot has { $value } { $value -> [one] strand *[other] strands }. Without its { $breaks } Breaks the plait would have { $plait }.` | `value, breaks, plait: Option<u32>` (second sentence omitted when `plait` is `None`) |
| `CrossingCount` | `fact-crossings` | `Crossings: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.` | `p, q, breaks, value` (Grid only; other Sources emit `fact-crossings-observed` = `Crossings: { $value }.`) |
| `RegionCount` | `fact-regions` | `Regions: { $value } — { $at_centres } around cell centres and { $at_corners } around corner dots. They two-colour like a chequerboard.` | `value, at_centres, at_corners` |
| `Parity { applies: true }` | `fact-parity-holds` | `Parity check: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds -> [true] ✓ *[false] ✗ }. Every Break here changes the strand count by exactly one.` | `strands, gcd, breaks, holds` |
| `Parity { applies: false }` | `fact-parity-na` | `The parity rule does not apply: some Breaks run along their edge (Wall-along), so a toggle may leave the count unchanged.` | — |
| `MaxStrands` | `fact-max-strands` | `The most Strands a { $p } × { $q } grid can have is { $p }·{ $q } = { $value }: one ring in every cell.` | `p, q, value` |
| `MonolinearBudget` | `fact-monolinear-budget` | `To reach a single Strand from gcd = { $k } you need at least { $min } Breaks and never more than { $max }.` | `k, min = k−1, max = 2pq−p−q` |
| `AlternationTheorem` | `fact-alternation-theorem` | `Every closed knot made of crossings alone alternates: each over Pass is chosen locally from the chequerboard, so nothing global can go wrong.` | — |
| `PassOverBecause { grid: Some }` | `fact-pass-over-grid` | `This Pivot is in { $parity -> [even] an even *[odd] an odd } column, so the { $diag } Pass is over.` | `parity, diag: "\\" \| "/"` |
| `PassOverBecause { grid: None }` | `fact-pass-over-region` | `This Pass is over because the Region on its left is shaded.` | `crossing, strand` |
| `PassOverBecause` + `global_flip` | `fact-pass-over-global-flip` | `Global flip is on, so the rule above is inverted everywhere.` | — (appended) |
| `PassFlipped` | `fact-pass-flipped` | `This Crossing carries a Flip, so its over Pass is the opposite of the rule.` | `crossing` |
| `BreakMapping` | `fact-break-mapping` | `A { $break } Break here becomes { $state } because the edge it sits on runs { $edge_dir }.` | `break: Horizontal\|Vertical; state: Wall-along\|Wall-across; edge_dir: horizontally\|vertically` |
| `BreakEffect { delta: −1 }` | `fact-break-merge` | `This Break joined two Strands into one (−1).` | `pivot, merged: (StrandId, StrandId)` |
| `BreakEffect { delta: +1 }` | `fact-break-split` | `This Break split one Strand into two (+1).` | `pivot, split: StrandId` |
| `BreakEffect { delta: 0 }` | `fact-break-none` | `This Break re-routed a Strand without changing the count (0).` | `pivot` |
| `BreakPrediction` | `fact-break-predict` | `A { $break } Break here would { $delta -> [-1] join two Strands [1] split a Strand *[0] leave the count unchanged }.` | `pivot, break, delta` |
| `ValidityReason { Alternating }` | `fact-validity-alternating` | `Alternating: every Strand goes over, under, over, under all the way round.` | — |
| `ValidityReason { Flip }` | `fact-validity-flip` | `Non-alternating: { $count } { $count -> [one] Crossing carries *[other] Crossings carry } a Flip, so a Strand passes over twice (or under twice) there.` | `count, crossings: Vec<CrossingId>` |
| `ValidityReason { FreeWeave }` | `fact-validity-free` | `Non-alternating: the weave is set by hand at { $count } crossings.` | `count, crossings` |
| `ValidityReason { Open }` | `fact-validity-open` | `Open: { $count } { $count -> [one] Strand ends *[other] Strands end } at Terminations instead of closing.` | `count, strands` |
| `TerminationParity` | `fact-validity-termination-parity` | `Strand { $strand }'s two ends are { $passes } Passes apart — an odd number — so it cannot alternate. Move one end by one Pass.` | `strand, passes` |
| `ValidityReason { Seam }` | `fact-validity-seam` | `Non-alternating at the seam: a torus with an odd side cannot be two-coloured.` | `crossings` |
| `SymmetryStatement { reversing: true }` | `fact-symmetry-reversing` | `Mirror symmetry copies the Breaks, but the weave comes out turned over, not mirrored. Use Global flip for the other handedness.` | `op` |
| `SymmetryStatement { reversing: false }` | `fact-symmetry-preserving` | `Rotation and translation copy both the Breaks and the weave exactly.` | `op` |
| `KnownKnot` | `fact-known-knot` | `This is { $name }.` | `name ∈ { Solomon's knot, trefoil, Borromean rings, 7₄ }` (lookup on fixture-sized cases only; see §9) |
| `StrandDetail` | `fact-strand-detail` | `Strand { $index }: { $passes } Passes ({ $over } over, { $under } under), { $closed -> [true] closed *[false] open }.` | `index, passes, over, under, closed` |

Rules: `Explain` is deterministic and ordered (§5.2); every Fact's parameters are integers, `Half`, ids or enums — never pre-formatted strings — so translations control number formatting; `detail.source` is one of a fixed `Source` enum (`FisherMellor2004 { theorem }`, `GrossTucker { item }`, `Jablan2001`, `Mercat`, `Bain1951`, `Allen1904 { page }`, `Derived`) rendered by `source-*` messages.

**Implementation notes (M1, 2026-10-26).** `knotwork-core`'s `explain.rs` implements the catalogue with these differences (the Fluent ids are exactly the table's):

- *Variant names.* `PassOverBecause { grid: Some | None }` is two variants, `PassOverGrid { crossing, even: bool, diag: Diagonal::{Backslash, Slash} }` and `PassOverRegion { crossing, strand }`, plus `PassOverGlobalFlip`; `ValidityReason { … }` is four variants, `ValidityAlternating`, `ValidityFlip { crossings }`, `ValidityFree { crossings }`, `ValidityOpen { strands }` (the `count` argument is the list length); `TerminationParity { strand, passes }`; `CrossingCountObserved { value }` is its own variant; `StrandDetail` carries the `strand` id. `BreakEffect` carries only `{ pivot, delta }` (no merged/split Strand ids); `BreakMapping` carries `{ pivot, brk, state, edge_horizontal: bool }`. There is no `kind: FactKind` field — `Fact::id()` gives the Fluent id and `Fact::detail()` the `FactDetail { formula, source }`; the citation enum is named `Citation` and has no `Allen1904` yet.
- *Not emitted yet.* `fact-strands-frame-half` (Grid Masks give integer frame widths only). `fact-validity-seam` is never emitted: a torus of any size alternates (01 §6.11 implementation notes, Q4 resolved), so there is no seam reason to report.
- *Polar and lattice (M3-02, M3-03, M3-13; 2026-10-26).* `fact-strands-annulus` is emitted for an unbroken, unmasked Polar annulus or disc and for an unbroken cylinder; because `Fact::StrandCountTheorem.p` is a `u32`, the exact ring count (possibly `1½`; a disc of `r` rings counts as `r − ½`) is in `n: Some(Half)`, `p` is its whole part and `q` the sector count — a UI must take `twop` from `n` (`2·n`), not from `2·p`. `fact-strands-triangle` is emitted for an unbroken triangle of the triangular lattice (`p = q = side`). `known_knot` now computes Crossing signs combinatorially (from the two Passes' hands and entering darts), so the Borromean rings are recognised on every Source (`annulus-1.5x3-borromean`).
- *Theorem hypotheses* (`applicable_theorem(design)`): a Grid with integer rows, Closed border, no Flips, no Terminations and **no active Breaks**; then `PlaitGcd` with no Masks; `FrameGcd` when the Masks are exactly the centred `(p − 2n) × (q − 2n)` hole (`n ≥ 1`); `LShapeGcd` when they are exactly one corner block leaving two arms of width `n`. `CrossingCount` and `Parity` (and `MaxStrands`, `MonolinearBudget`) need the plain unmasked Grid; Parity `applies` iff every Break maps to Wall-across. "Breaks" counts **active** Breaks only (01 §6.1 item 6).
- *Regions.* `RegionCount.at_centres` counts vertex Regions (one per Scaffold vertex = cell centre) and `at_corners` face Regions (01 §6.5); the "show the maths" formula is `regions = crossings + 2` for a connected closed diagram (derived).
- *Known knots* (`known_knot(knot, design)`, §9 Q9 as proposed): only for **Alternating** Knots whose diagram is **reduced** — the Tait graph (Wall-along edges contracted, Wall-across edges deleted) has no loop and no bridge (Tarjan) among its crossing edges, i.e. no nugatory Crossing. Then by (Strands, Crossings): (1, 3) trefoil; (2, 4) Solomon's knot; (1, 7) 7₄ only for the 2×3 or 3×2 Plait; (3, 6) the Borromean rings only when all three pairwise **linking numbers are zero** (crossing signs from the Pass directions). Anything else says nothing.
- *Context order* of `Knot::explain` (§5.2 item 1): `GridSize`, theorem or `StrandCountObserved`, `CrossingCount` or `CrossingCountObserved`, `RegionCount`, `Parity`, the validity facts, `KnownKnot`, `AlternationTheorem` (when Alternating), `MaxStrands`, `MonolinearBudget`. The app adds `SymmetryStatement` (`symmetry_fact(op)`) while a toggle is on and filters "show the maths" facts; hover facts come from `Knot::explain_pass`, `explain_break(design, knot, pivot)` and `Knot::explain_strand`.
- *Languages.* `fact-*` messages are reviewed in English. Six other translations are drafts (07 §9.5). Welsh plural selectors exercise the six CLDR categories.

### 4.2 LessonFlow

```rust
pub struct LessonFlow {
    pub id: FlowId,                        // e.g. "default-six-step"
    pub title_id: MsgId,
    pub curriculum_tags: Vec<String>,      // free text, e.g. "CfW numeracy: number", "CfW DCF: producing"
    pub steps: Vec<LessonStep>,
}
pub struct LessonStep {
    pub title_id: MsgId,
    pub instruction_id: MsgId,
    pub design_template: TemplateRef,      // a Template id in the bundled catalogue or the same Pattern pack
    pub locked: bool,                      // true = pupil may not change grid size/Source; Breaks still editable unless `lock_breaks`
    pub lock_breaks: bool,
    pub predict: Option<Prediction>,
    pub reveal: RevealKind,
    pub facts_shown: Vec<FactKind>,        // which Explain facts the step surfaces; empty = default ordering
    pub checkpoint: bool,                  // true = progress saved on completing this step
}
pub struct Prediction { pub ask_id: MsgId, pub answer_from: AnswerSource, pub tolerance: u32 /* 0 for exact */ }
pub enum AnswerSource { StrandCount, CrossingCount, RegionCount, BreakDelta { pivot: Pivot, to: Break }, Validity, Gcd { p: u32, q: u32 } }
pub enum RevealKind { ColourStrands, HighlightCrossings, AnimateConstruction { upto: u8 }, ShowFacts, ShowCorpusEntry(CorpusId), None }
pub struct Checkpoint { pub flow: FlowId, pub step: u32, pub predictions: Vec<(u32, i64, bool)> /* step, answer, correct */, pub saved_at_local: u64 }
```

### 4.3 WorksheetSpec

```rust
pub struct WorksheetSpec {
    pub paper: Paper,                      // A4 | Letter
    pub pitch_mm: f64,                     // dot pitch = cell size; 5.0 ..= 25.0, default 10.0
    pub cols: u32, pub rows: u32,          // ≥ 1; the grid printed on the sheet
    pub design: Option<DesignRef>,         // Grid Design whose Breaks are drawn at L3; None = plait
    pub steps_shown: u8,                   // 0 ..= 8, Bain steps pre-drawn (§5.4); clamped by level
    pub level: Level,                      // L1 | L2 | L3 (§5.5)
    pub lang: Vec<Lang>,                   // [en] | [cy] | [cy, en] (first = primary; both printed when two)
    pub answer_key: bool,                  // adds a separate page
    pub check_bar: bool,                   // default true; 10 mm bar in the footer
    pub header: WorksheetHeader,           // title_id override, class/name/date fields on/off
    pub a11y: A11yPreset,                  // Default | Dyslexia (font, background, spacing; §5.5)
    pub construction_grey_k: f64,          // 0.15 default; passed to Style
}
pub enum Level { L1, L2, L3 }
pub enum Paper { A4, Letter }
```

### 4.4 ExerciseTemplate

```rust
pub struct ExerciseTemplate {
    pub id: ExerciseId,
    pub title_id: MsgId, pub prompt_id: MsgId,
    pub design: Design,                    // the starting Source (often Free graph, Breaks/states to be filled by the learner)
    pub answer: HiddenAnswer,              // stored, never rendered until Check/Reveal
    pub hint_ids: Vec<MsgId>,              // revealed one at a time
    pub source: Source,                    // e.g. Mercat { page: "Exercises" } — attribution text comes from `source-*`
    pub licence_note: String,
}
pub enum HiddenAnswer { StrandCount(u32), CrossingCount(u32), Design(Design), FingerprintSet(BTreeSet<StrandFingerprint>) }
```

### 4.5 CorpusEntry

```rust
pub struct CorpusEntry {
    pub id: CorpusId,                      // "kells-f-33r-panel-3" style: object-locator-element
    pub title: LocalisedText,              // en + cy
    pub place: String, pub region: Region, // Irish | Northumbrian | Welsh | Pictish | Scottish | Other
    pub date_range: (i32, i32),            // years CE, inclusive, as catalogued
    pub object: ObjectKind,                // ManuscriptFolio { shelfmark, folio } | Stone { catalogue_no } | Metalwork { museum_no }
    pub citation: Citation,               // author, title, year, locator; non-empty — validated
    pub image_licence_note: String,        // mandatory; states that no image is included and where a licensed one may be seen
    pub reconstruction_notes: String,      // what was simplified, what is uncertain
    pub reconstruction_confidence: Confidence, // Exact | Close | Schematic
    pub design: Design,                    // the grid file (Grid, Polar or Free Source)
    pub tags: Vec<String>,
}
```

### 4.6 SymmetryReport (M5-09)

```rust
pub struct SymmetryReport {
    pub break_set: DihedralClass,          // subgroup of D4 (square) or D2 (rectangle) fixing the Break set: Trivial | MirrorH | MirrorV | MirrorHV | Rot2 | Rot4 | Diag | Full
    pub knot: WeaveSymmetry,               // per op: Exact (rotations/translations) | TurnedOver (mirrors/glides) — 01-core §6.9
    pub frieze: Option<FriezeClass>,       // Border Sources: one of the 7 one-sided frieze groups of the Break set; two-sided (Cromwell's 10) later
}
```

**Implementation notes (M5-09, 2026-10-26).** `knotwork_core::classify_symmetry(design) -> SymmetryReport { break_set: Option<DihedralClass>, ops: Vec<PanelOp>, knot: Vec<OpSymmetry { op, weave }>, frieze: Option<Frieze { class, period_cells }> }` (`symmetry_report.rs`), shown by `knotwork analyze --symmetry`. *Grids:* each of the seven non-identity elements of D4 about the panel centre (`rot90`, `rot180`, `rot270`, `mirror_h`, `mirror_v`, `mirror_diag`, `mirror_anti_diag`; the quarter-turns and diagonals only on square Grids, only `mirror_h` on a half-row strip) is tested directly: it must map Masks onto Masks, open sides onto open sides and every effective Break (inactive ones next to a Mask count as none) onto the same Break, Horizontal ↔ Vertical where it turns the grid. `Diag` covers one diagonal or both (with the half-turn); `ops` lists the exact subgroup. A plait has the full group of its rectangle: `Full` when square, `MirrorHV` otherwise; `mirror-4x4` is `MirrorH`. *Weave* per element: `Exact` for rotations, `TurnedOver` for mirrors (01 §6.9), `Broken` when the per-Crossing Flips are not invariant, `Unchecked` with Terminations or a twill weave (their images are not computed). *Friezes:* a Border's Unit Break set (and Masks) on the infinite strip — the joints between repeats carry no Break — gives the shortest whole-cell period `T`; then mirrors across the band, the mirror along it, the glide (along-mirror with `T/2`, only when `T/2` keeps Pivot parity) and half-turns name one of the seven one-sided groups (`p1` hop … `p2mm` spinning jump); each is hit by a constructed Unit in `crates/core/tests/symmetry_report.rs`. Polar, lattice and Free Sources report nothing; the two-sided (Cromwell) classification of the knot stays out of scope (§8).

## 5. Behaviour specifications

### 5.1 Counts panel and the gcd convention

**Convention (FR-50).** `p × q` always means **cols × rows in cells** — the Fisher & Mellor and Gross & Tucker convention (`celtic-knots.md` §3.8c; `literature-supplement.md` §2.2). Derived quantities are shown with their own names so the three book conventions can be reconciled: *primary dots* `(p+1)(q+1)`; *cords* (Allen) or *strings* (Cromwell; F&M's second proof) — the strand segments crossing a transverse section, `2·rows` across a vertical cut and `2·cols` across a horizontal one. The panel never labels a grid by dots or cords. One function, `format_counts(&Explain, lang) -> Vec<Line>`, produces the panel text, the construction-sheet caption (02-geom §6.13) and the worksheet answer key (§5.5); nothing else formats these numbers.

**Layout.** Header `fact-grid-size`; then one row each for Strands, Crossings, Regions, Breaks, Validity; then a *formula block* whose content depends on the Design:

| Design | Formula block (English) |
|---|---|
| Plait (Grid, Closed, no Breaks, no Masks) | `gcd(5, 7) = 1` → `fact-strands-plait`; `fact-crossings` with `breaks = 0` |
| Broken Grid, no Masks | `fact-strands-observed` with `plait = gcd(p,q)`; `fact-crossings`; `fact-parity-holds` or `fact-parity-na` |
| Annulus (Polar or Wrapped strip), no Breaks | `fact-strands-annulus` with `p` shown as `1½` when half-integer |
| Frame (Grid + rectangular Mask of constant width `n`) | `fact-strands-frame` / `-half` |
| L-shape | `fact-strands-lshape` |
| Triangular lattice, unbroken | `fact-strands-triangle` |
| Any other Source, or theorem hypothesis not met | `fact-strands-observed` with `plait = None`, `fact-crossings-observed` |

Theorem rows appear **only when their hypothesis is met** (core checks: Closed border, no Masks, no Flips, exact Mask shape for frame/L). When a theorem applies and the observed count disagrees, the panel shows both and the test suite fails (this is seam S1's invariant surfacing in the UI; it must never be reachable in release). "Show the maths" adds `detail.formula` and `source-*` lines under each row.

### 5.2 Explain panel

The panel renders `Knot::explain(design)` as Fact cards in a fixed order:

1. **Context** (no selection): `GridSize`, the applicable `StrandCountTheorem` or `StrandCountObserved`, `CrossingCount`, `RegionCount`, `Parity`, `ValidityReason`, `SymmetryStatement` (only while a symmetry op is active), `KnownKnot` when matched; `MaxStrands` and `MonolinearBudget` only with "show the maths".
2. **Crossing hovered/selected** prepends: on a Grid `fact-pass-over-grid` with `fact-pass-over-region` as its "because" line (shortcut first, true reason second — they agree by the oracle in 01-core §6.4); elsewhere `fact-pass-over-region` alone; then `fact-pass-over-global-flip` and `fact-pass-flipped` when applicable.
3. **Pivot with a Break hovered** prepends `BreakMapping` and `BreakEffect`, the latter from the `ToggleEffect` recorded in the undo stack when the Break was placed this session; for Breaks loaded from file the app computes `toggle_break(pivot, Break::None)` and phrases it as removal ("Removing this Break would join two Strands").
4. **Empty Pivot hovered** prepends two `BreakPrediction` lines, one per orientation (`toggle_break`, ≤ 1 ms on 20×20).
5. **Strand selected** prepends `StrandDetail`.

Default wording is plain language; "show the maths" adds formula and source. Facts are announced through a polite live region when the hovered/selected element changes (07-app owns the component; this spec owns the text).

### 5.3 Validity explanation

The Validity badge (`Alternating` / `Non-alternating` / `Open` / `Non-alternating, open`) is followed by its reason Facts, in this order: `fact-validity-alternating` or one or more of `fact-validity-flip`, `fact-validity-free`, `fact-validity-seam`; then `fact-validity-open` and one `fact-validity-termination-parity` per offending Strand. Each violating Crossing or Strand is a chip; activating a chip selects it in the canvas and scrolls the Explain panel to its card. Offered fixes, each a normal undoable edit: *Remove Flip* (per crossing or all), *Move Termination by one Pass* (per Strand; re-pairs ends to even parity), *Make weave Plain*. Global flip is **not** offered as a fix (it inverts everything and cannot restore alternation); the panel says so if the user asks via the "why not Global flip?" disclosure (`validity-why-not-global-flip`).

### 5.4 Construction playback

Bain's eight steps (`celtic-knots.md` §3.1) map onto geom's construction layers (02-geom §6.13):

| Step | Title id | What is drawn | Layers on |
|---|---|---|---|
| 1 | `construction-step-1` Dots | primary and secondary dots | `construction/dots` |
| 2 | `construction-step-2` Diagonals | 45° diagonals joining dots within cells | `+ construction/diagonals` |
| 3 | `construction-step-3` Extend | every other diagonal extended past the panel edge to form points | `+ construction/extensions` |
| 4 | `construction-step-4` Arches | constant-width arches joining the points; pointed into corners | `+ construction/arches` |
| 5 | `construction-step-5` Erase dots | dots removed | `− construction/dots` |
| 6 | `construction-step-6` Weave | under Passes interrupted (Gap applied) | `+ finished/under-gaps` |
| 7 | `construction-step-7` Clean | all construction layers off; this is the plait | `finished/*` only |
| 8 | `construction-step-8` Break | Break marks shown, Breaks applied, strands re-routed | `+ construction/breaks`, Scene of the full Design |

Steps 1–7 are rendered for the **plait of the same Grid** (`Design::without_breaks()`; core) so the sequence matches the manual method; step 8 switches to the actual Design. Controls: play/pause, step forward/back, speed (0.5×, 1×, 2×), "loop". Each step shows its caption `construction-step-N-caption` (plain language) and, with "show the maths", the Fact relevant at that step (`fact-grid-size` at 1, `fact-crossings` at 2, `fact-alternation-theorem` at 6, `fact-strands-plait` at 7, `fact-strands-observed` and `fact-parity-*` at 8). *Print at this step* opens the Print dialog with the layer set fixed to the step's layers, construction layers at `construction_grey_k`, finals black, so a traced sheet reads correctly (persona §5). Playback honours reduced-motion: with it on, steps change on demand only. The `ConstructionStep` list is data from geom (§6), not hard-coded in the app, so a Polar or Free Source can later supply a different step list (e.g. Mercat's four graph-method steps).

### 5.5 Worksheet generator

A `WorksheetSpec` produces one `Artifact` with `Purpose::Print`, Profile `worksheet` (04-fab), one or two pages. Page geometry (mm): A4 210 × 297, Letter 215.9 × 279.4; margins 15; header band 32; footer band 14; the dot grid is centred in the remaining **grid field**. If `cols·pitch` or `rows·pitch` exceeds the field the generator returns the Validation error `worksheet-grid-too-large` with the maximum `cols × rows` at that pitch — it never rescales, because true scale is the point.

**Header** (primary language first; the second language on the next line in a lighter weight): title (`worksheet-title`, default "Celtic knot: count the strands"), labelled rules `worksheet-name`, `worksheet-class`, `worksheet-date`, then the level's prompt. **Footer**: `worksheet-level-N`, the grid size in the §5.1 convention (`{cols} × {rows} cells`), and the **check bar**: a single path exactly 10.000 mm long with end ticks, labelled `worksheet-check-bar` ("10 mm — measure to check the print is true size"), in layer `worksheet/checkbar` so a test can measure it.

**Levels** (`steps_shown` is clamped to the level's maximum):

| Level | Pre-drawn | Pupil does | Prompt id |
|---|---|---|---|
| L1 | Bain step 1 (dots), `steps_shown ≤ 1` | joins dots, draws the plait, counts strands | `worksheet-prompt-l1` "Join the dots with diagonals and finish the plait. How many strands?" |
| L2 | steps 1–2 (dots + diagonals), `steps_shown ≤ 3` | extends, arches, weaves; counts; writes the gcd | `worksheet-prompt-l2` "Finish the arches and weave over-under. Count the strands and write gcd(p, q)." |
| L3 | steps 1–4 for the plait plus a **partial** set of the Design's Break marks (`partial_breaks`, default 0.5 of Breaks in canonical Pivot order) | adds the remaining Breaks from the prompt, re-routes, counts, checks parity | `worksheet-prompt-l3` "Half the Breaks are marked. Add the rest so the knot has { $target } strands. Check: strands ≡ gcd + Breaks (mod 2)." |

Pupil-page layers: `worksheet/header`, `worksheet/dots`, `worksheet/construction` (at `construction_grey_k`), `worksheet/breaks`, `worksheet/footer`, `worksheet/checkbar`. **Answer key page** (when `answer_key`): the Finished view of the completed Design in black with Strands numbered once each (`worksheet/answer`), the `format_counts` block (§5.1 — identical wording to the panel), the prompt's answer in a box, the title with `worksheet-answer-key` appended, and the check bar again. A **set** is three specs differing only in `level`, generated in one call → 3 pupil pages then 3 answer-key pages, so a teacher can print pages 1–3 alone.

**Accessibility.** `A11yPreset::Dyslexia` sets a bundled sans-serif with distinct b/d/p/q, off-white background, left alignment, 1.5 line spacing, body ≥ 12 pt (BDA style-guide values as recalled by the persona; to verify, §9). Every figure carries alt text — `worksheet-alt-grid` ("A dot grid of { $cols } by { $rows } cells at { $pitch } mm") and `worksheet-alt-answer` (the `fact-strands-*` sentence) — in the PDF structure if the emitter supports tagging, otherwise printed as a caption line, so content is never image-only.

**Implementation notes (M3-14, 2026-10-26).** `knotwork-fab` builds worksheets as a page model first (`worksheet_layout` / `worksheet_set_layout` → `WorksheetLayout { pages: [WorksheetPage { kind: Pupil(L) | AnswerKey(L), header, footer, field, grid, texts: [TextRun { role, lang, text, at, height_mm, face, colour, layer }], items: [WorksheetItem { layer: WorksheetLayer, path, paint }] }], report }`) and `worksheet` / `worksheet_set` (feature `pdf`) only draw it, so tests read the header order and the `worksheet/*` layers before PDF rendering. *Amended (ADR 0010/0011, 2026-10-28):* the worksheet PDF sets its text as PDF text in an embedded, subsetted Atkinson Hyperlegible Next (`WorksheetSpec::typeface`, `Typeface::Embedded`; the CLI and the app supply `knotwork-fonts`), glyph by glyph from the face's advances through a `TextMetrics` trait object so the page layout stays `no_std` and font-free; the second language in the face's Light weight at black rather than grey; Strand numbers on the answer key stay stroke glyphs (part of the drawing); a character the face lacks (`≡`) is a stroke glyph at the same cap height, visual only until the tagging ADR; a character neither face has is the Warning `fab-warn-glyph-missing`; a worksheet written with `Typeface::Stroke` carries the Note `fab-note-stroke-text`; `/Lang` is the primary language's tag (`WorksheetText::lang`). The parity fact prints its `-sr` variant (`fact-parity-holds-sr`: "holds"/"fails" in words), so no `✓`/`✗` reaches a PDF. Decisions: *(a) Signatures.* `worksheet(spec, design: Option<&Design>, texts: &[&dyn WorksheetText]) -> Result<Artifact, Error>` with refusals as `Error::Blocked(ValidationReport)` (Profile `worksheet`, `C05`: `worksheet-grid-too-large` with `max_cols`/`max_rows`, `worksheet-pitch-range`, `worksheet-unsupported-source` for non-Grid or half-row Designs); `worksheet_set(&[WorksheetSpec], …)` with `WorksheetSpec::set()` giving the three levels at their default steps. `WorksheetSpec` drops `design` and `lang` (arguments instead), keeps `construction_grey_k` as %K (`u8`, 15, like `PrintSpec::grey_k`) and adds `partial_breaks` (0.5, rounded half away from zero) and `generator`. When a Design is given its Grid size wins over `cols × rows`; masked cells lose their dots. *(b) Text.* Fab formats nothing: the caller passes one `WorksheetText` per language (title, answer-key suffix, field labels, prompt per level with the L3 target, level, grid size, check bar, alt texts, `counts` = `format_counts` for the answer Design, the boxed answer). `EnglishText` is built in (its counts use the app's `counts_caption` wording plus the plait-gcd or parity line); Studio offers reviewed languages only. The CLI also accepts the six draft translations for review. The second language follows each header line in a lighter weight; footer lines share `" / "` when they fit. *(c) Steps* (§5.4 on the Grid, Fisher & Mellor's diamonds): 2 = diamond sides between two interior Pivots, 3 = diamond sides reaching a perimeter Pivot (the points at the panel edge), 4 = the plait's band outlines (Arc-line, Width 0.3 cell, Painted, unwoven); `steps_shown` is clamped to 1 / 1–3 / 1–4 (defaults 1, 2, 4); the step layers accumulate, drawn in `construction_grey_k` at 0.3 mm under the dots. Break marks are a cell-long 0.6 mm line through the Pivot along the Break. *(d) Layout.* Header ≥ 32 mm and footer ≥ 14 mm grow with their content (two languages, wrapped prompt, Dyslexia spacing), so the grid field is what remains; the answer key stacks title, counts and the boxed answer and shows the finished knot (white Ribbons, black outline, halos in the page colour) at the pupil page's scale with each Strand numbered once inside its Ribbon at the straight point farthest from any Crossing. Level 3 on a plait notes `worksheet-l3-no-breaks`. *(e) Dyslexia.* The stroke font has one outline set, so the preset is modelled as a face: `Face::Readable` (mixed case, `b d p q` with a flag, foot, foot-bar and tail so they are not mirror images, advance 7.2 instead of 6 units, word space 9, stroke `h/7`), cream `#FAF6E6` background, line spacing 1.5 (default `Face::Sans`, white, 1.2); the cap height (3.2 mm body ≈ 13 pt) and left alignment do not change. The single-stroke font gained lower case, rounded capitals/digits for the mixed faces, `≡ · ; ? "` and no-break spaces (formulas never wrap); `Face::Caps` keeps the M1 print labels byte-identical.

### 5.6 Lesson flows

Flows are data (`LessonFlow`, §4.2) shipped in the default Pattern pack and loadable from any pack. The **default six-step flow** `default-six-step`:

| # | Step | Template | Locked | Predict | Reveal | Facts shown |
|---|---|---|---|---|---|---|
| 1 | Plait | `plait-4x6` | yes, breaks locked | `StrandCount` ("How many strands?") | `ColourStrands` | `GridSize`, `StrandCountTheorem` |
| 2 | gcd | `plait-5x7`, then `plait-6x9` | yes | `Gcd{5,7}` then `StrandCount` on 6×9 | `ShowFacts` | `StrandCountTheorem`, `CrossingCount` |
| 3 | Breaks | `plait-4x6` | size locked, breaks free | `BreakDelta{ pivot: (3,2)… , to: Horizontal }` ("Will this Break add or remove a strand?") | `HighlightCrossings` then `ColourStrands` | `BreakMapping`, `BreakEffect`, `Parity` |
| 4 | Symmetry | `plait-6x6` with MirrorH active | size locked | `Validity` ("Will the mirror image still alternate?") | `ShowFacts` | `SymmetryStatement`, `ValidityReason` |
| 5 | Single strand | `plait-4x6` | size locked | `StrandCount` after pupil's edits | `ColourStrands` | `MonolinearBudget`, `Parity`, `StrandCountObserved` |
| 6 | History | `corpus:lindisfarne-f-26v-panel-1` (or any Welsh entry when `lang = cy` leads) | all locked | none | `AnimateConstruction{8}` then `ShowCorpusEntry` | `KnownKnot` if any; corpus citation |

**Predict-then-reveal.** On entering a step with `predict`, the canvas shows the Design in Skeleton view with Strands uncoloured and the Counts panel hidden; the prompt (`ask_id`) takes a numeric or choice answer; *Reveal* becomes active only after an answer (or "skip", recorded as such). Reveal applies `RevealKind`, un-hides the Counts panel and shows `prediction-correct` / `prediction-off-by` (`"You said { $guess }; it is { $answer }."`) and the step's Facts. `ColourStrands` uses the colour-blind-safe palette (07-app owns the palette id `palette-cb-safe`).

**Checkpoints.** Completing a checkpoint step writes a `Checkpoint` under `lesson/{flow}` through `knotwork-platform` preferences on this device. Resume offers the saved step; Reset deletes it.

### 5.7 Exercises

`ExerciseTemplate`s live in Pattern packs under `exercises/`. The initial set re-encodes Mercat's Exercises/Answers pages (`literature-supplement.md` §4): small Free-graph Sources where the learner sets Edge states and the answer is the resulting knot; "How many strings?" items as Grid and triangle Plaits with `HiddenAnswer::StrandCount`; a "tailor the count" item (place Breaks to reach `n` Strands) with `HiddenAnswer::StrandCount`. Mercat's texts and drawings are GNU FDL with attribution (his FAQ); we redraw nothing — each exercise's graph is **re-encoded** as our own Source, the `source` field cites the page, and `licence_note` records the attribution. Behaviour: the prompt shows; the canvas is editable; *Hint* reveals `hint_ids` one at a time (Mercat's mantras are the first hints: "One edge = one crossing", "Follow the wall, turn the corner, follow the wall"); *Check* compares per `HiddenAnswer` — counts exactly, `Design` by equality of the canonical serialisation after normalisation, `FingerprintSet` by set equality of Strand fingerprints (01-core §6.14), which accepts any Design with the same Strands; *Reveal* loads the answer Design beside the learner's. Results are not stored.

### 5.8 Historical corpus

**Reconstruction policy.** A corpus entry is a **grid file, never a photograph**: a Grid/Polar/Free Design that reproduces the object's knotwork topology (Breaks, Masks, strand count) and, where the sources allow, its proportions. Images are never bundled; `image_licence_note` tells the user where a licensed image may be viewed (institution, shelfmark/catalogue number). `citation` must point to a published catalogue or facsimile (manuscripts: the holding library's digital facsimile and a standard commentary; stones: the regional corpus volume). `reconstruction_confidence` is `Exact` only when strand count and Break set have been checked against the cited image by a named reviewer; otherwise `Close` or `Schematic`, and the entry says so in Learn. Our Designs are our own work, CC0 under ADR 0008; the licence note states this and that it conveys no rights in the object or any photograph of it.

**Initial entry list** (dates are approximate and must be confirmed against the cited catalogue before an entry ships; the validator enforces non-empty `citation` and `image_licence_note`):

| id | Region | Object | Date range | Notes |
|---|---|---|---|---|
| `kells-*` | Irish | Book of Kells, TCD MS 58, selected panels | c. 800 | plait and broken-plait border panels |
| `durrow-*` | Irish | Book of Durrow, TCD MS 57, carpet-page borders | c. 650–700 | broad-ribbon interlace; 2-row border units |
| `lindisfarne-*` | Northumbrian | Lindisfarne Gospels, BL Cotton Nero D.IV, carpet-page panels | c. 700 | fine plaits, frame panels (F&M Thm 3 cases) |
| `lichfield-*` | Welsh/Mercian | Lichfield (Llandeilo Fawr / St Chad) Gospels, carpet page | c. 730 | note the Llandeilo provenance in `title.cy` |
| `nevern-cross` | Welsh | Nevern (Nanhyfer) high cross, Pembrokeshire | 10th–11th c. | knotwork panels per face |
| `carew-cross` | Welsh | Carew cross, Pembrokeshire | 11th c. | plait and key-pattern panels (knotwork panels only) |
| `penmon-*` | Welsh | Penmon crosses, Anglesey | 10th–11th c. | ring-headed cross shaft panels |
| `margam-*` | Welsh | Margam Stones Museum crosses (e.g. Conbelin) | 9th–11th c. | wheel-head knotwork → Polar Source |
| `pictish-*` | Pictish | cross-slabs catalogued in Allen & Anderson 1903, e.g. Aberlemno, Nigg, Hilton of Cadboll | 8th–9th c. | choose entries with unambiguous panels; `govan-*` (Scottish) as a *Non-alternating* teaching example per Antonsen & Taalman |

Each entry's Learn card shows title, place, date, confidence, citation and the licence note; opening it loads the Design and prepends the entry to the Explain panel (`corpus-citation` card). Welsh entries carry `title.cy` as the primary title when the UI language is `cy`.

### 5.9 Allen's eight elementary knots as Templates

Templates `allen-1` … `allen-8` encode Allen's derivations (`ornament-layouts-symmetry.md` §2.2) as Break sets on strips, each with a `repeat` width so it can be a Border Unit. Allen's **cords** are strands crossing a transverse section, i.e. `2·rows`: the "four-cord plait" is a 2-row Grid strip; the "three-cord plait" is a 1½-row strip, which the Grid Source cannot express (rows is an integer) — see §9. Recipes in doubled coordinates, origin at the strip's top-left, `rows = 2`, mid-row Pivots at `(odd, 2)`, within-row Pivots at `(even, 1)` and `(even, 3)`:

| Template | Base | Recipe (per repeat) | Confidence |
|---|---|---|---|
| `allen-1` | 3-cord | Horizontal Breaks on one side only, every repeat | awaiting half-integer rows |
| `allen-2` | 3-cord | Horizontal Breaks alternately one side then the other | awaiting half-integer rows |
| `allen-3` | 4-cord, repeat 3 cells | `Horizontal` at mid-row Pivot `(1, 2)`; leaves two crossing points `(3,2)`, `(5,2)` between Breaks (Allen p. 272) → Wall-across | recipe from Allen's words; verify against plate |
| `allen-4` | from `allen-3` | plus `Horizontal` at within-row Pivot A = `(2, 1)` → Wall-along | position A read from figure; verify |
| `allen-5` | from `allen-4` | plus `Vertical` at B = `(4, 1)` and C = `(4, 3)` → Wall-across on within-row edges | positions B, C; verify |
| `allen-6` | 4-cord, repeat 2 cells | `Horizontal` at `(1, 2)` — "like No. 3 but closer together" (one crossing point between) | verify |
| `allen-7` | from `allen-6` | plus `Vertical` at B = `(2, 1)` — the "spiral knot" (p. 270) | verify |
| `allen-8` | from `allen-6` | plus `Vertical` at B = `(2, 1)` and C = `(2, 3)` | verify |

Each Template records Allen's scaling rule (a double-row version uses `2n` cords — `rows = 4`) and orientation rule (No. 3 vertical from 4 cords, horizontal from 6) in its description (`template-allen-N-desc`), and cites `Allen1904 { page }`. The chooser shows the repeat width and verification status; expected counts are fixed as golden values once the plates have been checked (§7).

**Implementation notes (M5-03, M5-04, 2026-10-26).** Lesson flows, exercises and the corpus are Pattern-pack data in `knotwork-format` (`pack` module; `docs/reference/format.md` §16); the bundled pack is `packs/knotwork-default/` (`knot.default`, CC0-1.0, no images), generated by `cargo run -p knotwork-format --example gen_default_pack` except its README, LICENSE and `i18n/`. Decisions:

- *Pack shapes (§6) reconciled with 05 §6.5.* The manifest is 05's `pack.json` at the pack root — 08's `pack/manifest.json` is the same file — extended with `languages` and the lists `lessons`, `exercises`, `corpus` and `i18n` beside `templates`/`presets`; an absent list is filled by scanning `lessons/*.lesson.json`, `exercises/*.exercise.json`, `corpus/*.corpus.json`, `i18n/<lang>/*.ftl`. `worksheets/*.worksheet.json` is not read yet (M5-02). Corpus Designs are `.knot` files named by path (`design`); exercise Designs and `answer.Design` are embedded Documents. Schemas: `knotwork schema pack|lesson|exercise|corpus` (`docs/reference/knot-{pack,lesson,exercise,corpus}-1.schema.json`).
- *Ids.* Every item has a 05 §6.5 id (`vendor.name`), one id space per pack (`PackError::DuplicateId` across kinds); the default flow is `knot.default-six-step`, Templates `knot.plait.4x6` … and `knot.allen.1` … `8`, corpus entries `knot.corpus.<object>-<locator>-<element>`. A `design_template` is a Template id or `corpus:<id>`.
- *LessonStep.* `predict` is a **list** (step 2 asks `Gcd{5,7}` on 5×7 and `StrandCount` on 6×9 — a `Prediction.template` points a question at another Template) and `reveal` a list (step 3: highlight then colour; step 6: animate then show the entry); `symmetry: [mirror_h, …]` switches the editor's ops on (step 4); `facts_shown` uses snake_case Fact names (`FACT_KINDS`). `AnswerSource::compute(design)` gives `AnswerValue::Count` or `Validity` through `knotwork-core` (`BreakDelta` via `Design::toggle_break`); the golden answers are 4×6 → 2, `gcd(5, 7)` → 1, 6×9 → 3, step-3 `(3, 2)` Horizontal → −1, step 4 → Alternating. `Checkpoint` is serde with `key()` = `lesson/{flow}` and `to_json`/`from_json`; storing it is the app's (M5-02).
- *ExerciseTemplate.* `design` is a `Document` (Style kept), `HiddenAnswer::Design(Box<Document>)`; `HiddenAnswer::check(design)` compares counts, the canonical `design` object, or the Strand fingerprint set. Fingerprints hash the Crossings' **edges** (01 §6.14), so a fingerprint answer accepts only Designs with those Strands on those edges — the trefoil exercise names the edge to contract. `source` is a `Citation`; per ADR 0008 the seven exercises are our own work (CC0) after Mercat's pages, cited as a courtesy; the hints quote his two mantras with attribution.
- *CorpusEntry.* `title` is a message id (`title_id`; 08's `LocalisedText` becomes one message per language, so "Welsh entries have `title.cy`" is the general rule that every id resolves in every declared language); `citation` plus `see_also: Vec<Citation>` (facsimile + commentary); the reviewer of an `Exact` entry is a field, `reviewed_by`, not prose in `reconstruction_notes`; `design` is the `.knot` path and `PackCorpus.document` the loaded Document.
- *validate_pack* (`validate_pack_with(pack, others)` lets references resolve in earlier-loaded packs) returns `PackIssue { severity, code, file, path, message }`: errors `message-missing`, `message-unmatched`, `language-missing`, `design-unbuildable`, `template-ref`, `answer-not-computable`, `symmetry-unsupported`, `corpus-ref`, `reveal-range`, `fact-kind-unknown`, `answer-empty`, `source-missing`, `licence-note-missing`, `notes-missing`, `citation-incomplete`, `exact-without-reviewer`, `date-range`; warnings `template-not-flagged`, `language-undeclared`, `message-duplicate`, `lesson-empty`. Malformed files, missing files and bad ids are read errors (`PackError`), not issues.
- *Corpus (§5.8, Q8).* Five entries, all **Schematic** and none reviewed: Lindisfarne Gospels f. 26v (BL Cotton MS Nero D IV; Backhouse 1981) — the step-6 entry; Aberlemno 3, the roadside cross-slab; Nigg; Hilton of Cadboll (NMS X.IB 189) — the three Pictish slabs cited to Allen & Anderson 1903, Part III, with Åström & Åström 2011 for the Nigg/Hilton circular knotwork; and a Govan panel as the Non-alternating example (two Flips), cited to Antonsen & Taalman 2021 p. 93. Each Design is a plausible schematic of the *kind* of knotwork, not traced from the object; the notes say so. The A&A locators name Part III and the site, not pages or figure numbers — to be refined by the reviewer. No Welsh entries yet; since M5-05 every corpus title resolves in `cy` (and de, es, fr, it), so a Welsh entry's `title.cy` mechanism is in place and tested (`crates/format/tests/default_pack.rs`).
- *Allen's knots (§5.9, Q5).* Grid strips, not Border Sources (a Border Unit needs whole rows, so Nos. 1–2 could not be one): Nos. 3–5 on 12 × 2, Nos. 6–8 on 9 × 2, Nos. 1–2 on 12 × 1½; the manifest carries `repeat` (3, 2 or, for No. 2, 3 cells). The recipes are those of the table above shifted one cell in (first mid-row Break at `(3, 2)`) so both ends of the strip match. Nos. 1, 2, 4, 5, 7, 8 are `unverified` in the manifest and say so in their description (Nos. 1–2: Allen fixes the side, not the spacing; 4, 5, 7, 8: A, B, C read from figures). Golden counts are frozen for Nos. 3 (2 Strands, 30 Crossings) and 6 (1 Strand, 21 Crossings) as fixtures `1.0.0/allen-3`, `allen-6`; all eight are Alternating. The `1.2.0/border-straight-12u` Unit (two cells, one Break) is No. 6, not No. 3 as first described.
- *Languages.* `en`, `cy`, `de`, `es`, `fr`, `hu`, `it` (`i18n/<lang>/{template,lesson,exercise,corpus}.ftl`; all but `en` are machine-assisted drafts; `validate_pack` resolves every id in all seven).

### 5.10 Learning in Studio

Start a lesson or exercise from Learning. Studio applies ordinary Document replacement guards. Lesson steps may lock the Source and Breaks, and prediction steps hide counts until Reveal. Leaving the lesson restores ordinary editing.

- *Exercises (§5.7).* An exercise whose starting Design already has its hidden count is a **prediction** (the learner types the number); otherwise a **construction** (Check runs `HiddenAnswer::check` on the Design on the canvas). Reveal shows the count, the answer Design drawn beside the learner's (with "Open the answer as a copy"), or for a fingerprint answer the number of Strands and their Passes.
- *Corpus (§5.8).* The browser lists every entry oldest first with a region filter, region/date/confidence badges, the citation and `see_also`, the image licence note and the reconstruction notes — no images, not even a rendering. Open read-only loads the Design with both locks on; Open as a copy loads it editable; either keeps the entry's card on top of the Explain panel (`meta.ext.corpus_id`).
- *Worksheets (§5.5).* `/worksheet` (lazily loaded with krilla, like Print) shows the Worksheet dialog over the editor: the current whole-row Grid (else a plait of a chosen size), level or the three-level set (set ⇒ answer key on), Bain steps, pitch, A4/Letter, reviewed languages, answer key, Dyslexia preset → Download PDF or Print through `knotwork_fab::worksheet_set` with one `FluentText` per language: every line comes from `worksheet-*` messages, the answer key's counts are `counts_caption` plus the plait-gcd or parity Fact text — the Print caption's and Explain panel's wording. `worksheets/*.worksheet.json` in packs are still not read.

### 5.11 Invariants export (later)

For a closed Knot with no Terminations, `Knot::pd_code()` (01-core §5, M4) yields a planar-diagram code; `knotwork-format` emits it in three text shapes selected by `InvariantFormat`: raw PD (`[[1,5,2,4],…]`), a SageMath snippet (`L = Link([[1,5,2,4],…]); print(L.jones_polynomial()); print(L.number_of_components())`), and KnotTheory (`PD[X[1,5,2,4],…]`). For Non-alternating Knots the export is still produced (the PD encodes the actual over/under) and the Validity is written as a comment line. Open Knots return `Error::Unsupported("open strands have no PD code")`. The Explain panel's `KnownKnot` is deliberately a small lookup; identification proper is left to SageMath via this export.

## 6. Interfaces

| Crate | Provides | Signature (pseudocode) | Pri |
|---|---|---|---|
| `knotwork-core` | Explain facts | `Knot::explain(&self, design: &Design) -> Explain` (full §4.1 catalogue, context order of §5.2) | M1 |
| | Hover facts | `explain_pass(knot, crossing, design) -> Vec<Fact>`; `explain_break(design, knot, pivot) -> Vec<Fact>`; *as built (M1):* `Knot::explain_pass(crossing, design)`, `explain_break(design, knot, pivot) -> Result<Vec<Fact>>`, `Knot::explain_strand(strand) -> Fact`, `Knot::validity_facts(design)`, `symmetry_fact(op)` | M1 |
| | Theorem matching | `theorems::applicable(design) -> Vec<Fact>` (hypothesis checks: Closed, no Masks or exact frame/L Mask, no Flips); *as built (M1):* `applicable_theorem(design) -> Option<Fact>` (§4.1 notes) | M1 |
| | Counts, plait | `Knot::counts() -> Stats`; `Design::without_breaks() -> Design` | M0 / M1 |
| | Known knots | `known_knot(knot) -> Option<KnownKnot>` (table on crossing count, strand count, fingerprint); *as built (M1):* `known_knot(knot, design)` on reduced alternating diagrams by (Strands, Crossings), with the Plait check for 7₄ and zero pairwise linking numbers for the Borromean rings (§4.1 notes) | M1 |
| | Invariants | `Knot::pd_code() -> Result<PdCode>` | M4 |
| | Symmetry report | `symmetry::classify(design) -> SymmetryReport` (Break-set invariance under each `SymmetryOp` via `orbits`; frieze for Border); *as built (M5-09):* `classify_symmetry(design)` (§4.6 notes) | M5 |
| `knotwork-geom` | Construction steps | `construction_steps(kind: SourceKind) -> Vec<ConstructionStep { index, title_id, caption_id, layers: LayerSet, uses_plait }>`; `layout_at_step(design, style, step) -> Scene` | M2 |
| | Worksheet geometry | `worksheet_scene(spec, design: Option<&Design>) -> Scene` (dots at `pitch_mm`, construction to `steps_shown`, Break subset, check bar as one path, text as `TextRun` roles) | M5 |
| `knotwork-fab` | Worksheet artifact | `worksheet(spec, design, messages) -> Result<Artifact, ValidationReport>`; `worksheet_set([spec; 3], …) -> Artifact` — `Purpose::Print`, Profile `worksheet`, layers `worksheet/*`, alt text, Dyslexia preset | M5 |
| | Print-at-step | `print_construction(design, style, step, grey_k, mirror) -> Artifact` | M2 |
| `knotwork-format` | Pack shapes | `pack/manifest.json` lists `lessons/*.lesson.json` (`LessonFlow`), `worksheets/*.worksheet.json`, `exercises/*.exercise.json` (`design`/`answer.Design` as embedded Documents), `corpus/*.corpus.json` + `corpus/*.knot` (`design` by relative path), `i18n/{en,cy}/*.ftl` ; *as built (M5-03):* `pack.json` at the root, `pack::read/write/resolve`, typed `LessonFlow`, `ExerciseTemplate`, `CorpusEntry` (§5.9 notes) | M5 (corpus M3) |
| | Validation | `validate_pack(&Pack) -> Vec<PackIssue>` (ids resolve in every declared language; designs load; citation and licence note present; `AnswerSource` computable) ; *as built (M5-03):* also `validate_pack_with(pack, others)` | M3 |
| | Invariant text | `emit_invariants(pd, validity, fmt: InvariantFormat) -> String` | M4 |
| `knotwork-platform` | Checkpoints | `Prefs::set/get/remove("lesson/{flow}", json)` (06 §4.1; device-local Checkpoint JSON) | M5 |
| `knotwork-studio` | Panels | `CountsPanel`, `ExplainPanel`, `ValidityPanel`, `ConstructionPlayback`, `WorksheetDialog`, `LessonRunner`, `ExerciseRunner`, `CorpusBrowser` | M1–M5 |
| | Formatting | `format_counts(explain, lang) -> Vec<Line>` — the single formatter (§5.1), handed to fab for the answer key via `Messages`; *as built (M1):* `core/explain_text.rs` in the app (`fact_text`, `explain_lines`, `counts_caption` — the last feeds the Print dialog's counts caption, M1-23) | M1 |

Studio loads `explain.ftl`, `edu.ftl` and `a11y.ftl` from `apps/studio/locales/<lang>/`. The bundled pack supplies its own lesson, exercise and corpus text. Tests check message parity across English and all six drafts.

## 7. Testing decisions

Tests sit on the architecture's seams (00 §3) plus one data seam for packs; no DOM pixel tests.

- **Golden Explain (S1).** For every fixture in `docs/spec/fixtures/`, snapshot `Knot::explain` as JSON and as rendered `en` and `cy` text (`insta`). Beyond the snapshot: the theorem Fact is present iff its hypothesis holds (`plait-2x3` → `PlaitGcd{2,3,1}`; `frame-8x8-n2` → `FrameGcd{8,8,2,4}`; `annulus-1.5x3-borromean` → `AnnulusGcd{1½,3,3}`; `l-shape-6x6-n2` → `LShapeGcd`); `KnownKnot` names Solomon's knot, trefoil (both fixtures), Borromean rings and 7₄; `flip-one-crossing` yields one `ValidityReason{Flip}` with one CrossingId; `with-terminations-pair` yields `Open` and no `TerminationParity`, and its odd-parity mutation yields exactly one.
- **gcd wording.** Property test over `cols, rows ∈ 1..=24`: `format_counts` for the plait contains `gcd({cols}, {rows}) = {gcd}` and `{cols} × {rows} cells`, and never "dots" or "cords" in the header line; plurals render for `value ∈ {1, 2, 3, 6, 11}` in `en` and for all six CLDR Welsh categories in `cy`. Construction-sheet caption and answer-key block equal the panel lines byte-for-byte.
- **Hover facts.** On random Grid Designs, `explain_break` on an empty Pivot returns two `BreakPrediction`s whose deltas equal `toggle_break` (already oracle-tested against re-weave in 01); after `set_break`, `BreakEffect.delta` equals the recorded `ToggleEffect.delta`.
- **Construction steps (S2).** `layout_at_step` for steps 1–8 on `plait-2x3` and `solomon-2x2`: golden Scenes; layer sets equal the §5.4 table; steps 1–7 are identical for a Design and its `without_breaks()`; step 8 equals plain `layout`.
- **Worksheet artifacts (S3).** For each level × paper × `lang ∈ {[en],[cy],[cy,en]}` × `answer_key`: page count 1 or 2 (3 or 6 for a set); the `worksheet/checkbar` path measures 10.000 ± 0.005 mm (28.346 pt); dot count `(cols+1)(rows+1) + cols·rows` at every level, construction paths only at L2/L3; L3 draws `round(0.5·#breaks)` Break marks; an oversize grid returns `worksheet-grid-too-large` with the stated maximum; extracted text has the header fields in the right language order; the Dyslexia preset changes only font, background and line spacing (*amended by ADR 0010:* with an embedded typeface the face is the same and the "font" delta is spacing â letter +0.05 em, word +0.12 em, `A11yPreset::letter_em`/`word_em` â background and line spacing). Golden PDF-text snapshots per combination.
- **Pack data.** `validate_pack` on the default pack returns no issues: every `design_template` loads, every `Prediction.answer_from` is computable on its template, every `MsgId` resolves in `en` and `cy`; the six-step flow's answers are golden (4×6 → 2; 5×7 → 1; 6×9 → 3; step-3 delta −1).
- **Corpus.** Every entry has non-empty `citation` and `image_licence_note`, loads and weaves; `Exact` requires a reviewer in `reconstruction_notes`; `Welsh` entries have `title.cy`; the Govan entry is `NonAlternating`, all others `Alternating`.
- **Allen templates.** Each `allen-N` loads with `repeat` set; strand/crossing counts match golden values frozen after plate verification (initially `allen-3` and `allen-6`; the rest gated on §9).
- **Accessibility text.** Every `fact-*` id has a message in both languages; every worksheet figure's alt id resolves; `a11y-pivot-announce` renders for every `Break` state; the `-sr` variant of any message with a bare symbol ("✓") spells it out.
- **Learning in Studio.** Component tests cover lesson locks, hidden answers, predict/reveal, checkpoints, leaving a lesson, and guarded Document adoption; no alternate launch mode.

## 8. Out of scope

Curriculum mapping documents themselves (we store free-text tags only); teacher accounts, class rosters, grade books, LMS integrations (ADR 0007 — local-first, no accounts); any photograph or facsimile image of a historical object; OCR or image-to-grid reconstruction of knotwork from photographs (a future importer, 05-format); automatic Welsh translation; two-sided frieze classification of the *knot* (Cromwell's ten) and wallpaper/layer-group classification (Farris's 80) beyond the Break-set report in §4.6; knot identification beyond the §4.1 lookup (delegated to SageMath via §5.11); twill and non-Celtic weave explanations; the print engine, layer colours and PDF emitter details (04-fab); the Dioxus component structure (07-app).

## 9. Open questions

1. **gcd convention wording.** Proposed: header reads `{cols} × {rows} cells` and formulas read `gcd(p, q)` with `p = cols`; cords and strings appear only under "show the maths". Alternative: lead with cords to match Allen and Bain's "4-cord" vocabulary — rejected because the F&M/G&T theorems are stated in cells and FR-50 names them.
2. **Worksheets in M1?** **Decided (persona review 2026-10-24):** M1 ships printable **dot grids** (L1: dots, header, check bar) and the Counts block on the construction sheet (M1-23); the generator proper (L2/L3, answer-key page, en/cy headers, dyslexia preset) is **M3-14**, pulled forward from M5 because it reuses the M1 Print text layout and is the teacher persona's adoption trigger; differentiated *sets* and lesson-flow wiring remain M5-02. `WorksheetSpec` is fixed now so every stage is forward-compatible.
3. **Corpus licensing workflow.** Proposed: no images ever; each entry needs a catalogue citation, a licence note naming where a licensed image can be seen, and a reviewer for `Exact`; entries lacking the first two fail `validate_pack`. Community-submitted entries in Pattern packs are accepted but display `Schematic` until reviewed.
4. **Welsh translation review.** The machine-assisted Welsh draft is hidden from the editor and worksheet pickers. A translator should check the [proposed terms](../../apps/studio/locales/cy/GLOSSARY.md) against Welsh Government education terminology, and a Welsh-medium maths teacher should review the `fact-*` and `worksheet-*` messages. Record review in [translation status](../../apps/studio/locales/STATUS.md).
5. **Allen's 3-cord knots.** **Decided 2026-10-24:** `GridSource.rows: Half` is adopted in 01 §4/§6.1 (staggered perimeter), so `allen-1`/`allen-2` ship as Grid Templates on a 1½-row strip rather than hand-traced Free graphs. Allen's positions A, B, C for Nos. 4, 5, 7, 8 are read from his figures and must be verified against the plates before golden counts are frozen.
6. **"Why is this Pass over" — shortcut or reason first?** Proposed: on Grids the parity shortcut first with the face-colour reason as its "because" line; elsewhere the face reason alone. Alternative: always the face reason (one mental model) — available via "show the maths".
7. **Tagged PDF.** If the PDF emitter cannot write structure/alt text, worksheets print the alt text as a caption line (§5.5). Decide after a spike in 04-fab.
8. **Pictish entries.** Which stones, under which Allen & Anderson 1903 numbers; proposed first three: Aberlemno roadside cross-slab, Nigg, Hilton of Cadboll, plus Govan as the non-alternating example — all `Schematic` until reviewed. **Implemented as proposed (M5-04, 2026-10-26)**, all Schematic: Aberlemno 3, Nigg, Hilton of Cadboll, plus a Govan panel (Non-alternating) and Lindisfarne f. 26v for the flow's step 6; A&A 1903 is cited by Part III and site, catalogue numbers still to be added by a reviewer (§5.9 notes).
9. **KnownKnot scope.** Proposed: a fixed lookup of four (Solomon's knot, trefoil, Borromean rings, 7₄) on fixture-sized cases; anything larger says nothing rather than guess.  **Implemented as proposed (M1, 2026-10-26)**, restricted to reduced alternating diagrams (§4.1 notes).
10. **Checkpoint store and worksheet pitch.** Checkpoints use device-local preferences. Pitch range `5.0 ..= 25.0 mm`, default 10 — below 5 mm pencils cannot draw the weave, above 25 mm a 5×7 L3 sheet no longer fits A4; confirm both with the persona, together with the default-flow grids (4×6, 5×7, 6×9) chosen so that gcd differs visibly and cells stay ≥ 44 px on a Chromebook.
