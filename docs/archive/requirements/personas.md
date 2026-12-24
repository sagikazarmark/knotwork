# Personas and interview findings

Nine persona interviews were run as role-played subagents against `overview.md` and `features.md` (v0.1). Each persona read both documents, then answered a fixed ten-section questionnaire; each was asked to web-verify 2–4 domain facts and to mark guesses. Full transcripts are in [`personas/`](./personas/). This file is the synthesis: who they are, what they agreed on, where they conflict, the demand signal per feature, and the questions they put back to us.

Caveat: these are simulated users grounded in verified domain facts, not interviews with real people. Treat the priorities as hypotheses to confirm with 2–3 real users per segment before the detailed spec is frozen.

## 1. The personas

| # | Persona | Segment | Primary job-to-be-done | Adoption trigger (their words, condensed) | Hard blockers |
|---|---|---|---|---|---|
| P1 | **Tamás**, 54, wood carver (HU) — [`wood-carver.md`](./personas/wood-carver.md) | Relief/chip carving, boxes, panels, church repairs | Lay out a knot that fits a field or border exactly, transfer it to wood at 1:1, with the intended strand count | "The first time a printed sheet carbon-transfers onto a box lid at exactly the right size, offline on my Windows laptop, with the strand count I intended" | Browser-storage-only saving; gaps only as a multiple of width; mobile before print works |
| P2 | **Réka**, 38, stencil maker / decorative painter (HU/UK) — [`stencil-maker.md`](./personas/stencil-maker.md) | Mylar stencils cut on Silhouette/Cricut, hot knife | Produce a cuttable, validated stencil at a client's size with no Inkscape clean-up | "Type 300 × 80 mm, pick 190 µm Mylar / Cameo, get a red/green-validated SVG and DXF that opens at exact size in Silhouette Studio, Design Space and LightBurn — and ship it before the gallery server" | Stencil mode in a late milestone; vague "auto-fix suggestions"; web-only |
| P3 | **Dave**, 46, leatherworker (SCO) — [`leatherworker.md`](./personas/leatherworker.md) | Belts, covers, straps, sporrans; swivel knife + laser score | Fit a border to an exact strap length/width with terminations; mirrored 1:1 transfer | "Weekly use if it gets lengths, widths and mirrored 1:1 transfer sheets right, offline on an iPad" | Rectangular-grid-only; maths that refuses terminations; accounts/galleries |
| P4 | **Ingrid**, 31, jewellery designer, SLA + casting (DE) — [`jeweller-3d.md`](./personas/jeweller-3d.md) | Rings, bangles, pendants in castable resin → silver | Parametric knots on cylinders/tori/discs in mm with printable widths and watertight meshes | "Only if E6 is real parametric solid modelling with manufacturing checks, offline on desktop" | A "bent ribbon mesh"; upload-by-default; WASM that cannot hold a 500k-triangle mesh |
| P5 | **Marcus**, 42, laser & CNC hobbyist / Etsy (US) — [`laser-cnc.md`](./personas/laser-cnc.md) | Coasters, signs, lattices, V-carve, inlays | Closed, de-duplicated, layered SVG/DXF in mm with kerf, validated for the material | "The week the CLI produces a closed, deduplicated, three-layer SVG in mm that opens in LightBurn with no cleanup" | Visual tricks in fabrication output; web-first; topology validation sold as material validation |
| P6 | **Siobhán**, 58, cross-stitch / knitting / bead designer (IE) — [`textile-designer.md`](./personas/textile-designer.md) | Sells PDF charts; teaches | Stitch-accurate knot charts with standard chart conventions | "Only if the over/under guarantee holds at the stitch level and it runs offline on Windows/iPad with a stable, private-by-default format at a one-off price" | Rasterising a curved ribbon to a grid; public gallery with fork/remix; web-only |
| P7 | **Luca**, 29, tattoo artist & graphic designer (IT) — [`tattoo-graphic-designer.md`](./personas/tattoo-graphic-designer.md) | Sleeves, armbands, logos, merch | Knots that follow a shape and a flow, with his own zoomorphs, hand-tweakable, exported as editable layers | "Only if it is Pencil-friendly, local-first, and its output drops into Affinity/Illustrator/Procreate as editable layers without cleanup" | Grid-first mental model; non-editable compound-path SVG; no pen/touch |
| P8 | **Anne**, 47, maths/art teacher & illuminator (WAL) — [`teacher-illuminator.md`](./personas/teacher-illuminator.md) | Classroom unit on Chromebooks; adult calligraphy class; own gouache work | Predict-then-check strand counts, worksheets, accessible browser tool with no accounts | "Runs from one allow-listed URL on a 4 GB school Chromebook with no accounts, no third-party assets and no telemetry, prints a true-scale worksheet in two clicks, and offers Welsh" | Pupil accounts; third-party CDNs/analytics; a core that forbids a deliberately broken knot in teaching |
| P9 | **Priya**, 35, software engineer & generative artist (CA) — [`developer-generative.md`](./personas/developer-generative.md) | Plotter art, shaders, game assets, OSS tools | A clean, documented, deterministic Rust crate + CLI; plotter-grade and game-ready output | "The day `cargo add knotwork-core knotwork-geom` works with a stated MIT/Apache-2.0 licence, a `no_std` core, kurbo vocabulary types and compiling doc examples — not the GUI" | No stated licence; bindings "later" instead of designed in; three serialisation formats instead of one |

