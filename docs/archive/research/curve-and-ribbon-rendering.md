# Curve and ribbon rendering for Celtic knotwork: numbers, formulas, constructions

Status: **complete (v2, 2026-10-24)**. Supersedes the A–B-only draft.
Scope: the concrete parameters behind the approach already settled in earlier research (tangent-first Hermite/Bézier threads, meta points at breaks, offset ribbons, under-gaps), plus the geometry of the traditional pointed ("spade") return. Every number is cited to a page/section/source line; anything not verified against a primary source is marked "(unverified)". Where I derive something myself it is labelled "derived".

Notation: *cell* = one tertiary-grid square (Bain/Glassner) or one grid cell of the Gross–Tucker/Fisher–Mellor lattice (b2KIT, celtic-knot-maker), or one stroke of a Mercat/Kaplan graph; `w` = full ribbon width, `h = w/2`; `θ` = half the angle between the two legs of a return (θ = 45° for the standard 90° return on a square grid).

---

## A. Glassner's constants (IEEE CG&A "Andrew Glassner's Notebook", 1999–2000)

All three PDFs on glassner.com have a real text layer; tables and body text extracted cleanly (pypdf) and were cross-checked against pages rendered with CoreGraphics. Only the dimension labels of Fig. 13 (Part 1) and the piecewise formula layout in Part 3 needed visual verification (done).

Sources:
- Part 1: `CG-CGA-PDF-99-09-Celtic-Knotwork-1-Sept99.pdf`, IEEE CG&A 19(5), Sept/Oct 1999, pp. 78–84.
- Part 2: `CG-CGA-PDF-99-11-Celtic-Knotwork-2-Nov99.pdf`, IEEE CG&A 19(6), Nov/Dec 1999, pp. 82–86.
- Part 3: `CG-CGA-PDF-00-01-Celtic-Knotwork-3-Jan00.pdf`, IEEE CG&A 20(1), Jan/Feb 2000, pp. 70–75.

### A.1 Grid, cells, and the parity rule (Part 1, pp. 79–82)

- Three-grid technique (Iain Bain): primary dots (corners of the x×y panel), secondary dots at primary-cell centres, tertiary grid = lines through both sets. Glassner's data structure is a `2x × 2y` array of tertiary cells (pp. 80–81).
- Default diagonal in the upper-left cell runs lower-left → upper-right and alternates per cell; "The starting (left-most) cell for each even row runs from lower left to upper right, and the other way for each odd row." (p. 81)
- Edge codes: the eight places a line can touch a cell (four corners, four sides) get 1, 2, 4, 8, 16, 32, 64, 128; the edgecode is their OR. Worked example: "if the skeleton goes from the lower left corner to the right side, the code is 00010010₂ = 18₁₀" (p. 81). The value-to-position map is only in Fig. 9 (image).
- **Parity rule, verbatim (p. 82):** "On even rows, the bands running northeast overlap in the lower left and underlap in the upper right. Bands running northwest overlap in the upper left and underlap in the lower right. On odd rows, it's reversed. … This holds not just for diagonals, but also the pieces that run from a diagonal to a side. Any time you're trying to draw into a corner, this rule lets you know whether to go all the way to the corner (resulting in an overlap) or to stop short (resulting in an underlap)."
- Breakline rules (p. 80): can't cross; only join horizontal/vertical neighbours of the *same* grid; only to one of the four closest neighbours; ≤ 2 breaklines per tertiary cell (p. 81). Band count ≤ x·y; relatively prime x, y give one band in the plain plait (pp. 79–80).

### A.2 The four piece types and the "foot" (Part 1, p. 82, Figs. 12–13)

Four cell types: **bar**, **corner**, **diagonal**, **elbow** (Fig. 12). Each is parameterised by band width `w`; bar and corner are drawn `w/2` either side of the skeleton line (Fig. 12a–b labels).

Over/under in Glassner's renderer is purely whether the little **foot** polygon is appended at a band end: "the only question for controlling overlaps is whether we draw the little 'foot' in the appropriate corners of the diagonal or one corner of the elbow" (p. 82).

Fig. 13 (verified from the rendered page; dimensions as printed). Cell corner at O, cell in the first quadrant, band at 45° toward the upper right with its dashed centre-line through O:

```
            /  band  /
           /  (label "w/2" from the dashed centre-line to the edge)
   -------O---------A------- cell edge (y = 0)
         /|\       /
        / | \     /       foot = dark-blue 45°-rotated rectangle
       /  |  \   /        O and A on the cell edge; B hangs below it
          |   \ /
          |    B
   OA = 2w/√2 (printed)      B = (w/√2, −w/√2) relative to O (printed)
```

- "If we draw the foot, then line segment AB is included in the line going to the upper right. Otherwise, we just start at B." (p. 82). "The other four corners of the cell are symmetrical."
- Reading: the foot extends the band back beyond the cell edge by **half the band width along the centre-line**, to the line through O perpendicular to the band. The two cells meeting at a crossing each draw one half of the `w×w` crossing square when they are the over-strand; both stop at the near side of that square when under.
- **Caveat (factor 2):** taken literally with `w` = full width, Fig. 13 describes a band `2w` wide while the same figure labels the half-width `w/2`. The printed dimensions and Table 1 are mutually consistent only if `w` in `OA = 2w/√2` and `B = (w/√2, −w/√2)` is the **half-width** (see A.3). Treat Glassner's `w` in these two formulas as half-width. (unverified which he intended; the control-point tables are what matter.)

### A.3 Elbow Béziers — Table 1 (Part 1, p. 83)

Setup (pp. 82–83): "imagine that the elbow sits in a 32-by-32 grid. Points A and D lie at the endpoints of the elbow, while the table provides points B and C." The curve leaves A at 45° (B on the diagonal out of A) and arrives at D horizontally (C directly left of D). "Point A always lies at (2w/√2, 0), and point D at (32, Cy), since D lies directly to the right of C." Curves are labelled 0–9 "in pairs. Pair 0,9 corresponds to the thickest, fattest curve, while pair 4,5 describes a very thin band. Since the grid is 32 units on a side, the thickest band is 32/√2, or about 22.5 units. Pair 0,9 is designed for this thickest band. Pair 1,8 is designed for 15 units, 2,7 for 9 units, 3,6 for 5 units, and 4,5 for 2 units. Given a band thickness, I find the two curves that capture it and interpolate the values B and C."

**Table 1. Coordinates for normal elbows** (verbatim):

