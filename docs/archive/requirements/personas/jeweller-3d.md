# Persona interview — Ingrid, jewellery designer (resin print + lost-wax casting)

Reviewed: `overview.md` v0.1, `features.md` v0.1. In Ingrid's voice; guesses marked **[guess]**.

## 1. Profile

Ingrid, 31, Leipzig, self-employed since 2019. Designs knotwork rings, bangles, pendants and earrings; prints castable resin on a desktop MSLA printer, casts silver and bronze via a Pforzheim casting house, and sells STL/3MF files on Etsy and Cults. Tools: Blender (Celtic Knot add-on when desperate), Fusion 360 for shanks and bails, Rhino occasionally for repairs. Comfortable with mesh repair (Meshmixer, Chitubox), not a programmer, will run a CLI if the README is good.

## 2. Current workflow

1. Sketch knot on paper or Inkscape (30–60 min).
2. Blender: build a face grid, run the Celtic Knot add-on, then delete/merge faces by hand to fake breaklines (1–2 h, trial and error).
3. Curve → mesh with bevel profile, then Simple Deform → Bend 360° around the ring axis. Strands distort: wider outside, narrower inside, under-strands dip into the finger space (30–60 min).
4. Fusion 360: shank at exact inner diameter, import knotwork mesh, boolean union. Fails roughly one in three on self-intersecting crossings; repair in Meshmixer (1–3 h).
5. Measure strand widths in the slicer; anything under 0.8 mm means back to step 3. Scale 1.5 % for shrinkage **[my rule of thumb]**.
6. Export STL, print, cast.

A new design takes 1–2 days to first print; a size run (ISO 50–68) is another half day of repeated bend-and-boolean because nothing is parametric. Failures: strand width not preserved after wrapping; under-crossing gaps fuse in the print; strand count silently changes when I alter the repeat count; flipped normals rejected by the caster's upload check.

## 3. Reaction to the vision

The mathematical core matters to me for one thing: strand count. If the tool says a 10-repeat ring is one strand and an 11-repeat ring is two before I model anything, that alone is worth it. "Never a wrong knot" solves a problem I do not have; my problems are geometric and dimensional. "Fabricating for the physical world" sounds right, but 3D is one bullet (E6) in a list dominated by stencils and paper. I worry it will be a bent ribbon mesh — what I already have in Blender. If E6 means parametric solids with mm dimensions and manufacturing checks, I switch tomorrow.

## 4. Feature review

### Must-haves (top 10)

- **E6** — the whole reason I am here; must be solid modelling with exact dimensions.
- **A3** — ring-wrapped cylinder and torus identifications for rings and bangles; polar discs for pendants.
- **A2** — explicit breaklines, which Blender denies me.
- **A9** — join/single-loop repair is literally my "endless knot" marketing claim.
- **A7** — live strand count tied to repeat count around the ring.
- **B6** — real mm everywhere; "6 mm band" gives a 6 mm band.
- **C2** — ribbon width and under-gap in mm are my printability knobs.
- **F1** — STL/3MF/OBJ with correct units and manifold meshes.
- **H2** — CLI batch for 20 sizes without 20 clicks.
- **C1** — crossing-angle control; tight 30° crossings make slivers that do not cast.

### Nice-to-haves

A5 (repeat along a path for bangles), B3 (n-fold polar symmetry), B9, B10, A10 with single-strand constraint, C6 3D-lift preview, G1, B8 for tracing customer sketches, H3 if someone writes a Blender bridge.

### Don't-cares

E3, E4, E5, E7, E8, D1–D4, C7, A8, A11–A13, G4–G6, B13.

### Objections

- E6 bundles extrude, ring wrap, bail and Blender export into one line; each is weeks of work with mm-level constraints. Split it.
- Wrapping a flat ribbon onto a cylinder is not enough: the knot must live on the surface with the cross-section radial, width measured along the surface, inner diameter preserved after under-strands dip.
- WASM: a ring at 0.02 mm chord tolerance is several hundred thousand triangles. Will a browser tab survive?
- My designs are what I sell. Upload-by-default is a no.

## 5. Missing features and new ideas