## 2. What everyone agreed on

1. **Real-world units are not a feature, they are the floor.** Ribbon width and under-gap must be settable **in mm** (or stitches for textiles), independent of scale; rulers, dimensions and exports in mm; "px" and 96-DPI surprises are disqualifying. (P1, P2, P3, P4, P5, P6)
2. **Clean, true-geometry vector export.** SVG grouped by strand/layer with a mm `viewBox`, closed paths, no duplicate shared edges, no clip-paths/masks/text, named groups that Inkscape sees as layers. Painter's-algorithm tricks for under-gaps are acceptable on screen but **never** in fabrication output. (P2, P3, P5, P7, P9)
3. **True-scale print with tiling, scale bar and mirror.** Six of nine named E2 a must-have; four independently asked for a printed scale bar to catch silent printer scaling, mirror-for-transfer, 10 mm overlap with crop/registration marks, and "print at 100%" baked into the PDF. (P1, P2, P3, P6, P7, P8)
4. **Offline, desktop-class, local files first.** The laser PC is air-gapped, the church hall has no Wi-Fi, studio Wi-Fi is flaky, school Wi-Fi drops. Browser storage as the *default* save is a day lost when the cache clears. Desktop must ship with web, not "later". (P1, P2, P3, P5, P6, P8)
5. **Private by default; the server is optional and must be switch-off-able.** Commissions carry client names; charts are income; meshes are the product; pupils are minors. No upload without an explicit action; no accounts required for the core; no telemetry; no third-party assets. (P3, P4, P6, P7, P8)
6. **Live strand count and single-strand tooling sell.** "1 continuous strand" is a marketing claim for belts, rings and listings and a learning objective in class; the count must update live and "join strands" must be one action. (P1, P3, P4, P5, P6, P8)
7. **Borders with corners fitted to an exact length** are a cross-segment need (belts, box lids, frames, stencil borders, bookmarks), with exclusion zones and a stretch tolerance or spacer, not just "repeat n times". (P1, P2, P3, P6, P8)
8. **Validation must apply fixes and gate export**, with a red/green result and clickable error locations — and it must be about the *material* (bridges, islands, min feature, kerf), not only the topology. (P2, P5, P4)
9. **A stated licence and a stable, documented format** decide adoption for the developer and matter to everyone who stores years of work. (P9, P6, P1, P5)

## 3. Where they conflict (decisions for the brief)

