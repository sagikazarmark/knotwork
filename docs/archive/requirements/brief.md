# Knotwork — requirements brief (v0.2)

Status: input-gathering complete; this brief is the hand-off to the detailed specification. It consolidates the owner's goals, the research corpus (`docs/archive/research/`), nine persona interviews (`personas.md`, `personas/`), and two supporting technical studies (`research-rust-dioxus-stack.md`, `research-fabrication-export.md`). Everything marked **Proposed** is a recommendation for the owner to confirm or overturn; nothing is frozen.

Companion files: [`overview.md`](./overview.md) (vision), [`features.md`](./features.md) (full feature list A–J with IDs used below), [`personas.md`](./personas.md) (who wants what, and the demand votes).

---

## 1. Vision and product principles

**Knotwork** is an open-source, Rust-native toolkit and application for designing, rendering, analysing and fabricating Celtic knotwork and related interlace: reusable library crates; a Dioxus GUI that runs identically in the browser and as a desktop app; a CLI; and an optional, switch-off-able web service.

Principles derived from the research and confirmed by the personas (numbering updated 2026-10-24 after the owner's review; 1–4 unchanged):

1. **Correct by construction, honest about exceptions.** The model is a planar graph with a rotation system; every closed design is a provably alternating weave (Mercat; Gross & Tucker Thm 3.6; CelticGraph Thm 4.1). Validity is a *reported property*, not a lock: deliberate non-alternating crossings, open strands and terminations are allowed, flagged, explained, and only block exports whose physical target requires closure.
2. **The grid is a view; the graph is the model.** Rectangular grids, polar rings, triangular lattices, borders, shape fills and meshes are constructors over one model, so every feature (symmetry, counting, repair, export) works on all of them.
3. **Real-world units are the floor.** Ribbon width, under-gap, rulers, exports and presets are in mm (or inches, or stitches). Nothing is defined in pixels.
4. **Fabrication output is true geometry.** On screen, under-gaps may be painted; in SVG/DXF/3MF they are real boundaries: closed, de-duplicated, layered, kerf- and bridge-aware, validated against the material before export.
5. **Platform-independent core; web and desktop are thin layers.** As much as possible lives in platform-neutral crates. The web build is a primary platform (it is how most people will generate an SVG); the desktop build is the same code in a native shell for people who need offline machines and local files. Both ship together; neither is "the" platform.
6. **Local-first and private by default.** Files on the user's device; "load" means reading a local file in the browser without it leaving the browser; no accounts, telemetry or third-party assets in the core. There is no public gallery. A server (render API, private storage) may exist later as an add-on and is not part of the first milestones.
7. **Libraries first; the GUI is a client.** Every algorithm lives in a crate with a stable, documented API, deterministic results and property tests; the CLI is a thin wrapper; nothing in `crates/` depends on Dioxus.
8. **The export purpose defines the geometry.** On screen, under-gaps may be painted; every export is produced for a declared purpose (screen/print, transfer sheet, cut stencil, laser, plotter, CNC, 3D, chart), and that purpose selects true-geometry generation, layer structure, units, validation rules and purpose-specific settings. Fabrication output is never a visual trick.
9. **Ship the maker's loop early.** Edit → count → print at scale → cut/carve is the loop that converts users; bindings, server features and collaboration come after it works.

---

## 2. Users

Nine segments were modelled (details and demand votes in `personas.md`): wood carver (P1), stencil maker (P2), leatherworker (P3), jeweller/3D (P4), laser & CNC (P5), textile chart designer (P6), tattoo/graphic designer (P7), teacher/illuminator (P8), developer/generative artist (P9).

Shared core across all nine: units + clean layered export + true-scale print + live strand count + grid with borders. Segment heads: stencil (P2), laser/CNC (P5), 3D (P4), textile (P6), education (P8), free-form/zoomorphic (P7), library/CLI (P9). Universal blockers: web-only, browser storage as primary save, upload-by-default, painter's tricks in cut files, no stated licence, unstable format.

Validation step before the detailed spec: confirm the three highest-variance assumptions with real users — (a) stencil makers' willingness to use a non-Inkscape tool if export is clean, (b) jewellers' acceptance of a swept-cross-section solid versus Blender, (c) teachers' Chromebook constraints and worksheet formats.

---

## 3. Use cases

Each use case names its personas and the acceptance criteria they stated. "AC" = acceptance criteria; priorities are assigned in §4.

| ID | Use case | Personas | Key acceptance criteria |
|---|---|---|---|
| UC-01 | **Design a grid knot with live feedback** — place/cycle breaks, paint walls, mask cells, see strand count and alternation update, highlight a strand on hover | P1 P6 P8 all | Count updates < 100 ms on 20×20; hover highlights the whole strand; tap cycles crossing → H → V; resize keeps fitting breaks |
| UC-02 | **Fit a knot to a field** — enter field size, margin, strand width → candidate cell counts with exact resulting size | P1 P2 P3 | ≥ 2 candidates with size to 0.1 mm; later margin change rescales without losing breaks |
| UC-03 | **Fit a border to an exact length with corners/terminations** — belts 1,100 × 38 mm with buckle/hole exclusions; 743 mm rail; 320 × 220 mm cover; 300 × 80 mm stencil | P3 P1 P2 P6 P8 | Integer repeat candidates within ±5 % stretch or a spacer; closes within ±0.5 mm; identical corner capsule at all four corners; termination editable; bounding box = request ±0.1 mm |
| UC-04 | **Make it one strand** — show "1 strand" live; one action joins strands preserving alternation; printable statement | P3 P4 P1 P5 | Repair proposes nearest single-strand variant with a diff; count is live |
| UC-05 | **Print at true scale** — A4/A3/Letter, poster tiling with 10 mm overlap and crop/registration marks, mirror, 100 mm scale bar, line weights in mm, construction lines in light grey | P1 P3 P8 P6 P7 | Printed 100 mm bar measures 100 ± 0.5 mm; PDF is vector; "fit to page" cannot silently rescale; transfer preset has no fills |
| UC-06 | **Produce a validated stencil** — pick material preset (e.g., 190 µm Mylar / Cameo); bridges, islands, pencil offset, registration validated; export SVG + DXF that open at exact size | P2 | Export disabled until zero errors; each error links to location; preset change re-validates; Cricut profile blocks > 5,000 paths and offers mm-tolerance simplification; no text/clip-paths/gradients |
| UC-07 | **Two-layer over/under stencil set** with shared registration and junction overlap | P2 | Separate files, identical registration holes, overlap default 0.75 mm, composite painted preview |
| UC-08 | **Laser-ready layered file** — `knotwork render coaster.knot --profile lightburn --size 89mm --kerf 0.15` | P5 P3 P2 | Exactly three layers (cut/score/engrave) in mm; all paths closed; zero duplicate segments; kerf applied or left to CAM per profile; under-gaps omittable from the score layer |
| UC-09 | **One-piece lattice / material check** — `knotwork check --material ply3` | P5 P2 | Reports connected pieces, min bridge, islands with auto-fix; non-zero exit on failure unless `--force`; JSON report |
| UC-10 | **Size run** — 3", 3.5", 4" with constant 2 mm gap; ring sizes ISO 50–66 in 2 mm steps | P5 P4 | One command; gap stays 2.0 ± 0.05 mm; ring inner diameter within ±0.02 mm of the ISO table; strand width ±0.05 mm; strand count per size |
| UC-11 | **V-carve / inlay** — centrelines stopped at under-crossings, depth = w/(2·tan(θ/2)), stock warning; male/female inlay pair | P5 P1 | DXF layer `VCARVE` of open polylines imports into Carbide Create unchanged; inlay contours correspond within 0.02 mm after offset |
| UC-12 | **Ring, bangle or pendant as a printable solid** — band width, strand ≥ 0.8 mm, gap ≥ 0.4 mm, bail opening 4 mm | P4 | Single watertight manifold 3MF (mm unit, metadata); silver preset check passes; width measured along the surface; inner diameter preserved |
| UC-13 | **Hand-off to Blender/Rhino/Affinity/Procreate** — curves at 1 unit = 1 mm; SVG re-import round-trips; layered PSD/PNG for Procreate | P4 P7 | No rescaling on import; named groups `outline/fill/shading/stencil-line`; PSD layers survive Gallery Import |
| UC-14 | **Stitch chart** — 14-count, cell 6, ribbon 2, gap 1, 3×12 plait, closed ends → PDF chart | P6 | 18×72 stitches; bold lines every 10; centre arrows; legend with DMC codes and counts; finished size 3.3 × 13.1 cm; no ambiguous crossing on a greyscale print |
| UC-15 | **Knitting band / peyote bracelet** from the same design — gauge-true cells; offset bead chart + word chart | P6 | Floats > 7 flagged; tubular repeat check; even/odd count |
| UC-16 | **Classroom session** — classroom-mode URL, no login, 5×7 plait, predict-then-reveal | P8 | Loads < 5 s on a 4 GB Chromebook; no network calls after load; reveal uses a colour-blind-safe palette; keyboard-only path with screen-reader announcements |
| UC-17 | **Worksheet set** — differentiated A4 PDF with dot grid, partial constructions, answer key, Welsh/English headers, 10 mm check bar | P8 | Three levels; answer key on a separate page; true scale |
| UC-18 | **Fill a silhouette / tapered armband** — raven outline; top 31 cm, bottom 27 cm, height 6 cm | P7 | No strand crosses the outline; edge strands follow it; seam matches; flat pattern ≤ 208 mm wide at 1:1 300 dpi, mirror toggle |
| UC-19 | **Own zoomorph head as terminal** | P7 | Neck = ribbon width ±5 %; odd-parity warning; head stays an editable group |
| UC-20 | **Library and CLI in a pipeline** — `cargo add knotwork-core knotwork-geom`; `knotwork random --seed 42 …`; plotter centrelines; tileable PNG; glTF | P9 | `knotwork-core` builds `--no-default-features` on `wasm32-unknown-unknown`; identical sha256 across Linux/macOS/wasm32; path count = strand count and vpype `linemerge` is a no-op; tile edges wrap pixel-exact; glb imports into Blender 4 / Godot 4 |
| UC-21 | **Save, reopen years later, share a link** | all | Document opens unchanged across versions; compact code reproduces a grid design; nothing uploaded without an explicit action |

---

## 4. Functional requirements

Priority: **M** must (first usable release), **S** should (next), **C** could (later), **W** won't for now. Source tags: O owner, R research, P# persona. Feature IDs refer to `features.md`.

### 4.1 Model and topology (`knotwork-core`)
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-01 | Planar-graph model with rotation system; per-edge state {cross, flipped, wall-along/contract, wall-across/delete}; loops and multi-edges; stable generational IDs; serde | M | R, P9 (A1) |
| FR-02 | Rectangular grid constructor: p×q cells, primary/secondary breaklines mapped to delete/contract per the verified dictionary; open/closed borders; cell masks; odd counts and non-square cells | M | R, P1 P6 (A2, A19) |
| FR-03 | Medial traversal with the local over/under rule (face 2-colouring / parity); strands with stable identity; counts of strands, crossings, regions; gcd/parity checks; ±1 toggle prediction without re-tracing | M | R, P1–P9 (A7) |
| FR-04 | Single-strand tools: join (orbit search) and algorithmic repair (passage-state union-find), deliberate split | M | R, P3 P4 (A9) |
| FR-05 | Symmetry operations on break sets (mirror H/V/4-fold, rotation 2/4/n-fold, translation) with weave-consistency reporting and one global flip | M | R, P2 P6 P8 (B3) |
| FR-06 | Seeded random generation: density, wall-length distribution, symmetry group, rejection filters (tails, ladders, donuts), single-strand constraint, "fill this shape" (mask) | M | R, P9 P7 (A10) |
| FR-07 | Validity as a reported property (sandbox mode): non-alternating, open strands and terminations allowed and explained; closure required only where the target demands | M | P7 P8 P3 (A16) |
| FR-08 | Other lattices: polar (annulus, disc, half-integer rings), triangular/hexagonal, tilted; cylinder/torus identifications | S | R, P1 P4 P7 (A3) |
| FR-09 | Free graph editing (vertices, edges, curved edges, relaxation with pins) on the same model | S | R, P7 (A4) |
| FR-10 | Capsules/encapsulation; border units with corner solutions; repeat along a path; terminations library | S | R, P3 P1 P2 (A5, A17) |
| FR-11 | Weave modes: plain, per-crossing flip, twill 2/2 and other periodic weaves | C | R (A6) |
| FR-12 | Knot invariants (PD code, Kauffman/Jones) and small-knot identification | C | R (A8) |
| FR-13 | Zoomorphic terminals (paired termini, even parity, user heads with neck ports, spines/forces) | C | R, P7 (A11, F6) |
| FR-14 | Boundary-following shape fill; flow-field/envelope deformation; tapered band solver; variable ribbon width with hand-drawn control | C | P7 (A14, A15, A20, A18) |
| FR-15 | Image-to-knot (bitmap → walls; diagram → graph extraction) | C | R (A13) |
| FR-16 | Key patterns and spirals as sibling modules | W | R (A12) |

### 4.2 Geometry and rendering (`knotwork-geom`, `knotwork-render`)
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-20 | Curve families: arc+line and tangent-first Bézier at launch; Glassner tables, Hobby, Catmull-Rom pluggable via a `CurveFamily` trait; controls for crossing angle (30–60°), tension, meta-point offset | M (two families) / S (rest) | R, P9 (C1) |
| FR-21 | Ribbon width and under-gap as unit quantities (mm, in, ratio-of-width, stitches); crossing slide; cusp styles pointed/round/ogee/polygonal; corner sharpening | M | R, P1–P7 (C2) |
| FR-22 | True ribbon geometry: offset centrelines, cull self-overlaps, geometric under-gaps (not paint tricks) producing closed polygons with provenance (cut/score/engrave) via integer-exact booleans | M | R, P5 P2 (E15) |
| FR-23 | Stroke styles: single, double-line kerbs, stacked outlines, fills; colour per strand, per braid, region/background; palettes; transparency | M (basic) / S (patterns, bevel, 3D-look) | R (C3, C4) |
| FR-24 | Views: finished, skeleton/centreline, construction sheet (dots + breaks + bands), X-ray, stencil preview, mock previews (painted wall, stitched, engraved) | M (first three) / S (rest) | R, P8 P1 P2 P6 (C6, C10) |
| FR-25 | Style presets and user style packs | S | R, P3 P6 (C5, G9) |
| FR-26 | Animation (strand travel, reveal) and GIF/APNG export | C | R (C7) |

### 4.3 Editing and UI (Dioxus app)
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-30 | Grid mode: tap-to-cycle pivots, drag-to-paint walls, region paint/erase, rubber-band, keyboard nudge, resize keeping breaks | M | R, P1 P6 P8 (B1) |
| FR-31 | Live indicators: strand count, alternation state (green/amber), hover-highlight strand, what-if preview | M | R, P1 P8 (B10) |
| FR-32 | Unlimited undo/redo with history panel | M | R, P8 (B5) |
| FR-33 | Rulers, snapping, guides, dimensions and a measure tool in real units; locale-aware numeric input with unit suffixes | M | P2 P3 P4 P5 (B6, B15, B16) |
| FR-34 | Fit-to-field and fit-to-length wizards (field size/margin/strand width → cell counts; length/width/exclusion zones → repeat candidates with stretch tolerance or spacer) | S | P1 P2 P3 (B17, E9) |
| FR-35 | Template/preset gallery (plait, frame, cross, window, rings, trefoil, Solomon, Allen's eight elementary knots; historical corpus with citations later) | M (basic) / S (corpus) | R, P2 P3 P8 (B9, D6) |
| FR-36 | Graph mode editing UI | S | R, P7 (B2) |
| FR-37 | Selection, multi-select, copy/paste, capsules, layers, per-element style overrides | S | R (B4, B7) |
| FR-38 | Reference image underlay; sketch import | S | R, P7 (B8) |
| FR-39 | Accessibility: keyboard-only editing of every pivot, screen-reader announcements ("row 3, column 4: horizontal break; strands: 2"), high-contrast and colour-blind-safe palettes, reduced motion, dyslexia-friendly preset, scalable UI | M | P8 (B11) |
| FR-40 | Localisation: en at launch; hu, cy, de, fr, it, es via Fluent; community translations | M (en, scaffold) / S (others) | O, P1 P7 P8 (B12, H10) |
| FR-41 | Pen and touch: pressure/palm rejection in the web app; responsive layout; iPad PWA with reliable local saving | S | P7 P3 P6 (B13, H8) |
| FR-42 | Retired 2026-10-31: dedicated Classroom mode; lessons and predict/reveal remain in Studio | — | P8 (B14) |
| FR-43 | Cuttability/density check at a requested size ("legal at ≥ N mm") | S | P2 (B18) |

### 4.4 Analysis and education
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-50 | Counts panel; consistent gcd convention (p×q *cells*, Fisher & Mellor / Gross & Tucker) surfaced identically in UI, construction sheet and worksheets | M | R, P8 (D1, D7) |
| FR-51 | Construction playback (Bain's steps) and printable dot grids | S | R, P8 P1 (D2) |
| FR-52 | Explain panel (why over/under is forced; what a break does; gcd rule; why a weave fails) | S | P8 (D3) |
| FR-53 | Worksheet generator, lesson flows, exercises | C | P8 (D5, D4) |
| FR-54 | Symmetry classification (frieze/wallpaper groups) | C | R (D1) |

### 4.5 Fabrication (`knotwork-fab`)
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-60 | Units and paper: mm/in document units; A4/A3/Letter/Legal/Tabloid; printable margin; DPI | M | O, all (E1) |
| FR-61 | Print at true scale: vector PDF, poster tiling with 10 mm overlap and crop/registration marks, mirror-for-transfer, 100 mm scale bar per page, "print at 100 %" instruction, transfer-sheet preset (0.25/0.35/0.5 mm lines, no fills, edges-only/centreline-only, stop-cut ticks), construction-line grey/non-photo-blue controls, depth annotations | M (core) / S (transfer presets, annotations) | O, P1 P3 P8 P7 (E2, C8, C9, E32) |
| FR-62 | Stencil mode: ribbon as closed cut outlines; under-gaps as bridges with per-material minimum width (and optional max length); island and floating-piece detection on the *material* geometry with applied fixes (scale-to-legal first, then widen gaps / add bridge / merge — "enlarge, don't thin"); pencil/marker offset applied at export (window inset) with preview and an in-app calibration wizard; registration marks on a no-output layer; material presets and cutter-compatibility gates as revised in `stencil-rules-review.md` §3 (PET 0.10/0.19/0.25/0.36 mm, PETG laser, ply/acrylic laser-only, adhesive vinyl never-laser; PP hidden until tested); every convention-grade default user-editable with a "tested by" field | M | O, P2 P5 (E3); review 2026-10-24 |
| FR-63 | Two-layer over/under stencil sets with shared registration and junction overlap | S | P2 (E21) |
| FR-64 | Machine export profiles: LightBurn, Glowforge, Cricut, Silhouette (DXF R13 flat), Carbide Create, VCarve, generic; layer ids/colours (cut `#FF0000`, score `#0000FF`, engrave `#000000`, registration no-output), hairline widths, forbidden-construct filtering, cut order inner-first, path/node budgets with mm-tolerance simplification, mat/bed tiling with numbered tabs | M (LightBurn, Cricut, Silhouette, generic) / S (rest) | R, P2 P5 (E4, E12, E19, E20) |
| FR-65 | Validation report (GUI red/green with clickable locations; CLI JSON, non-zero exit): islands, loose pieces, min bridge/feature/part, bed fit, open paths, duplicates, forbidden constructs, path budget, units, layer map, pencil-offset sanity | M | R, P5 P2 (E13) |
| FR-66 | Kerf: stored per material/profile; applied as geometry (half-kerf outward/inward) or left to CAM, default per profile | M | R, P5 (E14) |
| FR-67 | Tool-aware constraint presets (carving tools, swivel-knife bevel, blade/hot-knife/laser minimums) with warnings | S | P1 P3 P2 (E10) |
| FR-68 | CNC: closed ribbon outlines, open centrelines stopped at under-crossings, V-bit depth report, inlay pairs, heightmap PNG (16-bit, mm/px) | S | R, P5 P1 (E5, E17) |
| FR-69 | 3D: swept cross-sections on cylinder/torus/disc with width measured along the surface and inner diameter preserved; ring-size systems and size runs; bails/pendants; printability checker with material presets; watertight boolean-union 3MF/STL/OBJ; curve hand-off (Blender add-on; IGES/STEP later); weight estimate | S (sizing, extrusion, 3MF, checker) / C (bails, curves, weight) | R, P4 (E6, E22–E25) |
| FR-70 | Textile: stitch-grid design mode with curated tiles; chart conventions package; backstitch layer; knitting gauge mode; bead modes with word charts; Ink/Stitch-friendly SVG | S (stitch mode + chart) / C (knitting, beads) | R, P6 (E7, E26–E28) |
| FR-71 | Engrave shading fills; sheet layout/nesting; chip-carving mode; box wrap; border along imported outline; thermal-transfer preset | C | P5 P1 P3 P7 (E16, E18, E11, E30, E31, E29) |

### 4.6 Export and import (`knotwork-format`)
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-80 | SVG export: mm `width/height` + matching `viewBox`, absolute coordinates, no transforms/clip/mask/text, one `<path>` per strand or per layer as chosen, named groups with Inkscape layer attributes, `fill-rule` set, embedded document model in `<metadata>` (namespaced XML plus comment-delimited payload) with version and geometry checksum | M | O, R, P5 P7 P9 (F1) |
| FR-80a | **Export purpose selects the pipeline.** Every export names a purpose (screen, print, transfer sheet, cut stencil, laser, plotter, CNC, 3D, chart). The purpose determines: painted vs true under-gap geometry, layer structure and colour map, units, which validation checks run, and which purpose-specific settings are offered (e.g., pencil offset only for stencils, kerf only for cutters, line weight only for transfer sheets). Purposes are presets over one pipeline, not separate code paths. | M | O (decision 2026-10-24) |
| FR-81 | PNG at any DPI with transparency and tEXt metadata; vector PDF (multipage, true scale) | M | O (F1) |
| FR-82 | DXF (R13 flat profile; 2000+ layered profile; LWPOLYLINE/arcs, no splines by default; `$INSUNITS`) | M | R, P2 P5 (F1) |
| FR-83 | 3MF/STL/OBJ; glTF; tileable PNG with period; plotter-grade ordered centrelines; TikZ `celtic` spec; PD code; compact code; clipboard SVG | S (3MF/STL, centrelines, compact code) / C (rest) | R, P4 P9 (F1, F4, F5) |
| FR-84 | Layered PSD or per-layer PNG zip | C | P7 (F3) |
| FR-85 | Import: own format; compact code; celtic-knot-maker URL; TikZ `celtic`; rspencer ASCII; font-tile text; SVG paths as graph; user zoomorph heads | S (own, compact, URL) / C (rest) | R, P7 (F2, F6) |

### 4.7 Persistence and sharing
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-90 | One canonical, versioned, human-readable document format with a published JSON Schema; migration policy; fabrication presets, styles and view state stored in the document | M | O, P9 P5 P6 (G1, G8, G10) |
| FR-91 | Compact, lossy, URL-safe code for grid designs (share links, QR, hand-in) derived from the document | M | O (G2) |
| FR-92 | Local persistence: native dialogs on desktop; download/upload + File System Access where available on web; OPFS/IndexedDB autosave as a safety net (never the primary store); recent files; crash recovery | M | O, P1 (G3) |
| FR-93 | Private by default: no network after load in the core; "load" reads a local file without it leaving the browser; no accounts for core use; no telemetry; no public gallery | M | O, P3 P4 P6 P8 (G7) |
| FR-94 | Optional server **add-on** (not before M6, never required): private storage for a user's own documents, share-by-link of a single document, render API reusing the same crates. **Public gallery, fork/remix, comments and collections are out of scope** (owner decision 2026-10-24). | C | O (G4, reduced) |
| FR-95 | User pattern/style packs as plain folders; community packs | S | P3 P6 (G9, G6) |
| FR-96 | Real-time collaboration (CRDT) | W | (G5) |

### 4.8 CLI and library surface
| ID | Requirement | Pri | Src |
|---|---|---|---|
| FR-100 | CLI: `render` (→ SVG/PNG/PDF/DXF/3MF/STL), `convert`, `random --seed`, `analyze --json`, `check --material`, `schema`, `batch`/`--sizes`, `watch`, `-` for stdin/stdout, machine profiles, non-zero exit on validation failure | M (render/convert/random/analyze/schema) / S (check/batch/watch) | O, P9 P5 P4 (H2, H6) |
| FR-101 | Crates published to crates.io with semver, docs and compiling examples; extension traits (`Lattice`, `CurveFamily`, `Renderer`, `Offsetter`) | M | O, P9 (H3) |
| FR-102 | Determinism contract: pinned named PRNG; byte-identical models for same seed + minor version across x86/ARM/wasm32; golden tests | M | P9 (H5) |
| FR-103 | Bindings: `knotwork-wasm` (wasm-pack, TypeScript types); PyO3 package | C | P9 (H7) |

---

## 5. Technical requirements

Grounded in `research-rust-dioxus-stack.md` (versions verified 2026-10-24) and `docs/archive/research/`.

### 5.1 Architecture
- **TR-01 Workspace layout.** Cargo workspace: `crates/knotwork-core` (model, topology, symmetry, generation, repair), `knotwork-geom` (curves, offsets, booleans, cusps), `knotwork-render` (scene → SVG; raster behind a feature), `knotwork-fab` (print, stencil, laser/plotter, CNC, 3D, textile), `knotwork-format` (document, schema, compact code, importers), `knotwork-platform` (traits for files/clipboard/print/share with web and native impls), `knotwork-cli`; `apps/knotwork-app` (Dioxus); `apps/knotwork-server` (optional). Nothing under `crates/` depends on Dioxus.
- **TR-02 `knotwork-core` is `#![no_std] + alloc`**, kurbo-free, with injected RNG (`rand_core`/`rand_chacha`), generational IDs (`slotmap`), optional `serde`; no filesystem, threads, time or OS RNG. Theorem checks are pure functions returning structured results (feeds the Explain panel and property tests).
- **TR-03 Geometry stack.** `kurbo` 0.13 for primitives/flattening/stroking; `i_overlay` 9.x integer-exact polygon booleans with edge provenance for cut/score/engrave layers; `cavalier_contours` 0.9 for arc polylines/offsets (DXF/CNC); explicit tolerances in mm; deterministic (fixed integer scale, no iteration-order dependence). Backends behind traits so they can be swapped.
- **TR-04 Rendering/export stack.** Hand-written SVG emitter; `resvg`/`usvg` 0.49 for PNG and pixel-reproducible golden tests; `krilla` 0.8 for vector/multipage PDF (fallback `printpdf`); `dxf` 0.6; `stl_io`, `threemf` 0.8; `image`/`gif`; `qrcode`. Heavy exporters behind features so the WASM editor excludes or lazy-loads them.
- **TR-05 Incremental APIs.** Long operations expose `step()`/iterator forms so the GUI yields between frames (no threads on wasm32; `rayon` native-only).
- **TR-06 Platform shims.** `knotwork-platform` traits (`DocumentStore`, `Clipboard`, `Printer`, `Share`) with `cfg(target_arch = "wasm32")` implementations: web = `web-sys`/`gloo-file`/`idb`, capability-detected File System Access (`create_writable`) → `<a download>` fallback, OPFS autosave; native = `rfd` 0.17, `std::fs`, `arboard`, print via PDF-and-open. The app talks only to the traits.

### 5.2 GUI
- **TR-10 Dioxus 0.7.x pinned**, web (WASM) + desktop (webview) from one codebase; mobile feature later. All Dioxus code isolated in `apps/knotwork-app` to absorb 0.7 → 0.8 churn.
- **TR-11 Editor rendering = SVG in the DOM** with one `<path>` per strand, memoised `d` strings, viewport culling and level-of-detail; canvas/WebGL deferred until profiling demands it (desktop cannot call `web-sys`; Dioxus Native is pre-release).
- **TR-12 Budgets.** Library: 1000×1000 grid traced < 1 s native. GUI: strand count update < 100 ms on 20×20; 200×200 interactive at reduced LOD; initial web bundle ≲ 10 MB; usable on a 4 GB Chromebook; `#[wasm_split]` for non-editor routes.
- **TR-13 Printing** is PDF-first (generate PDF, hand to OS/browser print) to avoid webview print-scaling differences; browser print path uses CSS mm units and `@page` with a visible scale bar.
- **TR-14 Accessibility**: semantic SVG/ARIA labels, full keyboard model, announcements via live regions, reduced motion, palettes tested for colour-vision deficiency.
- **TR-15 i18n** via Fluent (plural/gender grammar for hu/de/fr/cy); strings externalised from day one.

### 5.3 Data and formats
- **TR-20 Canonical document format — Proposed: JSON** (`.knot`), `format_version` + semver policy, JSON Schema generated with `schemars` from DTOs and published by `knotwork schema`; RON was considered (research recommendation) but JSON wins on tooling, SVG/PNG embedding and non-Rust parseability (P9). Decision D1 in §7.
- **TR-21 Compact code**: derived, lossy, grid-only; base-3 crossing states packed into a URL-safe alphabet with a version prefix (cf. celtic-knot-maker's 27-letter scheme); documented so pupils' hand-ins and links survive.
- **TR-22 Embedding**: SVG carries the document in `<metadata>` (namespaced XML) plus a comment-delimited base64 payload (Excalidraw pattern) and a geometry checksum; PNG carries it in a `tEXt`/`iTXt` chunk; warn on re-import if externally edited.
- **TR-23 SVG conventions** (fabrication): mm `width/height` + viewBox 1 u = 1 mm; absolute coordinates; no transforms/clip/mask/text/gradients on cut exports; compound paths with `evenodd` for stencil holes; named groups with `inkscape:groupmode="layer"`; ≤ 5,000 paths for Cricut; 72-DPI note for Silhouette SVG; DXF R13 flat for Silhouette, 2000+ layered for CAM; `$INSUNITS` set.
- **TR-24 Determinism**: PRNG pinned (ChaCha8 proposed); no `HashMap` iteration in outputs; golden SVG/PNG tests.

### 5.4 Fabrication rule set (parameters the product must expose; defaults from `research-fabrication-export.md` §11)
Paper presets and 5 mm margin; tile overlap 10 mm; crop marks; mirror. Plotter: Cricut cut area 292×292 / 292×595 mm, 5,000-path cap, forbidden constructs; Silhouette DXF R13. Laser: bed presets (Glowforge 279×495, 305×305, 305×508, custom); layer colour map; kerf per material (acrylic 3 mm 0.20, ply 3 mm 0.20, Mylar 0.10, diode-on-card 0.06); min feature 1.0, min part 6.0, breathing room 1.0, curve tolerance 0.05; tabs 0.5 × 2. Stencil (revised per `stencil-rules-review.md` §3; confidence V/S/C/U in that file): presets `pet_100` 0.10 mm / bridge 1.5 (C), `pet_190` 0.19 mm / 1.5 (C, plotter default), `pet_250` 0.25 mm / 1.2 (C, durable default), `pet_360` 0.36 mm / 1.0 (C), `petg_laser` bridge 1.0 (V, Ponoko) + frame + 6 mm fall-through, `pp_sheet` (U, hidden behind "custom" until tear-tested), `ply_3`/`acrylic_3` bridge 3.0 (C), laser only (V), `vinyl_adhesive` kiss-cut, never laser (V). Bridge rule `bridge ≥ max(min_bridge, k·ribbon_width)`, k = 0.25 editable; `max_bridge_length` off by default (U). Pencil offset: 0.5 mm pencil **0.30** (JIS lead 0.55–0.58 mm), 0.7 mm pencil 0.40 (U), 0.4 mm fineliner 0.20 (U), paint/spray 0 — replaced in-app by a 2-minute calibration wizard (trace a 20 mm square, measure). Frame margin 15 (min 10). Registration: crosshair slots 6 mm arms, slot width max(1.0, min_feature), one repeat length apart, with an asymmetry notch; pencil-tick variant ⌀ 2.0 hole. Cutter gates (V): Cricut Knife Blade ≤ 2.4 mm thick, ≤ 279 mm wide, min piece 19 mm; Silhouette clearance/blade tables; acrylic/plywood → laser only; "cut PET one sheet at a time" note. C/U values ship user-editable with a "tested by" field and the tear-test protocol in that file's §5. CNC: V-bit 90°/60°/30°, depth = w/(2·tan(θ/2)); job-size warning 610×610. 3D: 3MF default; walls/wires/detail/clearance silver 0.8/1.0/0.3/0.3, brass 0.8/1.0/0.35/0.3, PA12 0.7/0.8/0.2/0.5, resin 0.5/0.6/0.3/0.3 (resin unverified); ring formulas ISO/US/UK; ≈3 % casting shrink note. Textile: Aida 11/14/16/18; bold grid 10; knitting default aspect 4:5 or gauge; Delica 11/0 ≈ 1.6×1.3 (unverified); Ink/Stitch satin min 1.5. Validation checks 1–15 of that document are the normative list for FR-65.

### 5.5 Engineering practice
- **TR-30 Testing**: property tests from theorems (gcd(p,q); gcd(2p,q); 2·gcd(|p−q|,n); ±1 law and parity `#components ≡ gcd(p,q)+#breaks (mod 2)` for type-0 designs; alternation invariant; Euler check; crossings = 2pq−p−q−#breaks); golden-image tests (`insta` + `resvg`); fuzzing of traversal; `wasm-bindgen-test` for shims; real-hardware matrix (I5) before each fabrication release.
- **TR-31 Licensing — Accepted 2026-10-24**: code MIT OR Apache-2.0 (open source). Bundled templates, tiles and glyphs: **CC0 1.0 proposed** (rather than CC BY) so that a tattoo, a sold stencil or a cast ring never needs an attribution line; historical reconstructions carry their own source notes. **Everything a user generates is theirs, with no licence obligation to the project.** `cargo-deny`/`cargo-about` in CI.
- **TR-32 Releases**: `dist` for CLI binaries; `dx bundle` for desktop; static web build deployable to any host (one allow-listed domain, no third-party assets); MSRV policy stated.
- **TR-33 Server (optional)**: Dioxus fullstack on axum 0.8 plus plain axum routes for the render API; SQLite (`rusqlite`) for v1; OAuth via `axum-login`; rate limiting; Docker. Must be entirely absent from the default builds.

---

## 6. Non-functional requirements

| ID | Requirement |
|---|---|
| NFR-01 | **Offline-complete**: every feature except the optional server works with no network on desktop and in the browser after first load (PWA). |
| NFR-02 | **Privacy**: no telemetry, no third-party CDNs/fonts/analytics, no account for core use, no public gallery; loading a file in the browser never transmits it; compliant by construction with school filtering and children's-code expectations (collect nothing). |
| NFR-03 | **Data safety**: autosave and crash recovery; explicit file locations on desktop; web autosave to OPFS/IndexedDB with clear "download your file" affordance. |
| NFR-04 | **Format longevity**: any file ever written by a released version opens in all later versions; migration code is kept; schema published. |
| NFR-05 | **Correctness**: a design never silently produces a non-alternating weave; every fabrication export passes its validation list or is explicitly forced. |
| NFR-06 | **Performance**: budgets in TR-12; no UI freeze > 100 ms during edits. |
| NFR-07 | **Accessibility**: WCAG 2.2 AA intent for the editor; keyboard parity with pointer. |
| NFR-08 | **Portability**: Windows, macOS, Linux desktop; Chromium, Firefox, Safari (incl. iPad) web; identical behaviour except capability-gated file APIs. |
| NFR-09 | **Maintainability**: Dioxus confined to one crate; geometry backends behind traits; single-maintainer dependencies wrapped. |
| NFR-10 | **Documentation**: user manual, tutorials reproducing historical knots, API docs with compiling examples, format and CLI reference, fabrication guides per machine. |

---

## 7. Decisions — status after owner review (2026-10-24)

| # | Question (who asked) | Answer | Status |
|---|---|---|---|
| D1 | One canonical document format? (P9, P6, P1) | **JSON `.knot`**, owned and versioned by the project, with a published schema. Other formats (compact share code, TikZ, URL codes) are *derived* from it, never canonical. | **Accepted** |
| D2 | Licence for code and assets; commercial use of outputs? (P9, P4, P7) | Code MIT OR Apache-2.0; bundled assets CC0 (proposed); user outputs unrestricted. | **Accepted** (CC0 for assets to confirm) |
| D3 | Desktop and web in the same release, fully offline? (P5, P1, P2, P6, P8) | Yes. Web is a primary platform (SVG generation for most users); desktop is the same code in a native shell for offline machines and local files. The core is platform-independent; platform code is confined to the shim crate. A separate desktop application is not needed — Dioxus desktop *is* the same app. | **Accepted / clarified** |
| D4 | Can validity be relaxed (terminations, hand flips, teaching)? (P3, P7, P8) | Yes: validity is reported, not enforced (FR-07); closure-requiring exports are gated by purpose (FR-80a). | **Accepted** |
| D5 | Island detection on the material graph; on free graphs too? (P5, P2) | On the fabricated polygon set, independent of lattice. | **Accepted** |
| D6 | Kerf: geometry or attribute? Pencil offset: inset or outset? (P5, P2) | Both stored; applied per export purpose/profile; pencil offset = window inset with preview. | **Accepted** |
| D7 | DXF flavour? (P2) | R13 flat for Silhouette; 2000+ layered for CAM; no splines by default. | **Accepted** |
| D8 | Gap in mm independent of width; gcd convention? (P1, P8) | Unit quantity; p×q-cells convention everywhere. | **Accepted** |
| D9 | PRNG and determinism promise? (P9) | ChaCha8 pinned; byte-identical per minor version across targets. | **Accepted** |
| D10 | Is 3D real solid modelling? (P4) | Swept cross-section solids, width along the surface, ID preserved, Blender hand-off first. Scope S/C (M4). | **Accepted** |
| D11 | Stitch grid: model or rasterised view? (P6) | Constructor + tile library on the same model. | Owner did not object; **standing** |
| D12 | Shape fill: boundary-following or masked grid? Pencil? PSD? (P7) | Masked grid first; boundary-following later; Pencil in web app; PSD could. | **Accepted** |
| D13 | Classroom build constraints, Chromebook, Welsh, corpus licences? (P8) | Yes to all; corpus with per-item notes. | **Standing** |
| D14 | Who curates tiles/templates; contribute without Git? (P6, P3) | Pattern packs as plain folders; curated set bundled. | **Standing** |
| D15 | Milestone order? (P2, P5) | M0 libraries+CLI → M1 grid editor+print → M2 stencil/laser pack → M3 layouts → M4 3D/CNC/textile → M5 education/art → M6 platform add-ons. | **Accepted** |
| D16 | Build the owner's stencil rules in? | Yes, as editable material presets, **as revised by the review**: film band widened to 0.10–0.36 mm with 0.19 mm (plotter) and 0.25 mm (durable) defaults; bridge minimums per gauge, user-editable and calibrated by a tear test (the only published floor is Ponoko's 1 mm for laser PETG); pencil inset 0.25 → 0.30 mm and replaced by a calibration wizard; new safety/compatibility gates (never laser vinyl/PVC; PET one sheet at a time; ply/acrylic blocked on plotters; Cricut/Silhouette thickness limits). | **Reviewed and decided** → see §7.1 |
| D17 | Public gallery / community features? (owner, 2026-10-24) | **Dropped.** No public gallery, fork/remix, comments or collections. Optional server add-on limited to private storage, single-document share links and a render API, not before M6. | **Decided** |
| D18 | Curved / arbitrary outlines (borders along a sporran flap, shield, letterform)? (P3, P7, owner) | Supported, because the model is a planar graph: an outline-following border is a graph constructor (a ladder strip along an offset of the path, cells sized by arc length, closure solved by the fit-to-length wizard, corners by corner units). Medium effort, not an architectural issue; scheduled M3 (FR-10, E31). The harder, research-grade part — filling a region's *interior* with boundary-following strands and density gradients — stays in D12 (later). | **Decided: in scope, M3** |

### 7.1 D16 — stencil rules review (done)

The owner's seven claims were reviewed against primary sources in [`stencil-rules-review.md`](./stencil-rules-review.md). Verdicts: C1 machine-cut best for reuse — supported; C2 materials — Mylar supported but the thickness band is wider than stated (0.10–0.36 mm sold; 0.25 mm "most common indoor"), PP sheet unverified (no supplier sells it as stencil stock), 3 mm ply/acrylic laser-only verified by Cricut/Silhouette limits; C3 methods — plotter and laser verified, hot knife and scalpel supported, "smoother/hours" convention; C4 — stroke→outline supported, gaps-as-bridges verified (Silhouette), 1.5–2 mm partly contradicted (Ponoko 1 mm laser; Cricut Knife Blade ~7 mm webs in thick stock), "enlarge don't thin" supported; C5 — method is convention and the number is contradicted (JIS 0.5 mm lead is 0.55–0.58 mm → 0.30 mm); C6 — convention, no published geometry; C7 — unverified. No authoritative standard for craft-film bridge width exists (IPC-7525 does not transfer), so the solid foundation is: verified cutter/laser limits as hard gates, convention values as editable defaults, and two short in-app calibrations (tear test; pencil-offset trace) that turn the owner's practice into measured presets. §5.4 and FR-62 now carry the revised values.

---

## 8. Milestone sketch (to be split properly later)

| Milestone | Delivers | Unblocks |
|---|---|---|
| **M0 Foundations** | `knotwork-core`, `knotwork-geom`, `knotwork-render`, `knotwork-format` 0.1 on crates.io; CLI `render/convert/random/analyze/schema`; JSON format + schema + compact code; SVG/PNG/PDF; property and golden tests; determinism contract; licence | P9; every later export is testable headlessly |
| **M1 Editor MVP (web + desktop)** | Grid editor with live counts/highlight, symmetry, masks, templates, styles in mm, undo; save/load via platform shims; export SVG/PNG/PDF; print at true scale with tiling, scale bar, mirror, transfer preset; en + hu; accessibility baseline | P1, P8 (partial), P6 (partial) |
| **M2 Fabrication pack 1** | Stencil mode (bridges, islands, pencil offset, registration, materials, two-layer); machine profiles (LightBurn, Glowforge, Cricut, Silhouette DXF, generic); validation report GUI + CLI; kerf; complexity budget; tool-aware warnings; fit-to-field/length wizards; terminations | P2, P5, P3, P1 |
| **M3 Layout pack** | Graph mode; polar/annular/triangular lattices; borders with corners along paths and imported outlines; capsules; box wrap; sandbox mode; construction playback; explain panel | P3, P7 (partial), P8 |
| **M4 Material packs** | 3D (sizing, cross-sections, 3MF/STL, checker, Blender hand-off); CNC (centrelines, depth, inlay, heightmap); textile (stitch mode, charts; then knitting, beads) | P4, P5, P6 |
| **M5 Education and art** | Classroom mode, worksheets, lesson flows, historical corpus; zoomorphs with user heads; shape fill; deformation; tapered bands; variable width; thermal preset; PSD export | P8, P7 |
| **M6 Platform add-ons** | Optional server add-on (private storage, single-document share links, render API — no public gallery); npm/PyO3 bindings; mobile; animation; pattern-pack exchange as files | O, P9 |

---

## 9. Risks

| Risk | Mitigation |
|---|---|
| Scope explosion (features.md lists ~150 items) | Milestone discipline; M0–M2 define "usable"; everything else behind the maker's loop |
| Dioxus API churn (0.7 → 0.8 breaking) | Confine to `apps/knotwork-app`; libraries release independently |
| SVG DOM performance at thousands of paths | Per-strand paths, memoisation, culling, LOD; canvas fallback plan |
| Curved boolean/offset robustness | Integer-exact polygon booleans on flattened curves with mm tolerances; `flo_curves` as fallback; golden tests |
| WASM memory for 3D meshes | 3D export native/CLI-first; browser 3D behind feature with triangle budget |
| Single-maintainer geometry crates | Wrap behind traits; vendor if abandoned |
| Real-hardware validation access | Partner with 1–2 users per machine type (I5) before each fabrication release |
| Aesthetics are empirical (research §8) | Early rendering prototype with the Glassner/K&C/CelticGraph constants as starting points; user-tunable presets |
| Persona bias (simulated users) | Validate the three high-variance assumptions (§2) with real users before freezing scope |
| Historical corpus licensing | Reconstruct as grid files; cite sources; no photographic reproductions without licence |

---

## 10. References

- Research corpus: `docs/archive/research/README.md` (landscape, tools, feature catalogue, gaps), `literature-supplement.md` (grid ↔ graph dictionary, mirror-curve theory), `impl-*-source.md` (implementation pseudocode), `curve-and-ribbon-rendering.md` (constants), `ornament-layouts-symmetry.md` (layouts, symmetry, zoomorphs).
- Technical stack: `research-rust-dioxus-stack.md`.
- Fabrication conventions: `research-fabrication-export.md`.
- Personas: `personas.md` and `personas/*.md`.
