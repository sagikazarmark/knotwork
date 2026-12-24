# Persona review: Dave, leatherworker (Scotland)

Reviewed against `overview.md` and `features.md` draft v0.1.

## 1. Profile

Dave, 46, sole trader near Perth. Hand-tools veg-tan leather: belts, journal covers, sporrans, guitar straps, bracelets, knife sheaths. About 40% of orders ask for Celtic work. Transfers via tracing film + stylus onto cased leather, then swivel knife, bevellers, backgrounders. xTool diode laser with LightBurn for engraving and scoring guide lines. Sketches in Procreate on iPad; opens Inkscape/Affinity on Windows about monthly and resents it. Not a programmer.

## 2. Current workflow

1. Customer gives waist size. Cut a 38 mm strap, ~1,100 mm. Buckle fold-over eats ~85 mm; billet end with 5–7 holes eats ~150 mm. Decorative run ~860 mm. (10 min)
2. Pick a border from my folder (Bain scans, own Procreate drawings). Repeat is, say, 50 mm. 860 / 50 = 17.2. I can't have 0.2 of a knot, so I stretch everything in Procreate (which also stretches line widths), fudge a spacer, or shorten the run. (30–60 min)
3. Print 1:1 across four A4 sheets, tape, overlay tracing film, trace with stylus. Printers default to "fit to page"; I've ruined a strap on a 97% print. (20 min, plus the odd wasted strap)
4. Case the leather, transfer through the film, swivel knife, bevel, background. (3–5 h)
5. Laser pieces: export PNG from Procreate, import to LightBurn, discover it's raster, redraw, fix layers. (45 min)

Where it goes wrong: non-integer repeats; drawn lines thinner than I can tool; journal-cover corners not meeting; "single endless strand" requests I can't prove; raster-to-laser conversion.

## 3. Reaction to the vision

"Never produce a wrong knot" — I'd not thought it mattered until a customer spotted an over/over on a wedding belt, so yes. "First-class output for the physical world" is why I kept reading. But the overview reads as written for stencil painters and laser people; leather tooling is one line (E8). I don't need 3D printing or invariants. I need lengths, widths and mirrored transfer sheets right every time. Do that and I'll use it weekly; otherwise I keep using Procreate and a ruler.

## 4. Feature review

### Must-haves (top 10)

- **E8** Belt/strap borders fitted to exact length with terminations — the whole product for me.
- **E2** True-scale print, A4 tiling with registration marks, mirror-for-transfer.
- **A5** Border units with corner solutions and repeat-along-a-path (sporran flaps are curved).
- **E1** Real-world mm everywhere; never pixels.
- **C2** Ribbon width and under-gap in mm — "strand 7 mm, gap 2 mm", not "0.3 of width".
- **A9** Single-strand tools with a visible "1 strand" confirmation to show a customer.
- **E4** Layered SVG for LightBurn (score/engrave/cut as colours), DXF fallback.
- **B6** Rulers, snapping, dimensions and a measure tool in mm.
- **F1** Clean SVG with mm viewBox that opens at the right size in LightBurn and Affinity.
- **B9** Template gallery with Bain's standard plaits and borders.

### Nice-to-haves

**C6** centreline view (laser scoring); **B13** pen/touch on iPad; **B8** underlay for old scans; **B3** live mirror; **A3** ring-wrapped for bracelets; **A10** random "surprise me" generation; **C5/G6** pattern packs; **H1** offline PWA; **A11** zoomorphic terminals.

### Don't-cares

A8, D3/D4, C7, E6, E7, A13, F2, G4/G5, H2/H3/H4.

### Objections

- A "provably closed" knot is often not what I want. A buckle-end motif terminates strands into a point or loop. Don't let the maths refuse me.
- Rectangular-grid thinking. Sporran flaps, sheaths and strap ends are curved or tapered. If the border can't follow an arbitrary outline, half my work is excluded.
- Too many curve families. Give me one that looks like Bain and one my swivel knife can cut. Hide the rest.
- Accounts and galleries: no. Commissions carry customers' names and dates.

## 5. Missing features and new ideas

