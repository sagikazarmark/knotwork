# The `.knot` Document — format reference (version 1.6)

This is the user-facing reference of the file format written and read by
[`knotwork-format`](../../crates/format) 0.1 (format versions **1.0.0**, **1.1.0**, **1.2.0**, **1.3.0**, **1.4.0**, **1.5.0** and **1.6.0**:
1.1 adds the `polar` and `lattice` Source kinds, §3.5–3.6; 1.2 the `border` Source kind
and Capsules, §3.7–3.8; 1.3 the Style keys `variable_width` and `deformation`, §4.2–4.3; 1.4 the Style key `effects`, §4.4; 1.5 the `biarc` Curve family kind and `meta_offset` as a fraction of the edge, §4; 1.6 the Style key `ornament`, §4.5;
a Document is stamped with the smallest version that holds it, so a plain Grid
or Free graph can stay at 1.0.0 while a Biarc style requires at least 1.5.0). It
describes what the code does; the design rationale is in
[`docs/spec/05-format.md`](../spec/05-format.md) and the terms are those of the
glossary, [`CONTEXT.md`](../../CONTEXT.md).

Machine-readable schemas (JSON Schema draft 2020-12, generated from the code by
`knotwork schema`):

| file | `$id` | generate with |
|---|---|---|
| [`knot-1.schema.json`](knot-1.schema.json) | `https://knotwork.cc/schema/knot-1.json` | `knotwork schema document` |
| [`knot-report-1.schema.json`](knot-report-1.schema.json) | `https://knotwork.cc/schema/knot-report-1.json` | `knotwork schema report` |
| [`knot-preset-style-1.schema.json`](knot-preset-style-1.schema.json) | `https://knotwork.cc/schema/knot-preset-style-1.json` | `knotwork schema preset --kind style` |
| [`knot-preset-material-1.schema.json`](knot-preset-material-1.schema.json) | `https://knotwork.cc/schema/knot-preset-material-1.json` | `knotwork schema preset --kind material` |
| [`knot-preset-profile-1.schema.json`](knot-preset-profile-1.schema.json) | `https://knotwork.cc/schema/knot-preset-profile-1.json` | `knotwork schema preset --kind profile` |
| [`knot-pack-1.schema.json`](knot-pack-1.schema.json) | `https://knotwork.cc/schema/knot-pack-1.json` | `knotwork schema pack` |
| [`knot-lesson-1.schema.json`](knot-lesson-1.schema.json) | `https://knotwork.cc/schema/knot-lesson-1.json` | `knotwork schema lesson` |
| [`knot-exercise-1.schema.json`](knot-exercise-1.schema.json) | `https://knotwork.cc/schema/knot-exercise-1.json` | `knotwork schema exercise` |
| [`knot-corpus-1.schema.json`](knot-corpus-1.schema.json) | `https://knotwork.cc/schema/knot-corpus-1.json` | `knotwork schema corpus` |
| [`knot-glyph-1.schema.json`](knot-glyph-1.schema.json) | `https://knotwork.cc/schema/knot-glyph-1.json` | `knotwork schema glyph` |

Every object in the schemas allows additional properties and every tagged union
accepts an unknown `kind`, so a file written by a newer 1.x version still validates.

