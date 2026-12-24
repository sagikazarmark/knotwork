# Knotwork — candidate feature list (v0.2)

Status: v0.2 — v0.1 (sections A–I) was reviewed by nine personas; their additions are in section J with the persona code that asked (P1 carver, P2 stencil, P3 leather, P4 jeweller, P5 laser/CNC, P6 textile, P7 tattoo/graphic, P8 teacher, P9 developer — see `personas.md`). "Dream big" list; nothing here is committed. Provenance tags: **[R]** seen in an existing tool or paper during research, **[O]** owner request, **[N]** new idea, **[P#]** persona request. Demand votes per feature are in `personas.md` §4; priorities are assigned in `brief.md` §4. Milestone splitting happens later.

## A. Modelling core (library `knotwork-core`)

- A1 Planar-graph model with rotation system; per-edge state {cross, flipped, wall-along (contraction), wall-across (deletion)}; loops and multi-edges allowed. [R: Mercat, Knotter, Gross & Tucker]
- A2 Rectangular grid constructor with primary/secondary breaklines mapped to edge states; open/closed borders; cell masks (L-shapes, frames, holes, flood-fill regions). [R: Bain, Glassner, ckt, TikZ]
- A3 Other lattices: polar (annulus, disc/rosette, half-integer rings), triangular/hexagonal, tilted grids, ring-wrapped (cylinder) and torus identifications. [R: Fisher & Mellor, Glassner P2, Hypatia, Jo Edkins]
- A4 Free graph drawing (vertices/edges anywhere; curved edges; force relaxation with pinned vertices). [R: Knotter, entrelacs editor]
- A5 Capsules / encapsulation: a sub-knot with ports that can be placed, rotated, mirrored and snapped; border units with corner solutions; repeat along a path. [R: Mercat §8, Kaplan & Cohen §5]
- A6 Weave modes: plain alternating (default, proven), per-crossing flip, twill 2/2 and other periodic weaves, free (non-alternating art mode). [R: Blender add-on, Akleman]
- A7 Topology engine: strand tracing, component count, per-strand identity, crossing/region counts, gcd and parity checks, ±1 toggle prediction without re-tracing. [R: Fisher & Mellor, Wackrill, hanzi-knot]
- A8 Knot invariants: PD code export, Kauffman bracket / Jones polynomial, small-knot identification (trefoil, figure-eight, 7₄ …). [R: Mercat editor, CelticGraph, Cromwell 2008]
- A9 Single-strand tools: "join strands", algorithmic single-loop repair, deliberate split. [R: celtic-knot-maker, hanzi-knot, Jablan]
- A10 Random/procedural generation: density, wall-length distribution, symmetry group, rejection filters (tails, ladders, donuts), seeds, single-strand constraint, "fill this shape". [R: Antonsen & Taalman, LaserBurn, flypig, Knot]
- A11 Zoomorphic terminals: paired termini with even-parity constraint, head/tail/limb glyph library, spines and forces for attaching images. [R: Kaplan & Cohen §4, Allen 1904, KNOTS Zoo]
- A12 Sibling motifs as separate modules sharing the canvas: key patterns, spirals/triskeles. [R: Bain, Klempien-Hinrichs]
- A13 Image-to-knot: bitmap or silhouette → wall map → knot (hanzi-knot approach); knot-diagram image → graph (Mercat extraction via chequerboard colouring). [R: hanzi-knot, Mercat]

## B. Editing (GUI)

- B1 Grid mode: tap a pivot to cycle crossing → horizontal break → vertical break; drag to paint walls; paint/erase regions; resize grid keeping breaks. [R: b2KIT, celtic-knot-maker, KnotWize]
- B2 Graph mode: add/move/delete vertices and edges, set edge state, bend edges, relax layout, pin vertices. [R: Knotter, entrelacs]
- B3 Live symmetry: mirror H/V/4-fold, rotational n-fold (polar), translational (border repeat), with a weave-consistency indicator and one global flip. [R: KnotWize, celtic-knot-maker; theory in research]
- B4 Selection, multi-select, copy/paste, duplicate, group into capsules, layers. [N]
- B5 Unlimited undo/redo; history panel. [R: Knotter, LaserBurn]
- B6 Snapping, guides, rulers and dimensions in real units (mm/in). [R: LaserBurn, Hypatia]
- B7 Per-element style overrides (strand, capsule, region). [R: Knotter]
- B8 Reference image underlay for tracing; sketch import. [R: Knotter]
- B9 Template and preset gallery: plait, frame, cross, window, rings, trefoil/triquetra, Solomon's knot, Allen's eight elementary knots, historical samples. [R: celtic-knot-maker, b2KIT, Allen]
- B10 Live feedback: strand count, alternation OK, highlight strand under cursor, what-if preview on hover. [R: b2KIT, hanzi-knot, colerehbein]
- B11 Accessibility: keyboard-only editing, screen-reader labels, high-contrast and colour-blind-safe palettes, scalable UI. [N]
- B12 Localisation (en, hu, de, fr, it, es …). [R: Knotter, KnotsBag, entrelacs]
- B13 Touch and pen support; responsive layout for tablets/phones. [R: tikitu, Jo Edkins]

## C. Styling and rendering (library `knotwork-geom`, `knotwork-render`)

- C1 Curve families: arc+line (Bain), tangent-first Bézier (Kaplan & Cohen), Glassner tables, Hobby, Catmull-Rom; controls for tension, crossing angle (30–60°), meta-point offset, curvature-optimised arms. [R]
- C2 Ribbon width, under-gap (in multiples of width or in mm), crossing slide, cusp styles (pointed, round, ogee, polygonal, custom), corner sharpening. [R: Knotter, Inkscape]
- C3 Stroke styles: single ribbon, double-line (kerbs), stacked multiple outlines, fills, patterns, gradients, textures, bevel/3D shading, chiselled look. [R: Knotter, ClanBadge, KnotworkWorker]
- C4 Colour: per strand, per braid, chequerboard region fill, background, palettes/themes, transparency. [R: Knotter, Blender, celtic-knot-maker]
- C5 Style presets and user style packs. [R: KnotworkWorker KnotworkStyles]
- C6 Views: finished, skeleton/centreline, construction sheet (dots + breaks + bands), X-ray, stencil preview, 3D-lift preview. [R: b2KIT, mitchmyburgh, Glassner P3]
- C7 Animation: strand-travel, reveal; GIF/APNG/video export. [R: codeplea, colerehbein reveal]

## D. Analysis and education

- D1 Counts panel (strands, crossings, regions, lengths), alternation proof indicator, symmetry classification (frieze/wallpaper group). [R: dmackinnon1, Cromwell]
- D2 Step-by-step construction playback (Bain's eight steps); printable dot grids and worksheets. [R: Bain, b2KIT PDF sheet]
- D3 "Explain" panel: why over/under is forced, what a break does, gcd rule. [N]
- D4 Exercises mode (Mercat's exercises/answers). [R: entrelacs]

## E. Fabrication and print (library `knotwork-fab`)

- E1 Real-world units everywhere; paper sizes; scale-to-fit; DPI. [R: LaserBurn, Hypatia]
- E2 Print at true scale; poster tiling across pages with crop and registration marks; PDF output; mirror-for-transfer option. [N / R: b2KIT]
- E3 Stencil mode: ribbon as closed cut outlines; under-gaps act as bridges with a minimum width in mm; detection of background islands and floating pieces with auto-fix suggestions (enlarge, add bridges, enlarge gaps); pencil/marker offset inset (e.g. 0.25 mm); registration holes/crosses for repeated borders; material presets (Mylar 0.18–0.25 mm, PP sheet, 3 mm plywood, acrylic); two-layer stencils (overs/unders) for painted weave effects. [O; R: LaserBurn checks]
- E4 Laser/plotter export: layered SVG (cut/score/engrave colours per LightBurn/Glowforge conventions), DXF, kerf compensation, Cricut/Silhouette-friendly SVG (units, single compound path, mat size limits). [R: LaserBurn, positron96]
- E5 CNC/woodcarving: centreline paths for V-carving, ribbon-edge paths for relief, depth map (heightmap PNG) for relief carving, stop-cut hints at under-crossings. [R: K3D heightmap; N]
- E6 3D: extrude with weave height and cross-section; ring/bangle wrap with ring sizes; pendant with bail; STL/3MF/OBJ; Blender curve export. [R: Hypatia, mitchmyburgh, Blender add-on]
- E7 Textile charts: cross-stitch/knitting grid chart (Sloss pixel tiles) with symbols and counts, bead peyote/brick charts, embroidery-friendly SVG. [R: Sloss, ClanBadge 12G/12B]
- E8 Leather/pyrography: belt and strap borders fitted to an exact length with proper terminations; print transfer sheets. [N]

## F. Export and import (library `knotwork-format`)

- F1 Export: SVG (clean, grouped by strand/layer, mm viewBox, embedded source model for round-trip), PNG (any DPI, transparent), PDF (vector, multipage), DXF, STL/3MF/OBJ, GIF/APNG, TikZ `celtic` spec, PD code/SageMath, compact text code, clipboard SVG. [O, R]
- F2 Import: own format; compact code; celtic-knot-maker URL; TikZ `celtic` spec; rspencer ASCII; font-tile text (KNOTS Zoo / ClanBadge keymaps); SVG paths as graph; images (A13). [R]

## G. Persistence and sharing

- G1 Versioned, human-readable document format (RON/TOML/JSON; model + styles + view + fabrication settings), forward-compatible, embeddable in SVG. [O]
- G2 Compact letter/URL code for grid knots (share links, QR codes). [O: "letters" format; R: celtic-knot-maker, ClanBadge]
- G3 Local persistence: native file dialogs (desktop); browser storage + download/upload and File System Access where available (web); autosave; recent files. [O]
- G4 Optional server add-on (not before M6): private storage of a user's own documents, single-document share links, render API (SVG/PNG on demand). ~~Public gallery, fork/remix, collections, comments~~ — dropped by owner decision 2026-10-24 (brief D17). [O]
- G5 Real-time collaboration (CRDT) — far future. [N]
- G6 Community template/style packs. [N]

## H. Platforms and tooling

- H1 Dioxus web (WASM, PWA/offline) and desktop (Windows/macOS/Linux) from one codebase; mobile later. [O]
- H2 CLI: `render` (file → SVG/PNG/PDF/DXF/STL), `convert`, `random` (seeded), `analyze`, `batch`/`watch`. [O]
- H3 Library crates published to crates.io with docs and examples; stable semver API; optional bindings (WASM/npm, Python) later. [O]
- H4 Scripting/automation hooks (Rhai or Lua) for power users — far future. [N]

## I. Quality and engineering

- I1 Property tests from theorems (gcd(p,q), gcd(2p,q), ±1 law, alternation invariant, Euler check). [R: research]
- I2 Deterministic rendering with golden-image tests; fuzzing of traversal; performance budget (200×200 grid interactive; WASM bundle size). [N]
- I3 Documentation: user manual, tutorials reproducing historical knots, API docs. [N]

## J. Additions from the persona interviews (v0.2)

Items are numbered to continue each section's series so existing IDs stay stable. Where a v0.1 item was judged too coarse (E3, E6, E7) it is split here and the v0.1 item becomes the umbrella.

### J-A Modelling additions
- A14 **Boundary-following shape fill**: import an outline (letterform, shield, animal); outer strands run parallel to the edge; interior density slider with optional gradient; result is editable graph geometry, not a masked grid. [P7]
- A15 **Flow-field / envelope deformation** of a finished knot along a spline or mesh keeping ribbon width ≈ constant; cone preview. [P7]
- A16 **Sandbox / relaxed-validity mode**: non-alternating weaves and open strands are allowed, flagged amber with an explanation; only exports whose target requires closure are blocked. Needed for hand-flipped crossings (art), teaching diagnosis, and terminations. [P7, P8, P3]
- A17 **Terminations library**: buckle-end, pointed billet end, closed-loop end, strand-merge lead-in, "endless" closure around an exclusion zone; terminations are model objects that end a strand legally (even-parity rule as in Kaplan & Cohen termini). [P3]
- A18 **Variable ribbon width** per strand and along a strand (width profile), plus a "hand-drawn" control (wobble, weight variation, slight cusp overshoot); export centreline + width profile as well as outline. [P7]
- A19 **Odd cell counts and non-square cells** in grid constructors (borders that must be 13 units; 5:7 knitting cells). [P1, P6]
- A20 **Tapered band solver**: top/bottom circumference + height → closed alternating seam on a cone frustum; flat pattern output. [P7]

### J-B Editing additions
- B14 **Classroom mode — retired 2026-10-31.** The dedicated launch mode and shell are removed. Lessons and exercises remain available through Learn in Studio. [P8]
- B15 **Measure tool** and dimension readouts in mm between any two points/strand edges. [P3, P5]
- B16 **Locale-aware numeric input** (decimal comma), unit suffixes in fields ("6 mm", "1/4 in"). [P4]
- B17 **Fit-to-field wizard**: outer size + margin + strand width (+ gap) → candidate cell counts with the exact resulting size to 0.1 mm; rescale keeps breaks. [P1, P2, P3]
- B18 **Cuttability/density check at a requested size**: given W and G and the material, is the design legal, and at what minimum size does it become legal. [P2]

### J-C Styling/rendering additions
- C8 **Transfer-sheet preset**: black lines at 0.25/0.35/0.5 mm, no fills, ribbon-edges-only or centreline-only options, stop-cut ticks at under-crossings, mirror toggle, 100 mm scale bar on every page, leather/field edge lines. [P1, P3, P7]
- C9 **Construction-line print controls**: construction layer at settable grey (15–25 % K) or non-photo blue, finals black, widths in mm; "lightbox mode" (high contrast, thick centreline, no fills). [P8]
- C10 **Mock previews**: painted stencil on a coloured wall (with bridge marks), mock-stitched fabric, engraved wood. [P2, P6]

### J-D Analysis/education additions
- D5 **Worksheet generator and lesson flows**: dot grid at a mm pitch; partial construction (steps 1–n drawn); answer key on a separate page; three differentiation levels; A4/Letter; Welsh/English headers; flows plait → gcd → breaks → symmetry → single strand → history with checkpoints. [P8]
- D6 **Historical corpus with sources and licences**: reconstructed grid files for Kells, Durrow, Lindisfarne, Lichfield/Llandeilo, Welsh and Pictish stones, each with citation and image-licence note. [P8]
- D7 **Counting overlay**: show dots, cells and the gcd formula in the convention the worksheets use; consistent gcd(p,q) vs gcd(2p,q) presentation. [P8]

### J-E Fabrication additions
- E9 **Fit-to-length border wizard**: length, width, exclusion zones (e.g., buckle fold 80–90 mm, hole zone 150 mm), unit repeat → integer repeat candidates with per-repeat stretch (default tolerance ±5 %) or remainder absorbed in a spacer/terminal; closes within ±0.5 mm. [P3, P1, P2]
- E10 **Tool-aware constraint presets and warnings**: user-entered tools (V-tool 60°/6 mm, gouges, chip knife; swivel knife bevel 2–2.5 mm, min inside radius ~3 mm; Cameo blade ~1 mm, hot knife ~2 mm, laser 0.3 mm) → red marks on gaps, regions, cusps and chip angles that violate them. [P1, P3, P2]
- E11 **Chip-carving mode**: convert strands to rows of triangular chips; export stab and slice lines on separate layers; inside-angle warnings. [P1]
- E12 **Machine export profiles**: `lightburn | glowforge | cricut | silhouette | carbide | vcarve | generic` fixing layer names/ids, stroke colours (e.g., cut `#FF0000`, score `#0000FF`, engrave fill `#000000`, registration on a no-output layer), hairline widths, DXF version (R13 flat for Silhouette; 2000+ layered for CAM), forbidden-construct filtering. [P5, P2]
- E13 **Material validation report**: min ribbon/gap/bridge in mm vs preset, bridge *length*, loose-piece and island count with locations, shared-edge duplicates, open paths, path/node budget; JSON output; CLI exits non-zero on failure unless `--force`; export gated red/green in the GUI. [P5, P2]
- E14 **Kerf baked into geometry** (half-kerf outward on outer contours, inward on holes) as an alternative to CAM-side kerf. [P5]
- E15 **Shared-edge de-duplication**: every boundary emitted once even when adjacent regions are separate fills. [P5]
- E16 **Engrave shading fills**: per-segment fills with a darker band on the under-strand near each crossing; hatch density or greyscale PNG at stated DPI; non-overlapping regions per fill layer. [P5]
- E17 **Inlay pairs**: female pocket = ribbon outline; male = mirrored outline offset by a glue gap (0.05–0.1 mm); or start/flat depth parameters for V-carve inlay. [P5]
- E18 **Sheet layout**: N copies nested on a bed (e.g., 495 × 279 mm, 600 × 400 mm) with spacing ≥ 2 × kerf. [P5]
- E19 **Complexity budget and simplification**: path/node count before export; warn at 5,000 paths (Cricut) / ~3,000 points (bureaus); simplify by mm tolerance (default 0.05), never a unitless slider; mat tiling of long borders into 305 mm sheets with numbered overlap tabs and matching registration. [P2]
- E20 **Cut order**: inner windows before outer boundary, small before large. [P2]
- E21 **Two-layer over/under stencil set**: layer A = overs, B = unders, each with its own bridges, shared auto-mirrored registration, configurable junction overlap (default 0.75 mm), optional shading layer; composite painted preview. [P2]
- E22 **3D printability checker** with material presets (castable resin → 925 silver polished: strand ≥ 0.8 mm, gap ≥ 0.4 mm, detail ≥ 0.3 mm; brass; PA12; resin), violations highlighted on the model; presets are editable, shareable files. [P4]
- E23 **Ring/bangle sizing and size runs**: input in ISO circumference, German diameter, US, UK; inner diameter is a hard constraint; optional shrinkage compensation (warned); size-run generator (keep strand width & gap and recompute repeat count, or scale pattern) with filename templates and per-size strand count. [P4]
- E24 **Cross-sections, bails and weights**: half-round/D/flat/rounded-rectangle sections (w × h), over/under height offset, fillets ≥ 0.1 mm, solid backing shank vs openwork; pendant backing disc/outline, fixed-loop or tube bail (opening ≥ 3.5 mm), earring hole 0.9–1.0 mm; volume/weight estimate (silver 10.4 g/cm³, bronze ~8.8). [P4]
- E25 **Watertight mesh and curve hand-off**: boolean-unioned manifold solid (or per-strand bodies), outward normals, chord tolerance 0.01–0.05 mm; 3MF with mm unit and Designer/Copyright/LicenseTerms metadata; OBJ with stated scale; 3D centrelines/ribbon edges as Bézier/NURBS for Blender (add-on) and IGES/STEP for Rhino (later). [P4]
- E26 **Stitch-grid design mode** (first-class, not a post-render conversion): cell size 4–12 stitches, ribbon 1–3, gap ≥ 1, curated tile library with 45° stair-step diagonals and baked over/under, angular vs rounded tiles; chart conventions package (bold line every 10, centre arrows, ~50 greyscale-safe symbols, DMC/Anchor/Madeira legend with counts and skein estimates, fabric/finished-size table for 11/14/16/18 and evenweave, A4/Letter splits with one-row overlap, page map, cover thumbnail); backstitch outline layer breaking correctly at under-crossings; colour+symbol / symbol-only / colour-only variants. [P6]
- E27 **Knitting gauge mode**: sts and rows per 10 cm → cells drawn at true proportion; row numbering flat vs in-the-round; float-length (>5–7) and colours-per-row warnings. [P6]
- E28 **Bead modes**: peyote (half-bead column offset), brick, loom/square; bead aspect input; even/odd count; tubular repeat check; word chart ("3A, 2B, 1A…"). [P6]
- E29 **Thermal-transfer preset** (tattoo): 300 dpi PNG at 1:1 mm, pure black, line weight in mm (≥ 0.3), mirror, auto-split along roll length (≤ 208 mm wide). [P7]
- E30 **Box wrap**: continuous border over four sides with closing corners; export as four strips with corner marks. [P1]
- E31 **Border along an imported outline** (sporran flap, sheath, shield) with corners resolved and margins in mm. [P3, P7]
- E32 **Depth annotations** per strand/region ("ground 3 mm", "under −1.5 mm") on transfer sheets and CNC exports. [P1]

### J-F Export/import additions
- F3 **Layered PSD** or per-layer PNG zip (Procreate Gallery Import keeps PSD layers; SVG is not importable there). [P7]
- F4 **Game/3D-ready output**: torus-identified `--tile` PNG with reported period; optional SDF PNG; glTF 2.0 (`.glb`) with weave height and UVs; polyline-with-z (CSV/PLY). [P9]
- F5 **Plotter-grade centreline output**: one closed, pre-ordered path per strand (vpype `linemerge` a no-op; pen-ups ≈ strands), `--under-gap none|mm`, `--flatten 0.05mm`, Inkscape layer convention. [P9]
- F6 **User zoomorph heads**: import a head SVG, mark its neck port; scaled to ribbon width; odd-parity warning; stays an editable group in export. [P7]
- F7 **Import existing Inkscape stencil files** to reuse sizes and registration (low priority). [P2]

### J-G Persistence/sharing additions
- G7 **Private by default**: nothing leaves the device without an explicit action; server and gallery can be disabled entirely; no accounts for the core; no telemetry. [P3, P4, P6, P8]
- G8 **Fabrication presets stored in the document** (material, kerf, bridge minimum, profile) so a re-render years later matches. [P5]
- G9 **User pattern/style packs** as plain folders (border + unit length, width, tooling preset, notes) shareable without Git. [P3, P6]
- G10 **Format longevity promise**: documented migration policy; old files always open; `knotwork schema` publishes the JSON Schema. [P6, P1, P9]

### J-H Platform additions
- H5 **Determinism contract**: named, pinned PRNG (ChaCha8 or xoshiro256**); same seed + same minor version → byte-identical model on x86, ARM, wasm32; golden tests in CI. [P9]
- H6 **Published JSON Schema** and `knotwork schema`; `-` for stdin/stdout; `--json` on `analyze`; `watch`. [P9]
- H7 **Bindings designed in from the start**: `no_std + alloc` core with no `std::fs`/threads; `knotwork-wasm` via wasm-pack with TypeScript types (no Dioxus/PNG encoder in the bundle); PyO3 contributions welcome. [P9]
- H8 **Pen and touch as a gate for creatives**: Apple Pencil pressure and palm rejection in the web app; iPad PWA with reliable local saving; share-sheet export. [P7, P3, P6]
- H9 **Classroom-safe web build**: one allow-listed domain, no third-party CDNs/fonts/analytics, no network calls after load, < ~10 MB initial bundle, usable on a 4 GB Chromebook, privacy statement for school IT. [P8]
- H10 **Localisation set**: en, hu, cy (Welsh), de, fr, it, es; community translations accepted. [P1, P7, P8]

### J-I Quality additions
- I4 **Library performance budget** separate from the GUI: 1000×1000 grid traced in < 1 s native; strand count update < 100 ms on a 20×20 grid in the GUI. [P9, P1]
- I5 **Real-hardware test matrix**: Silhouette Cameo, Cricut Maker, LightBurn + CO₂, Glowforge, Carbide Create, an SLA printer, a 4 GB Chromebook, iPad Safari. [P2, P5, P8]
