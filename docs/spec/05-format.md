# 05 — `knotwork-format`: Document, Compact code, embedding, presets, importers

Status: v1.0 of the detailed specification. Covers FR-80 (embedding), FR-83 (Compact code, TikZ, PD code text), FR-85 (import), FR-90, FR-91, FR-95; TR-20, TR-21, TR-22; NFR-04; brief D1; ADR 0004. Terms are from `CONTEXT.md`. Specs 01, 02 and 04 are being written in parallel; where this spec names a field they own, the field is marked *(owned by 01/02/04)* and its shape here is the serialised envelope, not the authority on its meaning.

## 1. Problem statement

Everything upstream of the Artifact — Design, Style, View, Purpose/Profile/Material selection and fabrication settings — must survive as bytes: in a `.knot` file that opens unchanged years later (NFR-04), inside the SVG and PNG a user posts or sends to a cutter (FR-80, TR-22), as a short code a pupil writes on paper or a QR on a worksheet (FR-91), as preset files a leatherworker emails to a caster (FR-95), and as a schema a developer can validate against without our crates (TR-20). The same crate must read what other tools produce — celtic-knot-maker links, TikZ `celtic` specs, ASCII maps, font-tile strings, Knotter files — and say honestly what was lost. It must do all of this without file I/O, without UI, without geometry, deterministically, on `no_std` targets except where `schemars` needs `std`.

## 2. Solution

One canonical, versioned, human-readable JSON Document (ADR 0004). A DTO layer separate from in-memory types (`knotwork-core` `Design`, `knotwork-geom` `Style`) so that the file shape is a contract, not an accident of struct layout. A canonical writer with fixed key order and number formatting so files diff line-by-line and `write(parse(x)) == x`. A `format_version` under semver with a step-migration registry and a "never drop data" rule. JSON Schema generated from the DTOs and published by `knotwork schema`. A Compact code — Crockford-base32 text, 3 Break states per character, header + checksum — derived from a Grid Design and never canonical. Embedding payloads for SVG (`<metadata>` element plus a comment block) and PNG (`tEXt` chunk) with three checksums so corrupted payloads, externally edited geometry and renderer drift are each detectable. Preset files and Pattern-pack folders as plain JSON the platform crate reads from disk and hands to this crate as byte entries. One-way importers that emit a Document plus an `ImportReport`; small text exporters (TikZ `celtic`, ASCII, PD code text); and the JSON shape of the Validation report.

## 3. User stories

1. As a carver I save a `.knot` in 2026 and open it in 2031 with every Break, Style and print setting intact.
2. As a developer I keep designs in git and see a one-line diff when I toggle one Break.
3. As a teacher I give pupils a short code to write in their books; next lesson they type it back in and get their knot.
4. As a teacher I print a worksheet with a QR that opens the 5×7 plait in the web app without any server.
5. As a pupil I misread one letter of a code and the app tells me so instead of silently opening a different knot.
6. As a hobbyist I paste a celtic-knot-maker link and get the same knot, with a note that its colours were not imported.
7. As a mathematician I paste a `\CelticDrawPath` snippet from a paper and get its Grid, Breaks and Masks.
8. As a stencil maker I open an SVG I edited in Inkscape and am warned that the geometry no longer matches the embedded Design.
9. As a designer I drag a PNG posted on a forum into the app and the design reopens because the PNG still carries it.
10. As a leatherworker I send my caster a `.material.json` and they open it with the same limits I calibrated.
11. As a chart designer I share a folder of templates and presets with no tooling but a zip.
12. As a developer I validate my own generator's output against the published JSON Schema in Python.
13. As any user I open a file from an older major version and nothing is lost; anything the migration could not map is kept and shown.
14. As any user I open a file written by a *newer* minor version and still see and edit it; the fields I do not understand are preserved on save.
15. As a developer I compare two Documents byte-for-byte because canonical output is deterministic across platforms.
16. As a privacy-conscious user I export an SVG without the embedded Design, and with no timestamps or author.
17. As a jeweller I keep my client's commission inside the file but my name out of it.
18. As a stencil maker I export for Cricut and the embedded payload does not count against the 5,000-path budget or break the import.
19. As a developer I know the hard limits (document size, grid size, Compact code grid) before I hit them.
20. As a teacher I want shared drawings to embed the Design so learners can reopen them, but never carry timestamps.
21. As a maker the Document records which Style, Material and Profile presets I used *and* their values, so a missing pack does not change the render.
22. As a template author I ship a pack whose ids never clash with the bundled set.
23. As a developer I export a TikZ `celtic` spec from a Grid Design to put in a LaTeX paper.
24. As a knot theorist I export the PD code as text to feed SnapPy or KnotTheory`.
25. As a user of Knotter I import my old `.knot` graph as a Free graph with its edge states mapped.
26. As a user I paste a KNOTS Zoo ligature string and get a Grid Design with the heads reported as unsupported.
27. As a CLI user `knotwork check --json` gives me a report whose schema is published alongside the Document schema.
28. As a developer I round-trip a Document through `knotwork convert` and get identical bytes.
29. As a developer I migrate a synthetic 0.9 fixture and the test suite proves nothing was dropped.
30. As a user with a 200×200 grid my file is still a few hundred kilobytes and opens in under a second.

## 4. Document schema v1

A `.knot` file is UTF-8 JSON. Below is the full shape as an annotated example; `//` comments are not part of the file. Keys are shown in canonical order (§6.1). The user-facing reference of what `knotwork-format` 0.1 implements is [`docs/reference/format.md`](../reference/format.md); the generated schema is [`docs/reference/knot-1.schema.json`](../reference/knot-1.schema.json).

```jsonc
{
  "format": "knot",                      // required; literal; first key for sniffing
  "format_version": "1.0.0",             // required; semver; see §6.2
  "app_version": "0.3.1",                // optional; informational; never used for logic
  "created": "2026-10-24T09:12:00Z",     // optional; RFC 3339 UTC; written only if privacy.timestamps
  "modified": "2026-10-24T09:40:11Z",    // optional; as above
  "meta": {                              // optional object; all fields optional
    "title": "Trefoil frame",
    "author": "",                        // only if the user typed one
    "licence": "CC0-1.0",                // SPDX id or free text
    "notes": "For the box lid",
    "tags": ["frame", "trefoil"],
    "citation": "",                      // historical reconstructions: source note
    "template": false                    // true when the file is offered as a Template
  },
  "design": {                            // required
    "source": {                          // required; tagged by "kind"
      "kind": "grid",
      "cols": 8, "rows": 8,              // cells; cols 1..1024; rows 0.5..1024 in half steps (8.5 allowed — 01 §4 `Half`; serialised as a JSON number)
      "border": "closed",                // "closed" | { "open": ["n","e","s","w"] }
      "breaks": [                        // sorted by (y, x); only non-None Breaks appear; never on a Pivot next to a masked cell (01 §4)
        [3, 2, "h"], [13, 2, "h"], [3, 14, "h"], [13, 14, "h"]
      ],
      "masks": [[2, 2, 4, 4]]            // rectangles [col, row, w, h] in cells; union; sorted by (row, col)
    },
    "overrides": {                       // optional; all keys optional
      "edges": [ { "at": [2, 1], "state": "flip" } ],     // Flip overrides at a Pivot [x, y] or Free edge id "e<n>"; "cross" is a no-op
      "vertices": [ { "at": [3, 3], "cusp": "round" } ],  // per-vertex Cusp (owned by 02; kept verbatim in 1.0)
      "strands": [ { "fingerprint": "7:1f3a9c0e2b44d1a0", "colour": "#1b4f72" } ]
    },
    "global_flip": false,                // default false
    "weave_mode": "plain",               // "plain" | "free" | { "kind": "twill", "over": 2, "under": 2 } (owned by 01)
    "terminations": [                    // optional; owned by 01; sorted by id; ids t<n> assigned on write in (at, kind) order
      { "id": "t1", "at": { "edge": [2, 1], "end": "a", "hand": "left" }, "kind": "point" },
      { "id": "t2", "at": { "edge": [2, 3], "end": "b", "hand": "right" }, "kind": "zoomorph",
        "glyph": "knot.heads.hound" }    // merge: "with": { edge, end, hand } — the other end
    ],
    "capsules": [                        // optional; owned by 01
      { "id": "c1", "ref": "acme.corners.knotted-corner",
        "place": { "at": [0, 0], "rotate": 0, "mirror": false } }
    ]
  },
  "style": {                             // required (may be {}); mirrors knotwork_geom::Style (02 §4.2) field for field
    "preset": "knot.classic",            // optional id the values were taken from
    "cell_size": { "value": 10, "unit": "mm" },
    "curve_family": { "kind": "tangent_bezier", "user_scale": 8, "blend": true,   // absent = the Purpose's default family
                      "blend_weight": 0.5, "meta_offset": "auto" },               // | { "kind": "arc_line", "turn_radius": Q, "pointed_corners": true }
    "width": { "value": 0.3, "unit": "cell" },
    "gap": { "value": 0.5, "unit": "width" },
    "cusp": "pointed",                   // "pointed" | "ogee" | { "kind": "round", "r"?: Q } | { "kind": "polygonal", "n": 4 }
    "crossing_angle_deg": 45,
    "crossing_slide": 0.5,
    "sharpen_corners": false,
    "stroke": { "kind": "ribbon",        // | double_line { kerb, separator? } | stacked { outlines ≤ 4 } | centreline { width }
                "outline": { "width": { "value": 0.15, "unit": "width" }, "colour": "#000000" } },
    "colouring": { "kind": "per_strand", "overrides": {} },   // | single | per_braid | region { a, b, strands } | custom { map, fallback }
    "palette": { "ref": "knot.okabe_ito" },           // or { "colours": ["#...", ...] }
    "background": "#ffffff",             // null = transparent
    "construction": { "grey_k": 15, "dots": true, "breaks": true, "bands": true, "cell_lines": false }
  },
  "view": {                              // optional; defaults: finished, no camera
    "kind": "finished",                  // "finished" | "skeleton" | "construction" | "xray" | "stencil_preview"
    "camera": { "centre": [40, 40], "zoom": 1.5 },
    "show": { "grid": true, "dots": false, "rulers": true }
  },
  "editor": { "symmetry": "mirror_4" },  // optional; editor-only state (symmetry lock); never affects the Knot
  "fabrication": {                       // optional; owned by 04; envelope fixed here
    "purpose": "cut_stencil",
    "profile": "cricut_12x12",           // bundled Profile ids are bare (04 §4); the knot. prefix is for Templates, glyphs, units and Style presets
    "material": "pet_190",                // Material id, optional; bundled Material ids are bare too (04 §4)
    "paper": { "size": "a4", "orientation": "portrait", "margin": { "value": 5, "unit": "mm" } },
    "specs": {                           // keyed by Purpose id; settings survive switching Purpose
      "print": { "tile_overlap": { "value": 10, "unit": "mm" }, "crop_marks": true, "scale_bar": true, "mirror": false },
      "cut_stencil": { "bridge_k": 0.25, "repeat_mm": null, "cut_order": "inner_first", "simplify_mm": 0.05,
                       "pencil_offset": { "value": 0.3, "unit": "mm" },
                       "frame_margin": { "value": 15, "unit": "mm" },
                       "registration": "crosshair", "two_layer": false }
    }
  },
  "presets_inline": {                    // snapshot of every preset referenced above (see §6.5)
    "styles":    { "knot.classic":  { "version": "1.0.0", "values": { /* same shape as "style" */ } } },
    "materials": { "pet_190":       { "version": "1.1.0", "values": { /* Material fields */ } } },
    "profiles":  { "cricut_12x12":  { "version": "1.0.0", "values": { /* Profile fields */ } } }
  },
  "_migration_notes": []                 // present only after a lossy migration (§6.2)
}
```

