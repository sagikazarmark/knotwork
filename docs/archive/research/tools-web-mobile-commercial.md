# Celtic knot / knotwork generator tools — web, mobile and commercial survey

Research date: 2026-10-24. Scope: web apps, mobile apps, desktop shareware/commercial tools, font-as-tileset products and AI image generators that are marketed as "Celtic knot generators". Open-source libraries/CLI tools are only covered where they also ship a usable end-user web/desktop UI.

Method notes:
- Every tool below was verified by fetching its page (or an Internet Archive capture, where noted). Items only seen in search snippets are labelled **(seen in search results only)**.
- General web search was partly blocked (DuckDuckGo bot-wall after ~3 queries; Bing returned localized junk/no results; Brave 429; Mojeek/Yahoo blocked). Marginalia Search (small-web index) worked and surfaced several older tools. App Store data came from the public iTunes Search API; Google Play search pages were fetched directly.
- "**Structural**" = the tool models a grid/breaklines/graph and derives real alternating over–under crossings. "**Stylistic**" = clipart, fonts of pre-drawn pieces, or AI images with no guaranteed topology.

---

## 1. Web-based tools

### b2KIT Celtic Knot Generator (bee2.io)
- **URL(s):** https://b2kit.com/tools/celtic-knot-generator/
- **Author / company:** bee2.io LLC (publisher of ~2,871 small browser tools; also sells the KnotWright knot-trainer app).
- **Platform:** Web (browser, client-side JS). **Pricing / license:** Free; "Tools run in your browser. Files never leave your device."
- **Status:** Live; guide dated "Links checked October 7, 2026" — actively maintained.
- **How it works:** Classic dot-grid / plait-with-breaks model (Gross & Tucker / Fisher & Mellor framework explicitly cited). "Take a rectangle of square cells and put a dot at the middle of every cell edge… At a dot on the outer edge there is only one diamond, so the band turns back." Breaks are short walls through a dot: "In the tool, tapping a dot steps it through crossing, horizontal break and vertical break." Over/under is computed by parity rule ("at a dot whose horizontal position is odd, the band rising from lower left to upper right goes over…") and then re-checked: "The tool still checks every crossing of every strand each time the design changes." Curves: straight diagonals through crossings, quarter-circle arcs at breaks, or a pointed/angular variant.
- **Features:**
  - Grid of p×q cells (sizes down to 2×2 shown; upper limit not stated).
  - Breakline editing by tapping dots (cycle: crossing → horizontal break → vertical break).
  - Presets: "Trefoil preset" and a default square panel with 8 breaks.
  - Live statistics: strand count, crossing count, strand length in cells ("The tool reports 2 strands… and 4 crossings… Each strand is 5.05 cells long").
  - Style toggle rounded vs "sharper" pointed turns.
  - Ribbon-width constraint noted: "Bands here can be at most 28 percent of a cell wide."
  - PDF export with a second-page construction sheet ("the dots, then the breaks, then the bands") for hand drawing.
  - Vector export ("Vector export" bullet on page).
  - Symmetry caveat documented rather than offered as a mode ("Mirror the breaks… the weave does not").
- **Inputs / outputs:** Inputs: grid size, dot-state clicks, style. Outputs: on-screen SVG, vector download, PDF construction sheet.
- **Limitations / notes:** Square grid only ("It makes alternating weaves on a square grid and nothing else" — no circular/triangular). No mention of per-strand colouring, save/share link, tiling, or 3D. Structural: **yes**.
- **Evidence:** page text quoted above; bullets "Over and under by rule / Counts the strands / Vector export".

### LaserBurn AI — Celtic Knot Generator (Ornament Studio)
- **URL(s):** https://www.laserburnai.com/tools/celtic-knot-generator (part of https://www.laserburnai.com/tools/ornament-studio)
- **Author / company:** LaserBurn AI ("Built for makers who ship").
- **Platform:** Web. **Pricing / license:** "Designing and previewing are free… A one-time $49 purchase unlocks the SVG and DXF exports. It is the same unlock as Ornament Studio."
- **Status:** Live (© 2026, changelog page present).
- **How it works:** Plait-with-breaks on a square grid ("Start from a regular diagonal plait… then add breaks: short walls… This generator draws knots exactly that way"). Over/under computed structurally ("every strand passing over and under in turn"; "weave crossings 44" counter). Renders at real-world scale in mm/inch with fabrication checks (kerf, min feature, min bridge, sheet size).
- **Features:**
  - Pattern presets rather than free breakline editing: Plait, Chain, Rings, Crosses, Carpet page, Random.
  - Random mode: "Breaks chosen by the random seed, at the density you set, repeated by mirror or rotation symmetry. Change the seed for another knot."
  - Grid: cells across / cells up / cell size (mm); "One or two rows make a border; a square of cells makes a panel."
  - Ribbon width control (strand width).
  - Strand count readout ("strands 7"; "1 means a single endless strand").
  - Output views: Score (centrelines), Faces, Cut lattice (one-piece cut-out), Interlace (both ribbon edges, broken at under-passes; weave marks on separate engrave layer).
  - Validation: "Every pattern is checked so its strands all cross one another; a loop that crossed nothing would fall out of the sheet."
  - Undo/redo (↶↷), Randomize, Calibration square, metrics (cut length, mark length).
  - Export: SVG (interlace, cut-lattice), DXF (LightBurn), **3D Print (STL)** — all behind the $49 unlock; Save/Open project also locked.
  - Layer colour conventions (Standard/Distinct/Mono), units mm/inch.
- **Inputs / outputs:** Inputs: preset, grid, cell size, ribbon width, seed, material params. Outputs: SVG/DXF/STL, project file.
- **Limitations / notes:** No manual per-dot breakline editing visible — pattern families + seeded random only. Rectangular grids only. Strong fabrication focus (laser/CNC). Structural: **yes**.
- **Evidence:** page text: "Choose a knot pattern, set how many cells across and up… every strand passing over and under in turn"; pricing FAQ quoted above.

