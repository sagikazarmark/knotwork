# Persona interview — Siobhán, textile pattern designer

Reviewed `overview.md` and `features.md` v0.1. In persona. **[verified]** = checked against the cited source; **[guess]** = my own working numbers.

## 1. Profile

Siobhán, 58, Galway. Sells PDF charts (Etsy and my own site): Celtic bookmarks and borders, samplers, Fair-Isle-style knitted bands, peyote bracelets. Two evening classes a week for the local ETB. Tools: PCStitch on a Windows laptop, WinStitch occasionally, LibreOffice Calc for knitting and bead charts, coloured pencils. I draw knots square-by-square from Sloss's pixel tiles. I don't care what language the tool is written in; I care that a chart I sell in 2026 still opens in 2032.

## 2. Current workflow

1. Sketch the knot on squared paper (Bain dots and breaklines). Half an hour.
2. Choose the cell size — usually 8 stitches per knot cell at 14-count, 6 for a bookmark — and pick a Sloss tile for each cell.
3. Paint the tiles stitch by stitch in PCStitch. Here it goes wrong: at 6–8 stitches per cell the under-gap is one stitch of background, and after forty cells I lose track of which strand is over. I have shipped a bookmark with a wrong crossing.
4. Add backstitch outlines. Following a 45° stair-step by hand across a 120×40 border takes an evening.
5. Export PDF. Symbols and legend are fine; I hand-fix page splits, overlaps and the page map.
6. Knitting: re-chart in Calc with cells 5 wide by 7 tall, redrawing by eye so the knot isn't squashed. Half the time it still is.
7. Beads: another Calc sheet with alternate columns offset half a cell. Diagonals on an offset grid cause most of my mistakes.

A 60×60 bookmark chart is a weekend; a four-border sampler is two to three weeks part-time. Perhaps 60% of that is mechanical translation, not design.

## 3. Reaction to the vision

Glad textile charts are named at all — most knot tools treat us as an afterthought. But E7 is one line at the bottom of a section about lasers and CNC, and reads like an export filter bolted onto a vector renderer. My work is the opposite: the knot *is* the stitch grid. Rasterise a Bézier ribbon down to 14-count and you get jaggies and lost crossings; the "never a wrong knot" guarantee quietly dies at the chart stage. It must hold in stitches, not just SVG.

The soundness pitch lands in one place: single-strand knots sell. Certify "one continuous strand" and I'll put it on the listing.

## 4. Feature review

### Must-haves (top 10)

- **E7** — but as a first-class *stitch-grid design mode*, not a post-render conversion.
- **A2** — rectangular grids with open/closed borders, L-shapes and frames; every bookmark and sampler border I make.
- **A5** — border units with proper corner solutions, repeated to a length. Corners are the hardest thing I draw.
- **B3** — translational repeat with live symmetry; borders must tile.
- **C2** — ribbon width and under-gap in *stitches* (integers), not mm.
- **C4** — colour per strand; two-colour, two-strand borders are my best sellers.
- **E1/E2** — finished size at a chosen count; multi-page PDF with overlap and page map.
- **F1** — vector PDF, PNG at set DPI, clean SVG.
- **A7** — strand count and a "single strand" badge.
- **B1** — tap a pivot to cycle crossing/break. Exactly how I think.

### Nice-to-haves

