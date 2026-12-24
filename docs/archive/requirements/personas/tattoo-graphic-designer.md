# Persona review: Luca — tattoo artist and freelance graphic designer

Reviewed: `overview.md` v0.1, `features.md` v0.1. Written in Luca's voice; web-checked facts are cited in §6, guesses are flagged.

## 1. Profile

Luca, 29, Bologna. Six years tattooing, mostly Celtic/Nordic sleeves, armbands and back pieces; on the side, logos, album covers and merch with knotwork. Tools: Procreate on iPad Pro with Apple Pencil, Illustrator and Affinity Designer 2 on a MacBook, a Brother PJ-series thermal printer with stencil paper. Not a programmer; fluent in Bézier paths and layers, impatient with maths UI. I already draw knots by hand; I need to draw them *faster* and *rounder*, not to be told they are "valid".

## 2. Current workflow

1. Client brings a reference (Pinterest, Bain). I measure the limb: top/bottom circumference, length, where elbow/wrist fall. ~15 min.
2. Procreate: sketch the silhouette at 1:1 in mm, lay a dot grid by hand with Drawing Assist, draw walls, trace strands. Over/under by eye. 2–4 h for a band, 8–15 h for a back piece.
3. Zoomorphic heads drawn separately, merged in, necks fudged to match ribbon width. 1–2 h.
4. Armbands: draw flat, print, tape around the arm, find the seam 4 mm off, redraw the last cells. Repeat two or three times.
5. Stencil: flatten to one black line layer, export PNG, print on thermal paper at 1:1, mirror if needed. On skin, redraw where it drifts around the deltoid.
6. Merch/logos: redraw as vectors in Illustrator because Procreate gives me pixels. Another 2–3 h.

Where it goes wrong: closing bands seamlessly; ribbon width drifting on curves; over/under errors found late; no path from sketch to vectors; generators give me a rectangle of robotic plaits I have to destroy to make it look alive.

## 3. Reaction to the vision

The physical-output angle is right, and "free graph + grid" is what nobody has. But "can never produce a wrong knot" makes me nervous — I break alternation on purpose (a strand passing over twice to read as a spine). Fine as a default, not as a cage. Also, your "stencil" is a cut Mylar stencil for painters; mine is a line drawing on thermal transfer paper. Different artefact, different rules — E3 does not cover me. "Mobile later" is the biggest gap: my design life is on the iPad.

## 4. Feature review

### Must-haves (top 10)

- **A4** Free graph drawing with curved edges and relaxation — body parts are not grids.
- **A10** "Fill this shape" — only if strands follow the outline, not just a masked grid.
- **A11** Zoomorphic terminals — with *my own* heads, not just a glyph library.
- **A6** Free/non-alternating mode and per-crossing flip — hand-tweak over/under.
- **B8** Reference underlay and sketch import — I start from a sketch, always.
- **A3** Ring-wrapped (cylinder) lattice — seamless armbands; needs taper (see §5).
- **C2** Ribbon width, under-gap, cusp styles — organic rather than machine look.
- **F1** SVG grouped by strand/layer with mm viewBox; PNG at any DPI, transparent.
- **E2** Print at true scale with mirror-for-transfer.
- **B13** Touch and pen support — without this I never open it.

### Nice-to-haves

B5 undo/history, B3 live symmetry (shields, back pieces), A5 capsules/border repeat, C1 curve families, C3 bevel look (merch), C4 per-strand colour, C6 skeleton view (a clean centreline *is* my stencil), A13 silhouette → knot, B9 templates, G2 share code, B12 Italian UI, C7 animation (Instagram reels).

### Don't-cares

A8 invariants, D1–D4 education, E4–E7 laser/CNC/3D/textile, E8, H2 CLI, H3/H4, G4–G6 server features, I1–I3.

### Objections

- Grid-first mental model everywhere (B1, A2, G2). My knots start from a shape and a flow, not from p×q.
- E3 is for cutters; tattoo transfer needs a *line* export with a set weight, not bridges and islands.
- "Vector illustration is a non-goal" is fine only if the SVG is truly editable: separate paths per strand, no single giant compound path, no clipping-mask soup.
- Rust/Dioxus means nothing to me; a web app clumsy under Apple Pencil is worse than nothing.

## 5. Missing features and new ideas

