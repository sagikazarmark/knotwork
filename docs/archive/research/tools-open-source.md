# Celtic knot / knotwork generators: open-source, desktop and code-library survey

Research date: 2026-10-24. Scope: open-source projects, desktop applications, code libraries, and
typesetting/CAD ecosystems that generate Celtic knotwork (interlace). Web-only SaaS tools are
out of scope except where they are open source or where they are the acknowledged inspiration
for an open-source tool. Star counts, dates and licences are from the GitHub REST API on the
research date unless noted. Statements I could not confirm from a fetched source are marked
"(unverified)".

A note on the two dominant "representations" used throughout:

- **Grid + breaklines (Bain / Meehan / "mirror curves")** – a rectangular lattice of cells; a
  plait of diagonal bands crosses at every cell-side midpoint; the designer inserts *breaks*
  (walls) that make bands turn back instead of crossing. Over/under is determined by
  checkerboard parity and never needs solving. Rendering is per-tile (a small tile alphabet)
  or by tracing strands.
- **Planar graph (Mercat / entrelacs.net)** – any planar graph is the "scaffold"; each edge
  carries one crossing at its midpoint; strands run around faces; each edge can be a normal
  crossing, an inverted crossing, a "wall" (strands bounce along the edge) or a "hole"
  (strands bounce across the edge). Over/under alternates automatically along a strand.
  Rendering is by Bézier segments between successive edge midpoints.

Mesh-based 3D tools (Blender add-ons) are the planar-graph method applied to a polygon mesh:
edges = crossings, faces = graph faces.

---

## Part 1: Desktop applications and editors

### Knotter

- **URL(s):** Homepage <https://knotter.mattbas.org/> (MediaWiki; now redirects/partly archived – I read it through the Wayback Machine); canonical repo <https://gitlab.com/mattbas/Knotter> (the GitHub stub README points to `gitlab.com/mattia.basaglia/Knotter`, which redirects there); old GitHub mirror <https://github.com/mbasaglia/Knotter> (now a stub README pointing to GitLab); downloads were on SourceForge (`sourceforge.net/projects/knotter/files/0.9/`), AUR package `knotter`, OS/2 port at netlabs.
- **Author / maintainer:** Mattia Basaglia ("Glax", mbasaglia / mattbas).
- **Platform / language / license:** C++ / Qt (README: "Qt Framework, should work with 4.7 or later", CMake ≥ 3.5). GPLv3-or-later (GitLab project shows `COPYING` = GNU GPLv3). Cross-platform: source tarball, Windows 32/64 zips, Debian/Ubuntu .deb (Qt4), AUR, OS/2 build.
- **Status:** Last release tag **0.9.6** (2013-12-18). GitLab: 636 commits, 8 branches, 6 tags; last commits 2022-02 ("Remove some deprecation warnings"/revert) and **2023-02-06** ("Make links https"). GitHub mirror: 27 stars, 4 forks, 42 open issues, last push 2019-11 (mirror only). Effectively dormant; builds against Qt4/Qt5-era APIs. Website stated "Current Development: Version/0.9.7" (never released).
- **How it works:** Planar-graph (Mercat) model. README: "a designer for Celtic knotworks, using the mathematical correlation between knots and graphs." The user draws **nodes and edges**; each edge hosts one crossing at its midpoint. Per-edge **Edge Type** (manual, v0.9.5): *Regular* (one rope over the other), *Inverted* (over/under swapped), *Wall* ("ropes follow the edge without crossing"), *Hole* ("ropes turn back without crossing") – i.e. breaklines are modelled as edge attributes, exactly Mercat's four edge kinds. Over/under is implied by the alternating rule; *Inverted* lets you flip a crossing. Each node is a **cusp**; per-node *Cusp Style* with four built-ins: *Pointed*, *Round*, *Polygonal*, *Ogee* (plus plugin-defined shapes). Curves are Bézier segments controlled by "Curve" (handle size) at both nodes and edges; "Gap" = distance between rope ends where one passes under; "Slide" = offset of the crossing position along the edge; node "Angle" = minimum angle between edges for a cusp to be drawn; "Distance" = cusp point offset from the node.
- **Features:**
  - Tools: *Select* (click/rubber-band, drag to move, double-click to snap to grid or create a node, context menu), *Edge Chain* (click to add node+edge in sequence), *Toggle Edges* (click/drag between nodes). Grid for precise editing. "Creating a knot from an image" tutorial (trace over a bitmap).
  - Global vs. selection styling: Default Style dialog applies to the whole knot; Selected Nodes / Selected Edges dialogs override per element.
  - Colours: single colour, user-defined colour list cycled per rope, or **automatic per-strand colouring** ("assigns a distinct color to each rope, this may be useful to study the topology").
  - Width (rope thickness), Joint Style (bevel/miter/round), fill Pattern (solid, dense, diagonal cross… "SVG export does not support pattern").
  - **Borders**: stackable outlines, each with its own colour and width (multiple outlines).
  - Transparency.
  - Plugins ("Extensible through plugins" – cusp shapes etc.; the plugin list page is empty in the archived copy).
  - Export: SVG, PNG, BMP, JPEG, TIFF "and many others" (Qt image formats). Native human-readable project format (`.knot`, JSON-like).
  - i18n: English (US/UK), Italian, Czech, Russian.
  - Undo/redo (Qt editor; standard, listed in Dialogs manual – assumed from screenshots, (unverified) in detail).
- **Inputs / outputs:** Input = interactively drawn graph (optionally over a background image). Output = SVG and raster images; native `.knot` files.
- **Limitations / notes:** No grid/breakline paradigm – every crossing is an explicit edge, so large regular plaits are laborious compared with grid tools. No 3D output. Release binaries are from 2013 and target Qt4; building on modern systems needs work. The GitHub mirror README explains the GitLab move. The most feature-complete *open-source desktop editor* in this survey for styling (cusps, gaps, slide, borders).
- **Evidence:** Read GitLab README (raw), GitLab API tags/commits, GitHub repo page, Wayback copies of `knotter.mattbas.org/Knotter` (2019), `Manual/Graph/Style` (2017), `Manual/Graph/Selection_Style` (2016), `Manual/Tools` (2019), `Manual/Plugins/List` (2017).

### KnotsBag (closed-source, commercial; included for completeness)

- **URL(s):** <http://www.hypatiasoft.fr/> and <http://www.hypatiasoft.fr/Folder_KnotsBag/Pages_HTML/KnotsBag_A.html>
- **Author / maintainer:** Géraud Bousquet (Hypatiasoft) — the name is not shown on hypatiasoft.fr itself; it is given on Mercat's [Contributions page](http://www.entrelacs.net/-Contributions-.html), which links KnotsBag under that name.
- **Platform / language / license:** Mac (10.5–10.9 builds), Windows, Linux. Proprietary, €22 cross-platform licence. Language not stated.
- **Status:** Version 2.1.0; site copyright 2016; Mac builds target OS X 10.9 → effectively abandoned.
- **How it works:** Mercat planar-graph method: "You just have to create a graph… you create points with the mouse and you link the points with one of the four different links available. KnotsBag makes the knot from the graph." (the four links = regular/inverted/wall/hole).
- **Features:** Colours, widths; polygon/polygram/fractal generators (screenshots "Polygons", "Polygram", "fractals"); export **SVG** and **AI**; 28 video tutorials; translated into ~10 languages.
- **Inputs / outputs:** Interactive graph → SVG/AI.
- **Limitations / notes:** Closed source; Mercat's site calls it "a splendid implementation of my method".
- **Evidence:** hypatiasoft.fr index and KnotsBag page; entrelacs.net Contributions page.

### Celtic Knot Thingy (ckt) – Doug Zongker, preserved by megacoder

