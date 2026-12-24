# Celtic knots and Celtic-knot generators — research report

Research date: 2026-10-24. This folder holds the findings of two research passes plus three independent verification passes. This file is the synthesis: what a Celtic knot is, how every known generator models it, a master catalogue of tools, the union of features they provide, the gaps, and (§8) what the second pass closed. The detailed notes carry the per-claim citations.

**Pass 1 — landscape**

| File | Contents |
|---|---|
| [`celtic-knots.md`](./celtic-knots.md) | Domain: terminology, history (Roman → Insular → Revival), manual construction methods (Bain, Iain Bain, Meehan, Sloss), the mathematics (chequerboard colouring, gcd strand-count theorems, breaklines as smoothings), rendering conventions, variants, bibliography |
| [`celtic-knot-algorithms.md`](./celtic-knot-algorithms.md) | Academic/algorithmic approaches: Cromwell 1993, Mercat, Glassner 1999–2000, M. Kaplan & Cohen 2003, Fisher & Mellor 2004, CelticGraph 2023, Akleman 2009, tile/mesh methods; comparison table; design takeaways |
| [`tools-open-source.md`](./tools-open-source.md) | ~45 open-source / desktop / library / typesetting tools, each with model, features, licence, status, exports; feature catalogue |
| [`tools-web-mobile-commercial.md`](./tools-web-mobile-commercial.md) | Web apps, mobile apps, shareware, font products, AI "generators"; pricing; feature catalogue; user-requested gaps with forum evidence |

**Pass 2 — implementation depth** (see §8)

