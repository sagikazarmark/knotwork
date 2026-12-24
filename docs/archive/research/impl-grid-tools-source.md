# Implementation notes from open-source grid/breakline Celtic-knot generators

Status: complete. §1–2 and §4–5 were written by source-reading agents; §3 and §6–9 from direct reads of `ckt.tcl`/`start.ps` and `celtic.dtx`. Research date 2026-10-24.

Scope: source-code reading of grid-based Celtic knot engines. Focus on data structures, lattice
convention, break storage/validation, strand tracing, over/under parity, component counting,
turn-back/crossing geometry, special algorithms, edge cases. Quotes are short (≤15 lines) with
file paths; inferences are marked "(inferred)".

---

## 1. Zhiyao-Yan/hanzi-knot (TypeScript, MIT)

Files read: `src/lattice.ts`, `src/repair.ts`, `src/render.ts`, `README.md`.

### 1.1 Lattice / indexing ("double-layer grid")

Two coordinate systems:

- **Wall grid**: N×N cells (N odd, 15–31 in the UI). A wall is an interior unit cell edge.
  - `V` wall `('V',a,b)`: on the line x=a, spanning cell row b. `a ∈ 1..N-1`, `b ∈ 0..N-1`.
  - `H` wall `('H',a,b)`: on the line y=b, spanning cell column a. `a ∈ 0..N-1`, `b ∈ 1..N-1`.
  - Border edges are never walls (the border reflects implicitly).
- **Rope grid**: each wall cell = 2×2 rope cells; strands run at 45°. Vertex coords `(i,j)`,
  `i,j ∈ 0..2N`. Vertices with `i+j` odd are crossing/reflection points; `i+j` even are never
  visited.
  - `V` wall ↔ crossing `(2a, 2b+1)` (i even = "V-type slot")
  - `H` wall ↔ crossing `(2a+1, 2b)` (i odd = "H-type slot")

```ts
// src/lattice.ts
export function wallToCrossing(w: Wall): [number, number] {
  return w.t === 'V' ? [2 * w.a, 2 * w.b + 1] : [2 * w.a + 1, 2 * w.b];
}
export function isValidWall(N: number, w: Wall): boolean {
  if (w.t === 'V') return w.a >= 1 && w.a <= N - 1 && w.b >= 0 && w.b <= N - 1;
  return w.a >= 0 && w.a <= N - 1 && w.b >= 1 && w.b <= N - 1;
}
```

Walls are stored as a `Set<string>` of keys `"V,a,b"` / `"H,a,b"` (`wallKey`/`parseWallKey`), and
converted on demand into a `Map<number, 'V'|'H'>` keyed by `i*(2N+1)+j` (`buildWallMap`).

### 1.2 Strand dynamics (the step function, verbatim)

State = `(i, j, dx, dy)`: arrived at crossing `(i,j)` travelling in direction `(dx,dy) ∈ {±1}²`.

```ts
// src/lattice.ts
export function step(N, W, i, j, dx, dy) {
  const t = W.get(i * (2 * N + 1) + j);
  if (t === 'V') dx = -dx;
  if (t === 'H') dy = -dy;
  if (i === 0) dx = 1;
  else if (i === 2 * N) dx = -1;
  if (j === 0) dy = 1;
  else if (j === 2 * N) dy = -1;
  return [i + dx, j + dy, dx, dy];
}
```

Note: a V wall (vertical line) reflects the x-component; an H wall reflects y. The border is
handled by *forcing* the outward component inward, not by toggling it — this makes the border
behave as a wall but also tolerates arriving at a border with the "wrong" sign.

State encoding: `((i*M + j) << 2) | (dx>0)<<1 | (dy>0)` with `M = 2N+1`.

`validState` rejects: out of range, `i+j` even, and states on the border with the wrong direction
(e.g. `i===0 && dx !== -1` is invalid — you can only *arrive* at the left border moving left).

### 1.3 Tracing & loop identification

`trace(N, walls)` iterates over every valid directed state; for each unvisited one it walks until
returning to start. Crucially both the current directed state and its *reverse partner*
(`encodeState(i-dx, j-dy, -dx, -dy)`) are registered under the same loop id — this marks the
*undirected segment* so each physical loop is traversed exactly once and reverse orbits are
skipped without post-hoc pairing.

```ts
// src/lattice.ts  (inside trace)
do {
  loopOf.set(cur, id);
  loopOf.set(encodeState(N, i - dx, j - dy, -dx, -dy), id);
  [i, j, dx, dy] = step(N, W, i, j, dx, dy);
  cur = encodeState(N, i, j, dx, dy);
  k++;
} while (cur !== start);
```

Component count = number of loops found. Lengths returned sorted descending.

### 1.4 Verified laws (from README, translated)

- Empty board (0 walls): exactly N loops (N=15 → 15 loops of 60 segments).
- All `2N(N-1)` walls placed: exactly N² loops of length 4.
- **±1 law**: placing/removing any single wall changes the loop count by exactly ±1, never 0.
  Corollary (**parity law**): `loops ≡ N + wallCount (mod 2)`.
- **Merge law**: placing a wall at a free crossing traversed by two *different* loops ⇒ −1;
  at a crossing traversed twice by the *same* loop ⇒ +1. Removal is the inverse.
- **Gap-position invariance**: with "one gap per closed contour", which edge carries the gap
  does not affect the loop count.

```ts
// src/repair.ts
export function parityOK(N: number, wallCount: number): boolean {
  return ((N + wallCount) % 2 + 2) % 2 === 1;
}
```

### 1.5 Single-loop repair algorithm (`repair.ts`)

Pipeline: bitmap → boundary walls → open gaps (spanning forest; one gap per cycle) → parity fix
→ merge loop (union-find, no re-trace) → fallback cell flip (re-trace) → polish.

**Candidate selection — which wall to toggle.** Candidates are generated in ascending aesthetic
cost. Key test for every candidate: compute the two "passage states" at the crossing and check
whether they belong to *different* loops via union-find `find`. If same loop ⇒ skip (would split).
If different ⇒ apply, `union`, `loops--`, no re-trace needed.

```ts
// src/repair.ts
function passageStates(N, w, walled): [number, number] {
  const [i, j] = wallToCrossing(w);
  if (!walled) return [encodeState(N,i,j,1,1), encodeState(N,i,j,1,-1)]; // two diagonals
  if (w.t === 'V') return [encodeState(N,i,j,1,1), encodeState(N,i,j,-1,1)]; // left/right arcs
  return [encodeState(N,i,j,1,1), encodeState(N,i,j,1,-1)]; // up/down arcs
}
```

Candidate kinds and costs (file `src/repair.ts`, `generateCandidates`):

| cost | kind | op | constraint |
|---|---|---|---|
| 1 | remove | `open` | wall whose both endpoints have degree ≠ 1 (mid-stroke) |
| 2 | remove | `retract` | leaf wall (an endpoint of degree 1) |
| 3 | add | `extend` | collinear extension at a degree-1 endpoint; far endpoint degree 0 |
| 4 | add | `fill` | both endpoint degrees ≤1, not forming a cycle, must touch glyph bitmap, not both degree 0 |
| 5/6 | add | `bridge` | only degree ≤2 and acyclic; 5 if near glyph, 6 otherwise |
| last | flip | `flip` | toggle a cell = toggle its 4 boundary walls (see below) |

Invariants maintained on the wall graph: every lattice point has degree ≤ 2, and β₁ = E − V + C
= 0 (no closed wall cycles). These matter because a closed wall cycle isolates a region, and
degree-3 points give the ribbon nowhere to go (inferred).

**Fallback flip** (`findFlip`): for each interior cell adjacent to the glyph, toggle its 4 edges
(walls present → removed, absent → added), require no checkerboard violation, no new components
or holes, degree ≤2, β₁ = 0, and a never-seen wall-set signature (anti-oscillation). Tentatively
trace each, pick minimum loop count then minimum `added*10 + removed`. After committing a flip, a
full re-trace is required because a multi-wall change may include +1 steps that union-find can't
undo.

Termination: `maxFlips = 200`, plus signature de-dup set; returns a `failure` string otherwise.
Asserted property: committed trace count ≤ 1 + flip count.

**Open gaps** (`openGaps`): Kruskal-style union-find over wall endpoints; walls sorted by
`max(y)*1000 + max(x)` (top-left first) so the gap for each cycle lands bottom-right. Non-forest
edges become gaps; bridges are always kept.

**Parity fix**: if `(N + walls) % 2 !== 1`, delete the bottom-right-most leaf wall.

**Polish** (`polishGaps`): slide each gap along the contour toward bottom-right, accepting only if
degree ≤2 and loop count unchanged (verified by re-trace each step; guard 200).

### 1.6 Weave assertion and over/under rule (`render.ts`)

```ts
// src/render.ts  (inside computeWeave loop over loop.states)
const interior = i > 0 && i < 2 * N && j > 0 && j < 2 * N;
if (!interior || W.has(i * M + j)) continue; // only free crossings
const slash: Slash = dx === dy ? '\\' : '/';
let over = i % 2 === 0 ? slash === '/' : slash === '\\';
if (invert) over = !over;
```

