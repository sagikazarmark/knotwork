# Fabrication export — rules and conventions reference

Status: RESEARCH (v0.1). Verified against primary sources fetched 2026-10-24 unless a row is marked **[unverified]** or **[owner]** (from the owner's Hungarian stencil notes) or **[convention]** (widely practised but no primary source fetched). Every verified row carries its source URL. This file feeds the `knotwork-fab` and `knotwork-format` crate designs (see `features.md` §E, §F).

Scope: cutting plotters, laser, stencils, CNC/V-carving, 3D printing/casting, textile charts, true-scale print, SVG interchange, embedded source data, DXF. Ends with a consolidated product rule set and a validation-check list.

---

## 0. Owner's stencil notes (baseline requirements)

Summarised from the owner's Hungarian notes; these are *requirements*, not findings, and are cross-checked against sources below.

| Rule | Value | Source |
|---|---|---|
| Preferred stencil route | Plotter- or laser-cut from vector | [owner] |
| Film materials | Mylar/PET 0.18–0.25 mm (transparent, durable); PP sheet (cheap, soft, thin bridges tear) | [owner] |
| Rigid materials | 3 mm plywood / acrylic — laser only | [owner] |
| Cutting methods | Cricut/Silhouette from SVG; laser; hot knife on glass; scalpel/swivel knife over a spray-glued printout | [owner] |
| File prep | Stroke → outline (closed cut contours) | [owner] |
| Bridge width | ≥ 1.5–2 mm; **enlarge the pattern rather than thin the bridges** | [owner]; Ponoko says "typically the smallest you want to go is 1 mm" for PETG stencils (§3) |
| Pencil offset | Inset cut shape ≈ 0.25 mm to compensate a 0.5 mm pencil tracing the hole edge | [owner] (geometry: half the pencil diameter) |
| Registration | Holes/crosses at both ends for repeating borders | [owner] |

---

## 1. Cutting plotters (Cricut, Silhouette, Brother)

### 1.1 Cricut Design Space

| Rule | Value | Source |
|---|---|---|
| Accepted vector types | `.svg`, `.dxf` ("Vector Images … upload as designed"); DXF not supported on iOS/Android | https://help.cricut.com/hc/en-us/articles/360009556313-How-to-upload-images-into-Design-Space |
| Path-count limit | **SVGs restricted to 5000 paths**; more → "File Too Large" error | same |
| Size on import | "When you upload an SVG file, it will retain its original size, but all vectors are imported as cut lines" | same |
| Layers | "Files designed with layers will automatically be separated into layers after uploading" → Design Space separates by colour; multi-colour vector uploads appear as a grouped image | same |
| Draw vs cut | All vectors import as Cut; change line type to Draw and **Attach** them to the piece to keep position | same (sewing-pattern FAQ) |
| Unsupported SVG/DXF content | Pattern fills/gradients/textures; clipping paths; editable text (convert to outlines); linked images; embedded raster images | https://help.cricut.com/hc/en-us/articles/360009553213-Image-uploads-unsupported-items |
| Mat sizes | 12 × 12 in (30.5 cm) and 12 × 24 in (30.5 × 61 cm); Card Mat 2×2 | https://help.cricut.com/hc/en-us/articles/360009504333-How-to-change-the-mat-or-material-size-in-Design-Space |
| Max cut area on 12 × 12 mat | **11.5 × 11.5 in (29 × 29 cm)**; larger → prompt for 12 × 24 mat | same |
| Matless (Smart Materials) | Joy/Explore 3+/Maker 3+/Venture can cut longer "Without Mat" when design exceeds a mat | same |
| Print Then Cut, Explore/Maker | A4: 10.62 × 7.2 in (26.98 × 18.3 cm); Letter: 9.94 × 7.44 in; Legal: 12.94 × 7.44 in; Tabloid: 15.94 × 9.94 in; A3: 15.44 × 10.64 in. Cuttable area is not a full rectangle (sensor marks) | https://help.cricut.com/hc/en-us/articles/360009429814-How-large-can-I-Print-Then-Cut |
| Print Then Cut, Joy Xtra | A4 10.62 × 7.2 in; Letter 9.94 × 7.44 in | same |
| Print Then Cut, Venture | up to 24 × 28 in sheet → 26.94 × 22.94 in cuttable | same |
| SVG unit handling | Not documented numerically on Cricut's site. Community practice: Design Space reads `width`/`height` with units; unitless files are treated as 72 DPI **[unverified]** | — |

**Implication for Knotwork:** export a stencil as *one compound path per layer*, filled, no strokes-as-geometry, no `<clipPath>`/`<mask>`/`<pattern>`/`<text>`/`<image>`, under 5000 sub-paths, with explicit `width="…mm" height="…mm"`. Keep ≤ 290 mm in both axes for a 12 × 12 mat preset, ≤ 290 × 595 mm for 12 × 24.

### 1.2 Silhouette Studio

| Rule | Value | Source |
|---|---|---|
| SVG import edition | "Silhouette Studio can open SVG files when using the **Designer Edition or above**" | https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000276938-importing-and-exporting-troubleshooting |
| SVG size retention | "SVG files need to be at the default rate of **72 DPI** to retain their size" | same |
| SVG placement | Placed per original coordinates; Preferences → Import → SVG → Document Position = Centered to override | same |
| DXF import | Available (incl. Basic Edition — implied by this article; third-party guides confirm) **[edition claim partially verified]**. Supported entities only: Arc, Circle, Ellipse, Line, LWPolyline ("DWPolyline" in the article), Spline, Text | same |
| DXF version | "The DXF file type should be **R13/LT95**"; **no groups or compound paths** in the DXF | same |
| DXF size | "DXF files are not formatted such that they retain size information" (Silhouette's view) → user rescales after import | same |
| SVG export quirk | Studio bug: red-stroke, no-fill designs vanish on SVG save (workaround: select all, set stroke black) | same |
| Mat sizes | Cameo 12 × 12 and 12 × 24 in; Portrait 8 × 12 in **[unverified – vendor product pages were JS-blocked]** | — |

**Implication:** for the free Basic Edition we need a **DXF export profile**: R13-compatible, only LINE/ARC/CIRCLE/LWPOLYLINE (no SPLINE preferred, though listed as supported), no blocks/groups, mm units declared via `$INSUNITS = 4` even though Studio may ignore it. For Designer Edition SVG, emit `width`/`height` in mm **and** a viewBox so the 72-vs-96 DPI ambiguity cannot bite.

### 1.3 Brother ScanNCut

Not fetched this session **[unverified]**. Known: CanvasWorkspace imports SVG/DXF/FCM; mat 12 × 12 and 12 × 24 in. Treat as Cricut-like constraints.

---

## 2. Laser (LightBurn, Glowforge, xTool)

### 2.1 LightBurn

| Rule | Value | Source |
|---|---|---|
| Layer = colour | "LightBurn assigns operations to layers and objects based on their colors. When importing graphics, LightBurn will attempt to match the colors used to the default LightBurn color palette. Using exact matches … will ensure layers are created correctly." Palettes (.gpl/.ase/.xml) downloadable | https://docs.lightburnsoftware.com/LayerColors.html |
| Palette (first 8) | 00 `#000000`, 01 `#0000FF`, 02 `#FF0000`, 03 `#00E000`, 04 `#D0D000`, 05 `#FF8000`, 06 `#00E0E0`, 07 `#FF00FF`, 08 `#B4B4B4`; T1 `#F36926`, T2 `#0C96D9` (tool layers, no output) | same |
| Layer modes | Line (trace contour), Fill (hatch interior), Offset Fill, Image. **Fill requires closed shapes** | https://docs.lightburnsoftware.com/2.0/GetStarted/ColorsAndLayers/ |
| Nested fills | Two shapes on the *same* Fill layer, one inside the other → **area between is filled** (even-odd); on *different* layers → inner area engraved twice | same |
| SVG DPI | Import at **96 DPI (Inkscape default)** or **72 DPI (Illustrator default)**; wrong scale → switch setting | https://docs.lightburnsoftware.com/2.0/Reference/SettingsPreferences/ (SVG Import Settings) |
| DXF units | "Auto-detect units if possible"; else user selects unit "or the DXF may import at an incorrect scale"; **Auto-close tolerance (mm)** joins near nodes; option to ignore TEXT | same (DXF Import Settings) |
| DXF export | Choice: Export Arcs or Convert Arcs to Lines | same |
| Output curve tolerance | Default **0.05 mm** ("about ½ the width of a typical beam") | same (Output Settings) |
| Kerf offset | Line-mode setting; **closed shapes only**; inner shapes get inverted direction so holes stay correct; does not alter art geometry | https://docs.lightburnsoftware.com/2.0/Guides/Test-KerfOffset/ |
| Kerf magnitude | Vernier test: value = D.E/40 mm; worked example **0.0575 mm** (diode); varies with material/thickness/settings | same |
| Tabs/bridges | Manual tab default width **0.5 mm**; automatic even-spacing or N-per-shape; "Skip inner shapes"; closed shapes only | https://docs.lightburnsoftware.com/2.0/Reference/AddTabs/ |
| Formats | .ai .pdf .dxf .svg .hpgl/.plt | https://github.com/LightBurnSoftware/Documentation/blob/master/ImportingExternalVectors.md (via search snippet) |

### 2.2 Glowforge

| Rule | Value | Source |
|---|---|---|
| File types | SVG, PDF (cut + engrave); JPG, PNG (engrave only); **DXF for Premium** | https://support.glowforge.com/hc/en-us/articles/360034142453-Upload-Your-Own-Design-File |
| Operation mapping | "**strokes become cuts and fills become engraves**. You can then switch a stroke to a score." "Each color is a different step." Stroke thickness/opacity "don't matter and are ignored" | https://support.glowforge.com/hc/en-us/articles/360033633394-make-a-gift-tag-from-scratch-using-inkscape |
| Three operations | Cut (slow, full power), Score (fast, low power, follows path), Engrave (raster back-and-forth) | same |
| Text | Must be converted: Path → Object to Path | same |
| Save format | Inkscape **Plain SVG**; Illustrator with their screenshot settings | https://support.glowforge.com/hc/en-us/articles/20546523910555-Saving-SVG-Design-Files |
| Printable area | Performance Series **11 × 19.5 in**; Aura **12 × 12 in**; margins grow for engraves/high-speed scores; default canvas with no machine = **12 × 20 in** | https://support.glowforge.com/hc/en-us/articles/21251502058267-Printable-Area |

### 2.3 xTool Creative Space

Not fetched **[unverified]**. Imports SVG/DXF/AI/PDF; assigns processing type per object/colour similar to LightBurn. Export the same layered SVG as for LightBurn.

### 2.4 Kerf, minimum features, fall-out (Ponoko, laser service bureau)

| Rule | Value | Source |
|---|---|---|
| Kerf | "starts at about **0.2 mm**"; bigger for thicker/harder material and on curves; beam is conical so edges not exactly 90° | https://help.ponoko.com/en/articles/4442594-how-much-material-does-the-laser-burn-away |
| Kerf, 3 mm clear acrylic | **0.2 mm average**, centred on the line → 40 mm square → 39.8 mm part; 40 mm hole → 40.2 mm | same |
| CO₂ accuracy | ±0.005 in (**±0.13 mm**) | same |
| Minimum feature | "Features smaller than 0.040” (**1 mm**) are likely to be quite fragile" | https://help.ponoko.com/en/articles/2688741-how-do-i-design-for-highest-quality |
| Minimum part | Parts < 0.236” (**6 mm**) can fall through the bed | same |
| Breathing room | ≥ **1 mm** between cut lines | same |
| Engraving detail | Raster engraving not crisp under **1 mm** | same |
| Stencil bridges | Add a surrounding rectangle; add bridges; "Typically the smallest you want to go is **1 mm**"; PETG popular (thin, transparent) | https://help.ponoko.com/en/articles/4849326-designing-for-stencils |
| DFM auto-checks | file ≤ 100 MB and/or **3000 points**; no raster; no unconverted fonts; part size range; no hidden elements; readable line styles. Human: feature size, double lines, common cut lines, nested shapes, unintentional cut-outs | https://help.ponoko.com/en/articles/9375838-what-are-ponoko-s-dfm-checks |

"One-piece lattice" problem: a knot stencil's background regions are *all* islands unless bridged; every region of the planar map that is not connected to the outer frame will fall out. Tabs (LightBurn) hold *pieces* in the sheet during the job; they are not a substitute for designed bridges in a stencil.

---

## 3. Stencils

| Rule | Value | Source |
|---|---|---|
| Material | PETG/Mylar film is the service-bureau norm for stencils (thin, transparent, alignable) | Ponoko stencil article (above) |
| Frame | Surround the design with a rectangle so there is uniform material around it | Ponoko stencil article |
| Bridge width | Ponoko: ≥ 1 mm (laser-cut PETG). Owner: ≥ 1.5–2 mm for film cut on plotter/by hand. **Adopt 1.5 mm default for film, 2 mm for PP, 3 mm for 3 mm ply/acrylic** (the last is [convention]) | Ponoko; [owner] |
| Island detection | Any face of the planar subdivision not reachable from the outer boundary through *uncut* material is an island → must be bridged or merged | geometry; Ponoko "Unintentional cutouts" DFM check |
| Pencil/marker offset | Inset the hole by r_pen (0.25 mm for 0.5 mm lead) so the traced line lands on the design edge | [owner]; geometry |
| Multi-layer (over/under) stencils | Two registered stencils: one with "over" ribbon segments, one with "under" segments; registration marks identical on both | [convention] |
| Spray vs brush | Spray: smaller bridges tolerable (no mechanical load), masking of bridge shadows needed; brush/sponge/roller: bridges lift → wider bridges, repositionable adhesive (e.g. low-tack spray) | [convention/unverified] |
| Registration marks | Crosshair or ⌀ 3–5 mm holes outside the design at both ends of a repeat; spacing = repeat length | [owner]; [convention] |
| Hot knife | Stencil burner over glass; follows a printed template; needs the same closed outline geometry as plotter | [owner] |
| Film thickness | 0.18–0.25 mm (7–10 mil) Mylar | [owner]; stencil-supplier norms [unverified] |

---

## 4. CNC / V-carving

| Rule | Value | Source |
|---|---|---|
| Carbide Create import | "load **SVG and DXF** files directly"; Pro adds heightmap images, STL import, toolpath tiling, standard G-code | https://carbide3d.com/carbidecreate/ |
| Easel import | SVG, DXF, STL, fonts, G-code; SVG may not contain embedded images; **DXF < 5 MB**; disjointed DXF paths must be joined/welded before import | https://inventables.zendesk.com/hc/en-us/articles/35388639766163-File-Import-Guide |
| Easel V-carve | V-carve toolpaths are Easel Pro; bit moves in Z as line width changes ("narrowest at deepest point, widest at surface") | https://inventables.zendesk.com/hc/en-us/articles/360012725894-What-is-V-Carving |
| Easel bits | V-bit: smaller angles → more detail; engraving bits down to 30° are fragile; V-bit on plywood tears out | https://inventables.zendesk.com/hc/en-us/articles/360012849233-Carving-Bits-101-Bit-Basics |
| Vectric VCarve import | DXF, EPS, AI, SVG, SKP, PDF; tools to find duplicate vectors and **re-join open vectors**; Vector Validator flags overlaps/intersections/zero-length spans | https://www.vectric.com/products/vcarve-desktop |
| Vectric V-carve principle | "constant angled cutter … path defined by the angle of the tool and the width and shape of the vectors"; flat-bottom V-carve for wide areas; 3D tabs for profiles | same |
| VCarve Desktop limit | Job size ≤ **24 × 24 in** (Pro unlimited) | same |
| Vectric printing | Prints scale-to-fit, *not* actual size → do not rely on CAM for true-scale print | same |
| Fusion 360 | Insert → Insert SVG / Insert DXF into a sketch **[unverified – help page JS-only]** | — |
| V-bit width ↔ depth | w = 2·d·tan(θ/2). 90°: w = 2d. 60°: w ≈ 1.155d. 30°: w ≈ 0.536d | geometry (consistent with Easel/Vectric descriptions) |
| Closed vs open vectors | V-carve/pocket/profile need **closed, non-self-intersecting** vectors; open vectors are OK for centreline (engrave/fluting) toolpaths | Vectric & Easel pages above |
| Relief from heightmap | Carbide Create Pro loads images as heightmaps; CarveWright/others accept 16-bit PNG/STL **[unverified]** | Carbide page; — |
| Minimum feature in wood | No vendor number fetched; V-bit tip is the only sub-mm feature maker **[unverified]** | — |

**Implication:** CNC export needs three geometries: (a) ribbon-edge closed outlines (pocket/V-carve between kerbs), (b) centrelines as open polylines (engrave), (c) a greyscale heightmap PNG (16-bit) for relief. Always weld/join polylines and emit no duplicate segments.

---

## 5. 3D printing and casting

### 5.1 Formats

| Rule | Value | Source |
|---|---|---|
| 3MF container | ZIP/OPC package; must use Deflate or stored; prefer plain ZIP over ZIP64 | https://github.com/3MFConsortium/spec_core/blob/master/3MF%20Core%20Specification.md |
| 3MF units | `<model unit="…">`: micron, **millimeter (default)**, centimeter, inch, foot, meter | same (§3.4) |
| 3MF mesh validity | Manifold edges (each edge shared by exactly 2 triangles); consistent orientation; **outward normals**; positive fill rule; "a continuous surface without holes, gaps, open edges, or non-orientable surfaces" | same (§4.1) |
| 3MF metadata | `<metadata name="…">` with well-known names (Title, Designer, Description, Copyright, LicenseTerms, CreationDate, Application…); vendor names must be namespace-prefixed; `preserve="1"` asks editors to keep it; **MustPreserve relationship** for custom OPC parts | same (§2.1.5, §3.4.1) |
| 3MF coordinate space | Right-handed; origin bottom-front-left of bed; Z up | same (§3.1) |
| STL | No units, no colour, no metadata; manifold not enforced → use only as a secondary export | [convention] |
| Service bureau intake | Materialise OnSite accepts STL, 3MF, OBJ, STEP, etc.; tolerance ±0.3 % (min ±0.3 mm) | https://www.materialise.com/en/industrial/3d-printing-services/online-3d-printing |

### 5.2 Minimum walls/wires (Shapeways)

| Material | Min wall (supported/unsupported) | Min wire | Detail | Clearance | Other | Source |
|---|---|---|---|---|---|---|
| Silver 925 (lost-wax) | 0.6 mm natural / 0.8 mm polished | 0.8 / 1.0 mm | 0.3 mm (0.4 fine-polished) | 0.3 mm | Max 89×89×100 mm; min 2.4×2.4×0.6; shrink 1–1.5 % + ~3 % after polish; **ring ID held within ±0.05–0.10 mm** | https://www.shapeways.com/materials/silver |
| Tin Brass | 0.6 / 0.8 mm | 0.8 / 1.0 mm | 0.35–0.4 emboss, 0.3–0.35 engrave | 0.3 mm | same shrinkage; interlocking parts bbox 75×75×40 | https://www.shapeways.com/materials/tin-brass |
| Nylon PA12 SLS | 0.7 mm (1.5 smooth) | 0.8 / 1.0 mm (1.5 smooth) | 0.2 mm; text 0.5 mm | 0.5 mm (0.7 smooth) | ±0.15 mm + 0.15 %; interlocking supported | https://www.shapeways.com/materials/pa12 |
| Resin SLA | ~0.3–0.5 mm min feature **[unverified – Formlabs page 404]** | | | | | — |

### 5.3 Ring and bangle sizes

| Rule | Value | Source |
|---|---|---|
| ISO 8653:2016 | Size = inner **circumference in mm** (e.g. 52 → ⌀16.6; 60 → ⌀19.1; 70 → ⌀22.3) | https://en.wikipedia.org/wiki/Ring_size (cites ISO 8653) |
| US/Canada | Whole sizes step 0.032 in (0.8128 mm) ID; **C_ISO = 2.55·s + 36.5**, **d = 0.8128·s + 11.63** (mm) | same |
| UK/AU | Letters with half sizes; since BS 6820:1987 one letter = **1.25 mm circumference**, C = 40 mm | same |
| Germany/NL | Size = inner diameter in mm | same |
| Italy/Spain/CH | Size = circumference − 40 | same |
| Bangle sizes | No standard fetched **[unverified]**; typical ID 60–70 mm | — |
| Pendant bail | No standard; typical bail ID ≥ 3–5 mm for chain **[unverified]** | — |

---

## 6. Textile charts

| Rule | Value | Source |
|---|---|---|
| Aida counts | 7, 10, 11, 12, 14, 16, 18, 20 squares/inch | https://en.wikipedia.org/wiki/Aida_cloth |
| Stitch size | 25.4/count mm: 11→2.31, 14→**1.81**, 16→1.59, 18→1.41 mm | arithmetic |
| Chart grid | Bold line every 10 stitches; centre arrows on edges; symbol per colour; legend with thread codes; backstitch as thick lines over grid | [convention] |
| Page splitting | Overlap 1–2 rows of stitches between pages with repeated row/column numbers | [convention] |
| Knitting chart reading | Symbols show the stitch "as it looks on the right side"; e.g. "K on RS, p on WS"; RS rows read right-to-left, WS left-to-right | https://www.craftyarncouncil.com/standards/knit-chart-symbols (symbol semantics); reading direction [convention] |
| Knit stitch aspect | Stitch wider than tall; use gauge (sts/10 cm ÷ rows/10 cm), ≈ 4:5 w:h for stocking stitch if unknown | [convention] |
| Peyote/brick beads | Rows offset by half a bead; Delica 11/0 ≈ 1.6 mm wide × 1.3 mm tall **[unverified – Miyuki page 404]** | — |
| Ink/Stitch satin | A satin column = two mostly-parallel rails (+ optional rungs); a stroke rendered as satin should be **> 1.5 mm** wide; pull compensation widens, push compensation shortens; underlay options | https://inkstitch.org/docs/stitches/satin-column/ |
| Ink/Stitch fills | Fill objects become tatami/contour fills via Params; Ink/Stitch reads Inkscape SVG | same site (Stitch Library) |

**Implication:** a knot ribbon exported for Ink/Stitch should be *two rails* (ribbon edges) combined into one path, not a filled region, and ≥ 1.5 mm wide.

---

## 7. True-scale print and tiling

| Rule | Value | Source |
|---|---|---|
| PDF page units | 1 pt = 1/72 in; `UserUnit` (PDF ≥ 1.6) scales user space; emit MediaBox in points from mm × 72/25.4 | PDF 32000-1 §7.7.3.3 **[spec known; not fetched]** |
| Printer "Fit to page" | Browsers/viewers default to scaling; instruct "Actual size / 100 %" and add a **calibration ruler** (e.g. 100 mm) on every page | [convention] |
| CSS print | `@page { size: A4; margin: 0 }`; use `mm` units for geometry; disable browser headers/footers | MDN `@page` **[page fetched but minified; semantics known]** |
| Printer margins | Typical unprintable border ≈ 3–5 mm **[unverified]** | — |
| Poster tiling | Overlap between tiles + crop marks; PosteRazor convention: configurable overlap with "glue" marks **[unverified – page fetch empty]** | — |
| Transfer | Mirror option for iron-on/toner transfer; graphite paper needs no mirror | [convention] |
| Vectric print caveat | CAM printing is scale-to-fit, never true size | Vectric page (§4) |

---

## 8. SVG interchange best practice

| Rule | Value | Source / rationale |
|---|---|---|
| Root size | `width="123mm" height="45mm" viewBox="0 0 123 45"` so 1 user unit = 1 mm; avoids LightBurn 96/72 DPI and Silhouette 72 DPI guesses | LightBurn settings; Silhouette article (§1.2, §2.1) |
| No transforms/clip/mask/pattern | Cricut rejects clip paths, pattern fills, linked/embedded images; flatten all transforms into coordinates | Cricut unsupported-items article |
| No text | Convert to paths (Cricut, Glowforge, Ponoko all require it) | §1.1, §2.2, §2.4 |
| Compound paths + fill rule | Stencil = one `<path>` per layer with `fill-rule="evenodd"`; LightBurn same-layer nesting is even-odd anyway | LightBurn Colors & Layers |
| Operation by colour | Laser: use LightBurn palette hexes (cut `#FF0000`, score `#0000FF`, engrave `#000000` fill — a common mapping [convention]); Glowforge: any distinct colours, strokes=cut, fills=engrave | §2.1, §2.2 |
| Stroke width | Irrelevant to Glowforge/LightBurn; use thin (0.1 mm) strokes for cut layers; for plotters export outlines as **fills**, not strokes | Glowforge article |
| Open vs closed | Fill/kerf/tabs/V-carve all need closed paths; emit `Z` and weld endpoints | LightBurn, Vectric, Easel |
| Precision | 3 decimals in mm (1 µm) is ample; fewer nodes = faster CAM; Ponoko auto-check ≤ 3000 points | Ponoko DFM |
| Path count | ≤ 5000 for Cricut | Cricut |
| Layers | Inkscape layers = `<g inkscape:groupmode="layer" inkscape:label="cut">`; plain SVG viewers ignore these | https://wiki.inkscape.org/wiki/Inkscape_SVG_vs._plain_SVG |
| Plain vs Inkscape SVG | Glowforge asks for Plain SVG; Inkscape SVG adds `inkscape:`/`sodipodi:` attributes that render identically elsewhere | Glowforge; Inkscape wiki |
| No duplicate lines | Shared edges cut twice burn/tear; Ponoko human check "double lines" | Ponoko DFM |

---

## 9. Embedding the document model in exports

| Tool | Mechanism | Source |
|---|---|---|
| Excalidraw SVG | `<metadata>` child of `<svg>` containing comments `<!-- payload-type:application/vnd.excalidraw+json -->`, `<!-- payload-version:2 -->`, `<!-- payload-start -->` base64 `<!-- payload-end -->`; base64 wraps JSON `{encoded, encoding:"bstring", compressed:true}` of the zlib-deflated scene JSON | https://raw.githubusercontent.com/excalidraw/excalidraw/master/packages/excalidraw/scene/export.ts (lines 1184–1230); `data/encode.ts` |
| Excalidraw PNG | `tEXt` chunk with keyword = MIME type `application/vnd.excalidraw+json`, text = same encoded JSON, inserted before `IEND` | https://raw.githubusercontent.com/excalidraw/excalidraw/master/packages/excalidraw/data/image.ts |
| Excalidraw option | `appState.exportEmbedScene` — "Indicates whether scene data should be embedded in svg/png. This will increase the image size." | https://docs.excalidraw.com/docs/@excalidraw/excalidraw/api/utils/export |
| draw.io SVG | "Include a copy of my diagram" checkbox on export; stored as `content` attribute on `<svg>` (URL-encoded, deflated mxfile XML) **[attribute name from source knowledge; doc page confirms option only]** | https://www.drawio.com/doc/faq/export-to-svg |
| draw.io PNG | XML stored in a PNG text chunk keyed `mxfile` **[unverified – doc page 404]** | — |
| Inkscape | Own data in `inkscape:`/`sodipodi:` namespaces; **foreign-namespace attributes are rewritten/dropped when Inkscape regenerates `d` from its own stored shape data** | Inkscape wiki (§8) |
| 3MF | `<metadata name="knot:source" preserve="1">` with declared namespace; or custom part + MustPreserve relationship | 3MF spec §2.1.5, §3.4.1 |
| Survival through editors | Illustrator and most cutters strip unknown elements/attributes on re-save **[unverified; widely reported]**; Inkscape "Plain SVG" drops Inkscape namespaces but keeps `<metadata>` **[unverified]** | — |

**Recommendation for Knotwork:** emit *both* a namespaced `<metadata><knot:document xmlns:knot="https://knotwork.cc/ns/1" version="…">…</knot:document></metadata>` (human-inspectable, XML-safe) **and** an Excalidraw-style comment-delimited base64+deflate payload (robust to XML re-serialisation that drops unknown namespaces but keeps comments). For PNG use an `iTXt`/`tEXt` chunk keyed `application/vnd.knot+json`. Treat round-trip through third-party editors as best-effort; the SVG remains the rendering of record, the embedded model the editing of record.

---

## 10. DXF

| Rule | Value | Source |
|---|---|---|
| Version codes | `$ACADVER`: AC1009 = R11/R12, AC1012 = R13, AC1014 = R14, AC1015 = 2000, AC1018 = 2004, AC1021 = 2007, AC1024 = 2010, AC1027 = 2013, AC1032 = 2018 | https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-DXF/files/GUID-A85E8E67-27CD-4C59-BE61-4DC9FADBE74A.htm |
| Units header | `$INSUNITS` (group 70): 0 unitless, **1 inches, 4 millimeters**, 5 cm, 6 m … | same |
| Measurement flag | `$MEASUREMENT` 0 = English, 1 = Metric | same |
| Extents | `$EXTMIN`/`$EXTMAX` help importers scale/centre | same |
| Consumer expectations | LightBurn auto-detects units when present, else asks; auto-closes near nodes | §2.1 |
| Silhouette | Wants **R13/LT95**; entities LINE/ARC/CIRCLE/ELLIPSE/LWPOLYLINE/SPLINE/TEXT only; no blocks/groups; ignores size | §1.2 |
| Easel | < 5 MB; join segments into polylines first | §4 |
| Entity choice | Prefer **LWPOLYLINE with bulge arcs** (R14+) or LINE/ARC; avoid SPLINE (inconsistent support) **[convention; consistent with vendor lists]**. For an R12 profile use POLYLINE/VERTEX since LWPOLYLINE is R14+ **[spec knowledge, not fetched]** | — |
| Layers | One DXF layer per operation (`CUT`, `SCORE`, `ENGRAVE`, `REG`); colour index per layer (1 red, 5 blue, 7 white/black) so LightBurn's colour mapping works | §2.1 |

Two profiles: **DXF-R13 (Silhouette)**: flat, no blocks, LWPOLYLINE+ARC, `$INSUNITS=4`. **DXF-2000 (general CAM)**: layers + colours, LWPOLYLINE with bulges, `$INSUNITS`, `$EXTMIN/MAX`.

---

## 11. Fabrication rule set for the product (parameters to expose)

Grouped by preset; defaults in bold; all lengths mm.

**Units & paper**
- Document unit: **mm** (also in, pt). SVG root always `width/height` in mm + viewBox 1 u = 1 mm.
- Paper presets: A4 210×297, A3 297×420, Letter 215.9×279.4, Legal 215.9×355.6, Tabloid 279.4×431.8; printable margin **5** (user-adjustable); calibration ruler **on**; tile overlap **10**; crop marks **on**; mirror **off**.

**Plotter presets**
- Cricut 12×12: cut area **292×292** (11.5 in); Cricut 12×24: 292×595; Cricut Joy: 114×165 (4.5×6.5 in) **[unverified]**; Silhouette Cameo 12×12 / 12×24 **[unverified]**.
- Max paths **5000**; forbidden: clip/mask/pattern/text/image/gradient; output = filled compound paths, `evenodd`.
- Silhouette DXF profile (R13, no blocks); Silhouette SVG at 72 DPI note.

**Laser presets**
- Bed: Glowforge **279×495** (11×19.5 in), Aura 305×305, "generic 12×20" 305×508, user-defined.
- Layer colour map: cut `#FF0000` (LB 02), score `#0000FF` (LB 01), engrave-fill `#000000` (LB 00), registration/tool `#F36926` (LB T1, no output).
- Kerf per material: acrylic 3 mm **0.20**, plywood 3 mm **0.20** (0.15–0.30), Mylar/PETG 0.2 mm **0.10**, diode on card **0.06** [from LB example]; kerf compensation applied as outward offset of closed cut contours (or left to CAM — toggle).
- Min feature **1.0**; min part **6.0**; breathing room **1.0**; curve tolerance **0.05**.
- Tabs: width **0.5**, count per shape **2**, skip inner shapes **on**.

**Stencil presets**
- Material → min bridge: Mylar 0.19/0.25 **1.5**; PP sheet **2.0**; PETG laser **1.0**; 3 mm ply/acrylic **3.0** [convention].
- Pencil/marker offset: **0.25** (0.5 mm lead); 0.35 (0.7 mm); marker user-set.
- Frame margin **15**; registration marks: crosshair ⌀ **4**, at both ends of repeat, on `REG` layer.
- Auto-fix strategies: enlarge pattern (scale), widen under-gap, add bridge at narrowest point, merge small islands.
- Two-layer mode: overs / unders stencils sharing registration.

**CNC presets**
- Export: closed ribbon outlines (pocket/V-carve), open centrelines (engrave), heightmap PNG 16-bit (relief, mm/px given).
- V-bit angle **90°** (60°, 30°); report depth = w/(2·tan(θ/2)) for ribbon width w; stop-cut hint at under-crossings.
- Job size warning at 610×610 (VCarve Desktop).

**3D presets**
- Formats: **3MF** (unit=millimeter, metadata+preserve, MustPreserve part for document), STL, OBJ.
- Material → min wall / wire / detail / clearance: silver **0.8/1.0/0.3/0.3**; brass **0.8/1.0/0.35/0.3**; PA12 **0.7/0.8/0.2/0.5**; resin **0.5/0.6/0.3/0.3** [unverified].
- Casting shrink note **≈3 %** overall; ring ID unaffected.
- Ring sizing: ISO circumference ↔ ID = C/π; US d = 0.8128s + 11.63; UK letter→C = 40 + 1.25·n (A = 0 … Z = 25, half sizes 0.625).
- Watertightness check + outward normals before export.

**Textile presets**
- Aida count **14** (11/16/18) → stitch pitch 25.4/count; bold grid every **10**; centre arrows; legend; page overlap **2** rows.
- Knitting: gauge sts/rows per 10 cm (default aspect **4:5**); RS right-to-left.
- Beads: Delica 11/0 **1.6×1.3** [unverified]; peyote half-offset.
- Ink/Stitch: ribbon as two-rail satin, min width **1.5**.

---

## 12. Validation checks (pre-export)

1. **Islands / floating pieces** (stencil, laser cut-through): every face not connected to the frame via uncut material → error; offer bridge/merge/enlarge.
2. **Minimum bridge width** per material preset; report narrowest bridge and location.
3. **Minimum feature / breathing room** (laser ≥ 1 mm; plotter film ≥ bridge min; 3D walls per material).
4. **Minimum part size** (laser ≥ 6 mm) for any free-falling piece.
5. **Bed/mat fit** including kerf offset and registration marks; suggest tiling (CNC/print) or rotation.
6. **Open paths** on layers that require closure (cut, fill, kerf, tabs, V-carve, pocket); auto-close within tolerance (LightBurn-style) or flag.
7. **Self-intersections / duplicate segments** (Ponoko double lines; Vectric validator).
8. **Forbidden SVG constructs** for the chosen target (clip/mask/pattern/text/image/transform).
9. **Path count ≤ 5000** (Cricut) and node budget (≤ 3000 points suggested for bureaus); offer simplification tolerance.
10. **Units declared**: SVG mm + viewBox; DXF `$INSUNITS`; 3MF `unit`.
11. **Layer/colour map** matches target palette; no geometry on tool layers that must output.
12. **Pencil offset sanity**: offset < half of the smallest gap (otherwise holes vanish).
13. **3D mesh**: manifold, consistently oriented, outward normals, positive volume, min wall ≥ preset; ring ID matches size table.
14. **Textile**: chart dimensions in stitches and finished mm; symbol count ≤ legend capacity; pages overlap.
15. **Round-trip**: embedded model present, version tag present, checksum of geometry matches the rendered paths (warn if the SVG was edited externally).

---

## Sources fetched (primary unless noted)

- Cricut: 360009556313 (upload), 360009553213 (unsupported items), 360009504333 (mat size), 360009429814 (Print Then Cut) — help.cricut.com
- Silhouette America: freshdesk 35000276938 (import/export troubleshooting)
- LightBurn: 2.0/GetStarted/ColorsAndLayers, LayerColors.html, 2.0/Reference/SettingsPreferences, 2.0/Guides/Test-KerfOffset, 2.0/Reference/AddTabs — docs.lightburnsoftware.com
- Glowforge: 360034142453 (upload), 20546523910555 (saving SVG), 360033633394 (Inkscape gift tag), 21251502058267 (printable area) — support.glowforge.com
- Ponoko help: 4442594 (kerf), 4849326 (stencils), 2688741 (quality), 9375838 (DFM checks)
- Carbide 3D: carbide3d.com/carbidecreate; Vectric: vectric.com/products/vcarve-desktop; Easel: 35388639766163 (file import), 360012725894 (V-carving), 360012849233 (bits)
- 3MF Consortium core spec 1.4.0 (GitHub); Shapeways materials: silver, tin-brass, pa12; Materialise OnSite page
- Wikipedia: Ring size (ISO 8653 table), Aida cloth (secondary)
- Craft Yarn Council knit chart symbols; Ink/Stitch satin column docs
- Excalidraw: dev-docs export utilities; source `scene/export.ts`, `data/image.ts`, `data/encode.ts`; draw.io export-to-svg doc
- Inkscape wiki "Inkscape SVG vs. plain SVG"; Autodesk DXF HEADER group codes (2024)

Not reachable this session: Silhouette product pages (bot check), Formlabs design specs (404), Miyuki Delica specs (404), draw.io xml-in-png page (404), Fusion 360 insert-SVG help (JS-only), Sculpteo guidelines (404), PosteRazor (empty), Brother ScanNCut, xTool XCS, CarveWright.