### Celtic Knots (dmackinnon1 / mathrecreation)
- **URL(s):** https://dmackinnon1.github.io/celtic/ ; source https://github.com/dmackinnon1/celtic ; blog http://www.mathrecreation.com/2018/09/generating-celtic-knot-patterns.html
- **Author / company:** Dan MacKinnon (mathrecreation.com), 2018.
- **Platform:** Web (static JS/SVG). **Pricing / license:** Free, open source (23 stars, 54 commits).
- **Status:** Live.
- **How it works:** Two-level grid: "primary (small) and secondary (larger) grid points". Breaklines are drawn by connecting two adjacent secondary points (orthogonal); selecting two non-adjacent points draws a rectangular boundary. Click a boundary midpoint to remove it. Over/under derived from grid parity; the app also computes topology ("This pattern has 22 crossings. It divides the plane into 24 regions… There is one closed loop").
- **Features:**
  - height / width / scale inputs.
  - Edit mode (show grid points), Show mode, **Random**, Reset.
  - Rendering styles: "square", "smooth", "colored paths".
  - Palettes: blues, gryffindor, greys, pinks, slytherin, neon, seafoam, ravenclaw, metro, hufflepuff, pastel — i.e., per-strand colouring via palettes.
  - Foreground/background colour pickers (12 named colours each).
  - Crossing count, region count, loop (strand) count displayed.
  - Download (SVG).
  - JS API (`Grid`, `RibbonKnotDisplay`, `grid.from(1,3).to(3,3)`, `grid.randomLines()`).
- **Inputs / outputs:** Clicks on secondary grid; outputs SVG download.
- **Limitations / notes:** No symmetry modes, no save/share link, no tiling, rectangle-only. Structural: **yes**.
- **Evidence:** UI text "Connect two adjacent secondary points (non-diagonal) to form a knot boundary… Click on the grey midpoint of a boundary to remove it."

### Celtic Knot Generator (Janis Elsts, w-shadow.com) and SVG fork by positron96
- **URL(s):** Original https://w-shadow.com/celtic-knots/ (now **404**; archived at https://web.archive.org/web/20210120104744/https://w-shadow.com/celtic-knots/). Fork live at https://positron96.github.io/celtic-knot-generator/ (repo https://github.com/positron96/celtic-knot-generator).
- **Author / company:** Janis Elsts (2012–2018); fork by "Positron96" (2021).
- **Platform:** Web. **Pricing / license:** Free.
- **Status:** Original dead (404 as of 2026-10-24); fork live. Blog post about it (2012) also 404 on w-shadow.com but indexed by Marginalia as "Celtic Knot Generator – A HTML5 Canvas Experiment".
- **How it works:** Grid-based interactive editor ("I used it to build an interactive celtic knot generator/editor"). Original rendered on HTML5 canvas → PNG; the fork "replaces PNG output with SVG output (and HTML5 canvas with SVG element) so that it can be used for CNC machining."
- **Features:**
  - Tools palette; Grid size Width/Height.
  - Settings: Show grid, Cell size (px), String size (px), Stroke width (px).
  - Colors: String color, Stroke color, Background; fork adds Shadow strength.
  - Download image (PNG original / SVG fork).
  - Planned (fork README): "gradients, area restrictions".
- **Inputs / outputs:** Grid edits; PNG (orig) / SVG (fork).
- **Limitations / notes:** No symmetry, save, tiling; single string colour. Structural: **yes**.
- **Evidence:** fork page footer "© 2012-2018 Janis Elsts | © 2021 Positron96"; README quoted.

### Celtic knot generator (Rosie Leaman)
- **URL(s):** https://rosieleaman.github.io/celtic-knots/page.html
- **Author / company:** Rosie Leaman (GitHub Pages).
- **Platform:** Web. **Pricing / license:** Free.
- **Status:** Live (minimal page).
- **How it works:** Parameterised grid generator; UI exposes only "Horizontal size / Vertical size / Horizontal box width / Vertical box width / Make knot! / Show underlying grid". Appears to generate a plait/knot from grid parameters (no visible breakline editor).
- **Features:** grid size, box (cell) width, grid overlay toggle.
- **Inputs / outputs:** numeric inputs; on-screen render.
- **Limitations / notes:** No export, colour, symmetry or editing exposed. Structural: likely yes (grid-based) but minimal.
- **Evidence:** full page text as above.

### Jo Edkins — Interactive Celtic knot designers
- **URL(s):** index https://www.theedkins.co.uk/jo/knots/makeknot.htm ; Automatic https://www.theedkins.co.uk/jo/knots/mkknot.htm ; Manual https://www.theedkins.co.uk/jo/knots/mkknot2.htm ; tablet/phone version https://www.theedkins.co.uk/jo/knots/tabknot.htm ; rotating-elements version mkknot4.htm ; tilted knots mkknot3.htm
- **Author / company:** Jo Edkins (© 2008/2015), Cambridge UK; also author of Kindle book "How to design Celtic Knots".
- **Platform:** Web (plain JS + GIF tiles). **Pricing / license:** Free.
- **Status:** Live (static, unchanged since ~2015).
- **How it works:** **Tile-based**. "Automatic" mode: click squares to add/remove cells; the page picks correct edge/corner tiles automatically ("Click on the foreground to make the knot… If knots share an edge, they will join up"). "Manual" mode exposes the tile set: Standard, Single, Ends, Middles, Edges, Corners, Internal corners, Internal edges — user selects components (so "it will allow you to make mistakes"). Over/under is baked into the pre-drawn GIF tiles. mkknot4 adds rotation of individual elements; mkknot3 produces tilted (diagonal) knots.
- **Features:**
  - Six strand types/colour styles (col1–col6) — switching restyles the whole pattern.
  - Non-rectangular shapes (any set of squares).
  - Save/load via copy-paste of a text encoding on the Automatic and Manual designers ("copy the contents of the white box… paste it back… click Regenerate knot"); the tablet version (tabknot.htm) has no such text box.
  - Examples galleries (exknot.htm, exknot2.htm, exknot3.htm).
  - Printing/saving instructions page.
  - Separate touch-friendly version for tablets/phones.
- **Inputs / outputs:** clicks; raster screen composite (save via screenshot/print); text state string.
- **Limitations / notes:** Raster tiles → no vector export; no breaklines in the plait sense (cell add/remove instead); no symmetry tools. Structural: **partially** (tile set guarantees correct over/under in automatic mode).
- **Evidence:** page texts quoted; index lists "Simple designer… A version of this for tablets and phones… Complex knots designer… Another version… rotate the individual elements… Tilted knots designer".