Rule verbatim (README): "V-type crossings (i even): the '/' strand is over; H-type (i odd): the
'\' strand is over." Along any strand, consecutive free crossings alternate in i-parity, so the
weave alternates automatically. `computeWeave` asserts (throws) if: consecutive overs on a loop are
equal; first and last on a closed loop are equal; or any crossing does not have exactly one over
and one under pass.

### 1.7 Rendering geometry

- Unit: `u = cell/2` px per (i,j) step. `toX(i) = margin + i*u`.
- Ribbon: three strokes of the same path — outline (`ribbonW + 2*outlineW`), ribbon colour
  (gradient if single loop, per-loop palette if multi), optional highlight at `0.28*ribbonW`.
  Defaults: `ribbonWidth 0.38`, `outlineWidth 0.07`, `filletRadius 0.34` (all × cell).
- Path: starts at midpoint of first segment; for each vertex, if direction unchanged → `L v`;
  else fillet: `L (v − uin*rr) Q v (v + uout*rr)` with `rr = min(filletRadius, 0.45*segLen)`.
  A turn-back at a wall is a 90° corner between two diagonals, drawn as a **single quadratic
  Bézier** with control point at the crossing vertex.
- Over layer: for each free crossing, redraw the over half-segments (`i ± 0.5dx`, `j ± 0.5dy`)
  as outline line then ribbon line extended by `ext = outlineW` px at both ends so there is no
  visible seam.
- Per-loop colouring: Okabe–Ito palette, `loopColors[k % len]`, only when `loops.length > 1`.

### 1.8 Bitmap constraints (checkerboard rule)

`checkerboardViolations`: any 2×2 window occupying exactly one diagonal is illegal — it produces
a lattice point of degree 4 in the boundary-wall graph. `autoFixBitmap` prefers deleting a cell,
then adding (only in the 1..N-2 safe zone), never increasing occupied components.

---

## 2. evoluteur/celtic-knot-maker (JavaScript, `js/celtic.js`)

### 2.1 Lattice

Doubled integer coordinates: grid corners and cell centres at (even,even)/(odd,odd); crossings
where `X+Y` is odd. `W = 2*cols`, `H = 2*rows`.

```js
// js/celtic.js
const CROSS = 0, H = 1, V = 2;
const idx = (g, X, Y) => Y * (g.W + 1) + X;
const isInner = (g, X, Y) => (X + Y) % 2 === 1 && X > 0 && Y > 0 && X < g.W && Y < g.H;
const stateAt = (g, s, X, Y) => (X === 0 || X === g.W ? V : Y === 0 || Y === g.H ? H : s[idx(g, X, Y)]);
```

State array: `Uint8Array((W+1)*(H+1))`, one byte per lattice point (only inner crossings used).
Border is virtual: left/right edges act as `V` breaks, top/bottom as `H`. **Break semantics are
the opposite naming from hanzi-knot**: here `H` = horizontal break (reflects dy), `V` = vertical
break (reflects dx) — same geometry, same letters, so they agree.

### 2.2 Tracing

Starts from each of the four edge-midpoints of each cell with a fixed direction; `seen` indexed by
segment midpoint in doubled-again coordinates `(x+nx, y+ny)` (so 4× resolution), storing strand
id+1. Owner lookup is `seen[x2*KW + y2] - 1`.

```js
// js/celtic.js  (inside trace)
do {
  const nx = x + dx, ny = y + dy;
  seen[(x + nx) * KW + (y + ny)] = out.length + 1;
  const t = stateAt(g, s, nx, ny);
  if (t === H) dy = -dy;
  else if (t === V) dx = -dx;
  pts.push([nx, ny, t]);
  x = nx; y = ny;
} while (!(x === x0 && y === y0 && dx === dx0 && dy === dy0));
```

Loop terminates when position *and* direction return to start. Each pts entry is `[X, Y, state]`.
Component count = `loops.length`.

### 2.3 Over/under parity rule (as coded)

```js
// js/celtic.js (svgMarkup)
const back = (X % 2 === 0) !== opts.flip; // "\" goes over on vertical cell sides
const [a, b] = back ? [P(X-0.5, Y-0.5), P(X+0.5, Y+0.5)] : [P(X-0.5, Y+0.5), P(X+0.5, Y-0.5)];
const i = back ? owner(2*X+1, 2*Y+1) : owner(2*X+1, 2*Y-1);
```

X even ⇒ crossing on a vertical cell side ⇒ the "\" diagonal is over. X odd ⇒ "/" over. This is
the global flip of hanzi-knot's rule (hanzi: i even ⇒ "/" over). Both are the same checkerboard;
`opts.flip` toggles.

### 2.4 Join the strands

```js
// js/celtic.js
function joinStrands(s, rand) {
  let cur = countLoops(grid, s);
  for (const sym of [keep, "none"]) {          // relax symmetry for last joins
    const orbs = orbits(grid);
    for (let pass = 0; pass < 4 && cur > 1; pass++)
      for (const orb of shuffle(orbs.slice(), rand)) {
        const was = s[orb[0]];
        for (const o of shuffle([CROSS, H, V].filter(o => o !== was), rand)) {
          orb.forEach(k => (s[k] = o));
          const n = countLoops(grid, s);
          if (n < cur) { cur = n; break; }
          orb.forEach(k => (s[k] = was));
        }
        if (cur === 1) break;
      }
```

Brute force: for each symmetry orbit (in random order), try the two other states; keep the change
if the full re-trace count drops. Up to 4 passes, first with symmetry, then with `none`. Comment:
"a break where two different strands cross always joins them". No union-find, no ±1 reasoning;
O(orbits × 2 × trace) per pass.

### 2.5 Mirror modes

`mirrors(g)` returns transform list: `fx = (X,Y)→(W−X, Y)`, `fy = (X,Y)→(X, H−Y)`, both, or id.
"mirrors keep a break horizontal or vertical, so the state just copies". `setSym` writes the same
value to every image. `orbits` groups inner crossings under the mirror set.

### 2.6 Templates as break sets

`wall(s, x1,y1, x2,y2)`: between two grid points along a row/col, sets `H` at every `X` of
opposite parity (`X += 2`) or `V` at every `Y`. `rect` = 4 walls. Presets: frame = rect at
inset 2; cross = full-span H/V walls through the centre; window = both; rings = nested rects
step 2.

### 2.7 Random generation

`n = round(density/100 * W*H / 10)` walls, each horizontal/vertical with length 1–3 cells,
starting on a grid point with `X+Y` even (adjusted if odd), copied through mirrors.
Then `joinStrands` if `single`.

### 2.8 Rendering

- `U = 40` px per half-cell; margin `M = 1.1U`.
- Band width `w = U*(0.22 + band/100 * 0.4)`; outline `ow = max(1.5, 0.07U)`; `k = 0.45`.
- Path per strand, starting at midpoint between consecutive crossings. Through a `CROSS`: `L`
  to next midpoint. At a break: **cubic Bézier** from midpoint `m` to midpoint `b` with control
  points `m + k*(q−m)` and `b + k*(q−b)` where `q` is the break crossing point, `k=0.45`.
- Three strokes per band: edge (`w + 2ow`), band colour, and for "double" a centre line
  (`0.8*ow`). "outline" style: band colour = background.
- Over redraw: at each `CROSS`, draw the over diagonal from `P(X∓0.5, Y∓0.5)` with butt caps;
  the band stroke uses a path extended by `1.5/√2` px each end to cover the edge's soft end.

### 2.9 URL encoding

Three crossings per letter, base-3 packed: `ABC[(c0*9 + c1*3 + c2)]` over `"a..z_"` (27
symbols). Hash `#cols=..&rows=..&k=...`. Decode validates length and alphabet.

### 2.10 Edge cases

- Grid size limits 2..16 per axis (URL parse).
- Resize keeps breaks that still fit, shifted by an even number of half cells to preserve parity.
- Click cycles `CROSS → H → V → CROSS` (`(st+1) % 3`).
- Drag paints a straight wall along the axis of greater displacement, snapping endpoint to
  crossing parity.

---

## 3. megacoder/ckt — Doug Zongker's "Celtic Knot Thingy" (Tcl/Tk + PostScript, no licence)

Files read in full: `ckt.tcl` (1,058 lines) and `start.ps` (598 lines; everything above `%%STOPCOPYHERE` is copied into every EPS the tool writes). Mirror of a late-1990s tool; no licence file.

### 3.1 Lattice (Glassner's "tertiary cell" array)

The editor is a `w × h` array of unit **boxes** (default 16×16, sliders 1–200). Box corners are lattice points `(i, j)`, `0 ≤ i ≤ w`, `0 ≤ j ≤ h`. Two kinds of corner:

