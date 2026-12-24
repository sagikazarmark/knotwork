# Persona interview — Tamás, wood carver (relief and chip carving)

Reviewed `overview.md` and `features.md` v0.1. Web-checked facts are marked **[verified]**; unchecked beliefs are **[guess]**.

## 1. Profile

- **Name:** Tamás, 54, Szentendre, Hungary. Ex-machinist; carving thirty years, selling twelve (three fairs a year, Etsy otherwise).
- **Work:** relief and chip carving in lime, oak, walnut: box lids, bread boards, signs, panels, triangular gussets, church-furniture repairs matching existing borders.
- **Tools:** Pfeil gouges 6/8/12 mm, 60° V-tool, chip and stab knives, dividers, pantograph, carbon paper, glue stick. A friend has a small CNC.
- **Computer:** Windows 11 laptop, Android phone, A4 Canon inkjet. Some Inkscape — can scale a PNG, cannot draw knots in it.
- **Skills:** read a Bain grid, count strands with a finger. Not a mathematician.
- **Goals:** faster layout of complex knots; borders at exact lengths; plates, gussets, box wrap-around; 1:1 sheets for carbon transfer.
- **Frustrations:** strand count wrong halfway; crossings too tight for the chisel; printers that silently scale to 97 %; English-only menus.

## 2. Current workflow

1. **Measure:** lid 180 × 120 mm, 12 mm margin → 156 × 96 mm field; pick a cell size that divides evenly (12 mm → 13 × 8). 10 min.
2. **Dot grid** on graph paper with dividers. 20–40 min; a 12-fold plate takes an afternoon.
3. **Breaks and strands** in pencil. 1–3 h. **Fails here:** three strands instead of one, or a stray loop in a corner; redraw a quarter of it.
4. **Ink** with a 0.5 mm fineliner.
5. **Transfer:** carbon paper and hard pencil, or glue-stick a printout face-down (must mirror). 15–30 min; long borders lose registration.
6. **Carve:** stop cuts at every under-crossing first, then ground, then round. Chip work is stabbed triangles.
7. **CNC (rare):** photo → Inkscape trace → SVG. Friend complains paths are open and not centrelines.

New lid: an evening to a day. Church repeat border: half a day just for corners and length.

## 3. Reaction to the vision

**Resonates:** "can never produce a wrong knot" plus a live strand count — that alone kills the redraw. mm everywhere. True-scale tiled printing (my A4 cannot do a 400 mm board). Stop-cut hints (E5) — no program has ever thought of that. Exact-length borders (E8) is my repair problem. `hu` in the localisation list — noticed.

**Doubt:** The list is enormous; hobby software dies trying to do laser, 3D, knitting and polynomials at once. My core: grid, breaks, live count, border-to-length, true-scale print. My workshop Wi-Fi is bad — the browser must not be the only real version. Invariants and PD codes mean nothing to me.

**Change:** First screen should ask "what are you making and how big, in mm", not "choose a lattice".

## 4. Feature review

### Must-haves (top 10)

1. **A2** — grid with breaklines and masks (L-shapes, frames, holes): this *is* Bain's method and my box lids.
2. **B1** — tap pivot to cycle crossing/break, drag to paint: must feel like pencil and eraser.
3. **B10** — live strand count, alternation OK, strand highlight: ends "wrong count halfway".
4. **E1** — mm everywhere, paper sizes, DPI.
5. **E2** — true-scale print, tiling with registration marks, PDF, **mirror-for-transfer**.
6. **A3** — polar and triangular lattices for plates and gussets; half-integer rings for rims.
7. **E8 + A5** — border units with corners fitted to an exact length: the church-repair case.
8. **C2** — ribbon width and under-gap **in mm**: 6 mm strand, 2–3 mm gap in lime, more in oak.
9. **E5** — V-carve centrelines, relief edges, stop-cut hints; printed ticks help by hand too.
10. **G3 + G1** — local files, autosave, human-readable format I can open in five years.

### Nice-to-haves

B3 live symmetry; C6 construction-sheet view (print my dot grid instead of drawing it); D2 worksheets for the club; B9 editable templates; B5 undo; F1/E4 mm SVG and DXF for the CNC friend; B12 Hungarian UI; A10 random fill; A12 spirals and key patterns.

### Don't-cares

A8, A11, A13, C7, D3, D4, E6, E7, G4–G6, H3, H4, B13.

### Objections

- Browser storage as default save (G3 web) — I will lose a day when the cache clears. Desktop files first.
- Under-gap only as a multiple of width — in wood the gap is set by the tool.
- Stencil bridge rules (E3) must not leak into my transfer print.
- Do not spend a year on mobile before the print dialog works.

## 5. Missing features and new ideas

