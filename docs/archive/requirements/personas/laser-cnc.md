# Persona interview — Marcus, laser & CNC hobbyist / Etsy seller

Status: persona response to `overview.md` and `features.md` draft v0.1. In-character; facts marked **[verified]** were checked against vendor docs, **[guess]** are my shop numbers or recollection.

## 1. Profile

Marcus, 42, Ohio. IT day job; Etsy shop (~400 orders/year) selling coasters, signs, boxes, ornaments, inlays and wall-art lattices in Celtic knotwork. Machines: 60 W Chinese CO₂ (Ruida, LightBurn), Glowforge Pro at the makerspace, Shapeoko 4 with Carbide Create (VCarve Desktop occasionally). Tools today: $49-unlocked web knot generator, Inkscape, Illustrator. Comfortable in a terminal; not a Rust programmer.

## 2. Current workflow

1. **Generate** in the web tool: grid, breaks, ribbon width. Export SVG. (~10 min)
2. **Fix in Inkscape.** The export is visual, not geometric: the under-gap is a white stroke painted over the lower strand. Ungroup, Stroke-to-Path, Union, Break Apart, delete the fakes. Open contours everywhere; Close Path with tolerance still misses some. Adjacent regions share an edge emitted twice, so the laser double-burns and chars. (45–90 min; the real cost.)
3. **Layers.** None. I recolour by hand: red = cut, blue = score, black = engrave.
4. **Kerf.** LightBurn offsets closed shapes only, and mine aren't closed after step 2, so I scale instead and the fit is wrong. Glowforge has no kerf setting; I offset manually.
5. **Lattice check.** Test-cut in 3 mm ply; two background islands fall out. Back to step 2.
6. **Resize.** Customer wants the 4" coaster at 3.5". Gap should stay ~2 mm for strength but everything scales, so I regenerate and repeat 2–5.
7. **CNC.** Import into Carbide Create. No centrelines exist, so I V-carve the ribbon outline; depth wanders and under-crossings don't stop cleanly.

A new SKU costs an evening; a size variant an hour. Both should be minutes.

## 3. Reaction to the vision

"Provably valid weave" doesn't move me — I've never shipped a wrong knot, only uncuttable ones. But "true over/under geometry, cut/score layers, mm units … behind a $49 paywall" is exactly my pain, so you've done the homework. The line that sells it: *"material rules for each built in."* If the tool knows a 2 mm bridge in 3 mm ply is the floor and refuses to export below it, I'm in.

Worry: 90 features, web-first, three front ends. Get the boring export right before polar grids or animation and I'll pay for the rest.

## 4. Feature review

**Must-haves (top 10)**
- **E4** — layered SVG/DXF, cut/score/engrave separated, kerf compensation. The whole product for me.
- **E3** — island / floating-piece detection and auto-fix; same algorithm is my one-piece lattice check.
- **E5** — V-carve centrelines, ribbon-edge paths, stop-cut hints at under-crossings.
- **E1** — real mm/in everywhere; no px, no 96-DPI surprises.
- **F1** — clean SVG grouped by layer, mm viewBox, no duplicate shared edges.
- **H2** — CLI `render`/`batch` so a size run is one command.
- **C2** — ribbon width and under-gap in mm, independent of scale.
- **A7** — strand count; "single strand" goes in the listing.
- **G1** — one document I can re-render at any size for years.
- **B6** — dimensions and snapping in real units while editing.

**Nice-to-haves:** A3 polar (round coasters, ornaments); A5 capsules/borders with corners (sign frames); E8 exact-length borders; A10 random with single-strand constraint; B9 templates; C6 skeleton view; E2 poster tiling; B5 undo; H3 crates (if someone builds an Inkscape extension on them).

**Don't-cares:** A8, D1–D4, C7, G4–G6, B12, E7, F2 (TikZ/ASCII imports), A13, A11 zoomorphs (pretty, not my buyers).

**Objections:**
- Web/WASM first: my laser PC is offline on purpose (Ruida over USB, no updates mid-job). Desktop must be first-class, not "later".
- No visual tricks in fabrication output. One white stroke faking a gap and I'm back in Inkscape.
- Valid weave ≠ cuttable part. Validation must be about material, not topology.
- Kerf must be per layer and per profile: Glowforge has no kerf field, LightBurn only offsets closed shapes.

## 5. Missing features and new ideas