B9 templates (triquetra, plait, Solomon's knot for handouts); A9 single-strand repair; A3 polar grids for bead medallions; A12 key patterns; D2 printable dot grids for classes; C6 skeleton view; B11 large-UI/high-contrast; B13 tablet; G3 autosave.

### Don't-cares

A8, A11, A13, C7, E4, E5, E6, E8, G5, H3, H4, section I. Not my world.

### Objections

- Rasterising a curved ribbon to a grid is the wrong architecture; use a curated tile library per cell size with over/under baked in.
- Web-only is a non-starter in a hall with no Wi-Fi.
- A public gallery with "fork/remix" (G4) frightens me: my charts are my income. Private by default; no upload unless I click it.
- "Human-readable versioned format" is nice; *stable* is essential.

## 5. Missing features and new ideas

- **Stitch-grid parameters**: cell size 4/6/8/10/12 stitches; ribbon width 1–3; gap ≥ 1; tiles with correct 45° stair-step diagonals; "angular" vs "rounded" tile styles.
- **Chart conventions**: bold line every 10 stitches; centre arrows; numbering every 10; ~50 distinct black-and-white symbols that survive greyscale photocopying; colour+symbol, symbol-only and colour-only variants; legend with DMC/Anchor/Madeira codes, stitch counts and skein estimates; fabric table for 14, 16, 18 and 28/32-over-2 with finished size plus 3-inch margins; A4 and US Letter; one-row overlap on splits; cover thumbnail.
- **Backstitch generation**: outline along ribbon edges as a separate layer, one backstitch per cell diagonal, breaking correctly at under-crossings.
- **Knitting mode**: gauge input (sts and rows per 10 cm); cells drawn at true proportion (my DK swatches run about 5 wide to 7 tall **[guess]**); row numbers alternating right/left for flat, all right for in-the-round; flag floats longer than 5–7 stitches and more than two colours per row.
- **Bead mode**: peyote (columns offset half a bead), brick (peyote rotated 90°), loom/square (plain grid); bead aspect input (Delica 11/0 roughly 1.6 × 1.35 mm **[guess]**); even vs odd count; word chart ("3A, 2B, 1A…") because that's how peyote patterns are actually sold.
- **Ink/Stitch path**: one closed SVG path per colour region with cell size in mm, so Ink/Stitch's cross-stitch fill can take it. Don't write DST yourselves.
- **Mock-stitched preview** PNG for shop listings.

## 6. Physical/technical constraints

- Aida comes in 7, 10, 11, 12, 14, 16, 18 and 20 count; 10-count has 10 squares per inch **[verified: Wikipedia, "Aida cloth"]**. So at 14-count a stitch is 1.81 mm, an 8-stitch cell 14.5 mm, a 60-stitch bookmark 10.9 cm wide. A 1-stitch gap at 18-count is 1.4 mm — the edge of readability, which is why the chart must get it right.
- Knitting gauge is stitches *and* rows per inch or cm, and patterns expect a match within roughly 5% **[verified: Wikipedia, "Gauge (textile crafts)"]**. Rows are shorter than stitches are wide, so a square-grid knot comes out flattened unless the design grid is pre-stretched.
- Peyote may be even- or odd-count, flat, round or tubular **[verified: Wikipedia, "Peyote stitch"]**. Odd-count flat needs an awkward turn; tubular needs the repeat to divide the circumference exactly.
- Ink/Stitch writes DST, EXP, JEF, PES, VP3, XXX and more, has a cross-stitch fill, and prints a PDF view and threadlist **[verified: inkstitch.org/docs/file-formats]**. Clean SVG from Knotwork is enough; machine formats are solved elsewhere.

## 7. Platform preferences

Windows desktop first; iPad second for class; web only if it works offline (PWA) and saves to my own files. No account; nothing leaves my machine without an explicit export. Collaboration: emailing a PDF to a test-stitcher. Pricing: €30–60 one-off or open-source-with-donation; no subscriptions. English; German and French help sales; Irish would be lovely but isn't needed.

## 8. User stories

1. **Bookmark border.** I pick 14-count, cell 6, ribbon 2, gap 1, a 3×12-cell plait with closed ends; export PDF. *Accept:* 18×72 stitches; bold lines every 10; centre arrows; legend with DMC codes and counts; finished size 3.3 × 13.1 cm; strand count shown; no crossing ambiguous on a greyscale print.
2. **Two-colour strands.** I assign colour per strand on a two-strand frame. *Accept:* two legend symbols; swapping colours changes no over/under.
3. **Knitting band.** I set gauge 22 sts × 30 rows/10 cm on a square-grid design. *Accept:* cells drawn at gauge proportion; knot reads as round, not squashed; floats over 7 stitches flagged.
4. **Peyote bracelet.** I convert an 8-cell-wide border to even-count peyote. *Accept:* offset chart plus word chart; bead and row counts; tube variant warns if the repeat doesn't divide the circumference.
5. **Page splits.** A 140×200 sampler exports to A4. *Accept:* one-row/column overlap per page, page-map thumbnail, page numbers in reading order.

## 9. Questions back to the team

- Is the stitch grid a *model* with its own alternation proof, or a rasterised view of the vector ribbon?
- Who curates the tile library, and can I add my own?
- Which symbol fonts and thread palettes ship, under what licence?
- Can I turn off the server and gallery entirely?
- How many years will the document format be guaranteed to open?
- Is anyone on the team an actual stitcher?

## 10. Five-line summary

Treat the stitch chart as a first-class design surface, not an export.
Integer stitch units, curated tiles, and over/under that survives 18-count are the product for me.
Standard chart conventions (10-grid, symbols, legend, page splits) are table stakes.
Knitting needs gauge-true cells; beads need offset geometry and word charts.
Offline Windows/iPad, private by default, stable format, one-off price — then I'd switch.