| Tension | Positions | Resolution proposed in the brief |
|---|---|---|
| **Grid-first vs shape-first** | P1/P6/P8 think in p×q grids and tap-to-cycle pivots; P7 starts from a silhouette and a flow field and rejects grids; P3 needs borders along curved outlines | The model is the planar graph (research recommendation); the grid is one constructor/view. Shape-fill and outline-following borders are graph constructors too. Both UIs on one model. |
| **"Provably valid" vs artistic/teaching freedom** | P7 wants to flip crossings by hand; P8 wants pupils to make and diagnose broken weaves; P3 needs terminations that end strands | Validity is a *reported property*, not a lock: an amber "non-alternating"/"open strand" state with explanation, blocking only exports whose target requires closure (e.g., one-piece lattice). Terminations are first-class model objects (like Kaplan & Cohen termini). |
| **Under-gap as ratio vs mm vs stitches** | P9 wants `Gap::ratio`, makers want mm, P6 wants integer stitches | Gap is a quantity with a unit (ratio-of-width, mm, stitches); the document stores the user's choice; fabrication presets can override per material. |
| **Web-first vs desktop-first** | Owner wants both; makers distrust web-only; P8 can *only* use web | Single codebase, both shipped in the same release; capability-detected file APIs; autosave to OPFS/IndexedDB on web as a safety net, never the primary store. |
| **One format vs letters code** | Owner saw a letters format; P9 wants exactly one canonical format with a JSON Schema | One canonical document format (RON or JSON — decide once) plus a *derived*, lossy compact code for grid knots (share links, QR, pupils handing in work). |
| **Milestone order** | P2/P5 demand fabrication early; P8 demands classroom/worksheets; P4 demands 3D; P9 demands crates first | Libraries + CLI first (unblocks P9 and makes every export testable), then GUI grid editor + print, then stencil/laser pack, then layouts/3D/textile, then education/zoomorphs/server. See brief §8. |
| **E6 "3D" as one bullet** | P4: it is five products (sizing, cross-sections, bails, size runs, watertight export) | Split into E22–E25 in `features.md` v0.2; parametric solids with checks, not a displaced ribbon. |
| **E3 "stencil" as one bullet** | P2: two-layer stencils are a sub-product; P7: tattoo "stencil" means a *line* transfer, not bridges | Split: cut-stencil (E3, E21), transfer-sheet preset (C8), thermal-transfer preset (E29). |

## 4. Demand signal — must-have votes per feature (top-10 lists, nine personas)

| Votes | Feature(s) |
|---|---|
| 7 | **C2** ribbon width & gap in real units; **F1** clean layered SVG/PNG/PDF |
| 6 | **E2** true-scale print, tiling, mirror |
| 5 | **E1** real units everywhere; **A7** topology engine (counts, single-strand badge) |
| 4 | **A2** rectangular grid + masks; **B6** rulers/snapping/dimensions in mm; **A5** border units with corners |
| 3 | **A3** polar/ring/triangular lattices; **B1** tap-to-cycle grid editing; **E4** laser/plotter export; **H2** CLI; **G1** stable document format |
| 2 | B10 live indicators; E8 fit-to-length borders; A9 single-strand tools; B9 templates; B3 live symmetry; E3 stencil mode; E5 CNC; A10 seeded generation; C1 curve families; C6 skeleton/construction views |
| 1 | G3, B5, B11, D2, G2, H1, E6, E7, A4, A11, A6, B8, B13, A1, H3, C4 |

Reading: the universal core is **units + clean export + print + counts + grid + borders**. Segment-specific heads (E3 stencil, E4 laser, E6 3D, E7 textile, D2 education, A4/A11 free-form) each have one or two passionate owners and are where differentiation lives.

## 5. Features the personas added (now in `features.md` v0.2)

Most-requested additions, with the persona codes that asked:

