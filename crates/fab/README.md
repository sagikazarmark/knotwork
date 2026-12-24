# knotwork-fab

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Check knotwork against material and machine limits, then export print sheets, cut paths, charts or 3D models.**

Part of [Knotwork](https://github.com/sagikazarmark/knotwork). If a design
doesn't fit, validation tells you why and suggests fixes. The print writer
keeps your chosen scale.

## Quick start

Until the first release, clone `knotwork` beside your Rust project and add
these path dependencies to your project's `Cargo.toml`. This example uses the
default `pdf` feature.

```toml
[dependencies]
knotwork-core = { path = "../knotwork/crates/core" }
knotwork-fab = { path = "../knotwork/crates/fab" }
knotwork-geom = { path = "../knotwork/crates/geom" }
```

In `src/main.rs`, lay out a 40 × 30 grid at the default 10 mm cell pitch:

```rust
use knotwork_core::{Design, GridSource};
use knotwork_fab::{print_pdf, validate_print, Labels, PrintSpec, TilingSpec};
use knotwork_geom::{layout, LayoutOptions, Purpose, Style};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let design = Design::grid(GridSource::new(40, 30));
    let knot = design.weave()?;
    let style = Style::default();
    let scene = layout(&knot, &design, &style, Purpose::Print, &LayoutOptions::default())?;

    // The full-size design doesn't fit on one A4 sheet.
    let report = validate_print(&scene, &style, &PrintSpec::default());
    assert!(!report.ok());

    let spec = PrintSpec { tiling: TilingSpec::on(), ..PrintSpec::default() };
    let pdf = print_pdf(&scene, &style, &spec, &Labels::default())?;
    assert_eq!(pdf.pages, Some(7));
    assert!(pdf.bytes.starts_with(b"%PDF"));
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, pdf.bytes)?;
    }
    Ok(())
}
```

Run `cargo run -- poster.pdf`. The first page is a map, followed by six A4
tiles in three columns and two rows. Print at 100% and check the scale bar.

## Examples

From the Knotwork repository root, generate sample print and transfer sheets
in the `knotwork` subdirectory of your system's temporary directory:

```bash
cargo run --locked -p knotwork-fab --example print
```

## Documentation

- [Print and transfer example](https://github.com/sagikazarmark/knotwork/blob/main/crates/fab/examples/print.rs)
- [Fabrication specification](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/04-fab.md)
- [Glossary](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md)

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `std` | ✅ | Enable standard library support across the rendering pipeline |
| `pdf` | ✅ | Write print and transfer sheets, worksheets and charts through `krilla`; enables `std` |
| `dxf` | ✅ | Write flat R13 or layered 2000 DXF for lasers, stencils and CNC; enables `std` |
| `mesh` | ✅ | Write 3MF, STL, OBJ and Blender scripts |
| `png` | ✅ | Encode CNC heightmaps as greyscale PNG images |
| `raster` | | Produce 1-bit thermal-transfer PNGs; enables `std` and `knotwork-render/raster` |
| `serde` | | Serialize and deserialize validation reports, paper, format and purpose types |

With default features disabled, paper presets, tiling, page planning, mesh
construction and validation work with `no_std` and `alloc`.

## Place in the pipeline

```text
Source ──▶ Scaffold ──▶ Knot ──▶ Scene ──▶ Artifact + Validation report
       knotwork-core           knotwork-geom      knotwork-fab (via knotwork-render)
```

Choose a `Purpose`, a `Profile` for the target machine or program and a
`Material` for its physical limits. `export` checks the scene and returns an
`Artifact` with the bytes and validation report. Errors block export unless
you set `force`. The caller supplies any embedded document bytes;
`knotwork-format` is not a runtime dependency.

## Fabrication options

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

`transfer_pdf` draws a Transfer sheet: Ribbon edges and/or Centrelines at a fixed
line weight (0.25, 0.35 or 0.5 mm), no fills, optional stop-cut ticks. Edge lines
need a True-geometry Scene (`LayoutOptions { mode: Some(GeometryMode::True), .. }`).
Without the `pdf` feature everything but the PDF writer remains: paper presets
(`shipped_papers`), `tile`, `plan_print`, `page_marks` and the validators.

## Limitations

Validation checks the supplied limits. Test the chosen profile on a sample
of your material before cutting. CNC exports are inputs for CAM software,
not machine G-code.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