Contents: [1 A minimal Document](#1-a-minimal-document) · [2 Top level](#2-top-level) ·
[3 Design](#3-design) · [4 Style](#4-style) · [5 View, editor, fabrication,
presets](#5-view-editor-fabrication-presets) · [6 Writing rules](#6-writing-rules) ·
[7 Unknown data](#7-unknown-data) · [8 Limits](#8-limits) · [9 Versioning and
migration](#9-versioning-and-migration) · [10 Errors and notices](#10-errors-and-notices) ·
[11 Compact code](#11-compact-code) · [12 Embedding in SVG and PNG](#12-embedding-in-svg-and-png) ·
[13 Preset files](#13-preset-files) · [14 Importers](#14-importers) · [15 Fixtures](#15-fixtures) ·
[16 Pattern packs](#16-pattern-packs) (glyphs: [16.5](#165-zoomorph-glyphs-headsjson))

## 1. A minimal Document

The smallest valid file — a 2×3 Plait with the default Style (every Style key is
optional on read):

```json
{
  "format": "knot",
  "format_version": "1.0.0",
  "design": { "source": { "kind": "grid", "cols": 2, "rows": 3 } },
  "style": {}
}
```

What Knotwork writes for it (`knotwork convert in.knot out.knot`; this is
[`fixtures/1.0.0/plait-2x3/fixture.knot`](../spec/fixtures/1.0.0/plait-2x3/fixture.knot)):

```json
{
  "format": "knot",
  "format_version": "1.0.0",
  "design": {
    "source": {
      "kind": "grid",
      "cols": 2,
      "rows": 3,
      "border": "closed",
      "breaks": []
    },
    "global_flip": false,
    "weave_mode": "plain"
  },
  "style": {
    "cell_size": { "value": 10, "unit": "mm" },
    "width": { "value": 0.3, "unit": "cell" },
    "gap": { "value": 0.5, "unit": "width" },
    "cusp": "pointed",
    "crossing_angle_deg": 45,
    "crossing_slide": 0.5,
    "sharpen_corners": false,
    "stroke": {
      "kind": "ribbon",
      "outline": { "width": { "value": 0.15, "unit": "width" }, "colour": "#000000" }
    },
    "colouring": { "kind": "per_strand", "overrides": {} },
    "palette": { "ref": "knot.okabe_ito" },
    "background": "#ffffff",
    "construction": { "grey_k": 15, "dots": true, "breaks": true, "bands": true, "cell_lines": false }
  }
}
```

(The real file puts every object on its own lines — see §6; it is folded here for
reading.)

## 2. Top level

Keys in the order they are written. **Required**: `format`, `format_version`,
`design` (with `design.source`), `style` (may be `{}`).

| key | type | default when absent | meaning |
|---|---|---|---|
| `format` | `"knot"` | — (required) | Always first, for sniffing. Anything else: `NotKnotDocument`. |
| `format_version` | semver string | — (required) | The format version the file follows (§9). |
| `app_version` | string | absent | Informational only; never used for logic. |
| `created`, `modified` | RFC 3339 UTC string | absent | Only written when the user enabled dates; off by default (privacy, and so that `write(parse(x)) == x`). |
| `meta` | object | empty | `title`, `author`, `licence` (SPDX id or free text), `notes` (importers record their source here), `tags` (array of strings), `citation` (source note for historical reconstructions), `template` (`true` when the file is offered as a Template). All optional; empty values are not written. |
| `design` | object | — (required) | §3. |
| `style` | object | — (required) | §4. |
| `view` | object | `finished`, no camera | §5. |
| `editor` | object | empty | §5. |
| `fabrication` | object | absent = Purpose Screen, Profile `screen` | §5. |
| `presets_inline` | object | empty | §5. |
| `_migration_notes` | array | empty | Data a migration could not map (§9); never removed by Knotwork. |

## 3. Design

```jsonc
"design": {
  "source": { "kind": "grid" | "free" | "polar" | "lattice" | "border", … },  // required
  "overrides": { "edges": [...], "vertices": [...], "strands": [...] },  // optional
  "global_flip": false,                                       // default false: inverts every Crossing
  "weave_mode": "plain",                                      // "plain" (default) | "free" | { "kind": "twill", "over": n, "under": n }
  "terminations": [...],                                      // optional
  "capsules": [...],                                          // optional (1.2): Capsule placements, §3.8
  "capsule_library": [...]                                    // optional (1.2): Capsules defined inline, §3.8
}
```

`weave_mode`: `"plain"` is the alternating weave; `"free"` is plain plus explicit
Flips; `twill` parses but no Knot can be built from it yet. An unknown string or
`kind` is kept verbatim and makes the Design unbuildable (§7). Capsules (§3.8) are
unknown to 1.0 and 1.1 readers, which keep them verbatim with the Design unbuildable.

### 3.1 Grid Source

```json
"source": {
  "kind": "grid",
  "cols": 8,
  "rows": 8,
  "border": "closed",
  "breaks": [[3, 2, "h"], [13, 2, "h"], [3, 14, "h"], [13, 14, "h"]],
  "masks": [[2, 2, 4, 4]],
  "stitch": { "cell": 10, "width": 3, "gap": 1 }
}
```

| key | type | default | rules |
|---|---|---|---|
| `cols` | integer | required | 1 ‥ 1024 cells. |
| `rows` | number | required | 0.5 ‥ 1024 in steps of ½. A half-integer (`2.5`) gives a staggered edge: ⌈rows⌉ cell rows with the last row's horizontal edges fixed Wall-along. |
| `border` | `"closed"` or `{ "open": [sides] }` | `"closed"` | Closed: Strands turn back at the perimeter. Open: Strands run off the listed sides (`"n"`, `"e"`, `"s"`, `"w"`, written in that order) and end in Terminations, so the Knot's Validity is Open. |
| `breaks` | array of `[x, y, "h" \| "v"]` | `[]` (always written) | One triple per Pivot that has a Break, in **doubled coordinates**; sorted by `(y, x)` on write, any order on read. |
| `masks` | array of `[col, row, w, h]` | `[]` (omitted when empty) | Rectangles of cells switched off. |
| `stitch` | `{ cell, width, gap }` | absent | Stitches per cell, Ribbon Width and Gap in stitches, for the Chart Purpose. Topology ignores it. |

**Doubled coordinates.** A `cols × rows` Grid spans `0 ‥ 2·cols` by `0 ‥ 2·rows`.
Primary dots (cell corners) sit at (even, even), secondary dots (cell centres) at
(odd, odd): cell `(col, row)` has its centre at `(2·col + 1, 2·row + 1)`. **Pivots**
— the crossing sites, midpoints of cell sides — are the points with `x + y` odd.
Only *inner* Pivots, `0 < x < 2·cols` and `0 < y < 2·rows`, can carry a Break; an
unbroken `p × q` Grid has `2pq − p − q` of them, one Crossing each.

**Breaks.** `"h"` is a Horizontal Break, `"v"` a Vertical one — the orientation of
the line the user draws through the Pivot. The Grid constructor maps it to an Edge
state: a Break *perpendicular* to the edge through the Pivot is Wall-across (the
Strands turn back), a Break *parallel* to it is Wall-along (they run alongside).
In the example above `[3, 2, "h"]` lies on the vertical side between cells `(1, 0)`
and `(1, 1)`. Read errors: a Pivot with even `x + y` or outside the inner range, a
duplicate Pivot — reported with the path `/design/source/breaks/<i>`. A Break on a
Pivot next to a masked cell is valid: it is stored but inactive until the cell is
unmasked.

**Masks.** `[col, row, w, h]` switches off the `w × h` cells starting at
`(col, row)`. Rectangles may overlap on read (their union counts); a rectangle that
is empty or reaches outside the Grid is an error. On write the mask is re-emitted
canonically: maximal runs of masked cells per row, merged downwards while
consecutive rows have identical runs, sorted by `(row, col)` — so a single cell is
`[c, r, 1, 1]`, an L-shape two rectangles, a frame four.

### 3.2 Free graph Source

A Scaffold edited directly: vertices placed by hand, edges with Edge states.

```json
"source": {
  "kind": "free",
  "units": "mm",
  "vertices": [
    { "id": "v0", "at": [0, -20] },
    { "id": "v1", "at": [17.321, 10] },
    { "id": "v2", "at": [-17.321, 10], "pinned": true }
  ],
  "edges": [
    { "id": "e0", "from": "v0", "to": "v1", "state": "cross" },
    { "id": "e1", "from": "v1", "to": "v2", "state": "cross" },
    { "id": "e2", "from": "v2", "to": "v0", "state": "cross", "bend": 1 }
  ]
}
```

| key | rules |
|---|---|
| `units` | `"mm"` (the only value in 1.0; default `"mm"`). |
| `vertices[].id` | `v<n>`, canonical decimal (`v0`, `v12`; not `v01`), unique. |
| `vertices[].at` | `[x, y]`, +y down. |
| `vertices[].pinned` | Pinned against relaxation; written only when `true`. |
| `edges[].id` | `e<n>`, canonical, unique. |
| `edges[].from`, `to` | Existing vertex ids; `from == to` is a loop; parallel edges are allowed. |
| `edges[].state` | `"cross"`, `"flip"` (crossing with over/under inverted), `"wall_along"`, `"wall_across"`. |
| `edges[].bend` | −1, 0 or +1 (written only when non-zero): which side a parallel edge or loop bows to, used to order the edges around a vertex. |

Vertices and edges are written sorted by id. The rotation system is derived from
the positions; it is never stored.

### 3.3 Overrides

```json
"overrides": {
  "edges": [ { "at": [2, 1], "state": "flip" }, { "at": "e3", "state": "flip" } ],
  "strands": [ { "fingerprint": "7:1f3a9c0e2b44d1a0", "colour": "#1b4f72" } ]
}
```

- `edges` — per-Crossing Flips. `at` is a Grid Pivot `[x, y]` or a Free edge id
  `"e<n>"`; `state` is `"flip"` (`"cross"` is accepted and is a no-op). Sorted by
  address; duplicates are an error.
- `strands` — per-Strand data keyed by **Strand fingerprint**
  `"<n>:<16 hex digits>"`, where `n` is the Strand's number of Passes (Crossings
  counted with multiplicity) and the hash is FNV-1a over its canonical Crossing
  sequence; fingerprints survive saving and reopening. `colour` is `#rrggbb` or
  `#rrggbbaa`. Overrides whose fingerprint matches no Strand are **kept** and
  reported (`Notice::Orphaned`), never dropped. Sorted by fingerprint.
- `vertices` — per-vertex Cusp overrides; kept verbatim in 1.0.
- The object is omitted when empty.

### 3.4 Terminations

A Termination ends a Strand at a point, a loop, a merge or a Zoomorph head.

```json
"terminations": [
  { "id": "t1", "at": { "edge": [2, 1], "end": "a", "hand": "left" }, "kind": "point" },
  { "id": "t2", "at": { "edge": "e4", "end": "b", "hand": "right" }, "kind": "merge",
    "with": { "edge": "e5", "end": "a", "hand": "left" } },
  { "id": "t3", "at": { "edge": [5, 2], "end": "b", "hand": "left" }, "kind": "zoomorph",
    "glyph": "knot.heads.hound" }
]
```

`at` addresses one corner of the Strand next to an edge: `edge` is a Pivot `[x, y]`
or a Free edge id; `end` is the end the half-edge leaves from (`"a"` = the west or
north cell on a Grid, `from` on a Free edge; `"b"` the other); `hand` the side of it
(`"left"` = counter-clockwise, `"right"` = clockwise). `kind` is `point`, `loop`,
`merge` (needs `with`, the other end) or `zoomorph` (needs `glyph`). Ids are
document-local; Knotwork reassigns `t1, t2, …` in `(at, kind)` order on write.
Terminations should come in pairs an even number of Passes apart so alternation
survives; the Knot reports otherwise (Validity), it does not refuse: an open Strand
whose two ends are both Terminations (not open-border run-offs) and an odd number of
Passes apart makes the Validity `non_alternating_open`.

- `point` — a clean end; `loop` — the end curls into a small ring (drawn outside the
  turn); `zoomorph` — an animal head, tail or foot (§16.5): `glyph` is a reference
  `id[;mirror][;rotate=<degrees>]` such as `"knot.heads.hound;mirror"`; both ends of the
  cut get the glyph, its neck fitted to the Ribbon's Width and tangent, kept upright
  (`mirror` turns it over, `rotate` turns it by up to ±30°). A glyph that is neither
  built in nor in a loaded pack is drawn as a point (warning `MissingGlyph`). The
  modifiers live in the string, so these Documents stay 1.0.0.
- `merge` — `at` and `with` name two corners; both strand pieces are cut and joined
  crosswise, so what reaches one corner continues out of the other (the pairing with the
  shorter connectors is taken). No end remains; merging two open-border run-offs joins
  them. A corner can take part in one Merge only and cannot also be cut.

### 3.5 Polar Source (format 1.1)

Rings of cells around a centre: an annulus, a disc or a rosette.

```json
"source": {
  "kind": "polar",
  "sectors": 12,
  "rings": 2.5,
  "shape": { "kind": "annulus" },
  "breaks": [[0, 1, "t"], [3, 2, "r"]],
  "masks": [[4, 1, 2, 1]]
}
```

| key | type | default | rules |
|---|---|---|---|
| `sectors` | integer | required | 3 ‥ 1024 sectors, counter-clockwise from the +x axis. |
| `rings` | number | required | 0.5 ‥ 1024 in steps of ½ (whole for `disc` and `rosette`). Ring 0 is the innermost. |
| `shape` | object | `{ "kind": "annulus" }` (always written) | `{ "kind": "annulus" }`: rings around a hole. `{ "kind": "disc" }`: ring 0 collapses to a centre vertex joined to every cell of ring 1. `{ "kind": "rosette", "k": 4 }`: ring 0 collapses to a `k`-gon (`k ≥ 3`, dividing `sectors`), corner `i` joined to the `sectors/k` cells of ring 1 from sector `i·sectors/k`. |
| `breaks` | array of `[x, y, "t" \| "r"]` | `[]` (always written) | Doubled polar coordinates, sorted by `(y, x)`. |
| `masks` | array of `[sector, ring, w, h]` | omitted when empty | As for a Grid. Cells of a collapsed ring (disc centre, rosette polygon, half-ring hub) cannot be masked. |

**Doubled polar coordinates.** `x` is the doubled sector coordinate, `0 ≤ x < 2·sectors`
(it wraps: `x = 0` is the radial line between the last sector and sector 0), `y` the
doubled ring coordinate, `0 ‥ 2·⌈rings⌉`. Cell `(sector, ring)` is centred at
`(2·sector + 1, 2·ring + 1)`. A Pivot with even `x` lies on a radial cell side and joins
two sector neighbours; one with even `y` lies on a ring boundary and joins two ring
neighbours. `"t"` is a **tangential** Break (along the ring), `"r"` a **radial** one;
as on a Grid, a Break parallel to the edge is Wall-along, perpendicular Wall-across.
Pivots on the inner and outer boundary (`y = 0`, `y = 2·⌈rings⌉`) and inside a collapsed
ring carry no Break.

**Half-integer rings.** `rings = n + ½` adds an outer half ring whose cells merge into
one vertex (a hub at infinity): the outer turning points sit half a sector from the
inner ones and `2n + 1` Strand segments cross every radial line. An unbroken annulus of
`p` rings and `q` sectors has `gcd(2p, q)` Strands (Fisher & Mellor Thm 2): `1 × 3` is
the trefoil, `1.5 × 3` the Borromean rings. A disc of `r` rings is topologically an
annulus of `r − ½`.

### 3.6 Lattice Source (format 1.1)

Triangular and hexagonal lattices, tilted Grids, and cylinder or torus wraps.

```json
"source": {
  "kind": "lattice",
  "lattice": { "kind": "wrapped", "base": { "kind": "square" }, "wrap": { "kind": "cylinder", "axis": "y" } },
  "extent": { "kind": "rect", "cols": 6, "rows": 2 },
  "breaks": [[0, 3, "v"]],
  "masks": []
}
```

| key | rules |
|---|---|
| `lattice` | `{ "kind": "tri" }` (triangular lattice: six edges per point), `{ "kind": "hex" }` (honeycomb: a hexagon per point), `{ "kind": "tilted" }` (a Grid drawn at 45°; the same Knot as the Grid), `{ "kind": "square" }` (a closed Grid), or `{ "kind": "wrapped", "base": { "kind": "square" }, "wrap": W }` with `W` = `{ "kind": "torus" }` or `{ "kind": "cylinder", "axis": "x" \| "y" }`. A cylinder's `axis` stays open: `"y"` glues the left and right borders (a horizontal band bent into a ring), `"x"` top and bottom. |
| `extent` | `{ "kind": "rect", "cols", "rows" }` (square, tilted, wrapped; 1 ‥ 1024 each); `{ "kind": "triangle", "side" }` (points `(i, j)` with `i, j ≥ 0`, `i + j < side`); `{ "kind": "parallelogram", "a", "b" }` (`0 ≤ i < a`, `0 ≤ j < b`); `{ "kind": "hexagon", "radius" }` (points within hex distance `radius` of `(radius, radius)`). The last three are for `tri` and `hex`. |
| `breaks` | `[x, y, "h" \| "v"]` for square, tilted and wrapped lattices (Grid coordinates and meaning); `[x, y, "a" \| "x"]` for `tri` and `hex`: along the edge (Wall-along) or across it (Wall-across). Sorted by `(y, x)`. |
| `masks` | `[col, row, w, h]` rectangles: Grid cells; for `tri` lattice points `(i, j)`; for `hex` the hexagons around them (a honeycomb edge stays while either hexagon beside it is live). Omitted when empty. |

**Triangular coordinates.** A lattice point `(i, j)` lies at `i·(1, 0) + j·(½, √3/2)`
(+y up on screen, one cell per edge). A Pivot is the midpoint of a lattice edge in
doubled coordinates: `(2i + 1, 2j)`, `(2i, 2j + 1)` or `(2i + 1, 2j − 1)`. A honeycomb
edge crosses exactly one lattice edge, so `hex` Pivots are the same points.

**Wraps.** A wrapped lattice glues opposite borders: the seam Pivots `(0, y)` (left and
right glued) and `(x, 0)` (top and bottom glued) become ordinary Pivots that can carry a
Break; `(2·cols, y)` and `(x, 2·rows)` are not separate Pivots. An unbroken cylinder of
`rows` rings around and `cols` columns along its seam has `gcd(2·rows, cols)` Strands;
an unbroken `c × r` torus `2·gcd(c, r)`, and every Plain weave on a torus alternates.

### 3.7 Border Source (format 1.2)

A strip of knotwork along a path: a **Unit** (a small Grid whose `rows` is the band's
width) repeated along the path, **Corner units** at sharp corners, and the ends of an
open path turned back or run off into Terminations.

```json
"source": {
  "kind": "border",
  "path": { "kind": "rectangle", "w": 32, "h": 22 },
  "unit": { "inline": { "kind": "grid", "cols": 3, "rows": 2, "border": "closed", "breaks": [[3, 2, "h"]] } },
  "corner": { "inline": { "kind": "grid", "cols": 2, "rows": 2, "border": "closed", "breaks": [[2, 1, "v"], [1, 2, "h"]] } },
  "fit": { "kind": "stretch", "tolerance": 0.05 },
  "terminations": [null, null]
}
```

| key | value | default | notes |
|---|---|---|---|
| `path` | `{ "kind": "straight", "length" }`, `{ "kind": "rectangle", "w", "h" }`, `{ "kind": "polyline", "points": [[x, y], …] }` or `{ "kind": "closed", "points": … }` | required | The band's **centre line** in cells, +y down. A rectangle runs clockwise from its top-left corner; `closed` takes any polygon (an imported outline). |
| `unit` | `{ "inline": <grid source> }` or `{ "ref": "<capsule id>" }` | required | The Unit's `cols` is its repeat length, `rows` the Border width `n`; its Breaks and Masks repeat; its `border` is ignored (west and east join the neighbours). A `ref` names a Grid Capsule of `capsule_library` (§3.8). |
| `corner` | `"plait"`, `"mitre"`, `"bend"`, or a Corner unit `{ "inline": … }` / `{ "ref": … }` | `"plait"` | How a path vertex turning by 75° or more is turned (every rectangle corner). `plait`: an unbroken `n × n` square — Fisher & Mellor's constant-width frame (`2·gcd(|p − q|, n)` Strands for a `p × q` frame); `mitre`: the square with Breaks along its diagonal; a Corner unit: any `n × n` Grid, drawn for a right turn (west in, south out) and mirrored for a left turn; `bend`: no Corner units, the band bends through every vertex. |
| `fit` | `{ "kind": "stretch", "tolerance" }`, `{ "kind": "spacer" }` or `{ "kind": "exact" }` | stretch 0.05 | How many Units fill the path (`fit_border`): the count with the smallest stretch within the tolerance; the most nominal Units with the remainder left at the end of an open path; or only an exact fill. |
| `repeats` | integer ≥ 1 | omitted | An explicit Unit count instead of the fit. |
| `terminations` | `[start, end]`, each `null`, `"point"`, `"loop"` or `{ "kind": "zoomorph", "glyph" }` | `[null, null]` | Open paths only: `null` turns the strands back; a kind lets them run off into Terminations of that kind. |

The Units are spread over the runs between corners in proportion to their lengths, and
each run's Units are stretched to fill it exactly. **Addressing.** The Scaffold is the
Units and Corner units laid end to end in one strip of `n` rows: a cell `(u, v)` of
block `b` is strip cell `(x₀ + u, v)` and its Pivots are shifted by `2·x₀`, so Flips
(`overrides.edges`) and Terminations use ordinary `[x, y]` addresses; the join between
two blocks is the Pivot `[2·x₀, 2r + 1]` of the later block (`[0, 2r + 1]` closes a
closed path). Strip row 0 is on the left of the direction of travel.

### 3.8 Capsules (format 1.2)

A **Capsule** is a reusable sub-Design with named **ports** (stubs of its Open border).
Capsules are defined inline in `capsule_library` and placed into a Grid Design with
`capsules`; Border Units may also refer to them.

```json
"capsules": [
  { "id": "c1", "ref": "knot.capsules.end-knot",
    "place": { "at": [8, 0], "rotate": 0, "mirror": false },
    "ports": [ { "port": "w0", "to": { "edge": [8, 1], "end": "a", "hand": "left" }, "join": "straight" } ] }
],
"capsule_library": [
  { "id": "knot.capsules.end-knot",
    "design": { "source": { "kind": "grid", "cols": 3, "rows": 4, "border": { "open": ["w"] }, "breaks": [[3, 2, "h"]] },
                "global_flip": false, "weave_mode": "plain" },
    "ports": [ { "name": "w0", "at": { "edge": [0, 1], "end": "a", "hand": "left" } } ] }
]
```

- **Placement.** `place.at` is the host primary dot (both coordinates even) where the
  placed Capsule's bounding box has its top-left corner; `rotate` is 0, 90, 180 or 270
  degrees clockwise; `mirror` reflects left–right first and turns the Capsule over (its
  weave is the turned-over image — the Knot reports it, the editor offers Global flip).
  Placed edges are addressed by their **host** Pivots; placements may not overlap each
  other or the host.
- **Ports.** A library port's `at` names a stub edge of the Capsule's Open border. A
  placement's `ports` link a port to a host stub (or a stub of an earlier placement):
  the two stubs become one edge — `"straight"` (a crossing) or `"sealed"` (a
  Wall-along join). Unmapped ports stay stubs whose strands run off.
- Ids: placements are `c1, c2, …` in build order (Knotwork reassigns them on write);
  library ids are yours (preset-style `vendor.collection.name` or Document-local).
- A placement whose `ref` is not in `capsule_library` (a Capsule from a Pattern pack)
  is not resolved yet: the whole `capsules` array is kept verbatim and the Design is
  unbuildable (§7).

## 4. Style

Everything about appearance that is not topology. The object mirrors
`knotwork_geom::Style` field for field; **every key is optional on read** (the default
is the default Style, also the bundled preset `knot.classic`) and **every key is
written**.

| key | value | default |
|---|---|---|
| `preset` | id of the Style preset the values came from (§13); optional, informational | absent |
| `cell_size` | Quantity: the cell pitch, which sets the physical scale | `10 mm` |
| `curve_family` | `{ "kind": "tangent_bezier", "user_scale": 8, "blend": true, "blend_weight": 0.5, "meta_offset": "auto" \| <absolute Quantity> \| <number> }` or `{ "kind": "arc_line", "turn_radius": Quantity, "pointed_corners": true }` or `{ "kind": "biarc", "meta_offset": "auto" \| <absolute Quantity> \| <number> }` (format 1.5: circular arcs through the Tangent Bézier anchors; an older reader keeps it as an unknown kind and falls back to the Purpose's default). `meta_offset` as a bare number (format 1.5) is the fraction of the edge length, `0`–`0.45`, the Style panel's "Turn offset"; `"auto"` is ¼ for `tangent_bezier` and 1 − 1/√2 ≈ 0.293 for `biarc` | absent = the Purpose's default (Tangent Bézier for Screen/Print, Arc-line for cutters) |
| `width` | Quantity: Ribbon Width | `0.3 cell` |
| `gap` | Quantity: the Gap per side at an under-crossing | `0.5 width` |
| `cusp` | `"pointed"` \| `"ogee"` \| `{ "kind": "round", "r"?: Quantity }` \| `{ "kind": "polygonal", "n": 4 }` (bare `"round"`/`"polygonal"` are accepted on read) | `"pointed"` |
| `crossing_angle_deg` | number, 30‥60 | `45` |
| `crossing_slide` | number, 0‥1: where a crossing sits along its edge. Free graphs: from the edge's first vertex. Grids (*format 1.5, 2026-10-28*): along the **cell edge** from its even-parity corner Dot (`column + row` even) to the odd one, clamped to 0.2‥0.8 — below ½ the holes round the even Dots shrink and the lobes grow (a 2×2 at 0.3 is the carved Solomon's knot), above ½ the reverse; earlier readers draw Grids at ½. Other Sources ignore it | `0.5` |
| `sharpen_corners` | bool: Kaplan & Cohen corner sharpening near Walls | `false` |
| `stroke` | see below | Ribbon with a `0.15 width` black outline |
| `colouring` | see below | `per_strand` |
| `palette` | `{ "ref": "knot.okabe_ito" \| "knot.tol_bright" \| "knot.high_contrast" \| "knot.greys" }` or `{ "colours": ["#rrggbb", …] }` (exactly one of the two) | Okabe–Ito |
| `background` | `"#rrggbb[aa]"`, or `null` = transparent | `"#ffffff"` (absent also means white) |
| `construction` | `{ "grey_k": 0‥100, "dots", "breaks", "bands", "cell_lines" }` — the Construction sheet View | `15, true, true, true, false` |
| `variable_width` | (format 1.3) taper, swell and per-Strand width profiles, §4.2; **written only when set** | absent = constant Width |
| `deformation` | (format 1.3) a warp of the whole drawing, §4.3; **written only when set** | absent = none |
| `effects` | (format 1.4) pattern fills, bevel and the 3D look, §4.4; **written only when set** | absent = none |
| `ornament` | (format 1.6) a plain ring around the drawing, §4.5; **written only when set** | absent |

**Stroke** (`stroke.kind`):

| kind | fields |
|---|---|
| `ribbon` | `outline`?: Kerb — a body with an optional single outline |
| `double_line` | `kerb`: Kerb, `separator`?: Kerb — a coloured edge band with an optional separator line |
| `stacked` | `outlines`: up to four Kerbs, innermost first |
| `centreline` | `width`: absolute Quantity — line art, Centrelines only |

A **Kerb** is `{ "width": Quantity, "colour": "#rrggbb[aa]" | "background" | "strand" }`
(width per side).

**Colouring** (`colouring.kind`): `single` `{ colour }`; `per_strand` `{ overrides:
{ "<fingerprint>": "#hex" } }` (palette colour by Strand index, with overrides);
`per_braid` `{}` (greedy colouring so Strands that cross differ); `region` `{ a, b,
strands }` (the two Region classes of the chequerboard and one Strand colour);
`custom` `{ map: { "<fingerprint>": "#hex" }, fallback }`. Map keys are written
sorted.

An unknown `kind` in any Style union (curve family, cusp, stroke, colouring) or an
unknown palette `ref` is kept verbatim, written back in place, and replaced by the
default for that part while the file is open (`Notice::UnknownKind`).

### 4.1 Quantities and units

Every physical value is a **Quantity** `{ "value": n, "unit": u }`; bare numbers are
never lengths (a bare `meta_offset` is a ratio of the edge, §4).

| unit | meaning |
|---|---|
| `mm`, `in`, `pt` | absolute lengths (1 in = 25.4 mm, 1 pt = 1/72 in) |
| `px` | pixels; requires a sibling `"dpi"` (`{ "value": 512, "unit": "px", "dpi": 300 }`); `dpi` is an error on any other unit |
| `cell` | a ratio of the cell pitch (`cell_size`) |
| `width` | a ratio of the Ribbon Width |
| `stitch` | stitches (needs the Grid's `stitch` pitch) |

Fields that must be absolute (`meta_offset`, the `centreline` stroke width) accept
only `mm`, `in` or `pt`. Scenes and Artifacts are always in millimetres.

### 4.2 Variable width (format 1.3)

```json
"variable_width": {
  "taper": { "length": { "value": 2, "unit": "cell" }, "tip": 0.25, "ease": "smooth" },
  "swell": { "amount": -0.3 },
  "strands": { "7:00ab12cd34ef5678": { "stops": [[0, 0.5], [0.5, 1.4], [1, 0.5]], "ease": "smooth" } }
}
```

All three parts are optional and multiply. **`taper`** narrows a Ribbon over `length`
(any Quantity; default 2 cells) towards each **Point** end — a Point Termination or a
Border end — to `tip` × Width (0.05‥1), `ease` `"smooth"` (default) or `"linear"`;
`"run_offs": true` also tapers open-border run-offs. Zoomorph ends keep the Width their
glyph is fitted to. **`swell`** makes the Width `1 + amount` times larger at every
Crossing, easing back half-way to the next (`amount` −0.6‥0.6; negative pinches the
Crossings — the calligraphic thick–thin look). **`strands`** gives one Strand (by
fingerprint, as colour overrides) a profile: `[t, factor]` stops at normalised arc
length `t` (0‥1, increasing; `t = 0` is where its Centreline starts) with Width factors
0.05‥3, eased between stops. The Painted and True drawings, the under-gaps, halos,
stencils and cut files all follow the local Width; the local Width never exceeds a cell.

### 4.3 Deformation (format 1.3)

A warp of the whole drawing, applied to the Centrelines before the Ribbons are built,
so Ribbons keep their Width. It acts on the undeformed drawing's frame (its box plus
half a cell) in **normalised coordinates** — `[0, 0]` top-left, `[1, 1]` bottom-right —
so the same values fit any Design.

```json
"deformation": { "kind": "arc", "bend_deg": 90 }
"deformation": { "kind": "envelope",
  "corners": [[0, 0], [1, 0], [1, 1], [0, 1]],
  "top": [[0.333333, -0.2], [0.666667, -0.2]], "right": [[1, 0.333333], [1, 0.666667]],
  "bottom": [[0.333333, 1.2], [0.666667, 1.2]], "left": [[0, 0.333333], [0, 0.666667]] }
"deformation": { "kind": "flow", "cols": 9, "rows": 17, "displacement": [[0, 0], [0.3, 0], …] }
```

| kind | meaning |
|---|---|
| `arc` | The frame bent into a ring sector: its horizontal centre line becomes an arc of the same length turning through `bend_deg` (−300‥300; positive arches up) — a straight band becomes a curved one. |
| `envelope` | The frame mapped onto the Coons patch of four cubic edges: `corners` top-left, top-right, bottom-right, bottom-left; the inner control points of `top` and `bottom` (left to right) and of `left` and `right` (top to bottom). The identity has straight edges with controls at thirds. |
| `flow` | A displacement field: `cols × rows` nodes (2‥64 each) spread over the frame, row-major from the top, each `[dx, dy]` in mm, interpolated smoothly (Catmull–Rom). |

A deformation that folds the plane over itself somewhere is drawn anyway with the
warning `WarpFolds`. An unknown `kind` is kept verbatim and the drawing stays
undeformed while the file is open.

### 4.4 Effects (format 1.4)

Surface effects of the Finished drawing (Screen and Print; never in cutter output,
the Construction sheet or the Skeleton). Every member is optional; the object is
written only when one is set.

```json
"effects": {
  "ribbon_pattern": { "kind": "hatch", "angle_deg": 45,
    "spacing": { "value": 0.3, "unit": "width" }, "weight": { "value": 0.05, "unit": "width" },
    "ink": "#000000" },
  "region_pattern": { "kind": "dots", "angle_deg": 45,
    "spacing": { "value": 0.3, "unit": "width" }, "weight": { "value": 0.05, "unit": "width" },
    "ink": "#9a9a9a" },
  "bevel": { "depth": 0.5, "steps": 6 },
  "depth": { "shadow": 0.45, "highlight": 0.3, "levels": 4 }
}
```

| key | meaning |
|---|---|
| `ribbon_pattern`, `region_pattern` | A pattern over every Ribbon / every Region (the background between Strands). `kind` is `hatch` (parallel lines), `cross_hatch`, `dots` (staggered) or `checker`; `angle_deg` is snapped to 0, 45, 90 or 135; `spacing` is the repeat (line spacing, dot pitch, square side) and `weight` the line width or dot radius, both positive Quantities (§4.1); `ink` `#rrggbb[aa]`. A translucent ink, and any Region pattern, draws in True mode. An unknown `kind` is kept verbatim and draws nothing. |
| `bevel` | `depth` 0‥1, `steps` 1‥8: the Ribbon shaded across its width as a rounded band (dark edges, light middle). |
| `depth` | The 3D look: `shadow` and `highlight` 0‥1, `levels` 1‥8 tone steps per side — each Strand darkens as it dips under a Crossing and lightens where it rises over one. |

Out-of-range values are errors (`Error::Invalid` with the JSON Pointer).

### 4.5 Ornament (format 1.6)

A decoration drawn with the Scene that is no part of the Knot — it crosses
nothing, so the Design's Strands, Crossings and Validity are unchanged. The one
kind is the **ring**: a plain circular band around the drawing, centred on its
bounds. Absent = none; written only when set.

```json
"ornament": { "kind": "ring",
  "radius": { "value": 4.5, "unit": "cell" },
  "width": { "value": 1, "unit": "width" },
  "colour": "#000000" }
```

| key | meaning |
|---|---|
| `radius` | Radius of the band's **inner** edge, a Quantity (§4.1). Absent: fitted to the drawing — its circumradius (half the bounds' diagonal) plus half the band's width. A given radius is never less than the circumradius, so the band never cuts across the drawing. Negative is an error. |
| `width` | The band's width, a positive Quantity; absent = 1 Width (the writer always writes it). |
| `colour` | Fill `#rrggbb[aa]`; absent = the outermost kerb's colour, else black. |

`{ "kind": "ring" }` alone is the default ring. An unknown `kind` is kept
verbatim and draws nothing. The ring is drawn after every Strand in the Finished,
X-ray and Skeleton views, never in the Construction sheet; a Laser engraves it
with the ribbon bodies and a pen draws its two edges; a stencil (Cut stencil, or a
Laser with a Frame) never has one, since a closed band would drop its centre as
an Island.

## 5. View, editor, fabrication, presets

```jsonc
"view": {
  "kind": "finished",                // finished | skeleton | construction | xray | stencil_preview (open set)
  "camera": { "centre": [40, 40], "zoom": 1.5 },   // optional; centre in mm
  "show": { "dots": false, "grid": true }          // overlay toggles, sorted by name
},
"editor": { "symmetry": "mirror_4" },              // editor-only; never affects the Knot
"fabrication": {
  "purpose": "print",                // screen | print | transfer_sheet | cut_stencil | laser | plotter | cnc | solid | chart
  "profile": "cricut_12x12",         // bundled Profile ids are bare; the knot. prefix is for Templates, glyphs, units and Style presets
  "material": "pet_190",
  "paper": { … },                    // kept as data (owned by knotwork-fab)
  "specs": { "print": { … } }        // per-Purpose settings keyed by Purpose id, so they survive switching Purpose; kept as data
},
"presets_inline": {
  "styles":    { "knot.classic": { "version": "1.0.0", "values": { /* the "style" shape */ } } },
  "materials": { "pet_190":      { "version": "1.1.0", "values": { … } } },
  "profiles":  { "cricut_12x12": { "version": "1.0.0", "values": { … } } }
}
```

`view` is omitted when it is `finished` with no camera and no toggles; `editor`,
`fabrication` and `presets_inline` when empty. In 1.0 the `fabrication` values
other than the three ids are carried verbatim — their meaning belongs to
`knotwork-fab` and their typed form lands with the fabrication milestones.

The editor remembers output sizing under `fabrication.specs`. For `screen`,
`size_mode: "longest"` still measures the construction Grid; `"artwork"`
measures the outer Ribbon edges. Both use `size_quantity`. For Print, Transfer
sheet and fabrication, `size_by` can be `as-designed` (the default), `grid`,
`artwork` or `frame` (framed jobs only). `longest_side` is a physical quantity,
for example `{"value":100,"unit":"mm"}`. Frame sizing includes the margins.
These constraints apply to an output copy; they do not edit the source Style.

`presets_inline` holds a snapshot of every referenced Preset so a missing pack never
changes a render; `PresetsInline::style(id)` parses a Style snapshot.
**Version policy** (05 §6.5; `presets::reconcile`): a loader uses the installed preset
of a snapshot's id only when its `version` *and* values equal the snapshot's (values
compared typed, so `1` and `1.0` or key order do not matter); otherwise it uses the
snapshot and reports `Notice::PresetVersionDiffers { kind, id, snapshot, installed }`.
A preset that is not installed is replaced by its snapshot silently; without a
snapshot the installed preset is used. `knotwork check` applies
it to the Document's Material and Profile.

## 6. Writing rules

Knotwork writes deterministically — the same Document gives the same bytes on every
platform — and `write(parse(x)) == x` for anything it wrote.

- **Encoding**: UTF-8, no BOM (a BOM is accepted on read), LF line ends.
- **Layouts**: *Pretty* (files): 2-space indent, objects multi-line, arrays whose
  elements are all scalars on one line (`[3, 2, "h"]`), other arrays one element
  per line, one trailing LF. *Canonical* (checksums, embedding): no whitespace at
  all, no trailing newline. `knotwork convert --compact` writes Canonical.
- **Key order**: the order of the tables above (not alphabetical: `format` leads for
  sniffing, `design` precedes `style`), then preserved unknown keys in bytewise
  order.
- **Numbers**: integers without a decimal point; other numbers rounded half-to-even
  to 6 decimals, then written in the shortest form that round-trips, never with an
  exponent; `-0` becomes `0`. NaN, ±∞ and non-integers of magnitude ≥ 10¹⁵ cannot
  be written (`Error::Write`).
- **Strings**: only `"`, `\` and U+0000‥U+001F are escaped; other characters are
  written raw.
- **Sorting**: `breaks` by `(y, x)`; `masks` by `(row, col)`; overrides by address or
  fingerprint; Free vertices and edges and Terminations by id; map-valued objects
  (`show`, `specs`, `presets_inline.*`, colour maps) by key.
- **Defaults omitted**: `meta`, `view` (default), `editor`, `fabrication`,
  `presets_inline`, `_migration_notes`, `overrides`, `terminations`, `capsules` and
  `masks` when empty; `pinned: false`, `bend: 0`. `breaks`, `border`,
  `global_flip`, `weave_mode` and every Style key are always written.

`canonical_crc32(doc)` is the CRC-32 (ISO-HDLC) of the Canonical bytes; embedding
uses it (§12).

## 7. Unknown data

A Document written by a newer version must open, stay editable where possible, and
save without loss.

- **Unknown keys** are kept at every object level and re-emitted after the known
  keys in bytewise order — attached to the right object even after edits (Free
  vertices, edges, overrides and Terminations are tracked by identity, not by array
  index).
- Keys beginning **`x_`** are reserved for third-party tools; the format will never
  claim them.
- **Unknown `kind` values** in tagged unions are kept verbatim and written back in
  place. In `style` the default stands in for that part while the file is open. In
  `design` — an unknown Source kind, weave mode or Termination kind — and for any
  Capsule, the Design becomes **unbuildable**: the Document opens, `meta` and `style`
  are editable, saving re-emits the original, but no Knot can be built
  (`Error::Unbuildable { path }`; the CLI exits 3 with `unbuildable_design`).
  `polar` and `lattice` are defined since 1.1 (§3.5, §3.6), `border` and Capsules
  since 1.2 (§3.7, §3.8); they are unknown to older readers. Unknown keys and kinds
  inside a library Capsule's Design are kept at
  `/design/capsule_library/<id>/design/…`; an unknown Source kind there makes the
  host Design unbuildable.

## 8. Limits

`parse` refuses (`Error::Limit`) a file larger than 16 MiB; `cols` or ⌈`rows`⌉ above
1024; Polar `sectors` or ⌈`rings`⌉ above 1024; a lattice extent wider than 1024
points or cells; more Breaks than `2 · cols · ⌈rows⌉`; more than 65 536 mask rectangles; more
than 100 000 Free vertices or 300 000 Free edges; any string (keys included) longer
than 64 KiB; nesting deeper than 32; more than 256 `presets_inline` entries; more than 65 536 Border path points.

## 9. Versioning and migration

`format_version` is semver; only major and minor carry meaning.

- **Same major, same or older minor**: read as is.
- **Same major, newer minor** (e.g. a 1.9.0 file in this 1.6 reader): opens with
  `Notice::NewerMinor`; everything unknown is preserved (§7); on save the file keeps
  its own, newer version, so preserved fields stay
  labelled with the version that defined them. A newer minor only ever *adds*
  optional fields, enum values and `kind`s whose absence reproduces the old behaviour.
- **Writing** stamps the smallest version that holds the Document
  (`document_version`): 1.6.0 when its Style has an `ornament`, 1.5.0 when its
  Style's `curve_family` is `biarc` or its `meta_offset` is a bare number (or
  its Grid's crossings are slid off ½), 1.4.0 when
  its Style has `effects`, 1.3.0 when it has
  `variable_width` or `deformation`,
  1.2.0 when its Source is `border` or it has any Capsule, 1.1.0 when its Source is
  `polar` or `lattice`, else 1.0.0 — unless the Document came from a newer minor than
  1.6, whose version it keeps.
- **Older major** (pre-1.0 `0.y` versions count as majors): registered migration
  steps run on the raw JSON before parsing, `Notice::Migrated { from, to, notes }`.
  Steps never drop data: whatever they cannot map goes to `_migration_notes` as
  `{ "from", "to", "path" (JSON Pointer in the old file), "value" (verbatim), "note" }`,
  and no step ever removes a note.
- **Newer major**: `Error::UnsupportedMajor`, which names the version needed.

The registry holds one synthetic step, `0.9 → 1.0` (0.9 was never released; the
step exists to exercise the machinery): `design.source.size: [cols, rows]` becomes
`cols`/`rows`, `design.flip_all` becomes `design.global_flip`, and
`style.legacy_glow`, which has no 1.0 equivalent, moves to `_migration_notes`. See
[`fixtures/0.9.0/`](../spec/fixtures/0.9.0/README.md).

## 10. Errors and notices

Errors stop parsing: `Json` (not JSON), `NotKnotDocument`, `BadVersion`,
`UnsupportedMajor`, `Migration`, `Limit`, `Invalid { path, message }` (a well-formed
value that is not a valid Document part — the path is a JSON Pointer), `Schema`,
`Unbuildable` (from `Document::design()`), `Compact`, `Embed`, `Import`.

Notices never block opening: `NewerMinor`, `Migrated`, `UnknownKind { path, kind }`,
`Orphaned { fingerprints }`, `EmbedConflict`, `EmbedSkipped`.

## 11. Compact code

A short, URL-safe, checksummed text form of a **Grid** Design: size, Breaks, border,
Masks and Global flip. It is **lossy** — per-Crossing Flips, Terminations, half rows,
Free graphs and the whole Style are not carried — and never canonical: when a
Document is available it is preferred. Grids up to 64 × 64.

**Alphabet.** Crockford base32, `0123456789ABCDEFGHJKMNPQRSTVWXYZ` (no I, L, O, U).
Decoding is case-insensitive, reads `I`/`L` as `1` and `O` as `0`, and ignores
hyphens and whitespace, so `k1-0203-0000-93` is `K10203000093`.

**Layout** (n = number of inner Pivots = `2·cols·rows − cols − rows`):

| field | characters | content |
|---|---|---|
| magic | 1 | `K` |
| version | 1 | `1` |
| cols | 2 | `cols / 32`, `cols % 32` (1‥64) |
| rows | 2 | likewise |
| flags | 1 | bit 0 Global flip · bit 1 mask section present · bit 2 border section present · bits 3–4 must be 0 |
| body | ⌈n / 3⌉ | the Break of every inner Pivot, three per character |
| border | 0 or 1 | open sides: N = 1, E = 2, S = 4, W = 8 (present only with flag bit 2) |
| mask | 0 or ⌈cols·rows / 5⌉ | masked cells, row-major, five per character, most significant bit first (only with flag bit 1) |
| check | 2 | `crc32(preceding characters) & 0x3FF`: high 5 bits, low 5 bits |

**Body.** Inner Pivots are taken row by row — `for y in 1‥2·rows−1, for x in
1‥2·cols−1, if x + y is odd` — and each contributes a trit: 0 none, 1 Horizontal,
2 Vertical. Three trits `t0 t1 t2` make the character of value `9·t0 + 3·t1 + t2`;
the last group is padded with zeros. A body character ≥ 27 is a decode error.

**Checksum.** CRC-32/ISO-HDLC over the ASCII of the normalised code (upper case,
separators removed) without the two check characters, low 10 bits. It catches a
random corruption with probability 1023/1024. It does **not** guarantee catching
every single-character slip: over the fixture corpus, 2 of 17 546 single-character
substitutions pass, both in the 263-character `plait-20x20` code; every
substitution in every code shorter than 100 characters is caught.

**Share links** are `<base>#k=<code>` — `https://studio.knotwork.cc/#k=K10203000093` — so the
code stays in the URL fragment and never reaches a server; other `&`-separated
fragment parameters are allowed.

**Decode errors** (with the character index in the text as given, so a UI can point
at it): `BadMagic`, `UnsupportedVersion`, `BadChar`, `BadLength { expected, found }`,
`SizeOutOfRange`, `ReservedFlags`, `InvalidBody`, `Checksum`. A decoded code whose
Breaks sit on masked Pivots is rejected when the Design is built.

**Worked examples** (all from the [fixture corpus](../spec/fixtures/1.0.0)):

| fixture | code | how it reads |
|---|---|---|
| `plait-2x3` | `K10203000093` | `K1` · cols `02` · rows `03` · flags `0` · n = 7 → body `000` · check `93` |
| `flip-one-crossing` | `K10203000093` | the same: a per-Crossing Flip is not carried (lossy) |
| `solomon-2x2` | `K10202000G0` | n = 4 → body `00` · check `G0` |
| `mirror-4x4` | `K104040M023300030` | Breaks `(2,1)v (6,1)v (4,3)v (1,4)h (7,4)h`; the first body group is `(2,1) (4,1) (6,1)` = trits `2 0 2` = 20 = `M`; the rest `0 2 3 3 0 0 0` |
| `open-border-4x4` | `K1040440000000023A` | flags `4` (border section) · body `00000000` · border `2` (E open) · check `3A` |
| `frame-8x8-n2` | `K10808200000000D9620006200062000620D9000000000003RF1W7G000R2` | flags `2` (mask) · 38 body characters carrying the sixteen Breaks around the hole · 13 mask characters `0003RF1W7G000` for the hole `[2, 2, 4, 4]` (the fourth, `3` = `00011`, holds cells 15‥19: the end of row 1 and the first two masked cells of row 2) · check `R2` — 60 characters |
| `random-seed-42-12x8` | `K10C0800000000000061C000000000000000000000000000010000000000000002P` | cols `0C` = 12 · rows `08` |

Sizes: 5 × 7 → 29 characters; 16 × 16 → 169; 20 × 20 → 263; 64 × 64 → 2 697.

## 12. Embedding in SVG and PNG

SVG and PNG files exported by Knotwork carry their Document by default, so they reopen
as editable Designs (`knotwork convert drawing.svg back.knot`). Use `--no-embed` (CLI)
or `EmbedOptions { embed_source: false, .. }` for minimal files; payloads larger than
4 MiB are skipped with `Notice::EmbedSkipped`.

**Payload.** The Canonical Document bytes, raw-deflated (level 6), then **standard**
base64 (`+/`, never base64url, because `--` may not appear in an XML comment). A
header line describes it:

```text
knot-document v=1.0.0 enc=deflate+base64 crc=48d1c36f geo=e78647b8 scene=93bd1aaabbfc7454
```

- `crc` — `canonical_crc32` of the Document: detects a corrupted payload.
- `geo` — CRC-32 over the concatenated `d` attributes of every `<path>` in document
  order (outside the carriers): detects geometry edited after export (SVG only).
- `scene` — the Scene fingerprint, when known: lets an app detect renderer drift.
- `enc` is `base64` when deflate is off.

**SVG** — two carriers right after the root start tag, because editors strip
different things (Inkscape keeps both; Illustrator and most cutters keep comments
but drop unknown elements; svgo drops both):

```xml
<svg xmlns="http://www.w3.org/2000/svg" … viewBox="0 0 18.9 28.9" version="1.1">
<!-- knot-document v=1.0.0 enc=deflate+base64 crc=48d1c36f geo=e78647b8 scene=93bd1aaabbfc7454
bVLRbsMgDPwX7zWq0nV9ya9MEyLgpCgER4a06qL8+wxrs0wbT9g+fGcfC3TEo07QwBAoQfWI1RU5
…
-->
<metadata><knot:document xmlns:knot="https://knotwork.cc/ns/1" version="1.0.0" encoding="deflate+base64" crc="48d1c36f" geo="e78647b8" scene="93bd1aaabbfc7454">
bVLRbsMgDPwX7zWq0nV9ya9MEyLgpCgER4a06qL8+wxrs0wbT9g+fGcfC3TEo07QwBAoQfWI1RU5
…
</knot:document></metadata>
```

Base64 is wrapped at 76 columns. With `readable_metadata` the element carries
`encoding="json"` and the XML-escaped Canonical JSON instead (the comment stays
encoded). **Reading**: the `<metadata>` element wins when its `crc` verifies, else the
comment; when both verify but differ, `<metadata>` wins with `Notice::EmbedConflict`.
The result reports `doc_ok`, `geometry` (`Same`, `Changed` or `Unknown`) and the
recorded Scene fingerprint.

**PNG** — one `tEXt` chunk with keyword `knot:document` and text = header line, LF,
unwrapped base64, placed before `IEND` (replacing earlier Knotwork chunks). `iTXt`
(compressed or not) is accepted on read. There is no `geo` for PNG.

## 13. Preset files

A **Preset** is a saved, named set of values for a Style, Material or Profile — one
JSON file, `*.style.json`, `*.material.json` or `*.profile.json` (the `kind` field is
authoritative, the suffix a convention). A **Pattern pack** is a plain folder of
Templates and Presets (§16).

```json
{
  "format": "knot-preset",
  "format_version": "1.0.0",
  "kind": "style",
  "id": "knot.bold",
  "name": "Bold",
  "version": "1.0.0",
  "description": "Wide 0.4-cell ribbons with a heavier outline.",
  "licence": "CC0-1.0",
  "values": { "width": { "value": 0.4, "unit": "cell" }, … }
}
```

| key | rules |
|---|---|
| `id` | `vendor.name` or `vendor.collection.name`: lowercase `[a-z0-9_-]` segments joined by `.`. `knot.*` is reserved for bundled Style presets, Templates, glyphs and units; bundled Material and Profile ids are bare (`pet_190`, `cricut_12x12`). |
| `version` | the preset's own semver (compared with the `presets_inline` snapshot). |
| `description`, `author`, `licence` | optional. |
| `tested_by` | optional calibration records `{ who, date, method, notes }`, kept verbatim. |
| `values` | Style: the Document's `style` shape (§4). Material and Profile: below (13.1, 13.2). |

Bundled Style presets: `knot.classic` (the default Style), `knot.bold` (0.4-cell
Ribbons, heavier outline), `knot.dense` (a close weave: 0.5-cell Ribbons, Gap and
outline 0.1 Width, turn offset 0.3 — see 02 §6.8 for why the three move together),
`knot.line_art` (Centrelines only, 0.5 mm). Their files
are in [`crates/format/presets/`](../../crates/format/presets). The CLI
reads user presets from `--presets-dir` / `KNOTWORK_PRESETS`.

Lengths in Material and Profile values are `{ "value": n, "unit": "mm" | "in" }`. A
**graded** value adds `"confidence"` — `verified`, `supported`, `convention` or
`unverified` (the grades of the stencil-rules review; `unverified` when absent) — and
an optional `"tested_by": { "who", "date", "tool"?, "method", "notes"? }` with
`method` one of `tear_test`, `pencil_trace`, `kerf_vernier` or free text. Every object
keeps unknown keys. The meaning of each field is `knotwork-fab`'s
([`docs/spec/04-fab.md`](../spec/04-fab.md) §4); the CLI and the app convert.

### 13.1 Material values

```json
{ "class": "film",
  "thickness":   { "value": 0.19, "unit": "mm", "confidence": "supported" },
  "min_bridge":  { "value": 1.5,  "unit": "mm", "confidence": "convention" },
  "min_feature": { "value": 1,    "unit": "mm", "confidence": "convention" },
  "kerf":        { "value": 0.1,  "unit": "mm", "confidence": "unverified" },
  "laser": "allowed",
  "cutters": ["cricut_12x12", "silhouette_svg", "lightburn"],
  "notes": ["fab-material-note-pet-190"] }
```

| key | meaning |
|---|---|
| `class` | required: `film`, `sheet`, `board`, `vinyl`, `metal`, `polymer`, `resin`, `fabric`, `paper`. |
| `thickness`, `min_bridge`, `min_feature`, `min_piece`, `max_bridge_length`, `kerf`, `pencil_offset` | graded lengths, each optional (`max_bridge_length` absent = that check is off). |
| `bridge_k` | `k` of *bridge ≥ max(min_bridge, k · ribbon width)*, 0–0.5, default 0.25. |
| `laser` | `allowed` (default), `only` (plotters cannot cut it), `never` (PVC). |
| `cutters` | compatible cutter Profile ids (informational). |
| `printability` | Solid: `{ min_wall, min_wire, detail, clearance, shrink_pct?, confidence }`. |
| `density` | Solid: a graded value in `"g/cm3"`. |
| `fabric` | Chart: `{ count_per_in }`. |
| `hidden` | hidden from pickers until tested (`pp_sheet`). |
| `notes` | Fluent ids. |

### 13.2 Profile values

| key | meaning |
|---|---|
| `purposes` | required, non-empty; the first is the Purpose the Profile implies. |
| `format`, `alt_formats` | `svg`, `png`, `pdf`, `dxf`, `3mf`, `stl`, `obj`, `json`. |
| `layers` | per operation (`cut`, `score`, `engrave`, `registration`): `label`, `stroke`/`fill` `#RRGGBB`, `stroke_width`, `dxf_name`, `aci`, `output` (false for tool layers such as LightBurn's T1). |
| `units` | `{ "kind": "svg_mm", "note_72dpi": bool }`, `{ "kind": "dxf_mm" }`, `pdf_pt` or `mesh_mm`. |
| `forbidden` | constructs the importer rejects: `clip`, `mask`, `pattern`, `text`, `image`, `gradient`, `transform`, `use`, `filter`, `stroke_as_geometry`, `metadata`. |
| `budget` | `{ max_paths?, max_nodes?, simplify_start }` (Cricut 5,000 paths; Ponoko 3,000 nodes). |
| `bed` | `{ id, label, width, height, confidence }` — the mat, bed or job limit. |
| `kerf` | `baked`, `cam` or `none`. |
| `cut_order` | `inner_first`, `small_first` or `as_is`. |
| `registration` | `cut`, `tool_layer` or `omit`. |
| `dxf` | `r13_flat` or `r2000_layered`. |
| `cutter` | hard limits `{ max_thickness?, max_width?, min_piece?, clearance?, blade_exposure?, laser }`. |
| `notes` | Fluent ids of export notes. |

Bundled Materials (bare ids): `pet_100`, `pet_190`, `pet_250`, `pet_360`,
`petg_laser`, `pp_sheet` (hidden), `ldpe_1000`, `lldpe_1600`, `lldpe_3200`, `ply_3`,
`acrylic_3`, `vinyl_adhesive`, `card_diode`, `silver_925`, `brass_tin`, `pa12_sls`,
`resin_sla`, `aida_11`, `aida_14`, `aida_16`, `aida_18`. Bundled Profiles: `screen`,
`print`, `transfer`, `thermal_transfer`, `generic_svg`, `generic_dxf2000`, `lightburn`, `xtool`,
`glowforge`, `generic_laser`, `ponoko`, `cricut_12x12`, `cricut_12x24`,
`cricut_knife`, `silhouette_svg`, `silhouette_dxf`, `generic_plotter`,
`carbide_create`, `vcarve`, `easel`, `generic_cnc`, `chart_pdf` (Purpose `chart`, PDF with
SVG as the alternative). Their values equal `knotwork-fab`'s
`shipped_materials()` / `shipped_profiles()` (a `knotwork-cli` test checks it). A user
preset with the same id shadows a bundled one.

### 13.3 Validation report

`knotwork check --json` and the `report` of `knotwork render --json` (pdf, dxf) are the
`knot-report` 1.0.0 document ([`knot-report-1.schema.json`](knot-report-1.schema.json)):
`{ "format": "knot-report", "format_version": "1.0.0", "document"?, "ok", "forced"?,
"purpose", "profile", "material", "size_mm", "summary", "issues", "notes" }`. Each
issue is `{ code, severity, message_id, params, location: { kind, … }, measured,
limit, fixes: [{ id, label_id, params, auto, action: { action, … } }] }`. Codes
(`C01`…`C15`, `S03`…`S12`, `T01`, `N01`, `M01`), message ids, location kinds and fix
actions are open vocabularies owned by `knotwork-fab`.

## 14. Importers

One-way importers return a Document plus an `ImportReport { source, losses,
assumptions }`; each loss is `Style`, `Unsupported`, `Approximate` or `Ignored`. The
Document's `meta.notes` records the source.

- **celtic-knot-maker link** — fragment or query `cols=<n>&rows=<n>&k=<letters>`;
  letters `a‥z` = 0‥25 and `_` = 26, each three trits over the inner Pivots in the
  same row-major order as the Compact code (0 none, 1 Horizontal, 2 Vertical). The
  coordinates and the default over/under match Knotwork's. Style is not imported
  (`Loss::Style`); unknown parameters are `Loss::Ignored`.
- **ASCII map** (rspencer style) — line 1 `W H` (cells), then `2H + 1` lines of
  `2W + 1` characters in doubled coordinates: `x`, `X` or `o` a dot, `-` a Horizontal
  Break at a Pivot, `|` a Vertical Break, space or `.` nothing. Short lines are
  padded; Breaks on the outer boundary are redundant (closed border) and dropped
  with `Loss::Ignored`. `export::ascii` writes the same map.
- **Compact code** and **Knotwork's own files** (`.knot`, or SVG/PNG with an embedded
  Document) — through `knotwork import --from compact|knot`.
- **TikZ `celtic`** (`import::tikz_celtic`; Andrew Stacey's CTAN library, read from
  its `celtic.dtx` 1.1) — the first `\CelticDrawPath{<keys>}` in the text (TeX
  comments, a surrounding `tikzpicture` and the `\CelticDrawPath[<keys>]{}` form are
  fine) or a bare key list. `size={W,H}` (or `width`/`height`) counts crossings and
  must be even (`ImportError::OddSize`): the Grid is `W/2 × H/2`. `crossings` and
  `symmetric crossings` list `x,y,|` (vertical wall) or `x,y,-` (horizontal) with
  ranges `a:b` stepping by 2 and integer expressions; `symmetric` adds the images
  under `x → W−x`, `y → H−y` and both. TikZ y grows upwards, so a wall at `(x, y)`
  is a Break of the same orientation at Pivot `(x, H − y)`; walls on the edge, outside
  the rectangle or at even-parity points are `Loss::Ignored`. Over/under: the library's
  tracer starts each path *under* heading `(±1, +1)` with `+1` for odd `x`, which puts
  `/` over at even `x` — the mirror of Knotwork's default — so an unflipped picture
  imports with `global_flip: true` and `flip` turns it off. `ignore crossings` only
  stops the tracer starting there (a Strand all of whose crossings are ignored is not
  drawn): every cell whose inner side Pivots are all ignored becomes a Mask, which is
  exact when the region is fenced by walls along its edge (`Loss::Approximate`
  otherwise, and for ignored crossings that do not cover a cell). `style` is
  `Loss::Style`; `max steps`, `at`, `inner clip`, `outer clip` and unknown keys are
  `Loss::Ignored`.
- **Font tiles** (`import::font_tiles(src, Keymap)`), one cell per ligature or key,
  rows top to bottom.
  - *KNOTS Zoo* (Ben Griffin's font and `Knot` generator): 4-letter ligatures, sides
    clockwise from the top, case-insensitive, spaces between ligatures allowed: `X`
    twisted → no Break at that side's Pivot, `O` unconnected → the Break along the
    side (Wall-across), `I` straight → the Break across it (Wall-along), `H`/`B` a head
    facing a beak → as `O` with `Loss::Unsupported` (zoomorph → Termination). Sides
    the two neighbours disagree on (a head must face a beak) are `Loss::Approximate`;
    the west/north cell wins. `OOOO` cells are masked (no strand); a grid side twisted
    in every cell becomes an open border side, other off-grid connections are
    `Loss::Approximate`; short rows are padded with masked cells. The generator's
    Private Use output (`U+E100 + 125·N + 25·E + 5·S + W`, `O 0, X 1, I 2, H 3, B 4`)
    is decoded; other Private Use or box-drawing characters are
    `ImportError::Unsupported`.
  - *ClanBadge* (Daniel Isdell's font; vendor description only): each key of the
    3×3 block `q w e / a s d / z x c` carries a Break along its block position's outer
    sides (`q` top and left, `w` top, …, `s` none), so an interior `a`/`d` is a vertical
    Break and `w`/`x` a horizontal one; a space is a masked cell; other glyphs are plain
    cells with `Loss::Unsupported`; outer sides without a border piece are
    `Loss::Approximate`. Coarse by nature.
  - Over/under follows Knotwork's default chirality; the fonts' drawn weave is not read.
- **Knotter** (`import::knotter`; Mattia Basaglia's Knotter 0.8–0.9.6, read from its
  `xml_exporter.cpp` and `xml_loader_v2/v3/v4.cpp`) — XML with root
  `<knot version="N">`. Format 4 (0.9.5–0.9.6): `<graph><nodes><node id x y>` and
  `<edges><edge type v1 v2>`; format 3 (0.9.0–0.9.4) names the edge type `style`;
  format ≤ 2 (0.8) nests `<edge type target>` in both end nodes. The result is a Free
  graph: nodes → vertices in file order (`v0`, `v1`, …; positions × 25.4/96 mm, a CSS
  pixel, reported as an assumption; y down in both), edge types `regular` → `cross`,
  `inverted` → `flip`, `wall` → `wall_along`, `hole` → `wall_across` (unknown types →
  `cross`, as Knotter does, `Loss::Unsupported`). Knotter's crossing rule (`\` over on a
  rightward edge) is Knotwork's default chirality. Graph style: stroke width → Style
  Width (mm), gap → Gap per side `(gap − width)/2`, slide → slide, cusp shape →
  Cusp (`pointed`, `round`, `ogee`, `polygonal`); per-node cusp shapes →
  `overrides.vertices` `{ "at": "v<n>", "cusp": "<shape>" }`. Colours, borders,
  handle lengths, cusp angle/distance and per-edge styles are `Loss::Style`; nodes with
  a missing or duplicate id and edges to unknown nodes are `Loss::Ignored`; parallel
  edges are bent apart and self-loops kept (`Loss::Approximate`).

Exporters (`export`): `export::ascii` (above) and `export::tikz_celtic(design)` →
`(String, Vec<Loss>)`: a `tikzpicture` with `\CelticDrawPath{size={2·cols,2·rows},
crossings={x,H−y,t; …}, ignore crossings={…}, max steps=…, flip}`. Masks are written as
walls along every side between a masked and a live cell plus `ignore crossings` on
every side of a masked cell, so the library draws the same Strands
(`Loss::Approximate`: the walls show as bars); `flip` is written when Global flip is
*off*; `max steps` is raised above the library's default 20 when needed. Per-crossing
Flips, Terminations, open borders, non-plain weaves, live cells enclosed by masks
(`Loss::Unsupported`), stitch parameters and inactive Breaks next to masked cells
(`Loss::Ignored`) and strand colours (`Loss::Style`) are reported; non-Grid Sources and
half rows are `ExportError::Unsupported`. Importing the output gives the Grid back
(less the reported losses).

## 15. Fixtures

The fixture corpus lives at
[`docs/spec/fixtures/<format_version>/<name>/`](../spec/fixtures/1.0.0): each
directory holds `fixture.knot` (Pretty), `fixture.canonical.json`,
`fixture.expect.json` (Strands, open Strands, Crossings, Regions, Validity) and, for
Grids, `fixture.compact.txt`. It is generated from code
(`cargo run -p knotwork-format --example gen_fixtures`) and checked byte for byte by
`crates/format/tests/fixtures.rs`. `unknown-fields`, `unknown-source-kind` and
`newer-minor` exercise §7 and §9; `0.9.0/plait-2x3` is the migration fixture.
The 1.1 Source kinds have their own directory, [`1.1.0/`](../spec/fixtures/1.1.0):
`annulus-1x3-trefoil` (1 Strand, 3 Crossings), `annulus-1.5x3-borromean` (3 Strands),
`triangle-4` (2 Strands), `hex-2` (4 Strands), `tilted-4x4` (4 Strands) and
`torus-4x4` (8 Strands, 32 Crossings, Alternating). Format 1.2 has
[`1.2.0/`](../spec/fixtures/1.2.0): `border-straight-12u` (12 two-cell Units of Allen's knot
No. 6 at a 12.5 mm cell: 300 mm, 2 Strands, 58 Crossings), `border-rect-corners` (the
32 × 22 rectangle with dedicated Corner units: 1 Strand, 280 Crossings) and
`capsule-placed` (a Capsule placed twice into a 4 × 4 Grid, the west copy mirrored:
4 Strands, Alternating). `1.0.0/terminations-loop-merge` shows Loop, Point and Merge
Terminations (a 1.0 Document: Non-alternating, open). `1.0.0/allen-3` (12 × 2: 2 Strands, 30 Crossings) and
`1.0.0/allen-6` (9 × 2: 1 Strand, 21 Crossings) are Allen's knots Nos. 3 and 6 as in the
default Pattern pack (§16), their counts frozen (08 §5.9).

## 16. Pattern packs

A **Pattern pack** is a plain folder of Templates and Presets — and, for teaching,
lesson flows, exercises and historical corpus entries with their messages — that a
user can share without tooling (05 §6.5, 08 §6). `knotwork-format` reads it from the
files the platform lists (`pack::read`) and writes it back as `(path, bytes)` pairs
(`pack::write`, canonical Pretty JSON); `knotwork pack validate|list|thumbs` is the CLI
([reference](cli.md#knotwork-pack)). The bundled example is
[`packs/knotwork-default/`](../../packs/knotwork-default) (`knot.default`, CC0-1.0).

```text
acme-pack/
  pack.json                     the manifest (below)
  README.md  LICENSE            kept verbatim
  templates/*.knot              Documents with meta.template = true
  presets/*.{style,material,profile,tool}.json
  lessons/*.lesson.json         lesson flows (16.2)
  exercises/*.exercise.json     exercises, Designs embedded (16.3)
  corpus/*.corpus.json          corpus entries (16.4) + the corpus/*.knot they name
  i18n/<lang>/*.ftl             Fluent messages for every *_id
  heads/*.json                  Zoomorph glyphs (16.5)
  thumbs/*.svg  heads/*.knot    kept verbatim (thumbnails: knotwork pack thumbs)
```

08 calls the manifest `pack/manifest.json`; it is this `pack.json` at the pack root.
A list absent from `pack.json` (not merely empty) is filled by scanning its folder —
direct children, sorted by path. Any other file is ignored and reported as an
*extra*. Paths are relative, `/`-separated and may not leave the pack.

**Ids.** Every item — Template, Preset, lesson flow, exercise, corpus entry, glyph — has an
id `vendor.name` or `vendor.collection.name` (lowercase `[a-z0-9_-]` segments; `knot.*`
is reserved for bundled content; Material, Profile and Tool presets may be bare). The
items of one pack share one id space: two with one id fail with `duplicate id`.
Across packs a later-loaded pack shadows an earlier one: load the bundled packs first,
then user packs in the order they were added, and an id resolves to the last pack
that defines it (`pack::resolve` also lists the shadowed packs).
`validate_pack` warns when an item's id is outside the pack's own `vendor.*` namespace
(`id-namespace`) or in `knot.*` while the pack is not a bundled one (`id-reserved`):
both are allowed — shadowing is how a user replaces `knot.pet_190` — but should be
deliberate.

**`.knotpack` (one file to share).** A pack travels as **one file**: the pack folder
zipped, extension `.knotpack` (`.zip` is accepted too), with `pack.json` at the
archive root or inside a single top-level folder. Any ZIP tool makes one (`cd
acme-pack && zip -r ../acme.knotpack .`); `knotwork pack build` makes a **sealed,
deterministic** one (`pack::archive::build`): junk dropped (dot files and folders,
`__MACOSX/`, `Thumbs.db`, `desktop.ini`), `content_sha256` written into the archived
`pack.json`, `pack.json` first and the other members sorted by path, every timestamp
1980-01-01 00:00, Unix mode 0644, UTF-8 names, Deflate level 6 (stored when that is
not smaller) — the same folder gives the same bytes everywhere. Readers
(`pack::archive::read`, `open`) accept stored and Deflate members only and refuse
absolute paths, drive letters, `..` and empty segments (zip-slip), symlinks, duplicate
names, bad CRC-32s, ZIP64, encryption and multi-disk archives; the archive and the
unpacked total are capped at 64 MiB, the members at 4096, and a member (or the
archive) that unpacks to more than 1 MiB at 100 × its packed size (zip bombs); Deflate
output is bounded by the declared size. A web page cannot pick a folder portably, so
the app imports this one form on every platform; it shows the validation report first
and keeps accepted packs on the device only. The how-to is [packs.md](packs.md).

**Content hash and seal.** The *canonical file list* is every file except `pack.json`
and junk, sorted by path (bytewise), one line per file in `sha256sum` form
(`<64 hex>␠␠<path>\n`); the content hash is the SHA-256 of that text
(`pack::content_hash`). `content_sha256` in `pack.json` seals the pack; `pack::integrity`
reports **verified** (it matches), **unsealed** (absent — a working folder or a zip made
by hand) or **mismatch** (the files changed after `build`: edited by hand or damaged).
`knotwork pack install` and the app refuse a mismatch (`--force` overrides in the CLI).

### 16.1 `pack.json`

```json
{
  "format": "knot-pack",
  "format_version": "1.0.0",
  "id": "knot.default",
  "name": "Knotwork default pack",
  "version": "1.0.0",
  "author": "The Knotwork contributors",
  "licence": "CC0-1.0",
  "description": "…",
  "homepage": "https://example.org/knotwork-default",
  "min_app_version": "0.1.0",
  "content_sha256": "3f9c…(64 hex digits, written by knotwork pack build)",
  "languages": ["en", "hu"],
  "templates": [
    { "file": "templates/allen-3.knot", "id": "knot.allen.3", "title_id": "template-allen-3",
      "description_id": "template-allen-3-desc", "category": "border", "tags": ["allen"],
      "repeat": 3, "notes": "…" }
  ],
  "presets": [ { "file": "presets/leather.style.json" } ],
  "lessons": [ { "file": "lessons/default-six-step.lesson.json" } ],
  "exercises": [ { "file": "exercises/strings-12x9.exercise.json" } ],
  "corpus": [ { "file": "corpus/govan-stones-panel.corpus.json" } ],
  "i18n": [ { "lang": "en", "file": "i18n/en/lesson.ftl" } ]
}
```

| key | rules |
|---|---|
| `format`, `format_version` | `"knot-pack"`, `1.x.y` (a newer major cannot be read; a newer minor is read with a `format-newer` warning). |
| `id`, `name`, `version` | The pack id (`vendor.name`; `knot.*` is reserved), display name and the pack's own semver (`version-not-semver` warns otherwise). |
| `licence` | An SPDX expression (`CC0-1.0`, `CC-BY-4.0`, `MIT OR Apache-2.0`, `LicenseRef-…`); `license` is read as a synonym and written as `licence`. Optional in a working folder (`licence-missing` warns) but **required to share**: `knotwork pack build` refuses a pack without one. Not an SPDX expression → `licence-not-spdx`. |
| `author`, `description`, `homepage` | Informational; Knotwork never fetches `homepage`. |
| `min_app_version` | The oldest Knotwork the pack is meant for (semver). An older build still reads it and warns (`app-too-old`); a malformed value is an error. |
| `content_sha256` | The seal (above), 64 lowercase hex digits; written by `knotwork pack build`, never by hand. |
| `languages` | Every message id must have text in each of these (default `["en"]`). |
| `templates[]` | `file`; `id` (default `<pack id>.<file stem>`); `title` (plain) or `title_id`/`description_id` (Fluent); `category`, `tags`, `thumbnail`; `repeat` — the repeat length in cells of a strip usable as a Border Unit; `unverified: true` when the recipe is not yet checked against its source; `notes`. |
| `presets[]`, `lessons[]`, `exercises[]`, `corpus[]`, `heads[]` | `{ "file" }`. |
| `i18n[]` | `{ "lang", "file" }`. |

### 16.2 Lesson flows (`*.lesson.json`)

A sequence of steps over Templates with predict-then-reveal prompts (08 §4.2, §5.6).

```json
{
  "id": "knot.default-six-step",
  "title_id": "lesson-six-step-title",
  "curriculum_tags": ["Mathematics: factors and the greatest common divisor"],
  "steps": [
    {
      "title_id": "lesson-six-step-2-title",
      "instruction_id": "lesson-six-step-2-instruction",
      "design_template": "knot.plait.5x7",
      "locked": true,
      "lock_breaks": true,
      "symmetry": ["mirror_h"],
      "predict": [
        { "ask_id": "lesson-ask-gcd", "answer_from": { "kind": "gcd", "p": 5, "q": 7 } },
        { "ask_id": "lesson-ask-strands-6x9", "answer_from": { "kind": "strand_count" }, "template": "knot.plait.6x9" }
      ],
      "reveal": [ { "kind": "show_facts" } ],
      "facts_shown": ["strand_count_theorem", "crossing_count"],
      "checkpoint": true
    }
  ]
}
```

- `design_template` is a Template id or `corpus:<corpus entry id>`; it resolves in
  the same pack or an earlier-loaded one.
- `predict` is a list (a step may ask more than one question); `template` points a
  question at another Template; `tolerance` (default 0) accepts answers that far off.
- `answer_from.kind`: `strand_count`, `crossing_count`, `region_count`, `validity`
  (choices `alternating` 0, `non_alternating` 1, `open` 2, `non_alternating_open` 3),
  `break_delta` `{ "pivot": [x, y], "to": "none" | "horizontal" | "vertical" }`
  (−1, 0 or +1, from the core's toggle prediction) or `gcd` `{ "p", "q" }`.
- `reveal[].kind`: `colour_strands`, `highlight_crossings`, `animate_construction`
  `{ "upto": 1…8 }`, `show_facts`, `show_corpus_entry` `{ "id" }`, `none`.
- `symmetry`: `mirror_h`, `mirror_v`, `mirror_hv`, `rot2`, `rot4` (square Grids).
- `facts_shown`: `grid_size`, `strand_count_theorem`, `strand_count_observed`,
  `crossing_count`, `region_count`, `parity`, `max_strands`, `monolinear_budget`,
  `alternation_theorem`, `pass_over_because`, `break_mapping`, `break_effect`,
  `break_prediction`, `validity_reason`, `symmetry_statement`, `known_knot`.

Progress is a **checkpoint**, stored by the app on the device only under the key
`lesson/<flow id>`: `{ "flow", "step", "predictions": [[step, answer, correct], …],
"saved_at_local": <ms> }`.

### 16.3 Exercises (`*.exercise.json`)

```json
{
  "id": "knot.exercise.strings-12x9",
  "title_id": "exercise-strings-12x9-title",
  "prompt_id": "exercise-strings-12x9-prompt",
  "design": { "format": "knot", "format_version": "1.0.0", "design": { … }, "style": { … } },
  "answer": { "kind": "strand_count", "value": 3 },
  "hint_ids": ["exercise-hint-gcd"],
  "source": { "author": "Christian Mercat", "title": "Celtic Knotwork: the ultimate tutorial",
              "year": "…", "locator": "How many strings?", "url": "…" },
  "licence_note": "Our own exercise, CC0-1.0 …"
}
```

`design` is a whole `.knot` Document, embedded. `answer.kind`: `strand_count` /
`crossing_count` `{ "value" }`; `design` `{ "document": { …a .knot Document… } }`
(the learner's Design must equal it); `fingerprints` `{ "set": ["<passes>:<16 hex>",
…] }` (the learner's Strands must have exactly these fingerprints — fingerprints
follow the Crossings' edges, so the prompt must name the edges to change). Hints are
shown one at a time.

### 16.4 Corpus entries (`*.corpus.json`)

A historical reconstruction as a Design, **never an image** (08 §4.5, §5.8).

```json
{
  "id": "knot.corpus.lindisfarne-f26v-panel-1",
  "title_id": "corpus-lindisfarne-f26v-panel-1-title",
  "place": "Lindisfarne, Northumbria",
  "region": "northumbrian",
  "date_range": [715, 720],
  "object": { "kind": "manuscript_folio", "shelfmark": "London, British Library, Cotton MS Nero D IV", "folio": "26v" },
  "citation": { "author": "Janet Backhouse", "title": "The Lindisfarne Gospels", "year": "1981",
                "locator": "the cross-carpet page before St Matthew's Gospel, f. 26v", "publisher": "Oxford: Phaidon" },
  "see_also": [ … ],
  "image_licence_note": "No image of the object is included in this pack … where a licensed image may be seen …",
  "reconstruction_notes": "Schematic: …",
  "reconstruction_confidence": "schematic",
  "design": "corpus/lindisfarne-f26v-panel-1.knot",
  "tags": ["manuscript", "plait"]
}
```

| key | rules |
|---|---|
| `region` | `irish`, `northumbrian`, `welsh`, `pictish`, `scottish`, `other`. |
| `date_range` | Years CE, inclusive, as catalogued. |
| `object.kind` | `manuscript_folio` `{ shelfmark, folio }`, `stone` `{ catalogue_no, location? }`, `metalwork` `{ museum_no }`. |
| `citation`, `see_also[]` | `{ author, title, year, locator, publisher?, url? }`; author, title, year and locator must be non-empty. |
| `image_licence_note` | Mandatory: says that no image is included and where a licensed one may be seen. |
| `reconstruction_confidence` | `exact` only with `reviewed_by` (the reviewer who checked Strand count and Breaks against the cited image); otherwise `close` or `schematic`. |
| `design` | The `.knot` file of the reconstruction, relative to the pack root. |

**Messages.** Every `*_id` is a Fluent message id defined in each declared language's
`i18n/<lang>/*.ftl`; a message is a line `id = text` starting in column 0 (terms
`-id` and attributes are not messages).

### 16.5 Zoomorph glyphs (`heads/*.json`)

A head, tail or foot a Zoomorph Termination can name (§3.4; 02 §6.15). One glyph per
file, sniffed by `"format": "knot-glyph"` (schema `knotwork schema glyph`):

```json
{
  "format": "knot-glyph",
  "format_version": "1.0.0",
  "id": "acme.heads.wolf",
  "kind": "head",
  "title": "Wolf head",
  "licence": "CC0-1.0",
  "neck": { "at": [0, 0], "direction": [1, 0], "width": 1 },
  "paths": [
    "M 0 -0.5 C 0.45 -0.5 0.7 -0.75 0.95 -1 L 0.85 -1.95 … C 1.3 0.54 0.55 0.5 0 0.5 Z",
    "M 2 -0.52 a 0.15 0.15 0 1 0 -0.3 0 a 0.15 0.15 0 1 0 0.3 0 Z"
  ]
}
```

| key | rules |
|---|---|
| `id` | `vendor.collection.name`; shares the pack's id space; `knot.*` is reserved (the built-in `knot.heads.hound`, `knot.heads.bird`, `knot.heads.serpent`, `knot.tails.fish`, `knot.feet.claw`). |
| `kind` | `head`, `tail` or `foot`. |
| `neck` | The **neck port**: the centre of the opening, the direction out of the Strand into the glyph, and the opening's width — in the paths' own units. The glyph is scaled so that this width becomes the Ribbon's Width. |
| `paths` | SVG path data (absolute or relative commands, arcs allowed), every contour closed. The **first contour starts at the neck's left corner** (`at` + `width`/2 to the left of `direction` as seen on the page, +y down), leaves parallel to `direction`, runs round the glyph and **ends at the right corner**; its closing segment is the neck opening, which is not outlined. Further contours are details (eyes, nostrils) cut out of the body. |

Knotwork refuses a glyph whose first contour does not open across the neck within 5 % of
its width, or leaves it more than 15° off its direction (the Strand would kink).
`knotwork glyphs show <id> -o x.json` writes any glyph — a built-in one included — as a
starting point; `knotwork --pack <dir> render …` and the app's loaded packs make a pack's
glyphs available. (05 §6.5 sketched `heads/*.knot`: a head is not a Design, so it has
this shape instead; `.knot` files under `heads/` are still kept verbatim.)