### Celtic Knot Generator — OBYX / Knots font (Ben Griffin)
- **URL(s):** http://obyx.org/knots.obyx ; newer project https://github.com/MrBenGriffin/Knot ; font https://fontlibrary.org/en/font/knots (page fetched but rendered empty)
- **Author / company:** Ben Griffin (MrBenGriffin). Linked from Wikipedia "Celtic knot" external links.
- **Platform:** Web (server-side Obyx generator) + Python CLI + fonts (TTF/OTF, GPL/OFL; iOS .mobileconfig provided). **Pricing / license:** Free, GPL-3.0.
- **Status:** Web page live; page says "This generator still works, but there is a much more powerful update at The Github Project Page". GitHub: 26 stars, 92 commits; "The GUI is not yet available!"
- **How it works:** **Font-as-tileset** driven by a generator. Each glyph is a knot cell; glyphs are addressed via Unicode Box Drawing characters (U+2500–257F) or ligatures of 4-letter codes describing the four edges clockwise: O (open), I (straight), X (twisted/crossing), plus H (head) and B (beak) for zoomorphic variants ("the original character XXXX now has 80 variations"). The generator is a maze-miner algorithm (forked from "Amaze") that lays out connected cells.
- **Features (web form):** Width/Height in characters (min 3×2), Border width ("0 means solid"), Style Mix 0–100 (crosses↔straights), Mirror (none / L-R / T-B / both / 180° rotation), Tiling (none / horizontal / vertical / both), Regenerate.
- **Features (CLI):** width/height, straights balance, **zoomorph balance**, symmetry N/H/V/F(180°)/R(90°), border thickness, h/v tiling, connectivity ("larger numbers make longer threads"), worker type (Miner/Spiral/Filler), random seed, output encoding (HIBOX ligatures or PUA U+E000).
- **Inputs / outputs:** parameters → text string rendered by the KNOTS font (any ligature-aware editor/Adobe glyphs panel); vector via font outlines.
- **Limitations / notes:** No per-dot breakline editing; relies on font installation to view; no GUI. Unique in offering zoomorphic (head/beak) terminals and maze mode. Structural: **yes** (cell connectivity guarantees weave; straights vs crossings are explicit).
- **Evidence:** README quoted ("Each Celtic character has 4 edges… If the edge is not connected, then type an O…").

### Hypatia Studio — Celtic Knot Creator (3D-print)
- **URL(s):** https://hypatiastudio.com/celticknots/
- **Author / company:** Hypatia Studio LLC (Matt; "3D Printed Jewelry & Art"), © 2014–2019.
- **Platform:** Web. **Pricing / license:** Free to design and download model; monetised via printing at Shapeways/own printer.
- **Status:** Live but apparently unmaintained (copyright 2014–2019; root site shows an empty WordPress "Nothing Found").
- **How it works:** **Tile palette** on a layout grid: "Round corners / Sharp corners; Diagonal tiles; Horizontal and vertical tiles; Transition tiles; Other tiles / special functions". Knot types: Flat knot (pendants, earrings), Round knot (bangles, napkin rings), Ring (with ring sizes). Produces a 3D mesh with a real weave: weave styles "Flat weave: Strands pass straight through each other", "Weave: strands pass above and below each other but still touch", "Separate weave: … with space between them".
- **Features:**
  - Tile height / tile size (mm) / tile aspect ratio; strand size (mm), strand aspect ratio; weave height; facet count; ring size (e.g., 8.25).
  - Round vs sharp corner tiles.
  - Check-and-render preview; Download 3D model; Load/Save design; Examples gallery; Settings "Show more design options"; approximate size readout.
  - Cylindrical/ring layout (knot wrapped around a bangle/ring) — rare feature.
- **Inputs / outputs:** tile placement + dimensions → 3D model file for printing (format not stated on page; "suitable for 3D printing… e.g. Shapeways").
- **Limitations / notes:** Manual tile selection (user must choose correct transitions); no 2D vector export; no symmetry tools. Structural: **yes** (tiles encode weave; "Check design" validates).
- **Evidence:** page text quoted above.

### flypig.co.uk — Celtic Knots web app and Knot3D desktop app
- **URL(s):** web app https://www.flypig.co.uk/celtic ; desktop https://www.flypig.co.uk/knot ; SourceForge https://sourceforge.net/projects/celticknot/
- **Author / company:** David Llewellyn-Jones (flypig).
- **Platform:** Web (server-side LibGD render) + Windows/Linux desktop (GTK). **Pricing / license:** Free; Knot3D is MIT-licensed open source.
- **Status:** Web app live and updated 12 May 2024 ("Seeded Celtic Knots… you can now add a 'seed' value"); Knot3D last release 0.1.4 (July 2013), Ubuntu PPA daily builds (2015).
- **How it works:** Random tile-based generation per Andy Sloss's "How to Draw Celtic Knotwork", but "Instead of using pre-set tiles though, the knot is generated dynamically using Bézier curves." Knot3D generalises to true 3D cuboid knots.
- **Features (web):** Grid size (w×h tiles), tile size px, rope thickness & border, horizontal/vertical rope gaps, orientation (H/V), "Weirdness" 0–1 (proportion of non-crossing tiles), **Symmetrical** (180° rotational), Guides (grid + Bézier control lines), **Seed** (shareable, also usable in Knot3D).
- **Features (Knot3D):** random 2D and 3D knots rendered in 3D; dynamic thread thickness, size, weave height; "Colour the knot threads to distinguish different loops"; save/reload; export Stanford .PLY; symmetrical/non-symmetrical; link to Shapeways shop.
- **Inputs / outputs:** parameters/seed → PNG (web); .PLY mesh (desktop).
- **Limitations / notes:** Random-only (no manual breakline editing); web output is raster. Structural: **yes**.
- **Evidence:** page text quoted; news item 12 May 2024.

### KnotWize Celtic Knot Designer (Beekeeper Labs) — defunct Java applet
- **URL(s):** https://beekeeperlabs.com/knotwize.html (returns **HTTP 500** now); archive https://web.archive.org/web/20120129034412/http://beekeeperlabs.com/knotwize.html ; announcement https://beekeeperlabs.com/xwdblog/2008/04/12/shameless-plug-1-knotwize-celtic-knot-designer/
- **Author / company:** Beekeeper Labs (makers of CrossFire crossword software), 2008.
- **Platform:** Web (Java 1.5 applet). **Pricing / license:** Free; outputs fully user-owned ("we explicitly grant you full rights to the output patterns").
- **Status:** Dead (Java applets unsupported; page errors). Archived 2008–2019.
- **How it works:** Grid with drag-to-draw **walls** (breaklines): "clicking and dragging in the grid… will create 'walls' which subdivide the knotwork". SHIFT-drag erases. BLOCK tool drags out empty regions for "open frames or non-rectangular shapes".
- **Features:** CLEAR (and resize grid); COLORS — "five different ribbon patterns… near-infinite number of color variations"; PRINT; SNAPSHOT — PNG at "arbitrarily large size… with transparent backgrounds"; MAXIMIZE; **Reflect checkboxes** — by default every wall is mirrored 4-fold ("a horizontal reflection, a vertical reflection, and then a horizontal reflection of the vertical reflection"), can be disabled for partial symmetry "such as when creating celtic crosses".
- **Inputs / outputs:** drag walls → PNG/print.
- **Limitations / notes:** Historical reference for a good wall-drag + mirrored-symmetry UX; no vector export. Structural: **yes**.
- **Evidence:** archived page text quoted.