1. **Fit-to-length wizard.** Inputs: length, width, exclusion zones (buckle fold 80–90 mm; hole zone 150 mm at 25 mm pitch), unit repeat. Output: integer repeat counts with per-repeat stretch (17 × 50.6 mm = +1.2%; 18 × 47.8 mm = −4.4%), tolerance default ±5%, or absorb the remainder in a spacer/terminal instead of stretching.
2. **Termination library.** Buckle-end motif, pointed billet-end, closed-loop end, strand-merge lead-in, and an "endless" mode that closes the border around the hole zone so it is genuinely one loop.
3. **Tooling constraints preset.** Minimum strand width (~6 mm), minimum gap between parallel cuts = bevel width (2–2.5 mm), minimum inside radius (~3 mm, guess). Warn on violation, like E3's island check. Render knife line + bevel (1.5–2.5 mm) so what I see is what I tool.
4. **Circumference fitting.** Wrist 170–190 mm plus 20–25 mm closure overlap, width 19–25 mm; motif count fitted, join hidden under the snap.
5. **Transfer sheet output.** Thin grey outline or centreline only, 100 mm scale bar per page, leather edge lines, mirror toggle, A4/Letter tiling with overlap marks, "print at 100%" in the PDF title.
6. **Border along an imported outline.** Load an SVG of a sporran flap or sheath; border follows it with corners resolved; margins in mm.
7. **Laser-specific export.** Hairline "score for swivel knife" layer separate from "engrave fill"; LightBurn colours; option to omit under-gaps on the score layer since I cut those by hand.
8. **My own pattern packs.** Border + unit length, width, tooling preset, notes; exportable as a folder.

## 6. Physical/technical constraints

- Formal belts are typically 28–32 mm wide, casual 35–42 mm (Wikipedia, "Belt (clothing)"). My standard is 38 mm, so the border band is ~28 mm after a 5 mm edge-crease margin each side.
- Only vegetable-tanned full-grain leather can be carved, and it must be cased first; swivel cuts go to roughly half the leather thickness, and the beveller advances about half its width per strike (Wikipedia, "Leather carving"). So minimum clean spacing between parallel lines is about one beveller foot — my 2–2.5 mm figure.
- The swivel knife blade is ground to ~30° on both sides and held perpendicular to the work (Wikipedia, "Swivel knife"). Below ~3 mm inside radius the grain tears in my hands — a guess.
- Laser: not verified online for this review. From my machine (guess): a low-power hairline score on 2.5–3 mm veg-tan guides the knife; engrave fills darken and slightly shrink the surface. Don't pretend to know my power/speed; give me clean layers.

## 7. Platform preferences

iPad in the workshop first (Safari + Apple Pencil), Windows desktop second. Must work offline — rural signal is poor. Files local; no login to open my own designs. Open source is a plus; I'd pay £20–40 one-off or donate, not a subscription. English UI; Gaelic template labels would be a nice gesture only. No collaboration beyond emailing a customer a PDF.

## 8. User stories

**US1 — Fitted belt border.** Enter 1,100 × 38 mm with buckle and hole exclusions; get a border with an integer repeat count and a buckle-end termination.
*Acceptance:* ≥2 repeat counts proposed within ±5% stretch; drawn length matches the decorative run within 0.5 mm; termination is editable.

**US2 — True-scale mirrored transfer.** Mirrored PDF tiled over A4 with a scale bar, for tracing through film.
*Acceptance:* printed 100 mm bar measures 100 ± 0.5 mm; pages overlap with registration marks; mirror is one toggle; no fills in transfer mode.

**US3 — Single-strand proof.** Know the border is one strand before I cut.
*Acceptance:* strand count live; one tap joins strands where possible, preserving alternation; printable "1 continuous strand" statement.

**US4 — Journal cover corners.** Frame for a 320 × 220 mm cover, 12 mm margin, resolved corners.
*Acceptance:* all four corners use the same corner capsule; strand count reported; resizing to 300 × 210 mm keeps corners intact.

**US5 — Laser-ready layers.** SVG whose layers open in LightBurn as separate cut settings.
*Acceptance:* imports at correct mm size; score and engrave layers are distinct colours; under-gaps omittable from the score layer.

## 9. Questions back to the team

1. Will borders follow a curved outline (sporran flap) in the first release, or rectangular only?
2. Can "always valid knot" be relaxed at terminations and spacers without breaking the rest?
3. Are tooling line widths a style, or a constraint that warns me?
4. Is offline on iPad Safari realistic with WASM and file saving, or do I lose work when the tab closes?
5. Who writes the Bain-style template library, and can I contribute patterns without learning Git?

## 10. Five-line summary

Dave wants lengths, widths and transfers to be right, not knot theory.
Fit-to-length borders with terminations (E8) are the make-or-break feature.
True-scale mirrored tiled PDFs (E2) replace his most error-prone step.
Tooling-width constraints and single-strand proof turn the maths into something he can sell.
iPad, offline, local files, one-off price; curved outlines decide whether half his work is in scope.