- **Markers** (the dots): `(even, even)` are drawn in one grey (the primary dot grid), `(odd, odd)` in another (the secondary grid). Every box therefore has exactly two marker corners, diagonally opposite: boxes with `(i+j)` even have markers at NW and SE, odd boxes at SW and NE (comment in `solve_knot`).
- **Crossing corners**: points with `i + j` odd. Each knoxel draws its band *through the box* and the crossing *at one corner*, so the crossings of the knot live on the odd-parity corners — i.e. the edge midpoints of the 2×2 Bain cell, exactly the Fisher–Mellor lattice at half scale.

Breaks are stored per **unit edge**, not per breakline: `g_info($t,v,$i,$j)` = vertical unit edge at `x = i` from `y = j` to `j+1`; `g_info($t,h,$i,$j)` = horizontal unit edge at `y = j` from `x = i` to `i+1`. A user breakline is rubber-banded from a marker to another marker of the same parity, so it is always **2 unit edges long** and passes through one crossing corner — the crossing it removes. `drag_break` snaps the far end to the marker lattice:

```tcl
# ckt.tcl, drag_break (horizontal case)
set i [expr int((abs($x-$g_rubberband(sx)))/$spacing)]
set i [expr ($i-1)/2+1]
if {$i < 1} {set i 1}
if {$neg} {set i [expr -2*$i+$g_rubberband(si)]} else {set i [expr 2*$i+$g_rubberband(si)]}
```

The border is pre-filled with breaks (`reset_editor`): every unit edge on the four sides is a break, and the corner edges that would be illegal for odd `w`/`h` are removed:

```tcl
# ckt.tcl, reset_editor
set g_info($t,h,$i,$j) [expr ($j==0||$j==$h)&&($i<$w)]
set g_info($t,v,$i,$j) [expr ($i==0||$i==$w)&&($j<$h)]
...
if {$w % 2} { set g_info($t,h,[expr $w-1],0) 0 ; set g_info($t,v,$w,0) 0 }
if {$h % 2} { set g_info($t,v,0,[expr $h-1]) 0 ; set g_info($t,h,0,$h) 0 }
if {($w+$h) % 2} { set g_info($t,v,$w,[expr $h-1]) 0 ; set g_info($t,h,[expr $w-1],$h) 0 }
```

(Odd sizes put a crossing corner at a rectangle corner; the tool simply opens that corner.) Boxes can be switched off individually (`toggle_box`) or by flood fill bounded by breaks (`flood_box`); off boxes are not emitted to PostScript.

### 3.2 Illegal break combinations — `fixup_breaks`, verbatim rules

Called for the two boxes on either side of every unit edge the user just added, with the direction the user drew as `pref`; the *other* break is deleted.

```tcl
# ckt.tcl, fixup_breaks
if {($i+$j)%2} {
    # odd box can't have both h and v, remove non-preferred
    if {$g_info($t,h,$i,$j) && $g_info($t,v,$i,$j)} { ...delete v or h... }
} else {
    # even box can't have h and v(i+1), or v and h(j+1)
    if {$g_info($t,h,$i,$j) && $g_info($t,v,[expr $i+1],$j)} { ...delete v(i+1) or h... }
    if {$g_info($t,v,$i,$j) && $g_info($t,h,[expr $j+1])} { ...delete v or h(j+1)... }
}
```

In words: the pairs `(west, north)` on an odd box, `(north, east)` and `(west, south)` on an even box are exactly the pairs of perpendicular unit edges that **meet at a crossing corner** (an `i+j` odd point). So the single rule is: *two breaks may not meet at a crossing; they may only meet at a marker* — the howto's "break lines may not cross except at colored squares". The remaining pair on each box (`(west,north)` on an even box, `(east,south)` on an even box, `(north,east)` / `(west,south)` on an odd box) meets at a marker and is legal (an L-shaped breakline around a dot).

### 3.3 The knoxel table — verbatim

Each box is reduced to a 4-bit **break code** (bit 1 = west edge `v(i,j)`, 2 = north `h(i,j)`, 4 = east `v(i+1,j)`, 8 = south `h(i,j+1)`), then looked up:

```tcl
# ckt.tcl, solve_knot
#    +--2--+
#    |     |
#    1     4
#    |     |
#    +--8--+
set masterlist [list \
    [list \
    { 0  2} {13 17} {24 20} { 8  8} \
    {15 11} { 4  4} {-1 -1} {-1 -1} \
    {18 22} {-1 -1} { 5  5} {-1 -1} \
    { 6  6} {-1 -1} {-1 -1} {-1 -1}] \
    [list \
    { 3  1} {23 19} {14 10} {-1 -1} \
    {21 25} { 4  4} { 9  9} {-1 -1} \
    {12 16} { 7  7} { 5  5} {-1 -1} \
    {-1 -1} {-1 -1} {-1 -1} {-1 -1}]]
...
set g_info($t,k,$i,$j) [lindex [lindex [lindex $masterlist [expr ($i+$j)%2]] $breakcode] [expr ($i%2)^$rev]]
```

Index = `masterlist[(i+j) mod 2][breakcode][(i mod 2) xor reverse]`. The outer index is box parity (which corners are markers); the inner pair is selected by **column parity**, which is the over/under choice; `reverse` (the "reverse interlace" checkbox) swaps every pair, i.e. a global flip. `-1` marks the seven codes per parity that `fixup_breaks` makes unreachable (every code containing a crossing-corner pair, plus codes with three or four breaks). Codes 5 (`west+east`) and 10 (`north+south`) are the two straight pass-throughs (knoxels 4 and 5) and are parity-independent.

The 26 knoxels (`roundknoxels` / `squareknoxels` arrays in `start.ps`) are 7 base shapes under rotation (`clockwise` = 270° about the box centre, `halfturn`, `anticlockwise`) and `verticalflip`:

| ids | base | meaning |
|---|---|---|
| 0–3 | `diagonal` ×4 rotations | band on one diagonal of the box, *under* at the crossing corner the rotation selects; the crossing strand is drawn through that corner on top |
| 4, 5 | `straight`, rotated | band straight across the box (between two opposite breaks) |
| 6–9 | `tightarcround` / `tightarcsquare` ×4 | 90° turn-back around a marker corner (between two breaks that meet at that marker) |
| 10–13 | `loosearc_over` ×4 | enters an edge midpoint, leaves through the opposite corner; this box's band is *over* at that corner |
| 14–17 | `loosearc_under` ×4 | same, band *under* at the corner (the crossing strand is overdrawn) |
| 18–21 | `loosearc_over verticalflip` ×4 | mirror images |
| 22–25 | `loosearc_under verticalflip` ×4 | mirror images |

### 3.4 Over/under

Decided entirely by the table: for a crossing-only box (code 0) the pair `{0 2}` chooses whether the box's band goes under at its SW corner (knoxel 0) or at its NE corner (knoxel 2 = halfturn), by column parity. Because the crossing strand is always the *neighbour's* band, consistency across boxes is guaranteed by the checkerboard, never traced. `reverse` flips globally.

### 3.5 Strand identification — union-find over knoxels

```tcl
# ckt.tcl, solve_knot (adjacency switch, abbreviated)
switch -- $g_info($t,k,$i,$j) {
    1 - 3 - 10 - 14 - 19 - 23 { uf_union parent pc(i,j) pc(i+1,j+1) }   ;# forward diagonal
    0 - 2 - 11 - 15            { uf_union parent pc(i,j) pc(i-1,j+1) }   ;# backward diagonal
    5 - 7 - 12 - 16            { uf_union parent pc(i,j) pc(i+1,j) }     ;# horizontal
    4 - 9 - 13 - 17 - 21 - 25  { uf_union parent pc(i,j) pc(i,j+1) }     ;# vertical
    8                          { horizontal and vertical }
    20 - 24                    { horizontal and backward diagonal }
}
```

Each box starts as its own class; the switch merges it with the neighbour its band continues into (only "forward" neighbours — east, south, SE, SW — so every adjacency is visited once). `uf_find` does path compression; classes are then renumbered `0..N-1`, and `N` is the strand count (`$g_info($t,colors)`). A **secondary colour** per box (the colour of the strand crossing *through its corner*) is read from a `direction` table (`sw nw ne se …`) that names which neighbour owns that strand; it is needed because the knoxel draws the crossing strand itself. "monochrome" paints every class the same colour.

### 3.6 Rendering geometry (`start.ps`, unit box)

Parameters (box units): `w` band width, `d` edge-band width, `s` separator (under-gap) width. Styles:

```
ribbon : w .4  s 0   d .05
simple : w .3  s .1  d 0
dual   : w .15 s .1  d .15   (edge colour light blue, mono colour white → two thin parallel strands)
abut   : w .3  s 0   d 0
```

Every band is stroked three times along the same path: `separatorband` (background colour, width `w+2d+2s`) — only for the strand being drawn *over* another — then `edgeband` (edge colour, width `w+2d`), then the fill (`w`). That is the **painter's-halo** technique: the over strand's background-coloured halo erases the under strand.