- **Boundary-following shape fill.** Import an SVG outline (letterform, raven, shield); outer strands run parallel to the edge, interior density on a slider with optional gradient (dense at shoulder, open at wrist). Result is editable graph vertices, not a baked image.
- **Flow fields / deformation.** Warp a finished knot along a spline or envelope mesh (like Illustrator's envelope distort) keeping ribbon width roughly constant; cone preview of a band on a tapered limb.
- **Taper for bands.** Input top/bottom circumference and height; the tool solves cell count for a closed alternating seam and outputs a flat frustum pattern. "Fit to length" for straight borders too (E8 hints at this).
- **Variable ribbon width.** Per strand and along the strand (thin at terminals, fat mid-body), plus a "hand-drawn" slider: wobble, weight variation, cusps that overshoot slightly. Export centreline *and* filled outline so my own brush can do the texture.
- **Layer structure of exports.** Named groups `outline`, `fill`, `shading` (hatching at under-crossings), `stencil-line`, `guides`. Ideally a layered PSD, since Procreate's Gallery Import keeps PSD layers (§6).
- **Pressure/brush looks.** Not simulated brushes — just a width profile along the path.
- **iPad.** Pencil-aware PWA at minimum, native later; share-sheet export into Procreate.
- **My zoomorphs as terminals.** Import a head SVG, mark its neck port; the tool scales neck to ribbon width and warns on odd parity.
- **Thermal-transfer preset.** 300 dpi PNG, 1:1 mm, pure black, line weight in mm, mirror, auto-split along roll length.

## 6. Physical/technical constraints

- Studio thermal printers (Brother PJ series) are **direct thermal, 300 × 300 dpi, max printable width 208.6 mm, A4/Letter/Legal or continuous roll up to 2531.5 mm long** ([Brother PJ-773 specifications](https://support.brother.com/g/b/spec.aspx?c=us&lang=en&prod=pj773eus)). A 35 cm armband must run along the roll, not across; export must be 1:1 at 300 dpi with mm metadata.
- **Procreate's "Insert a file" accepts only PNG, JPEG and PSD; PSD layers survive only via Gallery Import; SVG is not importable** ([Procreate Handbook: Actions → Add](https://help.procreate.com/procreate/handbook/actions/actions-add)). SVG is useless on my iPad; high-DPI PNG and layered PSD matter.
- **Inkscape encodes layers as plain SVG `<g>` with `inkscape:groupmode="layer"` and `inkscape:label`; strip the namespace and they are ordinary groups** ([Inkscape wiki](https://wiki.inkscape.org/wiki/Inkscape_SVG_vs._plain_SVG)). Emit named groups with these attributes: Inkscape sees layers, Affinity/Illustrator see named groups. *Guess from experience:* Illustrator does not promote groups to layers; Affinity imports groups cleanly.
- *Unverified, from practice:* lines under ~0.25 mm transfer unreliably on thermal paper; I draw stencil lines at 0.3–0.5 mm. A 1 px hairline at 300 dpi is ~0.085 mm — too thin. Line weight must be settable in mm.

## 7. Platform preferences

iPad first for design, Mac for finishing. Web only if Safari + Pencil works and it installs as an offline PWA (studio Wi-Fi is bad). Privacy: client designs are confidential — local-first, nothing uploaded by default, no public-gallery opt-out traps. Collaboration: not real-time; a view-only expiring link for client approval would be useful. Pricing: €40–60 one-off or ~€5/month for a polished iPad app; open source builds trust but is not why I'd use it. Language: English fine; Italian UI and manual would help my apprentice.

## 8. User stories

1. **Tapered armband.** I enter top 31 cm, bottom 27 cm, height 6 cm and get a closed band. *Accept:* strands and alternation match across the seam; flat pattern exported 1:1 along the roll (≤ 208 mm wide); mirror toggle; cone preview.
2. **Fill a silhouette.** I import a raven SVG and fill it with knotwork. *Accept:* no strand crosses the outline; edge strands follow it; density slider; result editable in graph mode.
3. **My own zoomorph.** I import a wolf-head SVG as a terminal. *Accept:* neck width = ribbon width ± 5%; odd-parity warning; head stays a separate editable group in export.
4. **Layered export.** *Accept:* SVG with named groups `outline/fill/shading/stencil-line` and mm viewBox; PNG at 300 dpi 1:1; layered PSD or per-layer PNGs that Procreate Gallery Import shows as layers.
5. **Hand-tweak a crossing.** I flip one crossing for effect. *Accept:* tool warns but allows it; affected strand highlighted; validity indicator turns amber, not blocking.

## 9. Questions back to the team

- Is "fill this shape" boundary-following or a mask on a grid?
- iPad build, or at least Pencil pressure and palm rejection in the web app?
- Layered PSD export feasible? If not, per-layer PNG zip?
- Variable ribbon width: outline polygons or centreline + width profile?
- Can "stencil" split into cut-stencil (E3) and transfer-stencil (line export) presets?
- Licence on template/zoomorph glyphs for commercial tattoo and merch use?

## 10. Five-line summary

Luca wants a knot *drawing* tool, not a knot *validator*: shapes, flow and taper first, grids last.
Must-haves are free-graph editing, shape fill, zoomorphs with his own heads, hand-flippable crossings, sketch import, cylinder bands, and layered mm-accurate SVG/PNG.
The iPad gap and SVG-blind Procreate make high-DPI PNG and layered PSD as important as SVG.
Thermal transfer needs its own export preset (300 dpi, 1:1, mm line weight, roll-length splitting), distinct from cut-stencil mode.
He will adopt only if it is Pencil-friendly, local-first, and its output drops into Affinity/Illustrator/Procreate without cleanup.
