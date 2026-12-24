# REVIEW — Cross-crate interfaces, fixtures and defaults

Scope: 00 (whole), CONTEXT.md, 01–06 §4/§5/§8/§10 (+04 §6.9–6.10), 07 §6/§10/§11/§12/§14, 08 §6/§7/§9, 09 §2–3, 10 (whole). Severity: **BLOCKER** = two specs cannot both be implemented as written / violates 00 §2; **MAJOR** = a consumer calls something the producer does not offer, or a shared value is stated two ways; **MINOR** = naming or wording drift.

Totals: **5 BLOCKER, 21 MAJOR, 45 MINOR**. Line refs (`Lnn`) are to the current files.

## B. Cross-crate interface agreement

### B1. Scene / Role / Layer / Provenance (02 §4.1 vs 03 §4.1 vs 04)

| # | Mismatch | Producer | Consumer | Sev |
|---|---|---|---|---|
| B1.1 | `Purpose` is a field of `Scene` (02 §4.1 L53, 03 §4.1 L67) and a parameter of `layout`/`mode_for` (02 §5), but the enum is **defined in knotwork-fab** (04 §4 L116). geom cannot import fab (00 §2). | 04 §4 | 02 §5, 03 §4.1 | BLOCKER |
| B1.2 | Fab-placed items. 02 §4.1 L72 says `Mark/Frame/Window/Bridge/Island` are "placed by fab"; 04 §2 L19 and 03 §8 (`stencil-6x6` "with Frame/Window/Bridge/Island roles from 04") assume fab hands render a Scene containing them. No API creates or extends a Scene outside `layout` (02 §5); `Scene.bounds` "includes marks/frame when present" (02 L52) but geom never sees the frame. | 02 §5 | 04 §2, §5 `laser_svg`, 03 §8 | MAJOR |
| B1.3 | `Scene.islands: Option<IslandGraph>`, `Scene.bridges`, `Scene.lift` (02 §4.1 L62–64) are fields of the value `layout` returns, yet `bridges`, `true_geometry(..).with_islands`, `lift` are separate M2/M4 functions (02 §5). Who fills the fields is unstated; 04 §6 L390 requires them present on entry. | 02 §5 | 04 §6 | MAJOR |
| B1.4 | `SceneItem.z: u32` exists in 02 L66; 03 §4.1 L77 omits it but 03 sorts `DisplayItem` by `(layer, z, id)` (L151). | 02 | 03 | MINOR |
| B1.5 | `Provenance.pass: Option<Pass /* Over\|Under */>` (02 L68, 03 L92) reuses the name of core's `Pass` struct (01 §4 L137). CONTEXT reserves Pass for the traversal. | 02/03 | 01 | MINOR |
| B1.6 | `IslandGraph { nodes: MaterialPiece, edges }` (02 L110) vs fab's own `islands(material, frame) -> Vec<Island { idx, polygon, area_mm2, centroid, nearest_material, bridge_candidates }>` (04 §5 L304) and `StencilGeometry.islands: Vec<Island>`. Two island models; 04 §7 L591 says fab "never implements" geometry. | 02 §4.3/§5 | 04 §5 | MAJOR |
| B1.7 | `Role`, `Layer` enums are identical in 02 and 03 (13 / 10 variants). ✓ | — | — | — |

### B2. Style (02 §4.2 vs 03 §4.2 vs 05 §4)

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B2.1 | Hosting agreed: 02 L86 "owned here as data, interpreted by 03"; 03 L98 "defined normatively here, hosted in `knotwork_geom::Style`"; 05 L174 `style: knotwork_geom::Style`. ✓ But 02 §10.6 still lists it as open — close it. | 02 §10.6 | MINOR |
| B2.2 | Kerb widths live twice: `Style.outline: Vec<Quantity>` (02 L81, resolved to `Scene.outline_mm`) **and** `StrokeStyle::{Ribbon{outline: Option<Kerb>}, Stacked{outlines: Vec<Kerb>}}` with `Kerb { width_mm, colour }` (03 L111–117). Which is canonical for True-mode trimming? | 02 §4.2, 03 §4.2 | MAJOR |
| B2.3 | Serialised shape ≠ Rust shape. 05 L99 `curve_family { kind, crossing_angle_deg, tension, meta_offset }` vs 02 `family: TangentBezier(TbParams{ user_scale, blend, schoenberg, meta_offset })` + `crossing_angle_deg` on Style; `tension` exists nowhere in 02; `user_scale`/`blend`/`schoenberg` exist nowhere in 05. 05 `crossing_slide` vs 02 `slide`. 05 `outline { mode: "double", stroke_width }` matches neither 02 `Vec<Quantity>` nor 03 `StrokeStyle`. 05 `colours { background, ribbon, outline, strands: "palette", regions }` vs 03 `Colouring` enum (Single/PerStrand/PerBraid/Region/Custom). 05 `construction { dots, break_lines, bands, line_colour, line_width }` vs 02 `ConstructionStyle // grey_k, dot radii, band width ratio` vs 03 `View::Construction { dots, breaks, bands, cell_lines, grey_k }`. 05 says "shape fixed here". | 05 §4 L96–110; 02 §4.2; 03 §4.2 | MAJOR |
| B2.4 | `cell_size` (05 L98) has no home: 02 `Style` has no cell quantity; `embed(source, cell_mm)` and `UnitContext.cell_mm` take it from the caller. The one number that sets physical scale is unowned. | 05 §4, 02 §4.2/§5 | MAJOR |
| B2.5 | `Unit`: 00 §4 lists `Px(dpi)`; 02 L94 omits `Px`; 05 L161 has `"px"` + sibling `"dpi"`. | 00 §4, 02 §4.2, 05 §4 | MINOR |
| B2.6 | Per-strand colour overrides live in `Design.strand_overrides` (01 L62) **and** `Colouring::PerStrand{ overrides }` (03 L121) **and** `design.overrides.strands` (05 L82). Pick one. | 01, 03, 05 | MINOR |
| B2.7 | 05 L81 per-vertex `cusp` override "owned by 02" — 02 has only one `Style.cusp`. | 05 §4, 02 §4.2 | MINOR |

