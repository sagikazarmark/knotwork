# Celtic Knots: Terminology, History, Construction and Mathematics

*Research note for the `knot` project. Compiled 2026-10-24 from primary and high-trust secondary sources; every non-trivial claim carries a link. Claims that could not be checked against a fetched source are marked **(unverified)**. See §7 for the full list of what was and was not verified.*

---

## 0. Two corrections to the brief

Before anything else, two attributions in the research brief turned out to be wrong and are worth flagging because they affect how you cite things:

1. **"Computer Generated Celtic Design" (2003) is by Matthew Kaplan and Elaine Cohen of the University of Utah, not Craig S. Kaplan of Waterloo.** The DBLP/ACM record reads "Matthew Kaplan, Elaine Cohen: Computer Generated Celtic Design. Rendering Techniques 2003: 9–19" and the project URL was `cs.utah.edu/~kaplan/npr/knots/` ([NPR literature index entry](https://isgwww.cs.uni-magdeburg.de/~stefans/npr/entry-Kaplan-2003-CGC.html); [Crossref record of the 2004 follow-up citing it](https://api.crossref.org/works?query.title=Computer+Generated+Celtic+Design&query.author=Kaplan&rows=3)). Craig Kaplan's Waterloo publication list contains no Celtic-knot paper ([cs.uwaterloo.ca/~csk/publications](https://cs.uwaterloo.ca/~csk/publications/)); his work in this area is on Islamic star patterns, which Mercat points to for comparison ([entrelacs.net Introduction](http://www.entrelacs.net/Introduction%2c4.html)).
2. **George Bain's 1951 book was published by W. MacLellan, Glasgow**, per the catalogue note on the Dover reprint ("Reprint of the 1951 ed. published by W. MacLellan, Glasgow", [archive.org item](https://archive.org/details/methodsofconstru00bain)). Wikipedia's "Constable Press" attribution ([Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot), ref 2) appears to be an error.

---

## 1. Definition and terminology

A **Celtic knot** (Irish *snaidhm Cheilteach*) is a stylised graphical representation of a knot or link used for decoration, characteristic of the Celtic and Northumbrian strands of **Insular art**; most are closed ("endless") and many derive from basket-weave plaits ([Wikipedia: Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot)). In art history the broader term is **interlace**: bands or portions of motifs "looped, braided, and knotted in complex geometric patterns, often to fill a space" ([Wikipedia: Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art))).

Working vocabulary, with the sense used in the literature:

| Term | Meaning | Source |
|---|---|---|
| **Plait / plaitwork** | A regular, unbroken over-under weave of cords on a rectangular grid — "braided and interlaced patterns, called *plaits* in British usage, first appeared in late Roman art". The basic plaitwork panel is "a square grid with *p* rows and *q* columns", every crossing present. | [Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art)); [Fisher & Mellor 2004 §2.1](https://www.mi.sanu.ac.rs/vismath/fisher/) |
| **Knot / knotwork** | A plait that has been **broken and rejoined**. Bain characterised early Insular knotwork as "broken and rejoined braids"; Wikipedia: "the broken and reconnected plait work that is characteristic of true knotwork". | [Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art)) citing Bain 1973 p. 29; [Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot) |
| **Cord / strand / ribbon / thread** | The band itself. "Strand" and "component" are used for a single closed loop; "ribbon" for the thickened rendering. Mercat uses "thread" for the centreline and "inflate" for widening it into a ribbon. | [Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/); [entrelacs.net Basics](http://www.entrelacs.net/The-basics.html) |
| **Crossing** | Where two strands pass; one is **over**, one **under**. | all |
| **Alternating (over-under) weave** | "As we travel along one strand, the crossings alternate between over- and under-crossings." Traditional knotwork is alternating with very rare exceptions. | [Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/); [thinkythings: General properties](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-general.html) |
| **Break / breakline / wall / barrier** | Removing a crossing of the plait and rejoining the four strand-ends "in one of the other two possible ways (top to top and bottom to bottom, or right to right and left to left)". Mercat calls them **walls** that "bar the door" of a crossing, either **splitting** it or **closing** it. | [Fisher & Mellor §2.1](https://www.mi.sanu.ac.rs/vismath/fisher/); [entrelacs.net Walls](http://www.entrelacs.net/Walls.html) |
| **Primary / secondary / tertiary grid** | Nested dot lattices used in manual construction. Meehan is credited with "the triple grid format" (1974). Iain Bain's method uses graph-paper units with dots at the ¼ and ¾ points. | [Wikipedia: Aidan Meehan](https://en.wikipedia.org/wiki/Aidan_Meehan); [thinkythings: 4-cord method](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-4cord.html) |
| **Dot grid** | The array of pencil dots from which diagonals are drawn; see §3.1. | same |
| **Closed loop / component / endless knot / unicursal** | A closed strand. A design with one component is a *knot*, otherwise a *link*; "the best examples of knotwork are a single, continuous cord" (ideal, not rule). | [Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/); [thinkythings](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-general.html) |
| **Mirror / rotational symmetry** | Cromwell analysed knotwork borders as strip (frieze) patterns, i.e. by their symmetry group. | Fisher & Mellor citing [Cromwell 1993](https://doi.org/10.1007/BF03025256) |
| **Border / panel / carpet page** | Panel = rectangular filled area; border = repeating strip; carpet page = a manuscript page of pure ornament, "a characteristic feature of Insular manuscripts". | [Wikipedia: Insular art](https://en.wikipedia.org/wiki/Insular_art) |
| **Zoomorphic** | Interlace whose ribbons terminate in or are formed from animal bodies — "typically the long 'ribbons' eventually terminate in an animal's head"; Germanic Style II animal ornament. | [Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art)); [Lindisfarne Gospels](https://en.wikipedia.org/wiki/Lindisfarne_Gospels) |
| **Key pattern, spiral, step pattern** | The sibling motifs of Insular ornament, "dominant motifs in Celtic art before the Christian influence"; Bain's book covers interlace, spiral and key patterns together. | [Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot); [George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist)) |
| **Tait graph / medial graph** | The planar graph whose edges correspond one-to-one with crossings: "The planar graph (with signed edges) associated with a regular projection of a link is called its Tait graph." | [entrelacs.net Basics](http://www.entrelacs.net/The-basics.html) |

---

## 2. History

**Late antique origins.** Interlace "had its origins in the late Roman Empire"; knot patterns "first appeared in the third and fourth centuries AD and can be seen in Roman floor mosaics" ([Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot), citing Trilling 2001). Solomon's knot, a two-component four-crossing link, "often occurs in ancient Roman mosaics" ([Solomon's knot](https://en.wikipedia.org/wiki/Solomon%27s_knot)). Coptic manuscripts and textiles of 5th–6th-century Egypt carry "broad-strand ribbon interlace ornament bearing a 'striking resemblance' to the earliest types of knotwork" in Insular manuscripts; whether transmission was direct from the eastern Mediterranean or via Lombardic Italy "is uncertain" ([Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art))). Sullivan (1920) placed the start of "broken and reconnected" plaitwork in northern Italy and southern Gaul, spreading to Ireland by the 7th century ([Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot)).

**Migration-period animal style.** Interlace is "a key feature of the 'Style II' animal style decoration of Migration Period art", found widely across Northern Europe and carried into Italy by the Lombards; it becomes less common on the Continent after c. 700 but "continues to develop in the British Isles and Scandinavia" ([Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art))). The Sutton Hoo finds (early 7th c.) are the benchmark for the Anglo-Saxon side ([Insular art](https://en.wikipedia.org/wiki/Insular_art)).

**Insular art, c. 600–900.** Insular (Hiberno-Saxon) art begins "around 600 with the combining of Celtic and Anglo-Saxon styles"; "one major distinctive feature is interlace decoration" ([Insular art](https://en.wikipedia.org/wiki/Insular_art)). Key milestones, with the dates given by that article unless noted:

- **Durham Gospel Book Fragment** (Durham Cathedral A.II.10), c. 650, "the earliest painted Insular manuscript to survive … This introduces interlace"; Wikipedia's knot article calls it "the earliest example of true knotted designs in the Celtic manner".
- **Book of Durrow**, 650–690, "the earliest surviving Gospel Book with a full programme of decoration", with "ribbon interlace, lattice work, carpet pages".
- **Lindisfarne Gospels** (BL Cotton MS Nero D.IV), produced by Eadfrith at Lindisfarne; the British Library dates it c. 715–720 ([Lindisfarne Gospels](https://en.wikipedia.org/wiki/Lindisfarne_Gospels), note 1). Its carpet pages are "enormously complex, and superbly executed", and its zoomorphic bird-and-beast interlace is adopted from Germanic art.
- **Book of Kells** (TCD MS 58), c. 800, now displayed at Trinity College Dublin ([visittrinity.ie](https://www.tcd.ie/visitors/book-of-kells/)). TCD's digital-collections record for MS 58 is behind a CAPTCHA and could not be fetched.
- **Pictish stones and high crosses** carry the same repertoire in sculpture; Bain "was the first artist to analyse and deconstruct the designs found on Pictish sculpture" ([George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist))). Stone crosses are "a major source of knowledge regarding Celtic knot design" ([Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot)).

**Decline.** "The finest period of the style was brought to an end by … the Viking raids which began in the late 8th century." In England it "merged into Anglo-Saxon art around 900, whilst in Ireland the style continued until the 12th century, when it merged into Romanesque art"; Dodwell holds that in Ireland "the Insular style continued almost unchallenged until the Anglo-Norman invasion of 1170" ([Insular art](https://en.wikipedia.org/wiki/Insular_art)). So "decline after the Norman conquest" is right for Ireland (1170) but the English story ends two centuries earlier. Late Irish metalwork (11th–12th c. croziers, Cross of Cong) shows Viking **Ringerike/Urnes**-style interlace ([Insular art](https://en.wikipedia.org/wiki/Insular_art)).

**Celtic Revival and the construction manuals.** Interest revived in the 19th century; the triquetra's "Trinity knot" reading dates from Petrie (1845) and was already doubted by J. Romilly Allen (1905) ([Triquetra](https://en.wikipedia.org/wiki/Triquetra)). Allen's *Celtic Art in Pagan and Christian Times* (1904) identified "eight elementary knots which form the basis of nearly all the interlaced patterns in Celtic decorative art … Two of the elementary knots are derived from a three-cord plait, and the remaining six from a four-cord plait" ([thinkythings: JRA knots](https://web.archive.org/web/20180130091801/https://www.thinkythings.org/knotwork/jra-knots.html)).

- **George Bain (1881–1968)**, *Celtic Art: The Methods of Construction* (W. MacLellan, Glasgow, 1951; Dover reprint 1973, ISBN 0-486-22923-8). "It had little impact at the time, but on its re-issue … it introduced a generation to Celtic knotwork"; it "was notable for giving detailed instructions on creating similar interlace, spiral, and key pattern designs" ([George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist)); [archive.org](https://archive.org/details/methodsofconstru00bain)). His archive is at Groam House Museum, Rosemarkie.
- **Iain Bain** (George's son, an engineer) wrote *Celtic Knotwork* (1986) and *Celtic Key Patterns*, "intended to simplify the creation of knotwork and keypattern designs by using grid lines and diagonals rather than the mathematical formulae applied by his father" ([George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist)); Open Library confirms a 1986 *Celtic knotwork* and a 1990 *The Celtic Knotwork* edition, [search](https://openlibrary.org/search.json?author=Iain+Bain&title=Celtic+Knotwork)).
- **Aidan Meehan**, *Celtic Design: Knotwork — The Secret Method of the Scribes* (Thames & Hudson, 1991) and the eight-volume *Celtic Design* series; "In 1974 Meehan discovered the triple grid format for creating Knotwork" ([Wikipedia: Aidan Meehan](https://en.wikipedia.org/wiki/Aidan_Meehan)).
- **Andy Sloss**, *How to Draw Celtic Knotwork: A Practical Handbook* (Blandford, London, 1995, 191 pp., ISBN 0-7137-2492-7) ([Open Library edition](https://openlibrary.org/books/OL888944M.json)).
- **Sheila Sturrock**, *Celtic Knotwork Designs* (1997) and *Celtic Knotwork Handbook* (2000) ([Open Library](https://openlibrary.org/search.json?author=Sheila+Sturrock&q=celtic+knotwork)).

**Modern popular culture.** The Celtic-knot tattoo "became popular in the United States in the 1970s and 1980s" ([Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot), citing NPR 2014); an unlicensed derivative of a Bain knot appeared on King Crimson's *Discipline* cover before being replaced by Steve Ball's design ([George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist))).

---

## 3. Construction methods

This is the section that matters for software. There are two families of method: (a) **grid-and-break** methods, descended from Bain, in which you start with a regular plait on a dot grid and insert breaklines; and (b) **graph** methods (Mercat; Kaplan & Cohen), in which you start with an arbitrary planar graph and the knot is its medial. They are equivalent on a square lattice — a breakline is just a deleted or contracted edge — but (b) generalises to any planar graph, any surface, and gives you the mathematics for free.

### 3.1 The classic dot-grid method (Bain → Iain Bain → Meehan)

The traditional sequence as documented from Iain Bain's method ([thinkythings: 4-cord knotwork](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-4cord.html)):

1. Rule a rectangle of unit squares (the example is 2 high × 12 wide). Put a dot at the ¼ and ¾ points along the horizontal centre line of each square.
2. Join dots on opposite sides with 45° diagonals.
3. Extend every *other* set of diagonals beyond the rectangle to form points; the peaks must fall between dots 1–2, 3–4, …, not 2–3, 4–5.
4. Join the points with arches of constant width; arches into corners are **pointed**, not round.
5. Erase the dots.
6. At every intersection erase one cord's lines to create over/under, alternating as you go.
7. Clean up — this is the **plait**.
8. **Break** the plait at chosen intersections by erasing the crossing and reattaching so each cord turns back on itself.

Fisher & Mellor give the mathematician's equivalent: in each cell of a *p*×*q* square grid draw the inscribed diamond (vertices at edge midpoints); "where two of the inscribed 'diamonds' meet, we insert a crossing: if the diamonds are meeting on a vertical line of the original grid, the strand connecting the bottom left to the top right will be on top; if they are meeting on a horizontal line, the strand connecting the top left to the bottom right will be on top" — then erase the grid and thicken into ribbon ([Fisher & Mellor §2.1](https://www.mi.sanu.ac.rs/vismath/fisher/)).

An ASCII sketch of a 2×3 cell panel (primary dots `+` at cell corners, the strand runs along the diamonds; crossings `X` sit at the midpoints of **interior** cell edges only; outer edge-midpoints `o` are where the strand turns back):

```
         o           o           o
   +-----------+-----------+-----------+
   |    /  \   |    /  \   |    /  \   |
   |   /    \  |   /    \  |   /    \  |
 o |  /      \ X  /      \ X  /      \ | o
   |  \      / | \      /  | \      /  |
   |   \    /  |  \    /   |  \    /   |
   +----X------+----X------+-----X-----+     <- interior horizontal edge: 3 crossings
   |   /    \  |  /    \   |  /    \   |
   |  /      \ | /      \  | /      \  |
 o |  \      / X \      /  X \      /  | o
   |   \    /  |  \    /   |  \    /   |
   |    \  /   |    \  /   |    \  /   |
   +-----------+-----------+-----------+
         o           o           o
```

Interior vertical edges: 2 edges × 2 rows = 4 crossings; interior horizontal edge: 1 × 3 columns = 3 crossings; total 7 crossings, and gcd(2,3) = 1 so this is a single-strand knot (§3.7). On this grid a **breakline** is a short wall drawn along a primary grid segment through a crossing; the two strands that would have crossed there instead each bounce off the wall — either "across" the wall or "along" it, which are the two smoothings.

**Meehan's three grids.** Secondary sources credit Meehan with the "triple grid" (primary square grid, a secondary grid of cell-centre dots, and a tertiary grid of edge-midpoint dots that together locate the crossings and the ribbon edges) ([Wikipedia: Aidan Meehan](https://en.wikipedia.org/wiki/Aidan_Meehan), citing Gerdes 2008). I could not consult Meehan's book directly, so the exact definition of each grid is **(unverified)**; the concept — that a square lattice plus its dual plus edge-midpoints is enough to locate every strand, crossing and turn — is exactly the primal/dual/medial triple described below in §3.4.

### 3.2 George Bain's method

Bain's book "describing and illustrating over 200 historical examples" also gives construction instructions ([George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist))). Mercat says of it and Meehan's book: "I love George Bain and Aidan Meehan books, they are great inspirations. But on the theoretical side, indeed, some little things can be added to them" ([entrelacs.net Basics, forum](http://www.entrelacs.net/The-basics.html)). Iain Bain's book exists precisely because his father's method relied on "mathematical formulae" that were hard for amateurs ([George Bain (artist)](https://en.wikipedia.org/wiki/George_Bain_(artist))). I was not able to open the Dover text itself (access-restricted scan), so the specific formulae are **(unverified)**.

### 3.3 Andy Sloss's tile method

Sloss "simply populates each square of the grid with a pre-drawn knotwork section. Fitting the sections together like a mosaic results in the finished pattern." Each tile is described by four letters giving the direction the cord leaves each corner — **H**orizontal, **D**iagonal or **V**ertical — e.g. `H D / D V`; "Once the directions of the cord endings are specified, one simply completes the cords by connecting diagonally-opposite corners, making sure that one cord goes 'over' the other where they cross in the center." With 3 choices at 4 corners there are 3⁴ = **81 tile types**, all drawn in the book, including pixel-grid versions "suitable for mapping onto computer pixels or cross stitch patterns". Tiles cannot be combined at random: exits must match neighbours, and cord ends at the mosaic boundary must turn back in. Top and bottom rows are half-height "end-cap" tiles ([thinkythings: Sloss method](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-sloss.html)). This is the obvious model for a tile-based renderer: a cell type is a 4-tuple over {H,D,V} plus an over/under parity bit, and validity is a local edge-matching constraint.

### 3.4 Christian Mercat's graph method ("Entrelacs")

Mercat (Université Lyon 1) has run [entrelacs.net](http://www.entrelacs.net/) since the mid-1990s, growing out of illumination courses he gave in 1994 and 1996; the method was also published in *Pour la Science* ([Introduction](http://www.entrelacs.net/Introduction%2c4.html)) and, rigorously, in a Klein Project vignette with Michèle Artigue ([Mercat & Artigue 2022](https://blog.kleinproject.org/art-and-mathematics-knots-and-links/)). The core statement: **"Each graph on the plane codes a knot or a link."** The triangle codes the trefoil ([Basics](http://www.entrelacs.net/The-basics.html)).

**Synthesis (graph → knot), four steps** ([Basics](http://www.entrelacs.net/The-basics.html)):

1. **Put a crossing on the middle of each edge.** Draw it neatly, inclined 30–60° to the edge, so each of the four thread-ends points unambiguously in a direction. "Every edge has a crossing, every crossing takes place on an edge."
2. **Connect the bits of thread.** Treat the graph as **a maze where each edge is a wall with an open door in the middle** (the crossing). Follow a thread-end along its wall, turn the corner at the vertex, keep following the wall until you reach the next door, and connect to the thread-end pointing at you. "There Is No Alternative" — the connection is forced, so no new crossings are ever introduced.
3. **Sort out over/under.** Rather than alternating along a strand (which "is unmanageable for larger knots"), use a local rule per edge: stand on a vertex looking along the edge; of the two threads crossing in front of you, one comes from your right and one from your left; cross your arms with (say) the left over the right. Mercat supplies a printable "guide" to lay against each edge. Because the rule looks the same from either end of the edge, it is consistent ("the opposite zone gives the same chirality"), and using the same chirality on every edge produces an **alternating** link ([Klein vignette](https://blog.kleinproject.org/art-and-mathematics-knots-and-links/)).
4. **Inflate.** Treat the thread as "the yellow line at the middle of a road"; draw both kerbs; at each crossing draw a **bridge** — the under-strand's kerbs stop short on either side of the over-strand.

**Walls (breaklines) are edge operations** ([Walls](http://www.entrelacs.net/Walls.html); [Extraction](http://www.entrelacs.net/Extraction%2c27.html)). A plain lattice yields "only boring braids"; to make a knot you "prevent some crossings to occur". There are two ways, encoded on the graph:

- **Slash** the edge (draw a short transverse stroke through it): the threads bounce back without crossing, *transverse* to the edge. "Slashing an edge is equivalent to simply discarding that edge" — i.e. **edge deletion**.
- **Thicken** the edge: the threads bounce back *along* the edge. "Closing a door amounts to identifying the two end points" — i.e. **edge contraction**.
- (A fourth edge type, **dotted**, denotes the reversed crossing, i.e. flipping over/under at that one edge; this breaks alternation and is rarely wanted.)

For a software model this is the whole story: a knot is a planar graph *G* with each edge labelled {crossing, deleted, contracted, (flipped)}. Deletion and contraction are dual to each other — deleting an edge of *G* contracts the corresponding edge of the dual *G\**, and vice-versa — which is why Mercat recommends drawing a dense regular lattice and then "add 'useless' new edges that you will slash or close" rather than drawing a sparse graph that "doesn't stand firm on its legs" ([Extraction, forum](http://www.entrelacs.net/Extraction%2c27.html)).

**Extraction (knot → graph).** Given a drawn knot, ignore over/under and 2-colour the regions like a chequerboard: colour the unbounded exterior black, then at each crossing colour the opposite region the same colour. "Put a vertex in each white zone, and above each crossing, draw an edge between the two neighbouring white zones." Then compare each crossing with the plain and dashed guides to decide its sign ([Extraction](http://www.entrelacs.net/Extraction%2c27.html)). The rigorous version: by the Jordan curve theorem the regions of a regular projection admit a consistent chequerboard colouring (the colour depends only on the parity of the number of strands crossed on a path from the exterior); vertices on black regions, one edge over each crossing joining the two black regions, labelled by chirality; the white-region graph is the **dual**, and the trefoil is coded both by a triangle (all edges "left") and by its dual, a 2-vertex 3-edge graph (all edges "right") ([Klein vignette](https://blog.kleinproject.org/art-and-mathematics-knots-and-links/)). This is the knot theorist's **Tait graph**, and the knot diagram is the **medial graph** of *G*.

Mercat notes several implementations of his method: KnotPlot, KnotScape, Steven Abbott's knot program, and KnotsBag (Hypatiasoft) ([Introduction](http://www.entrelacs.net/Introduction%2c4.html)). Encapsulation (boxing a sub-knot so it can be dropped into a larger design) is covered in his §8 ([tutorial index](http://www.entrelacs.net/-Celtic-Knotwork-The-ultimate-.html)); I did not fetch that page.

### 3.5 Peter Cromwell (1993, 2008)

Cromwell, "Celtic knotwork: Mathematical art", *The Mathematical Intelligencer* 15(1): 36–47, Dec. 1993, [doi:10.1007/BF03025256](https://doi.org/10.1007/BF03025256); reprinted in *Mathematical Conversations* (Springer 2001) [doi:10.1007/978-1-4613-0195-0_27](https://doi.org/10.1007/978-1-4613-0195-0_27). The full text is paywalled; its reference list (Allen 1904; Gombrich; Grünbaum & Shephard *Tilings and Patterns*; Menasco on alternating links; Shubnikov & Koptsik on symmetry) is visible via Crossref. Fisher & Mellor report two of its results: Cromwell "studied the symmetries of Celtic knotwork as strip patterns", and "noted that knotwork panels must have an even number of horizontal strings in order to close up (a *p*×*q* panel has 2*p* strings)" ([Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/)). The Menasco citation strongly suggests the paper uses the fact that Celtic knots are reduced **alternating** diagrams **(inference, unverified)**. Cromwell followed up with "The distribution of knot types in Celtic interlaced ornament", *J. Mathematics and the Arts* 2(2): 61–68, 2008, [doi:10.1080/17513470802105246](https://doi.org/10.1080/17513470802105246), which classifies the actual knot types occurring in historical ornament (abstract not fetched; title and metadata from Crossref).

### 3.6 Andrew Glassner (1999–2000)

Three "Andrew Glassner's Notebook" columns in *IEEE Computer Graphics & Applications*, all with free PDFs on glassner.com ([IEEE CGA columns page](https://glassner.com/homepage/research/ieee-cga-columns/)):

- **Part 1** — "The basic techniques for making your own beautiful Celtic knotwork", 19(5): 78–84, Sept/Oct 1999, [doi:10.1109/38.788804](https://doi.org/10.1109/38.788804).
- **Part 2** — "More about Celtic knots: Snakes, tiles and knotwork on non-square grids", 19(6): 82–86, Nov/Dec 1999, [doi:10.1109/38.799751](https://doi.org/10.1109/38.799751).
- **Part 3** — "Ways to take Celtic knotwork into 3D, including knotwork polyhedra", 20(1): 70–75, Jan/Feb 2000, [doi:10.1109/MCG.2000.6111418](https://doi.org/10.1109/MCG.2000.6111418).

The PDFs could not be converted to text by this note's fetch tool, but they **were** read in full for the companion note [`celtic-knot-algorithms.md` §3](./celtic-knot-algorithms.md), which documents Glassner's 2x×2y tertiary-cell array with 8-bit edge codes, his row-parity over/under rule, tabulated Bézier elbows (Part 1), X/T Truchet tiles and the arrowhead band-count rule (Part 2), and polyhedral nets / tubework (Part 3). The columns were revised into *Andrew Glassner's Other Notebook* (A K Peters, 2002), which Kaplan, Praun & Cohen cite ([Crossref](https://api.crossref.org/works?query.title=Computer+Generated+Celtic+Design&query.author=Kaplan&rows=3)).

### 3.7 Kaplan & Cohen (2003) and Kaplan, Praun & Cohen (2004)

Matthew Kaplan & Elaine Cohen, "Computer Generated Celtic Design", *Proceedings of the 14th Eurographics Workshop on Rendering* (EGSR 2003, Leuven, 25–27 June), pp. 9–19, Eurographics Association, ISBN 3-905673-03-7; ACM DOI 10.1145/882404.882406 ([bibliographic entry with abstract](https://isgwww.cs.uni-magdeburg.de/~stefans/npr/entry-Kaplan-2003-CGC.html)). Abstract: "We present a technique for automating the construction of Celtic knotwork and decorations similar to those in illuminated manuscripts such as the Lindisfarne Gospels. Our method eliminates restrictions imposed by previous methods which limited the class of knots that could be produced correctly by introducing new methods for smoothing and orienting threads. Additionally, we present techniques for interweaving and attaching images to the knotwork and techniques to encapsulate knot patterns to simplify the design process. Finally we show how to use such knotwork in 3D and demonstrate a variety of applications including artwork and transforming the designs into 3D models for fabrication." The paper builds on Mercat's planar-graph formulation and cites Glassner. The author's PDF, the ACM page and the Eurographics DL item failed to load for this note, but the Eurographics DL PDF ([doi:10.2312/EGWR/EGWR03/009-019](https://doi.org/10.2312/EGWR/EGWR03/009-019)) **was** read in full for the companion note [`celtic-knot-algorithms.md` §4](./celtic-knot-algorithms.md), which covers their stroke graph with junction rotation order, the four ±45° nodes per edge, the thread-walk successor rule, cubic-Hermite-then-B-spline smoothing, the two breakpoint types with "meta points", and the terminus/spine/force rules for images.

The follow-up, M. Kaplan, E. Praun, E. Cohen, "Pattern oriented remeshing for Celtic decoration", *Pacific Graphics 2004*, pp. 199–206, [doi:10.1109/PCCGA.2004.1348350](https://doi.org/10.1109/PCCGA.2004.1348350), remeshes an arbitrary 3D surface so that its mesh can serve as the planar graph for knotwork — i.e. the graph method on a surface (title/metadata from Crossref; abstract not fetched).

### 3.8 The mathematics, in one place

**(a) Why there is always a consistent alternating over/under.** The shadow of a link diagram (crossings as vertices, arcs as edges) is a 4-regular planar graph. Every face-boundary of a plane graph with all vertex degrees even can be 2-coloured — this is the chequerboard colouring, which Mercat & Artigue derive from the Jordan curve theorem and the parity of strands crossed ([Klein vignette](https://blog.kleinproject.org/art-and-mathematics-knots-and-links/)). Given the colouring, define each crossing's **sign** by which strand (the one coming from the left or from the right, as seen from a shaded region) goes over. A diagram is alternating exactly when every crossing has the same sign; conversely, choosing the same sign everywhere (Mercat's guide, applied to every edge) *produces* an alternating diagram. This is why the graph method never fails to weave: the over/under decision is made per-edge by a rule symmetric under reversing the edge, so there is nothing global to get wrong ([Basics](http://www.entrelacs.net/The-basics.html); [Klein vignette](https://blog.kleinproject.org/art-and-mathematics-knots-and-links/)). The grid construction in Fisher & Mellor hard-codes the same thing: crossings on vertical grid lines put the SW–NE strand on top, those on horizontal lines put the NW–SE strand on top ([Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/)).

**(b) Breaklines as edge deletion/contraction.** Walls are the two smoothings of a crossing, which on the Tait graph are deletion and contraction of the edge ([Extraction](http://www.entrelacs.net/Extraction%2c27.html)). Mercat & Artigue point out that these are exactly the two terms of the Kauffman bracket skein relation, so the Kauffman bracket (and hence the Jones polynomial) of a Celtic knot is a sum over all 2^|E| ways of walling every edge ([Klein vignette](https://blog.kleinproject.org/art-and-mathematics-knots-and-links/)). Reidemeister moves also have graph forms (a degree-1 vertex or loop ↔ Reidemeister I; a pair of parallel edges or a degree-2 vertex with opposite signs ↔ Reidemeister II; the Δ–Y exchange ↔ Reidemeister III).

**(c) Counting strands: Fisher & Mellor's theorems.** Fisher & Mellor, "On the Topology of Celtic Knot Designs", *Bridges 2004*, pp. 37–44 ([Bridges archive](https://archive.bridgesmathart.org/2004/bridges2004-37.html); HTML full text in *Visual Mathematics* 7(25), 2005, [mi.sanu.ac.rs/vismath/fisher](https://www.mi.sanu.ac.rs/vismath/fisher/)). All results are for **unbroken plaits**; the authors say explicitly "we have not even begun to analyze the effects of 'breaking'":

- **Theorem 1 (rectangular panel).** A *p*×*q* panel has **gcd(*p*, *q*)** components. E.g. 4×6 → 2 strands; 12×15 → 3; a *p*×*p* square has *p*; coprime sides give a single strand. Proof sketch: an ant walking a strand returns to its start only after crossing the panel and back *j* times vertically and *k* times horizontally with 2*pj* = 2*qk*, so *pj* = *qk* = lcm(*p*,*q*); each strand therefore meets the left side *k* = *q*/gcd times, and since the left side is met *p* times in total there are *p*/*k* = gcd(*p*,*q*) strands. Corollary: each component is itself a (*q*/gcd)×(*p*/gcd) panel. Second proof: number the 2*p* horizontal strings; moving one column right permutes them by a single 2*p*-cycle σ_p; bouncing off the side is δ_p = (12)(34)…; the full circuit is (δ_p σ_p^q)², and a 2*p*-cycle raised to the *q*-th power has gcd(2*p*, 2*q*) = 2 gcd(*p*,*q*) cycles, each component being counted twice (once per direction).
- **Theorem 2 (circular border).** A *p*×*q* panel bent into an annulus (left side glued to right) has **gcd(2*p*, *q*)** components; here *p* may be a half-integer (odd number of strings). 1×3 is the trefoil; 1.5×3 is the Borromean rings.
- **Theorem 3 (rectangular frame).** A *p*×*q* frame of band-width *n* (2*n* < min(*p*,*q*)) has **2·gcd(|*p*−*q*|, *n*)** components if *n* is an integer, **gcd(|*p*−*q*|, 2*n*)** if *n* is a half-integer. So a square frame of integer width has 2*n* strands.
- **Theorem 4 (L-shape / half-frame).** **gcd(|*p*−*q*|, *n*)** components.

Parity consequences: panels need an even number of horizontal strings (Cromwell); circular borders and frames with half-integer width have an odd number of components, integer width an even number.

**(d) Worked example: how a break changes the strand count.** A break is a smoothing of one crossing. Standard reasoning on closed curves gives the rule — if the two arcs at the crossing belong to **different** components, either smoothing **merges** them (count −1); if they belong to the **same** component, one smoothing **splits** it (count +1) and the other leaves the count unchanged (it reverses the orientation of one half). *(Derived here from the definitions in Fisher & Mellor §2.1; it is textbook knot theory and not stated by them.)* Concretely: a 2×2 plait panel has gcd(2,2) = 2 components and, by Fisher & Mellor's corollary, each component is a 1×1 panel with zero crossings — so all four crossings are between the two components. This 4-crossing, 2-component alternating link is **Solomon's knot** (L4a1, linking number 2) ([Solomon's knot](https://en.wikipedia.org/wiki/Solomon%27s_knot)). Insert a single breakline at any one of its crossings and the two loops fuse into **one** closed strand with three crossings. In a 2×4 panel (2 components, 10 crossings, each component a 1×2 sub-panel with one self-crossing), breaking any of the 8 inter-component crossings gives 1 strand, while breaking a self-crossing with the splitting smoothing gives 3. For software: component count is just cycle-tracing over strand segments (union–find on the half-edges of the medial graph), and the gcd formulas are a cheap sanity test for the unbroken case.

### 3.9 Rendering conventions

From the descriptive literature ([thinkythings: General properties](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-general.html); [entrelacs.net Basics](http://www.entrelacs.net/The-basics.html); [4-cord method](https://web.archive.org/web/2018/https://www.thinkythings.org/knotwork/knotwork-4cord.html)):

- **Uniform cord width** throughout a panel; width may change only where knotwork transitions into another motif.
- **Alternation** of over/under at every crossing; two consecutive overs are a (rare) defect.
- **Under-crossing gaps**: the under-strand's outline stops short of the over-strand on both sides ("a bridge"); the under-strand's fill is interrupted. Mercat suggests underlining the bridges first so you know where each kerb starts and stops.
- **Outline vs. solid ribbon**: the manuscript convention is a double outline with a coloured fill; the strand's centreline (the "yellow line") is never drawn in the final work. Mercat notes the Irish monks never erased the construction graph but simply painted over it.
- **Pointed returns**: "When a cord turns back on itself, the turning point is generally spade-shaped, not U-shaped" — the arches into corners are pointed. Software should expose a "Celtic (pointed)" vs. "round" corner style; Iain Bain's arches are "of constant width".
- **Repetition and space-filling**: knotwork is a small unit repeated along a border or over a field; non-repeating knotwork "tends to look like a bowl of spaghetti".
- **Region infill**: the chequerboard colouring of §3.8(a) gives a natural two-colour background scheme; the manuscripts typically paint the background in a dark or neutral colour and the cords in one or several colours, with multi-component designs often coloured per component ([Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/) note modern artists "prefer more than one component so that the design may be colored with multiple colors").

---

## 4. Variants and related traditions

- **Plaits** (unbroken) vs. **closed knots** (broken plaits with all ends turned in) — §1.
- **Borders**: a strip of repeating units; Cromwell treats them as frieze patterns. Corners are a known difficulty; Fisher & Mellor's frame theorem handles the constant-width rectangular frame, and they flag the Celtic cross and non-constant-width designs as open problems ([Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/)).
- **Circular / annular knots**: a panel bent into a ring (Theorem 2 above); "circular motifs are also common in Celtic knotwork designs, often appearing as elements in larger designs, such as stone carvings or illuminated manuscripts".
- **Triquetra / "Trinity knot"**: three interlaced arcs (three overlapping *vesicae piscis*); when drawn interlaced it is the **trefoil knot**, "the topologically simplest possible knot". Common in Insular ornament from c. the 7th century, on sceattas (c. 710–760), high crosses and the Book of Kells; the Trinity interpretation "has been interpreted … especially since the Celtic revival of the 19th century"; "the original intention by the early medieval artists is unknown". A triquetra interlaced with a circle is the modern "Trinity knot" ([Triquetra](https://en.wikipedia.org/wiki/Triquetra)). On a graph it is Mercat's triangle. The 1×3 circular plait is also a trefoil ([Fisher & Mellor](https://www.mi.sanu.ac.rs/vismath/fisher/)).
- **Solomon's knot**: two loops doubly interlinked, four crossings, linking number 2; a *link*, not a knot; frequent in Roman mosaics and across many cultures; also called the "foundation knot" in craft usage because it underlies many Celtic designs ([Solomon's knot](https://en.wikipedia.org/wiki/Solomon%27s_knot)). Equals the 2×2 plait panel (§3.8d).
- **"Dara knot" and "Celtic shield knot"**: modern names in commercial Celtic-jewellery usage. I found **no** scholarly or museum source for either term; treat as modern coinages **(unverified)**.
- **Endless knot (Buddhist śrīvatsa / pan chang)**: one of the Eight Auspicious Symbols in Buddhism, Hinduism and Jainism, attested on Indus Valley tablets (c. 2500 BC) and also in Islamic art; Wikipedia lists it as "also found in Celtic … symbolism", but it is a distinct tradition with its own canonical form ([Endless knot](https://en.wikipedia.org/wiki/Endless_knot)). Mercat's "Ming symbol" example is from this family ([Basics](http://www.entrelacs.net/The-basics.html)).
- **Islamic interlace / girih**: "Geometric interlacing patterns are common in Islamic ornament … a particular type of arabesque" ([Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art))). A key difference noted by Fisher & Mellor: "In Islamic art … interlace patterns are often part of an infinite plane, in which some strands never close into loops at all", whereas Celtic designs are "closed off" into finitely many loops. Mercat: "the Islamic world boasts techniques much more elaborate than the Celts", pointing to Craig Kaplan's Islamic-star-pattern work ([Introduction](http://www.entrelacs.net/Introduction%2c4.html)).
- **Norse / Viking styles**: Borre style (late 9th–late 10th c.) "embraces a range of geometric interlace / knot patterns and zoomorphic … motifs" with a diagnostic "ring-chain"; the sequence runs Oseberg → Borre → Jellinge → Mammen → Ringerike → **Urnes** (before 1050 to the 12th c.), where "the most elaborate interlaced zoomorphics occur … tendrils of foliate designs intertwine with the stylized animals" ([Viking art](https://en.wikipedia.org/wiki/Urnes_style); [Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art))). Late Irish Insular metalwork adopts Ringerike/Urnes interlace ([Insular art](https://en.wikipedia.org/wiki/Insular_art)).
- **Other interlace traditions** with the same mathematics: Croatian three-ribbon *pleter* (9th–11th c.), Byzantine, Coptic, Ethiopian, Romanesque, Armenian khachkars ([Interlace (art)](https://en.wikipedia.org/wiki/Interlace_(art)); [Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot)); and Mercat notes Indian *kolam* and Chinese knotting as parallel traditions ([Introduction](http://www.entrelacs.net/Introduction%2c4.html)).

---

## 5. Implications for a knot-generation codebase (summary of what the sources support)

1. **Model a knot as a planar graph with labelled edges** — `{cross, delete, contract, flip}` — per Mercat. A rectangular plait is the grid graph with every edge `cross`; a breakline is `delete` or `contract` on one edge. This subsumes the Bain/Meehan dot-grid and Sloss's 81 tiles (a tile is the local picture of the medial around one grid cell).
2. **Over/under is a per-edge local rule**, never a global walk: fix one chirality for all edges and the diagram is alternating by construction (§3.8a).
3. **Strand tracing** is cycle-following on medial half-edges; the gcd theorems (§3.8c) are unit tests for the unbroken plait, annulus, frame and L-shape.
4. **Rendering**: constant ribbon width, under-gaps at every bridge, pointed returns on turn-backs, optional double outline, chequerboard-derived region colouring (§3.9).
5. **Encapsulation** (Mercat §8; Kaplan & Cohen) — box a sub-graph so it can be dropped into a larger design — is the composition primitive the literature agrees on.

---

## 6. Bibliography

Books and manuals
- Allen, J. Romilly. *Celtic Art in Pagan and Christian Times*. London: Methuen, 1904. (Archive copy linked from [Wikipedia: Celtic knot](https://en.wikipedia.org/wiki/Celtic_knot).)
- Bain, George. *Celtic Art: The Methods of Construction*. Glasgow: W. MacLellan, 1951; reprint New York: Dover, 1973, ISBN 0-486-22923-8. https://archive.org/details/methodsofconstru00bain
- Bain, Iain. *Celtic Knotwork*. 1986; later edition *The Celtic Knotwork*, 1990. https://openlibrary.org/works/OL12176392W ; https://openlibrary.org/works/OL3184251W
- Meehan, Aidan. *Celtic Design: Knotwork — The Secret Method of the Scribes*. London: Thames & Hudson, 1991. (Series list at https://en.wikipedia.org/wiki/Aidan_Meehan)
- Sloss, Andy. *How to Draw Celtic Knotwork: A Practical Handbook*. London: Blandford, 1995. 191 pp. ISBN 0-7137-2492-7. https://openlibrary.org/books/OL888944M
- Sturrock, Sheila. *Celtic Knotwork Designs* (1997); *Celtic Knotwork Handbook* (2000). https://openlibrary.org/works/OL2060463W ; https://openlibrary.org/works/OL2060464W
- Glassner, Andrew. *Andrew Glassner's Other Notebook*. A K Peters, 2002. (Cited by Kaplan, Praun & Cohen 2004.)

Papers and articles
- Cromwell, Peter R. "Celtic knotwork: Mathematical art." *The Mathematical Intelligencer* 15(1): 36–47, 1993. https://doi.org/10.1007/BF03025256 . Reprinted in *Mathematical Conversations*, Springer, 2001, pp. 302–314, https://doi.org/10.1007/978-1-4613-0195-0_27
- Cromwell, Peter R. "The distribution of knot types in Celtic interlaced ornament." *Journal of Mathematics and the Arts* 2(2): 61–68, 2008. https://doi.org/10.1080/17513470802105246
- Fisher, Gwen, and Blake Mellor. "On the Topology of Celtic Knot Designs." *Bridges: Mathematical Connections in Art, Music, and Science*, 2004, pp. 37–44. https://archive.bridgesmathart.org/2004/bridges2004-37.html . Also *Visual Mathematics* 7(25), 2005, full HTML: https://www.mi.sanu.ac.rs/vismath/fisher/
- Glassner, Andrew. "Celtic knotwork, Part 1." *IEEE Computer Graphics and Applications* 19(5): 78–84, 1999. https://doi.org/10.1109/38.788804 . PDF: https://www.glassner.com/wp-content/uploads/2014/04/CG-CGA-PDF-99-09-Celtic-Knotwork-1-Sept99.pdf
- Glassner, Andrew. "Celtic Knots, Part 2." *IEEE CG&A* 19(6): 82–86, 1999. https://doi.org/10.1109/38.799751
- Glassner, Andrew. "Celtic knots, Part 3." *IEEE CG&A* 20(1): 70–75, 2000. https://doi.org/10.1109/MCG.2000.6111418
- Kaplan, Matthew, and Elaine Cohen. "Computer Generated Celtic Design." *Proc. 14th Eurographics Workshop on Rendering* (EGSR 2003), pp. 9–19. Eurographics Association, ISBN 3-905673-03-7. ACM DOI 10.1145/882404.882406 (dl.acm.org lists 10.5555/882404.882406). Bib entry: https://isgwww.cs.uni-magdeburg.de/~stefans/npr/entry-Kaplan-2003-CGC.html
- Kaplan, Matthew, Emil Praun, and Elaine Cohen. "Pattern oriented remeshing for Celtic decoration." *Pacific Graphics 2004*, pp. 199–206. https://doi.org/10.1109/PCCGA.2004.1348350
- Mercat, Christian. "Les entrelacs des enluminures celtes." *Pour la Science*, 1997 **(year unverified; article URL `pourlascience.fr/…/les-entrelacs-celtes-21867.php` linked from entrelacs.net but unreachable)**.
- Mercat, Christian, and Michèle Artigue. "Art and Mathematics: Knots and Links." Klein Project vignette, 11 Mar 2022. https://blog.kleinproject.org/art-and-mathematics-knots-and-links/
- Trilling, James. *The Language of Ornament*. Thames & Hudson, 2001 (cited by Wikipedia for the Roman origin of interlace).

Web resources
- Mercat, Christian. *Celtic Knotwork: The Ultimate Tutorial*. http://www.entrelacs.net/ — Introduction, Basics, Walls, Extraction pages fetched.
- Ivan, Drew. *Celtic Knotwork* pages (J. Romilly Allen's eight knots; Iain Bain's and Andy Sloss's methods; general properties), thinkythings.org, 2005–2015, via Wayback Machine.
- Wikipedia: *Celtic knot*, *Insular art*, *Interlace (art)*, *Lindisfarne Gospels*, *George Bain (artist)*, *Aidan Meehan*, *Triquetra*, *Solomon's knot*, *Endless knot*, *Viking art (Urnes style)*.
- Trinity College Dublin, Book of Kells Experience: https://www.tcd.ie/visitors/book-of-kells/
- Groam House Museum, George Bain Collection: https://georgebain.groamhouse.org.uk (linked from Wikipedia; not fetched).

---

## 7. Verification notes

**Fetched and read in full or in relevant part:** Wikipedia (Celtic knot; Insular art; Interlace (art); Lindisfarne Gospels; George Bain (artist); Aidan Meehan; Triquetra; Solomon's knot; Endless knot; Viking art); entrelacs.net (index, English tutorial index, Introduction, The basics, Walls, Extraction); Klein Project vignette (Mercat & Artigue); Fisher & Mellor full text (vismath HTML) and Bridges archive page; glassner.com IEEE CGA columns index; Crossref records for Cromwell 1993/2001/2008, Kaplan–Praun–Cohen 2004, and the three Glassner columns; the Magdeburg NPR bibliography entry for Kaplan & Cohen 2003; Craig Kaplan's publication list; archive.org catalogue record for Bain 1973; Open Library records for Sloss, Iain Bain, Sturrock; thinkythings.org archived pages (JRA knots, 4-cord method, Sloss method, general properties); TCD visitor site.

**Could not fetch / could not verify:**
- Full text of Cromwell 1993 (Springer, paywalled + JS challenge) — content known only via Fisher & Mellor's citations and the Crossref reference list.
- Full text of Kaplan & Cohen 2003 — not fetched for this note; **read in full for `celtic-knot-algorithms.md`** (Eurographics DL PDF), which should be treated as the source of record for its algorithms.
- Glassner columns' body text — not converted to text for this note; **read in full for `celtic-knot-algorithms.md`** (glassner.com PDFs).
- Meehan's exact definition of primary/secondary/tertiary grids — book not available; the 1974 "triple grid" credit is from Wikipedia citing Gerdes 2008.
- George Bain's actual construction formulae — Dover scan is access-restricted.
- Mercat's *Pour la Science* article year (1997) and exact title.
- British Library Lindisfarne Gospels collection page — BL site still recovering from its 2023 cyber-attack; dating (c. 715–720) taken from Wikipedia's citation of the BL page.
- TCD digital collections record for MS 58 (CAPTCHA).
- Any scholarly source for the terms "Dara knot" or "Celtic shield knot".
- The gcd(w,h) strand-count claim is **verified** (Fisher & Mellor Theorem 1, with two proofs), but note it is for *unbroken* plaits only; no closed-form result for broken knots exists in the sources consulted.