| Curve | (Bx, By) | (Cx, Cy) |
|---|---|---|
| a0 | (24, 0) | (30, 0) |
| a1 | (24, 3) | (26, 5) |
| a2 | (17, 4) | (22, 8) |
| a3 | (15, 8) | (26, 10) |
| a4 | (11, 10) | (23, 13) |
| a5 | (9, 10) | (21, 14) |
| a6 | (11, 19) | (18, 20) |
| a7 | (10, 23) | (23, 25) |
| a8 | (3, 23) | (10, 31) |
| a9 | (3, 25) | (10, 31) |

Derived reading (from the 45°-tangent rule B − A ∥ (1,1)): a0–a4 are the inner (lower-right) edges entering on the bottom cell edge at A = (Bx − By, 0) = (24,0)†, (21,0), (13,0), (7,0), (1,0); a5–a9 are the outer (upper-left) edges entering on the left cell edge at A′ = (0, By − Bx) = (0,1), (0,8), (0,13), (0,20), (0,22). The inner values match `2w/√2` for w = 15, 9, 5 (21.2, 12.7, 7.1) almost exactly, confirming the half-width reading in A.2. †a0 is degenerate: the inner edge *is* the cell's bottom edge (A, B, C, D all on y = 0). Exit heights Cy give right-edge band spans 0–31, 5–23, 8–25, 10–20, 13–14 for the five pairs — hand-drawn, not proportional to the nominal thickness; interpolate B and C between neighbouring pairs as Glassner says rather than deriving them.

### A.4 Short-arc and long-arc tables (Part 1, p. 83, Figs. 15–16)