### Celtic Knot Thingy (Doug Zongker) — defunct Tcl/Tk + PostScript tool
- **URL(s):** http://isotropic.org/uw/knot/ (now **404**); archive https://web.archive.org/web/20081118135004/http://isotropic.org/uw/knot/ and howto https://web.archive.org/web/20081118133831/http://isotropic.org/uw/knot/howto
- **Author / company:** Doug Zongker (Univ. of Washington), 2000–2007.
- **Platform:** Desktop (Tcl/Tk GUI; renders via PostScript/Ghostview; Windows/Linux). **Pricing / license:** "free for noncommercial use".
- **Status:** Dead (37 captures 2004–2022). Referenced in Inkscape wiki as a resource for "getting the over/under rules correct".
- **How it works:** Based on Cromwell, "Celtic knotwork: mathematical art" (Math. Intelligencer 1993). Editor shows an array of grey squares (cells) with red/blue marker squares; **breaks are drawn by click-drag rubber-band** between pairs of same-colour markers (always horizontal or vertical); right-click deletes. "Break lines may not cross except at colored squares" — program auto-repairs. Boundary breaks are editable/deletable ("gives the impression of seeing just a piece of a larger (or infinite) pattern").
- **Features:** Four render styles — ribbon, simple (gaps for interlace), **dual** ("traditional Celtic style that looks like two parallel strands"), abut; "square corners" checkbox (angular variant); "breaks" and "markers" overlays; **monochrome off → different colour per strand**; flood-fill block toggling for non-rectangular (L-shaped) panels; save/load internal format; reset; EPS output.
- **Inputs / outputs:** drag breaks → EPS (editable PostScript colours).
- **Limitations / notes:** Width/height fixed per window; needs external Ghostview to preview (no live canvas). Structural: **yes**.
- **Evidence:** howto page quoted extensively.

### Celtic Knot Animations (Jared Sylvester) — (seen in search results + project page)
- **URL(s):** https://www.jsylvest.com/projects/index.html (section "Celtic Knot Animations"; sub-page /projects/knot/index.html not fetched)
- **Author / company:** Jared Sylvester.
- **Platform:** Processing code / videos. **Pricing / license:** n/a.
- **Status:** Page live (2019); outputs are Vimeo videos ("Knot Variation #6") and PNG mosaics.
- **How it works / features:** Generative random knot patterns and animations; not an interactive designer.
- **Limitations / notes:** Listed as the only found example of knot **animation** output. Structural: unknown.

### Celted (itch.io) — puzzle game, not a designer
- **URL(s):** https://metalmastery.itch.io/celted (seen in itch.io search; "Swap tiles to connect pieces of celtic knots together", rated 4.4/5, 5 ratings, play in browser)
- **Notes:** Tile-swap puzzle; included only to document that itch.io's "celtic knot" results contain **zero** design tools (facet "Tools: 1" = Krita brush pack "Celtic Knotwork | Krita Brush Tips" by Briar Crawford).

### Platform demos (Shadertoy, Wolfram Demonstrations, GeoGebra, Desmos, Observable, CodePen) — NOT verified
- Shadertoy search returned HTTP 403; Wolfram Demonstrations and GeoGebra search pages require JavaScript (no server-rendered results); Observable search is JS-only; CodePen global search requires an account; Desmos has no fetchable search. No individual demo could be confirmed, so **none are listed as tools**. Treat any such demos as unverified.

---

## 2. AI / stylistic "Celtic knot generators" (not structural)

These are text-to-image wrappers. They do not model a grid, breaklines or strand topology; over/under correctness is not guaranteed even where claimed.

### NightCafe — Celtic Knotwork Design Generator
- **URL(s):** https://creator.nightcafe.studio/tools/celtic-knotwork-design-generator
- **Author / company:** NightCafe Studio Pty Ltd.
- **Platform:** Web. **Pricing:** "Free daily credits included"; paid plans for more credits.
- **Status:** Live.
- **How it works:** Prompt → image via "30+ AI models" (Flux, GPT Image, Nano Banana, Seedream…). Advice: "Include explicit style instructions… 'black ink linework on a white background'".
- **Outputs:** raster images; "NightCafe transfers copyright of generated images to the creator".
- **Structural:** **no**.

### Canvus AI — Create Celtic Knotwork
- **URL(s):** https://canvus.ai/tools/celtic-knot-generator
- **Author / company:** Canvus AI.
- **Platform:** Web. **Pricing:** "Free AI tool — sign up free to try"; paid tiers.
- **Status:** Live (© 2026).
- **How it works:** Prompt + aspect ratio (1:1 … 21:9) + optional reference image. Marketing claims "Our AI computes those alternations rather than just drawing knot-shaped lines, so the result is structurally correct" — but its own instructions tell users to "check the over-under alternation… broken alternations are a tell that the AI cheated", which contradicts the claim.
- **Structural:** **no** (unverifiable, self-contradicting).

### Deep Dream Generator — (seen in search results only)
- **URL(s):** https://deepdreamgenerator.com/ddream/je5hdza8xrx ("Celtic Knot Garden", model AIVision, 1024×1024).
- **Notes:** Generic AI art site with Celtic-knot prompts; not a knot tool. Structural: **no**.

---

## 3. Mobile apps

### KnotArt (Android)
- **URL(s):** https://play.google.com/store/apps/details?id=tech.greyswans.knotart ; developer https://www.greyswans.tech
- **Author / company:** Grey Swans Technologies, LLC (Littleton, CO; Jacob Harris).
- **Platform:** Android. **Pricing / license:** **$1.99** one-time; "No data collected / No data shared".
- **Status:** Live; "Updated on Dec 15, 2025" ("Updated SDK versions"); "1+ Downloads"; no star rating shown (too few reviews). Category Art & Design, rated Everyone. Not listed on the developer's own homepage (which only lists Trezor Pass Vault and Multi Channel Sound Test).
- **How it works:** Description only: "Envy the fantastic artists who can create elaborate Celtic Knot designs? Want to create your own knot patterns and designs? This app is for you! Create and share elaborate celtic knot designs from your device." Five screenshots show grid-based knot editing (not analysed further).
- **Features:** create + share designs (per description). No feature list published.
- **Limitations / notes:** Essentially zero adoption and documentation. Structural: probably yes (grid editor) — **unconfirmed**.
- **Evidence:** Play Store page text quoted.

