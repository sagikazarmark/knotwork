# Algorithmic and academic approaches to computer-generated Celtic knotwork

*Research notes, compiled 2026-10-24. Every claim below was checked against a primary source that could actually be fetched (PDF, publisher metadata, author site, or repository). Where a source could not be reached, the claim is tagged **(unverified)**. DOIs were resolved via doi.org / Crossref; two DOIs supplied in the brief turned out to be wrong and are corrected below.*

---

## 0. Two corrections to the brief

1. **"Computer Generated Celtic Design" (EGSR 2003) is by Matthew Kaplan and Elaine Cohen, University of Utah — not Craig S. Kaplan.** The Eurographics Digital Library record (https://doi.org/10.2312/EGWR/EGWR03/009-019) lists "Kaplan, Matthew; Cohen, Elaine". Craig Kaplan's publication list (https://cs.uwaterloo.ca/~csk/publications/) contains no 2003 Celtic paper, and his 2002 PhD thesis *Computer Graphics and Geometric Ornamental Design* (https://cs.uwaterloo.ca/~csk/other/phd/) has chapters only on Islamic star patterns and Escherization — no Celtic chapter. The URL `cs.uwaterloo.ca/~csk/other/celtic/` returns 404. Craig Kaplan's only tangential Celtic mention is Inglis & Kaplan's circle-pattern work ("rose windows, Celtic knots and spirals") in his abstracts.
2. **Glassner's DOIs.** `10.1109/38.788805` is a 404. Crossref gives: Part 1 = **10.1109/38.788804** (vol. 19 no. 5, pp. 78–84, Sept/Oct 1999); Part 2 = **10.1109/38.799751** (vol. 19 no. 6, pp. 82–86, Nov/Dec 1999); Part 3 = **10.1109/MCG.2000.6111418** (vol. 20 no. 1, pp. 70–75, Jan/Feb 2000). Glassner hosts the PDFs himself at https://glassner.com/homepage/research/ieee-cga-columns/ (IEEE permitted).

---

## 1. Peter R. Cromwell — "Celtic knotwork: mathematical art" (1993)

- **Citation:** *The Mathematical Intelligencer* 15(1):36–47, Dec 1993. DOI 10.1007/BF03025256 (resolves; Crossref-verified). Reprinted as ch. 27 of *Mathematical Conversations* (Springer 2001, pp. 302–314, DOI 10.1007/978-1-4613-0195-0_27).
- **Access:** Springer page is behind a JS challenge; I could not read the full text. The summary below is reconstructed from how the paper is cited by Fisher & Mellor (2004), Antonsen & Taalman (2021), Seaton (2026) and Browne (1998) — all of whom I did read.
- **Core representation:** the classical *plaitwork panel* — a rectangular grid of diagonal strands bouncing off the border — with "breaks" that remove a crossing and reconnect the four ends. Cromwell treats the resulting interlacing as a **two-sided frieze** (the strands live slightly above and below the page), and uses the two-sided frieze groups (31 of them, labelled p∗∗∗ with a/m/2/2′/2̃ symbols) rather than the 7 one-sided frieze groups.
- **Main results (as reported by Seaton 2026, arXiv:2602.00178):** because strands cross at an angle, a knotwork frieze cannot have mirror symmetry *across the frieze plane*, eliminating the 7 "p∗∗m" groups; the strict alternation of crossings rules out 14 more; Cromwell exhibits examples (from the Book of Kells, stonework, and his own) for the remaining **10** two-sided frieze types. Fisher & Mellor also credit him with the observation that a rectangular panel must have an even number of horizontal strings to close up (a p×q panel has 2p strings).
- **Over/under:** fixed by alternation; symmetry analysis is about which isometries preserve the alternating structure.
- **Rendering:** hand drawings; no software.
- **Later related work by Cromwell (Crossref-verified):**
  - "The distribution of knot types in Celtic interlaced ornament", *J. Math. and the Arts* 2(2):61–68, 2008, DOI 10.1080/17513470802105246. Abstract (OpenAlex): statistical analysis of which topological knot types appear in small plaitwork-derived interlace; identification computer-assisted; distribution highly skewed, a few types very common, most never occur.
  - "The henomeric types of 2-sided patterns in the plane", *Geom. Dedicata* 2008, DOI 10.1007/s10711-008-9287-4 (two-sided pattern classification; cites the 1993 paper).
  - *Knots and Links*, CUP 2004 (textbook; chapter on knot diagrams).

---

## 2. Christian Mercat — graph → knot ("Les entrelacs des enluminures celtes") and entrelacs.net

- **Citation:** C. Mercat, "Les entrelacs des enluminures celtes", *Dossier Pour la Science* no. 15 (Kaplan & Cohen 2003 cite it as 1997; Akleman et al. 2009 cite it as January 2001 — the year is **(unverified)**; Mercat's site links to the Pour la Science article page). Tutorial: http://www.entrelacs.net (English, French, German, Italian, Spanish, Portuguese, Hebrew). Also: Mercat & Artigue, "Art and Mathematics: Knots and Links", Klein vignette, 2022, https://blog.kleinproject.org/art-and-mathematics-knots-and-links/.
- **Core representation:** **any planar graph** (multigraphs, loops allowed). "Each graph on the plane codes a knot or a link… The planar graph (with signed edges) associated with a regular projection of a link is called its Tait graph." The knot is the **medial graph** of the planar graph: one crossing at the midpoint of every edge.
- **Algorithm (The-basics page):**
  1. Put a crossing at the midpoint of each edge (drawn neatly so each thread end points unambiguously).
  2. Connect thread ends: treat the graph as a **maze — every edge is a wall with a door in the middle**. Follow a thread end in its direction, keep one hand on the wall, turn the corner at the vertex, and connect to the thread pointing back at you at the next door. This is deterministic ("TINA — there is no alternative").
  3. Decide over/under with a local guide: align the edge with your view; the thread coming from your left (say) goes over. Because this rule is purely local (per edge) it is automatically consistent and alternating — Mercat explicitly warns that "follow one strand and alternate" fails on large designs.
  4. Inflate the thread into a ribbon ("the thread is the yellow line down the middle of the road; draw both kerbs; underline the bridges first").
- **Walls / breaklines (Walls page):** there are three (really four) edge types: a normal edge (crossing), a **slashed** edge (threads bounce back *across* the edge — the door is split), a **thickened** edge (threads bounce back *along* the edge — the door is closed), and a **dotted** edge (crossing with over/under inverted). On the graph, "closing a door amounts to identifying the two end points while slashing an edge is equivalent to simply discarding that edge" — i.e. walls are exactly **edge contraction and edge deletion** of the Tait graph (Extraction page). Encapsulation uses the dual graph to box a motif; "entanglements" (Steven Abbott's page) explain how thread ends can be made to emerge in pairs for zoomorphic designs.
- **Extraction (inverse problem):** checkerboard-colour the regions of an existing knot (exterior black), put a vertex in each white region, an edge across each crossing → recovers the Tait graph.
- **Rendering:** hand-drawn; Mercat's own current browser editor (http://www.entrelacs.net/entrelacs-edit.html, French UI) is a planar-graph editor with force relaxation; "each edge codes a crossing at its midpoint and carries two control points (one per end) defining each strand — a simple-degree Bézier curve, initial tangent at 30°–60° to the edge"; right-click a crossing to flip over/under; computes invariants, exports to SageMath and SVG.
- **Implementations he endorses:** Steven Abbott's *Knots3D* (Windows, VB; https://www.stevenabbott.co.uk/Knots/knots.html — "the secret is in the method devised by Christian Mercat"; AutoGrid templates, rings/bracelets; exports VRML/VRML2, POV, OBJ, DXF, DXF-2D, STL, EMF/WMF, height map, XYZ for CarveWright), *KnotsBag* (hypatiasoft.fr), plus KnotPlot and KnotScape. Kaplan & Cohen also list Guionnet's "Les noeuds celtiques". No Inkscape extension was found **(unverified)**.
- **Limitations:** by hand, smoothing is the artist's job; the midpoint-crossing-plus-45° construction produces kinks on irregular graphs (this is exactly the problem Kaplan & Cohen attack).

---

## 3. Andrew Glassner — "Celtic Knotwork" Parts 1–3, IEEE CG&A (1999–2000)

Full PDFs read from glassner.com (see §0 for DOIs).

### Part 1 (19(5):78–84, Sept/Oct 1999) — Iain Bain's three-grid method, programmed
- **Representation:** *primary grid* (x×y cells of dots), *secondary grid* (dot at each cell centre), *tertiary grid* = the 2x×2y lattice formed by both. Breaklines join horizontally/vertically adjacent dots of the **same** grid (primary–primary or secondary–secondary), may not cross, and are added automatically around the perimeter.
- **Data structure:** a 2x×2y array of tertiary *cells*. Each cell stores a breakline identifier (none / right / down / both — so one breakline is written into two cells), a visited flag, a `bandnumber`, and an 8-bit `edgecode` (bitmask of the 4 corners + 4 side midpoints the skeleton touches; e.g. lower-left→right side = 00010010b = 18).
- **Skeleton algorithm:** scan cells; the default diagonal alternates direction per cell (checkerboard); Fig. 10 lists the default diagonal plus the eight re-routings forced by 0, 1 or 2 breaklines touching the cell (never more than two since breaklines can't cross). Then **band labelling**: repeatedly pick an unvisited cell and recursively follow the edgecode to neighbours, marking visited and stamping `bandnumber` → yields the number of components ("up to xy bands; minimum 1"). Bain's rule: relatively-prime x,y ⇒ one band.
- **Over/under:** a **parity rule, no tracing**: "On even rows, bands running north-east overlap in the lower left and underlap in the upper right; bands running north-west overlap in the upper left and underlap in the lower right. On odd rows it's reversed." Applies to diagonal–side pieces too — decides whether to draw into the corner (over) or stop short (under).
- **Rendering:** four cell types — bar, corner, diagonal, elbow — each parameterised by band width *w*. Overlaps drawn via a "foot" polygon. Elbows are **cubic Béziers**; he tabulates five hand-tuned (B,C) control-point pairs on a 32×32 cell for different band thicknesses and interpolates (Table 1), plus "short arc" (elbow–elbow across an edge) and "long arc" (elbow+bar, spanning two cells) curve tables. Output is PostScript; 1,500 lines of Visual Basic.
- **User controls:** grid size, draw/erase breaklines, overlap gap size, band thickness, save/recall.
- **Limitations (his own):** output is a *sketch* for hand drawing; "boxy" look; rectangular grids only.

### Part 2 (19(6):82–86, Nov/Dec 1999) — Truchet tiles, snakes, non-square grids
- Each grid square is a tile: an **X-tile** (crossing) or a **T-tile** (two quarter-circles, named for Truchet, placeable two ways). Replacing an X by a T "either preserves the band count or bumps it up by one".
- **Arrowhead rule** for predicting the component count without re-tracing: direct the skeleton (think water flow); at an X, joining arrowhead-to-arrowhead keeps one band, arrowhead-to-tail splits it. (A local parity test — equivalent to the "same component or not" question used later by Wackrill 2006.)
- **Snakes:** replace all X-tiles with T-tiles while maintaining one band → a completely unwoven single curve.
- Publishes a **jigsaw tile set** (X-tiles, corners, two families of T-tiles) with edge markings that force a consistent weave; notes that tiling can dead-end and require backtracking.
- **Non-square nets:** keep four-sided cells but curve them (triangular net, circular nets). A *Circular Knot Assistant* builds knots from Bézier "circles" (quarter-arc with control offset s = 0.543474, max error < 0.005) with cut/delete/blend tools and automatic overlapping.

### Part 3 (20(1):70–75, Jan/Feb 2000) — 3D
- Lifts bands out of the plane at overlaps using a custom blend u(x,n) built from s(x) = −2x³+3x² with an exponent parameter (n = 3.5 used); exports centreline Béziers to 3ds Max for lofting into ribbons/tubes.
- **Knotwork on polyhedra:** tile the *net* of a tetrahedron / cube / cuboctahedron with four-sided cells, weave, then fold; X→T replacements reduce band count to one; projects the cube design onto a sphere; cylinders and tori by identifying net edges. "Celtic tubework": ropes following polyhedron *edges*, over/under rendered as "through/around" or by splitting/twisting paired tubes.
- Credits Mercat and Abbott's implementation in the Further Reading box.

---

## 4. Matthew Kaplan & Elaine Cohen — "Computer Generated Celtic Design" (EGSR 2003)

- **Citation:** Eurographics Symposium on Rendering 2003, pp. 9–19. DOI 10.2312/EGWR/EGWR03/009-019. PDF (12 MB) read in full from diglib.eg.org.
- **Claimed contributions:** "allowing the creation of all possible Celtic knots based on planar graphs (rather than just a limited subset based on grids)"; automatic thread orientation around any configuration of breakpoints or graph angles; images interwoven/attached to knots; smoothing; encapsulation and background templates; knots on 2-manifold meshes; fabrication.
- **Core representation:** **planar graph drawn as strokes**; junctions auto-created at stroke endpoints (nearby endpoints merged), each junction stores the counterclockwise order of incident strokes. Helper generators for rectangular/hexagonal grids and circular patterns.
- **"The Mercat algorithm (Alg. 1)"** as they state it: (1) define a planar graph; (2) put a crossing at each edge midpoint; (3) compute threads by connecting crossings; (4) inflate; (5) compute overlap order and offset heights.
- **Thread construction (§3.2–3.3):** at each stroke midpoint define four **nodes** = midpoint + one of four direction vectors at ±45° to the stroke, labelled left/right consistently from either end. Threads are circular linked lists of nodes. Successor rule: from node CurN on stroke CurS, find junction J in CurN's direction; AdjS = next **clockwise** stroke round J if CurN is "left", else next counterclockwise; AdjN = the node of **opposite** handedness on AdjS pointing away from J. Mark nodes used in left/right pairs; repeat until none unused.
- **Curves:** they reject plain B-splines ("convex-hull property… do not correctly orient the threads") and interpolating splines (undulations); because each node has position *and* direction they use **cubic Hermite segments** between consecutive nodes. Smoothing: (a) heuristic tangent magnitude `Magnitude = 1 + UserScale × Dist × Angle` (Dist = node distance/12.5, Angle = stroke angle/4, UserScale 5–15); (b) blend tangent direction toward the chord between neighbouring nodes, damped by (NextDir·CurDir+1)/2 near corners; (c) **Schoenberg variation-diminishing**: sample the Hermite curve at interval 0.125/0.25/0.5 and use samples as a B-spline control polygon — interval trades correctness for smoothness.
- **Inflation:** offset ±w along curve normal; self-overlaps on tight curves detected and culled; optional corner **sharpening** near breakpoints (pull the outer offset curve's median toward the junction).
- **Over/under (§3.5):** z-offset 1/0 alternating between consecutive nodes along each thread list, recursing into intersecting threads with the opposite value; linearly interpolated as z; images (see below) can flip it, which is why it's computed after curve construction.
- **Breakpoints (§3.6):** two types on a stroke. **Type 1** — nodes on this stroke may not be added; when the walk lands on it, it "applies itself again using the same orientation", i.e. continues along the stroke to its far junction and takes the next stroke there (the thread segment "is roughly doubled"). The thread therefore runs **along** the stroke on one side: this is Mercat's *thickened* wall = edge **contraction**. **Type 2** — the stroke "is ignored as a graph element"; the walk "crosses the stroke edge and uses the next adjacent stroke", i.e. the thread turns past the stub and crosses the stroke's line: Mercat's *slashed* wall = edge **deletion** (bounce **across**). (An earlier version of this note had the across/along glosses the other way round; corrected 2026-10-24 after re-reading §3.6 — see `literature-supplement.md` §0.) Their fix for the ugly curves prior systems produced: **meta points** auto-inserted into the control set — Type 1: position = midpoint ± stroke normal, direction = stroke tangent (guide point beside the stroke, thread parallel to it); Type 2: position = midpoint ± stroke tangent, direction = stroke normal (guide point on the stroke's line toward each end, thread perpendicular to it); offset distance user-tunable, scales linearly with stroke length.
- **Images (§4):** *terminus* joints (threads end on an image — must be added in pairs, an even number of segments apart, to keep alternation), *spines* (thread–spine intersection flips overlap), *forces* (force a flip and bend the inflation normal to match the image feature). This is the computational version of zoomorphic interlace.
- **Encapsulation (§5):** capsules = saved graph+style+image files that can be rotated/mirrored/snapped; edge strokes merged when adjacent. Template builder for the thick colour bands between knot panels.
- **3D (§6):** apply the same walk on any 2-manifold mesh; offsets along mesh normals; tubes along Hermite curves; exported to CAD and rapid-prototyped.
- **Display styles:** OpenGL triangle strips + outline; "stop the under-strand before the over-strand"; border-as-thread style.
- **Results/limits:** interactive except up to 15 s for complex graphs; "reasonable results automatically 99% of the time"; could not reproduce designs where images interweave with each other. Reproduced the Lindisfarne carpet-page topology and Book of Kells letters.
- **Code:** none released (Utah system).
- **Related-work map they give:** G. Bain 1951; I. Bain "1966" tri-grid (*sic* — that is the paper's own citation; Iain Bain's *Celtic Knotwork* was first published in 1986); Meehan; Mercat 1997 (manual rules for arbitrary graphs); Mercat's and Sloss's programs ("connecting images of thread crossings… a simple form of grid knot"); Glassner 1999–2000; Abbott's Knots3D and Guionnet (Mercat technique); Browne 1998; Scharein's KnotPlot (not applicable because it re-embeds the knot).

---

## 5. Gwen Fisher & Blake Mellor — "On the Topology of Celtic Knot Designs" (Bridges 2004)

- **Citation:** *Bridges: Mathematical Connections in Art, Music, and Science* 2004, pp. 37–44. https://archive.bridgesmathart.org/2004/bridges2004-37.html (PDF read).
- **Representation:** plaitwork panel on a p×q square grid: inscribe a diamond in each square, insert a crossing where two diamonds meet (vertical meeting ⇒ BL–TR strand on top; horizontal ⇒ TL–BR on top), erase the grid, thicken. Breaks = erase a crossing and rejoin "top to top and bottom to bottom, or right to right and left to left". They analyse only *unbroken* plaits: "we have not even begun to analyze the effects of 'breaking'".
- **Method:** each design is a **permutation** of strands; components = cycles of the permutation.
- **Theorems:** (1) a p×q panel has **gcd(p,q)** components (also proved by the "ant travelling 2pj = 2qk" argument); (2) a p×q circular border (panel bent into a ring; p may be a half-integer) has **gcd(2p,q)** components — e.g. 1×3 is the trefoil, 1.5×3 the Borromean rings; (3) a p×q rectangular frame of width n has **2·gcd(|p−q|,n)** components for integer n, **gcd(|p−q|,2n)** for half-integer n (requires 2n < min(p,q)); (4) an L-shape of width n has **gcd(|p−q|,n)**.
- **Takeaway for a generator:** the component count of an unbroken plait is closed-form; once breaks are added you must trace (union-find) — or use the local rules of Glassner Part 2 / Wackrill 2006.

---

## 6. Other verified academic work (and the leads that did not check out)

- **Drewes & Klempien-Hinrichs, "Picking Knots from Trees — The Syntactic Structure of Celtic Knotwork"**, LNCS *Theory and Application of Diagrams* 2000, pp. 89–104, DOI 10.1007/3-540-44590-0_12 (Crossref/OpenAlex-verified; full text not read). This is the real "grammar" paper: knotwork generated by **tree-based collage grammars**. Follow-up: **Klempien-Hinrichs & von Totth, "Generation of Celtic Key Patterns with Tree-based Collage Grammars"**, ECEASST vol. 26 (2010), DOI 10.14279/tuj.eceasst.26.356 — abstract: regulation mechanisms "to ensure that only consistent key patterns are generated are compared with the mechanisms used in a previous study for knotwork." (Key patterns ≠ knotwork; CelticGraph cites this one.)
- **Gross & Tucker, "A Celtic Framework for Knots and Links"**, *Discrete & Computational Geometry* 46(1):86–99, 2011 (DOI 10.1007/s00454-010-9257-0, Crossref-verified). Semantic Scholar's auto-TLDR: "A variant of a method used by modern graphic artists to design… Celtic knots, part of a larger family called 'mirror curves', is described; it is easily proved that every such design specifies an alternating projection of a link." Full text not accessible **(details unverified)**. Antonsen & Taalman say Gross & Tucker "investigated knot polynomials of Celtic knots".
- **Antonsen & Taalman, "Categorizing Celtic Knot Designs"**, Bridges 2021 pp. 87–94 (PDF read). Grid of 2m×2n points: primary (even,even), secondary (odd,odd), and **pivot points** (parity-mixed) where breaks live; *type-0* breaks join primary dots, *type-1* join secondary dots; boundary pivots all type-0 (closed designs). Strands are **mirror curves**: shoot a billiard ball at 45° and bounce off breaks. Enumerate designs up to dihedral symmetry with Burnside (3×2 type-1: 2⁷ = 128 designs → **48** classes, (2⁴+2⁵+2⁴+2⁷)/4, of which 41 are connected; with both break types 3⁷ = 2187 → 648 classes); filter by *connected*, *tail-free* (no donut/twist/sink from ≥3 breaks round a square), *ladder-free*; relate designs via Hamming graphs. Cites Lee & Ludwig (mosaic knots) and Gross & Tucker.
- **Wackrill, "Celtic Knotwork and Knot Theory"**, Bridges 2006 pp. 521–524: predicts how the loop count changes when a crossing is removed and rejoined as `)(` or its 90° rotation — if two different loops cross there they merge; if one loop self-crosses, one or two local questions decide whether it splits.
- **Eades, Gröne, Klein, Eades, Schreiber, Hailer, Schreiber — "CelticGraph: Drawing Graphs as Celtic Knots and Links"**, Graph Drawing 2023, arXiv:2309.02852 (PDF read); published as LNCS 14465 pp. 18–35, DOI 10.1007/978-3-031-49272-3_2. Input is a **4-regular planar (multi)graph** (i.e. the knot shadow directly, not the Tait graph). Pipeline: embed → straight-line drawing → **threaded circuit partition** (at each degree-4 vertex continue along the edge that is *not* adjacent in the rotation, i.e. go straight through) → cubic-Bézier drawing → render. **Theorem 4.1 (arXiv v2 numbering):** every 4-regular plane graph has a unique threaded circuit partition, found in linear time, and it admits a consistent alternating under/over assignment — proved by **2-colouring the faces** (the dual is bipartite) and assigning +1 to a thread whose left face is green: left-face colour alternates along any threaded circuit. Number of circuits is invariant under re-embedding (Appendix A). Curves: a right-angled **cross** at each vertex supplies the control tangents; cross rotation θ* = ¼Σφᵢ − 3π/4 (least squares to the incident edges); arm lengths uniform / proportional (α≈0.5 of edge length) / **optimal** (minimise max curvature, capped at 0.75·d(u,v)). Implemented as a **Vanted** add-on with Blender geometry-node renderer; site http://celticknots.online (unreachable at time of writing).
- **Doyle & Semwal, "Computational Celtic Canvas for Zoomorphs and Knotworks"**, WSCG 2013, http://hdl.handle.net/11025/10604 (abstract via OpenAlex): cellular automata + lattice-gas automata on a canvas handle lines, space allocation, crossing states, occlusion and line weight; generates knotwork and zoomorphs from line-art input.
- **Parks, "A process for creating Celtic knot work"**, MSc thesis, Texas A&M 2004, https://hdl.handle.net/1969.1/452: spline models + procedural RenderMan-style shaders (displacement from control points).
- **Browne, "Font Decoration by Automatic Mesh Fitting"**, EP-RIDT'98, LNCS 1375 pp. 23–43, DOI 10.1007/BFb0053260: fits a Delaunay-style mesh inside glyph outlines and decorates it with Celtic knotwork (reference list includes Bain, Cromwell, Meehan, Sloss, Thurston 1954 "Celtic Interlacing Patterns and Topology"). Full text not read; mechanism inferred from the citation list **(partially unverified)**.
- **Jablan, Radović, Sazdanović, Zeković, "Knots in Art"**, *Symmetry* 4(2):302–328, 2012, DOI 10.3390/sym4020302 (open access): Celtic, Tchokwe and Tamil knotwork as **mirror curves**; proposes methods for generating knots/links from **geometric polyhedra** for architecture/sculpture.
- **Åström & Åström, "Circular knotworks consisting of pattern no. 295"**, JMA 5(4), 2011, DOI 10.1080/17513472.2011.631460: 3-parameter model of Pictish circular knotworks; strand count formulas again involve gcd.
- **Ikeda, "Determinants and Goeritz invariants of Celtic knots"**, *J. Geometry* 116(2), 2025, DOI 10.1007/s00022-025-00768-3 (title/venue verified only).
- **Seaton, "Interleaved Friezes: Celtic Knotwork and Hitomezashi"**, arXiv:2602.00178 (Bridges 2026): tabulates which of the 31 two-sided friezes Cromwell realised in knotwork vs. which hitomezashi can realise.
- **Leads that did NOT verify:** no paper by a "Matthew J. Dwyer" on Celtic knots was found in Crossref/OpenAlex/arXiv (almost certainly a conflation with *Matthew Kaplan*). No "Automated Celtic Knot Generation" or "Generating Celtic knots with shape grammars" title exists; the grammar work is Drewes/Klempien-Hinrichs above. "Hull & …", "Lomas", "Sean Howard – Celtic knotwork via Truchet tiles", "Hamish Carr", "Hamish Todd", and a Séquin "Celtic knots on polyhedra" paper: **not found (unverified)**. The Knot Atlas has no "Celtic knots" page (katlas.org returns 404 for it); "Celtic knot" is not a family in the Rolfsen/Knot Atlas sense — Gross & Tucker's "Celtic link" is the closest formal definition.

---

## 7. Tile / Truchet-based approaches

- **Andy Sloss, *How to Draw Celtic Knotwork: A Practical Handbook* (Blandford/Brockhampton, 1995)** — a knot is assembled from a small library of square tiles; Kaplan & Cohen describe Sloss's and Mercat's early programs as "connecting images of thread crossings… restricted to a limited set of angles and patterns". The book itself was not read **(contents unverified beyond citations)**.
- **Glassner Part 2** is the clearest published tile formulation: X-tile vs. T-tile (Truchet), with a marked jigsaw set that forces consistent over/under and a parity argument that X↔T replacement changes the band count by 0 or ±1.
- **Cameron Browne**: "Truchet curves and surfaces", *Computers & Graphics* 32(2):268–281, 2008, DOI 10.1016/j.cag.2007.10.001; "Duotone Truchet-like tilings", *J. Math. and the Arts* 2(4):189–196, 2008, DOI 10.1080/17513470902718252 (abstract: colouring Truchet-like tiles, non-square tilings, parity problems for odd-sided tiles, a new "arch tile"). Neither abstract/reference list mentions Celtic knots explicitly; the connection is structural (Truchet arcs = T-tiles) **(Celtic-specific content unverified)**. Also Browne, "Wild knots", C&G 2006, DOI 10.1016/j.cag.2006.08.021.
- **Ahmed & Deussen, "Monochrome Map Weaving with Truchet-Like Tiles"**, Bridges 2018 pp. 45–52 — Truchet-like tiles for outlined weaving patterns (Jacquard looms); related technique.
- **Wang-tile variants for knotwork:** none found in the literature **(unverified)**. Note that any edge-matching tile set for weaving (Glassner's jigsaw) is already a Wang-tile-like constraint system; Glassner reports dead ends requiring backtracking.
- **Shadertoy / Observable / forum implementations:** not surveyed (not primary literature).

---

## 8. Mesh / 3D approaches

- **Adam Newgas (BorisTheBrave), Blender "Celtic Knot" add-on**, https://github.com/BorisTheBrave/celtic-knot (MIT, 2013; v2.1.0 for Blender 4.0; source read). Input: any mesh. Strands cross **only at edge midpoints**. Walk: from a directed half-edge ("loop"), step `next_face_loop` (around the face) then, if that edge has a twist, `next_edge_loop` (hop to the adjacent face) — exactly Mercat's wall-following on the mesh's face/edge structure. Each edge has a **twist** ∈ {TWIST_CW, TWIST_CCW, STRAIGHT, IGNORE}: STRAIGHT = no crossing (the strand bounces, i.e. a wall); `twist_proportion` randomly makes a fraction of edges STRAIGHT. **Over/under:** per-crossing offset along the averaged face normal, sign from twist handedness × travel direction (`get_offset`), with user `weave_up`/`weave_down`; a **twill** mode ("over two under two") uses a vote-based greedy edge colouring citing Akleman et al.'s *Cyclic Twill-Woven Objects* (2011). Pre-processing **remesh**: "Edge Subdivide" or "Medial" (replace each vertex by a fan — the medial-graph trick). Outputs: Bézier curve per strand (handles either Blender AUTO or "aligned" at a user crossing angle, default 45°, with a strength), Pipe (bevelled), or Ribbon mesh (per-face quads with UVs). Strand analysis assigns materials per strand or per "braid" (greedy colouring so crossing strands differ).
- **Akleman, Chen, Xing, Gross — "Cyclic plain-weaving on polygonal mesh surfaces with graph rotation systems"**, ACM TOG 28(3) / SIGGRAPH 2009, DOI 10.1145/1531326.1531384 (abstract via Crossref): "it is possible to create [alternating over/under] cycles, starting from any given manifold-mesh surface by simply twisting every edge of the manifold mesh"; converts cycles to 3D thread structures with controllable gaps. Cites Kaplan & Cohen and Mercat. Follow-up: Akleman, Chen, Gross, "Extended graph rotation systems as a model for cyclic weaving on orientable surfaces", *Discrete Applied Math* 193:61–79, 2015, DOI 10.1016/j.dam.2015.04.015. This is the rigorous version of "medial graph of a mesh = plain weave".
- **Kaplan & Cohen §6** (above): the stroke-graph walk on 2-manifold meshes; offsets along mesh normals; fabricated.
- **Glassner Part 3**: nets of polyhedra, cylinders, tori; tubework along polyhedron edges.
- **Jablan et al. 2012**: knots from polyhedra (mirror-curve viewpoint).
- **CelticGraph**: exports Béziers to Blender for 3D-printed knots.

---

## 9. Knot-theory connections (verified statements)

- A knot/link diagram is a **4-regular plane graph**; its faces can be **2-coloured** (checkerboard) because the dual of a 4-regular plane graph is bipartite (CelticGraph, proof of Thm 4.1; Mercat & Artigue via Jordan curve theorem). Putting a vertex in each black face and an edge through each crossing gives the **Tait graph**; the diagram is the **medial graph** of the Tait graph, and the dual Tait graph gives the same link with crossing signs flipped (Mercat & Artigue Fig. 7: trefoil = triangle with all-left edges = theta graph with all-right edges).
- **Every planar graph's medial diagram, with the "left-over-right" rule applied per edge, is alternating** — this is why Mercat's local guide never conflicts; CelticGraph proves it via the face colouring; Gross & Tucker prove "every such design specifies an alternating projection of a link" for mirror-curve designs.
- **Breaklines = edge deletion/contraction** of the Tait graph (Mercat, Extraction page). Hence a broken plait is still the medial of *some* planar graph and still alternating.
- **Component counting:** closed form only for unbroken plaits/borders/frames (Fisher & Mellor gcd formulas; Åström); otherwise trace strands with a visited-flag DFS (Glassner Part 1 `bandnumber`), or maintain counts incrementally with local rules when toggling a crossing (Glassner Part 2 arrowhead rule; Wackrill 2006). CelticGraph shows the number of threaded circuits is an embedding invariant for a given 4-regular plane graph. Union-find over strand segments is the obvious implementation; no paper needed to be cited for it.
- **Symmetry:** two-sided frieze groups (Cromwell 1993; Seaton 2026); layer groups for wallpaper knotwork (Farris, Bridges 2021 pp. 71–78, https://archive.bridgesmathart.org/2021/bridges2021-71.html).
- **Knot type statistics / invariants:** Cromwell 2008 (JMA); Ikeda 2025 (determinants, Goeritz); Mercat's editor computes invariants and exports to SageMath.

---

## 10. arXiv sweep

An arXiv API query for "celtic knot" / "knotwork" / "celtic knots" returned exactly **two** papers: Eades et al. 2023 (CelticGraph, cs.CG) and Seaton 2026 (math.HO), both summarised above. No arXiv paper titled "Arbitrary Celtic knot generation using tiles" or similar exists **(searched; not found)**. Islamic interlace generation (Kaplan, Bridges 2024 "Large Islamic Rosettes…", "Beyond the Great 96", "Generative Zellij" 2022) is adjacent but uses polygons-in-contact, not medial-graph weaving.

---

## 11. Comparison table of approaches

| Approach | Representation | User input | Over/under rule | Breaklines/walls | Rendering | Code |
|---|---|---|---|---|---|---|
| Bain / Glassner P1 (1999) | 2x×2y tertiary cell grid, per-cell edgecode bitmask | grid size, primary/secondary breaklines, width | row-parity + diagonal direction table (no tracing) | segments between same-grid neighbours, re-route table (9 cases/cell) | bar/corner/diagonal/elbow pieces, tabulated cubic Béziers, PostScript | VB, not released |
| Glassner P2 (1999) | square tiles: X-tile / T-tile (Truchet) | tile replacements; circles + blends | directed skeleton; arrowhead rule for band count | T-tile = local break | Bézier arcs (s = 0.5435) | VB, not released |
| Mercat (1997–) | arbitrary planar (Tait) graph; knot = medial | draw a graph; mark edges normal/slashed/thick/dotted | local per-edge "left over right" guide ⇒ alternating | edge deletion (slash) / contraction (thick) | hand ribbon; editor uses one Bézier per strand per edge, 30–60° tangents | entrelacs-edit (web), Abbott Knots3D, KnotsBag |
| M. Kaplan & Cohen (2003) | stroke graph with junction rotation order; 4 ±45° nodes per stroke midpoint | freehand strokes, breakpoints type 1/2, meta-point distance, smoothing params, images | alternate z along thread list, recurse to crossing threads; images may flip | type 1 (bounce along = contraction) / type 2 (ignore stroke = deletion, bounce across) + meta points | cubic Hermite → sampled → B-spline (Schoenberg); ±w offset, cull overlaps, sharpen corners; GL strips; 3D tubes | Utah system, not released |
| Fisher & Mellor (2004) | p×q plait as permutation | p, q, width n | fixed by grid | not handled (future work) | n/a (analysis) | n/a |
| Antonsen & Taalman (2021) | pivot-point break array, mirror curves | m, n, break types | fixed by grid | type-0 / type-1 at pivots; filters (tails, ladders) | n/a (enumeration) | not released |
| CelticGraph (2023) | 4-regular plane multigraph (the shadow itself) | graph + layout | face 2-colouring ⇒ consistent alternating assignment (Thm 4.1) | none (choose a different 4-regular graph) | per-edge cubic Bézier, cross tangents at each vertex, optimal arm length by min-max curvature | Vanted add-on + Blender script (celticknots.online) |
| Blender celtic-knot (Newgas 2013–) | mesh half-edges; crossings at edge midpoints | mesh, remesh (medial), twist proportion, weave up/down, crossing angle/strength | normal offset from twist handedness × direction; optional twill | STRAIGHT edge = bounce | Bézier / pipe / ribbon mesh | MIT, GitHub |
| Akleman et al. (2009) | manifold mesh, graph rotation system; twist every edge | mesh, thread shape params | alternating cycles guaranteed by edge twisting | — | 3D thread geometry with gap control | TopMod lineage |
| Drewes & Klempien-Hinrichs (2000) | tree-based collage grammar | grammar | regulated by grammar | grammar rules | collage pictures | not released (unverified) |

---

## 12. Design takeaways for building a generator

**Core (robust, proven):**

1. **Represent the design as a planar graph G (Mercat/Tait graph), not as a grid.** Grids (Bain) are the special case where G is a rectangular lattice. Everything else — circles, triangles, irregular panels, knots on meshes — falls out for free, and Kaplan & Cohen show this is the only representation that handles arbitrary breakpoint configurations correctly. Use a half-edge/rotation-system structure (vertex → cyclic order of incident edges), as both Kaplan & Cohen (junction CCW order) and the Blender add-on (bmesh loops) do; this is also what Akleman et al. formalise as a graph rotation system.
2. **Threads are the medial graph, traced by wall-following.** From a half-edge, "turn the corner" at the vertex to the next edge in rotation, cross at that edge's midpoint, repeat. Implement with Kaplan & Cohen's four ±45° nodes per edge or CelticGraph's "go straight through at each degree-4 vertex of the medial graph" — they are the same traversal. Mark half-edges visited to enumerate components in O(E) (Glassner's `bandnumber`, CelticGraph Thm 4.1).
3. **Over/under is a per-edge local rule, never a global trace.** Either Mercat's left/right guide, or CelticGraph's face 2-colouring (assign the sign from the colour of the face on the thread's left). This is guaranteed consistent and alternating by the bipartite-dual property; it survives any pattern of breaklines because breaklines are just edge deletions/contractions of G. Keep an optional per-edge "flip" flag (Mercat's dotted edge) for deliberate non-alternating art.
4. **Breaklines = two edge states.** *Slashed / deleted* (bounce **across**: the thread crosses the line of the edge near one endpoint and the two faces merge; Kaplan & Cohen **type 2**; Knotter "hole"; a Bain breakline between two *primary* dots) and *thick / contracted* (bounce **along**: the thread runs beside the edge and the faces stay separate; Kaplan & Cohen **type 1**; Knotter "wall"; Blender `STRAIGHT`; a breakline between two *secondary* dots). The precise dictionary, verified against Gross & Tucker's Theorem 3.6, is in `literature-supplement.md` §1.2. Store them on edges, not on the grid, so they compose with any G. Antonsen & Taalman's filters (reject "tails" — ≥3 breaks around one face — and "ladders") are good heuristics for random generation; Glassner's/Wackrill's local tests tell you whether toggling a break merges or splits a component without re-tracing.
5. **Curves: Hermite-with-tangents first, smooth second.** Position-only splines mis-orient threads (Kaplan & Cohen Fig. 3). Give each crossing a tangent (±45° to the edge; Mercat's editor allows 30–60°; the Blender add-on exposes crossing angle), build cubic Hermite/Bézier segments between consecutive crossings, then (a) scale tangent magnitude with segment length and corner angle, (b) insert **meta points** near breaklines (offset ≈ proportional to edge length) so bounced threads do not kink, and (c) optionally resample into a B-spline for extra smoothness. CelticGraph's min–max-curvature arm-length optimisation (capped at 0.75 × segment length) is the principled version of the same knob.
6. **Ribbons by offsetting the centreline** ±w along the normal, culling self-intersections on tight turns; draw the under-strand gap by trimming near each crossing, or render z-ordered strips (Kaplan & Cohen §3.8). For 3D, offset along the surface normal by ±weave height and loft a tube or quad strip (Blender add-on, Glassner P3).
7. **Counting/analysis utilities:** gcd formulas for plain panels/borders/frames (Fisher & Mellor) make good unit tests; a union-find over medial half-edges gives the component count for anything else.

**Extensions the literature supports:** encapsulation/capsules with snapping (Kaplan & Cohen §5; Mercat §8); terminus/spine/force rules for zoomorphic images (Kaplan & Cohen §4; Mercat §9 entanglements); medial remesh of a mesh to get denser knots (Blender add-on); twill and other weave patterns (Akleman et al.; Blender add-on); symmetry-constrained generation via two-sided frieze groups (Cromwell; Seaton).

**What to avoid:** hard-coded corner cases for particular grid configurations (the failure mode Kaplan & Cohen attribute to all earlier programs); global strand-walking to assign over/under; grid-only data structures that cannot express circles or meshes.

---

## Sources actually fetched

- https://doi.org/10.1007/BF03025256 (resolves to Springer; metadata only)
- http://www.entrelacs.net/ and sub-pages: `-Celtic-Knotwork-The-ultimate-.html`, `The-basics.html`, `Walls.html`, `Extraction,27.html`, `Entanglements.html`, `Introduction,4.html`, `entrelacs-edit.html`
- https://blog.kleinproject.org/art-and-mathematics-knots-and-links/
- https://glassner.com/homepage/research/ieee-cga-columns/ and the three Celtic Knotwork PDFs linked there
- https://api.crossref.org (Glassner DOIs; Cromwell works; Browne; Akleman; Gross & Tucker; Ikeda; Klempien-Hinrichs; Drewes)
- https://doi.org/10.2312/EGWR/EGWR03/009-019 and the diglib.eg.org PDF of Kaplan & Cohen 2003
- https://cs.uwaterloo.ca/~csk/publications/ ; https://cs.uwaterloo.ca/~csk/other/phd/
- https://archive.bridgesmathart.org/2004/bridges2004-37.html (+PDF), /2021/bridges2021-87.html (+PDF), /2021/bridges2021-71.html, /2006/bridges2006-521.html, /2018/bridges2018-45.html, and yearly index pages
- https://arxiv.org/abs/2602.00178 (+HTML full text); https://arxiv.org/pdf/2309.02852v2 (full text); arXiv API query
- https://github.com/BorisTheBrave/celtic-knot (README, wiki Tutorial, raw `celtic-knot.py`)
- https://www.stevenabbott.co.uk/Knots/knots.html
- https://api.semanticscholar.org (Cromwell author list; citation graph of the 1993 paper; Gross & Tucker TLDR; Jablan abstract)
- https://api.openalex.org (search "celtic knotwork"; abstracts for Doyle & Semwal, Parks, Klempien-Hinrichs & von Totth, Cromwell 2008, Browne 2008, Åström 2011)
- https://en.wikipedia.org/wiki/Celtic_knot
