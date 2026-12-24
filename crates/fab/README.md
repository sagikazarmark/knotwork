# knotwork-fab

Fabrication for [Knotwork](https://github.com/sagikazarmark/knotwork), an open-source
toolkit for designing, rendering, analysing and fabricating Celtic knotwork. A
declared **Purpose** (Screen, Print, Transfer sheet, Cut stencil, Laser, Plotter,
CNC, Solid, Chart), a **Profile** (the conventions of a machine or program) and a
**Material** (physical limits) turn a **Scene** into an **Artifact** — bytes plus the
**Validation report** they were checked with. Validation reports, never silently
rescales: an export blocked by errors says why and offers fixes, and `force`
writes it anyway.

## Place in the pipeline

```text
Source ──▶ Scaffold ──▶ Knot ──▶ Scene ──▶ Artifact + Validation report
       knotwork-core           knotwork-geom      knotwork-fab (via knotwork-render)
```

knotwork-fab depends on `knotwork-geom` and `knotwork-render` only — never on `knotwork-format` —
so embedding a Document in an Artifact is the caller's job.

## Status (0.1)

The **Print** and **Transfer sheet** Purposes are implemented: true-scale PDF
through [`krilla`](https://crates.io/crates/krilla) (no fit-to-page, ever), poster
**Tiles** with a 10 mm overlap, crop marks, registration crosses, `row-col` and
`i / N` numbering with neighbour arrows, a page map, a 100 mm scale bar and the
"Print at 100 %" instruction in a single-stroke font, mirroring for iron-on
transfers, DeviceGray construction greys, stop-cut ticks, and the C05 (does not
fit) and T01 (transfer sheet has fills) checks of the Validation engine.

**Materials and Profiles**: the shipped presets (`shipped_materials`,
`shipped_profiles`, `shipped_beds`) — stencil and laser stock from the reviewed
stencil rules (`pet_190`: 0.19 mm, bridge ≥ 1.5 mm, feature ≥ 1.0 mm, both
*convention*), Solid and Chart Materials, and the LightBurn, Glowforge, xTool,
Cricut, Silhouette (SVG and DXF R13), Ponoko, Carbide Create, VCarve, Easel and
generic Profiles with their palettes, DXF layers, budgets, beds, forbidden
constructs and cutter limits. Every convention-grade number is `Graded` (V/S/C/U
plus "tested by"); `merge_material` applies user edits (an untested edit drops to
U) and `record_test` stores a calibration.

**Validation engine**: `check_registry` and `validate` run the 04 §6.9
checks whose inputs exist — Islands (C01) and Bridge widths (C02, S03) from
`knotwork-geom`'s stencil analysis, minimum feature (C03), free parts (C04), knife
waste pieces (S05), Material ↔ cutter gates (S06), Frame (S07), bed/mat/page fit
(C05), open and duplicate cut paths (C06, C07), stroke-as-geometry (C08), path and
node budgets (C09), units (C10), layer map (C11), pencil offset (C12),
scale-to-legal (S09), V-bit depth (N01), export and Validity notes (S12) — each
with a location, measured value, limit and fixes ordered "enlarge, don't thin".
`export` gates on errors unless `force`.

**DXF** (feature `dxf`): `laser_dxf` / `profile_dxf` write R13 flat
(`$ACADVER AC1012`, layer `0`) or 2000 layered (`AC1015`, `CUT`/`SCORE`/`ENGRAVE`/`REG`)
DXF in mm with LINE, ARC and LWPOLYLINE only (arcs from `knotwork_geom::to_arc_polyline`).

**Worksheets**: `worksheet` / `worksheet_set` print worksheets —
a dot grid at true pitch with Bain's construction steps pre-drawn to the level
(L1 dots, L2 diagonals, L3 the plait's bands plus half the Design's Breaks), header
and footer in one or two languages supplied by the caller (`WorksheetText`;
`EnglishText` built in), the 10 mm check bar, an answer-key page and a Dyslexia
preset; `worksheet_layout` returns the page model for previews and tests.
**Depth annotations and box wrap**: `PrintSpec::depth_annotations` prints
`d = 2.60 mm` (V-bit depth for the Ribbon Width) beside each Strand or Crossing on
Print and Transfer sheets; `PrintSpec::box_wrap` lays a Border around a box as a
net (lid with the sides folded out, fold lines dashed, cut lines solid) or as four
strips with corner marks.

**Solid**: `solid` sweeps a round, half-round, D, flat or
rounded-rectangle section along every Strand's lifted Centreline (`knotwork_geom::lift`)
on a flat or cylinder surface — a ring keeps its inner diameter exactly and its seam
closes — fused at the Crossings into one closed, outward mesh (`manifold_check`);
C13/C03/M01 printability with the weight; 3MF (`unit="millimeter"`, the Document
embedded), binary STL, OBJ and a Blender curve script (feature `mesh`).

**CNC**: `cnc_layers` gives the closed ribbon outlines (`OUTLINE`),
V-carve centrelines stopped short of every under-crossing (`VCARVE`) and, with an
`InlaySpec`, a pocket and a mirrored plug inset by the glue gap (`INLAY_F`,
`INLAY_M`) as SVG (`cnc_svg`) or DXF 2000 (`cnc_dxf`); `depth_table` lists
`w / (2·tan(θ/2))` per bit; `heightmap` rasterises a relief (over Passes higher, the
Gap at 0) for `heightmap_png` (16- or 8-bit, `pHYs`; feature `png`).

**Engrave shading and nesting**: `hatch` turns engrave polygons into
hatch or cross-hatch lines (`LaserSpec::shading`); `nest` packs parts on a sheet
(shelf or bottom-left, 0°/90°, spacing and margin) and `nest_layered` /
`sheet_svg` write one sheet.

Fabrication SVG for the Cut stencil, Laser and Plotter Purposes and
Chart are described in the crate docs.

## Quick start

```rust
use knotwork_core::{Design, GridSource};
use knotwork_geom::{layout, LayoutOptions, Purpose, Style};
use knotwork_fab::{print_pdf, validate_print, Labels, PrintSpec, TilingSpec};

let design = Design::grid(GridSource::new(40, 30));
let knot = design.weave().unwrap();
let style = Style::default(); // 10 mm cells: about 40 × 30 cm
let scene = layout(&knot, &design, &style, Purpose::Print, &LayoutOptions::default()).unwrap();

// On one A4 sheet it does not fit, and the report says so (C05) instead of shrinking it.
let report = validate_print(&scene, &style, &PrintSpec::default());
assert!(!report.ok());

// Tiled: a page map plus 3 × 2 A4 tiles at true scale.
let spec = PrintSpec { tiling: TilingSpec::on(), ..PrintSpec::default() };
let pdf = print_pdf(&scene, &style, &spec, &Labels::default()).unwrap();
assert_eq!(pdf.pages, Some(7));
assert!(pdf.bytes.starts_with(b"%PDF"));
```

`transfer_pdf` draws a Transfer sheet: Ribbon edges and/or Centrelines at a fixed
line weight (0.25, 0.35 or 0.5 mm), no fills, optional stop-cut ticks. Edge lines
need a True-geometry Scene (`LayoutOptions { mode: Some(GeometryMode::True), .. }`).
Without the `pdf` feature everything but the PDF writer remains: paper presets
(`shipped_papers`), `tile`, `plan_print`, `page_marks` and the validators.

## Features

| feature | default | what |
|---|---|---|
| `std` | yes | standard library |
| `pdf` | yes | `print_pdf` and `transfer_pdf` through `krilla`; implies `std` |
| `dxf` | yes | the DXF writer (R13 flat, 2000 layered; laser, stencil, CNC) |
| `mesh` | yes | 3MF, STL, OBJ and the Blender script for Solids |
| `png` | yes | the CNC heightmap PNG writer (`miniz_oxide`) |
| `serde` | no | `Serialize`/`Deserialize` for the Validation report, `Paper`, `Format` and `Purpose` |

Without default features the paper presets, tiling, page planning and validation
are `no_std + alloc`.

## Specification

[`docs/spec/04-fab.md`](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/04-fab.md);
terms from [`CONTEXT.md`](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md).

## License

MIT OR Apache-2.0