### iOS App Store — no Celtic knot designer found
- Queried the iTunes Search API for `celtic knot`, `knotwork`, `celtic design`, `celtic knot maker`, `celtic knot designer`, `knot designer`, `interlace`, `celtic art draw` (US store). Results were exclusively rope-tying guides (Knot Guide $2.99 ★4.61/451; Animated Knots by Grog $4.99 ★4.81/337; Knots 3D), tangle puzzle games, tie-knot apps, Celtic football/music/language apps, and two false positives:
  - **Knotwork** (OliveLabs, id6761410191) — a Korean corporate community/messaging app, not knots.
  - **Knotwork Puzzle: Loop Lines** (Emre Buyukegribey/QOVYA, id6789190248; free + $1.99 remove ads) — rotate-tiles puzzle "inspired by Anatolian and Celtic knotwork"; "Colored strands that weave over and under at higher levels". A game, not a designer.
- Conclusion: **no structural Celtic knot design app exists on the US iOS App Store** as of this survey. (The only iOS designer found anywhere is `tikitu/knotwork`, an open-source Swift/SwiftPM project on GitHub targeting iOS 26+, MIT, pushed 2026-10-24 — see `tools-open-source.md`; it is not listed in the App Store and its README says it lacks save/share/undo.)

### Google Play — other results
- `celtic knot` / `knotwork` / `celtic knot designer` searches: Celtic Knot Watch Face (Sequencode, $1.39 — a watch face, not a designer), KnotArt (above), Knotwork Puzzle: Loop Lines (game), KnotWork – bracelets patterns (Maowen, $0.99 — friendship-bracelet patterns), plus rope-knot guides and tangle games. APKPure search likewise returned nothing relevant.

---

## 4. Desktop commercial / shareware

### KnotworkWorker 1.2 (Goldcup Software & Design)
- **URL(s):** http://www.goldcupdesign.co.uk/index.php/software ; installer kw12free.exe; extra KnotworkStyles zip; YouTube tutorial playlist linked.
- **Author / company:** Goldcup Software and Design (UK).
- **Platform:** Windows (Win95-era, "works fine on Windows 11, but the help system is a little quirky"). **Pricing / license:** "now freeware" (formerly shareware); "no need to register… no advertisements".
- **Status:** Live download; site © 2023–2024.
- **How it works:** Grid knotwork with a dedicated **Breakline Editor** ("Edit the flow of knots using the Breakline Editor"); rendering via **KnotworkStyles** (60 supplied, user-creatable via KnotworkStyle Editor — "like different fonts for your knotwork designs"), i.e., tile-style raster rendering of a breakline model.
- **Features:** drag-and-drop page layout of multiple knots; image effects "including colour phase and outline"; recolour, rotate, flip, layer ordering; save as Windows **BMP**; native **.KWD** project format; tutorials; extra KnotworkStyles (.KNS) packs.
- **Inputs / outputs:** breaklines + style → BMP raster; KWD project.
- **Limitations / notes:** Raster only (no SVG/DXF); legacy UI. Structural: **yes**.
- **Evidence:** feature bullets quoted from page.

### Knot3D (flypig) — see flypig entry above (Windows/Linux, MIT, .PLY export, 3D knots).

### Celtic Knot Thingy — see entry above (Tcl/Tk, dead).

### Celtic Knot Font (ClanBadge / Daniel Isdell) — font-as-tileset
- **URL(s):** https://www.clanbadge.com/ ; how it works https://www.clanbadge.com/how.htm ; order https://www.clanbadge.com/order.htm
- **Author / company:** Daniel L. Isdell, ClanBadge.com, Sebastopol CA; © 2001–2024. "We have sold more than 9000 copies".
- **Platform:** Font files for Windows/Mac/Linux — "USE IT WITH ANY PROGRAM THAT HAS A FONT MENU". **Pricing:** Outline $20, Filled $20, Inverse $20, 3D $29; Triangle fonts $20 each (60 complete triangular knots per font, incl. triquetra/Trinity); Charted 12G (grid) $25 and 12B (brick/peyote) $25 for cross-stitch/beadwork; Pattern Packs $12; 75 Round Knot Designs $19; sets $44–$98; Triangle **Vector Sets** (AI/EPS/CDR/WMF/DXF, with centrelines and layout lines) $30 each / $50 both. PayPal/e-junkie delivery; 100% money-back guarantee.
- **Status:** Live, selling.
- **How it works:** ~190 modular glyphs; "There are only 3 styles of edges on all of the pieces. If you can just match one side with the next you can create thousands of different knots." A 3×3 key block (q w e / a s d / z x c) forms corners, sides and middle; typing rows separated by Enter assembles a panel; specific keys insert vertical ("a"/"d") or horizontal ("w"/"x") **breaks**. "You never need to worry about which line goes over or under! That part is done for you already." All four styles share identical character mapping, so a design can be restyled by changing font (used as layers in Photoshop).
- **Features:** 4 render styles (Outline, Filled, Inverse, 3D-shaded "created with a series of gradually thickening lines"); hundreds of ready-made designs; tattoo bands with matched ends; charted (cross-stitch/bead) variants; round-knot tutorial (Word); vector sets for CNC/CAD.
- **Inputs / outputs:** typed text → scalable vector glyphs in any app; PDF/print; vector via Illustrator/Corel.
- **Limitations / notes:** Rectilinear modular grid; user must place correct pieces (no validation); round knots require a manual tutorial. Structural: **partial** (correct weave per piece; whole-design correctness depends on user).
- **Evidence:** quotes above.

### Knots (Ben Griffin) — see OBYX entry (free GPL font + generator).