- **URL(s):** <https://github.com/megacoder/ckt> ("Celtic Knot Thingy -- so it doesn't disappear"). Original author URL embedded in the PostScript header: `http://www.cs.washington.edu/homes/dougz/` (dead).
- **Author / maintainer:** Doug Zongker (original); mirrored by "megacoder".
- **Platform / language / license:** Tcl/Tk (`wish`) GUI + PostScript prolog (`start.ps`). No licence file (1 star, last push 2017-06-16).
- **Status:** Archival snapshot; two files (`ckt.tcl` ~30 KB, `start.ps`).
- **How it works:** Grid + breaklines, tile-based. Two interleaved dot lattices (even-parity "primary" and odd-parity "secondary" markers). Breaks are drawn by rubber-banding between dots (horizontal or vertical); `fixup_breaks` deletes illegal break combinations (odd cells can't have both H and V; even cells can't have H with V(i+1), etc.). Each cell's 4-bit break code + parity + column parity indexes a **26-entry "knoxel" table** (`masterlist`) giving the tile id; `-1` marks impossible configurations. Over/under comes from column parity, with a "reverse interlace" toggle. **Strand identification by union-find** over adjacent knoxels → primary colour per strand; a "secondary colour" is derived from neighbouring strands for the dual/abut styles. Output is PostScript using `drawknoxel` procedures with `roundknoxels` or `squareknoxels`.
- **Features:** Grid up to **200×200** (Tk scales); cells can be turned off (masking) by right-click or **flood-fill** of a break-bounded region; styles *ribbon*, *simple*, *dual*, *abut* (each sets PS width/separation/offset); square or round corners; monochrome or per-strand colour; toggle grid lines, break display, marker dots; reverse interlace; save/load `.kn` text files; EPS output fitted to US-letter.
- **Inputs / outputs:** Interactive; `.kn` save files; EPS/PostScript out.
- **Limitations / notes:** Tcl/Tk only; no SVG; no symmetry tools. Important historically as an early (late-1990s) complete break-grid editor with per-strand colouring.
- **Evidence:** Read `ckt.tcl` in full; repo contents listing.

### Beltane and XamhainII (jjk)

- **URL(s):** <https://github.com/jjk/Beltane> ("Editor for celtic knotwork, running on OS X"), <https://github.com/jjk/XamhainII> ("Celtic knotwork screensaver for OS X").
- **Author / maintainer:** jjk (Jens Kilian, per README narrative; name (unverified)).
- **Platform / language / license:** Beltane: Objective-C++ (Cocoa), no licence file, 2 stars, last push 2010-10. XamhainII: C++/OpenGL screensaver, GPL-3.0, 2 stars, last push 2009-12.
- **Status:** Abandoned (2009–2010).
- **How it works:** Beltane source tree shows `KnotModel`, `KnotEngine`, `KnotSection`, `KnotworkStyle`, `Stroke`, `StrokeSet` and a `strokes/` directory – a tile/stroke-set approach (strokes composed per grid section). XamhainII README: "In 1997 I wrote the first version of this screensaver for the BeOS… ported it to X11… later to OpenGL."
- **Features:** Beltane: document-based editor with style objects (details (unverified) – no README). XamhainII: random animated knotwork screensaver.
- **Limitations / notes:** Historic macOS code; unlikely to build today.
- **Evidence:** GitHub repo page for Beltane (file list); XamhainII README via API.

### celtic-knotwork (mitchmyburgh) – Kivy desktop app with STL export

- **URL(s):** <https://github.com/mitchmyburgh/celtic-knotwork>
- **Author / maintainer:** Mitch Myburgh. Python/Kivy; no licence; 1 star; last push 2015-06.
- **How it works:** Square grid with primary/secondary dot grids ("a 4x4 knot is actually based on an 8x8 grid"); breaklines drawn between dots of the same colour ("Blue and red breaklines cannot cross"); strands (bands) identified and randomly coloured; "skeleton" view (straight-line centre lines for hand drawing) vs. final curved knot.
- **Features:** Tabbed multi-document UI; save/load JSON; grid size X/Y; grid units; band width; **corner style** (Right Angle, Curve, Straight Line); toggles for dots/grid/breaklines/skeleton/knot; **3D output to STL** with rounded-rectangle cross-section (width, height, corner radius, triangle count, overlap, slices per cell), template plot.
- **Limitations / notes:** Kivy dependency; small project; one of the few open tools with direct STL extrusion.
- **Evidence:** README via GitHub API (decoded).

### Celtic-Knot-Editor (Tinka8ell) and Knot / KNOTS Zoo font (MrBenGriffin)