- **Machine export profiles** `--profile lightburn|glowforge|carbide|vcarve|generic` setting layer names, colours, stroke behaviour. Proposed defaults: SVG groups `id="cut"` stroke `#FF0000`, `id="score"` stroke `#0000FF`, `id="engrave"` fill `#000000` no stroke; 0.1 mm hairline; DXF layers `CUT`/`SCORE`/`ENGRAVE`. Glowforge reads each colour as an operation, stroke = cut/score, fill = engrave **[guess — recalled, not verified]**, so one file should serve both.
- **Kerf baked into geometry** as an option: `--kerf 0.15` offsets cut paths outward by half-kerf (holes inward) for machines without a kerf field. My numbers: 60 W CO₂ on 3 mm Baltic birch ≈ 0.15–0.20 mm, Glowforge Proofgrade ≈ 0.2 mm, 3 mm acrylic ≈ 0.1 mm **[guess]**.
- **Shared-edge deduplication.** Every boundary emitted once; `knotwork check` reports zero coincident segments.
- **Material validation report** in mm against a preset (3 mm ply: bridge ≥ 2 mm, ribbon ≥ 3 mm; 0.25 mm Mylar: bridge ≥ 1.5 mm **[guess]**): min ribbon, min gap, min bridge, loose-piece count. Non-zero exit on failure.
- **Lattice mode:** islands removed or bridged, under-gaps become bridges, output is one outer contour plus holes.
- **Engrave shading:** fill regions per strand segment with an optional darker band on the under-strand near each crossing (hatch density or greyscale PNG at stated DPI). Regions on the same fill layer must not overlap or LightBurn's even-odd fill leaves holes.
- **V-carve rules:** centreline per segment, stopped short of under-crossings by gap + half bit width. Depth = w / (2·tan(θ/2)) for ribbon width w and bit angle θ: 90° → w/2, 60° → ≈ 0.87·w. Warn when depth > stock − 1 mm.
- **Inlay pairs:** female = ribbon outline pocket; male = mirrored outline offset inward by glue gap (0.05–0.1 mm **[guess]**); or start-depth/flat-depth params for Carbide Create's V-carve inlay.
- **Batch sizes** `--sizes 76mm,89mm,102mm` with a rule for what stays fixed (gap) and what scales (ribbon).
- **Sheet layout:** N copies on a 495 × 279 mm Glowforge or 600 × 400 mm CO₂ bed, spacing ≥ 2×kerf.

## 6. Physical/technical constraints

- LightBurn's Kerf Offset applies only to **closed shapes** on Line-mode layers and inverts direction for nested shapes; their vernier test example gives a 0.0575 mm offset (≈ 0.115 mm kerf). Open contours silently get none. **[verified]** <https://docs.lightburnsoftware.com/2.2/Guides/Test-KerfOffset/>
- In LightBurn each colour is a layer/operation; Fill mode needs closed shapes; overlapping shapes on the **same** Fill layer leave the overlap *unengraved*, on **different** layers it is engraved *twice*. **[verified]** <https://docs.lightburnsoftware.com/2.2/GetStarted/ColorsAndLayers/>
- Carbide Create imports SVG and DXF; free Core includes pockets, contours, V-carving, engraving and a V-carve inlay toolpath; heightmap import is Pro-only — so E5's heightmap PNG helps fewer people than its centrelines. **[verified]** <https://carbide3d.com/carbidecreate/>
- Glowforge Pro/Plus are 40–45 W CO₂; only Pro has passthrough. **[verified]** <https://glowforge.com/tech-specs> Bed ≈ 495 × 279 mm **[guess]**.
- Shapeoko 4 Standard ≈ 445 × 445 mm **[guess]**; common V-bits 60° and 90°.

## 7. Platform preferences

Desktop first (Windows on the laser PC, macOS for design), fully offline, no account. Web is fine for sending a customer a preview. Designs are my product: no cloud upload by default, telemetry opt-in only. No collaboration needed. Open-source core is a strong trust signal on the LightBurn and Shapeoko forums; I'd pay $30–60 one-time for a polished desktop build or profile packs, never a subscription. English only is fine; mm *and* inches both required (buyers think inches, machines think mm).

## 8. User stories

**US1 — Laser-ready coaster.** I run `knotwork render coaster.knot --profile lightburn --size 89mm --kerf 0.15 -o coaster.svg`.
*Accept:* opens in LightBurn with exactly three layers and mm dimensions; all paths closed; zero duplicate segments; kerf applied; no cleanup.

**US2 — One-piece lattice** in 3 mm ply.
*Accept:* `knotwork check --material ply3` reports 1 connected piece, min bridge ≥ 2 mm, lists islands with an auto-fix; export refused (non-zero exit) on failure unless `--force`.

**US3 — Size run** at 3", 3.5", 4" with a constant 2 mm gap.
*Accept:* one command, three validated files; ribbon scales, gap stays 2.0 ± 0.05 mm.

**US4 — V-carve sign**, 90° bit, 6 mm ribbon.
*Accept:* DXF layer `VCARVE` of open polylines ending short of under-crossings; report gives depth 3.0 mm and warns if stock < 4 mm; imports into Carbide Create without rework.

**US5 — Inlay pair**, walnut in maple.
*Accept:* two SVGs, male mirrored and offset by my glue gap; contours correspond within 0.02 mm after offset.

## 9. Questions back to the team

1. Will desktop ship in the same release as web, and will it run with no network at all?
2. Is kerf a pre-export geometry operation, a per-layer attribute, or both?
3. Does "stencil island detection" run on the *material* graph (what's left after cutting), not the strand graph? They differ.
4. How will you avoid duplicate shared edges in the SVG when adjacent regions are rendered as separate fills?
5. Can fabrication presets (material, kerf, bridge minimum) be stored in the document so a re-render a year later matches?
6. Will the CLI emit a machine-readable (JSON) validation report?
7. What's the first milestone — honestly, is E4/E3/E5 in it or after polar grids?

## 10. Five-line summary

Marcus loses an evening per design cleaning fake-geometry SVGs for laser and CNC.
He needs true closed geometry, three named layers, kerf, and real mm — nothing else matters until that works.
One-piece lattice validation and V-carve centrelines with depth logic would replace two test cuts per SKU.
He runs offline desktop machines and distrusts web-only, subscriptions and telemetry.
Nail E4, E3, E5, E1 and H2 and he switches tools the same week.