**Other Source kinds** (reconciled with 01 §4 on 2026-10-25; all carry `kind`). Format 1.0 implements **`grid`** and **`free`**; format **1.1** (2026-10-26, M3-02, M3-03, M3-13) adds **`polar`** and **`lattice`**; format **1.2** (2026-10-26, M3-04, M3-05) adds **`border`** and the Capsule keys `design.capsules` (placements) and `design.capsule_library`. 01 owns the meaning, this spec the spelling. **Version stamp:** a Document is written with the smallest version that holds it (`knotwork_format::required_version`: 1.2.0 for a `border` Source or any Capsule, 1.1.0 for `polar`/`lattice`, else 1.0.0), so every Grid and Free Document stays byte-identical to 1.0; a 1.1 or 1.2 file opens in an older reader with `Notice::NewerMinor` and its new parts as unknown kinds.

```jsonc
// implemented (1.0)
{ "kind": "free", "units": "mm",                                          // FreeSource; units is "mm" in 1.0
  "vertices": [ { "id": "v0", "at": [0, 0] }, { "id": "v1", "at": [20, 0], "pinned": true } ],   // FreeVertex { pos, pinned }; +y down
  "edges":    [ { "id": "e0", "from": "v0", "to": "v1", "state": "cross" },        // cross|flip|wall_along|wall_across
                { "id": "e1", "from": "v1", "to": "v0", "state": "cross", "bend": 1 } ] }   // FreeEdge.bend ∈ {−1, 0, +1}; 0 omitted
// Grid "stitch" (GridSource.stitch: Option<StitchParams>, Chart Purpose; topology ignores it):
//   "stitch": { "cell": 10, "width": 3, "gap": 1 }                       // cell_stitches, width_stitches, gap_stitches

// implemented (1.1)
{ "kind": "polar", "sectors": 12, "rings": 2.5,                           // PolarSource { sectors ≥ 3, rings: Half }
  "shape": { "kind": "annulus" },                                         // PolarKind: { "kind": "annulus" } | { "kind": "disc" } | { "kind": "rosette", "k": 4 }; always written
  "breaks": [[0, 1, "t"], [3, 2, "r"]],                                   // [sector2, ring2, "t"(tangential) | "r"(radial)] in doubled polar coordinates, sorted by (ring2, sector2)
  "masks": [[4, 1, 2, 1]] }                                               // [sector, ring, w, h] rectangles as for a Grid; omitted when empty
{ "kind": "lattice",
  "lattice": { "kind": "tri" },                                           // LatticeKind: square | tri | hex | tilted | wrapped { base: { "kind": "square" }, wrap }
  //  "lattice": { "kind": "wrapped", "base": { "kind": "square" }, "wrap": { "kind": "cylinder", "axis": "y" } }   // wrap: { "kind": "torus" } | { "kind": "cylinder", "axis": "x"|"y" }
  "extent": { "kind": "triangle", "side": 4 },                            // LatticeExtent: rect { cols, rows } | triangle { side } | parallelogram { a, b } | hexagon { radius }
  "breaks": [[1, 0, "a"]],                                                // square/tilted/wrapped: [x, y, "h"|"v"] (Grid meaning); tri/hex: [x, y, "a"(along) | "x"(across)]
  "masks": [[0, 4, 1, 1]] }                                               // [col, row, w, h]: Grid cells; tri points (i, j); hex hexagons; omitted when empty

// implemented (1.2)
{ "kind": "border",
  "path": { "kind": "rectangle", "w": 32, "h": 22 },                     // BorderPath, the band's centre line in cells (+y down): straight { length } | rectangle { w, h } | polyline { points } | closed { points }
  "unit": { "inline": { "kind": "grid", "cols": 3, "rows": 2, "breaks": [[3, 2, "h"]] } },   // UnitRef: { "inline": <grid source> } (rows = Border width; its border ignored) | { "ref": "<capsule_library id>" }
  "corner": "plait",                                                      // "plait" (default; F&M frame) | "mitre" | "bend" (no Corner units) | a Corner unit { "inline": <n×n grid> } | { "ref": id }
  "fit": { "kind": "stretch", "tolerance": 0.05 },                       // FitPolicy: stretch { tolerance } | spacer | exact; default stretch 0.05
  "repeats": 12,                                                          // optional explicit count; omitted = the best fit_border candidate (derived, not stored)
  "terminations": ["point", null] }                                       // [start, end] of an open path: null (turn back) | "point" | "loop" | { "kind": "zoomorph", "glyph" }

// implemented (1.2): Capsules, in `design`
"capsules": [                                                             // placements in build order; ids c<n> assigned on write
  { "id": "c1", "ref": "knot.capsules.end-knot",                         // a capsule_library id
    "place": { "at": [8, 0], "rotate": 0, "mirror": false },             // host primary dot of the placed bounding box's top-left; rotate 0|90|180|270 clockwise; mirror before rotating
    "ports": [ { "port": "w0", "to": { "edge": [8, 1], "end": "a", "hand": "left" }, "join": "straight" } ] } ],   // join "straight" (Cross) | "sealed" (Wall-along); unmapped ports stay run-offs
"capsule_library": [                                                      // Capsules defined inline, sorted by id
  { "id": "knot.capsules.end-knot", "design": { /* a design object (Grid in 1.2) */ },
    "ports": [ { "name": "w0", "at": { "edge": [0, 1], "end": "a", "hand": "left" } } ] } ]   // a port is a stub of the Capsule's Open border
```

*Implementation notes (format 1.1, 2026-10-26).* The polar Break triple follows the pre-review sketch `[sector2, ring2, "t"|"r"]` (doubled coordinates like a Grid's, so Flips, Terminations and overrides address polar edges with the same `[x, y]` `EdgeAddr`), replacing the reconciled `[ring_edge, sector, "a"|"x"]`; `PolarKind::Annulus` has no `inner` flag (the half ring of a half-integer annulus is always the outer one, 01 §6.11). Nested objects (`shape`, `lattice`, `base`, `wrap`, `extent`) keep unknown keys like every object, but their `kind`s are closed sets: an unknown one is an `Error::Invalid` with its JSON Pointer, not an unknown Source. The `unknown-source-kind` fixture now uses the third-party kind `"x_lattice"` (it used `"lattice"`, which is known since 1.1). The 09 S4 conformance "every 01 Source field has a DTO field" is covered for Polar and lattice by `crates/format/tests/sources.rs`.

*Implementation notes (format 1.2, 2026-10-26; M3-04, M3-05).* **Border.** The path is the band's centre line in cells (not mm; `rectangle` runs clockwise from its top-left corner); `straight` writes `length` (the sketch's `length_units` is the core field). `unit`/`corner` objects take exactly one of `inline` (a full `{ "kind": "grid", … }` Source object, so a Unit could later be another kind) or `ref` (a `capsule_library` id; a ref the library lacks is not an unknown kind but `knotwork_core::Error::UnknownCapsule` when building). `corner` is a string for the built-in strategies (`"plait"`, `"mitre"`, `"bend"`) and an object for a dedicated Corner unit, replacing the sketch's `{ "ref": "knot.corners.mitre-2" }`. `fit` is always written (default stretch 0.05); `repeats` only when set; `terminations` always as a two-element array. `path`, `fit`, `unit`, `corner` kinds are closed sets (`Error::Invalid` with a JSON Pointer). Unknown keys inside an inline Unit are preserved at `/design/source/unit/inline`. **Capsules.** The library holds the definitions inline (the "`{ "inline": … }`" form of §4's last bullet); placements refer to them by `ref` — a Pack-provided Capsule (by preset id, not in the Document) is **not resolved yet**: such a placement is kept verbatim with the whole `capsules` array, `Notice::UnknownKind { path: "/design/capsules" }` and an unbuildable Design, exactly as 1.0/1.1 readers treat every `capsules` array. A library Capsule's `design` is a full `design` object converted recursively; its preserved unknown keys and kinds live under `/design/capsule_library/<id>/design/…`, and an unknown Source kind there makes the host Design unbuildable. Placement ids are `c<n>` in build order (natural id order on read); `place.rotate` is written in degrees. **Terminations** need no new fields: `loop`, `merge` (`with`) and `zoomorph` (`glyph`) existed in 1.0, so a Grid Document with them stays 1.0.0 (fixture `1.0.0/terminations-loop-merge`). Fixtures `1.2.0/border-straight-12u` (a two-cell Unit of Allen's knot No. 6 — first described here as No. 3, which repeats every 3 cells, 08 §5.9 — 12.5 mm cell: 300 mm), `border-rect-corners` (the 32 × 22 example, dedicated Corner units, one Strand) and `capsule-placed` (a Capsule placed twice into a 4 × 4 Grid, the west copy mirrored); `crates/format/tests/borders.rs` round-trips every path kind, corner, fit and end, and destructures `BorderSource` exhaustively (the S4 conformance for Border).

