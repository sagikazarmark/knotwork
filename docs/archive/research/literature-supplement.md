# Literature supplement: grid ↔ graph mapping, mirror-curve theory, Cromwell, Mercat's remaining pages, random generation

*Research notes compiled 2026-10-24 as a supplement to [`celtic-knot-algorithms.md`](./celtic-knot-algorithms.md) and [`celtic-knots.md`](./celtic-knots.md). Every claim is tied to a source that was actually fetched (PDF, HTML, API record). Items that could not be verified against a primary source are marked **(unverified)**; statements that are my own derivation from verified sources are marked **(derived)**. Two corrections to earlier notes and one to the brief are listed in §0.*

---

## 0. Corrections surfaced by this pass

1. **Gerdes 1997 DOI.** The brief gives `10.1016/S0097-8493(97)00014-1`; Crossref returns 404 for it. The correct DOI for Gerdes, "On mirror curves and Lunda-designs", *Computers & Graphics* 21(3):371–378, May 1997 is **`10.1016/S0097-8493(97)00015-0`** (Crossref record fetched; 16 references, including Jablan 1995 "Mirror generated curves" and G. Bain 1990 ed.).
2. **Kaplan & Cohen breakpoint types** (`celtic-knot-algorithms.md` §4). The note glosses Type 1 as "threads bounce back *across* the stroke" and Type 2 as "*along*". K&C's text (EGSR 2003 PDF, §3.6, re-read) never uses those words; what it says is: *Type 1 — "Thread linked lists may not add nodes from this stroke … applies itself again using the same orientation"; meta points at "midpoint ± the stroke normal … direction is the stroke's tangent"*; *Type 2 — "This stroke is ignored as a graph element … crosses the stroke edge and uses the next adjacent stroke"; meta points at "midpoint ± the stroke tangent … direction is the stroke's normal"*. A thread whose guide point lies beside the stroke and runs parallel to it is bouncing **along** the stroke (= edge **contraction**, Mercat's *thickened* wall); a thread whose guide point lies on the stroke line and runs perpendicular to it is bouncing **across** (= edge **deletion**, Mercat's *slashed* wall). So **Type 1 = contraction/along, Type 2 = deletion/across** — the reverse of the earlier parentheticals. **(derived from K&C's own definitions)**
3. **Mercat's *Pour la Science* year.** Gross & Tucker's reference list gives "Dossier Pour La Science 15 (January, 2001)"; Doyle & Semwal 2013 give 1997. Still two-valued **(unverified)**, but the 2001 dating now has two independent citing sources (Gross–Tucker, Akleman et al.).

---

## 1. The dot-grid ↔ planar-graph mapping, stated precisely

### 1.1 Sources and their coordinate conventions

Four independent formalisations agree once their coordinates are aligned. All of them describe the *same* object; the table in §1.2 is the dictionary.

| Source | What "p × q" counts | Where the crossings are | Verified statement |
|---|---|---|---|
| Fisher & Mellor 2004 (Bridges; VisMath 7(1) HTML read) | squares of the grid (p rows, q columns) | "Where two of the inscribed diamonds meet" — i.e. at the midpoint of every *interior* cell edge | gcd(p,q) components; a 2×3 panel drawn in their Fig. 2 |
| Mercat, "How many strings?" (entrelacs.net, read) | vertices of the grid graph ("a square with p vertices on one side") | midpoint of every graph edge | "The number of strings of a rectangle of p×q vertices is the greatest common divisor of p and q … 12×9 will yield 3 … 4×5 … a single string"; equilateral triangle with p vertices per side has (p+1)÷2 strings; the 2-vertex triangle is the trefoil |
| Jablan et al. 2011 (arXiv:1106.3784, read in full) | cells of the rectangular grid RG[p,q] | "connect the midpoints of adjacent edges of RG[p,q] to obtain a 4-valent graph" — vertices at interior edge midpoints | Theorem 1 [credited to Gerdes 1999]: c(L)=GCD(p,q); the number of internal edges is **v = 2pq − p − q**; RG[2,2] is the link 4²₁ (4 crossings), RG[3,2] is the knot 7₄ (7 crossings) |
| Gross & Tucker 2011 (DCG; author preprint `CeltFrameGT-DCG.pdf` read in full) | "2m × 2n rectangular array of grid-squares", i.e. m × n plaitwork cells | "construction dot at each lattice-point (x,y) such that x+y is odd" | the **inner grid** (lines x,y odd) is P_m × P_n; "every interior dot lies at the midpoint of some edge of this grid"; Prop. 4.1: **cr(D) + h + v = 2mn − m − n**; CK⁶₄ (m=2, n=3) "is the knot 7₄" |

Reconciliation: Fisher–Mellor's p×q *squares* = Mercat's p×q *vertices* = Jablan's RG[p,q] *cells* = Gross–Tucker's 2m×2n *half-cells* with m=p, n=q. In every case the unbroken panel has

> **crossings = (p−1)q + (q−1)p = 2pq − p − q**  and **components = gcd(p,q)**.

Check: 2×3 → 7 crossings (the 7₄ knot in both Jablan and Gross–Tucker), gcd = 1. ✓

### 1.2 The dictionary (grid object → inner-grid graph object → outer-grid/dual object)

Coordinates are Gross–Tucker's / Antonsen–Taalman's doubled lattice: cell corners ("primary" dots) at (even, even); cell centres ("secondary" dots) at (odd, odd); crossings/"pivot points" at mixed parity (x+y odd). Antonsen & Taalman 2021 (PDF read) name the three sub-lattices *primary, secondary, tertiary* after Iain Bain, call the mixed-parity points **pivot points** ("called construction dots [by Gross–Tucker]"), and define **type-0 breaks** = "break lines between points on the 'even' grid (connecting black squares)" and **type-1 breaks** = "between points on the 'odd' grid (connecting blue dots)". Glassner Part 1 (PDF read) calls these primary-grid and secondary-grid breaklines: "They can only join together horizontal or vertical neighbors of the same grid — you can't connect a primary grid dot with a secondary."

| Dot-grid object (Bain / Glassner / A&T) | Inner-grid model: Tait graph G = P_p × P_q on the **cell centres** | Outer-grid (dual) model: G\* on the **cell corners**, border contracted | Mercat's name | Kaplan & Cohen |
|---|---|---|---|---|
| Plaitwork cell / secondary dot (odd, odd) | **vertex** of G | face of G\* | vertex | junction |
| Primary dot (even, even), interior | interior **face** of G | vertex of G\* | face / dual vertex | — |
| Everything outside the panel | the single **outer face** of G | the single vertex obtained by "contracting the border of the outer grid to a single vertex" (G&T Remark after Prop. 3.5) | the "continuous wall surrounding the whole knot" into which the infinite region's dual vertices are "symbolically fused" (Encapsulation page) | — |
| Interior pivot point (x+y odd) | **edge** of G; the crossing sits at its midpoint | edge of G\* (the dual edge) | edge = "wall with a door in the middle" | stroke; nodes at midpoint ± 45° |
| Boundary pivot point (on the panel border) | *nothing* — it lies on the boundary of the outer face; the medial strand simply turns from one boundary edge midpoint to the next | a **border edge of G\***, which is **contracted** | boundary edge of the dual "capsule": "boundary edges are walls, don't put crossings there" | — |
| **Type-0 / primary breakline** (joins two primary dots; lies *along* an outer-grid edge, *perpendicular* to the inner-grid edge through the pivot) | **delete** the inner edge — G&T Thm 3.6 step 2: "Delete every edge of M that meets a barrier orthogonally at its midpoint" ("deletion barrier") | **contract** the dual edge (G&T: "we would contract the edges of the outer grid that cross barriers") | **slashed** edge: "the door is split in two"; "slashing an edge is equivalent to simply discarding that edge" (Extraction page) | **Type 2** ("stroke is ignored as a graph element") — see §0 |
| **Type-1 / secondary breakline** (joins two secondary dots; lies *along* the inner-grid edge) | **contract** the inner edge — G&T Thm 3.6 step 3: "Contract every edge of M that coincides with a barrier" ("contraction barrier") | **delete** the dual edge | **thickened** edge: "the door is closed completely"; "closing a door amounts to identifying the two end points" | **Type 1** ("may not add nodes from this stroke … applies itself again") |
| Flipped crossing | edge with inverted sign | same | **dotted** edge | (image-induced flip) |
| Thread (strand) | straight-ahead walk in the **medial graph** of G | the same walk — "an imbedded graph and its dual have the same medial graph" (G&T Thm 3.4) | "follow the wall, turn the corner, follow the wall" | circular linked list of nodes |