1. **3D printability checker** with material presets, violations highlighted on the model. Default "castable resin → 925 silver, polished": strand ≥ 0.8 mm, gap ≥ 0.4 mm **[my margin over the 0.3 mm in §6]**, detail ≥ 0.3 mm.
2. **Ring size input** in ISO circumference, German diameter, US, UK; inner diameter is a hard constraint, never scaled. Shrinkage compensation (1–1.5 %) as an explicit, warned option.
3. **Size-run generator**: one design → ISO 48–72 or US 4–13 in ½ steps. Mode (a) keep strand width and gap, recompute integer repeat count and report strand count; mode (b) scale pattern. Filename template `{design}_{system}{size}.3mf`.
4. **Cross-section library**: half-round, D, flat, rounded rectangle; width × height in mm; over/under height offset; fillet ≥ 0.1 mm. Solid backing shank (≥ 0.8 mm) versus openwork.
5. **Pendant/bail/earring generator**: backing disc or outline, fixed-loop or tube bail with opening ≥ 3.5 mm for chain, earring hole 0.9–1.0 mm, fused on the strand centreline.
6. **Mesh export quality**: single boolean-unioned watertight solid (or per-strand bodies); outward normals; chord tolerance 0.01–0.05 mm; 3MF with mm `unit` and Designer/Copyright/LicenseTerms metadata; OBJ with stated mm scale.
7. **Curve export**: 3D centrelines and ribbon edges as Bézier/NURBS — a Blender add-on reading your document, plus IGES/STEP for Rhino. OBJ polylines are not good enough.
8. **Volume/weight estimate** in mm³ and grams (silver 10.4 g/cm³, bronze ~8.8) for quoting.
9. **Torus wrap for bangles**, inner diameter 60–70 mm **[guess]**, oval option.
10. **Decimal comma** in numeric fields.

## 6. Physical/technical constraints (web-verified)

- ISO 8653:2016 sizes by inner circumference in mm; Germany by inner diameter; ISO 54 ≈ 17.2 mm ID; US whole sizes step 0.81 mm diameter; UK letters step 1.25 mm circumference. ([Wikipedia, Ring size](https://en.wikipedia.org/wiki/Ring_size))
- Cast 925 silver at Shapeways: wall 0.6 mm natural / 0.8 mm polished; wires 0.8 mm supported / 1.0 mm unsupported; embossed detail 0.3 mm; clearance 0.3 mm; shrinkage ~1–1.5 %, ~3 % after polishing, yet ring ID stays within ±0.05–0.10 mm. ([Shapeways Silver 925](https://www.shapeways.com/materials/silver))
- 3MF Core 1.4.0: ZIP/OPC + XML; `unit` defaults to millimeter; "model" meshes MUST have manifold edges, consistent orientation, outward normals; metadata includes Designer, Copyright, LicenseTerms. ([3MF core spec](https://github.com/3MFConsortium/spec_core/blob/master/3MF%20Core%20Specification.md))
- My printer: ~50 µm XY pixel, 25–50 µm layers **[typical desktop MSLA; guess]**.

## 7. Platform preferences

Desktop first (Windows workstation, sometimes a Mac laptop). Offline mandatory: bad workshop Wi-Fi, and files are my IP. No account or cloud unless opt-in. Integrated GPU must suffice for 3D preview. Open-source builds trust; I would pay €40–80 one-time for a polished build or Blender bridge, never a subscription. English UI fine, German nice; mm and decimal comma are not optional.

## 8. User stories

1. **Size run.** Strand 1.0 mm, gap 0.5 mm, band 6 mm, ISO 50–66 in 2 mm steps. *Accept:* nine 3MF files, ID within ±0.02 mm of the ISO table, strand width ±0.05 mm, all meshes manifold, strand count reported per size.
2. **Endless strand.** *Accept:* editor shows "1 strand" live; if a repeat change makes it 2, one-click repair (A9) offers the nearest single-strand variant and shows the diff.
3. **Pendant with bail.** 22 mm disc, tube bail 4 mm opening. *Accept:* one watertight solid, bail fused on the centreline, silver preset check passes.
4. **Hand-off to Blender.** *Accept:* Bézier curves import at 1 unit = 1 mm with no rescaling; SVG re-import round-trips the document.
5. **Customer width.** 6 mm → 8 mm band. *Accept:* one field changes; ID and strand width unchanged; warning if gaps fall below preset.

## 9. Questions back to the team

- Is E6 real solid modelling (boolean, fillets) or a displaced ribbon?
- Strand width on a curved surface: measured along the surface or in projection?
- What happens to inner diameter when under-strands dip inward?
- Which curve format for Blender/Rhino, concretely?
- Are printability presets editable files I can share with my caster?
- WASM memory for 500k-triangle meshes: tested?
- Licence: may I sell meshes made with the tool without attribution?

## 10. Five-line summary

Ingrid wants exact parametric knots on cylinders, tori and discs, in mm, with printable widths and gaps.
Strand count is her one real win from the "provably correct" core; the rest of her pain is geometry.
E6 must split into ring sizing, cross-sections, bails, size runs, manifold export and curve hand-off.
Desktop, offline, open-source or one-time payment, decimal comma, no cloud by default.
If the 3D output is just a bent ribbon, she stays with Blender and the pain she already knows.
