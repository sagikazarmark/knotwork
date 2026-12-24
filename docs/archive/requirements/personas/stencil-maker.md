# Persona interview: Réka — decorative painter and stencil maker

Reviewed: `overview.md` v0.1, `features.md` v0.1. Date: 2026-10-24.

## 1. Profile

Réka, 38, decorative painter, split between Hungary and the UK. I paint Celtic borders on walls, furniture, fabric and signage, and sell reusable Mylar stencils online (about 60% of income). Machines: Silhouette Cameo 4; a friend's Cricut Maker; hot knife on glass and swivel knife for what plotters refuse. Software: Inkscape only. Not a programmer. I think in millimetres and I am tired of fixing files.

## 2. Current workflow

1. **Design** (1–3 h): sketch, or trace a Bain/Meehan knot in Inkscape; one unit, cloned, for borders.
2. **Stroke to outline** (30 min): *Stroke to Path*, union. The over/under vanishes — a blob, not a weave.
3. **Bridges by hand** (1–3 h): every under-crossing needs a gap or pieces become islands. I difference out rectangles ≥ 1.5 mm (2 mm in 250 µm film). Miss one: a hole, or a piece falls out.
4. **Pencil offset** (15 min): *Inset* ~0.25 mm because a pencil traced through a window lands outside the line. I guess the value every time.
5. **Registration** (20 min): two 3 mm holes at fixed pitch. Mirrored repeats fail most — holes do not mirror; I notice on the wall.
6. **Export + cut**: Plain SVG in mm. Silhouette Studio and Design Space import at different sizes. Dense knots make the Cameo stutter on tight cusps; simplifying makes curves lumpy. Cricut refuses big files outright.
7. **Test cut**, fix the two torn bridges, cut for real.

A 400 mm border from a new knot is a full day; design is a quarter of it.

## 3. Reaction to the vision

What excites me: "never produces a wrong knot" plus "material rules built in". I do not care about Jones polynomials; I care that a 300 × 80 mm border in 190 µm film comes out with every bridge legal and every island found. If the first screen is a graph editor with vertex handles I close the tab. "Open-source Rust toolkit" says nothing about whether the SVG opens in Silhouette Studio. I would trade animation, 3D and the gallery server for one polished stencil mode.

## 4. Feature review

### Must-haves (top 10)

- **E3** — the whole reason to switch: mm bridges, islands, pencil offset, registration, material presets, two layers.
- **E1** — true mm everywhere; never pixels.
- **E4** — Silhouette/Cricut-safe SVG and DXF, LightBurn layer colours, kerf.
- **B6** — rulers, dimensions, snapping in mm.
- **B3** — translational repeat and mirroring that keep the weave valid.
- **A5** — border units with corner solutions; corners cost me hours.
- **C2** — ribbon width and under-gap in mm, not multiples of width.
- **B9** — templates; clients want a known pattern at a custom size.
- **E2** — true-scale print with tiling for A4/A3 proofs.
- **F1** — clean SVG grouped by layer, mm viewBox; PDF; DXF.

### Nice-to-haves

A13 image-to-knot (huge if real; sceptical), A10 "fill this shape", C6 stencil preview, B8 underlay, G2 share codes, E8 exact-length straps, B12 Hungarian UI, H2 CLI for batch re-export.

### Don't-cares

A8, D1–D4, C7, E5–E7, G4–G6, H3–H4, A11 zoomorphs (lovely, uncuttable).

### Objections

- "Milestones later": if stencil mode ships in year three I am still in Inkscape.
- Two-layer stencils are one bullet; they are a sub-product (§5).
- "Auto-fix suggestions" is vague. Fixes must *apply*; the file must *validate* red/green.
- Browser-first worries me on studio wifi; offline is mandatory.

## 5. Missing features and new ideas