### Other knotwork fonts (font-as-tileset category; from Luc Devroye's "Celtic/Gaelic fonts" index, https://luc.devroye.org/celtic.html)
- **Celtic Knots BA** (Todd Hallock, Bannigan Artworks, 2002) — https://www.myfonts.com/collections/celtic-knots-ba-font-bannigan-artworks — "Characters are sections of knots… Combine the characters to make an endless variety of Celtic knot configurations." From **$14.95** desktop licence (MyFonts). Verified.
- **Knotwork** (David Nalle / Scriptorium) — listed by Devroye ("Knotwork (caps based on Celtic knots)" in the Scriptorium Celtic collection). Scriptorium's old domain fontcraft.com is now an unrelated "fancy text generator" site — Scriptorium product page **not verified**.
- **knot** METAFONT package (Jo Jaquinta/J. M. J. Grant, 1992) — https://ctan.org/pkg/knot — "A Celtic knotwork font… The glyphs of each font may be assembled into a knotwork pattern." Free (CTAN/MiKTeX). Verified.
- **Flgheadh** (Feòrag NìcBhrìde, shareware Mac) — "makes the creation of knotwork rows as easy as typing three characters" (Devroye). Seen in index only.
- **Knot Maker** (Brian Kent / Aenigma, 2003) — "with a program for weaving Celtic knots" (Devroye). Seen in index only.
- **Noeuds-1/2/3** (Klaus-Peter Schaeffel / KPS Fonts, 2008) "for making Celtic knots"; **VT Celtia Knots** (Vintage Type); **Diagonal/Vertical/Horizontal Knots** (Rich Allen, RicoWare); **G1 Twyne / G12 Brayed** (Gene Buban, FontStruct, 2014) — all seen in Devroye index only.
- **Ingrimayne (Robert Schenk)** Celtic knot fonts — page http://ingrimayne.com/fonts/celtic.htm returned no content; **not verified**.
- How tiles combine (common to all): each glyph is a square (or parallelogram) cell containing a fixed strand fragment with over/under pre-drawn; glyphs are chosen so edge terminals match (typically 2–3 edge "states"); rows are typed with matching line-height/zero side-bearings so cells abut; breaks are separate glyphs (turn-back pieces) substituted for crossing glyphs. Fonts give vector scalability and work in any app, at the cost of no validation and a learning curve for the keymap.

### Plugins for CAD/3D (noted, not consumer tools)
- **Blender "Celtic Knot" add-on** (Adam Newgas / BorisTheBrave, MIT, 2013; "Tested with Blender 4.0"; 88 stars) — https://github.com/BorisTheBrave/celtic-knot ; forum https://blenderartists.org/t/celtic-knot-generator/596902. Generates "bezier curves, pipes and ribbons in elaborate weavings, based off of a framework mesh" (any mesh → mid-edge weave). Forum request: "i hoped the generated object would be a curve not a mesh. that way i'd be able to alter the thickness long after creation." Structural: yes (mesh-edge based, not breaklines).
- **Grasshopper/Rhino** — no plugin; McNeel forum thread (2022) shows users hand-building knotwork for ring designs and struggling with intersections ("I still can't work out how to split at self-intersections AND intersections of 2 curves… Perhaps it's not possible?"); a later post: "Celtic pattern generator that can put different Celtic Patterns around the edges of boundary curves. Its a plugin waiting to happen."
- **Inkscape** — only a wiki proposal (ExtensionArchitectureProposals) referencing Zongker's CKT; no shipped extension found. **Illustrator/Affinity/Corel** plugins — none found (Marginalia; general engines blocked). **Embroidery (Embird/Hatch) or cross-stitch generators** — none found beyond ClanBadge charted fonts and static embroidery files on designbundles.net.