1. **Tool-aware warnings.** I enter my tools (V-tool 60°/6 mm, gouge 8 mm, chip knife). Red marks when a gap is < 2.5 mm in lime or < 3.5 mm in oak [guess, own practice], a region is narrower than my smallest gouge, or a chip triangle has an inside angle under ~30°.
2. **Chip-carving mode.** Chip carving removes "small chips... usually in a triangular shape" from a flat surface **[verified: Wikipedia, Chip carving]**. Convert strands into rows of triangular chips; export stab and slice lines as separate layers. Nothing in the list does this.
3. **Fit-to-field wizard.** Outer size, margin, strand width → proposed cell counts with exact result ("13 × 8 at 12.0 mm = 156 × 96 mm"), ±0.5 mm.
4. **Wrap around a box.** Continuous border over four sides with closing corners; export as four strips with corner marks.
5. **Transfer-sheet preset.** 0.35 mm black lines (ISO 128 standard weight on A4 **[verified via ISO 216 article]**), no fills, optional mirror, stop-cut ticks, registration crosses, and a **100 mm scale bar** per page to catch printer scaling.
6. **Line = chisel.** Separate drawn line (0.35 mm) from ribbon (6 mm); option to print ribbon *edges only* — edges are what I cut.
7. **Depth annotations.** Per strand/region: "ground 3 mm", "under −1.5 mm". Low relief is normally under ½" (~12 mm) **[verified: Wikipedia, Relief carving]**, so 0.5 mm steps suffice.
8. **Odd cell counts** and non-square cells for borders that must be 13 units.

## 6. Physical / technical constraints

- **Timber:** lime is white, soft, nearly grainless, ~560 kg/m³ **[verified: Wikipedia, Tilia]** — 2 mm gaps are fine; oak wants wider gaps. Boards 18–30 mm; lids 12–15 mm.
- **Sizes:** boxes 120–250 mm; boards 250 × 400 mm; panels to 600 × 400 mm; plates 200–300 mm Ø; gussets with 150–250 mm legs.
- **Tools:** 60° × 6 mm V-tool; 6/8/12 mm gouges; chip knife at roughly 65° to the surface [guess, Barton's method from memory].
- **Transfer:** carbon paper is the standard medium **[verified: Wikipedia, Relief carving]**; glue-stick printouts need mirroring.
- **Printer:** A4 = 210 × 297 mm **[verified: ISO 216]**; printable ~200 × 287 mm [guess]; "fit to page" must be defeated. A3 at the copy shop. Lines under 0.25 mm vanish through carbon.
- **Formats:** PDF to print; PNG for Etsy; SVG in mm, closed paths, "centreline" and "edge" layers for a 90° V-bit; DXF as backup.

## 7. Platform preferences

- **Windows desktop, fully offline** — sawdust and bad Wi-Fi. Browser is for showing a customer, not designing.
- **Files on my disk**, autosave, readable without the program.
- **Privacy:** no public gallery by default; sharing opt-in per file. No collaboration needed.
- **Pricing:** open-source welcome; would pay 10–20 000 HUF (€25–50) once for a polished desktop build. No subscription.
- **Language:** Hungarian preferred; plain English acceptable ("break", "strand"), not "edge state".
- **Pen tablet** at the bench: nice, secondary.

## 8. User stories

**S1.** As a box maker, I want to enter my field size and strand width in mm, so that the grid fits exactly.
- Given 156 × 96 mm and 6 mm strands, ≥ 2 cell-count options shown with resulting size to 0.1 mm.
- Rulers in mm; changing the margin later rescales without losing breaks.

**S2.** As a carver, I want the strand count to update as I place breaks, so that I never finish a layout wrong.
- Count always visible, updates < 100 ms on a 20 × 20 grid.
- Hover highlights a whole strand; "make single strand" (A9) proposes a change I can accept or refuse.

**S3.** As a restorer, I want a border fitted to 743 mm with matching corners, so that it joins an existing rail.
- Enter length, corner type, strand width; last unit closes within ±0.5 mm; repeat count shown.
- Tiled A4 output with registration crosses and scale bar.

**S4.** As a hand carver, I want a transfer-sheet PDF, so that I can carbon-transfer at 1:1.
- Mirror toggle; line weight 0.25/0.35/0.5 mm; stop-cut ticks; edges-only option.
- 100 mm scale bar per page; tiles overlap 10 mm with crop marks.

## 9. Questions back to the team

1. Will under-gap be settable in mm per material, independent of width?
2. Can the construction sheet (dots + breaks) print alongside the finished lines?
3. How do you stop the browser or printer driver from scaling my PDF?
4. Do borders handle odd cell counts and non-square cells?
5. Is Hungarian UI a plan or a list item?
6. Is any triangular *chip* geometry planned, or is "triangular lattice" only layout?
7. What happens to my files when the format changes?

## 10. Five-line summary

Tamás carves knotwork into lime, oak and walnut and loses his design time to hand-drawn grids and wrong strand counts.
He needs a grid editor with live strand count, borders fitted to exact mm lengths, polar/triangular layouts, and true-scale mirrored tiled printing with a scale bar.
Gaps and line weights must be in mm and tied to his tools; stop-cut ticks and chip-carving geometry would be genuinely new.
He wants an offline Windows desktop app with local files, Hungarian UI if possible, open-source or a modest one-off price.
He will adopt it the first time a printed sheet transfers to a lid at exactly the right size with the right number of strands.