*Implementation notes (format 1.3, 2026-10-27; M5-07).* Two optional `style` keys, written only when they are not the default, so every other Document keeps its version; a Document with either is stamped **1.3.0** (`style_version`, `document_version` = the larger of the Design's `required_version` and the Style's; `FORMAT_VERSION_SUPPORTED` = 1.3.0, `FORMAT_VERSION_1_2` added):

```jsonc
"style": { …,
  "variable_width": {                                   // 02 §6.15; absent = constant Width
    "taper": { "length": { "value": 2, "unit": "cell" }, "tip": 0.25, "ease": "smooth" | "linear", "run_offs": true? },
    "swell": { "amount": -0.3 },                        // −0.6..=0.6; negative pinches the Crossings
    "strands": { "7:00ab…": { "stops": [[0, 0.5], [0.5, 1.4], [1, 0.5]], "ease": "smooth" } } },   // fingerprint → [t, factor] (t increasing in 0..=1, factor 0.05..=3)
  "deformation":                                         // absent = none; unknown kinds are kept verbatim (Notice::UnknownKind) and leave the Style undeformed
    { "kind": "envelope", "corners": [[0,0],[1,0],[1,1],[0,1]], "top": [[a,b],[c,d]], "right": …, "bottom": …, "left": … }   // normalised frame coordinates
  | { "kind": "arc", "bend_deg": 90 }                   // −300..=300
  | { "kind": "flow", "cols": 9, "rows": 17, "displacement": [[dx, dy], …] }   // 2..=64 each; cols·rows entries in mm
  "ornament":                                            // 02 §6.15a (format 1.6); absent = none; unknown kinds are kept verbatim and draw nothing
    { "kind": "ring", "radius"?: Quantity, "width"?: Quantity, "colour"?: "#rrggbb[aa]" }   // radius absent = fitted to the drawing; width absent = 1 Width
}
```

Validation errors carry JSON Pointers (`/style/variable_width/taper/tip`, `/style/deformation/bend_deg`, …); unknown keys inside are preserved like everywhere else. Envelope control points are rounded to 6 decimals like every number, so `Deformation::is_identity` compares within 10⁻⁶ (an identity envelope read back is still the identity). Tests: `crates/format/tests/art.rs`; the Style strategy of `tests/document.rs` draws both.

*Implementation notes (format 1.4, 2026-10-27; M5-10).* One more optional `style` key, written only when set, so every other Document keeps its version: **`effects`** (`EffectsDto`; 03 §6.10) with optional `ribbon_pattern` and `region_pattern` (a kind union `{ "kind": "hatch" | "cross_hatch" | "dots" | "checker", "angle_deg", "spacing": Quantity, "weight": Quantity, "ink": "#rrggbb[aa]" }`; an unknown kind is kept verbatim in `Ext::unknown` and draws nothing), `bevel` `{ "depth": 0‥1, "steps": 1‥8 }` and `depth` `{ "shadow": 0‥1, "highlight": 0‥1, "levels": 1‥8 }`; unknown keys are kept at every level; out-of-range values and non-positive spacing/weight are `Error::Invalid` with the pointer. `style_version` is 1.4.0 with any effect, 1.3.0 with variable width or a deformation, else 1.0.0; `FORMAT_VERSION_SUPPORTED` is 1.4.0 (`FORMAT_VERSION_1_3` names the previous line). No migration step: a 1.3 reader opens a 1.4 file with `NewerMinor`, preserves `effects` verbatim and keeps the 1.4.0 stamp. Schemas regenerated (`knotwork schema document`, `preset --kind style`); tests in `crates/format/tests/effects.rs` and the Style proptest. The bundled Profile `thermal_transfer.profile.json` (M5-08; 04 §6.2 notes) joins the preset files, regenerated with `KNOTWORK_BLESS=1`.

*Implementation notes (format 1.5, 2026-10-28).* One more `curve_family` kind, **`biarc`** (`BiarcDto { meta_offset }`; 02 §6.4a): circular arcs through the Tangent Bézier anchors; and `meta_offset` (of `tangent_bezier` and `biarc`) may be a **bare number**, the fraction of the edge length (`MetaOffsetDto::Ratio`, `0..=0.45`, else `Error::Invalid`) — `MetaOffset::Ratio` in geom, Auto's own parametrisation, so it means the same on a Grid cell and a Free edge and scales with the Design; the Style panel's "Turn offset" writes it. A Document whose Style selects the family, or gives a ratio offset, is stamped **1.5.0** (`style_version`; `FORMAT_VERSION_SUPPORTED` = 1.5.0, `FORMAT_VERSION_1_4` names the previous line); every other Document keeps its version. No migration step: a 1.4 reader opens a 1.5 file with `NewerMinor`, keeps the unknown kind verbatim (`CurveFamilyDto::Unknown`) and lays out with the Purpose's default family; a `tangent_bezier` with a ratio offset it cannot read (`meta_offset` is typed) — no 1.4 reader has shipped. Schemas regenerated. *Same day:* `crossing_slide` gains a meaning on **Grids** (02 §6.1 *Crossing slide*: the position along the cell edge from the even-parity Dot, clamped to 0.2‥0.8; ½ is the Pivot and the old behaviour). No new key, but a Grid Document with `crossing_slide ≠ 0.5` is stamped **1.5.0** too (`document_version`), so a 1.4 reader says `NewerMinor` rather than silently drawing the Grid at ½.

*Implementation notes (format 1.6, 2026-10-28).* One more optional `style` key, written only when set: **`ornament`** (`OrnamentDto`, a kind union; 02 §6.15a) — `{ "kind": "ring", "radius"?: Quantity, "width"?: Quantity, "colour"?: "#rrggbb[aa]" }` (`RingDto`): `radius` absent fits the ring to the drawing, `width` absent is 1 Width (the writer always writes it), `colour` absent is the outermost kerb's. A non-positive width or a negative radius is `Error::Invalid` with the pointer; unknown keys are kept; an unknown kind is kept verbatim in `Ext::unknown` (`Notice::UnknownKind`) and leaves the Style without an ornament. `style_version` is 1.6.0 with an ornament, else as before; `FORMAT_VERSION_SUPPORTED` is 1.6.0 (`FORMAT_VERSION_1_5` names the previous line, and is what a slid Grid stamps). No migration step: a 1.5 reader opens a 1.6 file with `NewerMinor`, preserves `ornament` verbatim and keeps the stamp. Schemas and `docs/reference/format.md` regenerated; tests in `crates/format/tests/art.rs`, the Style proptest draws rings from its other values.

Differences from the pre-review sketch, for the record: Polar `centre: hole|disc` → `shape` (01 `PolarKind`, incl. `rosette`); Polar breaks `[sector2, ring2, "t"|"r"]` → 01 `PolarPivot` fields; Polar `masks` added; Free `ctrl` points and `rotation` dropped (01 has `bend` and derives the rotation from positions, 01 §6.2); Border `thickness_cells`/`repeats`/`corner_unit` → 01 `unit` (whose `rows` is the width) / derived repeats / `corner`, plus `terminations`; Border path in Border units, not mm (01 §6.12: "the geometric path is irrelevant to core beyond its length in units"). A 09 S4 conformance test "every 01 Source field has a DTO field" lands with each reserved kind.

**Decisions and rules.**

