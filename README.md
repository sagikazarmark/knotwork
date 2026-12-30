# <img src="logo.svg" width="42" height="42" align="center" alt=""> Knotwork

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/knotwork/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/knotwork/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/knotwork/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/knotwork)
[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](Cargo.toml)

**Design Celtic knotwork for paper, wood, leather and cloth.**

Turn a crossing with a click. Knotwork Studio follows each strand through the
weave, draws the over-and-under gaps and makes a pattern you can print at actual
size. Your work stays in your browser. You don't need an account.

Knotwork is preparing its first public web release. You can already
[run Studio locally](#quick-start) or use the Rust libraries from a checkout.

[Open Knotwork Studio](https://studio.knotwork.cc/) · [Examples](#examples) · [First knot tutorial](docs/first-knot.md) · [Documentation](#documentation)

[![Tidepool open in Knotwork Studio, with six coloured strands and the ribbon width, gap and palette controls visible](site/images/studio.png)](https://studio.knotwork.cc/#example=tidepool)

## Features

- 🪢 **Edit the weave** — Turn crossings, join strands and repeat a motif around a border.
- 🎨 **Style each strand** — Change ribbon widths, colours, outlines and gaps, then export SVG or PNG.
- 📐 **Print at actual size** — Set the artwork size in millimetres and tile large patterns across several sheets.
- ✂️ **Make a stencil** — Choose a material and tool, inspect narrow bridges and loose islands, then preview a correction before exporting SVG or DXF.
- 🔗 **Share a pattern** — Send a Compact link or QR code for compatible grids. Save a `.knot` file to keep the full design, style and settings.
- 🦀 **Automate exports** — Generate, analyse and render designs with the command-line tool or Rust libraries.

## Crates

The crates.io names are reserved. Use [local path dependencies](DEVELOPMENT.md#quick-start-library)
until the first release.

| Crate | Description | Version | Documentation |
|---|---|---|---|
| [`knotwork-core`](crates/core/) | Build a design and trace its strands and crossings | *Unreleased* | [Quick start](crates/core/README.md#quick-start) |
| [`knotwork-geom`](crates/geom/) | Lay out ribbons, gaps and cut paths in millimetres | *Unreleased* | [Quick start](crates/geom/README.md#quick-start) |
| [`knotwork-render`](crates/render/) | Draw a scene as SVG, a display list or a raster image | *Unreleased* | [Quick start](crates/render/README.md#quick-start) |
| [`knotwork-fab`](crates/fab/) | Check material limits and export print sheets, cut files or solids | *Unreleased* | [Quick start](crates/fab/README.md#quick-start) |
| [`knotwork-format`](crates/format/) | Read and write `.knot` files, share codes and pattern packs | *Unreleased* | [Quick start](crates/format/README.md#quick-start) |
| [`knotwork-fonts`](crates/fonts/) | Supply the typeface and licence for worksheet PDFs | *Unreleased* | [Quick start](crates/fonts/README.md#quick-start) |
| [`knotwork-presets`](crates/presets/) | Convert saved presets to validated fabrication settings | *Unreleased* | [Quick start](crates/presets/README.md#quick-start) |
| [`knotwork-cli`](crates/cli/) | Install the `knotwork` command | *Unreleased* | [Quick start](crates/cli/README.md#quick-start) |

## Quick start

### In the browser

1. [Open Tidepool](https://studio.knotwork.cc/#example=tidepool). To run Studio
   locally, use [devenv](https://devenv.sh/) from the repository root:

   ```bash
   devenv up studio:serve
   ```

   Open the URL printed by the server and choose **Open…** to load
   [`site/patterns/tidepool.knot`](site/patterns/tidepool.knot).
2. Choose **Style** and move **Width**. Watch the white space change between
   the six loops. **Undo** takes you back to the original.
3. Choose **Export → Print** to preview the pattern on paper. Download the PDF
   and print at **100%**. The scale bar should measure 100 mm.

[Make your first knot from scratch](docs/first-knot.md) · [Sample PDF](site/first-knot.pdf)

[![Print proof showing an 80 mm square design on one A4 sheet with a 100 mm scale bar](site/images/print.png)](docs/first-knot.md#3-fit-the-artwork)

### From the command line

With Rust 1.92 or newer, run this from the repository root:

```bash
cargo run --locked -p knotwork-cli -- render site/patterns/tidepool.knot -o tidepool.svg
```

Open `tidepool.svg` in a browser to see the six-loop medallion. The SVG also
contains the editable document. See the [CLI guide](crates/cli/README.md)
to install `knotwork` and render other formats.

## Examples

### Five editable patterns

Each picture opens a fresh copy. To work from a file instead, download the
`.knot` document and choose **Open…** in Knotwork Studio. All five patterns are CC0.

| [![Blue and gold rosette](site/patterns/tidepool.svg)](https://studio.knotwork.cc/#example=tidepool) | [![Copper trefoil and gold ring](site/patterns/seal.svg)](https://studio.knotwork.cc/#example=seal) |
|:---|:---|
| **Tidepool** · A six-fold medallion. Trace one strand around the centre. [Edit](https://studio.knotwork.cc/#example=tidepool) · [File](site/patterns/tidepool.knot) | **Copper seal** · Two loops for a stamp. Try heavier outlines. [Edit](https://studio.knotwork.cc/#example=seal) · [File](site/patterns/seal.knot) |
| [![Square frame with space for a name](site/patterns/frame.svg)](https://studio.knotwork.cc/#example=frame) | [![Blue square plait](site/patterns/tile.svg)](https://studio.knotwork.cc/#example=tile) |
| **Bookplate** · A woven frame with a blank centre for initials. [Edit](https://studio.knotwork.cc/#example=frame) · [File](site/patterns/frame.knot) | **Porcelain** · Nine loops in shades of blue. Recolour them to match a tile. [Edit](https://studio.knotwork.cc/#example=tile) · [File](site/patterns/tile.knot) |

[![Vine border, a green and ochre braid for a long narrow workpiece](site/patterns/vine.svg)](https://studio.knotwork.cc/#example=vine)

**Vine border** · Fit the braid to a box lid or bookmark, then print a transfer
sheet. [Edit](https://studio.knotwork.cc/#example=vine) · [File](site/patterns/vine.knot)

## Documentation

| I want to… | Start here |
|---|---|
| Learn the editor | [Studio](apps/studio/README.md) · [First knot](docs/first-knot.md) · [Editor help](https://studio.knotwork.cc/help) · [Glossary](CONTEXT.md) |
| Share a collection of designs | [Pattern packs](docs/reference/packs.md) |
| Automate a batch of exports | [Command-line reference](docs/reference/cli.md) |
| Read a saved design | [File format](docs/reference/format.md) |
| Render a knot in Rust | [Library example](DEVELOPMENT.md#quick-start-library) |
| Run a private render or sharing service | [Optional server](apps/server/README.md) |
| Check what's available | [Feature status](docs/feature-status.md) |

## Feature flags

The five libraries below enable `std` by default. With `default-features = false`,
each supports `no_std` with `alloc`. Select features on the crate that provides
the operation you need:

| Crate | Enabled by default | Optional |
|---|---|---|
| [`knotwork-core`](crates/core/README.md#feature-flags) | `std` | `serde` |
| [`knotwork-geom`](crates/geom/README.md#feature-flags) | `std` | `serde`, `layout-profile` |
| [`knotwork-render`](crates/render/README.md#feature-flags) | `std` | `raster`, `anim` |
| [`knotwork-fab`](crates/fab/README.md#feature-flags) | `std`, `pdf`, `dxf`, `mesh`, `png` | `raster`, `serde` |
| [`knotwork-format`](crates/format/README.md#feature-flags) | `std`, `embed`, `import`, `archive` | `schemars` |

For example, `knotwork-render/raster` draws PNG images, while
`knotwork-fab/png` writes CNC heightmaps. `knotwork-render/anim` enables
`raster` and `std` for GIF and APNG output.

## Keep your work

Wait for **Offline ready** in Settings before disconnecting. Use **Save** or
**Download** to keep an editable file. Recovery copies belong to this browser
on this device; clearing site data can erase them.

## Limitations

- The editor and its worksheets are available in English only.
- Edits to large designs can take several seconds.
- Machine profiles still need workshop testing. Check a sample on your own
  material before cutting a full pattern.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