### B3. Core API (01 §5) vs 07 §6 / 08 §6

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B3.1 | `apply_symmetric(&mut self, op, pivot, Break)` has **no return type** in the signature but the contract says it "returns whether `op` is orientation-reversing"; 07 §6.4 L473 and 10 M0-09 depend on the flag. 07 also holds `symmetry: BTreeSet<SymmetryOp>` (multiple ops) while 01 takes one `op`; no composition rule. | 01 §5 L175; 07 §6.1 L401, §6.4 | MAJOR |
| B3.2 | `StrandFingerprint = u64` (01 L141; FNV-1a proposed 01 §10.3) vs 05 L163 "a string … formatted `<crossing-count>:<16 hex>`". Keys of `strand_overrides` differ in type. | 01 §4, 05 §4 | MAJOR |
| B3.3 | `CompactModel { cols, rows, border: Border, global_flip, breaks: Vec<(Pivot,Break)>, masks: Vec<Cell> }` (01 L150) vs 05 §6.3 L282 `{ cols, rows, breaks, mask, border_open: [bool;4], global_flip }` "with its loss list" — 01 returns `Option<CompactModel>`, no loss list. | 01 §4/§5, 05 §6.3 | MAJOR |
| B3.4 | `KnotBuilder::step(budget) -> Progress`: `Progress` undefined; 07 `Stage::Weaving { done, total }` needs both. | 01 §5 L169, 07 §6.1 L395 | MINOR |
| B3.5 | 08 §6 adds `explain_pass`, `explain_break`, `theorems::applicable`, `Design::without_breaks`, `known_knot`, `symmetry::classify` to knotwork-core at M1 — none appear in 01 §5. | 08 §6 L340–345, 01 §5 | MINOR |
| B3.6 | `Fact` variants: 01 L151 `StrandCountTheorem{formula,p,q,value}, PassOverBecause, BreakEffect, Parity, ValidityReason`; 08 §7 asserts `PlaitGcd{2,3,1}`, `FrameGcd{8,8,2,4}`, `AnnulusGcd`, `LShapeGcd`, `BreakPrediction`, `TerminationParity`, `KnownKnot`. | 01 §4, 08 §7 L363 | MINOR |
| B3.7 | `Knot::pd_code(&self) -> PdCode` (01 L186) vs `-> Result<PdCode>` (08 L344). | 01, 08 | MINOR |
| B3.8 | `toggle_break`, `strand_identity_match`, `counts`, `explain`, `compact_model` — names and shapes agree with 07 §6.1 (`what_if: Option<ToggleEffect>`, `strand_map: BTreeMap<StrandId,StrandId>`) and 08 §6/§7. ✓ | — | — |

### B4. Geom API (02 §5) vs 04 §5–6

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B4.1 | Frame circularity. Islands need the frame (`with_islands(frame: Option<Rect>)`, 02 L136); the frame is `scene.bounds.inflate(frame_margin_mm)` computed by fab (04 §6 L417, §10.12); but `layout` (no frame arg) must already have filled `Scene.islands` before fab sees the Scene (04 L390). Unresolvable as written. | 02 §5, 04 §6, §10.12 | BLOCKER |
| B4.2 | `apply_offset` refusal: 02 L139 `delta ≥ ½·min_gap`; 04 L434 `δ ≥ ½·min(gap_mm, min window width)`. | 02 §5, 04 §6 | MINOR |
| B4.3 | `scene_fingerprint(scene) -> u64` (02 L145) vs `knotwork_geom::Scene::fingerprint()` (05 §6.4 L318). | 02, 05 | MINOR |
| B4.4 | `fit_to_length(.., candidates: &[u32] /* from knotwork-core */)` (04 L338) vs core `fit_border(..) -> Vec<FitCandidate{ repeats, stretch, spacer_units, corner_count }>` (01 L185). | 04 §5, 01 §5 | MINOR |
| B4.5 | `true_geometry`, `bridges`, `apply_offset`, `lift`, `to_arc_polyline`, `flatten`, `mode_for` — names match 04's usage (L17, L312–313, L461, L475). ✓ | — | — |

