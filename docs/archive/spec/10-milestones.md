# 10 — Milestones and ticket breakdown

For present-day capabilities, see [feature status](../../feature-status.md) and
[release readiness](../../release-readiness.md). The ticket log below records
historical implementation decisions. The editor and its worksheet picker
offer only English. Six translations remain drafts, available for worksheet
review through the CLI.

Status: v1.0. Turns `brief.md` §8 into milestones with exit criteria and tracer-bullet tickets. Each ticket names its spec section(s), its seam, and the tickets it blocks. Ticket ids are stable (`Mx-nn`); a tracker can import this table.

## 0. Principles and review log

**2026-10-31 scope reduction:** M5-01's dedicated Classroom mode is retired.
The historical completion record below describes the former implementation;
M5-02's ordinary Studio learning, checkpoints and worksheets remain supported.

Deviations from `brief.md` §8 / D15 adopted in this plan (recorded so nobody "fixes" them back): PDF emission lands in **M0** (needed by the CLI and by M1's print path) rather than M1; Terminations (model) land in **M0-04** because the traversal needs them for Open borders, while the Terminations *library* stays M3-05; **M3 and M4 run in parallel** after M2. A persona review of the open questions (2026-10-24) produced four further changes: `--size` is physical and unit-mandatory with `--grid CxR` for cell counts (06 §5.1); the what-if hover preview is forced off in classroom mode (07 §5.3, 08 §5.10); iPad Safari in landscape is a supported **M1** configuration via the ≥ 1024 px layout (07 §4, M1-20); the worksheet generator moved from M5 to **M3-14**. The two consistency reviews (`REVIEW-interfaces.md`, `REVIEW-terms-traceability.md`) were applied on 2026-10-24 for all BLOCKER/MAJOR items; the remaining MINOR items (single-word term substitutions, cross-reference touch-ups, fixture-layout decision 05 §6.2 vs 09 §2) are tracked as ticket **M0-00 "Editorial pass from consistency reviews"**. M0-00 was applied on 2026-10-25 together with the M0 implementation errata (dated "Implementation notes (M0, 2026-10-25)" in 01, 02, 03, 04, 05, 06); items deliberately left open are listed at the end of `REVIEW-interfaces.md`.

| Id | Ticket | Spec |
|---|---|---|
| M0-00 | Editorial pass: apply MINOR items of both REVIEW files (terms T4–T15/T17; cross-references; `docs/spec/fixtures/<format_version>/` layout decision; 05 §4 Polar/Border/Lattice/StitchParams DTOs reconciled with 01 §4 and a 09 conformance test "every fab setting has a DTO field") | REVIEW-* §H |

### Principles

- **Tracer bullets first.** Each milestone opens with one thin end-to-end ticket that exercises the whole pipeline for the milestone's headline use case, then widens.
- **Libraries before UI.** Every feature lands in a crate with S1–S4 tests before the app exposes it (ADR 0001, principle 7 of the brief).
- **No milestone ships without its quality bar** (09 §6) and, for fabrication milestones, hardware-log entries.

## Status (historical snapshot, 2026-10-27)

Recorded from the repository (`git log`, the crates and `docs/device-matrix.md`); the spec errata found while implementing are dated "Implementation notes (M1/M2, 2026-10-26)" in 01, 02, 03, 04, 05, 06, 07 and 08.

| Milestone | Done | In progress / open |
|---|---|---|
| **M0** | M0-00 … M0-19 (libraries, CLI, fixtures, schema, docs, `dist` configuration; CHANGELOG `[0.1.0]`) | **M0-20 publishing is not done**: no `v0.1.0` tag or crates.io release. The project's previous reservations do not cover the new `knotwork-*` names. |
| **M1** | M1-01 … M1-23 implemented (commits `aed7d14` … `b2ac6ae`) | **Performance caveats** (07 §7.5, at 4× CPU throttling in headless Chromium as the Chromebook stand-in): 20×20 toggle → paint **69 ms** median — passes < 100 ms; 200×200 toggle **≈ 1.6 s** at ×4 against the 500 ms budget — **fails**; at ×1 it is **≈ 337 ms** — passes. **M1-20 device matrix**: only the automated headless-Chromium row and a macOS desktop launch are filled; every real-device row (Chromebook 4 GB, iPad Safari landscape, Windows 11 Chrome/Edge/Firefox, macOS Safari, Ubuntu Firefox, Windows/Linux desktop builds) is pending hardware and a tester, so the M1 exit (UC-01/02/04/05/21 on all engines and both desktops) is **not yet demonstrated**; macOS bundle unsigned; Windows/Linux bundles and their `.knot` associations not built. Smaller gaps (the nine resize anchors and inactive Breaks under Masks were fixed in `c033370`): `knotwork compact --qr` not added (the app's Share has the QR); `repair_single_strand` not implemented (Join uses `join_strands`); the browser e2e scripts and the origin grep are not in CI (07 §10.7, §12 notes); no ADR for the Fluent choice (07 §11 item 7) |
| **M2** | M2-01 (stencil tracer), M2-02 (islands, Bridges, offsets in geom), M2-03 (stencil pipeline and fixes), M2-04 (Materials, Profiles, Beds), M2-05 (validation engine, report, `knotwork check`), M2-06 (laser/plotter), M2-07 (DXF R13/R2000), M2-08 (two-layer sets, mat tiling), M2-14 (Tool presets, K01), M2-09 (`batch`, `watch`), M2-10 (Export dialog with Purpose → Profile → Material, validation panel and Fix), M2-11 (fit and calibration wizards), M2-13 (guides, dimensions, measure tool) | **Needs a human:** M2-12 hardware log round 1 (Cricut Maker, Silhouette Cameo, LightBurn + CO₂) — `hardware-log.md` has no fabrication entries yet |
| M3–M6 | **M3-02** (Polar annulus/disc/rosette, half-integer rings, embedding, `gcd(2p, q)` tests), **M3-03** (cylinder and torus wraps, unrolled drawing), **M3-13** (triangular, hexagonal and tilted lattices) — format 1.1, 01 §6.11 and 02 §6.1 implementation notes; **M3-04** (BorderSource along straight, rectangle, polyline and closed paths; Plait, Mitre, Bend and dedicated Corner units; fit candidates and `knotwork fit`), **M3-05** (Capsules with ports placed into Grids, mirrored placements turned over; Point, Loop, Merge and Zoomorph Terminations with the parity rule, `move_termination_by_one_pass`) — format 1.2, 01 §6.13 and 02 §6.1 implementation notes; **in the app** (07 §12.x, §13 implementation notes): M3-01, M3-06 – M3-09, M3-11 (copy/paste, layers, overrides, **Capsule placement**), M3-12, the editor side of M3-02/03/13 (with resize after creation) and **the Border and Terminations UI of M3-04/05** (File ▸ New Border, Unit and Corner-unit editors with canvas Breaks written through any repeat, Corner styles, fit candidates in mm, repeats, ends, Fit to length on Borders; Make Capsule from selection, library, Place with ports joined by adjacency, turn/mirror/move/delete; Point/Loop/Merge/Zoomorph on the Cut tool) | all M3 tickets implemented (M3-01 … M3-14; M3-10 and M3-14 in `244a5ea`); still open: the Polar construction sheet still to do (ring-size runs landed with M4-02); Pack-provided Capsules, SVG outline import for Borders, Free-graph Capsules and hosts, Zoomorph glyph drawing (M5) |
| **M4** | **M4-01, M4-02, M4-03** (Solid: `knotwork_geom::lift` with the Glassner blend; `knotwork_fab::solid` sweeps round, half-round, D, flat and rounded-rectangle sections along the lifted Centrelines on flat or cylinder surfaces, fused at Crossings and meshed as a closed two-sided height field — one shell, consistently oriented, no self-intersections (checked with FreeCAD 1.1 `Mesh`: `isSolid`, no non-manifolds, no self-intersections, one component), the cylinder seam exact and the inner diameter preserved; C13/C03/M01 printability with weight; 3MF (stored ZIP, `unit="millimeter"`, Document as a MustPreserve part), binary STL, OBJ, Blender curve script; Profiles `mesh_3mf`/`mesh_stl`/`mesh_obj`; `knotwork render --purpose solid --ring`, `knotwork batch --ring` (B5: nine files, Strand count per size), `knotwork check --purpose solid`; fixture `ring-iso54-6mm` — ID 17.188 mm measured vs 17.189; 04 §6.6 and 02 §6.12 implementation notes), **M4-06** (stitch charts: `knotwork_fab::chart` rasterises the Knot's routes to the stitch grid with Gap cuts, DMC legend, 24 greyscale symbols, backstitch, fabric table, page splits; `chart_pdf`, `chart_svg`, C14, Profile `chart_pdf`, fixture `chart-14ct-bookmark`; 04 §6.7 implementation notes), **M4-07** (knitting gauge with square cells and bottom-right counting; peyote, brick and loom bead layouts; word charts with parse-back; `knotwork render --purpose chart --mode … --format pdf\|svg\|png\|txt`; 04 §6.7 and 06 §5.1 implementation notes), **M4-09** (`Knot::pd_code` — arcs numbered along each component in Strand order, crossings `[a, b, c, d]` from the incoming under arc counter-clockwise on screen; crossing-free components omitted and listed, open, terminated, torus and crossing-free Knots `Unsupported`; knotwork-format `export::pd_code` in KnotTheory`, SnapPy and raw dialects plus `sage_snippet`; `knotwork analyze --pd-code --dialect`; trefoil, Solomon, 7₄ and Borromean codes checked against SnapPy 3.3 — 7_4/K7a6 and L6a4 identified, the trefoil and L4a1 by Jones polynomial and knot Floer homology, 01 §5 implementation note), **M4-04** (CNC: `cnc_outlines` — closed ribbon outlines joined per Strand piece, shared edges once; `cnc_centrelines` stopped `(w/2 + g + o)/\|sin φ\| + stop` short of every under-crossing, `stop` = `--stop` or w/2; `depth_table` and N01 per bit and stock; `cnc_inlay` — female pocket = the outline polygons, male mirrored and inset by the glue gap via `apply_offset(PencilInset)`, placed beside it; `cnc_layers` → `cnc_svg` / `cnc_dxf` with `OUTLINE`/`VCARVE`/`INLAY_F`/`INLAY_M` (R2000 layered); job fit incl. the plug; `knotwork render --purpose cnc --bit --stock --stop --inlay --format svg\|dxf`; 04 §6.5 implementation notes), **M4-05** (heightmap: RibbonBody footprint, heights from `lift_paths` per piece stretch with a distance-weighted blend, flat or rounded, 16/8-bit greyscale PNG with `pHYs` and a scale `tEXt`, feature `png`; `--format png --heightmap --px-per-mm --grey-bits --rounded`), **M4-08** (engrave shading: `hatch`/cross-hatch lines clipped exactly to the Region or ribbon polygons, `LaserSpec::shading`, `--shading --hatch-spacing --hatch-angle --hatch-inset`; nesting: `nest` with shelf and skyline bottom-left packers, spacing, margin, 0°/90°, sheets and utilisation, `nest_layered`, `sheet_svg`; `knotwork nest`; 04 §6.4 implementation notes) | M4-10 needs a human with a Glowforge, Carbide Create and an SLA printer (hardware log round 2); open from M4-04/05/08: no CAM import tested by hand (Carbide Create, VCarve, Easel not installed; the DXF and SVG were checked by Inkscape import), V-carve inlay depths are reported not cut, no G-code, no darker under-band in the shading, nesting by bounding boxes only (no true-shape nesting or part-in-hole), no per-Region heightmap ground levels; open from M4-01…03: no slicer run (none installed; FreeCAD imported every 3MF/STL), Torus/Disc surfaces, bails, per-strand shells with real clearance at Crossings, exact non-round sections in the Blender script, GLB; open from M4-06/07: brand bead colour tables, yarn quantities, Anchor threads, `closed_ends`, Strand colours from the Style (the CLI uses the default DMC cycle) |
| **M5** | **M5-01** (tracer: classroom-mode URL → locked 5×7 plait, predict 1 → reveal with Okabe–Ito colouring, numbered Strands, ringed Crossings and construction playback; hand-in Compact code with Copy and QR; teacher controls; sessionStorage-only state; zero requests after load; load → interactive 1.7 s at CPU ×4 — `tests/e2e/classroom.ts`), **M5-02** (bundled pack embedded and `.knotpack` user packs; lesson runner with checkpoints and resume in classroom mode and the editor; exercise runner; corpus browser; Allen Templates on the Templates page; Worksheet dialog with three-level sets through `worksheet_set` and Fluent text in en/hu) — 07 §13 and 08 §5.10 implementation notes, **M5-03** (Pattern packs in `knotwork-format`: `pack.json` with templates, presets, lessons, exercises, corpus and i18n lists, conventional folders scanned when a list is absent, `pack::read` from Entries with extras, one id space per pack, `resolve` with later packs shadowing earlier ones, deterministic `pack::write`; typed `LessonFlow`, `ExerciseTemplate`, `CorpusEntry`, `Checkpoint`, `AnswerSource::compute` and `HiddenAnswer::check` through `knotwork-core`; `validate_pack`; `pack_schema`; `knotwork pack validate\|list\|thumbs`, `knotwork schema pack\|lesson\|exercise\|corpus`; the default pack `packs/knotwork-default` with the six-step flow and seven exercises, en + hu), **M5-04** (five Schematic corpus entries with catalogue citations and image licence notes — Lindisfarne f. 26v, Aberlemno 3, Nigg, Hilton of Cadboll, Govan as the Non-alternating example; Allen's eight elementary knots `knot.allen.1`–`8`, fixtures `allen-3` and `allen-6`), **M5-09** (`knotwork_core::classify_symmetry`: dihedral class of a Grid's Break set with each element's weave effect, the seven one-sided frieze groups of a Border Unit; `knotwork analyze --symmetry`) — 08 §5.6–§5.9 and §4.6 implementation notes, **M5-06** (Zoomorph glyphs: `knotwork_geom::Glyph` with a neck port, the built-in CC0 heads/tail/foot, references `id[;mirror][;rotate=deg]`, `fit_glyph` at the end frame — neck = Width, tangent-continuous, upright — `Role::Glyph`/`GlyphEdge`, render groups, stencil windows; `heads/*.json` glyph files in packs; `knotwork glyphs list|show`, `--pack`; app glyph picker), **M5-07** (variable width — taper, swell/pinch, per-Strand profiles, `WidthTrack`, local-Width halos and trims, Painted outlines; deformation — Envelope, Arc, FlowField, the `Warp` hook, Centrelines warped before Ribbons; `knotwork_core::shape_fill` and `knotwork fill`; format 1.3; app Style presets and New Shape fill from underlay) — 02 §6.15, 01 §6.13 and 05 §6.5/§4 implementation notes; **M5-08** (thermal-transfer preset — `ThermalSpec` on the Transfer sheet: roll/Letter/A4 media, 300/203 dpi, mirror, black lines in mm, turned along the feed, split into registered pieces, C05/T01 checks, 1-bit PNG pieces and PDF, Profile `thermal_transfer`, `knotwork render --thermal`; layered export — `layered_images`, per-layer PNGs, `write_psd` checked by a PSD reader in the tests and macOS ImageIO; `--format psd|zip`, `--layered`), **M5-05** (Welsh, German, Spanish, French and Italian as **drafts**: every app message and the bundled pack in seven languages, `locales/STATUS.md` + `i18n::REVIEWED` with a "(draft)" suffix in the picker, per-language glossaries, six-category Welsh plurals with numeral mutations, plural-category lint, locale number formats, worksheets and `knotwork worksheet --lang` in every language — 07 §9 implementation notes), **M5-10** (Style effects — Ribbon/Region patterns as SVG `<pattern>`s, Bevel bands, 3D-look tones from the lift, format 1.4; Region fills, so Region colouring draws; mock previews — painted wall, stitched chart, engraved wood/metal; `--preview`; app Effects fieldset and Export ▸ More outputs, e2e `effects.ts`) — 03 §6.10/§6.11, 04 §6.2/§6.5/§6.7, 02 §5 and 05 §4 implementation notes
| **M6** | **M6-01** (optional server — `apps/knotwork-server`, binary `knotwork-server`, `publish = false`: axum 0.8 render API through the knotwork-wasm `api` module — `POST /v1/render` (svg/png drawings byte-identical to `knotwork render`, pdf/dxf/3mf/stl/obj through `api::export`), `/v1/analyze` (the `knotwork analyze --json` body, reproduced from the library calls since the CLI is binary-only), `/v1/validate` (`knot-report`), `GET /v1/compact/{code}.svg\|png`, `/healthz`; `knot.error/1` envelopes; work budget (grid side, Crossings, PNG pixels), 16 MiB body limit, render worker pool with timeouts, per-owner/per-address token-bucket rate limit, CORS off by default; private storage behind operator-issued API tokens hashed at rest, `Store` trait with an atomic-write filesystem backend and an in-memory one, own-only listing (404 without a token), quotas; single-Document share links (256-bit tokens kept as SHA-256, optional expiry, revocation) served as a script-free page under a hash-pinned CSP with `noindex` and `no-referrer`; no gallery, index or browse route; Containerfile; CI job `server` with live CLI parity over every fixture) — `apps/knotwork-server/README.md`; **M6-04** (animation — `knotwork-render` feature `anim`: `frames` with Reveal by Strand / by Crossing and Travel markers, empty first frame and the static drawing last, `to_gif` with one global NeuQuant palette from the last frame and `to_apng`; `knotwork render --format gif|apng --anim …`; app GIF/APNG in Export ▸ More outputs) — 03 §6.8 implementation notes; **M6-05** (pattern-pack exchange — `knotwork_format::pack::archive` deterministic `.knotpack` writer and defensive reader (zip-slip, symlinks, duplicates, CRC, ZIP64/encryption refused; 64 MiB, 4096 members, ratio 100), `content_sha256` seal over the canonical file list, manifest `homepage`/`min_app_version`/`content_sha256`, licence, namespace and compatibility warnings in `validate_pack`, preset version policy `presets::reconcile` with `Notice::PresetVersionDiffers`; `knotwork pack new|build|info|install|uninstall` and the installed list in `<presets-dir>/packs` whose Presets `render`/`check` resolve; app `/packs` page — installed list with seal and shadows, enable/disable, export, import with the report first, Save my work as a pack — and pack Style presets in the Style panel; example community pack `packs/examples/acme-corners`; `docs/reference/packs.md`; e2e `packs.ts`); **M6-02** (bindings — `crates/knotwork-wasm`: the binding-neutral `api` module and the `knotwork-wasm` npm package built with wasm-bindgen 0.2.129 `--target web` + `wasm-opt` by `scripts/build.sh`, hand-written `index.js`/`index.d.ts` with `init()` and a `KnotworkError` class; `crates/knotwork-py`: the `knotwork` Python module, PyO3 0.30 abi3 for CPython ≥ 3.9, built by maturin, with `knotwork.pyi`; both expose load, convert, grid, random, compact encode/decode/url, analyze with Explain facts, render SVG/PNG in the five Views, validate and export; byte parity with the CLI tested in Node and pytest; CI jobs `bindings-js` and `bindings-py`) | M6-03 blocked here: mobile builds need Xcode (only the command-line tools are installed) and the Android SDK (absent), so `dx bundle --platform ios|android` cannot run on this machine; M6-05: the app keeps imported packs in Prefs (`localStorage` on the web), at most 1 MiB each (no IndexedDB pack store in `knotwork-platform`), imports one `.knotpack` (no folder) and does not yet apply the preset version policy when opening a Document (the CLI applies it in `check` only — `render` takes Material and Profile from flags); installed packs' Zoomorph glyphs reach the CLI only through `--pack`; Capsules travel inside Template Documents, not as pack items resolved by id; the content hash is integrity, not authenticity (no signatures); SPDX ids are checked for shape, not against the SPDX list; the new strings are machine-assisted drafts in hu, cy, de, fr, it, es; M6-01: the tokens file is read at start-up only (restart to add or revoke a token), no per-owner self-service (tokens come from the operator), share listing and revocation scan every link (fine for a private server, not for thousands of owners), the Containerfile has not been built here (no Docker daemon), PDF/DXF and fabrication exports use the bindings' library defaults (no `--tile`, two-layer sets, art outputs), render timeouts free the request but not the CPU (the worker finishes its job), and nothing is deployed; M6-02: nothing is published (npm, PyPI) and no release job builds the packages; the wasm module is 4.5 MB (1.7 MB gzipped) with PDF, raster and every Purpose in one bundle (no feature-sliced builds); `export` covers Print/Transfer PDF, Cut stencil, Laser, Plotter, CNC and Solid with library defaults and a subset of the CLI's flags (no two-layer sets, mat tiles, thermal, chart, art outputs, size runs, user preset files or `--pack` glyphs); wheels built and tested on Linux (CI) and macOS only; M6-04: the GIF palette comes from the last frame only (03 §6.8), so a colour that only appears mid-animation is mapped to its nearest; ByCrossing visits Crossings along Strand 0 then the others (no user order); True-geometry Scenes reveal piece by piece; frames are rendered one after another (no progress in the app, which fixes 4 s at 12 fps and ≤ 150 dpi); no WebP/MP4 |
 | Allen Nos. 1, 2, 4, 5, 7, 8 unverified against the plates (08 §9 Q5); no corpus entry reviewed (all Schematic); M5-05: `cy`, `de`, `es`, `fr`, `it` (and `hu`) are machine-assisted drafts with no native reviewer (08 §9 Q4 unmet; `apps/knotwork-app/locales/STATUS.md`), no Welsh corpus entries, no `en-XA` pseudo-locale, worksheet strings were limited to the stroke font's characters — *closed by ADR 0010/0011 (2026-10-28)*: worksheets set text in the embedded Atkinson Hyperlegible Next (`ß ç œ ¿ ¡ ŵ ŷ ő ű` set; `✓`/`✗` are words in print, `≡` the one stroke fallback); the chart key pages and the box wrap still to follow, and the UI's dyslexia web font is not yet bundled; classroom mode on a real 4 GB Chromebook not measured (headless Chromium at CPU ×4 stands in); `worksheets/*.worksheet.json` in packs not read; no folder import of packs (one `.knotpack` file); two-sided (Cromwell) frieze classification of the knot; M5-06/07: glyphs are drawn on top and not trimmed by under-gaps (a head on a stub that ends under a Crossing floats beside it), Point tips still differ between Painted (butt) and True (pointed), heightmap/two-layer stencils ignore glyphs, no `1.3.0` fixture yet, the app does not re-derive when packs change, deformation does not warp the Construction sheet's cell lines, the shape fill has no density gradient or boundary-only (Wall-along) ring option and its 5 000-vertex cap comes from an O(n²) Delaunay; M5-08/10: thermal output not tried on a printer (Brother PJ, tattoo printers) and A4's 203.2 mm printable width unverified; the PSD not opened in Photoshop, Procreate or GIMP (none installed; macOS ImageIO reads it but reports 72 dpi); layers are raster only (no vector layers) and Painted drawings are layered in True mode; hatch angles snap to 0/45/90/135; the bevel is 1–8 opaque bands, not a continuous gradient; effects skip variable-width Strands, glyphs, the Skeleton and the Construction sheet; the lift index of the 3D look is built in one step (not budgeted on very large knots); previews are procedural (no photographic textures) and the stitched preview ignores the fabric count's hole spacing beyond the stitch pitch
 |

**Open decisions for the owner.**

1. **crates.io publishing (M0-20).** Confirm the `knotwork-*` names and publish the libraries in dependency order. Decide whether to publish `knotwork-cli` and `knotwork-platform`. The optional `knotwork-server` is built from the repository or its Containerfile (`publish = false`).
2. **Welsh vs Hungarian.** M1 shipped `en` + `hu` as 10 §M1 required, but 07 §9.5 schedules `cy` for M2 (the Welsh-medium teacher persona, 08) while this file lists Welsh under M5-05 with de/fr/it/es. Decide whether `cy` is the next language (and who translates and reviews it, 08 Q4) or stays in M5. *M5-05 (2026-10-27):* both now ship, together with de/es/fr/it, as machine-assisted drafts; what remains open is **who translates and reviews** (`cy` first, per 08 §9 Q4, then `hu` — Tamás — and the others) before `REVIEWED` in `apps/knotwork-app/src/i18n.rs` lists them.
3. **CSP `'unsafe-eval'`.** The web build needs `script-src 'unsafe-eval'` because Dioxus 0.7's `document::eval` builds a `Function` (07 §10.7). Accept it, or budget replacing every `document::eval` (ours and Dioxus's `set_title`) with `wasm-bindgen` snippets.
4. Also pending outside the agents' reach: the real-device rows of the device matrix (the ADR 0005 canvas-fallback decision waits for the W1 Chromebook numbers) and macOS signing/notarisation.

## M0 — Foundations (crates + CLI)

Exit: `cargo add knotwork-core knotwork-geom knotwork-render knotwork-format` works from crates.io at 0.1; `knotwork render plait.knot -o plait.svg` and `knotwork random --seed 42` are reproducible across OSes; S1/S2/S4 suites green; JSON Schema published; licence files in place.

| Id | Ticket | Spec | Seam | Blocks |
|---|---|---|---|---|
| M0-01 | Workspace skeleton, licences (MIT OR Apache-2.0, CC0 assets), CI matrix, cargo-deny | 00 §2, 09 §5, ADR 0008 | — | all |
| M0-02 | **Tracer:** Grid 2×3 → Scaffold → Knot → Tangent Bézier Scene → SVG string; `knotwork render` end to end | 01 §6.1–6.4, 02 §6.1–6.3, 03 §6.1, §6.5, 06 §5 | S1–S3 | M0-03… |
| M0-03 | `GridSource` with Breaks, Masks, Open/Closed; Break → Wall mapping; odd sizes; half-integer rows (`rows: Half`, 01 §6.1 item 8) | 01 §4, §6.1 | S1 | M0-05, M1-* |
| M0-04 | Medial traversal with all four Edge states; Terminations as strand ends; `check_invariants` | 01 §6.3, §6.13 | S1 | M0-06 |
| M0-05 | Face 2-colouring over/under; Flip; Global flip; grid parity oracle test | 01 §6.4 | S1 | M0-06 |
| M0-06 | Regions, Stats, Validity; theorem property tests; fixture corpus v1 | 01 §6.5–6.6, 09 §2 | S1 | M0-08 |
| M0-07 | `KnotBuilder::step` incremental build; performance bench 1000×1000 | 01 §6.15 | S1 | M1-04 |
| M0-08 | `toggle_break` prediction via passage-state union-find; ±1 law tests | 01 §6.7 | S1 | M1-06 |
| M0-09 | Symmetry orbits, `apply_symmetric` with reversing flag, turned-over tests | 01 §6.9 | S1 | M1-08 |
| M0-10 | `join_strands` (symmetric orbit search) and Jablan minimal join | 01 §6.8 | S1 | M1-07 |
| M0-11 | `random(spec, ChaCha8)` with A&T filters, single-strand constraint, mask; determinism job | 01 §6.10, ADR 0006 | S1 | M0-15 |
| M0-12 | Stable strand identity (`strand_identity_match`, fingerprints) | 01 §6.14 | S1 | M1-05 |
| M0-13 | `Embedding` for Grid; crossing frames; Tangent Bézier family with meta points; Arc-line family | 02 §6.1–6.4 | S2 | M0-14 |
| M0-14 | Cusps (Pointed, Round, Ogee, Polygonal); Ribbons with culling; Painted plan; True geometry with provenance and shared-edge dedup | 02 §6.6–6.8, §6.11 | S2 | M0-16, M2-02 |
| M0-15 | Document JSON v1 + DTOs + canonical writer + schema + migration registry; Compact code v1 | 05 §4, §6.1–6.3 | S4 | M0-17, M1-02 |
| M0-16 | SVG writer (plain + Inkscape flavour), DisplayList, Views Finished/Skeleton; painted draw order; PNG via resvg; goldens | 03 §6.1–6.6 | S3 | M0-17, M1-03 |
| M0-17 | Embedding payload in SVG/PNG + extraction with checksums | 05 §6.4, 03 §6.5 | S3/S4 | M1-10 |
| M0-18 | CLI: `render`, `convert`, `random`, `analyze --json`, `schema`, `compact`, `presets list/show`, `import` (own format + Compact code; other importers M1-22); exit codes; `--help` snapshots | 06 §5–6 | CLI | M2-09, M1-22 |
| M0-19 | Docs: crate READMEs with compiling examples; format reference; CLI reference | 09 §4 | — | release |
| M0-20 | Publish 0.1 to crates.io; `dist` for CLI binaries | 06 §7 | — | M1 |

## M1 — Editor MVP (web + desktop)

Exit: UC-01, UC-02 (basic), UC-04, UC-05, UC-21 pass on web (Chromium, Firefox, Safari incl. iPad Safari in landscape) and desktop (Windows, macOS, Linux); en + hu; keyboard-only UC-01/UC-05; axe-core clean on Editor; 20×20 toggle → paint < 100 ms on the reference Chromebook; autosave/recovery works; nothing leaves the device.

| Id | Ticket | Spec | Seam | Blocks |
|---|---|---|---|---|
| M1-01 | **Tracer:** Dioxus shell + Editor route rendering `plait-2x3` from DisplayList on web and desktop | 07 §2, §7, 10 | app | M1-* |
| M1-02 | `knotwork-platform` traits; native impl (rfd, atomic writes, prefs); web impl (FS Access → download, IndexedDB autosave); contract tests | 06 §4, §6.1–6.4 | platform | M1-09 |
| M1-03 | Canvas: pan/zoom, rulers mm, hit-testing by ids, hover Strand highlight, LOD, culling | 07 §5.1, §5.3, §7 | app | M1-04 |
| M1-04 | Grid tool reducer: tap-to-cycle, Shift reverse, drag paint with parity snap, Mask paint/flood, marquee | 07 §5.2, §6 | app | M1-05 |
| M1-05 | Derivation graph with yielding (`KnotBuilder::step`, `LayoutBuilder::step`), identity-stable colours | 07 §6 | app | M1-06 |
| M1-06 | Status bar: Strand count, Validity badge with Explain popover, counts; what-if hover preview (pref) | 07 §5.3, 08 §5.1–5.3 | app | — |
| M1-07 | Join strands action; resize keeping Breaks; border Open/Closed | 07 §5.2 | app | — |
| M1-08 | Symmetry toggles with ghosts and Global flip offer | 07 §5.2 | app | — |
| M1-09 | Document lifecycle UI: new/open/save/download/autosave/recover/recent; dirty state; capability-driven labels | 07 §5.13, 06 §6.1–6.2 | app | — |
| M1-10 | Export dialog (Screen/Print Purposes): SVG/PNG with embedding; copy SVG to clipboard | 07 §5.10, 03, 05 | app | — |
| M1-11 | Style panel: Width/Gap with units and decimal comma, family, Cusp, colours/palettes, stroke style; live preview; **Style presets load/save/reset (05 §6.5; FR-25)** | 07 §5.7, 02 §4.2, 05 §6.5 | app | — |
| M1-12 | View switcher: Finished, Skeleton, Construction sheet, X-ray | 07 §5.8, 03 §6.4, 02 §6.13 | app | — |
| M1-13 | Print pipeline: krilla PDF true scale, tiling with overlap/crop/registration marks, 100 mm scale bar, mirror, transfer-sheet preset; Print dialog | 04 §6.2, 07 §5.11 | S3, app | — |
| M1-14 | Templates (bundled): plait, frame, cross, window, rings, trefoil, Solomon; thumbnails | 07 §5.9, 08 §5.9 (Allen later) | app | — |
| M1-15 | Undo/redo op log with history panel | 07 §5.6, §6 | app | — |
| M1-16 | Share: Compact code, URL, QR | 07 §5.12, 06 §6.8 | app | — |
| M1-17 | Accessibility: keyboard Pivot cursor, live regions, palettes, reduced motion, dyslexia preset; axe-core | 07 §8 | app | — |
| M1-18 | i18n: Fluent, en + hu, number/unit formatting | 07 §9 | app | — |
| M1-19 | PWA: manifest, service worker, no network after load; CSP; desktop bundle via `dx` | 07 §10, 06 §6.9 | app | — |
| M1-20 | Device matrix smoke + performance measurement — includes **iPad Safari landscape** (edit, autosave, download, print-to-PDF via share sheet) as a supported M1 configuration | 09 §3, 07 §12 | — | release |
| M1-21 | Random dialog: RandomSpec fields, seed echo/copy, symmetry, single-strand toggle, mask from current Masks (FR-06 UI) | 01 §6.10, 07 §5.15 | app | — |
| M1-22 | Importers: celtic-knot-maker URL, TikZ `celtic`, rspencer ASCII, font-tile text, Knotter; `ImportReport`; CLI `import --from`; app "Import…" (FR-85) | 05 §6.6, 06 §5 | S4, CLI, app | — |
| M1-23 | Printable dot grids and counts caption (FR-51 M part; worksheet generator levels L2/L3 + answer key follow in M3-14) | 08 §5.5, 02 §6.13 | S3, app | M3-14 |

## M2 — Fabrication pack 1 (stencil, laser, plotter)

Exit: UC-03 (straight/rectangle), UC-06, UC-07, UC-08, UC-09 pass; hardware log has entries for Cameo, Maker, LightBurn + CO₂; validation report schema stable; `knotwork check` exits non-zero on failure.

| Id | Ticket | Spec | Seam | Blocks |
|---|---|---|---|---|
| M2-01 | **Tracer:** `stencil-plait-4x4-pet190` → Cut stencil with `pet_190` → validated SVG that opens at size in Silhouette Studio | 04 §6.3 | S3 | M2-* |
| M2-02 | Islands graph, Bridge metrics, pencil/kerf offsets in geom | 02 §6.8–6.10 | S2 | M2-03 |
| M2-03 | Stencil pipeline: frame, windows, checks, fixes (scale-to-legal, widen, add bridge, merge), registration marks, cut order, complexity budget | 04 §6.3 | S3 | M2-05 |
| M2-04 | Materials and Profiles: preset schema, shipped data, confidence/tested_by, user overrides | 04 §4, 05 §6.5 | S3/S4 | M2-03 |
| M2-05 | Validation engine + JSON report + schema; CLI `check` | 04 §6.9, 06 §5 | S3 | M2-10 |
| M2-06 | Laser/plotter export: layer maps, LightBurn palette, Glowforge rules, kerf Baked/Cam, forbidden-construct filter, bed fit | 04 §6.4 | S3 | — |
| M2-07 | DXF writer: R13 flat and 2000 layered; `to_arc_polyline` | 04 §6.4, 02 §6.11 | S3 | — |
| M2-08 | Two-layer stencil sets; mat tiling with numbered tabs; cutter gates | 04 §6.3 | S3 | — |
| M2-09 | CLI `batch --sizes`, `--keep`, filename templates; `watch` | 06 §5, 04 §6.10 | CLI | — |
| M2-10 | Export dialog: Purpose → Profile → Material, validation panel with clickable issues and Fix buttons, Force | 07 §5.10 | app | — |
| M2-11 | Fit-to-field and fit-to-length wizards (straight/rectangle Borders), tool-aware warnings, calibration wizards (pencil offset; tear-test record) | 04 §6.8, §6.10, 01 §6.12 | S1/S3, app | — |
| M2-12 | Hardware log round 1 (Cameo, Maker, LightBurn) | 09 §7 | — | release |
| M2-13 | Guides, dimensions and measure tool in mm (FR-33 remainder; rulers/snapping/locale input shipped in M1-03/M1-11) | 07 §5.1, §5.7 | app | — |
| M2-14 | Tool-aware constraint presets for carving tools and swivel knife (FR-67 scope beyond cutter gates) | 04 §4, §6.3 | S3 | — |

## M3 — Layout pack

Exit: UC-03 along curved outlines, UC-18 (Ribbon without taper), Free-graph editing, Polar Sources, construction playback, UC-17 worksheet generation (single sheets).

| Id | Ticket | Spec |
|---|---|---|
| M3-01 | **Tracer:** Free-graph triangle drawn in the app → trefoil → SVG | 01 §6.2, 07 §13 sketch |
| M3-02 | Polar/annulus/disc constructors with half-integer rings; embedding; tests vs gcd(2p,q) | 01 §6.11, 02 §6.1 |
| M3-03 | Cylinder/torus wraps | 01 §6.11 |
| M3-04 | BorderSource along polyline/closed/imported outline; Corner units; fit candidates | 01 §6.12, 02 §6.1, 04 §6.8 |
| M3-05 | Capsules with ports; Terminations library (Point, Loop, Merge) | 01 §6.13 |
| M3-06 | Free-graph tools in the app (add vertex, edge chain, Edge state, move, relax, pin) | 07 §13 |
| M3-07 | Sandbox mode UI for Flip and open strands; Validity explanations | 01 §6.4, 08 §5.3 |
| M3-08 | Construction playback (Bain's eight steps) and Explain panel | 08 §5.4, §5.2 |
| M3-09 | Pen/touch support; tablet layout | 07 §13 |
| M3-10 | Box wrap and depth annotations (print) | 04 §6.2 |
| M3-11 | Copy/paste, layers, per-element Style overrides, Capsule placement UI (FR-37) | 07 §13 (sketch to extend), 01 §6.13 |
| M3-12 | Reference-image underlay UI (FR-38; platform side in M1-02 `import_file`) | 07 §13, 06 §4 |
| M3-13 | Triangular / hexagonal / tilted lattices (FR-08 remainder) | 01 §6.11, 02 §6.1 |
| M3-14 | Worksheet generator: levels L2/L3, answer-key page, 10 mm check bar, en/cy headers, dyslexia preset — pulled forward from M5 because it reuses M1-13's Print text layout and is the teacher persona's adoption trigger (persona review 2026-10-24) | 08 §5.5, 04 §6.2 |

## M4 — Material packs (3D, CNC, textile)

| Id | Ticket | Spec |
|---|---|---|
| M4-01 | **Tracer:** `ring-iso54-6mm` → manifold 3MF that slices | 04 §6.6, 02 §6.12 |
| M4-02 | Lift + sweep cross-sections; ring sizing systems; size runs; printability checker; STL/OBJ | 04 §6.6 |
| M4-03 | Blender hand-off (curves) | 04 §6.6 |
| M4-04 | CNC: outlines, stopped centrelines, V-bit depth report, inlay pairs | 04 §6.5 |
| M4-05 | Heightmap PNG | 04 §6.5 |
| M4-06 | Stitch-grid mode: tiles, chart pipeline, legend, page splits, backstitch | 04 §6.7, 01 §4 (StitchParams) |
| M4-07 | Knitting gauge mode; bead modes with word charts | 04 §6.7 |
| M4-08 | Engrave shading fills; sheet layout/nesting | 04 §6.4 |
| M4-09 | PD code export and SageMath snippet | 01 §5, 05 §6.7 |
| M4-10 | Hardware log round 2 (Glowforge, Carbide Create, SLA printer) | 09 §7 |

## M5 — Education and art

| Id | Ticket | Spec |
|---|---|---|
| M5-01 | **Retired 2026-10-31:** dedicated Classroom mode removed; shared learning remains in Studio | 07 §N, 08 §5.10 |
| M5-02 | Worksheet *sets* and lesson-flow integration (differentiated packs, checkpoints, exercises wiring) — the generator itself moved to M3-14 | 08 §5.5–5.7 |
| M5-03 | Lesson flows and exercises as Pattern-pack files | 08 §5.6–5.7, 05 §6.5 |
| M5-04 | Historical corpus (initial entries with citations and licence notes); Allen's eight knots | 08 §5.8–5.9 |
| M5-05 | Welsh (cy) + de/fr/it/es localisation | 07 §9 |
| M5-06 | Zoomorph Terminations with user heads (neck port); glyph library | 01 §6.13, 02 §6.15 |
| M5-07 | Boundary-following shape fill; flow-field/envelope deformation; tapered Ribbons; variable width | 02 §6.15, brief D12 |
| M5-08 | Thermal-transfer preset; layered PSD / per-layer PNG | 04, brief E29/F3 |
| M5-09 | Symmetry classification report (frieze/dihedral) | 08 §4 |
| M5-10 | Mock previews (painted wall, stitched, engraved); pattern fills, bevel, 3D-look (FR-23/FR-24 S parts) | 03 §6.4, §6.7, 02 §4.2 |

## M6 — Platform add-ons

| Id | Ticket | Spec |
|---|---|---|
| M6-01 | Optional server: render API reusing crates; private storage; single-document share links (no gallery) | ADR 0007 |
| M6-02 | `knotwork-wasm` npm package with TypeScript types; PyO3 package | 06, brief FR-103 |
| M6-03 | Mobile builds | 07 |
| M6-04 | Animation frames, GIF/APNG | 03 §6.8 |
| M6-05 | Pattern-pack exchange as files; community packs | 05 §6.5 |

## Dependencies between milestones

M0 → M1 → M2 → {M3, M4} → M5 → M6. M3 and M4 can proceed in parallel once M2's validation engine and Material presets exist. The personas most eager to adopt are served in order: developer (M0), carver and teacher-at-home (M1), stencil maker and laser/CNC hobbyist (M2), leatherworker and tattoo artist (M3/M5), jeweller and textile designer (M4), classroom (M5).