"Some knots still look a little too boxy … One way to make things better is to smooth some elbows to create *short arcs* and *long arcs*. A short arc is created when a band crosses an edge joining two elbows. A long arc is created when the long arm of an elbow connects with a bar. … Notice that the long arc covers two cells." Same A/B/C/D convention and 32-unit cell; long arcs span 64 units in x (D at x = 64; the long-arc table's Cx values run to 61).

**Table 2. Coordinates for short arc curves** (verbatim):

| Curve | (Bx, By) | (Cx, Cy) |
|---|---|---|
| c0 | (24, 0) | (29, 0) |
| c1 | (22, 1) | (29, 1) |
| c2 | (19, 6) | (21, 7) |
| c3 | (13, 7) | (18, 11) |
| c4 | (8, 6) | (16, 15) |
| c5 | (7, 8) | (15, 17) |
| c6 | (9, 17) | (16, 21) |
| c7 | (9, 22) | (14, 25) |
| c8 | (4, 25) | (11, 31) |
| c9 | (4, 26) | (11, 32) |

**Table 3. Coordinates for long arc curves** (verbatim):

| Curve | (Bx, By) | (Cx, Cy) |
|---|---|---|
| d0 | (24, 0) | (60, 0) |
| d1 | (22, 1) | (61, 1) |
| d2 | (21, 8) | (56, 7) |
| d3 | (18, 11) | (36, 11) |
| d4 | (17, 5) | (32, 15) |
| d5 | (17, 19) | (30, 17) |
| d6 | (16, 23) | (40, 21) |
| d7 | (13, 26) | (46, 25) |
| d8 | (11, 32) | (43, 31) |
| d9 | (11, 34) | (43, 32) |

Drawing order (pp. 83–84): scan for long arcs first (mark elbow + bar cell visited; 8 orientations via rotate/reflect flags), then short arcs (4 orientations), then everything else. "In all, this process requires six cell-drawing routines: long arcs, short arcs, elbows, diagonals, bars, and corners." Glassner's own quality bar (p. 82): "I'm deliberately keeping the quality bar representing 'good' pretty low here, because these bands really only provide a guide for a hand drawing."

### A.5 Quarter-circle Bézier and X/T tiles (Part 2, pp. 82–85)

- **X-tile / T-tile** (p. 82): a crossing tile is an X-tile; "one containing two quarter circles a T-tile (the T is in honor of Father Sébastien Truchet, 1657-1729)". A T-tile joins neighbouring sides (north→east or north→west): two quarter-circle arcs of radius ½ cell centred on opposite tile corners. Replacing X by T "either preserves the band count or bumps it up by one"; directed-skeleton rule: join arrowheads to arrowheads → one band, head to tail → two (p. 83, Fig. 5). Tiles are one-sided: rotate, don't flip (p. 84).
- **Quarter-circle cubic Bézier (p. 85, verbatim):** "If the center of the circle lies at the origin and the circle has radius 1, then the four Bezier points for the northeast arc are (1, 0), (1, s), (s, 1), (0, 1), where **s = 0.543474**. The maximum distance from this curve to the circle is **less than 0.005 units**. The other three arcs are just reflections of this one." (Comparison, derived: the usual end-tangent-matching value is 4(√2−1)/3 = 0.552285 with max radial error ≈ 2.7 × 10⁻⁴; Glassner's smaller s is an error-balancing choice — his bound of 0.005 is loose relative to either.)
- Circular Knot Assistant: a **Blendo** tool "fits a new Bezier curve between two selected curves, using the endpoints nearest their respective selections" (p. 86). No blend-tension numbers given.

### A.6 Lift blend for 3D over/under (Part 3, p. 71, Fig. 5)

Verified against the rendered page:

```
s(x)    = −2x³ + 3x²                      (smoothstep)
t(x, n) = s( (2x)ⁿ / 2 )
u(x, n) = { t(x, n)            if x < 0.5
          { 1 − t(1 − x, n)    otherwise
```

Behaviour (p. 71): "When n = 0, the function jumps to 0.5 almost immediately and stays there throughout the entire domain. When n = ∞, the function stays at 0 until x = 0.5, then jumps to 1." Fig. 5 plots n = 0.005, 0.04, 0.11, 0.22, 0.37, 0.6, 1, 1.8, 3.5, 10, 100. **"I used n = 3.5 for Figures 3 and 4."** Centre-lines exported as Bézier splines and lofted in 3D Studio Max (p. 71).

---

## B. Kaplan & Cohen 2003 — "Computer Generated Celtic Design"

Eurographics Symposium on Rendering 2003, pp. 9–19, DOI 10.2312/EGWR/EGWR03/009-019. Fetched the publisher PDF (12.75 MB) and DSpace text layer from diglib.eg.org; equations verified visually from the rendered PDF because the text layer drops operators.

### B.1 Thread construction (§3.2–3.3, pp. 3–4)

- Crossings at stroke midpoints; four node vectors at 45° to the stroke, labelled Left/Right consistently from either end (§3.2, Fig. 2a). A node = midpoint position + direction + L/R orientation.
- Next-node rule (§3.3): from CurN on CurS find junction J in CurN's direction; AdjS = next clockwise stroke around J if CurN is Left, else counter-clockwise; AdjN = the node on AdjS of the opposite orientation pointing away from J.
- "Since each node … contains a position and direction vector, it is natural to use the cubic hermite representation" — one Hermite cubic per segment between adjacent nodes.
- **Why position-only splines fail (§3.3; Fig. 3 caption "Threads calculated with a) Cubic hermite curves, b) B-spline curves, c) Interpolating B-splines"):** "B-splines maintain the convex hull property and do not correctly orient the threads. While interpolating splines do slightly better at directing threads than B-splines, they introduce undulations into the curve." §2: position-only systems need "an elaborate series of extra points … inserted for several predefined graph configurations", fail outside those cases, and give "undulations, unintended overlaps and irregularly shaped threads".

### B.2 Derivative magnitude heuristic (§3.7, p. 5, Eq. 1) — verbatim, verified from the PDF image

```
Magnitude = 1 ∗ UserScale ∗ Dist ∗ Angle        (1)
```

**Note:** the paper prints a product throughout (`1 ∗ UserScale ∗ Dist ∗ Angle`), *not* `1 + UserScale × Dist × Angle`. The leading `1 ∗` is as printed.

Definitions (p. 5): "Magnitude is the value which is multiplied with the normalized derivative vector, UserScale is determined by the user, Dist is based on the distance between nodes and Angle is based on the angle between strokes over which a given thread segment is defined. … we find that setting **Dist equal to distance between nodes / 12.5, Angle equal to angle between strokes / 4.0 and UserScale between 5 and 15** works well in practice." Failure modes: "Too large a magnitude leads to internal overlaps of thread segments and unintended kinks and twists. Too small a magnitude degenerates to linear interpolation."

Worked example (derived): nodes 25 units apart on perpendicular strokes, UserScale 10 → Magnitude = 1·10·(25/12.5)·(π/2 / 4.0) = 7.85 if Angle is in radians (tangent length ≈ ⅓ of node spacing — a sensible regime) or 450 if in degrees (absurd). Units are not stated; the radian reading is the only plausible one (unverified).

### B.3 Derivative direction blending and corner damping (§3.7, pp. 5–6)

- "a difference vector is created by subtracting the position of the next thread node from the position of the previous node. The final direction vector is a convex blend of the original direction vector and this new difference vector. Currently the blend value is set by the user."
- Damping, verbatim (p. 6): "we dampen this effect around sharp angles by multiplying the blend value by **(NextDir.DotProduct(CurDir) + 1)/2**, where NextDir is the value of the directional derivative at the next node and CurDir is the value of the directional derivative at the current node." Weight 1 for parallel tangents, ½ for perpendicular, 0 for antiparallel.

### B.4 Schoenberg variation-diminishing smoothing (§3.7, p. 6)

"First, the cubic hermite curve is calculated. Then, the cubic hermite curve is sampled at regular intervals to form a control polygon. Finally, a B-Spline is constructed from the control polygon for our final thread curve. The interval size of the sample determines how smooth versus how correct the final thread curve will be. We find values of **.125, .25 and .5** to be useful sample intervals to use with this method, with .125 producing very correct, and .5 producing very smooth curves." (Hermite parameter units: 8, 4 or 2 samples per segment.) Fig. 16 inset order: default → meta-point distances set → Hermite derivative smoothing → Schoenberg smoothing; "4) is produced automatically when full smoothing is enabled." §7: "reasonable results are automatically produced 99% of the time".

### B.5 Inflation, self-overlap culling, corner sharpening (§3.4, p. 4, Fig. 4)

- Inflation: "we define a left and right curve for each thread. For every position in the thread curve, an offset in the direction of the curve normal is created. The offset is added to the curve position to obtain the right curve and subtracted to obtain the left."
- Self-overlap: "While this process can lead to overlaps on sharp curves, as shown in Figure 4a, our system searches for such sections and culls them as seen in Figure 4b." No numeric test is printed; §3.8 adds "Our method computes the intersections of thread lines", so the cull is an explicit self-intersection search on the inner offset polyline with the loop between the two intersection parameters removed (interpretation).
- **Corner sharpening (Fig. 4c caption, verbatim):** "The thread path is altered to follow the blue lines towards a position at some user defined distance along the vector that lies between the junction and the median of the outside curve." Body: applied "to the outer inflated curve of any thread segment with sufficiently large curvature and … when two breakpoints are adjacent to one another at a junction. In this case, the median position of the outer curve is repositioned at a user-defined distance between it's original position and the junction it is closest to. The other curve positions are defined as a blend of the new median position and the original inflated curve positions based on parameter distance from the median." Only the **outer** curve is sharpened; the inner curve stays round — this is exactly the spade of §D. Ribbon width in Fig. 4 ≈ 0.35–0.4 of the stroke length (measured from the figure; unverified).

### B.6 Breakpoints and meta points (§3.6, p. 5, Fig. 5)

Rules (verbatim): "**Type 1** - Thread linked lists may not add nodes from this stroke. When the recursive algorithm finds a node at a type 1 breakpoint, it applies itself again using the same orientation it started with." "**Type 2** - This stroke is ignored as a graph element. The thread construction algorithm crosses the stroke edge and uses the next adjacent stroke to find the node to add to the control set." (Fig. 5b–c are not described in words by the paper. From the rules and the meta-point definitions below: Type 1 threads run **along** the stroke on either side — the contracted/thickened wall; Type 2 threads turn **across** the stroke's line near each junction — the deleted/slashed wall. See `literature-supplement.md` §0 and §1.2.)

Why they hurt: "the distance of the thread segment is roughly doubled and second, the direction of the curve is changed halfway through the thread which may introduce thread path and overlap errors" (Fig. 5e vs 5f).

**Meta points (verbatim):** "A meta point will be a new node in the thread control set that is automatically inserted by the system whenever a breakpoint is reached. … meta points are placed relative to the midpoint of the breakpoint stroke. **For type 1 breakpoints, the position of the meta points are defined as the midpoint plus or minus the stroke normal while the direction is the strokes tangent vector. For type 2 breakpoints, the position is the stroke midpoint plus or minus the stroke tangent vector and the direction is the stroke's normal vector.** … The user is allowed to alter the meta point offset distance from the midpoint. This is an important variable in maintaining smooth knots. Reasonable values for this meta point distance seem to scale linearly with stroke size making it easy for the program to estimate starting values." **No default numeric offset is printed**; the only quantitative statement is linear scaling with stroke length.

### B.7 Overlap and display (§3.5, §3.8; Fig. 7)

- Over/under z-offsets 1 and 0, alternating per segment, propagated recursively to intersecting threads, linearly interpolated between nodes as z (§3.5).
- "A thread is displayed as a triangle strip in OpenGL that connects both left and right inflated thread lines. The border outline is displayed as a line strip in OpenGL of the left and right inflated thread lines. The border is offset by some small z value to avoid z-fighting with the interior." — z-ordered strips with per-thread outlines; crossings resolved by the depth buffer.
- Under-strand stopping (§3.8): "One of the styles stops drawing an under section before it reaches an over section, as shown in Figure 7a." **No gap size is stated.** Fig. 7a shows a clearance of roughly ⅓–½ ribbon width each side of the over-strand (measured; unverified).
- "Border as thread" (Fig. 7b–c): the outline lines themselves are threads with "a constant overlap pattern", so left/right outlines can be drawn from a per-segment template "without worrying about overlap information". Fig. 7d combines gap-stop and border-as-thread into pure line art.
- Style (width, colour) is stored per graph node and inherited by segments (§3.8).

---

## C. CelticGraph (Eades, Gröne, Klein, Eades, Schreiber, Hailer, Schreiber; arXiv:2309.02852v2, 14 Sep 2023)

Fetched `arxiv.org/pdf/2309.02852v2` (19 pp.); text extracted cleanly.

- **Pipeline (§3, Fig. 5):** (a) embed the 4-regular planar graph; (b) straight-line drawing D; (c) *threaded circuit partition* (unique, linear time, consistent alternating under/over via face 2-colouring — Theorem 1, §4); (d) replace edges by cubic Béziers so each threaded circuit is smooth; (e) render (Vanted add-on → Blender).
- **The cross (§5, Fig. 9):** at each vertex u a cross χu of four arms at right angles ("perfect angular resolution"); each edge (u,v) is a cubic Bézier with endpoints u, v and control tangents along arms of χu and χv. Three parameters per cross: arm↔edge mapping, orientation θ, arm lengths (§5.1–5.3). Arm↔edge mapping keeps the counter-clockwise order of edges, which "separates multi-edges" (§5.1).
- **Orientation θ\* (§5.2, Eqs. 3–4), verified:** minimise f(θ) = Σᵢ₌₀³ (θ + iπ/2 − φᵢ)² where φᵢ is the ccw angle of edge eᵢ from horizontal; f′(θ) = 0 gives

  ```
  θ* = ¼ Σᵢ₌₀³ φᵢ − 3π/4
  ```

  (derived check: 4θ + (0+1+2+3)π/2 − Σφᵢ = 0 ⇒ θ = (Σφᵢ − 3π)/4 ✓). Note the formula assumes the φᵢ are taken in the same ccw order as the arms and without 2π wrap-around; branch handling is not discussed.
- **Arm lengths (§5.3):**
  - *Uniform* λ: "if λ is small, the curvature is high near the endpoints for all edges, and increasing λ increases the curvature away from the endpoints, especially in the shorter edges. There is no uniform value of λ that gives good curvature in both short and long edges." (Fig. 12.)
  - *Uniformly proportional* λ = α·d(u,v): Fig. 13 shows α = 0.2, 0.4, 0.6; "For α = 0.2 … similar problems. But for values of **α near 0.5** (Fig. 13(b) and (c)), we have acceptable results; in particular, the shorter edges have acceptable curvature."
  - *Optimal*: minimise the maximum curvature κ*(λu, λv) = max₀≤t≤1 κ(t, λu, λv) using κ(t) = |ẋÿ − ẍẏ| / (ẋ² + ẏ²)^1.5 (Eq. 2) and its t-derivative (Eq. 5); control points written as p₁ = u + λu·ιu, p₂ = v + λv·ιv with ιu, ιv the unit arm vectors (the paper prints "p1 = (1 − λu)u + λu ιu", a typo mixing a point and a unit vector). Because curvature keeps falling as arms grow (Fig. 14: α = 0.5 → κ* = 28.0; 1.0 → 12.0; 1.5 → 7.8; 2.0 → 5.8; 2.5 → 4.6; 3.0 → 3.9, for one test edge) while the curve "balloons", they constrain λu ≤ εu, λv ≤ εv and report "**εu = εv = 0.75 d(u,v)** gives good results".
- **How curvature is bounded:** not by construction but by the constrained min-max search above; the paper claims "κ*(λu, λv) is linear in both λu and λv" (§5.3) — this is at best approximate (unverified; curvature of a cubic is not linear in control-point distance).
- **Evaluation (§5.3, §6, Fig. 15):** visual only — "using such optimal arm lengths gives better results than using uniformly proportional arm lengths. In some cases the difference is not significant, but in others the optimal edges appear to be much smoother" (trefoil, K4, 3-prism, love knot). No user study, no ribbon-width or gap parameters: ribbon rendering is delegated to Blender geometry nodes (§6).
- **Smoothness claim (§2.4):** joins are C¹ when the control tangents at a shared endpoint are collinear (Fig. 3); they stress that C¹ is not enough perceptually — a "kink" of high curvature in a C¹ curve reads as a corner (Fig. 4).

---

## D. The pointed ("spade") return and shape conventions

### D.1 What the sources actually say

- **thinkythings (Drew, "Knotwork's General Properties", 2005–2015, Wayback 2019):** "**Uniform cord width:** The cords of the knotwork design maintain a consistent width. … **Pointed returns:** When a cord turns back on itself, the turning point is generally spade-shaped, not U-shaped."
- **thinkythings, "Iain Bain's Method: 4-cord Knotwork" (Wayback 2019), verbatim steps:** "Step One: Mark off a section of graph paper two units high and twelve units wide. … Put a dot at the one-quarter and three-quarter point along the center line of each square. … Step Two: Use (45 degree) diagonal lines to connect the dots on opposite sides of the rectangle. Step Three: Extend every other set of diagonal lines to form points above and below the initial lines. … If you number the top row of dots 1, 2, 3, 4... from left to right, your **peaks should be between 1 and 2, 3 and 4**, etc. **Not** between 2 and 3, 4 and 5, etc. Step Four: Connect the points with arches. Note that **the arches that move into the corners are shaped with points. Also, make sure your arches are of constant width.**"
- Pixel analysis of the step-3/4 GIF (`knot2-4cord.gif`, 435×74 px, 1 unit = 37 px): the diagonals are **band edges**, not centre-lines. Adjacent parallel edge lines are ½ unit apart horizontally ⇒ band width = gap width = **unit/(2√2) ≈ 0.354 unit**. Along the long edges the returns are drawn **round**: inner edge a flattened arch rising ≈ 0.18 unit above the dot line, outer edge a larger arch reaching the panel edge, the two ≈ 11 px ≈ one band apart. At the panel's end the "arches that move into the corners" follow the rectangle's right angle: the outer edge *is* the panel corner (90° point) and the inner edge is a (slightly chamfered) right angle 11 px inside — constant width, pointed outside *and* inside. Derived: the centre-line vertex V of each long-edge return lies exactly on the panel boundary, midway between the two dots of the non-extended pair; the drawn round return corresponds to a centre-line fillet radius r ≈ 1.2 w (inner-edge radius ≈ 0.7 w, outer ≈ 1.7 w).
- **Mercat, entrelacs.net "The basics":** "Then inflate your knot. Think of the thread you just draw as the yellow line at the middle of a road, you need now to draw the left and the right side of the road. Be careful that at each crossing, there is a bridge, a road goes under the bridge and the other goes over. You should start by underlining the bridges so that you know where to start and where to stop." No width ratio, no cusp advice; "Walls" page: two break types (slashed = threads bounce back across the wall, thickened = threads turn along it), plus a dotted fourth edge type for inverted crossings. The French index links the same tutorial; no inflation page exists.
- **Jo Edkins, "Celtic knots on computer":** "I prefer the gap between the lines to be as wide as the strands themselves, as this leaves room for smooth turns." Strand types: "a strand of some colour, with a thin edge of some other colour on either side"; "strands without edges … will need a gap between them"; "a more complex strand, with edges of a different colour, separated from the main strand with a black line" (double-line kerb). Her felt-tip method ("Outline one line, with a gap where the line goes underneath … Join the rest, with the corners") is the manual painter's algorithm of §E.2.
- **Knotter (Mattia Basaglia), manual 0.9.5 + source `src/graph/*.cpp` (GitLab master):** cusp styles **Pointed** ("two arches meeting at an angle"), **Round**, **Polygonal**, **Ogee** ("two specular sigmoid curves"); node options **Angle** ("Minimum angle between edges for which a cusp shall be drawn"), **Distance** ("Distance of the cusp point from the node position"), **Curve** (handle length); edge options **Gap** ("Distance between the ends of a loop then a rope passes under another rope"), **Slide** (crossing offset along the edge). Defaults in `graph.cpp`: **cusp angle 225°, handle length 24, cusp distance 32, crossing distance (gap) 10, slide 0.5, stroke width 5, RoundJoin, FlatCap, miter limit 128**; manual screenshots use width 30 px. Constructions (`node_cusp_shape.cpp`): the cusp point is on the bisector of in/out directions at `cusp_distance` beyond the node; *Pointed* = two quadratic Béziers (handle-base → handle-end as control → cusp point) with a tangent break at the cusp; *Round* = two cubics meeting at the cusp with handles of length `handle_length` parallel to the chord between the handle bases (G¹ at the cusp); *Ogee* = cubics whose cusp-side handles aim at the 1/5 and 4/5 points of that chord; *Polygonal* = straight polyline through handle ends and cusp point. Handle bases sit `crossing_distance/2` from the crossing along the 45° handle direction (`edge_type.cpp`, `Edge_Normal::handle`). Knotter strokes this *centre-line* with a pen, so a Pointed cusp + Miter join gives an outer spike and a sharp inner notch; + RoundJoin (default) gives a blunt outer tip — neither is a round-inner spade.
- **b2KIT:** "Here a band runs straight along the diagonal through a crossing and takes a quarter circle around a break, **or comes to a point if you prefer the sharper style**." and "Bands here can be at most **28 percent of a cell wide**, or the two that turn at the same break would touch."
- **Kaplan & Cohen** (§B.5): outer-edge-only sharpening toward the junction, inner edge untouched — the only published algorithmic spade.

### D.2 Geometric definition of a constant-width pointed return (derived)

Let the two legs of the return be straight centre-lines meeting at vertex V with interior angle 2θ (θ = 45° for the square grid); band half-width h; let b̂ be the unit bisector pointing *into* the return (toward the hole).

1. **Round return (reference).** Fillet the centre-line with a circular arc of radius r ≥ h tangent to both legs; centre C = V + (r / sin θ)·b̂. Offsetting by ±h gives inner edge radius r − h and outer edge radius r + h about C; width is exactly w everywhere. Apex of the outer edge: V + (r/sin θ − r − h)·b̂ (for θ = 45°: V + (0.414 r − h)·b̂).
2. **Pointed (spade) return.** Keep the inner edge of (1). Replace the outer arc by the two outer leg-edges extended to their intersection, the mitre point **P = V − (h / sin θ)·b̂** (θ = 45° ⇒ P is **h√2 = 0.707 w outside V** along the bisector). Width is w along the legs; the band is *thicker* than w only inside the spade tip. The tip protrudes beyond the round apex by (1/sin θ − 1)(r + h) = (√2 − 1)(r + h) ≈ 0.414 (r + h) for 90° legs.
3. **Softened spade (what Kaplan & Cohen and Knotter expose as a distance).** Place the apex at P(λ) = (1 − λ)·A_round + λ·P, 0 ≤ λ ≤ 1, and blend the outer edge between the round arc and the two tangent lines by parameter distance from the apex (K&C's "blend of the new median position and the original inflated curve positions"). λ = 1 is the full mitre; λ ≈ 0.5–0.7 reads as "spade" without a needle tip (unverified aesthetic choice; no source gives a number).
4. **Bézier form with tangent discontinuity.** Outer edge = two cubic (or quadratic, as Knotter) Béziers: each starts on a leg's outer edge with the leg's tangent and ends at P with tangent *along the leg direction* (so the two pieces meet at P at the interior angle 2θ — a true point). Inner edge = one cubic approximating the arc of radius r − h (Glassner's s = 0.543 or the standard 0.5523 scaled to 90°). This is G¹ everywhere except at P on the outer edge, where G⁰ is intended.
5. **Constraints.** r ≥ h (else the inner offset self-intersects — cull per K&C); on a Gross–Tucker cell the two bands turning at one break must not touch: with the quarter-circle fillet whose tangent points are the diamond-side midpoints (r = 1/(2√2) cell), the outer edges touch when h = r(√2 − 1), i.e. **w_max = 1 − 1/√2 ≈ 0.293 cell**, which is b2KIT's "at most 28 percent" with a small margin (derivation mine; b2KIT's exact rule unverified). With the pointed variant the tips point *away* from the wall, so this bound is unchanged.

ASCII sketch (90° legs, w ≈ 0.35 cell; dots are Bain's ¼/¾ marks; `·` = dot grid, `V` = centre-line vertex on the panel edge, `P` = spade tip):

```
            P                 <- mitre of the two outer edges, 0.707 w outside the panel edge
           / \
   -------/-V-\-------  panel edge (y = 0); V midway between the two dots below
         /  _  \
        /  / \  \             inner edge: circular arc, radius r − h  (round)
       /  /   \  \            outer edge: two straight tangents meeting at P (pointed)
      /  /  ·  \  \   <- dots at ¼, ¾ of the cell, ½ cell below the edge
     /  /       \  \
    /  /         \  \         legs: constant width w = h·2
```

Where the point goes on the dot grid (Bain via thinkythings): with dots numbered 1, 2, 3, 4 … along a row, returns ("peaks") sit **between dots 1–2, 3–4, …** and never between 2–3, 4–5; the centre-line vertex V of each return lies on the panel boundary line directly above the midpoint of its dot pair; the band legs are the 45° lines through those two dots; the pointed tip P projects w/√2 beyond the boundary. At rectangle corners the traditional treatment is the right-angled "arch shaped with points" that hugs the corner (outer edge = the corner itself).

### D.3 Typical proportions (ribbon width as a fraction of the cell)

| Source | Width / cell | Notes |
|---|---|---|
| Bain 4-cord construction (thinkythings GIF, measured) | **0.354** (= 1/(2√2)) | band = gap; dots at ¼, ¾ |
| Jo Edkins | gap = strand ⇒ 0.354 of the diagonal pitch | "leaves room for smooth turns" |
| b2KIT | **≤ 0.28** | hard cap "or the two that turn at the same break would touch" |
| celtic-knot-maker (`js/celtic.js`: `w = U·(0.22 + band/100·0.4)`, U = half-cell, default `band: 60`) | **0.11–0.31, default 0.23** | comment: "% of the widest that still leaves gaps"; outline `ow = max(1.5, 0.07U)` ≈ 0.035 cell per side |
| Glassner Part 1 | nominal thickness 2, 5, 9, 15, 22.5 on a 32-unit tertiary cell = 0.06, 0.16, 0.28, 0.47, 0.70 tertiary cell (0.03–0.35 of a primary cell) | 22.5 = 32/√2 = the diagonal pitch, i.e. bands touching; see the half-width caveat in A.2 |
| Knotter defaults | width 5 px on an unspecified grid (manual screenshots 30 px) | not expressible per cell (unverified grid size) |
| Kaplan & Cohen Fig. 4 | ≈ 0.35–0.4 of stroke length (measured, unverified) | — |
| Mercat | no number | — |

Consensus band: **0.23–0.35 of a cell** (23–35 %), with ≈ 0.29 as the geometric ceiling for round returns on a Gross–Tucker grid and 0.354 as the classical "band equals gap" plait.

---

## E. Ribbon construction and gap rendering

### E.1 Offset curves

- **Exact offsets are not polynomial.** The offset of a cubic Bézier p(t) ± h·n(t) involves 1/|p′(t)| and is not a Bézier; approximations are needed. Classic references (both verified via Crossref): **Tiller & Hanson, "Offsets of Two-Dimensional Profiles", IEEE CG&A 4(9):36–46, 1984** (offset the control polygon legs and intersect) and **Elber, Lee & Kim, "Comparing offset curve approximation methods", IEEE CG&A 17(3):62–71, 1997** (DOI 10.1109/38.586019; compares control-polygon, interpolation, least-squares and other schemes with subdivision to tolerance — the ranking is not reproduced here; unverified).
- **Practical flatten-and-stroke.** All knot tools surveyed avoid analytic offsets: (i) sample the centre-line (Kaplan & Cohen per Hermite sample; knotmaze: 12 subsamples per Catmull-Rom segment then resample at uniform arc length, `spline_generator.ts`), offset ±h along the normal, build a strip; or (ii) emit the centre-line and let the renderer stroke it with `stroke-width = w` (Knotter via QPen, celtic-knot-maker and TikZ via SVG/PDF strokes, Inkscape natively). (ii) is exact to renderer tolerance and handles joins; (i) is needed when the edge polylines themselves are data (outlines, laser paths, z-strips).
- **Self-intersection culling.** The inner offset loops wherever the centre-line's radius of curvature ρ < h. Kaplan & Cohen detect the loop by intersecting the offset polyline with itself and cut it out (§B.5); knotmaze instead bounds the centre-line ("the rendered centerline can turn tighter than its ribbon's half-width … THE BEND BOUND", `spline_generator.ts`, off by default); CelticGraph bounds curvature at the spline-fitting stage (§C). Renderer stroking (SVG/Qt) resolves the loop implicitly by non-zero fill of the stroke outline.

### E.2 Under-gap techniques

**(a) Painter's algorithm with background-coloured halo redraw.** Draw all strands; at each crossing redraw the over-strand segment first in the background colour at width `w + 2g`, then in its own colours.
- *TikZ `knots` (spath3, `\knot_draw_crossing:nnn`)*: clip a circle of `clip radius` (default **10pt**) around the crossing, draw the over strand with style `knotbg` at `line width = clip width × \pgflinewidth` (**clip width = 3** ⇒ clearance of one line width per side), then clip to radius + **2pt** and redraw the strand normally; `end tolerance = 14pt`; `only when rendering` keeps dashes etc. off the wipe-out pass; doc: "The gaps are made by drawing the strand again with extra thickness in the background colour."
- *TikZ `celtic` (`celtic.dtx`)*: same idea with a **diamond** clip of half-diagonal √2·(linewidth + `inner clip`) for the `double background` pass and √2·(linewidth + `outer clip`) for the foreground; defaults `inner clip = 1`, `outer clip = 2` (pt). Doc: "Clipping with doubled paths isn't perfect when anti-aliasing is used as it produces artefacts where the lower path shows through", hence the two separate passes.
- *celtic-knot-maker (`svgMarkup`)*: after all loops, for every crossing emit the over diagonal from one inter-crossing midpoint to the next with `stroke-linecap="butt"` as three strokes: edge colour at `w + 2ow`, band colour at `w` (path extended by 1.5/√2 px each end "so it covers the soft end of their edge"), optional centre line at `0.8·ow` for the "double" style. The visible gap is therefore the outline width `ow` (≈ 0.15 w at defaults).
- *nibart `knot(style: "weave")`*: "draws each strand as a ribbon with an outline and redraws the over-strand on top at each crossing (Celtic interlace; needs `outline`)".
- *By hand*: Jo Edkins' felt-tip method.
- SVG structure: `<g>` all strand paths (edge stroke, fill stroke) → `<g>` per crossing: over-segment edge stroke, over-segment fill stroke (optionally inside `<clipPath>`). Pros: trivial, any curve family, outlines continue across over-crossings automatically, per-strand colour free. Cons: needs an opaque known background (or a `knotbg` colour) — **no transparency**, no laser/CNC fidelity (geometry overlaps; cut paths would include hidden under-strand edges), export is bloated with redundant segments.

**(b) Geometric trimming of the under strand.**
- *Inkscape Knot LPE (`lpe-knot.cpp`, master)*: parameters `interruption_width` ("Gap length", default **3**), `prop_to_stroke_width` ("In units of stroke width", default **true**), `add_stroke_width` and `add_other_stroke_width` (both default **true** for Inkscape ≥ 1.0 documents), `both` (gaps in both strands, default false), `inverse_width` (use the other path's width in groups), `switcher_size` 15. Effective hidden width for equal stroke widths s: `3s + s + s = 5s`, passed as `width/2` to `findShadowedTime`, which works in the over path's (T, N) frame and hides the under path where |N-coordinate| < width/2 (roots of `f[Y] ∓ width`) and |T-coordinate| < 3·width/2 (roots of `f[X] ∓ 3·width`); so default clearance beyond the over stroke's edge is **2 s per side**. The source itself warns "Warning: not accurate!". Output is the under path with parameter intervals removed (`complementOf`), i.e. real geometry.
- *Knotter*: the under strand's path is simply broken: its two handle bases are `crossing_distance/2` from the crossing on each side (`Edge_Normal::handle`), so with width 5 and gap 10 the visible clearance is (10 − 5)/2 = **2.5 px = 0.5 w per side** minus any border widths (borders are wider strokes of the same broken path, so the clearance shrinks by the total border width).
- *nibart `knot(style: "gap")`*: "Clearance on each side of a gap … (`auto` = **0.6 × width**)".
- *Kaplan & Cohen* Fig. 7a: stop the under section short; no number.
- SVG/Canvas structure: one `<path>` per strand *piece* (the under strand split at each crossing), `stroke-linecap: butt`; outlines either as a wider stroke underneath (closed butt ends, Knotter style) or as separate left/right edge polylines (open ends, K&C style). Pros: true geometry → **laser/CNC and plotter friendly**, transparent backgrounds fine, per-piece colour fine, smallest clean export. Cons: needs robust intersection + parameter trimming; an outline drawn as a wider stroke shows a "capped" end at every gap unless the outline is generated as edge lines; gap length must be computed from both widths (Inkscape's add-other-width option exists for exactly this).

**(c) z-ordered strips (Kaplan & Cohen §3.8).** Each thread is a triangle strip between its left and right offset polylines with z = 0/1 interpolated per segment; outlines are line strips offset by a small z. The depth buffer resolves every crossing including self-crossings; no explicit gap — the under strand simply disappears beneath the over strip, and the *over strand's outline* visually produces the gap. SVG equivalent: split every strand into inter-crossing segments, emit under segments then over segments (sorted by z), each segment as fill polygon + two edge polylines. Pros: handles arbitrary curve families and self-crossings uniformly; outlines automatically break at under-crossings and continue at over-crossings. Cons: no clearance unless the over strand has an outline (or you inflate the over segment for the fill pass, which is technique (a) again); segments must be split at parameters found by intersection; 3D/depth needs a GPU or careful painter's order.

**(d) SVG masks/clips.** Draw all strands; for each crossing build a `<mask>` (white rect + over segment stroked black at `w + 2g`) and apply it to the under strand, or equivalently use `<clipPath>` with the inflated over outline subtracted. Pros: transparent background and per-strand colour preserved, no path trimming math, works on any curves. Cons: one mask per crossing (or a combined mask per strand) — heavy for large panels; masks don't survive export to cutting formats (must be flattened); renderer support/antialias seams similar to TikZ's observation. No surveyed knot tool ships this; it is the browser-native analogue of (a).

### E.3 Outline conventions

- **Double-line kerbs.** Jo Edkins' three strand types (plain; strand with a thin edge of another colour each side; strand with coloured edges separated from the body by a black line); Knotter's **stacked Borders** ("Each new border is added on top of the previous one and has its own color and width"; implementation: `border_width_cache[i]` accumulates `2·width` per border, borders are drawn widest-first over *all* paths, then each path's fill stroke — `Graph::const_paint`); celtic-knot-maker's "ribbon / double / outline" (double adds a centre line at `0.8·ow`; outline sets the band colour to the background); nibart's `outline` length per side.
- **Fill+stroke order.** To make outlines continue through over-crossings and break at under-crossings: draw, per layer, *all* outline strokes first, then *all* fills, with the under strand geometrically broken (b) or masked (d) — Knotter's two-layer loop does exactly this and gets the continuity for free because the over path is unbroken and the under path is split. With technique (a) the redraw of the over segment must include its outline pass before its fill pass (celtic-knot-maker's three strokes; TikZ `celtic`'s background/foreground passes). With (c) the over strip's outline is the gap.
- **Edge-as-thread.** Kaplan & Cohen's "border as thread" template: because each edge line has a constant crossing pattern, the two edge lines can be drawn as independent threads with no overlap bookkeeping (Fig. 7b–d).

### E.4 Width and gap proportions in practice

| Tool / source | Ribbon width | Under-gap clearance (per side, beyond the over strand's edge) |
|---|---|---|
| Inkscape Knot LPE (defaults, equal widths) | user stroke s | **2 s** (hidden total 5 s = 3 s gap + both stroke widths) |
| TikZ `knots` | user line width | **1 × line width** (clip width 3) |
| TikZ `celtic` | `double distance` + 2·`line width` | diamond clip ≈ line width + 1–2 pt |
| nibart `knot` | `width: 4pt` default | **0.6 × width** (`gap: auto`) |
| Knotter | 5 px default | **0.5 × width** at defaults (gap 10 − width 5)/2 |
| celtic-knot-maker | 0.11–0.31 cell | outline width ≈ 0.07 half-cell ≈ **0.15 × width** |
| Kaplan & Cohen Fig. 7a | — | ≈ ⅓–½ width (measured; unverified) |
| b2KIT | ≤ 0.28 cell | not stated (over-band redraw presumed; unverified) |
| Glassner | 2–22.5 / 32 tertiary cell | none — overlap shown only by the foot (no clearance) |

Practical envelope: clearance **0.3–0.6 w** for ribbons with outlines; **1–2 line widths** for line-art knots.

---

## F. Curve quality: continuity classes and spline families

### F.1 G¹ vs G² at crossings and meta points

- **Hermite segment chains (Kaplan & Cohen, Knotter, celtic-knot-maker, Glassner's elbows)** are G¹ at every node by construction (shared tangent direction) and C¹ only if the derivative magnitudes match; curvature jumps at nodes. At a plain crossing the thread is straight through the node, so the curvature on both sides is small and the jump is invisible. At a **meta point / return** the two adjoining segments bend the same way with different chord lengths, so the curvature jump is large — this is where the "kinks" of K&C Fig. 6a and CelticGraph Fig. 4 appear even though the curve is C¹. Remedies in the literature: scale derivative magnitude with node spacing and stroke angle (K&C Eq. 1, Dist = spacing/12.5, Angle = angle/4, UserScale 5–15); blend directions toward the prev→next chord with the (NextDir·CurDir + 1)/2 damping; low-pass the whole thread through a Schoenberg B-spline sampled at 0.125–0.5 (K&C §3.7); or minimise max curvature per edge with arm length ≤ 0.75 d(u,v) (CelticGraph).
- **CelticGraph's point (§2.4–2.5):** "Mathematically, C¹ smoothness is adequate. However, the infinitesimality of Mathematics sometimes does not model human perception well" — a C¹ cubic with a local curvature spike "appears to have a non-differentiable 'kink'". For ribbons the problem is worse than for lines: the inner offset edge has radius ρ − h, so a curvature spike that is tolerable on the centre-line can self-intersect on the ribbon (E.1).
- **The spade is a deliberate G⁰ feature** on the outer edge only (D.2); the inner edge and the centre-line should stay G¹ so that the return reads as one ribbon.

### F.2 Spline families used by tools

| Family | Continuity | Who uses it | Visual trade-off |
|---|---|---|---|
| Cubic Hermite per segment, tangents from the graph (45° to the stroke) | G¹/C¹ at nodes; curvature jumps | Kaplan & Cohen (then Schoenberg B-spline), codeplea | Correct orientation guaranteed; kinks at returns unless magnitudes tuned |
| Cubic Bézier with fixed handle direction and length | G¹ | Knotter (handle length 24 default; cusp handles 24), celtic-knot-maker (`k = 0.45` of midpoint→break-point distance), Glassner (hand-tuned tables), CelticGraph (α ≈ 0.5 or min-max κ) | Tunable "tension"; too long ⇒ balloon/self-overlap, too short ⇒ polygonal |
| Circular arcs + straight diagonals | G¹ (arc–line tangent) | b2KIT ("quarter circle around a break"), Bain's compass construction, Glassner Part 2 T-tiles (s = 0.543474) | Stiff, "boxy" (Glassner), but exact constant-width offsets (arcs offset to arcs) — best for CNC |
| Hobby splines (MetaPost) | G¹ exactly; directions chosen so curvature is *approximately* continuous ("a direction designed to make the curvature above z1 almost the same as the curvature below that point", MetaPost manual §4.2 p. 8); `tension` default 1, minimum ¾; `curl` default 1 (end segments ≈ circular arcs), curl 0 ⇒ zero end curvature; `...` for inflection-free | **Typst nibart** (`mp-path`, "checked against mpost … max difference < 0.01 pt on 17 test paths") | Smoothest-looking of the interpolating families; global solve (tridiagonal), so a local edit moves neighbours; can introduce inflections unless `...` is used |
| Centripetal Catmull-Rom (α = ½, knot spacing = √chord) | C¹; Yuksel, Schaefer & Keyser (CAD 43(7):747–755, 2011, verified) prove it is the only member of the uniform–chordal family that "guarantees that the curves do not form cusps or self-intersections within curve segments" | **knotmaze** (`spline_generator.ts`: Barry–Goldman evaluation, 12 subsamples/segment, arc-length resampling, optional bend bound) | Local, no solve, no intra-segment loops — but passes through control points, so it inherits any undulation of the scaffold (K&C's complaint about interpolating splines) |
| Uniform B-spline through crossings (position only) | C² | older graph tools (K&C §2) | Smooth but **wrong**: convex-hull property drags threads off the required 45° orientation (K&C Fig. 3b) |
| Interpolating B-spline (position only) | C² | older tools | Orientation slightly better, "introduce undulations into the curve" (K&C Fig. 3c) |

Undulation vs kink in one sentence: position-only C² families undulate because they must bend to pass through every crossing point without tangent information; tangent-first G¹ families are straight through crossings but kink at returns unless tangent magnitudes are tied to segment length and angle (K&C) or curvature is explicitly bounded (CelticGraph); Hobby's solve splits the difference by choosing tangent *directions* for near-continuous curvature while still honouring any directions you pin (e.g. 45° at crossings via `{dir 45}`), which is why nibart can do auto-alternating knots on hand-specified paths with no extra smoothing stage.

---

## Sources fetched (2026-10-24)

- https://glassner.com/homepage/research/ieee-cga-columns/ ; the three PDFs `CG-CGA-PDF-99-09-Celtic-Knotwork-1-Sept99.pdf`, `CG-CGA-PDF-99-11-Celtic-Knotwork-2-Nov99.pdf`, `CG-CGA-PDF-00-01-Celtic-Knotwork-3-Jan00.pdf` (text + rendered pages 4–6 of Part 1, page 2 of Part 3).
- https://doi.org/10.2312/EGWR/EGWR03/009-019 → diglib.eg.org item 4318434a…; PDF bitstream 281efea0… and text bitstream 74b89fff…; pages 4–6 rendered.
- https://arxiv.org/pdf/2309.02852v2
- http://www.entrelacs.net/The-basics.html ; http://www.entrelacs.net/-Entrelacs-celtes-LE-tutoriel-.html ; http://www.entrelacs.net/Walls.html
- https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-general.html ; …/knotwork-4cord.html ; GIFs `knot1-4cord.gif`–`knot4-4cord.gif` (pixel-analysed)
- https://www.theedkins.co.uk/jo/knots/index.htm ; …/dots.htm ; …/colour.htm ; …/computer.htm
- https://web.archive.org/web/2017/https://knotter.mattbas.org/Manual/Graph/Style ; …/Manual/Graph/Selection_Style ; Knotter source (GitLab master): `src/graph/graph.cpp`, `node_style.hpp`, `node_style.cpp`, `edge_style.hpp`, `node_cusp_shape.cpp`, `edge_type.cpp`, `knot_border.hpp`, `path_builder.cpp` (GitHub mirror only has a redirect README)
- https://b2kit.com/tools/celtic-knot-generator/
- https://api.crossref.org/works/10.1109/38.586019 ; …/10.1109/MCG.1984.275995 ; …/10.1007/BF02187690 ; …/10.1016/j.cad.2010.08.008
- https://gitlab.com/inkscape/inkscape/-/raw/master/src/live_effects/lpe-knot.cpp
- https://raw.githubusercontent.com/loopspace/spath3/master/knots_doc.tex ; …/spath3_code.dtx ; https://raw.githubusercontent.com/loopspace/celtic/master/celtic_doc.tex ; …/celtic.dtx
- https://raw.githubusercontent.com/evoluteur/celtic-knot-maker/main/js/celtic.js
- https://raw.githubusercontent.com/levilindsey/knotmaze/master/src/geometry/spline_generator.ts
- https://raw.githubusercontent.com/fergousA/nibart/main/README.md ; …/docs/ref-art.typ
- https://www.cemyuksel.com/research/catmullrom_param/
- https://www.tug.org/docs/metapost/mpman.pdf (pp. 8–10)
- Not retrievable: Hobby 1986 full text (Springer bot wall; Stanford TR mirror 404), Knotter manual images (`Cusps.png`, `Edges.svg` not archived).