Gross & Tucker state the whole correspondence as a theorem:

> **Theorem 3.6.** Given a Celtic diagram we can construct an inverse-medial graph for the shadow of the link it specifies as follows: 1. Start with the inner grid M. 2. Delete every edge of M that meets a barrier orthogonally at its midpoint. 3. Contract every edge of M that coincides with a barrier.
>
> **Corollary 3.7.** One inverse-medial graph for the shadow of any link specified by a 2m×2n Celtic diagram is a minor of P_m × P_n, and the other is a minor of P_{m+1} × P_{n+1}.

The hypothesis in the brief is therefore **confirmed exactly**: the plaitwork panel is the medial graph of the grid graph on the cell centres; a primary breakline is perpendicular to the graph edge it crosses and is an edge deletion (Mercat's slash); a secondary breakline lies along the graph edge and is an edge contraction (Mercat's thickening); on the dual (corner) grid the roles swap.

### 1.3 Why the physical "mirror" picture gives the same answer (derived, one paragraph)

Take a horizontal edge e = uv with its crossing at the midpoint; the four thread ends are SW, SE (near u, near v, below e) and NW, NE (above). A two-sided mirror **perpendicular** to e at its midpoint reflects a 45° ray from SW to NW: threads stay on the u-side and cross the line of e — that is what the medial graph of G − e does, because with e gone the strand circling face "below" continues around u to the next edge in rotation, which is on the "above" side. A mirror **collinear** with e reflects SW to SE: threads stay below e and run along it toward v — that is the medial graph of G / e, because with u and v identified the strand circling u continues around the merged vertex into what used to be v's corner. So Jablan's "mirror perpendicular to the edge" = deletion and "mirror coinciding with the edge" = contraction, consistent with G&T Thm 3.6. In Jablan's codes (±2 for the two mirror kinds) and in A&T's type-0/type-1 these two are just the two smoothings of the crossing.

### 1.4 Chequerboard duality and the two over/under conventions

- The faces of the knot shadow 2-colour into "vertex faces" (containing a cell-centre dot) and "face faces" (containing a corner dot); G&T Prop. 3.2–3.4 prove any 4-regular plane graph has exactly two inverse-medial graphs, one per colour, and they are planar duals. Mercat's Extraction page is the same construction ("Put a vertex in each white zone … draw an edge between the two neighbouring white zones" across each crossing); his Encapsulation page builds the other one ("you don't put the vertices into the white but into the black regions").
- Over/under is fixed by the pivot's parity. Gross & Tucker: "If the x-coordinate is odd, the overcrossing is southwest to northeast; if even, the overcrossing is northwest to southeast." Fisher & Mellor state the mirror image ("meeting on a vertical line … bottom left to the top right will be on top; … horizontal line, … top left to the bottom right"). celtic-knot-maker's source (`js/celtic.js`, read) uses `back = (X % 2 === 0) !== flip // "\" goes over on vertical cell sides` — either convention is a valid alternating weave; they differ by a global mirror. G&T Theorem 3.1 proves installing a barrier preserves alternation locally, so the rule never needs revisiting after edits.

### 1.5 The boundary: why the graph model needs no border breaklines and Glassner's cell array does

- **Graph model.** In P_p × P_q the strands along the outer face connect consecutive boundary-edge midpoints; a corner vertex of degree 2 produces the corner turn, a side vertex of degree 3 produces the bounce. Nothing is added. Mercat's one-liner for the dual capsule: "the dual is boxed in walls, that's the beauty of it. That means that boundary edges are walls, don't put crossings there" (Encapsulation forum reply, 7 Apr 2009) — in the primal model those walls are simply the outer face.
- **Glassner's model.** Part 1 stores a 2x×2y array of tertiary cells, each holding a breakline identifier for its upper-left corner ("no breaklines, a line to the right, a line going down, or both"). Each cell decides its own diagonal from the breaklines touching it; a border cell cannot otherwise know it is on the border, so "When creating a new primary grid, I automatically add breaklines around the perimeter" and, for a repeating border element, "I've drawn in breaklines along the sides of the border to indicate that I don't want the skeleton to escape the primary grid." Those perimeter breaklines join primary dots along the outer grid's border — i.e. they are exactly the **border edges of G\*** which G&T contract to a single vertex, and exactly A&T's convention that "all the pivot points along the boundary have type-0 breaks" for *closed* designs. In the primal (cell-centre) model they are redundant: they encode the outer face.
- **Implication.** If the data model is the planar graph with a rotation system, open panels, borders that join to neighbours (Glassner's border element; Mercat's "open some edges in the walls so that the trefoils melt into one") and A&T's "designs where the curves are allowed to escape" are all just *more edges*, not special cases.