- *Required keys*: `format`, `format_version`, `design`, `design.source`, `style`. Everything else has a default when absent: `meta` empty; `overrides` none; `global_flip` false; `weave_mode` `"plain"`; `view.kind` `"finished"`; `fabrication` absent means Purpose Screen with Profile `screen`; `border` `"closed"`.
- *Breaks as an array of `[x, y, "h"|"v"]` in doubled coordinates, one per non-None Pivot, sorted by `(y, x)`* — not a run-length string. Justification: a Break toggle is a one-line diff (story 2); the triple is schema-validatable (`x + y` odd, `0 < x < 2·cols`, `0 < y < 2·rows`); it is readable and hand-editable; and density is the Compact code's job, not the Document's. Size: ~12 bytes per Break; a dense 200×200 grid is under 1 MB. The orientation letter is the *Break* orientation (the user-level operation in `CONTEXT.md`); mapping to Wall-along/Wall-across happens in the Grid constructor (00 §4). In memory `GridSource.breaks` is a `BTreeMap<Pivot, Break>` iterating `(x, y)`; the DTO conversion re-sorts to `(y, x)` on write and accepts any order on read (review B6.9).
- *Masks as rectangles `[col, row, w, h]`*, unioned, sorted by `(row, col)`; a single cell is `[c, r, 1, 1]`. Rectangles cover the common cases (L-shapes, frames, holes) in a handful of entries and remain diffable; arbitrary cell sets are many 1×1 rectangles. *(derived)* A run-length bitmap was rejected for the same diff reason as Breaks.
- *Units*: every physical quantity is `{ "value": n, "unit": u }` with `u ∈ { "mm", "in", "pt", "px", "cell", "width", "stitch" }`; `"px"` requires a sibling `"dpi"`. Bare numbers are never quantities.
- *Numbers*: integers are written as integers; floats are rounded to at most 6 decimals before serialisation (1 nm for mm; more than any Purpose resolves) and written in shortest round-trip form; `-0` becomes `0`; NaN/∞ are a write error.
- *Identity*: the Document never stores Knot-derived ids (Strand/Crossing/Region keys), because they are re-derived. Per-strand overrides are keyed by a **strand fingerprint** — a string the core defines (01-core, matching rule) from the strand's normalised cyclic crossing sequence, formatted `<crossing-count>:<16 hex>`. On load, overrides whose fingerprint matches no Strand are *kept* and reported as `orphaned`; the editor offers to drop them. Free-graph vertices/edges carry stable string ids (`v<n>`, `e<n>`) local to the Document; `slotmap` keys are never serialised.
- *Editor block* (app-owned, preserved verbatim by `knotwork-format`; 07 §12.x, M3-11/M3-12, 2026-10-26): besides `symmetry`, the app stores `guides` (M2-13), `layers` (`{ "<underlay|knot|construction|guides>": { "visible": bool, "locked": bool } }`, non-default entries only) and `underlay` (`{ "name", "mime", "bytes", "px": [w, h], "centre": [x, y] /* Scene mm */, "mm_per_px", "rotation_deg", "opacity", "locked", "hidden", "data"? }`). **`data` (base64 image bytes) is present only when the image is ≤ 1 MiB**; larger underlays keep only the reference and placement (local-first, ADR 0007: the image never leaves the device, and a `.knot` stays small enough to mail). Exports strip `editor.underlay` from the embedded Document. Per-Strand colours set in the editor go to `design.overrides.strands` (not the Style's `per_strand.overrides`, which is still read); per-vertex Cusps of Free graphs go to `design.overrides.vertices` as `{ "at": "v<n>", "cusp": "<pointed|round|ogee|polygonal>" }`, kept verbatim (knotwork-geom does not draw them yet).
- *Unknown fields are preserved and re-emitted in place* at every object level (`#[serde(flatten)]`), after known keys in bytewise order. A key beginning `x_` is reserved for third-party tooling and will never be claimed by the schema. Unknown `kind` values in tagged unions (Source, Termination, Capsule head, curve family) parse into an `Unknown(Value)` variant: the Document opens, `meta` and `style` are editable, the Knot cannot be built, and saving re-emits the original. This is what makes minor versions additive (§6.2).
- *Max sizes* (parse refuses with `Error::Limit`): file 16 MiB; `cols`, `rows` ≤ 1024; Breaks ≤ `2·cols·rows`; mask rectangles ≤ 65 536; Free graph ≤ 100 000 vertices and 300 000 edges; any string ≤ 64 KiB; nesting depth ≤ 32; `presets_inline` ≤ 256 entries.
- *Templates* are Documents with `meta.template: true`; there is no separate Template schema. *Capsules* and zoomorph *heads* are referenced by preset-style ids (`vendor.collection.name`) or inlined as `{ "inline": { ...design... } }`.

## 5. Interfaces

Rust-flavoured pseudocode; `M0` unless marked.

```rust
// ── Document ─────────────────────────────────────────────────────────────
pub struct Document { pub meta: Meta, pub design: knotwork_core::Design, pub style: knotwork_geom::Style,
                      pub view: View, pub editor: Editor, pub fabrication: FabricationDto,
                      pub presets_inline: PresetsInline, pub ext: Ext /* preserved unknowns */ }
pub fn parse(bytes: &[u8]) -> Result<Parsed, Error>;        // sniff → migrate → validate → DTO → Document
pub struct Parsed { pub document: Document, pub notices: Vec<Notice> } // NewerMinor, Migrated{from}, Orphaned{..}
pub enum Layout { Canonical /* one line */, Pretty /* diff-friendly; files */ }
pub fn write(doc: &Document, layout: Layout) -> Vec<u8>;    // deterministic (§6.1)
pub fn canonical_crc32(doc: &Document) -> u32;              // CRC-32 of write(doc, Canonical)

// ── Versioning ────────────────────────────────────────────────────────────
pub const FORMAT_VERSION: semver::Version;                  // what this build writes
pub fn migrate(json: Value, from: &Version, to: &Version) -> Result<Migrated, MigrationError>;
pub struct Migrated { pub json: Value, pub notes: Vec<MigrationNote> }
pub struct Migration { pub from: Version, pub to: Version, pub apply: fn(Value) -> Result<Migrated, MigrationError> }
pub fn registry() -> &'static [Migration];

// ── Schema (feature "schemars", std) ──────────────────────────────────────
pub fn schema() -> schemars::Schema;                        // Document schema, $id = https://knotwork.cc/schema/knot-1.json
pub fn report_schema() -> schemars::Schema;                 // Validation report (§6.8)           M2
pub fn preset_schema(kind: PresetKind) -> schemars::Schema;
pub fn validate_against_schema(json: &Value) -> Vec<SchemaIssue>; // { path, message, expected }

// ── Compact code (grid only) ──────────────────────────────────────────────
pub mod compact {
  pub fn encode(m: &knotwork_core::CompactModel) -> Result<String, CompactError>;   // §6.3
  pub fn decode(text: &str) -> Result<knotwork_core::CompactModel, CompactError>;
  pub fn url(code: &str, base: &str) -> String;             // base + "#k=" + code
  pub fn from_url(url: &str) -> Option<&str>;
}

// ── Embedding ─────────────────────────────────────────────────────────────
pub mod embed {
  pub struct EmbedOptions { pub embed_source: bool /* true */, pub deflate: bool /* true */,
                            pub readable_metadata: bool /* false */, pub max_payload: usize /* 4 MiB */ }
  pub struct EmbedPayload { pub metadata_xml: String, pub comment_block: String }
  pub fn svg_payload(doc: &Document, scene: Option<&knotwork_geom::Scene>, svg: &str, o: &EmbedOptions) -> Result<EmbedPayload, EmbedError>;
  pub fn inject_svg(svg: &str, p: &EmbedPayload) -> String;  // comment after root tag; <metadata> as first child
  pub fn extract_svg(svg: &[u8]) -> Result<Option<Extracted>, EmbedError>;
  pub struct Extracted { pub document: Document, pub checks: Checks, pub from: EmbedSourceKind /* Metadata | Comment */ }
  pub struct Checks { pub doc_ok: bool, pub geometry: Match /* Same | Changed | Unknown */, pub scene_fingerprint: Option<u64> }
  pub fn geometry_crc32(svg: &str) -> u32;                   // over all <path d> in document order
  pub fn png_chunk(doc: &Document, scene: Option<&knotwork_geom::Scene>, o: &EmbedOptions) -> Result<Vec<u8>, EmbedError>;
  pub fn inject_png(png: &[u8], chunk: &[u8]) -> Result<Vec<u8>, EmbedError>;   // splice before IEND
  pub fn extract_png(png: &[u8]) -> Result<Option<Extracted>, EmbedError>;
}

// ── Presets and packs ─────────────────────────────────────────────────────
pub mod presets {
  pub fn parse_style(bytes: &[u8]) -> Result<Preset<knotwork_geom::Style>, Error>;
  pub fn parse_material(bytes: &[u8]) -> Result<Preset<MaterialDto>, Error>;   // M2
  pub fn parse_profile(bytes: &[u8]) -> Result<Preset<ProfileDto>, Error>;     // M2
  pub fn write_style(p: &Preset<knotwork_geom::Style>) -> Vec<u8>;  // write_material, write_profile likewise
  pub fn parse_any(bytes: &[u8]) -> Result<AnyPreset, Error>;   // dispatch on "kind"
}
pub mod pack {                                                   // M1
  pub struct Entry<'a> { pub path: &'a str, pub bytes: Option<&'a [u8]> }  // platform lists the folder
  pub fn read(entries: &[Entry]) -> Result<PatternPack, PackError>;
  pub fn write(pack: &PatternPack) -> Vec<(String, Vec<u8>)>;  // relative path → bytes; platform writes
  pub fn resolve(packs: &[PatternPack], id: &PresetId) -> Option<Resolved>;  // shadowing per §6.5
}

// ── Import / export ───────────────────────────────────────────────────────
pub mod import {
  pub struct Imported { pub document: Document, pub report: ImportReport }
  pub struct ImportReport { pub source: &'static str, pub losses: Vec<Loss>, pub assumptions: Vec<String> }
  pub enum Loss { Style(String), Unsupported(String), Approximate(String), Ignored(String) }
  pub fn celtic_knot_maker_url(url: &str) -> Result<Imported, ImportError>;   // M1
  pub fn tikz_celtic(src: &str) -> Result<Imported, ImportError>;             // M1 (M1-22)
  pub fn ascii(src: &str) -> Result<Imported, ImportError>;                   // M1
  pub fn font_tiles(src: &str, keymap: Keymap /* KnotsZoo | ClanBadge */) -> Result<Imported, ImportError>; // M1 (M1-22)
  pub fn knotter(bytes: &[u8]) -> Result<Imported, ImportError>;              // M1 (M1-22)
  // svg_paths(..) -> Free graph: later (M5), not specified here
}
pub mod export {
  pub fn tikz_celtic(d: &knotwork_core::Design) -> Result<(String, Vec<Loss>), ExportError>;  // M1 (M1-22)
  pub fn ascii(d: &knotwork_core::Design) -> Result<(String, Vec<Loss>), ExportError>;        // M1
  pub fn pd_code(pd: &knotwork_core::PdCode, dialect: PdDialect /* KnotTheory | SnapPy | Raw */) -> String; // M4 (10 M4-09)
  pub fn sage_snippet(pd: &knotwork_core::PdCode) -> String;                                         // M4: `L = Link([[…]]); print(L.jones_polynomial()); print(L.number_of_components())`| SnapPy */) -> String; // M4 (10 M4-09)
}
```

The `Document ↔ DTO` conversions (`TryFrom<DocumentDto> for Document`, `From<&Document> for DocumentDto`) are the only place the file shape meets in-memory types. Fabrication and Validation-report DTOs are defined here as data (ids, Quantities, string enums) because `knotwork-format` may not depend on `knotwork-fab` nor vice versa (00 §2); the conversion to `knotwork-fab` types lives in `knotwork-cli`/`knotwork-studio`, and 09 carries a conformance test that every fab setting has a DTO field.

## 6. Algorithms / specifications

### 6.1 Canonical JSON

Both layouts are deterministic; they differ only in whitespace.

- **Encoding**: UTF-8, no BOM, LF; `Pretty` ends with one LF, `Canonical` has none.
- **Key order**: the declaration order of this spec (as listed in §4), then preserved unknown keys in bytewise order. Not alphabetical: `format`/`format_version` must lead for sniffing and `design` must precede `style` for readability.
- **Arrays**: in `Pretty`, an array whose elements are all scalars (a tuple such as `[5, 4, "h"]`, a colour list) is written on one line; an array containing objects or arrays is written one element per line. Objects are always multi-line in `Pretty`, 2-space indent. `Canonical` has no whitespace at all.
- **Numbers**: integers (any value representable as `i64`/`u64` without a fractional part) are written without a decimal point; floats are rounded half-to-even to 6 decimals, then written with the shortest representation that round-trips (`ryu`), never in exponent form (values outside ±1e15 are a write error); `-0` → `0`.
- **Strings**: escape only `"`, `\`, and U+0000–U+001F (as `\n`, `\t`, … or `\u00XX`); non-ASCII is emitted raw.
- **Sorting**: `breaks` by `(y, x)`; `masks` by `(row, col)`; `overrides.*` by address; `terminations`/`capsules` by `id`; `presets_inline` by id. Sorting is applied in the DTO constructor, so any producer that goes through `write` is canonical.
- **Idempotence**: `write(parse(write(d))) == write(d)` for both layouts, and `parse(write(d))` is semantically equal to `d` (seam S4).

### 6.2 Versioning and migration policy

`format_version` is a full semver string. Only major and minor carry meaning; patch marks documentation/schema clarifications.

- **Minor = additive.** A 1.(n+1) Document differs from 1.n only by new optional fields, new enum variants, or new `kind` values with `Unknown` fallback. A 1.n reader opens a 1.(n+1) file, reports `Notice::NewerMinor`, preserves what it does not understand, and on save stamps `max(file_version, FORMAT_VERSION)` so the preserved fields stay labelled with the version that defined them. New fields must have defaults that reproduce the old behaviour when absent.
- **Major = migration.** A reader with major N applies registered steps `(N−k).x → … → N.0` before DTO parsing. A reader cannot open a file with major > N: `Error::UnsupportedMajor { found, supported }` names the minimum app version. Pre-1.0 versions (`0.y`) are treated as majors: `0.9 → 1.0` is a step.
- **Registry**: an ordered list of `Migration { from, to, apply }` where `apply` is a pure `Value → Value` function. `migrate` walks the chain; there is exactly one path (linear). Steps operate on `serde_json::Value`, never on DTOs, so a step written today still compiles when the DTOs change.
- **Never drop data.** A step that cannot map a field moves it to `_migration_notes: [{ "from": "0.9.0", "to": "1.0.0", "path": "/style/legacy_glow", "value": …, "note": "…" }]`. Notes are preserved like unknown fields and surfaced by the UI/CLI. A step may *never* remove a note.
- **Tests**: every fixture of every released version under `docs/spec/fixtures/<format_version>/<name>/fixture.knot` (the layout of 09 §2; earlier versions are kept verbatim as migration fixtures, e.g. the synthetic `0.9.0/plait-2x3/`) loads with the current reader; the migrated result equals the matching fixture under the current version (canonical compare); schema validation passes on the result. Releasing a new major requires a fixture set for the previous major (09).

### 6.3 Compact code v1

Purpose: share links and QR codes. Lossy and grid-only by design (ADR 0004); the Document is always preferred when present. The core supplies `CompactModel { cols, rows, border: Border, global_flip, breaks: Vec<(Pivot, Break)>, masks: Vec<Cell> }` (01 §4) and the lossy `Design::compact_model() -> Option<CompactModel>` (per-crossing Flips, Terminations, half rows and Style are dropped); this crate only encodes text.

**Alphabet.** Crockford base32: `0123456789ABCDEFGHJKMNPQRSTVWXYZ` (no I, L, O, U). Decoding is case-insensitive and maps `i`/`l` → `1`, `o` → `0`; hyphens and whitespace are ignored so pupils may group characters. *(derived)* Why this and not a 64-char alphabet: a 27-symbol body already packs 3 trits per character (4.75 bits of information in a 5-bit symbol, 95 % efficient), and a 64-char alphabet would gain at most 20 % length at the cost of mixed case, ambiguous glyphs and loss of QR alphanumeric mode (uppercase + digits only, 5.5 bits/char vs 8 in byte mode). Density beyond this needs bignum conversion, rejected for hand-decodability.

**Layout** (all characters from the alphabet):

| Field | Chars | Meaning |
|---|---|---|
| magic | 1 | literal `K` |
| version | 1 | `1` |
| cols | 2 | base-32, 1..64 in v1 (field allows 1023) |
| rows | 2 | base-32, 1..64 |
| flags | 1 | bit0 `global_flip`; bit1 mask section present; bit2 border section present; bits 3–4 reserved, must be 0 |
| body | ⌈n/3⌉ | Break states of the n inner Pivots, 3 per char |
| border | 0 or 1 | bits N, E, S, W = side open |
| mask | 0 or ⌈cols·rows/5⌉ | cell bitmap, row-major, 5 cells per char, MSB first |
| check | 2 | `crc32(ascii of all preceding chars) & 0x3FF`, high 5 bits then low 5 |

**Body.** Inner Pivots are enumerated in row-major doubled coordinates: `for y in 1..2·rows, for x in 1..2·cols, if (x+y) odd`; `n = 2·cols·rows − cols − rows` (00 §3, S1). Each Pivot contributes a trit `0` None, `1` Horizontal, `2` Vertical; trits are packed three per character as `t0·9 + t1·3 + t2` (first Pivot most significant); the last group is zero-padded. Body characters with value ≥ 27 are a decode error.

**Checksum.** CRC-32/ISO-HDLC (as `crc32fast`) over the ASCII bytes of the normalised code (uppercase, separators removed) excluding the two check characters; low 10 bits → two characters. Detects any random corruption with probability 1023/1024. *Erratum (M0, 2026-10-25):* it does **not** catch every single-character slip — over the fixture corpus 2 of the 17 546 single-character substitutions pass the check, both in the 263-character `plait-20x20` code; every substitution in every code shorter than 100 characters is caught (`crates/format/tests/compact.rs`). A guaranteed single-error/transposition check (ISO 7064) remains open question 4.

**Worked examples** *(derived; computed)*:

- `plait-2x3` — cols 2, rows 3, Pivots in order `(2,1) (1,2) (3,2) (2,3) (1,4) (3,4) (2,5)`, all None → body `000`: **`K10203000093`**.
- `solomon-2x2` — the closed 2×2 Plait is the 4²₁ link, i.e. Solomon's knot; Pivots `(2,1) (1,2) (3,2) (2,3)` → body `00`: **`K10202000G0`**.
- `frame-8x8-n2` — 8×8, the sixteen Breaks of §4 and the inner 4×4 masked (flags `2`): **`K10808200000000D9620006200062000620D9000000000003RF1W7G000R2`** (60 chars: 7 + 38 body + 13 mask + 2). *Resolved (M0, 2026-10-25):* the Breaks sit on Pivots next to the hole; following 07 §5.2 they are stored but inactive (01 §6.1 item 6), so the Design is valid and still has `2·gcd(0, 2) = 4` Strands.

**Decode errors**: `BadMagic`, `UnsupportedVersion(char)`, `BadChar { index, ch }`, `BadLength { expected, found }`, `SizeOutOfRange`, `ReservedFlags`, `InvalidBody { index }`, `Checksum { expected, found }`. The decoder reports the index so the UI can highlight the character.

**Sizes** *(closed, unmasked Grids)*: 5×7 → 29 chars; 16×16 → 169; 20×20 → 263; 64×64 → 2 697. As a URL `https://studio.knotwork.cc/#k=K1…` (fragment `#k=`, matching 06 §6.8, so the code stays in the browser) a 16×16 code is 200 bytes. It fits QR version 10 at ECC M even in byte mode. The bare code fits version 6 in alphanumeric mode at ECC L. `knotwork-platform` renders the link at ECC M; longer codes may exceed QR capacity.

### 6.4 Embedding

One payload codec serves SVG and PNG.

**Envelope.** `write(doc, Canonical)` → optional raw deflate (`miniz_oxide`, level 6) → **standard** base64 (RFC 4648 §4 with `+/`; base64url is forbidden because `--` may not appear inside an XML comment) wrapped at 76 columns. Header line: `knot-document v=1.0.0 enc=deflate+base64 crc=<8 hex> geo=<8 hex> scene=<16 hex>` where `crc` is `canonical_crc32` of the Document bytes, `geo` is `geometry_crc32` of the host SVG (omitted for PNG and when unknown) and `scene` is `knotwork_geom::scene_fingerprint(scene)` (02 §5) when a Scene was supplied. `enc` is `base64` when deflate is off.

**SVG.** `inject_svg` places, immediately after the root `<svg …>` start tag: `<!-- knot-document … -->` (header line, newline, base64 lines, newline, `-->`); and as the first child `<metadata><knot:document xmlns:knot="https://knotwork.cc/ns/1" version="1.0.0" encoding="deflate+base64" crc="…" geo="…" scene="…">BASE64</knot:document></metadata>`. With `readable_metadata`, the element carries `encoding="json"` and the canonical JSON XML-escaped (`&`, `<`, `>`), while the comment stays compressed. Two carriers because editors differ in what they strip (research §9): svgo drops both by default, Inkscape keeps both, Illustrator and most cutters strip unknown elements but often keep comments; each carrier is self-checking via `crc`.

**Read order.** Decode the `<metadata>` element first; if its `crc` verifies it wins. Else the comment. If both verify but differ, `<metadata>` wins and `Notice::EmbedConflict` is raised. `geometry` is `Same` when `geometry_crc32(svg)` equals the stored `geo`, `Changed` otherwise (story 8), `Unknown` when `geo` is absent. `geometry_crc32` is CRC-32 over the concatenation of every `d` attribute value of `<path>` elements in document order, bytes as written, outside `<metadata>`; because render emits fixed 3-decimal coordinates (00 §4) this is stable across platforms. The optional `scene` fingerprint lets the app detect *renderer drift* — rebuild the Scene from the Document and compare — which is the sole reason this crate depends on `knotwork-geom`.

**PNG.** A `tEXt` chunk, keyword `knot:document` (Latin-1, 13 chars), text = the same header line + base64 (ASCII, no wrapping). `png_chunk` returns the complete chunk (length, type, data, CRC-32); `inject_png` splices it before `IEND`; `extract_png` walks chunks. No PNG crate is needed; `iTXt` is accepted on read for forward compatibility.

**Caps and privacy.** If the payload exceeds `max_payload` (4 MiB default) embedding is skipped with `Notice::EmbedSkipped`. `embed_source: false` emits nothing (story 16). Timestamps and `meta.author` are governed by the Document's own privacy settings (§10), not by embedding. Cut-stencil Profiles that forbid comments or `<metadata>` (04-fab) pass `embed_source: false`; the payload never adds `<path>` elements, so path budgets are unaffected (story 18).

### 6.5 Presets and packs

**Preset file** (`*.style.json`, `*.material.json`, `*.profile.json`, and since M2-14 `*.tool.json` — `kind: "tool"`, `ToolDto` values per 04 §4 Tools / §6.9 K01, `parse_tool`/`write_tool`, bundled as bare ids like Materials and Profiles; the `kind` field is authoritative, the suffix a convention):

```jsonc
{ "format": "knot-preset", "format_version": "1.0.0", "kind": "material",
  "id": "acme.pet_190_calibrated", "name": "PET 190 µm (tear-tested)", "version": "1.2.0",
  "description": "…", "author": "", "licence": "CC0-1.0",
  "tested_by": [ { "who": "Acme Stencils", "date": "2026-09-01", "method": "tear test §5", "notes": "" } ],
  "values": { /* kind-specific; Style = §4 "style" shape; Material/Profile fields owned by 04 */ } }
```

**Ids** are `vendor.name` or `vendor.collection.name`: lowercase ASCII `[a-z0-9_-]` segments joined by `.`; `knot.*` is reserved for bundled presets, templates, heads and units. **Conflict policy**: within one pack ids must be unique (`PackError::DuplicateId`); across packs the resolution order is user packs (latest loaded first) then bundled, so a user may shadow `knot.pet_190`; the UI shows the shadowing pack. Because a Document stores both the id and an inline snapshot (`presets_inline`), resolution never changes a render silently: the loader uses the installed preset only if its `version` equals the snapshot's, otherwise it uses the snapshot and reports `Notice::PresetVersionDiffers`.

**Pack folder** (plain files; the platform lists it and hands `Entry`s to `pack::read`):

```
acme-corners/
  pack.json         { "format": "knot-pack", "format_version": "1.0.0", "id": "acme.corners", "name": "…",
                      "version": "1.0.0", "author": "", "licence": "CC0-1.0", "description": "…",
                      "templates": [ { "file": "templates/knotted-corner.knot", "title": "…", "category": "corner",
                                       "tags": [], "thumbnail": "thumbs/knotted-corner.svg" } ],
                      "presets":   [ { "file": "presets/leather.style.json" } ] }
  README.md  LICENSE
  templates/*.knot            // Documents with meta.template = true
  presets/*.{style,material,profile}.json
  heads/*.json                // Zoomorph glyphs (M5-06; was heads/*.knot — see the notes below)
  thumbs/*.svg                // optional; regenerated by `knotwork pack thumbs`
```

If `pack.json` omits `templates`/`presets`, the reader scans the conventional folders. Unknown files are ignored and listed in `PatternPack::extras`.

*Implementation notes (M5-03, 2026-10-26).* `knotwork_format::pack`: `Entry { path, bytes: Option<&[u8]> }` (a `None` entry is a directory or unread file and is skipped); `read(&[Entry]) -> Result<PatternPack, PackError>`; `write(&PatternPack) -> Result<Vec<(String, Vec<u8>)>, Error>` (canonical Pretty for Documents, presets and JSON items; messages and verbatim files as read; `pack.json` first; extras not written — `write(read(x))` reproduces the bundled pack byte for byte); `resolve(&[PatternPack], id) -> Option<Resolved { pack, kind, index, shadows }>` with the packs in **load order** (bundled first, user packs as added), the last definer winning — the "user packs latest first, then bundled" order of the conflict policy. The manifest gains `languages` and the lists `lessons`, `exercises`, `corpus`, `i18n` (08 §6), and template entries gain `id` (default `<pack id>.<file stem>`), `title_id`, `description_id`, `repeat` and `unverified`; `pack.json`'s `format_version` is `1.0.0` (`PACK_FORMAT_VERSION`; another major is refused). One id space covers every item kind of a pack. `PackError`: `NotAPack`, `Manifest`, `Missing { path }`, `File { path, error }`, `DuplicateId { id, first, second }`, `BadId`, `BadPath` (absolute or `..`); `Error::Pack(PackError)` exists for callers that fold errors. README/LICENSE (top level), `thumbs/*.svg`, `heads/*.knot` and manifest thumbnails are kept verbatim; everything else not referenced is listed in `extras`. The education types, `validate_pack` and the default pack are in 08 §5.9's implementation notes; the shapes are documented in `docs/reference/format.md` §16. Pack-provided Capsules are not resolved yet; preset version resolution against `presets_inline` landed with M6-05 (below).

*Implementation notes (M5-06, 2026-10-27).* **Zoomorph glyphs are `heads/*.json`, not `heads/*.knot`.** A head is not a Design (no Source, no Knot), so it gets its own small file shape, sniffed by `"format": "knot-glyph"` (module `knotwork_format::glyph`, schema `knotwork schema glyph`, `https://knotwork.cc/schema/knot-glyph-1.json`):

```json
{ "format": "knot-glyph", "format_version": "1.0.0",
  "id": "acme.heads.wolf", "kind": "head", "title": "Wolf head", "licence": "CC0-1.0",
  "neck": { "at": [0, 0], "direction": [1, 0], "width": 1 },
  "paths": ["M 0 -0.5 C … 0 0.5 Z", "M 2 -0.52 a 0.15 0.15 0 1 0 -0.3 0 a 0.15 0.15 0 1 0 0.3 0 Z"] }
```

`kind` is `head`, `tail` or `foot`; `paths` are SVG path data in any unit (the glyph is scaled so `neck.width` becomes the Ribbon's Width); the first contour starts at the neck's left corner (left of `direction` on the page, +y down), leaves parallel to `direction`, and ends at the right corner — its closing segment is the neck opening; further contours are details cut out even-odd (02 §6.15 notes). `parse_glyph` validates the convention (`knotwork_geom::Glyph::validate`: opening = width ± 5 %, within 15° of the direction); `write_glyph` writes paths at 4 decimals (`write ∘ parse ∘ write` is a fixed point). The manifest gains an optional `heads` list (`[{ "file" }]`; absent = scan `heads/*.json`); `PatternPack::glyphs: Vec<PackGlyph { file, dto, glyph }>` (written back in shape, unknown keys kept), `ItemKind::Glyph` shares the pack's id space, `PatternPack::glyph_library()` and `pack::glyph_library(&[packs])` (later packs shadow earlier ones). `heads/*.knot` files are still kept verbatim (and ignored). Zoomorph Terminations reference glyphs as `id[;mirror][;rotate=deg]` in the existing `glyph` string, so a Document with them stays 1.0.0. The built-in glyphs (`knot.heads.hound`, `.bird`, `.serpent`, `knot.tails.fish`, `knot.feet.claw`) live in `knotwork_geom::GlyphLibrary::builtin()`, not in the default pack; `knotwork glyphs show <id> -o x.json` writes one as a template.

*Implementation notes (M6-05, 2026-10-27).* **`.knotpack` archives** — `knotwork_format::pack::archive` (feature `archive`, default; `no_std + alloc`, Deflate through `miniz_oxide`, CRC-32 through `crc32fast`; no zip crate): `write(files, Method)` is deterministic (`pack.json` first, then sorted by path; timestamps 1980-01-01 00:00; made-by Unix, mode 0644; UTF-8 flag; no extra fields; Deflate level 6, stored when not smaller); `read`/`read_with(bytes, &Limits)` refuse absolute paths, drive letters, `..`, `.` and empty segments, NUL (zip-slip), symlinks (Unix mode `S_IFLNK`), duplicate names after `\` → `/`, CRC-32 mismatches, ZIP64, encryption, multi-disk archives and methods other than stored/Deflate (`ArchiveError`), and cap the archive and unpacked total (64 MiB), the members (4096) and the unpacked/packed ratio of a member or the archive above 1 MiB (100); Deflate is bounded by the declared size; directories and junk (`pack::is_junk`: dot files and folders, `__MACOSX/`, `Thumbs.db`, `desktop.ini`) are skipped. `pack_root` takes the pack from the root or one top-level folder; `open` → `Opened { files, integrity }`; `build(files)` seals, reads and archives (`Built { bytes, hash, pack }`); `file_name(id, version)` → `<id>-<version>.knotpack`. `PackError::Archive(ArchiveError)`. **Seal** — `pack::content_hash` is SHA-256 (`pack::sha256`, RustCrypto's `sha2`, `no_std`; FIPS 180-4 vectors tested) of the canonical file list (every file but `pack.json` and junk, sorted, `sha256sum` lines); `seal` writes it as `content_sha256` into `pack.json` (canonical Pretty); `integrity` → `Integrity::{Verified, Unsealed, Mismatch}`. **Manifest** gains `homepage`, `min_app_version` and `content_sha256`; `license` is read as a synonym of `licence`. **`validate_pack`** adds warnings `licence-missing`, `licence-not-spdx` (`is_spdx_expression`), `version-not-semver`, `format-newer`, `app-too-old` (against `pack::APP_VERSION`), `id-namespace` (an item outside the pack's `vendor.*`) and `id-reserved` (`knot.*` in a non-`knot` pack), and errors `manifest-version` and `content-hash-format`. **Version policy** — `presets::reconcile(&PresetsInline, PresetKind, id, Option<(version, &values)>) -> (PresetSource::{Installed, Snapshot(values), Missing}, Option<Notice>)` with `Notice::PresetVersionDiffers { kind, id, snapshot, installed }` when an installed preset of another version, or of the same version with other (typed-compared) values, is passed over; a missing preset falls back to the snapshot silently; `AnyPreset::{kind, id, version, name, values_json, snapshot}` and `PresetsInline::get(kind, id)` support it. `knotwork check` applies it to the Document's Material and Profile (`render` takes them from flags only, so it never meets a snapshot); the app does not yet (gap). **CLI** `knotwork pack new|build|info|install|uninstall` and `pack list` without a folder (installed packs in `<presets-dir>/packs` or `--packs-dir`, load order in `installed.json`, hand-copied folders first); installed packs' Presets resolve after loose files in `--presets-dir` and before the bundled ones. **App** `/packs` (07): installed list, enable/disable, export, import with the report first, Save my work as a pack. The how-to is `docs/reference/packs.md`; the example community pack is `packs/examples/acme-corners`. Pack-provided Capsules are still carried only inside Template Documents (`capsule_library`), not resolved by id across packs.

### 6.6 Importers

Every importer returns a Document plus an `ImportReport`; the Document's `meta.notes` records the source URL/snippet unless the caller opts out. Coordinates below are our doubled coordinates (00 §4).

**celtic-knot-maker URL** (`docs/archive/research/impl-grid-tools-source.md` §2.9, §2.1). Grammar: fragment `#cols=<2..16>&rows=<2..12>&k=<letters>` plus optional params. Letters: alphabet `a..z_`, value `v` → trits `v/9, (v/3)%3, v%3` → states `0` CROSS, `1` H, `2` V over the inner crossings `(X+Y) odd, 0<X<2·cols, 0<Y<2·rows`. Mapping is the identity: their doubled coordinates equal ours; their H is a horizontal break (reflects `dy`) = `Break::Horizontal`; their over/under (`X even ⇒ "\" over`) equals our default chirality, so `global_flip = false` unless a swap parameter is present. Crossing enumeration is row-major (Y outer), as in the published source (*verified M1-22*; recorded as an `ImportReport` assumption). Length must equal `⌈n/3⌉`. Lost: band style, width, colour scheme, per-strand colours (`Loss::Style`); unknown params `Loss::Ignored`.

**TikZ `celtic`** (`tools-open-source.md`, Stacey; *verified M1-22 against the CTAN library's `celtic.dtx` 1.1*). Input: the first `\CelticDrawPath{<keys>}` in the text — the library's command takes its keys as the **mandatory** argument and has no optional one; a `\CelticDrawPath[<keys>]{}` spelling, TeX comments and a surrounding `tikzpicture` are tolerated — or a bare key list. Keys: `size={W,H}` / `width=` / `height=` in crossings (even) → `cols = W/2`, `rows = H/2`; `crossings={x,y,t; …}` with `t ∈ {-, |}` and `x`,`y` integers, integer expressions or ranges `a:b` (step 2) → every `(x,y)` with `x+y` odd becomes a Break, `-` → Horizontal, `|` → Vertical; TikZ y grows upward, so `y_ours = H − y` (parity is preserved because H is even); walls on the edge, outside the rectangle or at even-parity points are `Loss::Ignored`. `symmetric crossings` adds the images under `x → W−x`, `y → H−y` and both. **Over/under**: the library's tracer starts each path *under* heading `(±1, +1)` with `+1` for odd `x`, which puts `/` over at even `x` — the **mirror** of Knotwork's default — so a picture **without** `flip` imports with `global_flip: true`, and `flip` imports as `global_flip: false`. **`ignore crossings`** only stops the tracer starting at those crossings (a Strand all of whose crossings are ignored is not drawn), so a cell becomes a Mask **only when all of its inner side Pivots are ignored** — exact when the region is fenced by walls along its edge, `Loss::Approximate` otherwise and for ignored crossings that do not cover a cell. `style` → `Loss::Style`; `max steps`, `at`, `inner clip`, `outer clip` and unknown keys → `Loss::Ignored`. Even-size violation → `ImportError::OddSize`.

**rspencer ASCII** (`tools-open-source.md`). Grammar *(reconstructed from the README example; verify against the source before M1)*: line 1 `W H` (cells); then `2H+1` lines of `2W+1` characters in doubled coordinates: `x`/`X`/`o` grid point (either lattice), `-` Horizontal Break at a Pivot, `|` Vertical Break, space or `.` nothing; short lines are right-padded. Breaks on the outer boundary are redundant (closed border) and dropped with `Loss::Ignored`. Header/dimension disagreement → `ImportError::Dimensions`.

**Font-tile strings.** *KNOTS Zoo (HIBOX)*: lines of 4-letter ligatures, edges clockwise from the top: `X` crossing → Break None at that side's Pivot; `O` open (strands turn back) → Wall-across = the Break *along* the side (Horizontal on top/bottom, Vertical on left/right); `I` straight (strands pass without crossing) → Wall-along = the Break *perpendicular* to the side; `H`/`B` head/beak → treated as `O` with `Loss::Unsupported("zoomorph → Termination")` until M5. The two cells sharing a side must agree, else `Loss::Approximate` and the first (west/north) wins. *M1-22 (read from Ben Griffin's `Knot` generator: its README, `knot/tool/cut.py` and `cell.py`):* letters are case-insensitive; `OOOO` cells carry no strand and are imported as Masks; a grid side twisted (`X`) in every cell becomes an open border side; short rows are padded with masked cells. The generator's Private Use output is **decoded**, not refused: one character per cell, `U+E100 + 125·N + 25·E + 5·S + W` with `O 0, X 1, I 2, H 3, B 4`, i.e. the range **U+E100–U+E370** (derived from the generator's formula); other Private Use or box-drawing characters → `ImportError::Unsupported`. *ClanBadge keymap* (`tools-web-mobile-commercial.md`; **vendor description only** — no font file or sample text was available, so the mapping is an assumption stated in every `ImportReport`): rows of `q w e / a s d / z x c`; each key → the set of Break-bearing sides of its 3×3 block position (`q` top+left, `w` top, `e` top+right, `a` left, `s` none, `d` right, `z`/`x`/`c` bottom row), each a Break along that side; interior `a`/`d` thus act as vertical breaks and `w`/`x` as horizontal ones, matching the vendor's description; space → masked cell; any other glyph → `Loss::Unsupported` and a plain cell; outer sides without a border piece → `Loss::Approximate`. Over/under follows Knotwork's default chirality for both fonts (the fonts' drawn weave is not read). Coarse by nature; the report says so.

**Knotter `.knot`** (*verified M1-22 against Knotter's `xml_exporter.cpp` and `xml_loader_v2/v3/v4.cpp`*). **XML**, not JSON: root `<knot version="N">`, versions **2–4** (0.9.6 writes 4). Version 4 (0.9.5–0.9.6): `<graph><nodes><node id x y>` and `<edges><edge type v1 v2>`; version 3 (0.9.0–0.9.4) names the edge type `style`; version ≤ 2 (0.8) nests `<edge type target>` in both end nodes. Result: a `FreeSource` with nodes → vertices in file order (`v0`, `v1`, …). Positions are CSS pixels, **1 px = 25.4/96 mm**, y down in both (reported as an assumption). Edge types `regular → cross`, `inverted → flip`, `wall → wall_along` ("ropes follow the edge without crossing"), `hole → wall_across` ("ropes turn back"); unknown types → `cross` as Knotter does (`Loss::Unsupported`). Knotter's crossing rule (`\` over on a rightward edge) is Knotwork's default chirality. Graph style: stroke width → Style Width (mm); gap → Gap per side **`(gap − width)/2`**; slide → slide; cusp shape → Cusp; per-node cusp shapes → `overrides.vertices[].cusp`. Colours, borders, handle lengths, cusp angle/distance and per-edge styles → `Loss::Style`; nodes with a missing or duplicate id and edges to unknown nodes → `Loss::Ignored`; parallel edges are bent apart and self-loops kept (`Loss::Approximate`). `docs/reference/format.md` §14 is the user-facing statement of all importers.

### 6.7 Exporters

**TikZ `celtic`** from a `GridSource` (M1-22): a `tikzpicture` with `\CelticDrawPath{size={2·cols,2·rows}, crossings={x,H−y,t; …}, ignore crossings={…}, max steps=…, flip}` — keys in the mandatory argument (§6.6), the y-axis flip of §6.6; size is always even by construction so no padding is needed. Because the library's default over/under is the mirror of ours, `flip` is written **when Global flip is off**. Masks are written as **walls along every side between a masked and a live cell** plus `ignore crossings` on every side of a masked cell, so the library draws the same Strands (`Loss::Approximate`: the walls show as bars); `max steps` is raised above the library's default 20 when needed. Per-Pivot Flips, Terminations, open borders, non-plain weaves and live cells enclosed by Masks → `Loss::Unsupported`; stitch parameters and inactive Breaks next to masked cells → `Loss::Ignored`; Strand colours → `Loss::Style`; non-Grid Sources and half rows → `ExportError::Unsupported`. Re-importing the output gives the Grid back, less the reported losses. **ASCII**: the §6.6 map. **PD code**: the core computes `PdCode` (FR-12); this crate prints `PD[X[1,2,3,4],…]` (KnotTheory`) or `[[1,2,3,4],…]` (SnapPy), one crossing per entry. *Implementation note (M4-09, 2026-10-26):* the PD exporters take a `PdCode`, not a Design, so every Source with a closed planar Knot is accepted (the draft's "Non-Grid Sources → Unsupported" applied to Design-level exporters); the core refuses open, terminated, torus and crossing-free Knots. `PdDialect::Raw` prints the bare list; KnotTheory` and SnapPy text and `sage_snippet` precede it with comment lines (`(* … *)` or `# …`) for a Non-alternating Validity and for omitted crossing-free components.

### 6.8 Validation-report JSON

Mirrors fab's `ValidationReport`/`Issue`/`Fix` as data (`ReportDto`, `IssueDto`, `LocationDto`, `FixDto`, `FixActionDto`, `SummaryDto`, `MeasureDto`); the CLI and the app serialise fab's report, add the envelope keys and round-trip it through `ReportDto` so the output always matches `knotwork schema report` (`docs/reference/knot-report-1.schema.json`). Shape as emitted by `knotwork check --json` (M2-05):

```jsonc
{ "format": "knot-report", "format_version": "1.0.0", "document": "coaster.knot", "ok": false, /* "forced": true only with --force */
  "purpose": "cut_stencil", "profile": "cricut_12x12", "material": "pet_190", "size_mm": [69.758, 69.758],
  "summary": { "errors": 48, "warnings": 0, "notes": 1, "pages": 0, "bed_fit": true, "pieces": 1, "islands": 0,
               "min_bridge_mm": 1.2, "min_feature_mm": 2.4, "paths": 25, "nodes": 469, "open_paths": 0,
               "duplicate_segments": 0, "scale_to_legal": 1.25 },
  "issues": [ { "code": "C02", "severity": "error", "message_id": "fab-c02-bridge",
                "params": { "width": { "value": 1.2, "unit": "mm" }, "required": { "value": 1.5, "unit": "mm" } },
                "location": { "kind": "bridge", "crossing": 3, "at": [21.25, 12.5] },   // | {"kind":"island","id":2,"at":[x,y]} | {"kind":"path","layer":"cut","index":3} | {"kind":"global"} …
                "measured": { "value": 1.2, "unit": "mm" }, "limit": { "value": 1.5, "unit": "mm" },
                "fixes": [ { "id": "scale_to_legal", "label_id": "fab-fix-scale-to-legal",
                             "params": { "s": 1.25, "w": { "value": 87.198, "unit": "mm" }, "h": { "value": 87.198, "unit": "mm" }, "fits": 1 },
                             "auto": true, "action": { "action": "scale_to_legal", "s": 1.25, "new_size_mm": [87.198, 87.198] } },
                           { "id": "widen_gap_all", "label_id": "fab-fix-widen-gap-all", "params": { "gap": { "value": 1.05, "unit": "mm" } },
                             "auto": true, "action": { "action": "widen_gap_all", "to_mm": 1.05 } } ] } ],
  "notes": [ "fab-note-weed-negatives" ] }
```

A fix carries `label_id` (a Fluent id) and `params` rather than a rendered `label`, so the report stays language-neutral; `action` is tagged by `action` with the fields of 04 §4's `FixAction` (open vocabulary owned by 04); `auto` is false for fixes that edit stencil geometry (`add_bridge`, `merge_island`). Locations are tagged by `kind` (`global`, `point`, `strand`, `crossing`, `page`, `island`, `bridge`, `path`, `layer`), with points as `at: [x, y]` in mm. Every DTO keeps unknown keys. *Corrected M2 (2026-10-26):* the draft example's `label`, `"S01"`/`issue-island` and `{ kind: point, unit }` location predate the implementation; the shape above is what the schema publishes.

Codes are 04 §6.9's `C01…S12`, `T01`, `N01`, `M01`, `K01` identifiers (04 owns the vocabulary; this crate only serialises the shape; the schema pattern is `^[A-Z][0-9]{2}$`); severities are `error | warning | note`; the schema lists codes as an open enumeration so 04 can add codes in a minor. (Review 2026-10-24: earlier `ISLAND`-style names removed.)

### 6.9 Determinism and size

No `HashMap`/`BTreeMap` anywhere on the write path: `IndexMap` with explicit sorting. Float formatting is pure software (`ryu`) and identical on x86_64, aarch64 and wasm32. `miniz_oxide` output is deterministic for a pinned version and level, but golden tests compare the *decoded* Document, not payload bytes, so a compressor upgrade never breaks a snapshot. Parsing is linear in input size; `parse` of a 16 MiB file completes within 1 s native, and the 200×200 dense grid of story 30 is ≈ 0.9 MB `Pretty`, ≈ 0.4 MB `Canonical`, ≈ 60 KB deflated.

## 7. Implementation decisions

- **DTO layer** (`*Dto` structs) separate from `knotwork_core::Design` and `knotwork_geom::Style`, with `TryFrom<Dto> for Domain` (validating limits, parity, id references) and `From<&Domain> for Dto` (sorting, rounding). Tagged unions use `#[serde(tag = "kind")]` plus an `#[serde(untagged)] Unknown(Value)` last variant.
- **serde_json** with `preserve_order` (IndexMap) for parsing into `Value` during migration and for preserved unknowns; the canonical writer is our own small `Value → String` emitter (≈150 lines) because `serde_json`'s pretty printer breaks tuples across lines.
- **Unknown fields**: every DTO struct ends with `#[serde(flatten)] ext: IndexMap<String, Value>`; `schemars` is told `additionalProperties: true`.
- **schemars 1.x** derives on the DTOs only (never on core/geom types; kurbo's schemars feature targets 0.8); behind feature `schemars` (std). `knotwork schema` prints `schema()`, `report_schema()` and `preset_schema(kind)`; the `$id` URLs are versioned.
- **semver** crate for `format_version`; `FORMAT_VERSION` is a const parsed at compile time.
- **No std FS**: all functions take and return bytes/strings; pack reading takes `Entry` slices. Features: `std` (default; `thiserror`), `schemars`, `embed` (default; `miniz_oxide`, `base64`, `crc32fast`), `import` (default). Without `std` the crate is `no_std + alloc`.
- **slotmap keys** never appear in files: `Design` is re-derived from the Source on load; Free-graph `v<n>`/`e<n>` ids map to fresh keys through a per-load table kept in the `TryFrom`.
- **Compression** `miniz_oxide` (pure Rust, `no_std`), raw deflate level 6; **base64** crate, standard alphabet; **crc32fast** for Document, geometry, Compact-code and PNG-chunk CRCs (one algorithm everywhere).
- **Errors**: one `Error` enum (`Json`, `NotKnotDocument`, `UnsupportedMajor`, `Migration`, `Schema(Vec<SchemaIssue>)`, `Limit { what, max }`, `Compact(CompactError)`, `Embed(EmbedError)`, `Import(ImportError)`, `Pack(PackError)`); user-fixable problems (orphaned overrides, newer minor, preset version drift, embed conflicts) are `Notice`s, not errors.
- **Compact code** lives here as text codec only; `CompactModel` and `Design ↔ CompactModel` are in core (00 §2) so the loss list is computed where the Design is understood.

## 8. Testing decisions (seam S4)

- **Fixture corpus** `docs/spec/fixtures/<format_version>/<name>/` (09 §2), generated from code by `cargo run -p knotwork-format --example gen_fixtures`. In `1.0.0/` (M0): `plait-2x3`, `plait-20x20`, `solomon-2x2`, `frame-8x8-n2`, `frame-5x7-breaks`, `l-shape-6x6-n2`, `masked-L-6x6`, `mirror-4x4`, `open-border-4x4`, `flip-one-crossing`, `random-seed-42-12x8`, `free-triangle-trefoil` (free), `with-presets-inline`, `with-terminations-pair`, plus `unknown-fields` (an `x_` key at every level and an unknown `kind`), `unknown-source-kind` (unbuildable Design) and `newer-minor` (stamped 1.9.0). In `1.1.0/` (format 1.1, M3-02/M3-03/M3-13): `annulus-1x3-trefoil`, `annulus-1.5x3-borromean`, `triangle-4`, `hex-2`, `tilted-4x4`, `torus-4x4`; `border-straight-12u` (border) is added with its Source kind (M3-04). Each fixture directory holds `fixture.knot` (Pretty), `fixture.canonical.json`, `fixture.expect.json` (S1 summary) and, for Grids, `fixture.compact.txt`; `.tikz`/`.ascii` arrive with the exporters.
- **Round trip**: for every fixture `write(parse(f), Pretty) == f` bytewise and `write(parse(f), Canonical) == f.canonical.json`; unknown fields survive; `parse` is pure (same bytes → same `Document`).
- **Schema**: `validate_against_schema` passes on every fixture and on every `write` output of property-generated Documents; a negative corpus (odd-parity Break, oversize grid, bad unit) fails with the expected `path`.
- **Compact code**: every Grid fixture encodes to its `.compact.txt` and decodes to an equal `CompactModel`; `proptest` over random grids 1..64 × 1..64 with random Breaks/masks/flags round-trips; every single-character substitution of each fixture code is rejected (checksum or structure); hyphenated/lowercase variants decode.
- **Embedding**: with 03-render, render the fixture Scenes to SVG and PNG, inject, extract, and assert Document equality and `geometry == Same`; mutate one `d` attribute and assert `Changed`; strip `<metadata>` and assert the comment carrier is used; strip the comment and assert the element is used; corrupt one and assert the other wins with no conflict notice; run the SVG through `usvg` to confirm the carriers are ignored by renderers.
- **Migration**: synthetic `docs/spec/fixtures/0.9.0/*` with deliberately unmappable fields → migrate → equals the 1.0.0 fixture plus `_migration_notes`; a second migration pass is a no-op.
- **Importers (golden)**: a celtic-knot-maker URL captured from the live demo with its screenshot-verified knot; the `celtic_knots.tex` frame example; the README ASCII spec; a KNOTS Zoo string from the Knot repo README; a ClanBadge 3×3 block; a Knotter 0.9.6 file. Each asserts the Document and the exact `ImportReport`.
- **Exporters**: TikZ/ASCII output of every Grid fixture re-imports to an equal Grid Source (minus reported losses).
- **Determinism**: the same fixture must produce the same canonical bytes across platforms. For the native CI comparison, see 09 §5.

## 9. Out of scope

File and folder I/O, clipboard, dialogs (06); UI (07); geometry and rendering (02, 03); the meaning of Material/Profile/fabrication fields and the validation rules (04); `CompactModel` derivation and the strand-fingerprint matching rule (01); QR rendering (`knotwork_platform::qr_svg`, 06 §6.8; 03 §5 note); SVG-paths-to-Free-graph and image import (M5+); CRDT or any collaborative format (FR-96, W); server storage formats (FR-94); RON/TOML alternatives (D1 closed).

## 10. Open questions

1. **Breaks as triples vs run-length string.** Proposed default: triples (§4). Revisit only if a 1000×1000 dense grid proves too slow to parse in the browser.
2. **Unknown-field policy.** Proposed: preserve in place via flatten, `x_` prefix reserved, `Unknown` variants for tagged unions (§4). Alternative rejected: a top-level `_ext` map (moves third-party keys).
3. **Timestamps by default.** Proposed: **off** (`created`/`modified` written only when the user enables "record dates" in settings), because privacy is the default (NFR-02) and timestamps break `write(parse(x)) == x`. The platform may keep dates in its recent-files store instead.
4. **Compact-code check digits.** Proposed: CRC-32 low 10 bits (§6.3). M0 measurement: 2 of 17 546 single-character substitutions in the fixture corpus escape (both in the 263-character `plait-20x20` code; none in codes < 100 characters) — an argument for the alternative. Alternative: ISO 7064 MOD 1021-32-style two-character check guaranteeing single-error and adjacent-transposition detection; adopt before 1.0 if a reviewer confirms the arithmetic.
5. **Compact-code alphabet.** Proposed: Crockford base32 (§6.3). Alternative: celtic-knot-maker's `a..z_` for direct compatibility — rejected because our header and checksum differ anyway and lowercase loses QR alphanumeric mode.
6. **Maximum Document size.** Proposed: 16 MiB parse limit, 4 MiB embed cap. Raise if free-graph relaxation data (02) needs more.
7. **Deflate on by default.** Proposed: yes for both carriers; `readable_metadata` opt-in puts plain JSON in the `<metadata>` element.
8. ~~**Polar/border field names** are provisional until 01-core lands.~~ Reconciled with 01 §4 on 2026-10-25 (§4 "Other Source kinds"); the reserved kinds become normative when their constructors land.
9. **Fabrication `specs` keyed by Purpose** (settings survive switching Purpose) vs a single active spec. Proposed: keyed map.
10. **Preset snapshot policy**: always inline referenced presets (proposed) vs only when the preset is not bundled. Inline always costs a few KB and guarantees story 21.