- **URL(s):** <https://github.com/MrBenGriffin/Knot>; font at <https://fontlibrary.org/en/font/knots>; <https://github.com/Tinka8ell/Celtic-Knot-Editor>.
- **Author / maintainer:** Ben Griffin (Knot, font); Tinka8ell (editor).
- **Platform / language / license:** Python 3 (Knot: CLI generator, GPL-3.0 code + SIL OFL / GPL font; 26 stars, last push 2023-02-28). Celtic-Knot-Editor: Python 3 + tkinter, GPL-3.0, 2 stars, last push 2021-09.
- **How it works:** **Font-tile** approach. Each glyph is a cell with four edges, encoded clockwise from the top as a 4-letter ligature: `O` (no connection), `I` (straight), `X` (twisted/crossing), and zoomorphic `H` (head) / `B` (beak) variants ("the original character XXXX now has 80 variations"). A text string of such ligatures typeset in *KNOTS Zoo* renders as knotwork – so any text editor with ligature support becomes a renderer. `Knot` generates the ligature text procedurally using maze "miners" (forked from the author's `Amaze`).
- **Features (Knot CLI):** `-x/-y` width/height in cells; `--straights` and `--zoo` balance sliders; **symmetry** `N/H/V/F/R` (none, horizontal mirror, vertical mirror, 180° flip, 90° rotate); `--border N` (knot as a border of thickness N); `--htile/--vtile` (horizontally/vertically tileable); `--connectivity` (longer threads); `--worker` Miner/Spiral/Filler; `--random SEED` (deterministic); output encoding HIBOX ligatures or Unicode PUA `U+E000`. iOS font profile (`.mobileconfig`) included.
- **Features (editor):** tkinter grid editor over the KnotZoo font; intended to seed from `Knot`.
- **Inputs / outputs:** Parameters → text; render via font in any app (Adobe glyph panel, text editors).
- **Limitations / notes:** No vector export as such (the text *is* the vector when typeset); corner/edge handling limited to the glyph set; GUI "not yet available" in `Knot`.
- **Evidence:** Knot README (raw), Celtic-Knot-Editor README (API).

### bask3twork (k3DW)

- **URL(s):** <https://github.com/k3DW/bask3twork> – "wxWidgets application for random generation of Celtic Knots using the font at http://clanbadge.com (font not included)". C++, 1 star, last push 2024-02-13, no licence; README not retrievable (404).
- **Notes:** Another font-tile renderer (Clanbadge "Celtic Knots" font, proprietary). Details (unverified).

### Knotwork (tikitu) – iOS tile app

- **URL(s):** <https://github.com/tikitu/knotwork>. Swift (SwiftPM, iOS 26+), MIT, 7 stars, **actively pushed 2026-10-24**.
- **How it works:** Tile images after Chaz Boston Baden's *Knotware* ("his tile images, used with permission"); grid with break lines. "Tap a point… on a segment, the break line there cycles through horizontal, vertical and none; in the middle of a cell, the cell empties or fills. Drag straight along a row or column to cut the knot along that line."
- **Features:** Bordered knot fills screen; break cycling; cell masking; tilesets: original images or code-drawn "smooth"/"sketch"; pointed-corner toggle. Explicitly lacks save/share/undo.
- **Notes:** Started as `@tinyknotwork` Tracery bot. Shows the modern mobile variant of the break-grid editor.
- **Evidence:** README (raw).

---

## Part 2: 3D / DCC integrations

### Celtic Knot add-on for Blender (BorisTheBrave / Adam Newgas)

- **URL(s):** <https://github.com/BorisTheBrave/celtic-knot>; wiki Tutorial <https://github.com/BorisTheBrave/celtic-knot/wiki/Tutorial>; blog posts <https://www.boristhebrave.com/2014/05/07/celtic-knots/> and <https://www.boristhebrave.com/2018/01/26/celtic-knots-1-0-now-with-twills/>.
- **Author / maintainer:** Adam Newgas (BorisTheBrave).
- **Platform / language / license:** Blender Python add-on (single file `celtic-knot.py`, `bl_info` version 2.1.0, `"blender": (4, 0, 2)`). MIT (stated in README and file header; GitHub shows no licence metadata). 88 stars, 11 forks, 41 commits.
- **Status:** Last commit **2024-03-09 "Fixes for blender 4.0"**; README: "Tested with Blender 4.0." Not archived; low activity but functional on 4.x. Forks/relatives: `jjk-code-otter/celtic-knottery` (GPL-3, 2022, "draw Celtic Knots on the surface of any simple mesh… Crossing points occur at the mid-points of the edges… corners are created at any edge bordering a single face", adds a Properties panel) and `tbornottb/CelticKnotAddon` (2023, "Now updated for the latest API"; options Offset, Handle Scale, Bevel Depth, Bevel Resolution, Use Vertex Normals; also credits entrelacs.net). Neither is a GitHub fork of the original.
- **How it works:** Mesh-edge (planar-graph) model: "Strands only ever cross each other at midpoints of edges in the input mesh." A `DirectedLoop` walker (`visit_strands`) follows BMesh face loops; at each edge the per-edge *twist* decides whether the strand hops to the adjacent face (`TWIST_CW`/`TWIST_CCW` = crossing) or continues around the same face (`STRAIGHT` = Mercat "wall"); boundary edges are `IGNORE`. **Celtic weave** = all twists in the same direction (plain weave) with a `Twist Proportion` (percent of edges that twist; the rest are straight, chosen with a fixed `seed(0)`). **Twill weave** = heuristic edge colouring voting scheme "largely based off Cyclic Twill-Woven Objects, Akleman et al. 2011" producing over-2/under-2. Over/under displacement: at each crossing the point is offset along the averaged loop normal by `Weave Up`/`Weave Down` depending on twist and direction. Curve rendering: one closed Bézier spline per strand through edge midpoints; `Handle Type` *Auto* or *Aligned* with `Crossing Angle` (default 45°) and `Crossing Strength` setting handle vectors in the tangent/binormal frame.
- **Features:**
  - Remesh pre-pass: *None*, *Edge Subdivide*, *Medial* (also exposed as a standalone "Geometric Remesh" operator).
  - Output types: *Bezier* (3D curve, `twist_mode MINIMUM`), *Pipe* (bevelled curve converted to mesh; `Thickness` radius), *Ribbon* (polygon strip per strand with UVs; `Length`/`Breadth` as % of face).
  - Coloring: *None*, *Per-strand* (unique material per closed loop), *Per-braid* (greedy graph colouring so crossing strands get different materials).
  - Operator has `REGISTER, UNDO, PRESET` → redo panel, undo, presets.
  - Works on any manifold mesh (platonic solids, Suzanne), i.e. 3D knotwork on surfaces.
- **Inputs / outputs:** Selected mesh → Blender curve/mesh objects (export via Blender to SVG-from-curve add-ons, OBJ/STL/FBX etc.).
- **Limitations / notes:** No interactive breakline editing – "walls" are only available statistically via Twist Proportion (or by editing the mesh). Blog: "The knots often include elaborate variations and unusual angles that the plugin does not attempt to create, so touching up the resulting path in blender may be necessary."
- **Evidence:** README, wiki Tutorial, both blog posts, full `celtic-knot.py` source, commits API, API JSON for the two related add-ons and their READMEs.

### celtic-knot-scad (beanz) – OpenSCAD library

- **URL(s):** <https://github.com/beanz/celtic-knot-scad>
- **Author / maintainer:** Mark Hindess ("beanz"). OpenSCAD; **CC BY-SA 4.0**; 32 stars, 6 forks; last push 2020-08-10; README: "API is still in development and is likely to change."
- **How it works:** Tile alphabet. Two APIs: `knot([...ascii rows...], tile_width=5)` using *pieces* (2×2 tile blocks, alphabet like `<~>`, `!&;`, `[-]`) and `fine_knot([...])` using single *tiles* (letters). Alphabets are generated by `knot-piece-alphabet.scad` and `knot-tile-alphabet.scad`. Over/under is baked into each tile's geometry (ribbons are extruded solids).
- **Features:** ASCII-art specification; tile width parameter; 3D solid output (made for a bracelet).
- **Inputs / outputs:** OpenSCAD code → STL/3MF via OpenSCAD.
- **Limitations / notes:** Manual tile selection (no breakline solver); rectangular only.
- **Evidence:** README (raw), API JSON.

### celtic-knots-3d (ptrgags)

- **URL(s):** <https://github.com/ptrgags/celtic-knots-3d> – "A generalization of celtic knots to 3D (2019)". Rust + Python helper scripts (`celtic_tiles_3d.py`, `make_cell.py`, `make_grid.py`, `mirror_3d.py`). 1 star, no licence, last push 2019-12. No README. Experimental voxel/3D-tile generalisation (details (unverified)).

### Knotwork Sound Holes (Gernreich)

- **URL(s):** <https://github.com/Gernreich/knotwork-soundholes>, writeup <https://gernreich.github.io/knotwork-soundholes/>.
- **Platform / language / license:** Node.js scripts, no dependencies, **CC0 1.0**; pushed 2026-10-23.
- **How it works:** Annular/circular layout. Two generators: `plait_soundhole.js` (even-crossing two-ribbon plait, `N` lobes → `2N` crossings) and `knot_soundhole.js` (single-strand torus-knot interlace, `LEADS × BIGHTS`, must be coprime; `gcd(L,B)` = number of components). Produces millimetre-true SVG ("1 user unit = 1mm") with cut (black) and engrave (blue) layers; rim anchors so the rosette stays attached to the soundboard; validation report ("loose islands (CW) must be 0").
- **Features:** CLI via env vars (`LEADS`, `BIGHTS`, `OUT`); preview renderer; 3D turntable viewer; thirteen shipped samples.
- **Notes:** Niche but a verified open-source example of **circular/annular knotwork** with fabrication constraints.
- **Evidence:** README (raw).

---

## Part 3: Code libraries and scripted generators

### celtic (dmackinnon1) – JavaScript library + SVG editor

- **URL(s):** <https://github.com/dmackinnon1/celtic>; live <https://dmackinnon1.github.io/celtic>; blog posts on mathrecreation.com (2018).
- **Author / maintainer:** Dan MacKinnon. JavaScript; **no licence**; 23 stars, 4 forks; last push 2022-09-30.
- **How it works:** Grid + breaklines. `Grid(h,w)` with primary/secondary lattices; `grid.borders()`; breaks via `grid.from(x,y).to(x2,y2)` on the secondary grid; `grid.randomLines()`. Renderers: `RibbonKnotDisplay(grid, cellSize, bg, fg)` etc. generate static SVG. `celtic_calc.js` computes **crossing counts and region counts**.
- **Features:** Library (`celtic_base.js`, `celtic_display.js`, `celtic_editor.js`, `celtic_calc.js`); interactive SVG editor; random knot generation; strand/region statistics.
- **Inputs / outputs:** JS API or editor → SVG.
- **Evidence:** README (raw), API JSON.

### celtic-knot-maker (evoluteur / Olivier Giulieri)

- **URL(s):** <https://github.com/evoluteur/celtic-knot-maker>; demo <https://evoluteur.github.io/celtic-knot-maker/>; npm `celtic-knot-maker` 1.0.0.
- **Platform / language / license:** Plain HTML/CSS/JS, no build step, installable PWA; **MIT**; 1 star (new, created 2026-10-03, last push 2026-10-10).
- **How it works:** Bain method, stated explicitly: "A knot starts as a plait: bands running diagonally across a grid and crossing at the middle of every cell side. A break at a crossing cuts the two bands and joins their ends the other way… The over and under never needs fixing: the crossings sit on the cell sides like the squares of a checkerboard, a band going down and right is over on the vertical sides and under on the horizontal ones." Identifies the model with South-Indian **sikku kolam mirror curves**. Rendering: one SVG; each strand drawn as dark edge + band, then the over-band redrawn at each crossing.
- **Features:** Grid **2–16 columns × 2–12 rows** (resizing keeps fitting breaks); click a point to cycle crossing → horizontal break → vertical break; drag to draw a wall; erase; **mirror modes** four-way / left-right / top-bottom / none; templates (plain plait, frame, cross, window, nested rings, random knot, optionally single-strand); **"Join the strands"** (make any design one strand – "a break where two different strands cross always makes them one"); five colour schemes; band styles ribbon / double / outline; band width; **colour per strand**; swap over/under; **PNG (2000 px) and SVG download**; URL state for sharing.
- **Evidence:** README (raw), npm registry search JSON, API JSON.

### celtic-knots (colerehbein) – TypeScript generator/editor

- **URL(s):** <https://github.com/colerehbein/celtic-knots>; live <https://celtic-knots.cole.press>.
- **Platform / language / license:** TypeScript, zero runtime deps, Vitest tests; **MIT**; 0 stars; last push 2026-10-14. "Inspired by Janis Elsts' original Celtic Knot Generator (w-shadow.com/celtic-knots). Independently reimplemented." (w-shadow URL returned 404 on fetch.)
- **How it works:** "The pattern is a grid of cuts — breaks between strands. Each knot cell is rendered from the two nearest cuts plus the cell's row/column parity, looked up in a **36-entry tile matrix** (`src/knot/tiles.ts`). Tiles are built from a handful of base drawing functions combined with rotation and mirroring." Editing by clicking control nodes on a staggered lattice; Randomize mirrors cuts L-R or four-way.
- **Features:** Adjustable grid size, cell size, string size, stroke width; string/stroke/background colours; hover preview; symmetric randomize; reset; open/close border; show/hide grid & overlay; PNG export via `canvas.toBlob`. Self-contained single HTML build.
- **Evidence:** README (raw), API JSON.

### celtic (rspencer01) – Python CLI renderer with braid generator

- **URL(s):** <https://github.com/rspencer01/celtic>. Python; **MIT**; 33 stars; last push 2021-05-17.
- **How it works:** Text spec file: first line `W H`, then an ASCII map where `x` marks grid points and `-`/`|` mark walls, e.g.
  ```
  2 2
  xx
  xx
  x-x
  |x|
  x-x
  ```
  Renders to PNG. `generate_braid` emits long thin specs for procedural **border braids** (`./generate_braid | ./celtic`).
- **Features:** CLI with `--help`; hand-designed samples (IMO logo, Kells).
- **Evidence:** README (raw).

### celtic_knot (jamis) – Ruby library from graphs

- **URL(s):** <https://github.com/jamis/celtic_knot>. Ruby; **public domain** ("The author hereby places this library into the public domain"); 8 stars; last push 2010-11.
- **How it works:** "generating celtic knots from graphs. The technique used is the one described by Christian Mercat, in which graphs are used as a kind of scaffolding." Features: "Arbitrarily complex graphs as input; Input graphs may specify walls on edges." Depends on the author's `curves` gem. TODO list: shaped corners, flourishes, encapsulated knots.
- **Evidence:** README.rdoc via API (decoded).

### celtic-knot (bezborodow) – Ruby SVG CLI

- **URL(s):** <https://github.com/bezborodow/celtic-knot>. Ruby + nokogiri; **BSD-3-Clause**; 2 stars; last push 2024-02.
- **Features:** `./knot -V rows -H cols -G cell-size -b bg -k knot-color -K knot-width -s stroke-color -S stroke-width > out.svg`. Plain rectangular plaits (no breaklines). API docs on rubydoc.
- **Evidence:** README (raw).

### knots (tacaswell) – Python templates after Bain

- **URL(s):** <https://github.com/tacaswell/knots>. Python (pixi), **BSD-3-Clause**; 8 stars; last push 2025-02-03.
- **How it works:** Automates Bain's stages 1–3: centre-line path from a mirrored unit cell with control points → expand to ribbon → remove centre line; outputs SVG templates for **manual** over/under interleaving ("ready to be printed and traced").
- **Evidence:** README (raw).

### celtic_knots (codeplea) – OpenGL screensaver

- **URL(s):** <https://github.com/codeplea/celtic_knots>. C++/OpenGL Windows screensaver; **GPL-3.0**; 11 stars; last push 2017-04.
- **How it works:** "random Celtic knots… each ribbon alternates between passing over and under… enforced using a novel grid-based knot generating algorithm. The curves are calculated using Cubic Hermite splines" (self-contained `spline.hpp`). Animated.
- **Evidence:** README (raw).

### Knotter-adjacent / graph editors on the web

- **ensconced/icovellavna-logic** (<https://knots.joebarnett.co.uk>) – JS web app "for drawing celtic-style knots" from user-defined graphs; ISC; to-do: triangular/circular grids, freeform dragging. Last push 2022-03.
- **dsschwarz/weave** – JS, 2014; "Generate celtic knots algorithmically from graphs"; edit/create node modes, merging nodes; cites entrelacs.net.
- **Christian Mercat's own web editor** – see Part 5.

### Other verified GitHub repos (brief)

| Repo | Lang / licence / stars / last push | Approach & notes |
|---|---|---|
| `oscherler/celtic` | TS, none, 0, 2024-05 | "Draw Celtic knots by placing walls on a grid"; demo at ithink.ch; inspired by WelshPixie's Mastodon guide. |
| `roberthansen/knot-doodler` | JS, MIT, 0, 2018-11 | SVG grid of clickable walls and boxes → SVG knot; live at semisymmetry.com. |
| `BenLiuMath/Celtic-explorer` | HTML5 canvas, none, 0, 2021-04 | GUI for knots on a rectangular grid; author developed his own formal representation (benliu.info/celtic). |
| `Zhiyao-Yan/hanzi-knot` | TS, MIT, 0, 2026-07 | Chinese-character → bitmap → mirror-curve wall map → **automatic single-loop repair** (union-find, "±1 law": any wall toggle changes loop count by exactly ±1) → woven SVG/PNG; N×N grid, N odd 15–31; six render styles; per-loop colouring; asserts alternation. Very thorough README on the lattice model. |
| `levilindsey/knotmaze` | TS (PixiJS, WebGL2), custom licence, 0, 2026-10-24 | Procedural knot *mazes*: planar tangle graph on a lattice → centripetal Catmull-Rom → position-based Verlet relaxation; quasi-3D depth for over/under; seeds in URL; audio. |
| `FractionalRadix/CelticKnotwork1/2/3` | C#/JS, none, 0, 2021 | Three iterations: desktop app, web knot drawer, web **border** generator. |
| `BramvdKroef/Celtic-Knots` | Java (ant), none, 3, 2011 | Click dots to add breaks; line style, grid toggle, colours; grid size via args. |
| `twentylemon/celtic-knots` | C++, none, 0, 2021 | "implementation of cromwell's celtic knots" (Peter Cromwell's combinatorial description). No README. |
| `leobel2004/Celtic_design` | Python, none, 0, 2024 | Visualises Gross & Tucker "Celtic Framework for Knots and Links". |
| `azer89/Celtic_Knots` | C++, none, 3, 2015 | "Celtic knotwork: Mathematical art" (Springer article reimplementation); vector output tags. |
| `przemko/prolog-sicstus-celtic` | Prolog + Tcl/Tk, LGPL-2.1, 0, 2024 | Didactic constraint-programming generator. |
| `CharlesNaylor/reversible_ca`, `conbhuide` | Py/Rust, GPL-3 | Cellular automata (1-D reversible; Game of Life) rendered as knotwork; `conbhuide` is Rust+WASM. |
| `Eslsamu/FreeformCelticKnotwork` | Python, none, 2020 | Image objects → knotwork (generative). |
| `pfh/ghostsurn` | JS, GPL-2, 30, 2022 | General **tile-layout sampler** (WFC-like, uniform random sampling) tagged "knotwork"; Truchet-style knot tiles are one tileset. |
| `loopspace/Processing-knotwork`, `Processing-Celtic` | Processing(.pyde), none, 2018 | Andrew Stacey's Processing sketches (rotating knotwork). Minimal READMEs. |
| `fergousA/nibart` | Typst (Rust/WASM), MIT, 1, 2026-10 | MetaPost-style path/pen package; `knot(...)` with automatic crossings (incl. self-crossings), alternating over/under, "gap" or Celtic "weave" style, links, braids. Companion `nibframe` does Celtic-knotwork page frames. |
| `megacoder/ckt`, `jjk/*`, `mitchmyburgh/*`, `MrBenGriffin/Knot`, `Tinka8ell/*`, `k3DW/bask3twork` | — | See Part 1. |

Repos that exist but are **not** knotwork generators despite the name: `alexeyw/knotwork` (Android AI agent), `JFrusher/Knotwork` (wedding planner), `zawster/knotwork`, `crea8r/knotwork`, several `ncreighton/premium-*` Notion templates, `SuyamaCorporation/*` auto-generated apps.

---

## Part 4: Vector editors and typesetting ecosystems

### Inkscape – "Knot" Live Path Effect (built-in)

- **URL(s):** Source <https://gitlab.com/inkscape/inkscape/-/raw/master/src/live_effects/lpe-knot.cpp>; manual <https://inkscape-manuals.readthedocs.io/en/latest/live-path-effects.html>.
- **Author / maintainer:** Jean-François Barraud, Abhishek Sharma, Johan Engelen (file header, 2007–2012); Inkscape project. GPL-2.0-or-later.
- **Status:** Shipped in Inkscape 0.47+ and current 1.x; maintained with Inkscape.
- **How it works:** Operates on an existing path (or a **group** of paths). Computes all self- and pairwise intersections with 2Geom (`find_self_intersections`, `find_intersections`) into `CrossingPoint{pt, i, j, ni, nj, ti, tj, sign}`. For each crossing with a non-zero sign, the "under" component is **cut**: `findShadowedTime` finds the parameter interval of the lower path within a box of half-width `gap/2` around the crossing, and `complementOf` removes it from the path domain; closed paths are re-stitched across the seam. Crossing signs are stored in the SVG as the `crossing_points_vector` parameter and **inherited when the geometry changes** (`inherit_signs`, falling back to nearest-point matching if topology changed). Does **not** auto-alternate: default sign is uniform; the user flips crossings.
- **Features (parameters from source):** `Gap length` (default 3), `In units of stroke width`, `Gaps in both` (both strands gapped), `Groups: Inverse` (use other stroke width), `Stroke width` / `Crossing path stroke width` (add widths to gap), `Switcher size`. On-canvas "crossing switcher" knot: "Drag to select a crossing, click to flip it, Shift + click to change all crossings, Ctrl + click to reset and change all crossings." Sign is tri-state (+1 / −1 / 0 = no gap). Undoable.
- **Related Inkscape tricks:** *Interpolate Sub-Paths* LPE (blend between two sub-paths) and *Pattern Along Path* LPE (deform a pattern along a path; "can be used like a brush") are commonly stacked under Knot to turn a hand-drawn centre line into a ribbon with gaps; *Mirror Symmetry* and *Rotate Copies* LPEs supply symmetry. These are generic LPEs, not knot-specific.
- **Inputs / outputs:** Any path/group → SVG (non-destructive; path effect stored in the document).
- **Limitations / notes:** Purely geometric – no grid, no breaklines, no strand enumeration; `findShadowedTime` is commented "Warning: not accurate!". Crossing order must be set manually (tedious for large knots). No Inkscape **extension** for *generating* Celtic knots was found: GitHub search `inkscape celtic knot` → 0 repos; inkscape.org gallery search returned HTTP 403 (could not verify).
- **Evidence:** Full `lpe-knot.cpp`, Inkscape Beginners' Guide LPE page, GitHub search API.

### `celtic` – TikZ library (CTAN) by Andrew Stacey

- **URL(s):** <https://ctan.org/pkg/celtic>; README <https://mirrors.ctan.org/graphics/pgf/contrib/celtic/README>; repo <https://github.com/loopspace/celtic> (5 stars, TeX, last push 2016-02-19).
- **Author / maintainer:** Andrew Stacey (loopspace). **LPPL 1.3**. Version **1.1, 2016-02-19**; in TeX Live and MiKTeX (also packaged as `texlive-celtic` by OpenMandriva).
- **How it works:** Grid + walls. README: "generation of Celtic knots starting from a grid of walls"; the package documentation (`celtic_doc.tex`) explains that the paths travel diagonally bouncing off the walls and the edges of the rectangle, and that over/under is forced once one crossing is fixed ("once one crossing is determined, all the others follow" — hence the single `flip` key). Tracer: "picks a starting point and direction, and then proceeds to trace out the path. If it comes back to its starting point, it stops and looks for another starting point." Over/under rendering follows the author's `knots` library: full paths are drawn, then **redrawn clipped to a diamond neighbourhood of each over-crossing** (`inner clip`/`outer clip` sizes added to line width; two clips because paths are expected to use TikZ `double`).
- **Features (`\CelticDrawPath{...}` keys):** `size={W,H}` / `width` / `height` (in crossings; **must be even**); `crossings={x,y,type; …}` with type `|` or `-`, `x`/`y` may be ranges `n:m` (step 2 since `x+y` must be odd); `symmetric crossings` (**four-fold reflection**); `ignore crossings` / `ignore symmetric crossings` (exclude start points → carve regions, e.g. a border frame); `flip` (swap all over/under); `max steps` (recursion bail-out, default 20); `style`, `at=<coord>`. Styles: `celtic surround`, `celtic bar` (walls), `celtic path`, `celtic path N` (**per-component colouring**).
- **Inputs / outputs:** LaTeX source → PDF/SVG via TeX toolchain.
- **Limitations / notes:** Rectangular only; TeX-speed tracing (`max steps` warnings); documentation dated 2016.
- **Evidence:** CTAN page, README, `celtic_doc.tex`, `celtic_knots.tex` examples, GitHub contents.

### `knots` TikZ library (in `spath3`) – over/under for arbitrary paths

- **URL(s):** <https://ctan.org/pkg/spath3>; repo <https://github.com/loopspace/spath3>. Andrew Stacey; LPPL 1.3c; **v2.9, 2026-05-31** (actively maintained; CTAN updates 2022, 2024, 2026).
- **How it works:** "libraries for drawing calligraphic paths and for drawing knot diagrams" – `knot` environment redraws strands near crossings with clipping, with `clip width`, `flip crossing=n`, `ignore endpoint intersections` etc. (details from the `knots.pdf` documentation; keys (unverified) here). Not grid-based; complementary to `celtic`.
- **Evidence:** CTAN spath3 page and README.txt.

### Typst – `nibart` (see Part 3 table)

- Typst package with `knot(...)` producing alternating over/under crossings and a Celtic "weave" style; MIT; 2026.

### METAFONT / MetaPost, Asymptote, POV-Ray, Mathematica, FreeCAD

- **MetaPost / Asymptote / POV-Ray:** I found no dedicated, verifiable Celtic-knot package for these on CTAN or GitHub during this survey (unverified – not exhaustively searched; Asymptote and POV-Ray ship generic tube/knot examples but not interlace generators).
- **Mathematica `KnotTheory\`` (Knot Atlas):** knot-theory package (PD codes, invariants, `DrawPD`) – not a Celtic-design tool; classify as knot-theory. Wolfram Demonstrations search requires JavaScript; existence of a "Celtic Knot" demonstration **unverified**.
- **FreeCAD macros:** none found (unverified).
- **OpenSCAD:** `beanz/celtic-knot-scad` (Part 2) is the only verified library; Thingiverse search requires JavaScript, so Customizer models are **unverified**.

---

## Part 5: Research-origin systems

### Christian Mercat – entrelacs.net ("Celtic Knotwork: the Ultimate Tutorial") and web editor

- **URL(s):** <http://www.entrelacs.net/> ; tutorial index <http://www.entrelacs.net/-Celtic-Knotwork-The-ultimate-.html>; **planar-graph editor** <http://www.entrelacs.net/entrelacs-edit.html>; Walls chapter <http://www.entrelacs.net/Walls.html>; Contributions (software list) <http://www.entrelacs.net/-Contributions-.html>.
- **Author / maintainer:** Christian Mercat (Univ. Lyon 1). Tutorial site (SPIP) in 7 languages; PDF poster; whole site tarball offered.
- **Platform / language / license:** The editor is a browser page (JavaScript; no licence stated; (unverified) whether source is published separately). Historic Java applets mentioned in older literature were not found on the current site.
- **How it works (editor, from its UI text, French):** Tools: Selection / + Vertex / + Edge / Delete. Vertices created by clicking; edges by clicking two vertices (same vertex twice = loop); edge midpoints can be dragged to **curve the edge arc**. **Relaxation** (force-directed): global stiffness, vertex repulsion, minimum angle, arc repulsion, straightening, anti-crossing. Interlace view: "Each edge encodes a crossing at its midpoint, and carries the two control points (one per end) that define each strand — a simple Bézier curve, initial tangent at 30°–60° from the edge. Right-click a crossing in the Interlace view to invert which strand passes over." Tangent editing with handles; strand width slider.
- **Features:** Vertex anchoring/friction, edge stiffness/rest length; **invariant computation** and **export for SageMath**; save/restore `.json` (vertices, edges, rotation order, priority, tangent settings); **export SVG**; clear all.
- **Theory pages:** "Walls" page defines the four edge types (crossing, slashed = transverse wall, thickened = longitudinal wall, dotted = inverted crossing) – the vocabulary adopted by Knotter, KnotsBag, jamis/celtic_knot and the Blender add-ons. Contributions page lists **K3D** (Steven Abbott, Visual Basic, Windows; exports "VRML, POV, OBJ, DXF, STL, EMF, WMF, CAD/CAM" — Abbott's own page adds VRML2, DXF-2D, height map and XYZ for CarveWright, <https://www.stevenabbott.co.uk/Knots/knots.html>) and **KnotsBag**, and links Matthew Kaplan's paper.
- **Evidence:** Fetched index, tutorial index, Walls, Contributions, and the editor page.

### Matthew Kaplan & Elaine Cohen – "Computer Generated Celtic Design" (EGSR 2003)

- The task listed `cs.uwaterloo.ca/~csk/other/celtic/`; that URL (and `/projects/celtic/`) returns **404**, and Craig S. Kaplan's current homepage lists no Celtic project. The implementation of Mercat's method described in the literature is by **Matthew Kaplan (University of Utah) and Elaine Cohen** – Mercat's site: "An article in English describing a computer system that implements my method, by Matthew Kaplan and Elaine Cohen." Their Utah page (`cs.utah.edu/~kaplan/`) is also 404 and the EG DigLib handle I tried did not resolve. **No released code or applet found** (unverified). Classified as paper-only.

### Andrew Glassner – IEEE CG&A "Celtic Knots" columns (1999–2000)

- **URL(s):** <https://glassner.com/homepage/research/ieee-cga-columns/> (PDFs: "Celtic Knots, Part 1" Sept 1999 – basic techniques; "Part 2" Nov 1999 – "Snakes, tiles and knotwork on non-square grids"; "Part 3" Jan 2000 – "Ways to take Celtic knotwork into 3D, including knotwork polyhedra"). Gallery: <https://glassner.com/homepage/creative/art/celtic-knotwork/>.
- **Status / code:** Glassner's gallery captions say pieces were "produced by custom software in C#, then decorated in Photoshop" / "3D geometry produced by custom software in C#, then rendered in 3ds max". **No downloadable program or Processing sketch is offered**; code not released (verified by reading both pages). Columns are freely downloadable PDFs.

### KnotPlot (Rob Scharein) – classification

- **URL(s):** <https://www.knotplot.com/>, download <https://www.knotplot.com/download/>, Celtic gallery <https://www.knotplot.com/celtic/>.
- **Platform / license:** Proprietary (US$27.18 key; free evaluation build), Windows/macOS (arm64 & x86_64)/Linux; OpenGL; embedded **Lua** scripting; version **1.022**, Windows/macOS builds dated 2026-10-20/21 (Linux build 2025-03-23) – actively maintained.
- **Relevance:** Knot-*theory* visualisation (3,000+ knot/link database, Conway notation, tangle calculator, relaxation, 4D). It has a "Celtic knotting feature" but the author writes: "KnotPlot wasn't really designed to do Celtic knots… the knots and links pictured on this page violate some of the construction principles of Celtic knotwork." Exports OBJ, DXF, POV-Ray, EPS, images. **Classify as adjacent/not a knotwork designer.**

---

## Part 6: Game/dev tooling (Houdini, Grasshopper, Unity, Substance)

- **food4rhino** search for "celtic" returned the search page with **no results** (verified fetch). No Grasshopper definition found.
- **Houdini / Unity Asset Store / Substance Designer:** no verifiable artefacts were found with the fetch tool (these stores require JavaScript or logins) – **unverified / none reported**.
- **Shadertoy / OpenProcessing / Observable:** search pages blocked (403) or JS-only; a GitHub search for `celtic knot shader OR glsl OR p5js OR processing` returned only the repos already listed. **Unverified.**

---

## Summary table

| Tool | Type | Approach | Platform | Licence | Status (last activity) | Export |
|---|---|---|---|---|---|---|
| Knotter | Desktop editor | Planar graph; 4 edge types; 4 cusp styles | C++/Qt, Win/Linux/OS2 | GPLv3+ | 0.9.6 (2013); commits to 2023-02; dormant | SVG, PNG/BMP/JPG/TIFF, .knot |
| KnotsBag | Desktop editor (commercial) | Planar graph (Mercat) | Mac/Win/Linux | Proprietary €22 | 2.1.0, ~2016; stale | SVG, AI |
| Celtic Knot Thingy (ckt) | Desktop editor | Break grid; 26 knoxel tiles; union-find strands | Tcl/Tk | none | 1990s; mirrored 2017 | EPS, .kn |
| Beltane / XamhainII | Editor / screensaver | Stroke-set tiles | ObjC++ / C++ macOS | none / GPL-3 | 2010 / 2009 | — |
| celtic-knotwork (Kivy) | Desktop editor | Break grid; corner styles | Python/Kivy | none | 2015 | JSON, **STL** |
| Knot + KNOTS Zoo font | CLI generator + font | Font-tile ligatures; symmetry; tiling; seeds | Python 3 | GPL-3 / OFL | 2023-02 | Text (render via font) |
| Celtic-Knot-Editor | Desktop editor | Font tiles | Python/tk | GPL-3 | 2021 | — |
| Knotwork (tikitu) | iOS app | Image tiles + break cycling | Swift | MIT | 2026-10 (active) | — |
| Blender Celtic Knot (Newgas) | DCC add-on | Mesh edges = crossings; twist per edge; twill | Blender 4.x Python | MIT | 2024-03 | Blender curve/pipe/ribbon |
| celtic-knottery / CelticKnotAddon | DCC add-ons | Mesh edges = crossings | Blender Python | GPL-3 / none | 2022 / 2023 | Blender curve |
| celtic-knot-scad | CAD library | ASCII tile alphabet | OpenSCAD | CC BY-SA 4.0 | 2020-08 | STL via OpenSCAD |
| knotwork-soundholes | CLI generator | Annular plait / torus knot | Node.js | CC0 | 2026-10 | mm-true SVG (cut/engrave) |
| dmackinnon1/celtic | JS library + editor | Break grid; crossing/region counts | Browser JS | none | 2022-09 | SVG |
| celtic-knot-maker | Web app / npm | Bain break grid; mirror; join strands | HTML/JS PWA | MIT | 2026-10 | SVG, PNG |
| colerehbein/celtic-knots | Web app | Cut grid; 36-tile matrix | TypeScript | MIT | 2026-10 | PNG |
| rspencer01/celtic | CLI renderer | ASCII wall spec; braid generator | Python | MIT | 2021-05 | PNG |
| jamis/celtic_knot | Library | Mercat graphs with walls | Ruby | Public domain | 2010 | (curves) |
| bezborodow/celtic-knot | CLI | Plain plait | Ruby | BSD-3 | 2024-02 | SVG |
| tacaswell/knots | Library | Bain stages 1–3 templates | Python | BSD-3 | 2025-02 | SVG |
| codeplea/celtic_knots | Screensaver | Grid; Hermite splines | C++/OpenGL | GPL-3 | 2017 | — |
| hanzi-knot | Web app | Mirror-curve walls; single-loop repair | TypeScript | MIT | 2026-07 | SVG, PNG |
| knotmaze | Web app/game | Tangle graph + Catmull-Rom + physics | TS/PixiJS | custom | 2026-10 | — |
| Inkscape Knot LPE | Vector editor effect | Path intersections; gap cutting; crossing signs | Inkscape (C++) | GPL-2+ | maintained | SVG |
| TikZ `celtic` | Typesetting library | Wall grid; tracer; clip-redraw | LaTeX/TikZ | LPPL 1.3 | 1.1 (2016) | PDF |
| TikZ `knots` (spath3) | Typesetting library | Redraw near crossings | LaTeX/TikZ | LPPL 1.3c | 2.9 (2026-05) | PDF |
| nibart | Typesetting package | Hobby paths; `knot()` weave | Typst (Rust/WASM) | MIT | 2026-10 | PDF/SVG via Typst |
| entrelacs.net editor | Web editor | Planar graph + relaxation + Bézier tangents | Browser JS | n/a | live 2026 | SVG, JSON, SageMath |
| KnotPlot | Knot-theory viewer | 3D knots; "Celtic knotting feature" | Win/mac/Linux | Proprietary | 1.022 (2026-10) | OBJ, DXF, POV, EPS |
| K3D (Abbott) | Desktop (historic) | Mercat method | Visual Basic / Windows | (unverified) | (unverified) | VRML, POV, OBJ, DXF, STL, EMF, WMF |

---

## Feature catalogue (union across tools)

**Modeling**
- Rectangular break/wall grid with parity-based over/under: ckt, dmackinnon1, celtic-knot-maker, colerehbein, rspencer01, TikZ `celtic`, mitchmyburgh, hanzi-knot, tikitu, BramvdKroef, oscherler, knot-doodler, Celtic-explorer.
- Planar graph with per-edge crossing type (regular / inverted / wall / hole): Knotter, KnotsBag, jamis, entrelacs editor, icovellavna-logic, dsschwarz/weave.
- Mesh edges as crossings (3D surfaces): Blender add-ons (Newgas, celtic-knottery, CelticKnotAddon).
- Tile alphabets (ASCII, font ligatures, image tiles): celtic-knot-scad, KNOTS Zoo/Knot, bask3twork, tikitu, Beltane, ghostsurn, ckt (knoxels), colerehbein (36-tile matrix).
- Path-intersection post-processing (no model, works on any curves): Inkscape Knot LPE, TikZ `knots`, nibart.
- Twill (over-2/under-2) weaves: Blender add-on (Newgas) only.
- Explicit crossing flip per crossing: Knotter (Inverted edge), entrelacs editor (right-click), Inkscape LPE (switcher), TikZ `celtic`/`knots` (`flip`), celtic-knot-maker (global swap), ckt (global reverse).
- Cell masking / region carve-out: ckt (toggle/flood), tikitu (cell empty/fill), TikZ `celtic` (`ignore crossings`), Knot (`--border`).
- Automatic single-strand repair / strand joining: hanzi-knot (algorithmic), celtic-knot-maker ("Join the strands").
- Physics relaxation of the scaffold: entrelacs editor (force-directed), knotmaze (Verlet).

**Editing**
- Click/drag walls; cycle crossing→H→V: celtic-knot-maker, tikitu, ckt (rubber-band), mitchmyburgh, colerehbein, BramvdKroef.
- Node/edge graph tools (select, chain, toggle edge, snap-to-grid, double-click create): Knotter, entrelacs editor, dsschwarz/weave.
- Trace over background image: Knotter.
- Undo: Knotter (Qt), Blender add-on (operator UNDO), Inkscape; explicitly absent in tikitu.
- Per-selection style overrides: Knotter (Selected Nodes/Edges dialogs).

**Symmetry / layout**
- Mirror / rotational symmetry generation: Knot (`N/H/V/F/R`), celtic-knot-maker (4-way, L-R, T-B), colerehbein (symmetric randomize), TikZ `celtic` (`symmetric crossings`), tacaswell (mirrored unit cell), Inkscape Mirror Symmetry / Rotate Copies LPEs (generic).
- Seamless tiling: Knot (`--htile/--vtile`).
- Borders/frames: Knot (`--border`), celtic-knot-maker (frame template), FractionalRadix/CelticKnotwork3, rspencer01 `generate_braid`, TikZ `celtic` (ignore region), dmackinnon1 (`grid.borders()`).
- Circular / annular: knotwork-soundholes (plait & torus knots); planned in icovellavna-logic; nibart (rings, Borromean).
- Non-square / arbitrary grids and surfaces: Blender add-ons (any mesh), Knotter/entrelacs (any planar graph), Glassner columns (non-square grids, theory only).
- Randomisation with seeds: Knot (`--random`), knotmaze (URL seed), Blender (fixed `seed(0)` + Twist Proportion), dmackinnon1 (`randomLines`), celtic-knot-maker (random single-strand), colerehbein, codeplea (screensaver).
- Templates/presets: celtic-knot-maker (plait, frame, cross, window, rings), Blender (operator presets), hanzi-knot (golden wall map).

**Styling / rendering**
- Ribbon width, gap size, crossing slide: Knotter (Width, Gap, Slide, Curve), Inkscape LPE (Gap length, units), celtic-knot-maker (band width), colerehbein (string size/stroke), TikZ (`double distance`, clips), Blender (Weave Up/Down, Thickness, Breadth).
- Cusp / corner styles: Knotter (Pointed, Round, Polygonal, Ogee + plugins), mitchmyburgh (Right Angle, Curve, Straight), ckt (round/square knoxels), tikitu (pointed corners), hanzi-knot (rounded corners).
- Multiple outlines / borders around ribbon: Knotter (stackable Borders), celtic-knot-maker (ribbon/double/outline), ckt (ribbon/simple/dual/abut).
- Per-strand colouring and strand count display: Knotter (auto colouring), ckt (union-find colours), Blender (Per-strand / Per-braid materials), celtic-knot-maker, hanzi-knot (per-loop colours + loop counter), TikZ `celtic` (`celtic path N`), dmackinnon1 (crossing/region counts), mitchmyburgh (random band colours), knotmaze (colour schemes).
- Fill patterns / transparency / joint styles: Knotter.
- Colour schemes/themes: celtic-knot-maker (Kells, stone, ink, night, emerald), hanzi-knot (six styles).
- Curve type: Bézier (Knotter, Blender, entrelacs, celtic-knot-maker), cubic Hermite (codeplea), Catmull-Rom (knotmaze), Hobby splines (nibart), TikZ paths.
- Animation: codeplea & XamhainII screensavers, knotmaze intros, Processing-knotwork (rotating).

**Output / export**
- SVG: Knotter, KnotsBag, dmackinnon1, celtic-knot-maker, bezborodow, tacaswell, hanzi-knot, knotwork-soundholes, knot-doodler, entrelacs editor, Inkscape (native).
- PNG/raster: Knotter (many), celtic-knot-maker (2000 px), colerehbein, rspencer01, hanzi-knot.
- PDF/EPS: TikZ libraries, nibart (via Typst), ckt (EPS), KnotPlot (EPS).
- AI: KnotsBag. DXF/OBJ/POV: KnotPlot, K3D. STL/3D: mitchmyburgh (STL), celtic-knot-scad (via OpenSCAD), Blender add-ons (any Blender export), K3D.
- Fabrication-aware (mm-true, cut/engrave layers): knotwork-soundholes.
- Native/project formats: Knotter `.knot`, ckt `.kn`, mitchmyburgh JSON, entrelacs `.json`, URL-state (celtic-knot-maker, hanzi-knot, knotmaze), SageMath export (entrelacs).

**Integration**
- Blender: Newgas add-on (+2 independent add-ons). Inkscape: built-in LPE (no generator extension found). OpenSCAD library. LaTeX/TikZ and Typst packages. Fonts (KNOTS Zoo, Clanbadge) usable in any text/vector app. npm package (celtic-knot-maker). Lua scripting (KnotPlot). Public APIs: dmackinnon1 (JS classes), jamis (Ruby), colerehbein (TS modules), hanzi-knot (DOM-free core modules).
- CLI: Knot, rspencer01, bezborodow, knotwork-soundholes, tacaswell (pixi scripts). GUI: Knotter, KnotsBag, ckt, Kivy app, Blender, Inkscape, web apps. Plugin system: Knotter.

**UX**
- Live preview on parameter change: Blender redo panel, web apps, Knotter.
- Shareable URLs: celtic-knot-maker, hanzi-knot, knotmaze.
- Offline/PWA single-file builds: celtic-knot-maker, colerehbein.
- Multi-document tabs: mitchmyburgh. Localisation: Knotter (4 languages), KnotsBag (~10), entrelacs (7).
- Tutorials embedded: KnotsBag (28 videos), Knotter wiki manual, Blender wiki, entrelacs tutorial.

---

## Observations

1. Only two open-source projects are full *interactive desktop editors* with rich styling: **Knotter** (planar graph, GPL, dormant since 2013/2023) and the historic **Celtic Knot Thingy** (Tcl/Tk, break grid). Everything newer is either a Blender add-on or a browser app.
2. The break-grid (Bain) model dominates lightweight generators because over/under is free; the planar-graph (Mercat) model dominates editors that want arbitrary shapes and 3D surfaces. No open tool combines both (grid editing *and* free graph editing) – KnotsBag and Knotter come closest on the graph side; celtic-knot-maker and hanzi-knot on the grid side.
3. Export beyond SVG/PNG is rare: STL only via mitchmyburgh's Kivy app, OpenSCAD, or Blender; DXF only in KnotPlot/K3D (closed/historic). Fabrication-aware SVG (mm-true, layer colours) appears only in knotwork-soundholes.
4. Features present in exactly one tool and therefore differentiators: twill weaving and per-braid colouring (Blender add-on); automatic single-strand repair with proven ±1 law (hanzi-knot); stackable outline borders, cusp styles, slide/gap per edge (Knotter); seamless tiling and seeded CLI generation with symmetry modes (Knot); `ignore`-regions and `symmetric crossings` in a declarative spec (TikZ `celtic`); physics relaxation of the scaffold (entrelacs editor, knotmaze).
5. Most repositories are unlicensed (dmackinnon1, ckt, Beltane, oscherler, Celtic-explorer, FractionalRadix, BramvdKroef, mitchmyburgh), which matters if any code is to be reused.

## Sources fetched (all read directly unless noted)

GitHub API: search (`celtic+knot` p1–2, `knotwork`, `interlace+knot`, `inkscape celtic knot`, `celtic knot openscad`, shader/p5 query); repo READMEs/contents/commits for BorisTheBrave/celtic-knot, mbasaglia/Knotter, MrBenGriffin/Knot, dmackinnon1/celtic, rspencer01/celtic, beanz/celtic-knot-scad, codeplea/celtic_knots, jamis/celtic_knot, tacaswell/knots, tikitu/knotwork, evoluteur/celtic-knot-maker, colerehbein/celtic-knots, jjk-code-otter/celtic-knottery, tbornottb/CelticKnotAddon, bezborodow/celtic-knot, Tinka8ell/Celtic-Knot-Editor, megacoder/ckt (`ckt.tcl`), jjk/Beltane, jjk/XamhainII, loopspace/celtic (README, `celtic_doc.tex`, `celtic_knots.tex`), oscherler/celtic, roberthansen/knot-doodler, BenLiuMath/Celtic-explorer, ensconced/icovellavna-logic, Gernreich/knotwork-soundholes, levilindsey/knotmaze, Zhiyao-Yan/hanzi-knot, azer89/Celtic_Knots, dsschwarz/weave, pfh/ghostsurn, fergousA/nibart, przemko/prolog-sicstus-celtic, mitchmyburgh/celtic-knotwork, loopspace/Processing-knotwork, ptrgags/celtic-knots-3d (contents), BramvdKroef/Celtic-Knots. GitLab: Knotter project page, raw README, API tags & commits. Wayback: knotter.mattbas.org `Knotter`, `Manual/Graph/Style`, `Manual/Graph/Selection_Style`, `Manual/Tools`, `Manual/Plugins/List`. Other: boristhebrave.com (search, 2014 and 2018 posts), inkscape-manuals LPE page, Inkscape `lpe-knot.cpp`, CTAN `celtic` and `spath3` pages + READMEs, entrelacs.net (index, tutorial, Walls, Contributions, entrelacs-edit), hypatiasoft.fr (index, KnotsBag), knotplot.com (index, celtic, download), glassner.com (index, Celtic Knotwork gallery, IEEE CGA columns), cs.uwaterloo.ca/~csk/ (homepage), npm search API, crates.io API, food4rhino search.

Failed / blocked: cs.uwaterloo.ca/~csk/other/celtic/ (404), cs.utah.edu/~kaplan/ (404), diglib.eg.org handle (not found), w-shadow.com/celtic-knots/ (404), inkscape.org gallery search (403), tex.stackexchange (403), shadertoy (403), openprocessing (403), Wolfram Demonstrations & Observable & Thingiverse (JavaScript-only), DuckDuckGo HTML (captcha), Bing (irrelevant results), pypi `pycelticknot` (404 – package does not exist), k3DW/bask3twork README (404), ptrgags README (none).