### B5. Render API (03 §5) vs 04 / 07

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B5.1 | `laser_svg(layered: &Layered, profile, opts)` "via `knotwork_render::to_svg`" (04 L311) — but `to_svg(scene, view, style, opts)` takes a Scene and Style; `Layered { cut, score, engrave, registration: Vec<Path> }` is neither. The only path-level entry is `write_svg(&DisplayList)`, which requires fab to produce `d` strings (render's job). | 04 §5, 03 §5 | MAJOR |
| B5.2 | `SvgOptions.layer_colours: Option<LayerColourMap { BTreeMap<Layer, LayerPaint{ label, stroke, stroke_width_mm, fill }> }>` (03 L142–143) vs `Profile.layer_map: LayerMap // Layer → { label, stroke, fill, dxf_layer, aci }` passed directly as `layer_colours: Some(profile.layer_map)` (04 L19). Different types; `stroke_width_mm` missing on fab's side (04 §10.5 hairline 0.1 mm has nowhere to go). | 03 §4.2, 04 §4/§2 | MAJOR |
| B5.3 | Metadata insertion: 03 L236 (root tag on own line, format inserts after) agrees with 05 L210 `inject_svg` and 04 L588 `EmbedState::Deferred`. ✓ But 03 L237 says composition may happen "in knotwork-fab" — fab may not depend on knotwork-format (00 §2 row; 04 §2 L11). | 03 §5 | MINOR |
| B5.4 | `Labels` referenced by 03 L135 and 04 L285 is never defined. | 03 §4.2 | MINOR |
| B5.5 | Construction ids: 03 L156 `dot-p-3-4`; 07 §2 L17 `pivot-x-y`. `HitTarget::Pivot(IVec2)` exists, no id rule for pivots in 03. | 03 §4.2, 07 §2 | MINOR |
| B5.6 | 07 §14.7 asks for `bbox: Rect` on `DisplayItem`; 03 has none. Tracked, not conflicting. | 03 §4.2, 07 §14 | MINOR |
| B5.7 | 07 §6.2/§11.6 name the geom builder `SceneBuilder::step()`; 02 §5 and 10 M1-05 say `LayoutBuilder`. | 07 §6.2 L412, L418, L726 | MAJOR |
| B5.8 | `View::Construction` requires `grey_k` (03 L106); 07 L538 constructs it without. | 07 §7 | MINOR |
| B5.9 | `display_list`, `hit_test`, `to_png`, `svg_to_png` (96 dpi thumbnails, 04 L403), `check_contrast`, `Error::{EmptyScene, MissingRole, ViewNotApplicable}` — agree. ✓ | — | — |

### B6. Format API (05 §5) vs 03 / 04 / 06 / 07

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B6.1 | **Validation-report JSON has three shapes.** 04 §6.9 L564: `"schema": "knot.report/1"`, `Issue { code: CheckCode (C01…S12), severity Error\|Warning\|Note, message{id,args}, location{kind,id?,x_mm,y_mm}, fixes[{id,label}] }`, Fluent ids `fab-c01-island`. 05 §6.8 L383: `"format": "knot-report", "format_version"`, codes `ISLAND`, `MIN_BRIDGE`…, `measured`, `limit`, fixes with `auto`, `params`, `summary { errors, warnings }`. 06 §6.12 L360: `Finding`, separate `errors: []`/`warnings: []` arrays (no Notes), `summary` without `nodes`/`scale_to_legal`. 10 M2 exit requires "validation report schema stable". | 04 §6.9, 05 §6.8, 06 §6.12 | BLOCKER |
| B6.2 | **Preset ids in three namespaces.** 04 §4 L270: `cricut_12x12`, `pet_190`, `generic_svg`, `screen`. 05 §4 L119–120, L158: `knot.cricut`, `knot.pet_190`, `knot.generic`, `knot.classic`. 06 §5.1 L240: `cricut`, `silhouette`, `generic-laser`, `axidraw`, `generic-plotter`, `carbide`. A saved Document cannot resolve against `shipped_profiles()`. | 04 §4, 05 §4/§6.5, 06 §5.1 | BLOCKER |
| B6.3 | Share URL fragment: 05 L200 `compact::url = base + "#" + code`, 05 §6.3 `https://studio.knotwork.cc/#K1…`; 06 L132/§6.8 `base + "#k=" + code`; 07 §10.6 `#k=<compact>`. | 05 §5, 06 §4.1, 07 §10.6 | MAJOR |
| B6.4 | Embedding payload: 04 L285/L588 `EmbeddingPayload { bytes, mime }` opaque, embedded in PDF attachment / 3MF part / DXF `999`; 05 offers only `EmbedPayload { metadata_xml, comment_block }` and `png_chunk -> Vec<u8>`. No producer for the generic payload. 04 C15 reads "the payload's declared fingerprint" from a payload it calls opaque. | 04 §5/§7, 05 §5 embed | MAJOR |
| B6.5 | Two Material/Profile parsers: 04 L350 `load_profile/load_material(json)`; 05 L223–224 `presets::parse_material -> Preset<MaterialDto>` with conversion "in knotwork-cli/knotwork-app". 05 L254 promises a 09 conformance test ("every fab setting has a DTO field") that 09 §3 does not contain; 05's `cut_stencil` DTO has `bridge_min` (a Material field in 04) and lacks `bridge_k`, `repeat_mm`, `cut_order`, `simplify_mm`, `mat_tiling`. | 04 §5, 05 §5/§4, 09 §3 | MAJOR |
| B6.6 | `CompactCode` type "comes from knotwork-format" (06 L163); 05 exposes only `String`. | 06 §4.1, 05 §5 | MINOR |
| B6.7 | 06 §6.8 "20×20 code ≈ 254 **base-64** characters" vs 05 §6.3 Crockford base32, 20×20 → 263 chars. | 06 §6.8, 05 §6.3 | MINOR |
| B6.8 | Fixture paths: 05 §8 `docs/spec/fixtures/1.0.0/`; 01 §8, 03 §8, 04 §8, 09 §2 flat `docs/spec/fixtures/`. | 05 §8, 09 §2 | MINOR |
| B6.9 | Break canonical order: 05 L159 sorted by `(y, x)`; 01 `BTreeMap<Pivot{x,y}>` iterates `(x, y)`. Conversion must re-sort; state it. | 05 §4, 01 §4 | MINOR |
| B6.10 | Polar/Free/Border DTOs (05 L142–152) vs 01 §4: no `Rosette`, no polar `masks`, break coords `[sector2, ring2, t\|r]` vs `PolarPivot{ring_edge, sector, along}`; Free `ctrl` points vs `bend: i8`; Border `repeats` (not in 01) and no `terminations`. 05 §10.8 flags as provisional. | 05 §4, 01 §4 | MINOR |

### B7. Platform traits (06 §4) vs 07 §10

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B7.1 | `Platform::detect/memory`, `caps.*` names, `Printer::print_pdf`, `OpenHint::{Dropped, Launch}` — all match. ✓ | — | — |
| B7.2 | 08 L353 uses `knotwork-platform` `KeyValue::put/get/delete(.., Checkpoint)`; 06 has `Prefs { get, set, remove }` over strings only. | 08 §6, 06 §4.1 | MINOR |
| B7.3 | QR ownership: 03 §5 L229 `qr_svg(text, module_mm)` in render (feature `qr`, "consumed by 06"); 06 L135 `qr_svg(url)` in platform via `qrcode`; 07 §11.2 bundles QR with "knotwork-fab emitters"; 05 §9 says "QR rendering (03/07)". | 03, 06, 07, 05 | MINOR |

### B8. CLI (06 §5) vs 10; batch ownership

| # | Mismatch | Refs | Sev |
|---|---|---|---|
| B8.1 | **`batch::SizeRun { base: Document }`** (04 L356, 06 L368) puts a knotwork-format type inside knotwork-fab; 00 §2 forbids fab→format and 04 §2 L11 repeats it. Also disagree on output: 04 §6.10 "yields one `SizeStep`"; 06 §6.14 "returns a Document per size". | 04 §5/§6.10, 06 §6.14, 00 §2 | BLOCKER |
| B8.2 | `Keep::{Gap, Width, Cells}` (04 L262) vs `--keep gap\|width\|none` (06 L213/226). | 04, 06 | MINOR |
| B8.3 | `Format`: 04 L137 `{Svg,Png,Pdf,Dxf,ThreeMf,Stl,Obj,Json}`; 06 L182 `{Knot,Svg,Png,Pdf,Dxf,Stl,ThreeMf,Glb,Tex,Json}` — `glb` accepted by CLI, unproducible by fab; `obj` producible, not accepted. | 04 §4, 06 §4.2 | MINOR |
| B8.4 | Purpose spelling: 06 `--purpose stencil` vs 05 `"cut_stencil"` vs 00 §4 `Purpose::CutStencil`. | 06 §5.1, 05 §4 | MINOR |
| B8.5 | 06 §2 lists subcommands `presets`, `import`; no 10 ticket covers them (M0-18 covers render/convert/random/analyze/schema/compact; M2-05 check; M2-09 batch/watch). | 06 §5, 10 | MINOR |
| B8.6 | Filename template grammar duplicated verbatim in 04 §6.10 and 06 §4.2 — consistent; 06 should cite 04 as owner. ✓ | — | — |

## C. Fixture names

### C1. Names used per spec vs 09 §2

Legend: ✓ = in 09 §2 table; ✗ = absent; ≈ = variant of a 09 name.

| Name as written | Where | 09 §2 | Note |
|---|---|---|---|
| `plait-2x3` | 01 §8, 02 §8, 03 §8, 05 §8, 08 §7, 09, 10 M1-01, 06 §8 | ✓ | Facts agree (1 Strand, 7 Crossings, 7₄) |
| `solomon-2x2` | 01, 02, 04, 05, 08, 09 | ✓ | see C2.1 |
| `frame-8x8-n2` | 01, 02, 05, 08, 09 | ✓ | 4 Strands everywhere (`2·gcd(0,2)`; 08 `FrameGcd{8,8,2,4}`) ✓; 09 "Used at S1, S2" omits S4 (05 §8 lists it) |
| `annulus-1x3-trefoil` | 01, 02, 05, 09 | ✓ | |
| `annulus-1.5x3-borromean` | 01, 09 | ✓ | |
| `annulus-1.5x3` | 08 §7 L363 | ≈ | drop of `-borromean` suffix |
| `annulus-3x8-polar` | 03 §8 L374 | ✗ | not in corpus |
| `free-triangle-trefoil` | 01, 02, 05, 09 | ✓ | |
| `trefoil-free` | 03 §8 | ≈ | reversed name |
| `masked-L-6x6` | 01, 02, 05, 08, 09 | ✓ | see C2.3 |
| `l-shape-6x6-n2` | 09 only | ✓ | not used by any module spec; 04 §8 "A Masked L-shape fixture" unnamed |
| `open-border-4x4` | 01, 09 | ✓ | |
| `open-terminations-4x4` | 03 §8 | ≈ | |
| `with-terminations-pair` | 01, 08, 09 | ✓ | |
| `with-terminations` | 05 §8 | ≈ | |
| `flip-one-crossing` | 01, 08, 09 | ✓ | |
| `mirror-4x4` | 09 only | ✓ | 01 §8 covers by property test; fine |
| `random-seed-42-12x8` | 09; 06 §8 (`--seed 42 --size 12x8 --density 0.3`) | ✓ | 01 §8 uses seeds 0..32 instead — add the named fixture to 01 §8 |
| `border-straight-12u` | 05, 09 | ✓ | |
| `stencil-plait-4x4-pet190` | 04 §8, 09 | ✓ | |
| `stencil-plait-4x4-pet360` | 04 §8 L599 | ✗ | |
| `plait-4x4` | 10 M2-01 | ≈ | should read `stencil-plait-4x4-pet190` |
| `stencil-6x6` | 03 §8 | ✗ | |
| `plait-20x20` | 03 §8 (size budgets, PerStrand stability) | ✗ | needed by 03 §8 and 07 §12 perf |
| `frame-5x7-breaks` | 03 §8 (PerBraid, 2 braids; PNG identity) | ✗ | |
| `ring-iso54-6mm` | 09, 10 M4-01 | ✓ | 04 §8 tests ISO 52/60/70 and never names 54; 09 §3 lists all four IDs — add 54 to 04 §8 or the three to 09 |
| `chart-14ct-bookmark` | 09 | ✓ | 04 §8 calls it "UC-14 fixture"; numbers agree (18×72 st, 32.7×130.6 mm, 3 Strands) |
| `with-presets-inline` | 05, 09 | ✓ | |
| `unknown-fields`, `newer-minor` | 05 §8 | ✗ | S4-only fixtures; 09 should list them |
| `allen-N` (`allen-3`, `allen-6`) | 08 §7 | ✗ | Templates used as fixtures |
| "the island fixture" | 06 §8 L389 | — | unnamed; name it (`stencil-plait-4x4-pet190` at Gap 0, per 04 §8 L610) |
| "a fixture with an Island" | 07 §12 L747 | — | unnamed |

### C2. Conflicting facts

| # | Fixture | Conflict | Refs | Sev |
|---|---|---|---|---|
| C2.1 | `solomon-2x2` | 02 §8 L279: "**four** bridges of width `g`". 04 §8 L598 counts **two bridge metrics per Crossing** (24 Crossings → 48), so 4 Crossings → **8** metrics. Islands: 04 §8 and 09 §2 agree on **5** (every enclosed face; Euler 6 faces); 02 §8 states no island count. | 02 §8, 04 §8, 09 §2 | MAJOR |
| C2.2 | `frame-8x8-n2` | No conflict: 4 Strands in 01, 08, 09. ✓ | — | — |
| C2.3 | `masked-L-6x6` | 09 §2 L26: "arbitrary L Mask; Strand count by trace". 08 §7 L363 asserts the `LShapeGcd` theorem fact is present for it — 08's own hypothesis check ("exact frame/L Mask", L341) means the theorem fixture must be `l-shape-6x6-n2` (09 L22). | 08 §7, 09 §2 | MAJOR |
| C2.4 | annulus naming | `annulus-1.5x3` (08) and `annulus-3x8-polar` (03) vs corpus `annulus-1.5x3-borromean` / `annulus-1x3-trefoil`. 03's 3-ring × 8-sector annulus is a distinct Design (gcd(6,8)=2 Strands) with no corpus entry. | 03 §8, 08 §7, 09 §2 | MINOR |
| C2.5 | `stencil-plait-4x4-*` | pet190 asserts `min_width_mm ≥ 1.5`; pet360 is run with `min_bridge = 1.0` "raised to 3.0" (04 L599). Thicker PET with a *lower* minimum is plausible (stiffer film) but is not traceable in the sections read — tag the two Material values with SRR confidence grades. | 04 §8 | MINOR |
| C2.6 | fixture file set | 09 L38 says every fixture has `fixture.png (300 dpi)`; 03 RasterOptions default is 96 dpi (see D). | 09 §2, 03 §4.2 | MINOR |
| C2.7 | corpus path | `docs/spec/fixtures/1.0.0/` (05 §8) vs flat `docs/spec/fixtures/` (01, 03, 04, 09). | 05 §8, 09 §2 | MINOR |

## D. Conflicting defaults and numbers

| # | Quantity | Value A | Value B | Verdict | Sev |
|---|---|---|---|---|---|
| D1 | Width default | 02 §4.2 L79 `CellRatio 0.30`; 07 §14.1 "0.3 cell" | 05 §4 L100 `knot.classic` preset `0.4 cell` | 05's shipped preset disagrees with the library default | MAJOR |
| D2 | Gap default | 02 L80 `WidthRatio 0.5`; 07 §14.1 "0.5 × Width" | 05 L101 `0.25 width` | same | MAJOR |
| D3 | Default Curve family | 02 §2 L11 "Tangent Bézier for screen and print; Arc-line for cutters"; 10 M0-02 tracer TB; 05 L99 `tangent_bezier` | 07 §14.1 new-Document default **Arc-line** | 07 is the outlier; 02 §10.3 still open | MAJOR |
| D4 | Outline / kerb width | 02 L81 `[WidthRatio 0.15]`, no bounds | 03 §10.1 `0.15·w` **floor 0.2 mm, ceiling 0.6 mm**; 05 L104 absolute `0.3 mm`; 07 §8 L602 high-contrast "0.3 mm Kerb" | Floor/ceiling exist only in 03's open question; 05 preset uses mm | MINOR |
| D5 | Crossing angle θ | 02 L83 `30..=60`, default 45; 02 §10.2 45 | 05 L99 `crossing_angle_deg: 45` (inside `curve_family`, not Style) | value agrees; location differs (B2.3) | MINOR |
| D6 | Fillet / turn radius | 02 L82 `Cusp::Round { r: CellRatio 0.34 }`; 02 §2 "fillet radius 0.34 cell" | 02 L90 `AlParams.turn_radius: CellRatio 0.5` | Two radii for two things; say so explicitly or unify | MINOR |
| D7 | `UserScale` | 02 L89 default 8 (5..=15); 02 §10.1 8 | 05 has `tension: 0.5` instead | 05 field does not exist in 02 (B2.3) | MINOR |
| D8 | Blend | 02 L89 `blend: bool` default true | 02 §10.5 "Blend weight proposed 0.5" | bool vs weight inside one spec | MINOR |
| D11 | PNG DPI | 03 L173 `RasterOptions.dpi` **96**; 04 L403 page-map thumbnail 96 | 06 §5.1 L241 `--dpi` **300**, 06 §10.7 300; 09 L38 `fixture.png (300 dpi)`; 02 §8/03 §8 parity at 300 | Library default ≠ CLI default; CLI goldens "pixel-equal via resvg" need one value | MAJOR |
| D12 | LOD thresholds | 07 §7 table: LOD 1 at zoom < 25 % or > 6 000 items; LOD 2 at < 10 % | 07 §14.15 "LOD forcing above 100" (grid size) | two triggers, both app-internal; consistent enough | MINOR |
| D13 | Fast-path threshold | 07 §6.2 L419 "≤ 900 **Pivots** (≈ 30×30)" | 30×30 has `2·900−60 = 1740` interior Pivots; 900 Pivots ≈ 21×21 | unit error (cells vs Pivots) | MINOR |
| D14 | Hit radii | 07 B1: ≥ 12 px mouse / ≥ 44 px touch; 07 §7 twin path when ribbon < 6 px | 03 `hit_test(.., tol_mm)` — no default | no conflict; 03 could state a default tol | MINOR |
| D15 | Max Grid | 01 §10.7 **1024**; 05 L69/L165 `cols, rows ≤ 1024`; 09 §3 bench 1000×1000 | 07 §14.15 resize limit **200** per axis; 00 §4 incremental budget stated for 200×200 | Not contradictory if 200 is the *resize control* limit and 1024-cell files still open; 07 must say so | MINOR |
| D17 | Bridge minimums | 04 §4 `bridge_k 0.25` (C); pet190 ≥ 1.5 (04 §8); 05 L124 `bridge_min 1.5 mm` | 04 §8 pet360 `min_bridge = 1.0`; 04 §6.10 tear-test `1.25 × smallest surviving` | 05 puts `bridge_min` on the stencil spec, 04 on the Material (B6.5); SRR grades not quoted in sections read | MINOR |
| D19 | History cap | 07 §6.3 L332 "default **64 MB**" | 07 §14.10 "64 MB desktop, **32 MB web**" | internal drift | MINOR |
| D21 | Compact code size | 05 §6.3 20×20 → 263 chars, base32 | 06 §6.8 "≈ 254 base-64 characters" | wrong alphabet and count in 06 | MINOR |

Agree without conflict (checked): autosave 30 s (06 §6.2/§10.1, 07 §2); 3-decimal SVG precision (00 §4, 02, 03, 04 §8) vs 6-decimal Document floats (05, different artefact); frame margin 15 / min 10 mm (04 §4/§6, 05 §4); kerf/inset/biarc tolerances (02 §4.2/§8, 04 §8, 09 §3); what-if 150 ms and `toggle_break` ≤ 1 ms (07, 01, 09); 100 mm scale bar (03, 04 §8); transfer line weights 0.25/0.35/0.5 (03, 04); paper margin 5 mm and tile overlap 10 mm (04, 05, 09).

## H. Recommended edits (resolve all BLOCKER / MAJOR)

1. **02 §4.2** — add `pub enum Purpose { Screen, Print, TransferSheet, CutStencil, Laser, Plotter, Cnc, Solid, Chart }` to knotwork-geom; **04 §4 L116** → `pub use knotwork_geom::Purpose;`. (B1.1)
2. **02 §5** — `layout(knot, style, purpose, emb, tol)` → `layout(knot, style, purpose, emb, tol, opts: &LayoutOptions { frame_margin_mm: Option<f64> })`; geom computes `frame = bounds.inflate(margin)` and fills `Scene.bridges`/`Scene.islands` when `purpose ∈ {CutStencil, Laser}`. **04 §6 L390 / §10.12** → delete `frame_rect(scene, spec)`; fab reads `scene.frame`. Add `pub frame: Option<Rect>` to `Scene` (02 §4.1). (B4.1, B1.3)
3. **04 §5 L304** — delete fab `islands(..)`; `StencilGeometry.islands: Vec<Island>` → `islands: &IslandGraph` (02's type) with `Island` fields moved into 02 `MaterialPiece { polygon_idx, area_mm2, centroid, touches_frame, nearest_material: Point }`. (B1.6)
4. **02 §5** — add `pub fn scene_with_items(base: &Scene, items: Vec<SceneItem>, bounds: Rect) -> Scene`; **04 §5 L311** `laser_svg(layered: &Layered, ..)` → `laser_svg(scene: &Scene /* from scene_with_items */, profile, opts)`; **04 §2 L19** cite it. (B1.2, B5.1)
5. **04 §4 L124** — `layer_map: LayerMap` → `layer_colours: knotwork_render::LayerColourMap` plus `dxf_layers: BTreeMap<Layer, { name, aci }>`; **03 §4.2 L143** add `pub hairline_mm: f64 /* 0.1 */` to `LayerPaint` or keep `stroke_width_mm` and have 04 §10.5 reference it. (B5.2)
6. **04 §6.9 L564, 05 §6.8, 06 §6.12 L360** — one shape, owned by 04, serialised by 05 `report_schema()`: envelope `{ "format": "knot-report", "format_version": "1.0.0", purpose, profile, material, size_mm, summary: <04 Summary incl. nodes, scale_to_legal>, issues: [Issue] }`; codes are 04's `C01…S12`; severities `error | warning | note`; fix objects `{ id, label, action }`. Delete 05's `ISLAND`-style code list and `measured/limit/auto/params`; delete 06's `errors/warnings` split and `"schema": "knot.report/1"`; 06 keeps `knot.error/1` for CLI failures only. (B6.1)
7. **05 §4 L119–120, L158, §6.5** — bundled preset ids are **bare** (`cricut_12x12`, `pet_190`, `generic_svg`); the `knot.` prefix is reserved for Templates, heads, units and *Style* presets only. **06 §5.1 L240** → list 04's ids verbatim (`lightburn|glowforge|xtool → Laser; cricut_12x12|cricut_12x24|cricut_knife|silhouette_svg|silhouette_dxf → CutStencil; carbide_create|vcarve|easel → Cnc; generic_svg|generic_dxf2000 → by --purpose`); drop `axidraw`, `generic-laser`, `generic-plotter`, `cricut`, `silhouette`, `carbide`. **05 L158** `knot.generic` → `screen`. (B6.2)
8. **04 §5 L356** — `batch::SizeRun { base: Document, .. }` → `batch::SizeBase { cell_mm, cols, rows, width_mm, gap_mm, surface_dia_mm: Option<f64> }`; `size_run(base: &SizeBase, sizes, keep) -> Vec<SizeStep>`. **06 §6.14 L368** → "the CLI rewrites the Document's Style/Source from each `SizeStep`". (B8.1)
9. **05 §5 L200 `compact::url`** → `base + "#k=" + code`; **05 §6.3 L312** example → `https://studio.knotwork.cc/#k=K1…`. (B6.3)
10. **05 §5 embed** — add `pub fn payload(doc, scene: Option<&Scene>, o) -> EmbeddingPayload { bytes: Vec<u8>, mime: &'static str, scene_fingerprint: Option<u64> }` (the canonical deflate+base64 body with header line); `svg_payload`/`png_chunk` become wrappers. **04 §6.9 C15** → "compares `payload.scene_fingerprint`". (B6.4)
11. **05 §4 L96–110** — rewrite the `style` block to mirror 02 §4.2 field-for-field: `family: { kind: "tangent_bezier", user_scale: 8, blend: true, schoenberg: null, meta_offset: "auto" }`, `crossing_angle_deg: 45`, `slide: 0.5`, `width`, `gap`, `outline: [ {value: 0.15, unit: "width"} ]`, `cusp`, `stroke: { kind: "ribbon", outline: … }`, `colouring: { kind: "per_strand", palette: "okabe_ito", overrides: {} }`, `construction: { grey_k, dot_radius, band_ratio }`. Add `cell: Quantity` to **02 §4.2 `Style`** and keep `cell_size` in 05 as its serialisation. (B2.3, B2.4, D5, D7)
12. **02 §4.2 L81 / 03 §4.2 L111–117** — delete `Style.outline: Vec<Quantity>`; make `Kerb { width: Quantity, colour: Paint }` and have `resolve()` produce `Scene.outline_mm` from `Style.stroke`. (B2.2)
13. **05 §4 L100–101** — `knot.classic` → `width 0.3 cell`, `gap 0.5 width`, matching 02 defaults; **07 §14.1** → "Tangent Bézier for Screen (02 §2)"; close **02 §10.3** and **§10.6** as decided. (D1, D2, D3)
14. **01 §4 L141 / §10.3** — `StrandFingerprint { crossings: u32, hash: u64 }` with `Display` = `"{crossings}:{hash:016x}"`; **05 L163** cite it. (B3.2)
15. **01 §4 L150** — `CompactModel { cols, rows, border: Border, global_flip, breaks: Vec<(Pivot, Break)>, masks: Vec<Cell> }` is canonical; **05 §6.3 L282** → same field names; `compact_model(&self) -> Option<(CompactModel, Vec<Loss>)>` in **01 §5 L183** if the loss list is wanted. (B3.3)
16. **01 §5 L175** — `apply_symmetric(&mut self, ops: &BTreeSet<SymmetryOp>, pivot, Break) -> SymmetricWrite { written: Vec<(Pivot, Break)>, reversing: bool }`. (B3.1)
17. **07 §6.2 L412, L418; §11.6 L726** — `SceneBuilder` → `LayoutBuilder`. (B5.7)
18. **03 §4.2 L173** — `RasterOptions.dpi` default **300**; 04 L403 passes 96 explicitly for thumbnails; 06 §10.7 cites 03. (D11)
19. **04 §5 L223–224 vs 05** — 05 `presets::parse_material/parse_profile` become the only parsers (they produce DTOs); **04 §5 L350** `load_profile/load_material(json)` → `Profile::try_from(ProfileDto)` / `Material::try_from(MaterialDto)` implemented in knotwork-cli/knotwork-app per 05 L254; **09 §3 S4** add the "every fab setting has a DTO field" conformance test; **05 §4 L124** `bridge_min` → `bridge_k`, add `repeat_mm`, `cut_order`, `simplify_mm`. (B6.5)
20. **02 §8 L279** — "four bridges" → "eight bridge metrics (two per Crossing), each of width `g`"; **08 §7 L363** `masked-L-6x6 → LShapeGcd` → `l-shape-6x6-n2 → LShapeGcd`. (C2.1, C2.3)
21. **09 §2** — add rows `plait-20x20`, `frame-5x7-breaks`, `stencil-plait-4x4-pet360`, `unknown-fields`, `newer-minor`, `allen-3`, `allen-6`; **03 §8 L374** rename `trefoil-free → free-triangle-trefoil`, `open-terminations-4x4 → open-border-4x4`, `stencil-6x6 → stencil-plait-4x4-pet190`, `annulus-3x8-polar → annulus-1x3-trefoil` (or add the 3×8 fixture to 09); **08 §7** `annulus-1.5x3 → annulus-1.5x3-borromean`; **10 M2-01** `plait-4x4 → stencil-plait-4x4-pet190`; **05 §8** `with-terminations → with-terminations-pair`; **06 §8 L389, 07 §12 L747** name the island fixture. (C1)
22. **05 §8 / 05 §6.2 vs 09 §2** — one layout: `docs/spec/fixtures/<format_version>/…` everywhere, or flat with versioned copies only under `fixtures/migration/`. (B6.8)

All remaining MINOR rows are one-line renames or cross-references; batch them into one editorial pass.

## M0-00 editorial pass (2026-10-25)

Applied: B1.4 (03 `SceneItem.z`, 02 authoritative), B1.5 (`PassKind` in 02/03), B2.5 (02 `Unit::Px { dpi }`), B3.6 (01 defers `Fact` variants to 08 §4.1), B3.7 (01 `pd_code -> Result`), B4.2 (02 refusal bound = 04's), B4.3 (05 `scene_fingerprint(scene)`), B4.4 (04 `fit_to_length` takes `FitCandidate`s), B5.3 (03: fab only sees an opaque payload), B5.4 (03/04 name their two `Labels` types), B5.5 (03: `pivot-x-y` ids are app-owned), B5.8 (07 passes `grey_k`), B6.3 (05 §5 `url` comment `#k=`), B6.6 (06: Compact code is a `String`), B6.7/D21 (06: 263 Crockford-base32 characters), B6.8/C2.7 (one layout `docs/spec/fixtures/<format_version>/<name>/fixture.*` in 01, 03, 04, 05 §6.2/§8, 06, 09), B6.9 (05 states the re-sort), B6.10/G5 (05 §4 "Other Source kinds" reconciled with 01 §4; grid and free implemented, polar/border/lattice reserved; 05 Q8 closed), B7.2 (08 uses `Prefs`), B7.3 (QR owned by 03 `qr_svg`; 05, 06, 07 point to it), B8.1 leftover in 06 §6.14 and 04 §6.10 (`size_run(&SizeBase, ..)`), B8.2 (`--keep gap|width|cells`), B8.3/B8.4 (06 §5.1 "Spellings"), B6.1 leftover in 06 §6.12 (`check` emits the `knot-report` document) and 04 §8 golden name, C1 (05 §8 `with-terminations-pair`; island fixture named in 06 §8 and 07 §12), D7 (05 style block mirrors 02), D8 (02 `TbParams.blend_weight`), D13 (07 fast path in cells), D19 (07 history cap per target), G10 (03 Q4 closed). The 05 §4 example was brought in line with what `knotwork-format` 0.1 writes (style, terminations, bare Material ids, a Break set that respects the Mask).

Implementation errata recorded as dated "Implementation notes (M0, 2026-10-25)": 01 §6.3/§6.4 (half-pass hands, Left-hand over rule, shadow chequerboard, isolated vertices, half rows, Validity lists), 02 §6.3 (K&C magnitude normalised to a circular arc), 02 §6.7/§10 Q9 (default Width 0.30 cell triggers `TouchingWidth`), 02 §6.8 (True trim = butt-capped halo), 03 §6.1/§6.5 (joins follow the Cusp), 03 §6.7/§8 (HighContrast contrast claim), 04 §6.2 (tile room 8 mm, footer 20 mm; transfer edges need True geometry), 05 §6.3 (`frame-8x8-n2` code; CRC escapes; Q4 kept open), 06 §5.1 (M0 flag status table).

Left open (owner decisions or later milestones): B2.6 (per-strand colour lives in both `design.overrides.strands` and `style.colouring.overrides` in the implementation — pick one before 1.1), B2.7 (per-vertex Cusp overrides kept verbatim until 02 defines them), B3.5 (08's M1 core functions), B5.6 (`DisplayItem.bbox`, G2), C2.5 (SRR grades for `pet_360`), C2.6 (`fixture.png` goldens live as crate snapshots for now), D4 (kerb floor/ceiling, G9), D6 (fillet vs turn radius), D14 (default hit tolerance), D15 (07's 200-cell resize limit vs the 1 024 file limit), the 09 conformance test "every fab setting has a DTO field" (pending M2-04; see 09 §3 S4).

## Resolved by the M1/M2 implementation (2026-10-26)

From the "Left open" list above: **B3.5** — `knotwork-core` implements 08's M1 functions (`Knot::explain`, `explain_pass`, `explain_strand`, `validity_facts`, `explain_break`, `applicable_theorem`, `known_knot`, `symmetry_fact`, `Design::without_breaks`); 01 §5 and 08 §4.1/§6 record the shipped names. **B5.6 / G2** — `DisplayItem.bbox` exists (03 §4.2) and the app culls with it (07 §7.2). **C2.5** — `pet_360` carries graded values in the bundled preset (thickness S, min Bridge 1.0 C, min feature S, kerf U). **D4** — Width-ratio kerbs are clamped to 0.2–0.6 mm by layout (02 §4.2), and fab's `ScaleToLegal` rewrites them in mm so the clamp cannot defeat a scale (04 §6.3 notes). **09 S4 conformance** — `knotwork-cli`'s `fabconv`/`toolconv` tests check every fab setting against its DTO and the bundled files against fab's shipped values (09 §3).

Also settled by the implementation: the validation-report fix shape (B6.1's `{ id, label, action }` became `{ id, label_id, params, auto, action }`, 04 §6.9, 05 §6.8); QR ownership (B7.3 assigned it to 03's `qr_svg`; it lives in `knotwork_platform::qr_svg` and `knotwork-render` has no QR, 03 §5 and 06 §6.8 notes).

Still open: B2.6, B2.7, C2.6, D6, D14, D15 (the app clamps typed sizes to 200 per axis; opening a larger file is untested).