**Implementable rules (§1)**
1. Build G = P_p × P_q on cell centres (vertices (odd,odd); edges between 4-neighbours). Crossing count = |E| − #breaks = 2pq − p − q − #breaks (G&T Prop. 4.1).
2. Break at pivot (x,y): if the break joins primary dots → mark edge **deleted**; if it joins secondary dots → mark edge **contracted**. Boundary pivots need nothing.
3. Threads = straight-ahead walks of the medial graph of the minor (G minus deleted edges, with contracted edges collapsed); or, equivalently, run the walk on G with per-edge state {cross, delete, contract}.
4. Over/under: parity of the pivot (odd x ⇒ "/" over, or the mirror convention); never trace.
5. To obtain the dual model (needed for Mercat's encapsulation), swap delete↔contract, use corner dots as vertices, and contract the border to one vertex.

---

## 2. Mirror-curve literature: exact theory for grids *with* breaks

### 2.1 Who said what (verified)

**Paulus Gerdes.** The physical-mirror model, the name "mirror curves", the Lunda-design colouring and the Celtic connection are his. Verified via: Crossref (1997 paper, see §0); his VisMath papers "On Lunda-designs and some of their symmetries" (1(1), 1999), "From Liki-designs to cycle matrices" (4(1), 2002) and "m-Canonic mirror curves" (4(1), 2002), all read; Jablan's and Schlatter's accounts. Key points:
- *Mirror design*: "a rectangular grid together with the double-sided mirrors … placed horizontally or vertically, midway, between neighbouring grid points"; the mirror curve "makes angles of 45 degrees with the sides of the rectangle"; it is *rectangle filling* if it "passes exactly once through each of the unit squares" (m-Canonic paper).
- *Simple mirror curve* smc[p,q] = no internal mirrors; it exists (is monolinear) iff p and q are "mutually prime" — the gcd theorem (m-Canonic paper; attributed as Gerdes 1999 by Jablan et al. 2011, Thm 1).
- *Regular mirror curves*: "any internal mirror can only be in one of the following two positions, either horizontally in the centre between two vertical neighbour grid points or vertically in the centre between two horizontal neighbour grid points" (m-Canonic, Fig. 11). Since Gerdes' grid points are the cell centres, a *regular* mirror is **perpendicular** to the inner-grid edge = a **type-0 / deletion** barrier. Regular curves are exactly the designs whose Tait graph is a *subgraph* of the grid (§2.4 uses this).
- *Lunda-design*: number the unit squares 1,2,3,… in the order a monolinear curve passes through them and reduce mod 2 → a {0,1} matrix / two-colour design. **Theorem (Gerdes; stated in VisMath 2002 and in Jablan's "Lunda designs" page):** Lunda-designs satisfy two local properties — (i) "along the border each grid point always has one red unit square and one green unit square associated with it"; (ii) "of the four unit squares between two arbitrary (vertical or horizontal) neighbouring grid points, two are red and two are green" — hence the global property that every row and every column has the same colour sum. Regular mirror curves generate 2- and 4-canonic designs (mod 2 and mod 4); the correspondence monolinear-curve → Lunda-design is many-to-one (Jablan). Gerdes also wrote **"On the geometry of Celtic knots and their Lunda-designs", *Mathematics in School* 28(3):29–33, May 1999** (cited in both VisMath papers; not fetched **(unverified contents)**).
- *Gerdes 2008* (the reference Wikipedia's Aidan Meehan article uses for "In 1974 Meehan discovered the triple grid format"): **Paulus Gerdes, *Lunda Geometry: Mirror Curves, Designs, Knots, Polyominoes, Patterns, Symmetries*, Lulu.com, 26 June 2008, ISBN 978-1-4357-2629-1, p. 161 ff.** (Wikipedia raw wikitext fetched). This is the Lulu re-issue of the 1996 Maputo book *Lunda Geometry — Designs, Polyominoes, Patterns, Symmetries* that Antonsen & Taalman cite as "[5] Universidade Pedagógica, Maputo, 1996". Google Books preview id `r71o6ggHY00C` (API rate-limited, 429) **(contents unverified)**. His MAA book *Geometry from Africa* (1999, ISBN 0883857154) is on archive.org (`geometryfromafri0000gerd_v2b0`) but lending-restricted; inside-book search returned 403.

**Slavik Jablan.** "Mirror generated curves", *Symmetry: Culture and Science* 6(2):275–278 (1995) (cited by Gerdes 1997 and Doyle 2013); "Mirror curves", Bridges 2001 pp. 233–246, reproduced as VisMath 3(2) (read, all pages); *LinKnot* (World Scientific 2007); Jablan–Radović–Sazdanović–Zeković, "Mirror-Curves and Knot Mosaics", arXiv:1106.3784 (read in full); same authors, "Knots in Art", *Symmetry* 4(2):302–328, 2012, DOI 10.3390/sym4020302 (MDPI returned 403 for /htm, /pdf and the landing page — **not read**; its mirror-curve content overlaps the arXiv paper, which has the same authors and year); Radović & Jablan, "Mirror-curve codes for knots and links", *Publ. Inst. Math.* 2013, DOI 10.2298/PIM1308181R (doiserbia transport error — **not read**). From the Bridges/VisMath paper:
- Definition on *any* tiling: "Connecting the midpoints of adjacent edges we obtain a 4-regular graph … every closed path … is called a component. The set of all components … is called a mirror curve." The construction "can be applied to any tiling (e.g., on a sphere or in the hyperbolic plane)". Open question stated: "for any tiling, find a general formula for the number k of curves, before mirrors are introduced."
- **Curve-surgery rules** (quoted): "any mirror introduced in a crossing point of two distinct curves connects them into one curve; depending on the position of a mirror, a mirror introduced into a self-crossing point of an (oriented) curve either does not change the number of curves, or breaks the curve into two closed curves."
- **Mirror budget**: in a polyomino of area A and perimeter P one may place k−1, k, …, 2A − P/2 internal mirrors; for RG[a,b] that is k−1 … 2ab − a − b with k = gcd(a,b).
- **Algorithm for monolinear designs** (quoted): "in every step, each of the first internal k−1 mirrors must be introduced in crossing points belonging to different curves. After that, when the curves are connected and transformed into a single line, we may introduce other mirrors, taking care about the number of curves, according to the rules mentioned."
- **Enumeration** (Jablan, generalised by G. Baron): closed formulas for the number of monolinear arrangements with the *minimal* k−1 mirrors, in terms of k, t = (ab − lcm(a,b))/(k(k−1)) = 4xy, x = a/2k, y = b/2k, with separate cases for k odd/even, a ≠ b / a = b, and edge-incident-only vs. edge-incident-or-perpendicular mirrors (formulas reproduced on the Enumeration page; the HTML exponents are garbled, so I do not transcribe them). Worked example: "there are 52 different arrangements of two edge-incident mirrors in a rectangle 6×3 producing perfect curves. Among them, only 8 are symmetrical." The general count is open because "every introduction of an internal mirror changes the whole structure, so it behaves like some kind of 'Game of Life'".
- **Knot theory**: RG[2,2] is "the minimal RG from which we could derive some nontrivial alternating knot … 3₁"; from RG[3,2]: 7₄, 6₂, 3₁#3₁, 5₁, 5₂, 4₁, 3₁.

From the arXiv paper (2011):
- **Coding**: label every internal edge of RG[p,q] with 1/−1 (positive/negative crossing) or 2/−2 (mirror collinear/perpendicular), listed "in the rows from left to right, and in the columns from bottom to the top" — e.g. trefoil = {{−2,1},{1,1}} in RG[2,2].
- **Reidemeister moves in mirror language**: RI = "replacing crossing by the mirror −2 (±1 → −2)"; RII = "replacement of two neighboring crossings of the same sign by two perpendicular or collinear mirrors"; plus "mirror moves" and an "all-over move" shrinking RG[p,q] to RG[p−1,q]; "no algorithms for reducing mirror-curve codes" in general.
- **Theorem 3**: "All rational knots and links can be derived as mirror-curves from rectangular grids RG[p,2] (p ≥ 2)." Tables list 25 knots/links from RG[4,2] and 64 from RG[3,3] (including the Borromean rings and the first non-alternating 3-component link 6³₃).
- **Theorem 4**: "For every link L, the mosaic number m(L) = p + q, where p and q are dimensions of the minimal RG[p,q] in which L can be realized"; corollary: the mosaic number of 6₃ is 6.
- For RG[p,2] the minimal number of mirrors that unlinks is p − 1 and the maximal number that does not is 3p − 4.
- **Kauffman bracket from mirror codes**: the Kauffman states of a design are exactly its all-mirror codes, so ⟨M⟩ = Σᵢ a^{Aᵢ} a^{−n+Aᵢ} (−a²−a^{−2})^{|Mᵢ|−1} is a sum over 2ⁿ mirror designs whose component counts |Mᵢ| are obtained by tracing; recursions for the L-polynomials of the families p, p 2, 3 p, p q follow.

**Gross & Tucker 2011** (preprint read in full; see §1): Celtic design = barriers on the 2m×2n grid; **Thm 3.1** every Celtic diagram is alternating; **Thm 3.10** every alternating link has a Celtic diagram, via the *Celtification algorithm* (take an inverse-medial of the shadow; split vertices to max degree 4, inserting a contraction barrier per split; embed in an orthogonal grid; install deletion barriers on unused grid edges); **Celtistic** diagrams (crossing sense chosen freely) realise every link (Thm 3.11). Invariants **Celtic area** CA, **depth** CD, **edge-length** CL, **perimeter** CP, with 3₁: (16, 4, 16, 16) and 4₁: (24, 4, 24, 20); "The Celtic depth of a non-trivial knot is at least 4. The Celtic area of a link with x crossings is at least 2x + 4"; κ(L) ≤ CA(L)·π/2. For the barrier-free 4×2n family, ∇(CK⁴_{2n}) = ∇(CK⁴_{2n−4}) + 2z∇(CK⁴_{2n−2}), and a bracket recursion whose span grows by at most 12 per step makes the Jones polynomial of CK⁴_{2n} computable in time quadratic in n. They describe Cromwell 2008 as constructing "Celtic knots by replacing crossings in basic plaitwork".

**Lomonaco & Kauffman 2008**, "Quantum knots and mosaics", *QIP* 7(2–3):85–115, arXiv:0805.0339 (abstract page read): knots as n×n mosaics of 11 tiles (blank, 4 arcs, 2 straights, 2 corners-pairs, 2 crossings); mosaic moves; the conjecture (proved by Kuriya, arXiv:0811.0710) that mosaics capture tame knot theory. Relation to Celtic tiles: Jablan et al. show "every link mosaic can be easily transformed into a mirror-curve and vice versa" — rotate the mosaic 45°, cut the empty parts, add mirrors; so the Sloss/Truchet/Glassner X- and T-tiles are a 45°-rotated knot-mosaic alphabet with the border handled implicitly. Lee–Ludwig–Paat–Peiffer, "Knot mosaic tabulation", *Involve* 11(1):13–26 (2018) is the tabulation A&T cite **(not fetched)**.

**Thurston 1954.** Cited as H. A. Thurston, "Celtic Interlacing Patterns and Topology", *Science News* 33, Penguin, 1954 by Browne 1998 (per the earlier note) and invoked by Doyle & Semwal 2013 ("Thurston's theorem says that an alternating knot covering that path exists") without a reference entry. The venue is real — Penguin's numbered *Science News* paperback series exists on archive.org (nos. 25 (1952) and 28 (1953) are digitised) — but no. 33 is not, so the article itself remains **(unverified)**.

**Schlatter 2005**, "How to create monolinear mirror curves", VisMath 7(2) (read); and "Permutations in the sand", *Math. Magazine* 77(2):140–145 (2004) (cited). Under the restrictions *all mirrors horizontal, between vertically adjacent dots, none in the first or last column* (i.e. all type-0/deletion), a column-by-column permutation argument on 2m strands gives: **Thm 3 (even rows)** "the parity of curves … is equal to the parity of the number of columns with an even number of mirrors"; **Thm 4 (odd rows)** "opposite the parity of the number of columns with an odd number of mirrors"; hence the "even-even-even" and "odd-odd-odd" non-monolinearity obstructions. He notes vertical (type-1) mirrors defeat the method because "some strands would reverse direction".

### 2.2 Table of exact results

| Result | Statement | Source |
|---|---|---|
| Unbroken rectangle | components = gcd(p,q) | Gerdes 1999 (via Jablan 2011 Thm 1), Fisher–Mellor Thm 1, Mercat, Schlatter Thm 1, Bain (relatively prime ⇒ 1) |
| Unbroken triangle (p vertices/side) | ⌊(p+1)/2⌋ strings | Mercat, "How many strings?" |
| Crossings with h horizontal + v vertical breaks | cr = 2pq − p − q − h − v | Gross–Tucker Prop. 4.1 |
| Maximum components | pq (every cell centre ringed) | Glassner P1 ("up to xy bands"); hanzi-knot test "all 2N(N−1) walls ⇒ N² loops of length 4" |
| Mirror budget for monolinearity | k−1 ≤ #mirrors ≤ 2pq−p−q, k = gcd | Jablan 2001 |
| Break at a crossing of two *different* components | always −1 | Jablan 2001; Wackrill 2006; Mercat (Square-motives forum, 2009) |
| Break at a *self*-crossing | +1 or 0 depending on which smoothing | Jablan 2001; Wackrill 2006 (exact test, §5.3); Glassner P2 arrowhead rule |
| Type-0-only designs: toggling one break | exactly ±1, never 0; parity law #components ≡ gcd(p,q) + #breaks (mod 2) | **(derived, §2.4)**; consistent with Schlatter Thms 3–4 and hanzi-knot's tested "±1 law" and "parity law 环数 ≡ N + 墙数" |
| Every Celtic diagram is alternating | local proof | Gross–Tucker Thm 3.1 |
| Every alternating link is Celtic; every link is Celtistic | Celtification algorithm | Gross–Tucker Thm 3.10, 3.11 |
| Rational links ⊂ RG[p,2] | all 2-bridge links from two-row grids | Jablan 2011 Thm 3 |
| Mosaic number | m(L) = p + q of minimal RG[p,q] | Jablan 2011 Thm 4 |
| Celtic area / depth bounds | CA ≥ 2·crossings + 4; CD ≥ 4 for non-trivial knots | Gross–Tucker Prop. 4.1 |
| Count of minimal-mirror monolinear designs | Baron's formulas; e.g. 52 for 6×3 with 2 edge-incident mirrors | Jablan 2001 Enumeration page |
| Monolinearity parity obstructions (horizontal type-0 mirrors only) | even-even-even and odd-odd-odd designs cannot be monolinear | Schlatter 2005 |
| Lunda colouring | numbering mod 2 along a monolinear curve gives a 2-colouring with local equilibrium | Gerdes 1996/1997/1999 |

### 2.3 How Wackrill's test, Glassner's arrowhead rule and Jablan's rules fit together

They are one rule in three dialects. Orient the component(s) through the pivot.
- If the two passages belong to **different components**, any rejoining merges them: −1 (Wackrill case (b); Jablan rule 1; celtic-knot-maker's comment "a break where two different strands cross always makes them one").
- If the **same component** passes twice, the two smoothings differ: the **orientation-coherent** one (in-arm joined to out-arm; Wackrill's "turn to follow the arrow"; Glassner's "join an arrowhead to a tail") **splits** it: +1; the **orientation-reversing** one (in to in; "turn against"; "join up the arrowheads") keeps **one** component with a reversed segment: 0. Wackrill's nature-trail proof: posts 1..m, m+1..n, n+1..p — the coherent shortcut "misses out posts m+1 up to n" (two loops), the reversing turn traverses "n down to m+1" backwards (one loop).
- Glassner's "gotcha": after a 0-change the water now flows the other way on part of the band, so **relabel before the next test**. His Part 2 sentence "Replacing X-tiles with T-tiles either preserves the band count or bumps it up by one" is written for a single-band design; in general the change is −1, 0 or +1.

### 2.4 Why type-0-only designs obey an exact ±1 law (derived)

hanzi-knot (README read) asserts and unit-tests a "±1 law: any single wall add/delete changes the loop count by exactly ±1, never 0" and a parity law "loops ≡ N + walls (mod 2)" — stronger than Wackrill's −1/0/+1. The reason is that hanzi-knot's walls occupy only *one* orientation per slot: a `('V',a,b)` wall sits at crossing (2a, 2b+1) and an `('H',a,b)` wall at (2a+1, 2b), i.e. every wall lies along an edge of the N×N *wall grid* whose corners are the primary dots — all walls are type-0 (deletion) barriers. The same restriction is Gerdes' "regular" and Schlatter's "horizontal mirrors between vertical pairs of dots".

*Derivation.* With only deletions, the Tait graph H is a subgraph of the grid P_p × P_q, hence **bipartite**. For a bipartite plane graph, orient every medial strand *counter-clockwise around black vertices and clockwise around white vertices*; at the midpoint of an edge (black u, white v) both prescriptions give the same direction (upward on the right of u = upward on the left of v for a horizontal edge), so the orientation is globally consistent, and at every crossing the two strands pass in parallel (both "upward"). In that orientation the smoothing that keeps strands on their own side of e (the deletion / perpendicular-mirror smoothing) joins in-arms to out-arms, i.e. it is the **orientation-coherent (Seifert) smoothing**, while the contraction smoothing is the reversing one. This is the classical characterisation of *special alternating* diagrams (Tait graph bipartite ⇔ Seifert circles are the chequerboard faces of one colour). Applying §2.3: a deletion toggle therefore always merges (−1) or splits (+1), never 0; hence **#components ≡ gcd(p,q) + #breaks (mod 2)** for type-0-only designs. *Cross-checks*: for odd p every gcd is odd, which reproduces Schlatter Thm 4 (parity opposite to the number of odd columns, since #mirrors ≡ #odd-columns mod 2); for even p, gcd(p,q) ≡ q (mod 2) and the number of interior columns is q − 2, which reproduces Thm 3; for p = q = N it is hanzi-knot's law. The first **type-1** (contraction) barrier added to such a design is orientation-reversing, so it changes the count by −1 (different components) or 0 (same); after contractions the graph is no longer bipartite and only the general three-valued rule applies. I did not find this statement in the fetched sources in this form; treat it as **derived** and unit-test it.

### 2.5 Implementable rules (§2)

1. **Component counting**: trace straight-ahead walks on the medial half-edges (O(E)); or maintain union-find over strand *passages* for incremental merges.
2. **Toggle update**: at pivot π, find the two passages. Different components ⇒ new count = c − 1 for either break type. Same component ⇒ orient it; if the chosen smoothing pairs an in-arm with an out-arm ⇒ c + 1, else ⇒ c. Removing a break is the inverse with the same test (crossing restored: different components ⇒ c − 1; same ⇒ +1 if the straight-through reconnection is coherent, else 0).
3. **Fast path**: if the design (including the one you are about to create) uses only type-0 breaks, skip the orientation test: every toggle is ±1, and parity is gcd(p,q) + #breaks. In particular a single strand is impossible unless #breaks ≡ gcd(p,q) + 1 (mod 2) — hanzi-knot's "parity precheck" (奇偶预检).
4. **Forcing monolinearity** (Jablan's algorithm, as implemented by celtic-knot-maker and hanzi-knot): compute components; while c > 1, pick a pivot where two *different* components cross (guaranteed −1) and break it, preferring pivots that respect the chosen symmetry; if symmetry makes that impossible, relax symmetry for the last joins (celtic-knot-maker `joinStrands` tries each symmetric orbit of pivots in random order and "keep[s] any change that lowers the count", up to four passes, then with `sym = "none"`); hanzi-knot orders candidate operations by an aesthetic cost (open a wall in a stroke → retract an endpoint → extend collinearly → fill an inner hole → bridging wall → single-cell flip) and uses union-find `find` to test "different components" before each single-wall op so that no retrace is needed, falling back to a retrace only for cell flips (assertion: committed traces ≤ 1 + flips). Mercat's manual version: "Put a wall where 2 different threads cross to merge them into one … When one thread is self-crossing, one of the two types of wall will split it into two threads. This way, with little tweaks here and there, you can achieve whichever number of threads you want."
5. **Knot-type bookkeeping** (optional): Jablan's matrix code (rows left→right, columns bottom→top, labels ±1/±2) is a compact canonical serialisation of a rectangular design; RI/RII reductions and the all-over move give a crude simplifier; the Kauffman bracket is a state sum over all-mirror codes.

---

## 3. Cromwell 1993 — status and what can be reconstructed

**Full text: not obtained.** Semantic Scholar (`openAccessPdf.status: "CLOSED"`), OpenAlex (`oa_status: closed`, no repository copy), Springer's PDF URL (JavaScript challenge), Google Books API (429 rate-limit), CiteSeerX (404), scholar.archive.org (bot wall), Cromwell's Liverpool pages (live site 404; Wayback captures of `liv.ac.uk/~spmr02/` from 2015 and his publication list from 2009 fetched — the list gives the citation and the *Mathematical Conversations* reprint and offers copies "by e-mail", but links PDFs only for his arc-presentation papers). The 2008 follow-up is described by Gross & Tucker as constructing "Celtic knots by replacing crossings in basic plaitwork".

**What Seaton 2026 (arXiv:2602.00178, PDF + HTML read) establishes about it.** Cromwell treats a knotwork border as a **two-sided frieze**: "parts of the pattern seem to our senses to live just above the two-dimensional page, and other parts appear to live just below it". There are 31 two-sided frieze groups; Seaton uses Cromwell's labels p∗∗∗ (he writes P): position 2 = behaviour about the frieze axis a, 3 = about the in-plane perpendicular b, 4 = about the normal c; symbols 1 (none), m (reflection in the plane perpendicular to the axis), a (glide), 2 (half-turn), 2′ (screw, position 2 only), 2̃ (roto-reflection, position 4 only). Two exclusions: (i) "Because of such crossing points, a knotwork frieze cannot exhibit reflection symmetry across the frieze plane" — the 7 groups p∗∗m; (ii) "The knotwork retains a strict alternating structure when strands cross. Cromwell used this feature to argue that fourteen other of the remaining twenty-four … cannot be realised"; (iii) "He showed one or more examples for each of the remaining ten, either adapted from historical artefacts such as The Book of Kells or Celtic stonework, or of his own devising." Seaton's Table 1 (read from the arXiv HTML):

| Realisable in Celtic knotwork (10) | Excluded by alternation (14) | Excluded by no-mirror-across-plane (7) |
|---|---|---|
| p111, p112, p1a1, p11 2̃, p2′11 (also realisable in hitomezashi); p121, p1(2/a)1, p211, p222, p2′22 (Celtic only) | p11a, p11(2/a), p1m1, pm11, p(2′/m)11, p2′ma, pmm2, pma2 (hitomezashi can do these); p2aa, p(2/m)11, p1(2/m)1, pm2a, pmma, pmaa (neither) | p11m, p2mm, p11(2/m), p2′am, pm2m, pmmm, pmam |

("(2/a)" etc. denote two stacked symbols in one position.) Totals 10 + 14 + 7 = 31. Reading of the alternation exclusion: every excluded group contains an in-plane mirror m or glide a in position 2 or 3, or a vertical-mirror-type symmetry combined with a half-turn; a mirror in the frieze plane's perpendicular planes maps an over-crossing to an under-crossing of the same crossing unless accompanied by a flip of the frieze, which only 2′, 2 and 2̃ supply.

**Other facts attributed to the 1993 paper by papers that were read:** a p×q panel "must have an even number of horizontal strings in order to close up (a p×q panel has 2p strings)" (Fisher & Mellor §2.2, citing [3]); the gcd rule for panels is "well known" and cited to Bain and Cromwell (F&M §2.1); he encodes breaks as removals of crossings from the plait with rejoining (G&T; A&T "explored symmetries of celtic knot friezes"); Jablan: "The symmetry of such curves is used for the classification of the Celtic frieze designs by P. Cromwell." Nothing read attributes a component-count theorem for *broken* panels to him.

---

## 4. Mercat's remaining tutorial pages

The English tutorial index (`-Celtic-Knotwork-The-ultimate-.html`) lists nine articles — 1 Introduction, 2 The basics, 3 Exercises, 4 Answers, 5 Walls, 6 Square motives, 7 Extraction, 8 Encapsulation, 9 Entanglements — plus a *Contributions* section (Guest book, FAQ, Gimp Tutorial, Joseph Savina, **How many strings?**, A tattoo by Peter) and a printable poster PDF. The French section has the same nine plus French-only Contributions: *Nombre de brins*, **Doubler, tripler…**, **Emmêler des nœuds**, *Déformer par une application conforme*, and school/exhibition reports. Pages read this pass are summarised below; Introduction, The basics, Walls, Extraction and Entanglements were covered earlier (the Walls and Extraction pages were re-read for §1).

**3. Exercises / 4. Answers** — http://www.entrelacs.net/Exercises.html, http://www.entrelacs.net/Answers.html
- Exercise sheets of small graphs (also in K3D format); the four steps restated: crossing at each edge midpoint; connect "using the maze"; over/under "with the guide"; "widen the road, first the bridges". Mantras: "One edge = one crossing"; "Follow the wall, turn the corner, follow the wall", or equivalently "turn right/left/right/left … in zig-zag at every step when following edges".
- To tidy a freehand knot, extract its graph, straighten the graph, redraw. Software recommended (2011): KnotsBag, David Legland's knotwork program (`dlegland.fr/knotwork`), Abbott's K3D.

**6. Square motives** — http://www.entrelacs.net/Square-motives.html
- Answer sheet for the Walls exercise: "Take this as a collection of patterns, put together, it is not supposed to look nice as a whole." Two further square exercises with solutions; the same exercise on a triangular lattice.
- Forum (26 Sep 2009), the **component-count rules in his words**: "the number of threads in a rectangular plate is the greatest common divisor of the width and the height … Put a wall where 2 different threads cross to merge them into one. Change a wall between 2 different threads will merge them into one, whether you flip the wall or you change it into a crossing. When one thread is self-crossing, one of the two types of wall will split it into two threads."

**8. Encapsulation** — http://www.entrelacs.net/Encapsulation%2c29.html (full procedure)
- Motivation: assembling four triangles (trefoils) into a cross by hand "requires a lot of fine hand tuning"; five such crosses into a bigger cross is worse.
- **Duality**: extract the graph with vertices in the *black* regions instead of the white; "the infinite region has to be split into several vertices and these vertices are symbolically fused together by a continuous wall surrounding the whole knot." Without the knot: "The vertices of the dual graph are in the middle of the faces of the original graph and its edges are transverse to each edge." Triangular and hexagonal lattices are dual.
- **Boxing procedure**: (1) take a motif's graph; (2) form its dual — "the knot is completely inside a box, a triangular capsule"; (3) tile the target area with copies of the capsule ("draw a square, add its two diagonals to make four triangles, copy the dual motif inside each triangle"); (4) "open some edges in the walls so that the trefoils melt into one"; (5) bigger designs by stacking capsules ("simply stack five square such as that one and open some doors"). Second example: a triangular-lattice motif → its dual → a five-branched star.
- Rules clarified in the forum: the dual is drawn "with one black zone on each side" of each edge; "Once you get it into a graph, the dual and the primal behave exactly the same … Except that the dual is boxed in walls … boundary edges are walls, don't put crossings there"; you "don't need the primal graph, once you've got the dual", but having both "help[s] you to layout neatly your threads … you have to turn around both corners, around the primal vertices and around the dual one".
- In §1 terms: the capsule is Gross–Tucker's outer-grid model with its border contracted, and Glassner's perimeter breaklines.

**How many strings?** — http://www.entrelacs.net/How-many-strings.html (English translation of *Nombre de brins*, 8 Nov 2009)
- Builds the gcd rule from examples: a square with p vertices per side has p strings; a 2×n row gives "1, 2, 1, 2… depending on the parity of n"; hence gcd(p,q): "12×9 will yield 3 strings … 4×5 … a single string … 6353×8527 will have a unique, very very long string!"
- Triangles: "an equilateral triangle with p vertices on its side will have (p+1)÷2 strings. The triangle, with 2 vertices, is associated with the trefoil knot."
- With walls: "a new wall forbidding a crossing between two disjoint strings will actually fuse them into one! Whereas a wall breaking a self-crossing can do two things, depending on the type of wall … it splits the string in two or it doesn't. Therefore it is easy to tailor the number of strings to your needs: do as you want and at the end, put some inconspicuous walls here and there."
- Open problem he poses (statistical mechanics): "given a probability for an edge to become a wall, like in the percolation or dimer models, what is the distribution of the connected components, its average number, the average size of a typical component?" — directly relevant to a density parameter (§5.4).

**FAQ** — http://www.entrelacs.net/FAQ.html
- His drawings and texts are under the **GNU FDL**, reusable "even for commercial purposes" with attribution (photos excluded).
- The technique is "common knowledge in mathematical circles … as old as Knot theory itself. Special cases of it were known in artistic circles as well, like on the square grid"; in the manuscripts "you can see the vertices of the graph *and* its dual at the same time, and walls being sketched between them." Reading list: G. Bain, Meehan, Iain Bain, Megaw, Courtney Davis, Laing, Raftery/Duval.

**Doubler, tripler…** (French only) — http://www.entrelacs.net/Doubler-tripler.html — splitting a "fat" strand into parallel bands
- Into **three**: at every crossing of the fat strand "add two vertices … i.e. cut each edge involving it into three, and add a wall along the fat strand connecting one of these extra points to the next, on each side."
- Into **two** is harder (a special case of *Emmêler*): the fat strand divides the plane into inside/outside by parity; "replace the graph in the 'inside' zones by the dual graph … add a vertex at each crossing of the fat strand (cut each edge involving it in two) and add a wall along the fat strand … on one side only."
- General: "to cut the fat strand into n parallels, divide each edge involved into n small pieces and make n−1 walls along the fat strand." He warns elsewhere that split strands "have an ugly effect on the graphs" — a last-touch adjustment, not a bulk pattern.

**Emmêler des nœuds** (French only) — http://www.entrelacs.net/Emmeler-des-noeuds.html — merging two knots
- Needs the first knot's graph *and* its dual ("a red and green pair of dual graphs"). (1) Lay the second knot's *projection* on top, "so as never to cover a crossing of two dual edges"; (2) its strand cuts the plane into "even" and "odd" zones by crossing parity from the exterior; (3) "Keep the red graph for the even zones and take the green graph for the odd zones"; (4) "Add a pair of edges between all neighbouring red and green vertices"; (5) optionally add edges for the second knot's own crossings.
- This is the primal/dual-switching trick that makes an arbitrary closed curve into a strand of the design — the graph-model counterpart of Kaplan & Cohen's image spines.

**Déformer par une application conforme** (French only) — http://www.entrelacs.net/Deformer-par-une-application.html
- Conformal maps (inversion, exp, log, spirals) turn a plain braid into complicated-looking ones. Forum with Géraud Bousquet (KnotsBag): mapping Bézier anchors *and* control points breaks tangent continuity because "the image of a Bézier curve by a conformal map is not in general a Bézier curve"; tangents must be transformed by the derivative f′(z) = r·e^{iθ} — rotate each tangent direction by the local θ and rescale by r.

**Lattice recommendations** (Walls, Square motives, Extraction, Encapsulation combined)
- Start from lattices: square, triangular, hexagonal ("you obtain an hexagonal lattice by erasing half of the edges of a triangular lattice"; they are dual).
- "If you have only lattices, then you will produce only boring braids … You've got to disturb that a bit" with walls; practise on "ladders of squares or triangles" producing "patterns, of length two or three, that you can repeat along a ladder."
- "Don't hesitate to add 'useless' new edges that you will slash or close"; "It [is] often more convenient to put an edge and slash it in order to have a well balanced graph … rather than having a hollow graph that doesn't stand firm on its legs"; "Don't hesitate to split a large zone … into 2 vertices, connected by a thick wall (meaning they really are the same vertex)." In graph terms: keep the *drawn* graph regular (good for curve geometry) and push irregularity into edge states.

---

## 5. Random generation and local update rules

### 5.1 Antonsen & Taalman 2021 — exact definitions and counts

(PDF read; the extracted text had a digit cipher which decodes consistently: 2⁷ = 128, (2⁴+2⁵+2⁴+2⁷)/4 = 48, 3⁷ = 2187.)
- **Grid**: points (x,y), 0 ≤ x ≤ 2m, 0 ≤ y ≤ 2n; primary (even,even), secondary (odd,odd), pivot (x+y odd). "The choices of vertical, horizontal, or absent breaks at these pivot points completely determines a unique celtic design." **Closed designs**: "all the pivot points along the boundary have type-0 breaks."
- **Construction**: "shoot a billiard ball at a 45 degree angle … whenever you encounter a break, you 'bounce off' … such curves are also called mirror curves [Gerdes]"; a closed path is a **band**.
- **Type-1 designs** (all interior breaks type-1) are "highly recommended when starting out"; 3×2 type-1: 7 pivots, 128 designs, **48** classes under D₂ (Burnside), **41 connected**. With both types: 3⁷ = 2187 designs → **648** classes, **293 connected**.
- **Connected**: "you cannot separate them into two pieces with a closed curve" (non-split diagram).
- **Tail**: "a design has a tail exactly when at least three breaks start forming a square. … a tail is part of a band that has one of three shapes: a **donut** (caused by four breaks in a square), a **twist** (caused by three breaks of a square, in any orientation), or a **sink** (where exactly one break in a square has been flipped, in any orientation). This definition of a tail is similar to, but not exactly the same as, the one used in [Cromwell 2008]." (As I read the figures: the "square" is the ring of four pivots around one dot; four same-type breaks around a dot isolate a tiny unknotted ring.)
- **Ladder**: "consecutive breaks alternating between type-0 and type-1 that extend all the way from the top to the bottom (or from the left to the right)"; such designs are "a 'stretched-out' version of an equivalent 2×2 design".
- **Reduced** = connected, tail-free, ladder-free. 3×2 pipeline: 648 → discard **355** disconnected and **250** with tails → **43** → discard **8** ladders → **35 reduced**, of which **19 single-band**, **9 symmetric**.
- 4×3: 17 pivots; 2¹⁷ = 131,072 type-1 designs → **33,408** classes; 3¹⁷ = 129,140,163 designs → **32,319,486** classes; type-1 reduced single-band: **2,533**, of which **184** symmetric. 3×3 type-1: **175** reduced, **94** single-band. 2×2: 3⁴ = 81 designs → **21** classes.
- Hamming graphs (designs adjacent if they differ at one pivot) organise the space; symmetric subsets are "highly disconnected … changing a choice of break at any pivot point is likely to remove at least one of the symmetries."
- Closing remark: "we can use our filtering conditions and the software tool written by the first author to produce examples of particularly pleasant celtic designs of any size … one hundred randomly generated 3×6 reduced designs with rotational symmetry" (site `rant.codes/celtic` — unreachable, transport error).

### 5.2 Glassner — exact statements

- **Part 1 band count**: "Bain stated that if the number of horizontal and vertical cells in the primary grid … are relatively prime, the result will be a single band. If the numbers have a common factor, you'll get several bands." "Sometimes breaklines will increase or decrease the number of bands … If you have a primary grid of x by y cells, you can create up to xy bands. Of course, the minimum number of bands is 1." Band labelling by recursive flood over cell edgecodes.
- **Part 2 arrowhead rule**: "Suppose the band is a pipe carrying water. You can pick an arbitrary direction for one piece of the band, then just follow the flow of water forward, marking the segments as you go … the directed skeleton. … if you join up the arrowheads, you get a single band. If you join an arrowhead to a tail, you get two bands. … As long as the labeling stays consistent throughout the design, you can simply use the arrowhead rule to replace any intersection. One 'gotcha' … after a replacement, you'll always need to relabel at least some of the band because now the water is flowing in the opposite direction." Reverse (adding a crossing to a snake without raising the count): "Find any T-tile where the bands are going in opposite directions and replace it with an X-tile."
- **Jigsaw tiles**: "the only way to keep the directional flow correct is to rely on the outer-border tiles to force proper patterns. … This can lead you down dead ends. You add tiles according to the rules, but then you reach a state where you just can't add any more. Then you have to pull up some of the tiles and backtrack … My tiles are like that too." Tiles are one-sided: "you can rotate them, but don't flip them over."

### 5.3 Wackrill 2006 — the exact local test (PDF read)

Classify the crossing to be removed: (a) a loop crosses itself, (b) two different loops cross. For (a), add arrows along the loop from the crossing back to itself; the crossing then "resembles an 8 crossing or an ∞ crossing". Gaps are "horizontal" `)(` or "vertical". Table 1: 8-crossing + vertical gap ⇒ 1 extra loop, + horizontal ⇒ none; ∞-crossing ⇒ the reverse. Her single-question form (Fig. 5): **"Does your turn follow the arrow direction or go against it? Turning to follow makes one extra loop while turning against makes no extra loops."** Case (b): "either type of gap will amalgamate the crossing loops to make one loop … the replacement will reduce the number of loops in the design by one." She notes "The analysis can be applied to any knot or link."

### 5.4 Density and symmetry parameters in shipped tools (verified from pages/sources)

| Tool | Density parameter | Symmetry | Seed | Single-strand |
|---|---|---|---|---|
| flypig Celtic Knots | **Weirdness** "between 0.0 and 1.0 that determines the proportion of non-crossing tiles. Choose 0.0 for a traditional Celtic knot" | "Symmetrical: … 180° rotational symmetry" | yes | — |
| MrBenGriffin `Knot` | `--straights` "Balance between Twists and Straights. 0.0 = twists, 1.00 = straights (default 0.2)"; `--zoo` twists vs zoomorphs; `--connectivity` "Slightly adjusts connections. Larger numbers make longer threads (default 12)"; workers `M` Miner "builds corridors", `S` Spiral, `F` Filler "is a full network" | `-s {N,H,V,F,R}` none / horizontal mirror / vertical mirror / 180° flip / 90° rotation (square only); `--border`; `--htile/--vtile` | `-r` ("non-zero … always get the same knot") | — (maze-derived) |
| LaserBurn Celtic Knot Generator | Random pattern: "Breaks chosen by the random seed, at the **density** you set, repeated by mirror or rotation symmetry … a small, highly symmetric panel has fewer to choose from"; preset families Plait / Chain / Rings / Crosses / Carpet page | mirror or rotation | yes | "strands readout … 1 means a single endless strand"; rejection: "a loop that crossed nothing would fall out of the sheet, so the generator never leaves one" |
| celtic-knot-maker (source read) | `density` 0–100 → number of walls n = round(density/100 · W · H / 10); each wall is a run of 1–3 collinear breaks of one type, starting at an interior grid point, copied through the mirror group | `sym` four / lr / tb / none (also applied to manual edits) | LCG `rng(seed)` | `single` → `joinStrands` (greedy orbit search, §2.5) |
| hanzi-knot | n/a (walls from glyph bitmap) | — | — | parity precheck + union-find merge loop (§2.5) |
| Blender celtic-knot (Newgas) | README read gives only "tweak the generation parameters"; the "Twist Proportion" name comes from the earlier survey **(parameter name unverified this pass)** | — | fixed seed (earlier survey) | — |

### 5.5 Recommended random-generation procedure (with provenance)

1. **Pick the panel** p × q; if a single strand is wanted, prefer gcd(p,q) = 1 so the base plait is already monolinear (Bain via Glassner; Fisher–Mellor; Gerdes).
2. **Density** d ∈ [0,1] = fraction of the 2pq − p − q interior pivots to break (flypig "weirdness", LaserBurn "density", Knot `--straights`). Mercat's percolation question says the component distribution as a function of d is open; A&T's counts show that at full enumeration most designs are disconnected or tailed, so expect heavy rejection at high d.
3. **Place breaks as short walls**, not isolated pivots: runs of 1–3 collinear same-type breaks (celtic-knot-maker), Mercat's "patterns of length two or three", Glassner's "a single breakline can change the nature of an entire piece", LaserBurn's structured families. Start with type-1-only (A&T: "highly recommended") or type-0-only (Gerdes "regular"; gives the ±1 fast path of §2.4); mix both for carpet-page texture (LaserBurn "Carpet page: Both kinds of break on offset grids").
4. **Symmetry**: generate on a fundamental domain and replicate under the chosen group — D₁ (H or V), C₂ (180°), D₂ (four-way), C₄/D₄ for squares (Knot N/H/V/F/R; flypig; celtic-knot-maker; LaserBurn; A&T's symmetric filter). Expect a smaller design space (LaserBurn's warning; A&T's disconnected Hamming subgraphs).
5. **Reject** (A&T, LaserBurn): not connected; any dot ringed by ≥ 3 breaks (donut/twist) or a sink; any ladder; optionally any component crossing nothing. Use union-find components and per-dot break counts — all O(E).
6. **Single-strand repair** (optional): Jablan's rule — break (or unbreak) a pivot where two *different* components meet, always −1; choose among such pivots by cost (hanzi-knot) or randomly within symmetry orbits, relaxing symmetry last (celtic-knot-maker). Before searching, check parity if type-0-only (§2.4).
7. **Seed everything**; expose the seed and the final break map (celtic-knot-maker URL state; Knot `-r`; LaserBurn seed).
8. **Incremental edits** afterwards use §2.5 rule 2 (Wackrill/Glassner) so the strand count readout never requires a full retrace.

---

## 6. Remaining full texts

| Paper | Attempted | Outcome | What was learned |
|---|---|---|---|
| Drewes & Klempien-Hinrichs 2000, "Picking Knots from Trees", LNCS 1889 pp. 89–104 (Doyle cites pp. 77–106), DOI 10.1007/3-540-44590-0_12 | Bremen `~drewes/` (404); Umeå staff page (read; publication list begins 2017); `people.cs.umu.se/~drewes/` (404; only the *Grammatical Picture Generation* book page is live); OpenAlex (closed, no repository copy) | **not obtained** | nothing beyond the earlier note (tree-based collage grammars) |
| Browne 1998, "Font Decoration by Automatic Mesh Fitting", EP/RIDT'98, LNCS 1375, DOI 10.1007/BFb0053260 | cambolbro.com publications page (404; home page read, no list); OpenAlex lists a CiteSeerX copy sourced from `pubs.doc.ic.ac.uk/font-mesh-fitting/font-mesh-fitting.pdf` (now 404) | **not obtained** | — |
| Doyle & Semwal 2013, "Computational Celtic Canvas for Zoomorphs and Knotworks", WSCG 2013 pp. 143–150, hdl 11025/10604 | DSpace landing page read; `Doyle.pdf` downloaded (8 pp.) and read | **obtained** | Mirror-curve generator with "a density of a one cord per square"; cord exits coded as Moore-neighbourhood **chain codes**; a **lattice-gas automaton** particle "interprets a break as a 45-degree direction change. Angles are additive. Addition of random moves can provide more variety"; a mobile cellular automaton walks each guide curve reserving over/under at intersections — "If … the needed reservation is already taken, the solution fails … if the design contains tangles, a solution may not exist"; curve segments indexed by the turn taken on exiting a cell, fitted by evolutionary search on irregular grids; zoomorphs via "sleeves" fitted to line art. New leads in its references: **K. Fung, "Celtic Knot Generator", BSc thesis, Univ. of Bath, 2007**; **C. Larboulette, "Celtic Knot Colorization based on Color Harmony Principles", Computational Aesthetics 2007**; R. Doyle, PhD thesis *Computer Generated Celtic Canvas*, UCCS 2008 **(all unfetched)** |
| Parks 2004, MSc thesis, Texas A&M, hdl 1969.1/452 | handle redirect and OAKTrust both 403; OpenAlex full-text search found nothing | **not obtained** | — |
| Gerdes 2008 (Wikipedia's reference for Meehan's triple grid) | Wikipedia raw wikitext of *Aidan Meehan* fetched | **identified**: *Lunda Geometry: Mirror Curves, Designs, Knots, Polyominoes, Patterns, Symmetries*, Lulu, 2008, ISBN 978-1-4357-2629-1, p. 161 | = re-issue of Gerdes 1996; its Celtic chapter is the likely source of the "regular mirror curve" / triple-grid link **(contents unverified)** |
| Jablan et al. 2012 "Knots in Art" (MDPI) | /htm, /pdf, landing (all 403) | **not obtained**; arXiv:1106.3784 by the same authors read instead | see §2 |
| Radović & Jablan 2013 "Mirror-curve codes" | doiserbia (transport error) | **not obtained** | — |
| Kaplan & Cohen 2003 | diglib.eg.org PDF (12.7 MB) re-downloaded to settle §0.2 | **obtained** | §3.6 quoted in §0 |

---

## 7. Bibliography (this supplement)

- Antonsen, R.; Taalman, L. "Categorizing Celtic Knot Designs." *Bridges 2021* pp. 87–94. https://archive.bridgesmathart.org/2021/bridges2021-87.html (PDF read).
- Cromwell, P. R. "Celtic knotwork: Mathematical art." *Math. Intelligencer* 15(1):36–47 (1993). DOI 10.1007/BF03025256. **Closed**; reprinted in *Mathematical Conversations* (Springer 2001). Publication list (Wayback 2009): http://web.archive.org/web/20090306200855/http://www.liv.ac.uk/~spmr02/maths/publns.html
- Cromwell, P. R. "The distribution of knot types in Celtic interlaced ornament." *J. Math. Arts* 2(2):61–68 (2008). (cited by G&T, A&T)
- Doyle, R. B.; Semwal, S. K. "Computational Celtic Canvas for Zoomorphs and Knotworks." *WSCG 2013* pp. 143–150. http://hdl.handle.net/11025/10604 (PDF read).
- Fisher, G.; Mellor, B. "On the Topology of Celtic Knot Designs." *Bridges 2004*; VisMath 7(1) HTML: https://www.mi.sanu.ac.rs/vismath/fisher/ (read).
- Gerdes, P. "On mirror curves and Lunda-designs." *Computers & Graphics* 21(3):371–378 (1997). DOI **10.1016/S0097-8493(97)00015-0** (Crossref record read; text not read).
- Gerdes, P. *Lunda Geometry — Designs, Polyominoes, Patterns, Symmetries.* Universidade Pedagógica, Maputo, 1996; re-issued Lulu 2008, ISBN 978-1-4357-2629-1 **(not read)**.
- Gerdes, P. *Geometry from Africa.* MAA 1999, ISBN 0883857154 (archive.org `geometryfromafri0000gerd_v2b0`, lending-restricted) **(not read)**.
- Gerdes, P. "On the geometry of Celtic knots and their Lunda-designs." *Mathematics in School* 28(3):29–33 (1999) **(not read)**.
- Gerdes, P. "On Lunda-designs and some of their symmetries." *VisMath* 1(1) (1999). https://www.mi.sanu.ac.rs/vismath/paulus/ (abstract page read).
- Gerdes, P. "From Liki-designs to cycle matrices." *VisMath* 4(1) (2002). https://www.mi.sanu.ac.rs/vismath/gerd/ (read).
- Gerdes, P. "m-Canonic mirror curves." *VisMath* 4(1) (2002). https://www.mi.sanu.ac.rs/vismath/gerd1/ (read).
- Glassner, A. "Celtic Knotwork, Part 1 / Part 2." *IEEE CG&A* 19(5):78–84; 19(6):82–86 (1999). PDFs from https://glassner.com/homepage/research/ieee-cga-columns/ (read).
- Gross, J. L.; Tucker, T. W. "A Celtic Framework for Knots and Links." *Discrete Comput. Geom.* 46(1):86–99 (2011). DOI 10.1007/s00454-010-9257-0. Author preprint (version 11 Mar 2010): http://www.cs.columbia.edu/~gross/research/CeltFrameGT-DCG.pdf (read in full).
- Jablan, S. V. "Mirror generated curves." *Symmetry: Culture and Science* 6(2):275–278 (1995) **(cited only)**.
- Jablan, S. V. "Mirror curves." *Bridges 2001* pp. 233–246; VisMath 3(2): https://www.mi.sanu.ac.rs/vismath/mir/ (all pages read).
- Jablan, S.; Radović, Lj.; Sazdanović, R.; Zeković, A. "Mirror-Curves and Knot Mosaics." arXiv:1106.3784v2 (2011) (read in full).
- Jablan, S.; Radović, Lj.; Sazdanović, R.; Zeković, A. "Knots in Art." *Symmetry* 4(2):302–328 (2012). DOI 10.3390/sym4020302 **(403; not read)**.
- Kaplan, M.; Cohen, E. "Computer Generated Celtic Design." *EGSR 2003* pp. 9–19. DOI 10.2312/EGWR/EGWR03/009-019 (PDF re-read for §3.6).
- Kuriya, T. "On a Lomonaco–Kauffman Conjecture." arXiv:0811.0710 (2008) **(cited only)**.
- Lee, H. J.; Ludwig, L.; Paat, J.; Peiffer, A. "Knot mosaic tabulation." *Involve* 11(1):13–26 (2018) **(cited only)**.
- Lomonaco, S. J.; Kauffman, L. H. "Quantum Knots and Mosaics." *Quantum Inf. Process.* 7(2–3):85–115 (2008). arXiv:0805.0339 (abstract read).
- Mercat, C. *Celtic Knotwork: the ultimate tutorial.* http://www.entrelacs.net — pages read this pass: index, Exercises, Answers, Walls, Square motives, Extraction, Encapsulation, Contributions (EN and FR), How many strings?, FAQ, Doubler-tripler, Emmêler des nœuds, Déformer par une application conforme.
- Radović, Lj.; Jablan, S. "Mirror-curve codes for knots and links." *Publ. Inst. Math.* 94(108) (2013). DOI 10.2298/PIM1308181R **(not read)**.
- Schlatter, M. D. "How to Create Monolinear Mirror Curves." *VisMath* 7(2) (2005). https://www.mi.sanu.ac.rs/vismath/schalatter/ (read). Also "Permutations in the Sand", *Math. Mag.* 77(2):140–145 (2004) **(cited only)**.
- Seaton, K. A. "Interleaved Friezes: Celtic Knotwork and Hitomezashi." arXiv:2602.00178 (2026; for Bridges 2026) (PDF and HTML read).
- Thurston, H. A. "Celtic Interlacing Patterns and Topology." *Science News* 33 (Penguin, 1954) **(unverified; venue confirmed via archive.org holdings of nos. 25, 28)**.
- Wackrill, P. "Celtic Knotwork and Knot Theory." *Bridges 2006* pp. 521–524. https://archive.bridgesmathart.org/2006/bridges2006-521.html (PDF read).
- Tools (pages/sources read): flypig https://www.flypig.co.uk/celtic ; MrBenGriffin/Knot README; evoluteur/celtic-knot-maker README and `js/celtic.js`; LaserBurn https://www.laserburnai.com/tools/celtic-knot-generator ; Zhiyao-Yan/hanzi-knot README; BorisTheBrave/celtic-knot README.

---

## 8. What is still unobtainable

1. **Cromwell 1993** full text (closed at Springer; no repository copy; author offers e-mail copies). Reconstructed from Seaton 2026, Fisher–Mellor, Gross–Tucker, Antonsen–Taalman, Jablan.
2. **Gerdes' books** (*Lunda Geometry* 1996/2008; *Geometry from Africa* 1999; *Sona Geometry*) and his 1997 C&G paper and 1999 *Mathematics in School* article — only abstracts, citing descriptions and his VisMath papers were readable. The gcd theorem, the mirror model, regular curves and the Lunda local properties are confirmed through those; the exact text of his Celtic chapter is not.
3. **Jablan et al. 2012 "Knots in Art"** (MDPI 403) and **Radović–Jablan 2013** (doiserbia down); **Jablan–Sazdanović *LinKnot*** chapter.
4. **Drewes & Klempien-Hinrichs 2000**, **Browne 1998**, **Parks 2004** full texts (404/403/closed).
5. **Thurston 1954** (Penguin *Science News* 33) — item not digitised.
6. **Antonsen's generator** at rant.codes/celtic (unreachable); **Lee–Ludwig mosaic tabulation**; **Fung 2007** Bath thesis; **Larboulette 2007**; **Doyle 2008** PhD thesis.
7. The Blender add-on's parameter names (API 403 for the repo listing; README has no parameter table).
8. Google Books previews (API rate-limited) for *Mathematical Conversations* and Gerdes 2008.