- **Bridge rules per material**, including *length*: 125 µm ≥ 1.5 mm, 190 µm ≥ 1.8 mm, 250 µm ≥ 2 mm, 3 mm ply ≥ 4 mm; a 2 mm bridge 15 mm long still tears. Savable presets.
- **Minimum feature size per tool**: swivel knife/Cameo blade ~1 mm gaps, radius ≥ 0.5 mm; hot knife ~2 mm; laser 0.3 mm. Flag tighter cusps; offer rounding.
- **Island detection** that separates background islands from strand islands, as a clickable list.
- **Pencil offset** as a named per-job value (pencil 0.25 mm, fineliner ~0.4 mm, spray 0) applied at export, not baked in.
- **Layered stencils**: layer A = overs, B = unders, each with own bridges, shared registration, 0.5–1 mm overlap at junctions so no white hairline. Optional shading layer.
- **Registration** holes auto-mirrored with the repeat, plus a printable alignment strip.
- **Complexity budget**: path/node count pre-export; warn above 5,000 paths for Cricut; simplify by mm tolerance (0.05), not a slider.
- **Mat tiling**: split a 900 mm border into 305 mm sheets with numbered overlap tabs and matching registration.
- **Cut order**: inner windows before outer boundary, small before large.
- **Painted preview** on a coloured background, bridge marks included.
- **Density check**: given ribbon W and gap G at requested size, is it cuttable, and at what minimum size does it become legal?

## 6. Physical/technical constraints

- **Cricut Design Space** caps SVG uploads at 5,000 paths ("File Too Large") and imports SVG at original size, every vector as a cut line — verified, help.cricut.com article 360009556313. It rejects SVG/DXF containing clipping paths, pattern fills, editable text or linked images — verified, article 360009553213. So: no `<clipPath>`, no `<text>`, flat fills, plain groups.
- **LightBurn** imports .ai, .svg, .dxf, .pdf, .plt/.hpgl and cannot read embedded fonts — verified, docs.lightburnsoftware.com/2.2/GetStarted/CreatingAndImportingArtwork. Layer colours map to cut settings; cut/score/registration need distinct palette colours.
- **Mylar (BoPET/Melinex)**: valued for dimensional stability and tensile strength; common gauges 2–10 mil = 0.051–0.254 mm — verified, Wikipedia "BoPET". *Unverified, from experience:* suppliers sell 125/190/250 µm; I use 190 for walls, 125 for fabric.
- *Unverified, from memory:* Silhouette Studio **Basic cannot open SVG** (needs paid Designer Edition) but opens DXF — DXF matters more than you think. Cameo 4 and Maker cut ~305 mm wide; mats 305 × 305 and 305 × 610 mm. Some importers rescale Inkscape SVG on 72-vs-96 DPI assumptions — emit explicit `mm` width/height with matching viewBox.

## 7. Platform preferences

Desktop first (Windows in the studio, old Mac at home), offline required; web fine for showing clients; tablet for sketching only. Privacy: my patterns are my product — no cloud by default, no account to export. Collaboration: a share link for sign-off at most. Open-source is good; I would pay €30–60 once for a polished stencil module, never a subscription. English fine; Hungarian UI helps me teach assistants.

## 8. User stories

**As a stencil maker, I want to pick a material preset (190 µm Mylar) and have every bridge and gap validated so that nothing tears or falls out on the first cut.**
- Export disabled until zero validator errors; each error links to its location.
- Bridge width and max length come from the preset, editable.
- Changing preset re-validates without redrawing.

**As a painter, I want a two-layer over/under stencil set with shared registration so that the painted weave reads as real interlace.**
- Layers export as separate files with identical registration holes.
- Junction overlap configurable, default 0.75 mm.
- Preview shows the composite painted result.

**As a seller, I want to type 300 × 80 mm and get a border exactly that size with proper corners so that clients get what they ordered.**
- Exported bounding box equals the request ±0.1 mm.
- Corner solution automatic, overridable.
- Repeat count fits the length without stretching the unit.

**As a plotter user, I want export profiles for Silhouette, Cricut and LightBurn so that files open at the right size with no cleanup.**
- Cricut profile blocks export above 5,000 paths and offers simplification.
- No text, clipping paths or gradients in any cut export.
- Cut order inner-first.

## 9. Questions back to the team

1. Which milestone contains E3 — before or after the server?
2. Does island detection work on free-graph knots or only grids?
3. Is pencil offset an inset of windows or an outset of bridges? Can I see both?
4. DXF: R12 polylines or splines? My Silhouette only likes the former.
5. Who tests on a real Cameo and Maker, with which film?
6. Can I import my existing Inkscape stencils to reuse sizes and registration?

## 10. Five-line summary

Réka wants a stencil tool, not a knot encyclopaedia.
Must-haves: E3, E1, E4, B6, B3 — in mm, validated, offline.
Biggest gaps: per-material bridge/feature rules, layered over/under stencils with shared registration, complexity budget with mat tiling.
Exports must open unchanged in Silhouette Studio, Design Space and LightBurn.
Ship stencil mode early and she switches; ship it in year three and she stays in Inkscape.