```postscript
/diagonal {                      % knoxel 0: band SW→NE, crossing strand through the SW corner on top
  newpath -1 -1 moveto 2 2 lineto  edgeband  primary_color  w setlinewidth stroke
  1 -1 moveto -1 1 lineto  separatorband  edgeband  secondary_color  w setlinewidth stroke
} bind def
/tightarcround {                 % 90° turn around the NW marker: quarter circle r = 0.5 centred on the corner
  -1 0.5 moveto 0 0.5 lineto 0 1 0.5 270 360 arc 0.5 2 lineto
  edgeband primary_color w setlinewidth stroke } bind def
/tightarcsquare { -1 0.5 moveto 0.5 0.5 lineto 0.5 2 lineto ... } bind def   % right angle at the box centre
/f1 0.3 def /f2 0.3 def
/loosearc_over {                 % edge midpoint → opposite corner, one cubic
  -1 0.5 moveto 0 0.5 lineto
  f1 0.5  1 wp 2 div dp add sub wp 2 div dp add  dup 2 index exch f2 add exch f2 sub exch 4 2 roll curveto
  2 -1 lineto ... } bind def
```

So: a plain turn-back is a **quarter circle of radius ½ box centred on the dot** (round style) or a right angle through the box centre (square style); the edge-to-corner transition is a cubic from `(0,½)` with control points `(0.3, ½)` and a point `0.3` back along the diagonal from the exit point `(1 − wp/2 − dp, wp/2 + dp)`, where `wp = w/√2`, `dp = d/√2` (the exit is pulled in from the corner by half the band's diagonal footprint so the band clears the crossing). Lines are deliberately extended one unit beyond the box so neighbouring knoxels overlap seamlessly; the EPS is drawn box by box in raster order with overdraw.

### 3.7 Edge cases and limits

Grid 1–200 per axis; boundary breaks are editable (deleting one makes a strand run off the panel, the howto's "piece of a larger pattern"); boxes can be masked; illegal pairs are auto-repaired toward the stroke just drawn; `.kn` save files are plain text.

### 3.8 Pseudocode: box → knoxel → draw

```
for each box (i,j):
    code = (v[i][j]?1:0) | (h[i][j]?2:0) | (v[i+1][j]?4:0) | (h[i][j+1]?8:0)
    k    = MASTER[(i+j) mod 2][code][(i mod 2) xor reverse]       # -1 impossible after fixup
    class[i,j] = new union-find node
for each box: union(class[i,j], class[neighbour(k)]) per the adjacency table
strand[i,j] = find(class[i,j]); renumber 0..N-1
for each box in raster order, if box on:
    translate to box; rotate/flip per k; stroke(path_k): [halo if over] edge-band, fill
```

---

## 4. dmackinnon1/celtic (JavaScript, no licence)

Source: `https://github.com/dmackinnon1/celtic` — all code lives under `js/` (the README's bare filenames are misleading): `js/celtic_base.js` (model), `js/celtic_display.js` (SVG renderers), `js/celtic_calc.js` (counts + per-strand coloured renderer), `js/celtic_editor.js` (click editor). SVG is built through a tiny `Bldr` helper in `js/bldrs.js` (not fetched). No LICENSE file in the tree.

### 4.1 Grid indexing

`Grid(ydim, xdim)` takes a height/width in *cells* and allocates a doubled lattice:

```js
// js/celtic_base.js — class Grid
constructor(ydim, xdim){
    this.ydim = 2*ydim - 1;
    this.xdim = 2*xdim - 1;
    ...
initialize(){
    for (let i = 0; i < this.xdim; i++){
        for (let j= 0; j < this.ydim; j++){
            let p = new Point(i,j, this);
            this.primaryGrid[i][j] = p;
            if ((i%2==0 && j%2 ==0)||(i%2==1 && j%2 ==1)){
                let n = new Node(i,j, this);
                this.nodes.push(n);
                this.secondaryGrid[i][j] = n;
                this.primaryGrid[i][j] = n
```

So `Grid(3,3)` gives `x,y ∈ [0,4]`. `primaryGrid[x][y]` holds *every* lattice point; the checkerboard subset with `x+y` even is additionally a `Node` (the "secondary grid"). `Point.isOnSecondary()` is exactly `x+y even`.

Terminology note (inferred): this inverts Mercat's vocabulary. The `x+y`-**even** "secondary nodes" are the gap/hole positions (Mercat's primary and secondary lattices lumped together); the `x+y`-**odd** plain points are the crossing sites. Every count/render routine branches on `isOnSecondary()`.

### 4.2 Break ("junction") representation

A break is a `Junction(sourceNode, medianPoint, targetNode, dir)`, `dir ∈ {"NS","EW"}`: two secondary nodes at lattice distance 2, orthogonally aligned, with the crossing point between them as `medianPoint`. The junction is registered on the median point, so "is this crossing blocked?" is `point.junctions.length != 0`.

`grid.from(x,y).to(x2,y2)` is not a line primitive — it always calls `boxFrame`, which lays junctions along the four sides of the bounding box; a same-row pair is a degenerate box:

```js
// js/celtic_base.js — Grid.boxFrame (top side shown; 3 more loops for bottom/left/right)
if ((p1.isEven() && p2.isOdd())||(p1.isOdd()&&p2.isEven())){ return; }
for (let i = xMin; i < xMax; i = i+2){
    let node = this.secondaryGrid[i][yMin];
    if (node == undefined) break;
    if (node.east() == null || node.eastEast() == null) break;
    if (node.east().junctions.length!=0) continue;
    let junction = new Junction(node, node.east(), node.eastEast(), "EW");
    this.junctions.push(junction);
}
```

Validation is weak: only the **x**-parity of the endpoints is checked (`isEven()` is `x%2==0`), not y; a non-node start breaks the loop via `undefined`; existing junctions are skipped, not duplicated. `borders()` = `boxFrame((0,0),(xdim-1,ydim-1))`; `innerFrame(step)` insets by `2*step`. The editor (`js/celtic_editor.js`, `setSourceOrTarget`) creates a single junction only when the clicked nodes satisfy `isNorthNeighbor`/`isEastNeighbor`… (`distance == 2`, shared row/col); otherwise it falls back to `boxFrame`. `removeJunctionAt(i,j)` refuses `i==0 || j==0 || i==xdim-1 || j==ydim-1`, protecting the outer border from the editor and `randomLines`.

### 4.3 Strand tracing vs. tile-per-cell

Two independent geometries exist:

- **Tile-per-secondary-node** (`celtic_display.js`): `BasicKnotDisplay.buildStructure` computes one `DisplayData` per `Node` (`polyCalc` + `lineCalc`) from that node's four neighbours' `junctions` lists. No tracing.
- **Tile-per-crossing with strand identity** (`celtic_calc.js`, `PrimaryKnotDisplay`): one `StrandGroup` per `x+y`-odd point; strands are traced into closed `Path`s purely to assign a colour index. Geometry stays local to each crossing's unit neighbourhood.

Strand ends are numbered 0..3 = NW, NE, SE, SW (inferred from `findNextStrand`). Local structure is fully determined by the junction through the point:

```js
// js/celtic_calc.js — StrandGroup.calculateStrands
if (this.point.junctions.length === 0){
    this.strands.push(new Strand(0,2, this));
    this.strands.push(new Strand(1,3, this));
} else if (this.point.hasNSJunction()){
    if (this.point.east() != null){ this.strands.push(new Strand(1,2, this)); }
    if (this.point.west() != null){ this.strands.push(new Strand(0,3, this)); }
} else if (this.point.hasEWJunction()){
    if (this.point.north() != null){ this.strands.push(new Strand(0,1, this)); }
    if (this.point.south() != null){ this.strands.push(new Strand(2, 3, this)); }
}
```

`Path.findNextStrand` hops diagonally: leaving end 0 (NW) enters the NW neighbour group at end 2, end 1→NE group end 3, end 2→SE end 0, end 3→SW end 1. `getNW` dereferences `point.north().west()` without null checks, so loop counting and `PrimaryKnotDisplay` require a closed border (inferred; every README example calls `grid.borders()` first).

### 4.4 Over/under rule

A pure checkerboard on the crossing's x coordinate. In the strand renderer:

```js
// js/celtic_calc.js — PrimaryDisplayData.lineCalc
strand = strandGroup.getStrand(0,2);
if (strand != null) { ...
    if (strandGroup.point.x % 2 == 0){
        this.crossing = new Line(new Point(x-(1/2), y-(1/2)),new Point(x+(1/2), y+(1/2)));
...
strand = strandGroup.getStrand(1,3);
if (strand != null) { ...
    if (strandGroup.point.x % 2 == 1){
        this.crossing = new Line(new Point(x+(1/2), y-(1/2)),new Point(x-(1/2), y+(1/2)));
```

I.e. crossing with **x even ⇒ NW–SE strand is over; x odd ⇒ NE–SW over**. The negative-space renderers encode the same rule from the node side: `DisplayData.lineCalc` branches on `node.x%2==0` and emits the gap segments in NE orientation for even-x nodes, SE for odd. (Checked by hand: the even-node east gap `(x+½,y)→(x+1,y−½)` lies on the NW–SE strand's path at parameter −¼ from the crossing `(x+1,y)`, so at odd-x crossings NW–SE is cut, matching the rule above.)

### 4.5 `celtic_calc.js` counts

`crossingCount(grid)` is one loop: `if (!point.isOnSecondary() && point.junctions.length == 0) count++`.

Region count does **not** use Euler's formula. It is the number of connected components of the junction graph over secondary nodes — each isolated node is a diamond-shaped region, nodes linked by a junction share a region:

```js
function regionCount(grid){
    let regions = [];
    for (let n in grid.nodes){
        let newSet = grid.nodes[n].getFullConnected();   // transitive closure over junctions
        let overlap = false;
        for (let r in regions){
            if (setsOverlap(newSet, regions[r])){ overlap = true; break; }
        }
        if (!overlap){ regions.push(newSet); }
    }
    return regions.length;
}
```

`getFullConnected()` is a fixed-point loop over `getOneStepConnected()` (north/south/east/west two-step neighbours whose median has a matching NS/EW junction). The perimeter nodes form one component when `borders()` is set, i.e. the unbounded region is counted. Loop count = `PathBuilder.buildAllStrands(); buildAllPaths(); allPaths.length` — every strand not yet claimed seeds a new `Path`, which follows `findNextStrand` until it revisits a contained strand. (`Path.totalPathLengths` references `this.allPaths` on the wrong class — dead/buggy code.)

### 4.6 Rendering geometry (`js/celtic_display.js`)

All renderers emit only SVG `line`, `circle`, `polygon` — **no arcs or Béziers**. Common constants: `edge = scale/8`, `junctionMultiplier = 2`, canvas `(xdim−1)·scale × (ydim−1)·scale`. Argument naming is confusing: `foreground` is the canvas background rect; `background` is the ink colour.

- **`BasicKnotDisplay`** ("negative space"): per node a diamond polygon with tips at `±½` on the axes, stroke `edge`; junctions as lines width `edge·2`, round caps; crossing gaps as short 45° lines width `edge·1.1` from a diamond tip to the adjacent diagonal node's tip. The band is whatever is *not* painted.
- **`BeveledKnotDisplay`**: `bevel = 1/4`; where a neighbour carries a junction the diamond tip becomes two points at `±bevel`, with an extra centre point at inside corners so bands appear to bend around walls.
- **`PositiveKnotDisplay`**: `edge = scale/2` (band width = half the lattice pitch), butt caps, joint circles `r = (edge/2)·0.95`. Each node emits half-diagonals from each unblocked neighbouring crossing to the node's cell-centre `(x±½, y±½)`; with a junction, a segment parallel to the wall at distance ½ plus short elbows to `(x±¼, y±¾)`. **Under-gap by omission**: the under strand's half-diagonals stop at the cell centres either side of the crossing; only the over strand's two halves pass through. Nothing is erased.
- **`RibbonKnotDisplay`**: `super.buildSVG()` then `stripeLines(this.edge/3, this.foregroundColor)` — the same segments redrawn narrower in the canvas colour, producing a two-tone ribbon.
- **`PrimaryKnotDisplay`** (in `celtic_calc.js`): `edge = scale/2`, corner-to-corner diagonals, circles `r = (edge/2)·0.96`. A `rounded` flag (default `true`) is the only "square vs smooth" switch: a bounce strand (ends 0,1) is `(x−½,y−½)→(x,y−⅓)→(x+½,y−½)` plus an apex circle when rounded, else a straight segment along the wall at `y−½`. The under-gap is erased: a `center` diamond of radius ¼ is filled and stroked (`stroke-width edge/2`) in the canvas colour, then the over diagonal is redrawn on top — painter's order, per crossing.

### 4.7 Per-strand palette

`Path.buildPath` stamps `strand.index = this.index` (the path's ordinal). `PrimaryDisplayData` wraps each primitive in `new Decorator(strand.index)`:

```js
// js/celtic_calc.js — Decorator.decorate
let colors = ['#a2b9bc', '#b2ad7f','#878f99','#6b5b95','#d6cbd3','#eca1a6','#bdcebe','#82b74b','#405d27'];
if (interactive.colorPallette != undefined){ colors = interactive.colorPallette; }
return colors[this.index%colors.length];
```

A `pallettes` map of named 5-colour sets (`blues`, `metro`, `pastel`, `neon`, …) feeds `interactive.colorPallette`. Colours wrap modulo palette length, so two loops can share a colour.

### 4.8 Random generation

```js
// js/celtic_base.js — Grid.randomLines(probability = 50)
for (let n in this.nodes){
    let node = this.nodes[n];
    if (randomInt(100) > probability) continue;
    let r = randomInt(4);
    if (r == 0) {
        if (node.south() != null && node.southSouth() != null) {
            if (node.south().junctions.length==0){
                junction = new Junction(node, node.south(), node.southSouth(), "NS");
                this.junctions.push(junction);
            } else {
                this.removeJunctionAt(node.south().x, node.south().y);
            }
```

Per node, with probability `probability/100`, pick a direction uniformly: **south/east toggle** (add if free, else remove — borders exempt via `removeJunctionAt`), **north/west add-only**. No symmetry, no connectivity check. The README example calls `borders()`, then `from(1,1).to(17,17)` (a second inner frame), then `randomLines()`.

### 4.9 Edge cases

`Point.north()` etc. return `null` at edges and most code checks it, except the `PathBuilder.getNW` family (crash without a closed border). `boxFrame` silently stops at grid edges. `randomLines` can remove user-placed interior junctions. Minor bugs: `Line` has `this.decorator - null;` (typo); one `PositiveDisplayData.lineCalc` branch tests `node.north!=null` (function, not call).

---

## 5. colerehbein/celtic-knots (TypeScript, MIT)

Source: `https://github.com/colerehbein/celtic-knots` (branch `main`), MIT. Vite + Vitest, zero runtime deps. Core files: `src/knot/types.ts`, `tiles.ts`, `pattern.ts`, `render.ts`, `engines/cutParity.ts`, `editor.ts`. README credits Janis Elsts' w-shadow.com generator. A second engine, `engines/sideState.ts` ("chip carving"), is out of scope (not fetched).

### 5.1 Cut lattice and coordinates

Knot size is `rows × columns` cells, both forced even (`editor.ts setKnotworkSize`: `if (rows % 2 === 1) rows++`). `computeCutDimensions` (`pattern.ts`) gives `cutRows = rows + 1`, `cutColumns = columns/2 + 1`; `CutGrid = CutState[][]` indexed `[row][column]`, `CutState ∈ {NO_CUT=0, HORIZ_CUT=1, VERT_CUT=2}`. Positions are staggered:

```ts
// src/knot/render.ts
export function getVisualCutCenter(s, cutRow, cutColumn) {
  let x = cutColumn * s.cellSize * 2;
  const y = cutRow * s.cellSize;
  if (cutRow % 2 === 0) { x += s.cellSize; }
  return { x, y };
}
export function getVisualNodeCenter(s, row, column) {
  let x = column * s.cellSize * 2;
  const y = row * s.cellSize;
  if (row % 2 === 1) { x += s.cellSize; }
  return { x, y };
}
```

In cell-vertex coordinates `(i, j)`: **cuts live on vertices with `i+j` odd** (crossing sites), **control nodes on vertices with `i+j` even** (holes between strands). Even cut-rows carry one unused trailing entry (`renderCuts` skips it); odd node-rows have one fewer node. A cut between two adjacent control nodes sits exactly on the crossing vertex between them — Mercat's break model with both Mercat lattices merged into one "control node" set, the same identification as dmackinnon1's secondary nodes (inferred).

### 5.2 The 36-entry tile matrix

`tiles[firstCut][secondCut][rowParity][colParity]`: 3 × 3 × 2 × 2 = 36. Verified. Selection in `renderKnotwork`:

```ts
// src/knot/render.ts — renderKnotwork
const rowParity = ((y + 1) % 2) as Parity;
const colParity = ((x + 1) % 2) as Parity;
if (colParity === ODD) {
  firstCut = cuts[y + 1][x / 2];        secondCut = cuts[y][x / 2];
} else if (rowParity === ODD) {
  firstCut = cuts[y + 1][(x + 1) / 2];  secondCut = cuts[y][(x - 1) / 2];
} else {
  firstCut = cuts[y + 1][(x - 1) / 2];  secondCut = cuts[y][(x + 1) / 2];
}
tileFor(firstCut, secondCut, rowParity, colParity)(ctx, s);
```

Each cell has exactly two `i+j`-odd corners, diagonally opposite: one on its bottom edge (`firstCut`, cut-row `y+1`), one on its top edge (`secondCut`, cut-row `y`); the parity cases pick the right column for each. So **a cell is one strand piece joining its two crossing corners**, and the tile key is `(state at bottom crossing, state at top crossing, which diagonal, which end goes under)`. Tile semantics (`tiles.ts`):

| `[first][second]` | tile | meaning |
|---|---|---|
| `NO_CUT, NO_CUT` | `drawStraightCross` ×4 rotations | diagonal band, end-cap at the under end |
| `HORIZ, VERT` / `VERT, HORIZ` | `drawCorner` rot 0/90 or 180/270 | quarter-ring around the hole corner: top-mid ↔ side-mid |
| `HORIZ, HORIZ` | `drawHorizontalLine` | band across mid-height |
| `VERT, VERT` | `rotate(drawHorizontalLine, 90)` | band across mid-width |
| one `NO_CUT`, one cut | `drawCurvedCross` (over/under, mirrored, rotated) | edge-midpoint ↔ crossing corner via Béziers |

Matrix excerpt showing parity → over/under:

```ts
// src/knot/tiles.ts
matrix[NO_CUT][NO_CUT][ODD][ODD]   = drawStraightCross;
matrix[NO_CUT][NO_CUT][ODD][EVEN]  = rotate(drawStraightCross, 90);
matrix[NO_CUT][NO_CUT][EVEN][EVEN] = rotate(drawStraightCross, 180);
matrix[NO_CUT][NO_CUT][EVEN][ODD]  = rotate(drawStraightCross, 270);
...
matrix[VERT_CUT][NO_CUT][EVEN][EVEN] = curvedCrossOver;
matrix[VERT_CUT][NO_CUT][ODD][ODD]   = curvedCrossUnder;
matrix[VERT_CUT][NO_CUT][EVEN][ODD]  = flipHorizontally(curvedCrossUnder);
matrix[VERT_CUT][NO_CUT][ODD][EVEN]  = flipHorizontally(curvedCrossOver);
```

Every entry is initialised to `drawError` (red crossed square) and then overwritten; the test suite guards against leaks.

### 5.3 Base drawing functions and composition

Three base shapes plus the two wrappers. `h = round(stringSize/√2)` is the along-edge offset of a 45° band of width `stringSize`:

```ts
// src/knot/tiles.ts — drawStraightCross (band from bottom-left to top-right)
ctx.moveTo(0, s.cellSize); ctx.lineTo(0, s.cellSize - h);
ctx.lineTo(s.cellSize - h, 0); ctx.lineTo(s.cellSize, 0);
ctx.lineTo(s.cellSize, h); ctx.lineTo(h, s.cellSize);
ctx.closePath(); ctx.fill();
ctx.beginPath();
ctx.moveTo(0, s.cellSize - h); ctx.lineTo(s.cellSize - h, 0);   // upper edge
ctx.moveTo(h, s.cellSize); ctx.lineTo(s.cellSize, h);            // lower edge
ctx.lineTo(s.cellSize - h, 0);                                   // END CAP at top-right
ctx.stroke();
```

```ts
// src/knot/tiles.ts — rotate (flipHorizontally is the same shape: save; scale(-1,1); translate(-cellSize,0); fn; restore)
export function rotate(fn: TileFn, degrees: number): TileFn {
  return (ctx, s) => {
    ctx.save();
    ctx.translate(s.cellSize / 2, s.cellSize / 2);
    ctx.rotate((degrees / 180) * Math.PI);
    ctx.translate(-s.cellSize / 2, -s.cellSize / 2);
    fn(ctx, s); ctx.restore(); };
}
```

`drawCorner` uses two `quadraticCurveTo` calls with the control point at `(half±halfString, half±halfString)` — a quadratic approximation of quarter-circles of radii `half ± stringSize/2` centred on the cell's top-left vertex (a hole). `drawCurvedCross` uses cubic Béziers with control points `(half − halfString, half − 0.4h)` and `(cellSize − h − 2, 2)`; the `topCpLength = 2` is raw pixels, not scaled (inferred: tuned for the default 30px cell).

### 5.4 Over/under — where parity enters

Parity enters twice. (a) For straight crossings, only via rotation: the cap is baked into one end and the four `rotate(…)` entries place it. (b) For curved crossings, via an explicit flag:

```ts
// src/knot/tiles.ts — drawCurvedCross outline
ctx.moveTo(half - halfString, s.cellSize);
leftSideCurve();
if (crossOver) {
  ctx.moveTo(s.cellSize, h);      // break the outline: other strand passes over → no cap
} else {
  ctx.lineTo(s.cellSize, h);      // draw the cap: this strand goes under
}
rightSideCurve();
ctx.stroke();
```

Working the rotations through (inferred): at crossing vertex `(i, j)`, **`i` odd ⇒ NW–SE strand over; `i` even ⇒ NE–SW over** — the mirror of dmackinnon1's convention, equally valid.

**How the under-gap is produced**: neither painter's order nor masks. All bands share one `fillStyle`, so overlapping fills are invisible; the illusion lives entirely in the stroke outline. The under band's cap `(cellSize−h, 0)→(cellSize, h)` sits at perpendicular distance `stringSize/2` from the crossing vertex — exactly where the over band's edge runs — so the cap *is* the over band's edge, and the under band's own edges stop at it. The over band is never drawn inside the under band's cell; its continuity is implied by its edges in the two other cells at that vertex plus the caps. With `strokeColor == stringColor` the knot degenerates to a flat lattice.

### 5.5 Symmetric randomize

```ts
// src/knot/pattern.ts — makeBetterRandomPattern, per iteration (totalCuts = floor(cutRows*cutColumns*0.3) by default)
const maxColumns = row % 2 ? cutColumns : cutColumns - 1;
let possibleStates = states;                        // [NO_CUT, VERT_CUT, HORIZ_CUT]
if (row === 0 || row === cutRows - 1) { possibleStates = [NO_CUT, HORIZ_CUT]; }
else if (column === 0 || column === maxColumns - 1) { possibleStates = [NO_CUT, VERT_CUT]; }
...
randomCuts[row][column] = newState;
const mirrorColumn = maxColumns - column - 1;
if (random() * (bilateral + quadrilateral) <= bilateral) {
  randomCuts[row][mirrorColumn] = newState;                       // L-R only
} else {
  randomCuts[row][mirrorColumn] = newState;                       // four-way
  randomCuts[cutRows - row - 1][column] = newState;
  randomCuts[cutRows - row - 1][mirrorColumn] = newState;
}
```

Row and column are uniform random; `bilateral`/`quadrilateral` weights default 50/50. Border rows accept only horizontal cuts, border columns only vertical. `NO_CUT` is a legal "placement", so later iterations can erase earlier ones. Cut *type* is unchanged under mirroring (axis-aligned walls are mirror-invariant). `random` is injectable; `CutParityEngine.randomize(seed)` passes `mulberry32(seed)`.

### 5.6 Rendering constants

`DEFAULT_SETTINGS` (`types.ts`): `rows 12, columns 12, cellSize 30, stringSize 12, strokeWidth 2`, `stringColor '#FF9A39'`, `strokeColor '#000000'`, `backgroundColor '#FFFFFF'`, `OUTPUT_OFFSET {x:15, y:10}`, `MIN_CANVAS 600×500`. Clamps in `editor.ts`: `cellSize ≥ 12`; `stringSize, strokeWidth ∈ [1, cellSize−2]`. `renderKnotwork` sets `lineCap='square'`, `lineJoin='round'`, draws columns-outer/rows-inner, optionally stopping after `revealCells` for the reveal animation. Optional glow: `shadowColor = stringColor; shadowBlur = stringSize/2`. Export re-renders at 1×/2×/4× via `ctx.scale`.

### 5.7 Border open/close

`setBorderState(cuts, 'open'|'closed')` (`pattern.ts`) writes `HORIZ_CUT` (or `NO_CUT`) into `cuts[0][c]` and `cuts[cutRows−1][c]` for `c < cutColumns−1`, and `VERT_CUT` (or `NO_CUT`) into `cuts[row][0]` and `cuts[row][cutColumns−1]` for every **odd** `row` — only odd cut-rows reach the left/right edges. Closed = walls on every perimeter crossing. Open = strands run off the canvas as stubs — legal here, unlike dmackinnon1 where it crashes tracing.

### 5.8 Cut editing rules

`canCut(a, b)`: distinct, and either same row (any distance) or same column with `a.row % 2 === b.row % 2`. `applyCut` normalises direction, offsets horizontal columns by `start.row % 2`, writes `[startColumn, endColumn)` or every second row in `(start.row, end.row)`, and toggles to `NO_CUT` if the first target already holds that type.

### 5.9 Tests (Vitest)

`tiles.test.ts`: (1) all 36 matrix cells call `fill`/`fillRect` and never `strokeRect` (the `drawError` fingerprint); (2) `tileFor` indexes the matrix; (3) `rotate` emits `save, translate×2, rotate(π/2), restore`, `flipHorizontally` emits `scale(-1,1)`. `pattern.test.ts`: `computeCutDimensions(12,12) → {13,7}`; empty-pattern shape; random-pattern shape/value validity; 50 trials × 200 cuts never place `VERT_CUT` on border rows or `HORIZ_CUT` on interior border columns; `setBorderState` closed/open; `isSameNode`; `canCut` accept/reject; `applyCut` ranges (end-exclusive), toggle-off, click-order independence. No test checks topological invariants (loop count, strand continuity, over/under alternation). Further test files (editor events, engine switching, undo, share links, SVG export, reveal, RNG, PWA) were not fetched.

---

## 6. loopspace/celtic — the TikZ `celtic` library (LPPL 1.3c)

Files read: `celtic.dtx` (1,092 lines, LaTeX3/expl3; the `.sty`/library is generated from it) and `celtic_doc.tex`. Version 1.1, 2016-02-19.

### 6.1 Representation

- Canvas: the rectangle `(0,0)–(W,H)` in TikZ units (`size={W,H}` or `width`/`height`).
- Crossings: integer points `(x,y)` with `1 ≤ y ≤ H−1`, `x` from `1 + (y mod 2)` to `W−1` in steps of 2 — i.e. **all interior lattice points with `x + y` odd**. Border points are never crossings.
- Walls: a per-crossing token `crossing x-y` holding `|` or `-`; drawn as `(x,y−1)–(x,y+1)` or `(x−1,y)–(x+1,y)` in the `celtic bar` style. There is no separate wall list — a wall *replaces* a crossing.
- Used-flags: `crossing used x-y` is `X` for every crossing at the start and cleared when a traced path passes under it or when the user lists it under `ignore crossings`.

```latex
% celtic.dtx — per-crossing data
\cs_new_nopar:Npn \celtic_do_crossing:nnn #1#2#3
{ \tl_if_empty:nTF {#1}
  { \tl_clear:c {crossing used \int_eval:n {#2} - \int_eval:n {#3}} }      % ignore as start point
  { \tl_set:cn {crossing \int_eval:n {#2} - \int_eval:n{#3}}{#1} } }        % wall | or -
```

`symmetric crossings` applies the same action to `(x,y)`, `(W−x,y)`, `(x,H−y)`, `(W−x,H−y)` — four-fold reflection in the rectangle's mid-lines (`\celtic_maybe_symmetric:nnnn`). Ranges `n:m` in `x` or `y` step by 2 so that `x+y` stays odd.

**Why `x+y` odd and `size` even (inferred from the stepping):** a strand moves `(±1,±1)` per step, so `x+y` parity is invariant and all crossings must share one parity class; the boundary hits are then at points `(0,odd)`, `(W,·)` etc. If `W` (or `H`) is odd, the rectangle corner `(W,0)` has odd parity and is reachable: both the `x==W` and `y==0` bounces fire at once, the direction reverses onto itself and the tracer produces a degenerate spur. Even sizes keep every corner on the even lattice, which is the same parity condition Cromwell/Fisher–Mellor state as "an even number of strings".

### 6.2 The tracer

For every crossing (in row-major order) `\celtic_generate_path:nnn` tries to start a component: it is skipped if the point carries a wall or its used-flag is already empty. Otherwise the component counter is incremented and the walk begins with

```
dx = flip · (2·(x mod 2) − 1),   dy = +1          % chirality from the column parity of the start crossing
```

`\celtic_next_crossing:` then produces **one segment running from an under-crossing to the next under-crossing**, passing exactly one over-crossing in between ("the first will be the overpass"):

```latex
\bool_do_until:nn {\int_compare_p:n {\l__celtic_cross_int > 1}}
{ \int_add:Nn \l__celtic_x {\l__celtic_dx}  \int_add:Nn \l__celtic_y {\l__celtic_dy}
  % wall here?  | : dx = -dx ; path point (x + .5*dx, y)      - : dy = -dy ; path point (x, y + .5*dy)
  % x == 0 or x == W : treated as |      y == 0 or y == H : treated as -
  % no bounce: append crossing point (x,y); the first one is recorded as the over-crossing,
  %            the second clears its used-flag (it is an under-crossing) and ends the segment
}
```

Because every segment starts and ends at an under-crossing with the single over-crossing in the middle, alternation is built into the segmentation; the initial `dx` from column parity makes all components agree, and `flip` negates it globally. Termination: back at the starting coordinates, or `max steps` (default **20 segments per component**) exceeded, which raises a warning "Paths may not be correctly constructed". Component number is stored with every segment (`celtic path N` styles).

### 6.3 Curve geometry

Segments are TikZ `to[out=…,in=…]` curves (Hobby-free, plain `to` with 45°/90° tangents) and straight `--`:

- crossing → crossing with no bounce in between: `--` (straight diagonal);
- approach to a wall or edge bounce: `to[out=(90−45·dx)·dy, in=−90·dy]` for a vertical bounce, `to[out=…, in=90+90·dx]` for a horizontal one; the bounce apex is placed **half a unit off the wall point** toward the incoming side (`(x + .5·dx_new, y)` / `(x, y + .5·dy_new)`), so the strand grazes the wall rather than touching the crossing point;
- two consecutive bounces (the strand trapped in a corner between two walls): a right angle `-|` or `|-` — the pointed return;
- leaving a bounce toward the next crossing: `to[out=lout, in=(−90−45·dx)·dy]` where `lout` was recorded at the bounce (`90·dy`, `90−90·dx`, …).

No radii or handle lengths are exposed; the shapes come from TikZ's default `to` curve tension.

### 6.4 Over/under rendering — clip and redraw

Two passes over the stored segments (`\celtic_render_path:`):

1. Draw every segment with `celtic path` (+ `celtic path N`). The style is expected to be a TikZ `double` stroke (background-coloured outer line = the two kerbs' gap colour, inner coloured line = the band).
2. Measure the resulting total line width `L`, then for each segment, clip to a diamond centred on its **over-crossing** and redraw:
   - inner diamond, half-diagonal `√2·(L + inner clip)` (default `inner clip = 1`): redraw only the `double background` (wide background-coloured stroke) — this erases the under strand around the crossing;
   - outer diamond, half-diagonal `√2·(L + outer clip)` (default `outer clip = 2`): redraw only the `double foreground` (the coloured band) — this restores the over strand slightly further out so no seam shows.

```latex
\fp_set:Nn \l__celtic_inner_clip_fp {sqrt(2) * (\l__celtic_clip_fp + \l__celtic_inner_fp)}
\fp_set:Nn \l__celtic_clip_fp       {sqrt(2) * (\l__celtic_clip_fp + \l__celtic_outer_fp)}
\clip \l__celtic_crossing_tl +(-inner,0) -- +(0,inner) -- +(inner,0) -- +(0,-inner) -- cycle;
\path[celtic path/.try, celtic path N/.try, double background] <segment>;
\clip ... outer ...;  \path[..., double foreground] <segment>;
```

The two parts of the doubled path are drawn separately because clipping an anti-aliased `double` stroke leaves the lower path showing through (comment in the source). Styles: `celtic surround` (the rectangle), `celtic bar` (walls), `celtic path`, `celtic path N` (per-component override, e.g. colours).

### 6.5 Limitations

Rectangular only; walls only at crossing points (no cell masking except via `ignore crossings`, which simply never *starts* a component at a point — if no other component reaches it, that region stays empty); TeX speed (recursion limit); no export other than the TikZ picture.

### 6.6 Pseudocode (tracer + clip-redraw)

```
for y in 1..H-1, x in (1 + y mod 2)..W-1 step 2:
    if wall[x,y] or not unused[x,y]: continue
    comp += 1; (ox,oy)=(x,y); dx = flip*(2*(x mod 2)-1); dy = +1
    repeat:
        seg = []; crossings = 0; over = none
        while crossings < 2:
            x += dx; y += dy; bounced = false
            if wall[x,y] == '|' or x in {0,W}: dx = -dx; seg += apex(x + .5dx, y); bounced = true
            if wall[x,y] == '-' or y in {0,H}: dy = -dy; seg += apex(x, y + .5dy); bounced = true
            if not bounced:
                seg += (x,y)
                if over is none: over = (x,y) else: unused[x,y] = false
                crossings += 1
        store(seg, over, comp)
    until (x,y) == (ox,oy) or steps > max_steps
draw all segs (double stroke)
for each seg: clip diamond(over, √2(L+inner)) → draw background part; clip diamond(over, √2(L+outer)) → draw foreground part
```

---

## 7. Cross-tool answers

### (a) Lattice conventions

| Tool | Unit of the state array | Where crossings live | Where breaks live | Parity convention |
|---|---|---|---|---|
| hanzi-knot | N×N wall cells; rope grid `(i,j)`, `0..2N` | rope vertices with `i+j` odd | interior unit cell edges; `V(a,b)` ↔ crossing `(2a, 2b+1)`, `H(a,b)` ↔ `(2a+1, 2b)` | `i` even = V-type crossing, `i` odd = H-type |
| celtic-knot-maker | doubled lattice `(X,Y)`, `W=2·cols`, `H=2·rows` | inner points with `X+Y` odd | one byte per crossing: `CROSS/H/V`; border virtual (`X∈{0,W}` ⇒ V, `Y∈{0,H}` ⇒ H) | `X` even ⇒ crossing on a vertical cell side |
| ckt | `w×h` unit boxes; corners `(i,j)` | box corners with `i+j` odd | unit edges `v[i][j]`, `h[i][j]`; a breakline = 2 unit edges meeting at a crossing corner | markers `(even,even)` / `(odd,odd)`; box parity `(i+j)`; column parity `i` |
| dmackinnon1 | `(2w−1)×(2h−1)` points | points with `x+y` **odd** | `Junction` on the crossing point between two `x+y`-even nodes at distance 2 | `x` even ⇒ NW–SE over |
| colerehbein | `rows×columns` cells (forced even); cut grid `[rows+1][columns/2+1]` | cell vertices with `i+j` odd (staggered rows) | `CutState` per crossing vertex: `NO/HORIZ/VERT` | `(row+1) mod 2`, `(col+1) mod 2` index the tile matrix |
| TikZ `celtic` | rectangle `(0,0)–(W,H)`, W,H even | integer points with `x+y` odd, interior | a wall token `|`/`-` **replaces** the crossing | start `dx = flip·(2·(x mod 2)−1)` |

All six are the same lattice: crossings on the odd-parity sublattice, holes/dots on the even-parity sublattice, a break being a state attached to a crossing (or, in ckt, the two unit edges through it). hanzi-knot and celtic-knot-maker store the break *on* the crossing as an orientation; ckt stores edges and derives the crossing state; dmackinnon1 stores it as an object linking the two dots.

### (b) Over/under rule

| Tool | Rule as coded | Equivalent form |
|---|---|---|
| hanzi-knot | `over = (i % 2 === 0) ? slash === '/' : slash === '\\'` | V-type (i even): "/" over |
| celtic-knot-maker | `back = (X % 2 === 0) !== flip` → "\" over when X even | X even: "\" over (global flip of hanzi) |
| ckt | pair index `(i mod 2) xor reverse` selects which corner the box's band goes under | column parity |
| dmackinnon1 | `point.x % 2 == 0` ⇒ NW–SE ("\") over | x even: "\" over |
| colerehbein | rotation of the capped tile + `crossOver` flag; works out to `i odd` ⇒ NW–SE over | i odd: "\" over (= hanzi) |
| TikZ | first crossing met after an under-crossing is the over-crossing; chirality from start `dx` | column parity of the start |

All are the chequerboard rule on the crossing's column parity; they differ only by a global flip (hanzi/colerehbein vs celtic-knot-maker/dmackinnon1) and every tool exposes that flip as an option or constant. None traces a strand to decide over/under; TikZ gets it from segmentation, which is equivalent.

### (c) Component counting

| Tool | Method |
|---|---|
| hanzi-knot | trace every directed state; register state and its reverse partner under one loop id; count loops |
| celtic-knot-maker | trace from each cell's four edge midpoints with `seen[]` on segment midpoints; `loops.length` |
| ckt | union-find over boxes using the knoxel adjacency table (no tracing) |
| dmackinnon1 | trace strand ends 0–3 through `findNextStrand`; count `Path`s (requires closed border) |
| colerehbein | not computed |
| TikZ | each successful start increments the component counter during tracing |

### (d) Turn-back construction

| Tool | Shape | Construction |
|---|---|---|
| hanzi-knot | rounded 90° | one quadratic Bézier, control at the crossing vertex, legs trimmed by `rr = min(filletRadius, 0.45·segLen)`, `filletRadius = 0.34` cell |
| celtic-knot-maker | rounded | one cubic from midpoint `m` to midpoint `b` with controls `m + 0.45(q−m)`, `b + 0.45(q−b)`, `q` = break point |
| ckt (round) | quarter circle | radius ½ box centred on the marker corner; square style = right angle at the box centre |
| ckt (edge→corner) | cubic | controls `(0.3, 0.5)` and `0.3` back along the diagonal from the exit |
| dmackinnon1 | polyline | `(x−½,y−½) → (x, y−⅓) → (x+½, y−½)` plus an apex circle when `rounded`; square = straight segment along the wall |
| colerehbein | quadratic quarter-rings | `drawCorner`: two `quadraticCurveTo` with control at `(half ± halfString, half ± halfString)` |
| TikZ | `to[out,in]` with 45°/90° tangents; apex ½ unit off the wall; `-|` right angle when two walls meet | default TikZ tension |

### (e) Validation of illegal breaks

| Tool | Validates? | Rule |
|---|---|---|
| ckt | yes, on edit | two perpendicular unit breaks may not meet at a crossing corner (`fixup_breaks`) |
| hanzi-knot | yes, structurally | wall graph must have degree ≤ 2 at every lattice point and no cycles (`β₁ = 0`); 2×2 checkerboard bitmap windows rejected |
| celtic-knot-maker | by construction | one state per crossing (`CROSS/H/V`), so crossing breaks cannot be expressed |
| colerehbein | by construction + border rules | one `CutState` per crossing; border rows only `HORIZ`, border columns only `VERT`; `canCut` same-row / same-parity-column |
| dmackinnon1 | weak | x-parity of endpoints only; existing junctions skipped |
| TikZ | by construction | one wall token per crossing |

Lesson: storing the break as a **per-crossing orientation** (hanzi, celtic-knot-maker, colerehbein, TikZ) makes the illegal configurations unrepresentable; storing unit edges (ckt) or dot-pairs (dmackinnon1) needs a repair step.

---

## 8. Reusable pseudocode (consolidated)

```
# Lattice: cells cols×rows; doubled coords X∈[0,2cols], Y∈[0,2rows]; crossings at X+Y odd, interior.
# Break state per crossing: CROSS | H (reflects dy) | V (reflects dx). Border virtual: X∈{0,W} acts as V, Y∈{0,H} as H.

state_at(X,Y):
    if X==0 or X==W: return V
    if Y==0 or Y==H: return H
    return breaks[X,Y]

step(X,Y,dx,dy):                       # arrive at crossing (X,Y) travelling (dx,dy)
    s = state_at(X,Y)
    if s==V: dx = -dx
    if s==H: dy = -dy
    return (X+dx, Y+dy, dx, dy)

trace():                               # every strand exactly once
    loops = []
    for each directed state (X,Y,dx,dy) with X+Y odd, valid:
        if visited: continue
        loop = []; cur = (X,Y,dx,dy)
        repeat:
            mark cur and reverse(cur) = (X-dx, Y-dy, -dx, -dy) as visited   # hanzi-knot trick: no double traversal
            loop.append(cur); cur = step(cur)
        until cur == start
        loops.append(loop)
    return loops

over(X,Y,dx,dy, flip):                 # local parity rule; convention A ("/" over on even X); flip for convention B
    slash = (dx==dy) ? '\' : '/'
    return ((X % 2 == 0) == (slash == '/')) != flip

count_components(breaks) = len(trace())     # or union-find over cell pieces (ckt)

toggle_effect(X,Y, newstate):          # ±1 law, hanzi-knot passage-state test
    a,b = passage_states(X,Y, currently_walled)   # the two directed states through the crossing
    if find(a) != find(b): result = -1 (merge)    # different loops ⇒ merge
    else:                  result = +1 (split)    # same loop ⇒ split  (type-0-only grids: never 0)

repair_to_single_loop():               # hanzi-knot
    parity: require (N + #walls) odd (odd N); else drop one leaf wall
    candidates in cost order (open, retract, extend, fill, bridge); accept only if merge; union; loops -= 1
    fallback: flip all four walls of a cell, re-trace, keep best, de-dup signatures, maxFlips 200

join_strands():                        # celtic-knot-maker (brute force)
    for pass in 1..4, for each symmetry orbit in random order, for each other state:
        apply to orbit; if count_components() < cur: keep; else revert

mirror_edit(X,Y,state, mode):          # celtic-knot-maker / KnotWize
    images = {(X,Y)} ∪ {(W-X,Y) if mirror-x} ∪ {(X,H-Y) if mirror-y} ∪ {(W-X,H-Y) if both}
    for each image: breaks[image] = state    # axis-aligned H/V breaks are mirror-invariant; weave recomputed by parity
```

Two equivalent parity conventions are in use — "/" over on even `i` (hanzi-knot, colerehbein) and "\" over on even `X` (celtic-knot-maker, dmackinnon1) — related by one global flip; expose it as a user option.

---

## 9. Licences of code read

| Repo | Licence (source) |
|---|---|
| Zhiyao-Yan/hanzi-knot | MIT (GitHub API `spdx_id: MIT`) |
| evoluteur/celtic-knot-maker | MIT (GitHub API) |
| megacoder/ckt | none (no LICENSE file; original site said "free for noncommercial use") |
| dmackinnon1/celtic | none (GitHub API `license: null`) |
| colerehbein/celtic-knots | MIT (GitHub API) |
| loopspace/celtic | LPPL 1.3c (CTAN page / README) |

Reuse of unlicensed code (ckt, dmackinnon1) should be limited to ideas, not copy; everything else is MIT/LPPL.