### Candidates searched but NOT found / dead
- celticknotfont.com — transport error (domain dead). celticknotwork.com — "Page cannot be displayed". celtic-knots.net, knots.blended.be — transport errors (do not resolve). celtic.beehive.org, celticknotgen, knotgen, "Interlace Explorer", "Celtic Knot Creator by Stewart Dickson", "Knotwork by Stephen Blake", "Knot Maker by Rakesh", "Reezh"/"ewanpro", Dave Richeson generator, "Zoomorphic knot generator", "Hypknotix" (mentioned on Jo Edkins' index as "Celtic knots website, software, artwork and resources" but no page located) — not located with the search engines that were reachable. "Celtic Knot Designer"/"Knotwork Designer" Windows shareware on Softpedia/CNET — not reachable/verified.

---

## 5. Summary table

| Tool | Platform | Pricing | Approach | Structural? | Symmetry | Export | Status |
|---|---|---|---|---|---|---|---|
| b2KIT Celtic Knot Generator | Web | Free | Dot grid + tap-to-cycle breaks (Gross–Tucker) | Yes (+ strand/crossing counts) | None (documented caveat) | Vector, PDF construction sheet | Live, 2026 |
| LaserBurn AI Celtic Knot / Ornament Studio | Web | Free design; $49 unlock exports | Plait + preset break families, seeded random | Yes (+ strand count, validation) | Mirror/rotation in Random mode | SVG, DXF, STL, project (paid) | Live, 2026 |
| dmackinnon1 Celtic Knots | Web | Free/OSS | Two-level grid, click secondary points for walls | Yes (+ crossings/regions/loops) | None | SVG | Live |
| Elsts/positron96 generator | Web | Free | Grid editor, canvas→SVG | Yes | None | PNG (orig, dead) / SVG (fork) | Fork live; original 404 |
| Rosie Leaman generator | Web | Free | Parametric grid | Likely | None | None | Live, minimal |
| Jo Edkins designers (×5) | Web (+tablet) | Free | GIF tile set, auto or manual | Partial (tiles) | None | Screenshot/print; text state | Live (2008–2015) |
| OBYX / Knots font (Griffin) | Web + CLI + font | Free, GPL | Font-as-tileset + maze-miner generator; zoomorphs | Yes | Mirror L-R/T-B/both/180°/90°; tiling | Text in font (vector) | Live; GUI "not yet" |
| Hypatia Studio Celtic Knot Creator | Web | Free (3D print upsell) | Tile palette; flat/round/ring layouts | Yes (validated) | None | 3D model | Live, unmaintained 2019 |
| flypig Celtic Knots / Knot3D | Web; Win/Linux | Free, MIT | Random Sloss tiles w/ Bézier; 3D | Yes | 180° rotational | PNG; .PLY | Web updated 2024; app 2013 |
| KnotWize (Beekeeper) | Web Java applet | Free | Drag walls; 4-fold reflect | Yes | H/V reflect toggles | PNG (transparent), print | Dead |
| Celtic Knot Thingy (Zongker) | Tcl/Tk desktop | Free non-commercial | Rubber-band breaks; 4 styles; per-strand colour | Yes | None | EPS | Dead |
| KnotworkWorker 1.2 | Windows | Freeware | Breakline Editor + 60 KnotworkStyles | Yes | Flip/rotate objects | BMP, KWD | Live download |
| KnotArt | Android | $1.99 | Grid editor (screenshots) | Probably | Unknown | Share | Live, Dec 2025, ~no users |
| ClanBadge Celtic Knot Font | Font (Win/Mac/Linux) | $20–$98; vector sets $30–50 | Modular glyph tileset, 4 styles, charted variants | Partial | n/a | Any app; AI/EPS/CDR/WMF/DXF sets | Live, selling |
| Celtic Knots BA | Font | from $14.95 | Glyph tileset | Partial | n/a | Any app | Live (MyFonts) |
| CTAN knot | METAFONT | Free | Glyph tileset | Partial | n/a | TeX/PS | Archived 1992 |
| Blender celtic-knot add-on | Blender | Free, MIT | Mesh-edge weave → curves/pipes | Yes | Via mesh | Blender geometry | Live (Blender 4.0) |
| NightCafe / Canvus AI | Web | Free credits / paid | Text-to-image | No | n/a | Raster | Live |

---

## 6. Feature catalogue (union across tools)

**Modeling**
- Dot-grid / plait-with-breaks (per-dot cycling): b2KIT; (drag walls) KnotWize, CKT, dmackinnon1; (breakline editor) KnotworkWorker; (click secondary points, rectangle shortcut) dmackinnon1.
- Pre-defined break pattern families (Plait/Chain/Rings/Crosses/Carpet page): LaserBurn.
- Tile palette chosen by user: Hypatia, Jo Edkins (manual), ClanBadge/other fonts, Knots font.
- Automatic tile selection from cell occupancy: Jo Edkins (automatic).
- Random/seeded generation: LaserBurn (seed, density), flypig (seed, "weirdness"), Knots generator (seed, straights/zoomorph balance, connectivity), dmackinnon1 (Random), OBYX (Regenerate, style mix).
- Mesh/graph-based weave on arbitrary meshes: Blender add-on.
- Zoomorphic terminals (heads/beaks): Knots font/generator only.
- Maze/straights mode: Knots generator (straights balance), OBYX style mix.
- Non-rectangular panels (flood-fill blocks / open frames): CKT, KnotWize, Jo Edkins.
- Deletable boundary breaks (infinite-pattern look): CKT.
- Real-world units (mm/inch) and fabrication checks: LaserBurn, Hypatia.

**Editing**
- Cycle crossing/H-break/V-break by tap: b2KIT. Drag rubber-band walls: CKT, KnotWize. Click-pair walls with auto rectangle: dmackinnon1. Auto-repair of illegal crossing breaks: CKT. Undo/redo: LaserBurn only (explicit). Reset/clear: CKT, KnotWize, dmackinnon1. Rotate individual tiles: Jo Edkins mkknot4. Page layout of multiple knots (drag/drop, layers, rotate/flip): KnotworkWorker.

**Symmetry / layout**
- Mirror H/V/both, 180° rotation: OBYX (generation), Knots CLI (adds 90° for square), KnotWize (reflect toggles on edits), flypig (180°), LaserBurn Random (mirror or rotation).
- Tiling/repeat H/V: OBYX, Knots CLI; border mode (one-row = border, border thickness): LaserBurn, OBYX/Knots.
- Circular/annular/ring: Hypatia (round knot, ring sizes — 3D); ClanBadge (round-knot tutorial + 75 designs); Jo Edkins has tutorial pages for circular/oval/triangular but no designer. **No web tool offers an interactive circular/annular breakline editor.**
- Triangular knots: ClanBadge Triangle fonts (fixed complete knots only).
- Tilted/diagonal orientation: Jo Edkins mkknot3; flypig orientation H/V.

**Styling / rendering**
- Ribbon width / gap: flypig (thickness, border, gaps), LaserBurn (ribbon width), Elsts (cell/string/stroke px), Hypatia (strand size/aspect, weave height), b2KIT (≤28% cell).
- Outline/stroke and shadow: Elsts/positron96 (stroke width/colour, shadow strength).
- Styles: ribbon / simple / dual-strand / abut + square corners (CKT); square vs smooth (dmackinnon1); rounded vs pointed (b2KIT); round vs sharp tiles (Hypatia); Outline/Filled/Inverse/3D (ClanBadge); 60+ KnotworkStyles incl. "colour phase and outline" effects (KnotworkWorker); 5 ribbon patterns (KnotWize).
- Per-strand colouring: CKT (monochrome off), dmackinnon1 ("colored paths" palettes), Knot3D ("colour the knot threads to distinguish different loops").
- Background colour: dmackinnon1, Elsts, KnotWize (transparent PNG).
- Strand/crossing/region counts: b2KIT, LaserBurn, dmackinnon1.
- Weave styles in 3D (flat / touching / separated): Hypatia.

**Output / export**
- SVG: b2KIT, dmackinnon1, positron96 fork, LaserBurn (paid). DXF: LaserBurn (paid), ClanBadge vector sets. PDF: b2KIT (with construction sheet). PNG: Elsts, flypig web, KnotWize. BMP: KnotworkWorker. EPS: CKT. STL: LaserBurn (paid). PLY: Knot3D. 3D-print model: Hypatia. Print: KnotWize. Laser layers (cut/score/engrave, kerf, min bridge): LaserBurn. Cross-stitch/bead charts: ClanBadge 12G/12B fonts. Animation/GIF: none interactive (Sylvester videos only). Font/text workflow: ClanBadge, Knots, Celtic Knots BA, CTAN knot.

**Sharing / persistence**
- Save/load design: Hypatia, CKT, Knot3D, KnotworkWorker (.KWD), LaserBurn (paid). Text-state copy/paste: Jo Edkins. Seed as shareable state: flypig, LaserBurn, Knots CLI. Share link/URL state: none found. Gallery/examples: Hypatia, Jo Edkins, Blender wiki. Templates/presets: LaserBurn (6), b2KIT (Trefoil), KnotworkWorker styles.

**UX / platform**
- Client-side, no upload: b2KIT. Server-rendered: flypig, OBYX. Touch/tablet version: Jo Edkins tabknot. Mobile native: KnotArt (Android) only. Works offline/in any font-menu app: fonts. Desktop legacy: KnotworkWorker (Win95→11), Knot3D, CKT.

---

## 7. Gaps (requested or implied, rarely provided)

1. **Interactive circular / annular / ring-shaped knot editors.** Every live structural editor is a rectangular grid (b2KIT: "It makes alternating weaves on a square grid and nothing else. Allen's own list of interlace runs to six classes, among them circular knotwork, triangular knotwork and ringwork, and those need other constructions"). Round knots are only available as fixed clipart (ClanBadge "75 Round Knot Designs"), a 3D bangle wrapper (Hypatia), or by hand (Jo Edkins' oval/circular tutorials). The McNeel user wanted knots "flowed around the ring" and someone replied: "Celtic pattern generator that can put different Celtic Patterns around the edges of boundary curves. Its a plugin waiting to happen."
2. **Manual breakline editing combined with mirror/rotational symmetry.** Only the dead KnotWize applet mirrored user-drawn walls four-fold with per-axis toggles; current tools either offer symmetry only in random generation (LaserBurn, flypig, OBYX) or none (b2KIT, dmackinnon1). b2KIT even warns that mirroring flips the weave — a tool that mirrors breaks while preserving alternation (via rotation or re-parity) is absent.
3. **Free SVG/DXF export with real over–under geometry.** LaserBurn locks SVG/DXF/STL behind $49; the free SVG exporters (b2KIT, dmackinnon1, positron96) do not advertise laser-ready layering or cut-lattice generation. CNC/laser hobbyists are the explicit audience for the positron96 fork ("so that it can be used for CNC machining") and the Marginalia result "Celtic knot patterns on 2-inch wooden pendants".
4. **Mobile.** Zero structural designers on iOS; one near-zero-adoption $1.99 Android app with no documentation. All App Store hits for "celtic knot"/"knotwork" are rope-tying guides or tangle puzzles.
5. **Zoomorphic / terminal ornament.** Only Ben Griffin's Knots font/generator offers heads and beaks; no interactive editor does. ClanBadge explicitly tells users to "hand draw or paint those elements".
6. **Per-strand colouring + strand count feedback in the same tool.** Counts exist in b2KIT/LaserBurn/dmackinnon1; per-strand colours exist in CKT/dmackinnon1/Knot3D; only dmackinnon1 has both, and it lacks symmetry/export options beyond plain SVG.
7. **Shareable URL state / gallery / community.** No tool encodes the design in a link; ClanBadge's "Knotwork Network" is an email-in gallery. Save/load is file-based (Hypatia, CKT, KnotworkWorker, LaserBurn-paid) or copy-paste text (Jo Edkins).
8. **Non-square lattices (triangular/hexagonal) and tilted grids.** Only Jo Edkins' "tilted" tile designer and tutorial pages; no structural tool.
9. **Parametric thickness after creation / editable curves.** Blender forum: "i hoped the generated object would be a curve not a mesh. that way i'd be able to alter the thickness long after creation."
10. **Trustworthy AI output.** AI "generators" dominate search results but cannot guarantee alternation (Canvus: "broken alternations are a tell that the AI cheated"), so users searching "celtic knot generator" are mostly steered to non-structural tools.
11. **Undo/redo** is only explicit in LaserBurn; **animation/GIF** output exists nowhere interactively; **embroidery/cross-stitch** output exists only via ClanBadge's charted fonts (static glyphs, not generated from a breakline design).

---

## 8. URLs fetched (verification log)

Live tool pages: https://b2kit.com/tools/celtic-knot-generator/ · https://www.laserburnai.com/tools/celtic-knot-generator · https://dmackinnon1.github.io/celtic/ · https://github.com/dmackinnon1/celtic · https://positron96.github.io/celtic-knot-generator/ · https://github.com/positron96/celtic-knot-generator · https://rosieleaman.github.io/celtic-knots/page.html · https://www.theedkins.co.uk/jo/knots/mkknot.htm · https://www.theedkins.co.uk/jo/knots/mkknot2.htm · https://www.theedkins.co.uk/jo/knots/makeknot.htm · https://www.theedkins.co.uk/jo/knots/tabknot.htm · https://www.theedkins.co.uk/jo/knots/computer.htm · https://theedkins.co.uk/jo/knots/index.htm · http://obyx.org/knots.obyx · https://github.com/MrBenGriffin/Knot · https://hypatiastudio.com/celticknots/ · https://hypatiastudio.com/ · https://www.flypig.co.uk/celtic · https://www.flypig.co.uk/knot · http://www.goldcupdesign.co.uk/index.php/software · https://www.clanbadge.com/ · https://www.clanbadge.com/how.htm · https://www.clanbadge.com/order.htm · https://www.myfonts.com/collections/celtic-knots-ba-font-bannigan-artworks · https://ctan.org/pkg/knot · https://luc.devroye.org/celtic.html · https://github.com/BorisTheBrave/celtic-knot · https://blenderartists.org/t/celtic-knot-generator/596902 · https://discourse.mcneel.com/t/celtic-knotwork-self-intersections-and-intersections/148539 · https://creator.nightcafe.studio/tools/celtic-knotwork-design-generator · https://canvus.ai/tools/celtic-knot-generator · https://play.google.com/store/apps/details?id=tech.greyswans.knotart · https://www.greyswans.tech · https://apps.apple.com/us/app/knotwork/id6761410191 · https://apps.apple.com/us/app/knotwork-puzzle-loop-lines/id6789190248 · https://en.wikipedia.org/wiki/Celtic_knot · https://www.jsylvest.com/projects/index.html · https://beekeeperlabs.com/xwdblog/2008/04/12/shameless-plug-1-knotwize-celtic-knot-designer/

Archive captures: https://web.archive.org/web/20210120104744/https://w-shadow.com/celtic-knots/ · https://web.archive.org/web/20081118135004/http://isotropic.org/uw/knot/ · https://web.archive.org/web/20081118133831/http://isotropic.org/uw/knot/howto/ · https://web.archive.org/web/20120129034412/http://beekeeperlabs.com/knotwize.html

Search/listing pages: https://duckduckgo.com/html/?q=celtic+knot+generator · https://duckduckgo.com/html/?q=knotwork+generator · https://search.marginalia.nu/search?query=celtic+knot+generator (+ designer, inkscape extension, cross stitch generator queries) · https://itunes.apple.com/search?term=… (8 terms) · https://play.google.com/store/search?q=celtic%20knot&c=apps (+ knotwork, celtic knot designer) · https://apkpure.com/search?q=celtic+knot · https://itch.io/search?q=celtic+knot (+ Tools facet)

Dead / failed: https://w-shadow.com/celtic-knots/ (404) · https://w-shadow.com/blog/2012/05/17/celtic-knot-generator-canvas/ (404) · http://isotropic.org/uw/knot/ (404) · https://beekeeperlabs.com/knotwize.html (500) · https://www.celticknotfont.com (no DNS/transport) · http://www.celticknotwork.com (error page) · https://celtic-knots.net · https://knots.blended.be (transport errors) · https://fontlibrary.org/en/font/knots (empty render) · http://ingrimayne.com/fonts/celtic.htm (empty) · https://www.fontcraft.com (now unrelated site) · https://www.shadertoy.com/results?query=celtic (403) · https://demonstrations.wolfram.com/… (JS only) · https://www.geogebra.org/search/celtic%20knot (JS only) · https://observablehq.com/search?query=celtic%20knot (JS only) · https://codepen.io/search/pens?q=celtic%20knot (login required) · Bing/Brave/Mojeek/Yahoo searches (blocked or no results).