| File | Contents |
|---|---|
| [`literature-supplement.md`](./literature-supplement.md) | The exact dot-grid ↔ planar-graph dictionary (verified against Gross & Tucker Thm 3.6); mirror-curve theory (Gerdes, Jablan, Gross & Tucker) with the ±1 toggle law and single-strand procedures; Cromwell 1993 reconstructed via Seaton; all remaining Mercat tutorial pages; Antonsen & Taalman's filters and counts; a sourced random-generation procedure |
| [`impl-grid-tools-source.md`](./impl-grid-tools-source.md) | Source reads of six break-grid engines (hanzi-knot, celtic-knot-maker, ckt, dmackinnon1, colerehbein, TikZ `celtic`): lattices, parity rules, tracing, counting, turn-back geometry, repair/join/mirror algorithms, ckt's full 26-knoxel table; cross-tool tables; consolidated pseudocode |
| [`impl-graph-tools-source.md`](./impl-graph-tools-source.md) | Source reads of the planar-graph engines (Knotter in depth; Mercat's web editor; Blender add-on; jamis; icovellavna; weave): half-edge/handle traversal under all four edge states, cyclic-order computation, cusp geometry per style, Bézier handle rules, gap techniques, SVG emission order; consolidated pseudocode |
| [`curve-and-ribbon-rendering.md`](./curve-and-ribbon-rendering.md) | The numbers: Glassner's Tables 1–3 transcribed, Kaplan & Cohen's smoothing constants and meta-point rules verbatim, CelticGraph's tangent/arm-length formulas; a geometric definition of the pointed ("spade") return; width/gap proportions across tools; offset-curve and under-gap techniques with trade-offs; spline-family comparison |
| [`ornament-layouts-symmetry.md`](./ornament-layouts-symmetry.md) | Zoomorphs (Kaplan & Cohen terminus/spine/force; Mercat semi-encapsulation; Allen's rules); Allen's six classes and eight elementary knots; corner strategies; annular/disc/triangular/hexagonal/ring layouts with strand-count formulas; which symmetries commute with the parity rule (derived, with worked examples); key patterns and spirals; data-model implications |

Method: four research agents (pass 1) and five (pass 2) fetched primary sources — papers via DOI/Crossref/arXiv/Bridges archive, repositories via raw source files and the GitHub/GitLab APIs, vendor pages, Wayback captures for dead tools; where agents aborted, the sources (`ckt.tcl`, `start.ps`, `celtic.dtx`) were read directly. Independent fact-checking agents then re-fetched sources for **65 sampled claims** across both passes (41 in pass 1: 35 PASS / 6 PARTIAL / 0 FAIL; 24 in pass 2: 24 PASS). All PARTIALs and the one cross-document conflict found in pass 2 have been corrected in the notes (§7).

---

## 1. What a Celtic knot is (the one-paragraph version)

A Celtic knot is a decorative drawing of a closed knot or link in which a ribbon of constant width weaves strictly **over, under, over, under** at every crossing. Historically it is a **plait** (a regular diagonal weave on a rectangular grid) that has been **broken and rejoined**: remove a crossing, and reconnect the four loose ends either "top-to-top / bottom-to-bottom" or "left-to-left / right-to-right". Those two rejoinings are the **breaklines** (walls) that turn a boring plait into a knot. The tradition appears in late-Roman mosaics, is carried into Insular art c. 600–900 (Durham fragment c. 650, Book of Durrow, Lindisfarne c. 715–720, Book of Kells c. 800, Pictish stones, high crosses), and was re-popularised by George Bain's *Celtic Art: The Methods of Construction* (1951). Details and sources: [`celtic-knots.md` §1–2](./celtic-knots.md).

Three facts from the mathematics matter for any generator (all verified against the sources in [`celtic-knots.md` §3.8](./celtic-knots.md) and [`celtic-knot-algorithms.md` §9](./celtic-knot-algorithms.md)):

1. **Every planar graph codes a knot** (Mercat). Put one crossing at the midpoint of each edge and follow the edges as walls; the result is the *medial graph* of the planar graph. A rectangular plait is just the grid graph; a breakline is just an **edge deletion** (threads bounce across) or **edge contraction** (threads bounce along).
2. **Over/under never needs a global walk.** Because the faces of any 4-regular plane graph can be chequerboard-coloured, a fixed *local* per-edge rule ("left strand over right", or "sign from the colour of the face on your left") yields a consistent **alternating** weave by construction, whatever breaklines are present (Mercat & Artigue 2022; CelticGraph 2023 Thm 4.1). On a grid this degenerates to the familiar row/column-parity rule.
3. **Strand counts are closed-form only for unbroken plaits**: a *p*×*q* panel has **gcd(*p*,*q*)** strands, an annular border gcd(2*p*,*q*), a rectangular frame of width *n* 2·gcd(|*p*−*q*|,*n*) (Fisher & Mellor 2004). Once breaks are added you trace (union-find over half-edges); toggling one break changes the count by exactly −1, 0 or +1.

---

## 2. The four ways generators model a knot

Every tool surveyed uses one of these representations (or post-processes someone else's curves):

| Model | Idea | Over/under | Breaklines | Strengths | Limits | Used by |
|---|---|---|---|---|---|---|
| **A. Break grid** (Bain / Meehan / "mirror curves") | Rectangular lattice; diagonal bands cross at every cell-side midpoint; user adds walls | Free, from cell parity | Walls between same-parity dots; H or V | Trivial to implement, fast, intuitive click editing, counts easy | Rectangles only (no circles/triangles/meshes); corner cases hard-coded | b2KIT, LaserBurn, dmackinnon1, celtic-knot-maker, colerehbein, Elsts/positron96, hanzi-knot, CKT, KnotWize, KnotworkWorker, TikZ `celtic`, rspencer01, mitchmyburgh, tikitu, Glassner Part 1 |
| **B. Planar graph** (Mercat / Tait graph) | Any planar graph; one crossing per edge; threads = medial | Local per-edge rule → alternating | Per-edge state: crossing / inverted / wall (contract) / hole (delete) | Arbitrary shapes, circles, irregular panels, surfaces; mathematics for free; subsumes A | Large regular plaits are laborious to draw edge by edge; curve smoothing is the hard part | Knotter, KnotsBag, K3D, entrelacs.net editor, jamis/celtic_knot, icovellavna, M. Kaplan & Cohen 2003 |
| **C. Mesh edges** (B applied to a 3D mesh) | Mesh edges = crossings, faces = graph faces; walk half-edges | Offset along face normal, sign from twist × direction | "Straight" (untwisted) edges | 3D knotwork on any surface; remesh for density; twill weaves | No interactive breakline editing; output needs touch-up | Blender celtic-knot (Newgas) + 2 other add-ons; Akleman 2009; Glassner Part 3; Kaplan & Cohen §6 |
| **D. Tile / font alphabet** (Sloss / Truchet) | Each cell is one of a fixed set of pre-drawn tiles (81 in Sloss; X/T Truchet; 26 "knoxels"; ~190 font glyphs) | Baked into the tile | A tile variant | Renders anywhere a font or image works; cross-stitch/bead friendly; cheap | User must pick matching tiles (no validation) unless driven by A; fixed angles | ClanBadge, Celtic Knots BA, CTAN `knot`, KNOTS Zoo/`Knot`, Jo Edkins, Hypatia Studio, celtic-knot-scad, flypig, Glassner Part 2 |
| **E. Path post-processing** | Take arbitrary curves, find intersections, cut gaps on the under strand | Manual flip per crossing (Inkscape) or auto-alternate (TikZ `knots`, nibart) | n/a | Works on hand-drawn art | Not a generator: no grid, no strands, no counts | Inkscape Knot LPE, TikZ `knots` (spath3), Typst `nibart` |

The literature's verdict ([`celtic-knot-algorithms.md` §12](./celtic-knot-algorithms.md)): model **B** with a half-edge/rotation-system data structure is the robust core; **A** is its rectangular special case and should be offered as a UI, not as the data model; **D** is a renderer, not a model.

---

## 3. Master tool catalogue

Status/stars/dates are as of 2026-10-24 (GitHub/GitLab API or vendor page). "Structural" = models grid/graph and derives real alternating over/under. Full per-tool write-ups are in the two tools notes.

### 3.1 Interactive structural editors (desktop)

| Tool | Model | Platform / licence / price | Status | Export | Distinguishing features |
|---|---|---|---|---|---|
| **Knotter** (Mattia Basaglia) | B | C++/Qt; GPLv3+ | 0.9.6 (2013); trivial commits to 2023; dormant | SVG, PNG/BMP/JPG/TIFF, `.knot` | Per-edge type (regular/inverted/wall/hole); per-edge Gap/Slide/Curve; 4 cusp styles (pointed/round/polygonal/ogee) + plugins; stackable outline borders; auto per-strand colouring; trace over image; 4 languages |
| **KnotsBag** (Hypatiasoft) | B | Mac/Win/Linux; proprietary €22 | 2.1.0, ~2016; stale | SVG, AI | Mercat's "four links"; polygon/polygram/fractal generators; 28 video tutorials; ~10 languages |
| **K3D / Knots3D** (Steven Abbott) | B | Windows, Visual Basic; (licence unverified) | historic | VRML, POV, OBJ, DXF, STL, EMF/WMF, height map, XYZ | First implementation of Mercat's method; AutoGrid templates; rings/bracelets; CNC height maps |
| **Celtic Knot Thingy** (Doug Zongker) | A (26 knoxel tiles) | Tcl/Tk + PostScript; free non-commercial | dead; mirrored at `megacoder/ckt` | EPS, `.kn` | Rubber-band breaks with auto-repair; union-find strand colouring; ribbon/simple/dual/abut styles; flood-fill masking; 200×200 grid |
| **KnotworkWorker 1.2** (Goldcup) | A | Windows; freeware | live download (Win95→11) | BMP, `.KWD` | Breakline Editor; 60 user-creatable "KnotworkStyles" (rendering as fonts); multi-knot page layout, rotate/flip/layers |
| **celtic-knotwork** (mitchmyburgh) | A | Python/Kivy; no licence | 2015 | JSON, **STL** | Corner styles; skeleton view; direct STL extrusion with cross-section controls |
| **Knot3D** (flypig) | D (Sloss tiles, random) + 3D | Win/Linux GTK; MIT | 0.1.4 (2013) | PLY | Random 2D/3D cuboid knots; weave height; per-loop colours; seeds shared with web app |
| **Beltane** / **XamhainII** (jjk) | D (stroke sets) | macOS ObjC++ / C++ GL | 2010 / 2009 | — | Editor / screensaver; historic |
| **BramvdKroef/Celtic-Knots**, **Celtic-Knot-Editor** (Tinka8ell) | A / D | Java / Python-tk | 2011 / 2021 | — | Minimal editors |

### 3.2 Web structural generators and editors

| Tool | Model | Price / licence | Status | Export | Distinguishing features |
|---|---|---|---|---|---|
| **b2KIT Celtic Knot Generator** | A | free, client-side | live 2026 | vector, **PDF with construction sheet** | Tap dot to cycle crossing→H→V; strand/crossing/length readouts; rounded vs pointed; re-validates weave each change |
| **LaserBurn AI Ornament Studio** | A (preset families + seeded random) | free design; **$49** unlocks exports | live 2026 | SVG, DXF, **STL**, project (all paid) | Plait/Chain/Rings/Crosses/Carpet-page/Random; seed + density + mirror/rotation; mm units, kerf, min-bridge checks; cut-lattice + interlace layers; strand count; undo/redo |
| **dmackinnon1/celtic** | A | free; no licence | 2022 | SVG | Click secondary points for walls; **crossing/region/loop counts**; palettes (per-strand); JS API |
| **celtic-knot-maker** (evoluteur) | A | MIT; npm; PWA | 2026-10 | SVG, PNG 2000px, URL state | 2–16 × 2–12 grid; **mirror modes** 4-way/L-R/T-B; templates; **"Join the strands"**; ribbon/double/outline; per-strand colour; swap over/under |
| **colerehbein/celtic-knots** | A (36-tile matrix) | MIT | 2026-10 | PNG | Symmetric randomize; open/close border; single-file build; tests |
| **Elsts generator / positron96 fork** | A | free | fork live; original 404 | SVG (fork) / PNG | Grid editor; shadow; built "for CNC machining" |
| **hanzi-knot** (Zhiyao-Yan) | A (mirror curves) | MIT | 2026-07 | SVG, PNG | Chinese character → wall map; **automatic single-loop repair** with proven ±1 law; 6 styles; per-loop colours |
| **entrelacs.net editor** (Mercat) | B | free | live | SVG, JSON, **SageMath** | Vertex/edge tools; force relaxation (stiffness, repulsion, min angle); tangent handles 30–60°; right-click flip; knot invariants |
| **icovellavna-logic**, **dsschwarz/weave**, **knot-doodler**, **oscherler/celtic**, **Celtic-explorer** | B / B / A / A / A | ISC / none / MIT / none / none | 2014–2024 | SVG (some) | Small graph or grid editors |
| **Jo Edkins designers** (×5) | D (GIF tiles) | free | live, unchanged since ~2015 | screenshot; text state (not on tablet page) | Automatic tile choice from cell occupancy; manual tile mode; tilted knots; rotating elements; touch version |
| **Hypatia Studio Celtic Knot Creator** | D (tile palette) + 3D | free; 3D-print upsell | unmaintained 2019 | 3D model | **Flat / round (bangle) / ring** layouts with ring sizes; weave styles flat/touching/separate; mm dimensions; validation |
| **flypig Celtic Knots** | D (Sloss) + Bézier, random | free | updated 2024-05 | PNG | Seed, "weirdness", 180° symmetry, rope gaps, guides |
| **OBYX `knots.obyx`** (Ben Griffin) | D (font tiles) + maze generator | free, GPL | live | text in KNOTS font | Mirror L-R/T-B/both/180°; H/V tiling; border width; style mix |
| **KnotWize** (Beekeeper Labs) | A | free | **dead** (Java applet) | PNG (transparent), print | Drag walls; **4-fold reflect toggles per axis**; block tool; 5 ribbon patterns |
| **Rosie Leaman** | A | free | minimal | — | Parametric grid only |
| **knotmaze** (levilindsey) | tangle graph + physics | custom | 2026-10 | — | Procedural knot *mazes*; Catmull-Rom + Verlet relaxation; URL seeds |

### 3.3 3D / DCC / fabrication

| Tool | Model | Licence | Status | Output | Distinguishing features |
|---|---|---|---|---|---|
| **Blender Celtic Knot** (Adam Newgas / BorisTheBrave) | C | MIT; 88★ | 2024-03, Blender 4.0 | Bézier / pipe / ribbon mesh | Any manifold mesh; remesh (edge-subdivide, medial); **Twist Proportion**; **twill** weave; weave up/down; crossing angle/strength; **per-strand / per-braid** materials; presets + undo |
| **celtic-knottery**, **CelticKnotAddon** | C | GPL-3 / none | 2022 / 2023 | Blender curve | Independent reimplementations |
| **celtic-knot-scad** (beanz) | D (ASCII tile alphabet) | CC BY-SA 4.0; 32★ | 2020 | STL via OpenSCAD | Solid ribbons; bracelet use |
| **knotwork-soundholes** (Gernreich) | annular plait / torus knot | CC0 | 2026-10 | **mm-true SVG, cut + engrave layers** | Guitar rosettes; `LEADS×BIGHTS` coprime ⇒ one strand; rim anchors; validation |
| **celtic-knots-3d** (ptrgags) | voxel generalisation | none | 2019 | — | Experimental |

### 3.4 Code libraries, CLIs, typesetting

| Tool | Model | Licence | Status | Output | Notes |
|---|---|---|---|---|---|
| **`Knot` + KNOTS Zoo font** (MrBenGriffin) | D (font ligatures) | GPL-3 / OFL; 26★ | 2023 | text → vector via font | CLI: symmetry **N/H/V/F/R**, `--border`, **`--htile/--vtile`**, seed, connectivity, **zoomorphic heads/beaks** (80 variants of the X tile) |
| **rspencer01/celtic** | A (ASCII spec) | MIT; 33★ | 2021 | PNG | `generate_braid` for borders |
| **tacaswell/knots** | A (Bain stages 1–3) | BSD-3 | 2025 | SVG templates | For hand-tracing |
| **jamis/celtic_knot** | B | public domain | 2010 | curves | Ruby; walls on edges |
| **bezborodow/celtic-knot** | plain plait | BSD-3 | 2024 | SVG | Ruby CLI |
| **codeplea/celtic_knots** | A, Hermite splines | GPL-3 | 2017 | screensaver | Animated |
| **pfh/ghostsurn** | tile sampler (WFC-like) | GPL-2; 30★ | 2022 | — | Knotwork is one tileset |
| **Inkscape Knot LPE** | E | GPL-2+ | maintained | SVG | Gap length (stroke-width units), gaps-in-both, tri-state crossing switcher, signs persist across edits; **no generator extension exists** |
| **TikZ `celtic`** (Andrew Stacey, CTAN) | A | LPPL 1.3 | 1.1 (2016) | PDF | Declarative `crossings={x,y,type}`; **`symmetric crossings`** (4-fold); **`ignore crossings`** (carve regions/frames); `flip`; per-component styles |
| **TikZ `knots`** (spath3) | E | LPPL 1.3c | 2.9 (2026-05) | PDF | Over/under for arbitrary paths |
| **Typst `nibart`** | E | MIT | 2026-10 | PDF/SVG | Hobby paths; `knot()` auto-alternating; "weave" style; `nibframe` page frames |
| **CTAN `knot`** (METAFONT, 1992) | D | free | archived | TeX | Glyph tileset |
| Misc. verified repos: `twentylemon` (Cromwell impl.), `azer89`, `leobel2004` (Gross & Tucker), `przemko` (Prolog CP), `CharlesNaylor` CA knotwork, `FractionalRadix` ×3, `Eslsamu`, `loopspace/Processing-*` | various | mostly none | 2015–2024 | — | See `tools-open-source.md` Part 3 |

### 3.5 Font-as-tileset products (commercial)

| Product | Price | Notes |
|---|---|---|
| **ClanBadge Celtic Knot Font** (Daniel Isdell) | $20 each (Outline/Filled/Inverse), $29 (3D); triangle fonts $20; charted cross-stitch/bead fonts $25; vector sets (AI/EPS/CDR/WMF/DXF) $30–50; bundles $44–98 | ~190 glyphs, 3 edge styles; 3×3 key block; break glyphs; identical keymaps across styles (layer in Photoshop); "9000+ copies sold"; round knots by tutorial only |
| **Celtic Knots BA** (Bannigan Artworks) | from $14.95 | MyFonts; glyph sections combine |
| Others from Devroye's index (Scriptorium *Knotwork*, Flgheadh, Knot Maker, Noeuds, VT Celtia, RicoWare) | — | seen in index only; unverified |

### 3.6 Mobile

| App | Platform | Price | Status | Notes |
|---|---|---|---|---|
| **KnotArt** (Grey Swans) | Android | $1.99 | updated 2025-12; "1+ downloads"; no rating | Grid editor per screenshots; no documentation |
| **tikitu/knotwork** | iOS (GitHub only, not App Store) | MIT | pushed 2026-10-24 | Knotware tiles; tap-cycle breaks; cell masking; explicitly no save/share/undo |
| iOS App Store | — | — | — | **No structural designer found** (8 iTunes Search API queries); only rope-knot guides and tile puzzles |

### 3.7 Research systems (paper only, no released code)

Glassner's Visual Basic programs (1999–2000; later C#); M. Kaplan & Cohen's Utah system (2003) and Kaplan–Praun–Cohen remeshing (2004); CelticGraph's Vanted add-on (2023; `celticknots.online` unreachable); Doyle & Semwal cellular-automata canvas (2013); Parks's RenderMan pipeline (2004); Drewes & Klempien-Hinrichs collage grammars (2000). See [`celtic-knot-algorithms.md`](./celtic-knot-algorithms.md).

### 3.8 Adjacent / non-structural (excluded from feature counts)

**KnotPlot** (knot-theory visualiser, $27.18, actively maintained; author: "wasn't really designed to do Celtic knots"); AI text-to-image wrappers marketed as generators — **NightCafe**, **Canvus AI** (whose own instructions say "broken alternations are a tell that the AI cheated"), **Deep Dream**; Krita brush pack; *Celted* and *Knotwork Puzzle* games.

**Searched for and not found / dead:** celticknotfont.com, celticknotwork.com, celtic-knots.net, knots.blended.be, w-shadow.com original, isotropic.org CKT page, beekeeperlabs KnotWize, Softpedia/CNET shareware, Illustrator/Affinity/Corel plugins, Embird/Hatch modules, Grasshopper definitions (food4rhino: 0 results), Inkscape generator extensions, `pycelticknot`, Rust `celtic` crate, `jsknot`. Shadertoy / Observable / Wolfram / GeoGebra / CodePen / Thingiverse could not be fetched (403/JS/login) and are **unverified**.

---

## 4. Unified feature catalogue

Union of every feature observed across the structural tools above, grouped, with representative providers. Counts are approximate (tools with the feature / ~45 structural tools catalogued).

### Modeling
| Feature | Providers | Prevalence |
|---|---|---|
| Rectangular break grid with parity over/under | b2KIT, LaserBurn, dmackinnon1, celtic-knot-maker, colerehbein, Elsts/positron96, hanzi-knot, CKT, KnotWize, KnotworkWorker, mitchmyburgh, rspencer01, TikZ `celtic`, tikitu, BramvdKroef, oscherler, knot-doodler, Celtic-explorer | very common |
| Planar graph with per-edge type (crossing / inverted / wall / hole) | Knotter, KnotsBag, K3D, entrelacs editor, jamis, icovellavna, weave | 7 |
| Mesh edges as crossings (knots on 3D surfaces) | Blender add-ons ×3 | 3 |
| Tile / font / image alphabet | ClanBadge, Celtic Knots BA, CTAN `knot`, KNOTS Zoo, bask3twork, Jo Edkins, Hypatia, celtic-knot-scad, tikitu, flypig, Beltane, ghostsurn | common |
| Gap-cutting on arbitrary paths | Inkscape LPE, TikZ `knots`, nibart | 3 |
| Pattern families / templates / presets | LaserBurn (6), celtic-knot-maker (plait, frame, cross, window, rings, random), b2KIT (trefoil), hanzi-knot, KnotworkWorker styles, Blender presets | 6 |
| Random generation with **seed** | LaserBurn, flypig, `Knot`/OBYX, knotmaze, Blender (fixed seed), celtic-knot-maker, colerehbein, dmackinnon1, Knot3D, codeplea | 10 |
| Twill / non-plain weave | Blender add-on | **1** |
| Explicit per-crossing flip | Knotter (inverted edge), entrelacs (right-click), Inkscape (switcher) | 3 (+ global swap in TikZ, celtic-knot-maker, CKT) |
| Cell masking / non-rectangular panels / open frames | CKT (flood fill), KnotWize (block tool), tikitu, Jo Edkins, TikZ `ignore crossings`, `Knot --border` | 6 |
| Automatic single-strand repair / "join strands" | hanzi-knot (algorithmic, ±1 law), celtic-knot-maker (button) | **2** |
| Force/physics relaxation of the scaffold | entrelacs editor, knotmaze | 2 |
| Zoomorphic terminals (heads, beaks) | `Knot`/KNOTS Zoo | **1** (Kaplan & Cohen in research only) |
| Image input (trace / bitmap → walls / attach images) | Knotter (background trace), hanzi-knot (bitmap → walls), Eslsamu; Kaplan & Cohen terminus/spine/force (research) | 3 |
| Real-world units + fabrication validation (kerf, min bridge, islands) | LaserBurn, Hypatia, knotwork-soundholes | 3 |
| Encapsulation / capsules (sub-knot as reusable unit) | research only (Mercat §8, Kaplan & Cohen §5) | **0 shipped** |

### Editing
| Feature | Providers |
|---|---|
| Tap a dot to cycle crossing → H-break → V-break | b2KIT, celtic-knot-maker, tikitu |
| Drag / rubber-band walls | KnotWize, CKT, celtic-knot-maker, mitchmyburgh; click-pairs with rectangle shortcut: dmackinnon1 |
| Graph tools (add vertex, chain edges, toggle edge, snap, merge nodes) | Knotter, entrelacs editor, KnotsBag, weave |
| Auto-repair of illegal break combinations | CKT |
| Undo / redo | Knotter, Blender, Inkscape, LaserBurn (explicitly absent in tikitu and most web tools) |
| Per-selection style overrides | Knotter |
| Multi-knot page layout (layers, rotate, flip) | KnotworkWorker |
| Hover preview of an edit | colerehbein |
| Resize grid while keeping fitting breaks | celtic-knot-maker |

### Symmetry and layout
| Feature | Providers |
|---|---|
| Mirror user edits live (H / V / 4-way) | KnotWize (dead), celtic-knot-maker, TikZ `symmetric crossings` |
| Symmetry only in random generation | LaserBurn (mirror or rotation), flypig (180°), `Knot`/OBYX (N/H/V/F/R), colerehbein |
| Seamless tiling (H/V repeat) | `Knot`/OBYX |
| Borders / frames | `Knot --border`, LaserBurn (1–2 rows), celtic-knot-maker frame, rspencer01 `generate_braid`, TikZ ignore-region, FractionalRadix3, dmackinnon1 `borders()` |
| Circular / annular / ring | knotwork-soundholes (CLI SVG), Hypatia (3D bangle/ring), Glassner P2 "Circular Knot Assistant" and Kaplan & Cohen circular generators (research); **no interactive 2D annular editor** |
| Non-square lattices (hex, triangular, tilted) | Kaplan & Cohen hex generator (research), Jo Edkins tilted tiles; graph/mesh tools implicitly |
| Arbitrary planar shapes | Knotter, KnotsBag, entrelacs, K3D |
| 3D surfaces / solids | Blender add-ons, Knot3D (cuboids), Hypatia, K3D, Glassner P3 nets |

### Styling and rendering
| Feature | Providers |
|---|---|
| Ribbon width | nearly all |
| Under-crossing gap size | Knotter, Inkscape (stroke-width units), flypig, Glassner |
| Crossing position slide along edge | Knotter |
| Corner / cusp styles | Knotter (pointed, round, polygonal, ogee, plugins), mitchmyburgh (3), CKT (round/square), tikitu, b2KIT (rounded/pointed), Hypatia (round/sharp), dmackinnon1 (square/smooth) |
| Outline / double / multiple stacked outlines | Knotter (stackable), celtic-knot-maker (ribbon/double/outline), CKT (ribbon/simple/dual/abut), ClanBadge (4 styles), KnotworkWorker (60 KnotworkStyles), KnotWize (5 patterns) |
| Per-strand colouring | Knotter (auto), CKT (union-find), Blender, celtic-knot-maker, hanzi-knot, TikZ `celtic path N`, dmackinnon1 palettes, Knot3D, mitchmyburgh |
| Per-braid colouring (crossing strands differ) | Blender add-on only |
| Strand / crossing / region counts | b2KIT, LaserBurn, dmackinnon1, hanzi-knot, Glassner P1; knot invariants: entrelacs editor |
| Colour schemes / themes | celtic-knot-maker (5), hanzi-knot (6), dmackinnon1 (11 palettes) |
| Fill patterns, transparency, joint styles | Knotter |
| Drop shadow | positron96 fork |
| Curve construction | Bézier (Knotter, Blender, entrelacs, celtic-knot-maker, flypig), cubic Hermite (codeplea; Kaplan & Cohen → B-spline), Catmull-Rom (knotmaze), Hobby (nibart), arcs (b2KIT, Glassner) |
| 3D weave height / separation | Blender, Hypatia, Knot3D, Glassner P3 |
| Animation | screensavers (codeplea, XamhainII), Processing sketches; none interactive |

### Output and export
| Format | Providers |
|---|---|
| SVG | Knotter, KnotsBag, dmackinnon1, celtic-knot-maker, b2KIT, positron96, hanzi-knot, knotwork-soundholes, entrelacs, bezborodow, tacaswell, knot-doodler, Inkscape; LaserBurn (paid) |
| PNG / raster | Knotter, celtic-knot-maker (2000 px), colerehbein, rspencer01, hanzi-knot, flypig, KnotWize, Elsts; BMP: KnotworkWorker |
| PDF | b2KIT (+ construction sheet), TikZ, nibart |
| EPS / PostScript | CKT, KnotPlot |
| AI | KnotsBag; ClanBadge vector sets |
| DXF | K3D, KnotPlot, ClanBadge vector sets; LaserBurn (paid) |
| STL / 3D | mitchmyburgh, celtic-knot-scad, Blender (any), K3D, Hypatia (model), Knot3D (PLY); LaserBurn (paid) |
| Laser layers (cut / score / engrave), kerf-aware | LaserBurn (paid), knotwork-soundholes (free) |
| Cross-stitch / bead charts | ClanBadge charted fonts (static glyphs only) |
| Text-in-font workflow | `Knot`/OBYX, ClanBadge, Celtic Knots BA, CTAN `knot` |
| SageMath / invariants | entrelacs editor |
| Project files | Knotter `.knot`, CKT `.kn`, KnotworkWorker `.KWD`, mitchmyburgh JSON, entrelacs JSON, Hypatia save, LaserBurn (paid) |
| URL-encoded state (share link) | celtic-knot-maker, hanzi-knot, knotmaze; seed-only: flypig, LaserBurn, `Knot` |

### Integration and platform
Blender add-ons (3); Inkscape (LPE only); OpenSCAD library; LaTeX/TikZ (2) and Typst packages; fonts usable in any application; npm package (celtic-knot-maker); JS/TS/Ruby APIs (dmackinnon1, colerehbein, hanzi-knot, jamis); Lua scripting (KnotPlot); CLIs (`Knot`, rspencer01, bezborodow, knotwork-soundholes); PWA/offline single-file builds (celtic-knot-maker, colerehbein); plugin system (Knotter); localisation (Knotter 4, KnotsBag ~10, entrelacs 7 languages); touch versions (Jo Edkins tabknot, tikitu).

---

## 5. Gaps and opportunities

Synthesised from both tool notes (with forum/vendor evidence cited there):

1. **No tool offers both grid editing and free graph editing.** Grid tools cannot do circles or irregular shapes; graph tools (Knotter, entrelacs) make regular plaits laborious. The planar-graph model subsumes the grid, so a grid *UI* over a graph *model* is unoccupied ground.
2. **No interactive 2D circular / annular / ring editor.** Round knots exist only as fixed clipart (ClanBadge), a 3D bangle wrapper (Hypatia), a CLI (knotwork-soundholes), or hand tutorials. b2KIT: "It makes alternating weaves on a square grid and nothing else." A Rhino user: "Celtic pattern generator that can put different Celtic Patterns around the edges of boundary curves. It's a plugin waiting to happen."
3. **Live symmetric editing is almost extinct.** Only the dead KnotWize applet mirrored user-drawn walls 4-fold with per-axis toggles; celtic-knot-maker (2026) and TikZ `celtic` are the only live equivalents, and neither offers rotational symmetry for manual edits.
4. **Free, fabrication-ready vector export is rare.** Real over/under geometry with cut/score/engrave layers, kerf and mm units exists only behind LaserBurn's $49 unlock or in the niche knotwork-soundholes CLI. The positron96 fork exists solely because people wanted SVG "for CNC machining".
5. **Mobile is empty.** Zero structural designers on the iOS App Store; one $1.99 Android app with ~no users; one unreleased open-source iOS project.
6. **Zoomorphic / terminal ornament** is offered only by Ben Griffin's font generator; no interactive editor does it, although Kaplan & Cohen (2003) published the terminus/spine/force rules.
7. **Encapsulation** (reusable sub-knots with snapping), described by Mercat and implemented by Kaplan & Cohen, has never shipped in a public tool.
8. **Strand feedback is fragmented.** Counts (b2KIT, LaserBurn, dmackinnon1, hanzi-knot) and per-strand colour (Knotter, CKT, Blender, celtic-knot-maker, hanzi-knot) rarely co-exist with symmetry, templates and SVG export in one place; "join strands" / single-strand repair appears in only two tools.
9. **Non-square lattices** (hex, triangular) are research-only (Kaplan & Cohen's hex generator; Glassner's curved nets).
10. **Editable output.** Blender users ask for curves rather than meshes "so I'd be able to alter the thickness long after creation"; most web tools export flattened SVG with no centreline/parametric layer.
11. **Undo/redo and shareable state** are absent from most web tools; URL state exists only in the three newest OSS apps.
12. **Twill and other weaves** exist only in the Blender add-on.
13. **3D/STL export** is mostly paid (LaserBurn), historic (K3D), or indirect (Blender, OpenSCAD).
14. **Licensing hygiene.** Many small repos are unlicensed (dmackinnon1, CKT, Beltane, oscherler, Celtic-explorer, FractionalRadix, BramvdKroef, mitchmyburgh); the Blender add-on's MIT licence is in the README/header only (GitHub API reports none).
15. **Search is polluted by AI "generators"** that cannot guarantee alternation, so users looking for a structural tool are mostly steered to non-structural ones.

Features that exist in **exactly one** tool (differentiators worth studying): twill weave and per-braid colouring (Blender add-on); proven ±1-law single-loop repair (hanzi-knot); per-edge gap/slide and stackable outlines (Knotter); seamless tiling + zoomorphs + CLI seeds (`Knot`); declarative `ignore`/`symmetric` regions (TikZ `celtic`); PDF construction sheet (b2KIT); force-relaxed graph scaffold (entrelacs); mm-true laser layers for free (knotwork-soundholes).

---

## 6. Design takeaways for a generator (condensed)

Full argument with citations in [`celtic-knot-algorithms.md` §12](./celtic-knot-algorithms.md).

1. **Data model = planar graph with a rotation system** (half-edges; vertex → cyclic order of incident edges). Edges carry a state ∈ {cross, wall-across (delete), wall-along (contract), flip}. The rectangular grid is a constructor, not the model.
2. **Threads = medial traversal**: from a half-edge, turn to the next edge in rotation, cross at its midpoint, repeat; visited flags give components in O(E).
3. **Over/under = local rule** from the face 2-colouring (or Mercat's left-over-right guide). Never walk a strand to alternate; it is unnecessary and fails on large designs.
4. **Breaklines = edge states**, so they compose with any graph (circles, meshes, irregular panels). Use Glassner/Wackrill local tests to update strand counts incrementally; use Antonsen & Taalman's "no tails / no ladders" filters for random generation.
5. **Curves: tangents first, smoothing second.** Give each crossing a tangent (±45°, user-adjustable 30–60°), build Hermite/Bézier segments, insert Kaplan & Cohen's **meta points** at breaklines so bounced threads do not kink, optionally resample to a B-spline; CelticGraph's min–max-curvature arm length is the principled knob.
6. **Ribbons by offsetting** ±w with self-overlap culling; under-gaps by trimming near crossings; constant width; pointed ("spade") returns as the Celtic default with round as an option; chequerboard-derived region colouring.
7. **Unit tests from the theorems**: gcd(p,q) panel, gcd(2p,q) annulus, 2·gcd(|p−q|,n) frame; one break changes the count by −1/0/+1; every diagram alternating.

---

## 7. Verification log and corrections

**Pass 1.** Two independent fact-check agents re-fetched sources for 41 sampled claims (17 academic, 24 tool). Outcomes: 35 PASS, 6 PARTIAL, 0 FAIL, 0 unverifiable. Corrections applied to the notes:

| Finding | Correction made |
|---|---|
| Antonsen & Taalman (Bridges 2021): 3×2 type-1 designs form **48** Burnside classes, not 40 (41 connected) | fixed in `celtic-knot-algorithms.md` §6 |
| CelticGraph's main theorem is numbered **4.1** in arXiv v2, not "Theorem 1"; published as LNCS 14465 pp. 18–35, DOI 10.1007/978-3-031-49272-3_2 | fixed throughout `celtic-knot-algorithms.md` |
| Kaplan & Cohen cite "I. Bain 1966" — that is the paper's own error (book is 1986) | annotated *sic* in `celtic-knot-algorithms.md` §4 |
| KnotsBag author "Géraud Bousquet" is not on hypatiasoft.fr; it comes from Mercat's Contributions page | source corrected in `tools-open-source.md` |
| Jo Edkins' tablet designer has no text-box save/load (only the automatic/manual pages do) | fixed in `tools-web-mobile-commercial.md` |
| TikZ `celtic` README does not say "crossings alternate"; the alternation statement is in the package documentation | wording fixed in `tools-open-source.md` |
| Knotter's GitHub stub points to `gitlab.com/mattia.basaglia/Knotter` (redirects to `mattbas`) | noted in `tools-open-source.md` |
| KnotPlot Linux builds are dated 2025-03, only Win/macOS are 2026-10 | noted in `tools-open-source.md` |
| `celtic-knots.md` had marked Glassner's and Kaplan & Cohen's internals "(unverified)" although the algorithms agent read both in full | cross-references added; verification notes updated |

Misattributions in the original brief (and in circulation) that the research corrected, all source-verified:

- **"Computer Generated Celtic Design" (EGSR 2003) is by Matthew Kaplan & Elaine Cohen (Utah), not Craig S. Kaplan (Waterloo).** Craig Kaplan's thesis and publication list contain no Celtic work; `cs.uwaterloo.ca/~csk/other/celtic/` is a 404.
- **Glassner's Part 1 DOI is 10.1109/38.788804** (not .788805, which is unregistered); Part 2 10.1109/38.799751; Part 3 10.1109/MCG.2000.6111418.
- **George Bain's 1951 book was published by W. MacLellan, Glasgow** (Wikipedia's "Constable" is wrong; the Dover reprint's catalogue record is explicit).
- The year of Mercat's *Pour la Science* article is **uncertain** (cited as 1997 by Kaplan & Cohen and 2001 by Akleman et al.).

Known limits of this research: Cromwell 1993 full text (paywalled) was reconstructed from citing papers; general web search engines were partly bot-walled (DuckDuckGo after ~3 queries, Bing/Brave/Mojeek), so Marginalia, the GitHub/GitLab/npm/crates/iTunes APIs, and direct URL fetches carried the tool discovery; JS-only platforms (Shadertoy, Observable, Wolfram Demonstrations, GeoGebra, CodePen, Thingiverse, Unity/Houdini/Substance stores) could not be inspected and may hold additional demos.

**Pass 2.** Two further fact-check agents re-fetched sources for 24 claims drawn from the five new notes (14 literature/theory incl. Gross & Tucker Thm 3.6, Gerdes' DOI, Antonsen & Taalman's counts, Glassner's constants, Kaplan & Cohen's Eq. 1 and terminus rule, CelticGraph's formulas, Inkscape defaults, Allen 1904, Farris, Seaton, Wackrill; 10 source-code claims incl. Knotter's traversal tables and defaults, Mercat's editor, hanzi-knot, celtic-knot-maker, colerehbein, dmackinnon1, ckt's knoxel table, TikZ `celtic` defaults, Blender `STRAIGHT`). Outcome: **24 PASS, 0 FAIL**. Corrections made during pass 2:

| Finding | Correction made |
|---|---|
| Kaplan & Cohen breakpoint types were glossed the wrong way round in pass 1: **Type 1 = bounce *along* = edge contraction (Mercat "thickened", Knotter "wall", Blender `STRAIGHT`); Type 2 = bounce *across* = edge deletion (Mercat "slashed", Knotter "hole")** — derived from K&C's own rules and meta-point definitions, independently reached by the literature agent and confirmed against the verbatim §3.6 text | fixed in `celtic-knot-algorithms.md` §4, comparison table and §12; figure gloss in `curve-and-ribbon-rendering.md` §B.6 replaced |
| Gerdes 1997 DOI is `10.1016/S0097-8493(97)00015-0` (the brief's `…00014-1` does not exist) | recorded in `literature-supplement.md` §0 |
| Pass-1 note said Cromwell's "even number of strings" parity; pass 2 supplies the mechanism (odd panel sizes put a crossing at a rectangle corner — see TikZ `celtic` analysis) | noted in `impl-grid-tools-source.md` §6.1 |
| arXiv:1106.3784 is Jablan et al. "Mirror-Curves and Knot Mosaics" (2011); "Knots in Art" (Symmetry 2012) is a different paper by the same authors and was not obtainable | already distinguished in `literature-supplement.md` §2.1 and bibliography |
| Glassner's quarter-circle constant 0.543474 is not the standard 0.552285 (his error bound <0.005 holds; the standard value gives <0.0003) | already noted in `curve-and-ribbon-rendering.md` §A.5 |

Residual uncertainties carried forward: the year of Mercat's *Pour la Science* article (1997 vs 2001; two citing sources each); Cromwell 1993 and 2008 full texts; Gerdes' books; Meehan's and Bain's zoomorph/spiral chapters; Åström & Åström's exact rosette formulas; Antonsen & Taalman's web tool (rant.codes) offline.

---

## 8. Second pass: what was closed and what remains

The first pass concluded that the *model* was fully understood but five areas were thin. Status after the second pass:

| Gap identified after pass 1 | Status | Where |
|---|---|---|
| **Implementation-level traversal spec** (half-edge walk under all wall states, degenerate cases) | **Closed.** Knotter's four edge types are tiny permutation tables over (end × side) handles; its hand-side bookkeeping is traced and verified; Mercat's editor does the same with two involutions; jamis shows the walk-based alternative and its crash on isolated nodes. Consolidated `next_half_edge` pseudocode with all four states, rotation-order construction (atan2 sort; loops as two darts; multi-edges via bent midpoints), strand closing/dedup, and the local over/under rule. | `impl-graph-tools-source.md` §1.4–1.6, §3.2, §7(b), §8 |
| **Dot-grid ↔ graph mapping** | **Closed and proven.** Panel = medial of P_p×P_q on cell centres; crossings = 2pq−p−q−#breaks; primary (type-0) breakline = edge deletion = Mercat slash = K&C Type 2; secondary (type-1) = contraction = thickened = K&C Type 1; roles swap on the dual; the outer face handles the border with no explicit border breaks (Gross & Tucker Thm 3.6, Cor. 3.7, Prop. 4.1). Six grid engines' coordinate conventions tabulated and shown equivalent up to a global flip. | `literature-supplement.md` §1; `impl-grid-tools-source.md` §7(a)–(b) |
| **Curve aesthetics / numbers** | **Largely closed.** Glassner's Tables 1–3 (elbow, short-arc, long-arc Bézier control points for five band thicknesses on a 32×32 cell) transcribed; K&C's Eq. 1 (`1·UserScale·Dist·Angle`, Dist = spacing/12.5, Angle = angle/4, UserScale 5–15), damping, Schoenberg intervals, meta-point positions; CelticGraph θ* and arm-length rules; every surveyed tool's turn-back construction and default proportions (band 0.23–0.38 cell; under-gap 0.15–0.6 w; Inkscape gap 3 × stroke). A constant-width pointed return is defined geometrically (outer edge mitred at `P = V − (h/sinθ)·b̂`, inner edge kept as an arc). **Still empirical:** which of these looks best for a given cell size — K&C give no numeric meta-point offset or gap; expect a short prototyping loop. | `curve-and-ribbon-rendering.md` §A–D; `impl-grid-tools-source.md` §7(d); `impl-graph-tools-source.md` §1.7, §7(d) |
| **Ribbon / gap rendering mechanics** | **Closed.** Five techniques catalogued with the tools that use each and their trade-offs: geometric interruption (Knotter), overlay occlusion by exact Bézier splitting (Mercat), painter's halo (ckt, TikZ, celtic-knot-maker, hanzi-knot), outline-only cap trick (colerehbein), parameter trimming (Inkscape), 3D offset (Blender/K&C). SVG emission orders given. Offset-curve references verified. | `curve-and-ribbon-rendering.md` §E; `impl-graph-tools-source.md` §7(f), §8.7 |
| **Source reads of the best OSS implementations** | **Closed.** Twelve codebases read: hanzi-knot (±1 law, passage-state union-find repair, candidate costs, parity precheck), celtic-knot-maker (orbit brute-force join, mirror orbits, templates as wall sets, URL base-3 packing), ckt (full 26-knoxel table and illegal-pair rules), dmackinnon1, colerehbein (36-tile matrix derivation), TikZ `celtic` (tracer, clip-redraw, why size must be even), Knotter, Mercat's editor, Blender add-on, jamis, icovellavna, weave. Licences tabulated. | both `impl-*.md` |
| **Theory for grids *with* breaks** | **Closed beyond expectation.** Mirror-curve literature supplies: Wackrill/Glassner/Jablan toggle rules unified; a derived proof that type-0-only designs obey an exact ±1 law with `#components ≡ gcd(p,q) + #breaks (mod 2)` (matches hanzi-knot's tested law); Jablan's monolinear construction; G&T's "Celtification" theorem; mosaic number = p+q. | `literature-supplement.md` §2 |
| **Random generation** | **Closed.** Antonsen & Taalman's tail/donut/twist/sink/ladder definitions and all counts; density and symmetry parameters of five shipped generators; a recommended procedure with per-step provenance (density → walls of length 1–3 → symmetry orbit → rejection filters → single-strand repair → seed). | `literature-supplement.md` §5 |
| **Symmetry vs. alternation** | **Closed.** Orientation-preserving isometries (90°/180° rotations, whole-cell translations) commute with the parity rule; mirrors and glides anti-commute, so a mirror-symmetric break set is "turn-over" symmetric, not in-plane mirror symmetric. Implementable rule: map the break set, recompute the weave, expose one `globalFlip`. Cromwell/Seaton's 10 realisable frieze groups and Farris's 80 layer groups recorded. | `ornament-layouts-symmetry.md` §4 |
| **Non-core ornament** (zoomorphs, corners, circular/triangular layouts, key patterns, spirals) | **Adequately covered for a data model; thin on manual-tradition detail.** K&C's terminus/spine/force rules verbatim with the even-parity constraint; Mercat's semi-encapsulation; Allen 1904's six classes, eight elementary knots as break recipes, zoomorph proportions; three corner strategies with strand-count consequences; graph constructions for annulus (gcd(2p,q)), disc, triangle (⌊(p+1)/2⌋), hexagonal (kagome medial), ring-wrapped. Key patterns and spirals confirmed to need separate engines sharing only canvas/symmetry/export. **Unobtained:** Bain's and Meehan's zoomorph/spiral chapters, Cromwell 2008's knot-type statistics, Åström's rosette formulas. | `ornament-layouts-symmetry.md` |

**Net assessment.** The engine (model, traversal, over/under, breaklines, counting, repair, random generation, symmetry, layouts) is now specified to the level of language-neutral pseudocode with every rule traceable to a verified source or a derivation from one. The remaining unknowns are aesthetic (choice of spline family and constants for a target look) and belong in a prototype, not in further reading.