- **Fit-to-length / fit-to-field wizard** with exclusion zones, integer repeat candidates, per-repeat stretch (±5 % default) or spacer/terminal absorption (P1, P2, P3, P8) → E9, B17.
- **Material/tool-aware validation and presets** (carving gouges and V-tools; swivel-knife bevel width and inside radius; Mylar/PP/ply bridge width *and length*; laser kerf; 3D wall/wire/detail; Cricut 5,000-path cap) with red/green gating and a machine-readable report (P1, P2, P3, P4, P5) → E10, E13, E19, E22.
- **Machine export profiles** (LightBurn, Glowforge, Cricut, Silhouette DXF R13, Carbide/VCarve, generic) fixing layer names, colours, DXF versions, cut order, kerf baked or not (P2, P5) → E12, E14, E20.
- **Transfer-sheet and thermal-transfer presets**: 0.25/0.35/0.5 mm lines, no fills, edges-only option, stop-cut ticks, mirror, 100 mm scale bar per page; 300 dpi 1:1 PNG split along roll length (P1, P3, P7) → C8, E29.
- **Two-layer over/under stencils** with shared registration and configurable junction overlap (P2) → E21.
- **Terminations library** (buckle-end, pointed, loop, strand-merge) and borders along an imported outline; box wrap over four sides (P3, P1, P7) → A17, E31, E30.
- **3D as a product line**: ring-size systems and size runs, cross-sections, bails, printability checker, watertight boolean-union 3MF, curve hand-off to Blender/Rhino, weight estimate (P4) → E22–E25.
- **Stitch-grid as a first-class design surface** with curated tiles, chart conventions package, backstitch layer, knitting gauge mode, bead modes with word charts (P6) → E26–E28.
- **Shape-fill that follows the boundary, flow-field/envelope deformation, tapered band solver, variable ribbon width and hand-drawn jitter, user zoomorph heads with neck ports, layered PSD / per-layer PNG** (P7) → A14, A15, A20, A18, F6, F3.
- **Classroom mode, worksheet generator, lesson flows, error sandbox, historical corpus with sources, construction-line print controls, Welsh UI** (P8) → B14, D5, D6, A16, C9, H10.
- **Determinism contract, published JSON Schema, plotter-grade ordered centrelines, tileable PNG with period, glTF, npm/PyO3 bindings designed in** (P9) → H5, H6, F5, F4, H7.
- **Chip-carving mode** (strands → triangular chips, stab/slice layers) and depth annotations (P1) → E11, E32.
- **Decimal-comma numeric input; Hungarian/Italian/Welsh UI** (P4, P1, P7, P8) → B16, H10.

## 6. Questions the personas put back to us (consolidated)

Grouped; proposed answers are in `brief.md` §7.

- **Licence** for code, and for templates/zoomorph glyphs used commercially (P9, P4, P7).
- **Which milestone** contains stencil/laser export vs polar grids vs the server (P2, P5).
- **Desktop in the same release as web; fully offline?** (P5, P1, P2, P6, P8)
- **Island detection on the material graph, not the strand graph; on free graphs or grids only?** (P5, P2)
- **Kerf: geometry operation, per-layer attribute, or both?** (P5) **Pencil offset: inset windows or outset bridges?** (P2)
- **DXF: R12/R13 polylines vs splines?** (P2)
- **Can validity be relaxed** for terminations, hand-flipped crossings and teaching sandboxes? (P3, P7, P8)
- **Gap in mm per material, independent of width?** (P1) **Which gcd convention will the UI show?** (P8)
- **One canonical format — which? JSON Schema published? How long will files open?** (P9, P6, P1)
- **PRNG and cross-version determinism promise?** (P9)
- **Is E6 real solid modelling? Width measured on the surface? Inner diameter preserved under dips? Curve format for Blender/Rhino?** (P4)
- **Is the stitch grid a model with its own alternation proof or a rasterised view?** (P6)
- **Is "fill this shape" boundary-following or a masked grid? iPad Pencil support? Layered PSD feasible?** (P7)
- **Zero server/third-party assets/telemetry in the browser build? Tested on a 4 GB Chromebook? Welsh? Who licenses historical examples?** (P8)
- **Who curates tile/template libraries, and can users contribute without Git?** (P6, P3)
- **Will the CLI be a thin wrapper over the crates with a JSON validation report?** (P9, P5)
