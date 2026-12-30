# knotwork-cli

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Generate, analyse, render and share Celtic knotwork from the command line.**

The `knotwork` command uses the same [Knotwork](https://github.com/sagikazarmark/knotwork) libraries as
Studio for topology, geometry, rendering, validation and file conversion.

[Command-line reference](https://github.com/sagikazarmark/knotwork/blob/main/docs/reference/cli.md) · [Specification](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/06-platform-cli.md)

## Quick start

With Rust 1.92 or newer, install from the repository root:

```bash
cargo install --locked --path crates/cli
```

Or run it directly from the checkout with Nix:

```bash
nix run .#knotwork -- --help
```

Generate a reproducible grid, inspect its weave and export the result:

```bash
knotwork random --seed 42 --grid 12x8 -o r.knot     # a reproducible random Grid Design
knotwork analyze r.knot                             # Strands, Crossings, Regions, Validity
knotwork render r.knot -o r.svg                     # finished SVG in mm, Document embedded
knotwork render r.knot --format pdf --size 600mm --tile -o poster.pdf
knotwork compact encode r.knot --url                # https://studio.knotwork.cc/#k=K10C08…
```

Open `r.svg` in a browser to see the finished design. Print `poster.pdf` at
100% to assemble the tiles at their intended size.

## Examples

```bash
knotwork render r.knot --format png --size 512px -o preview.png
knotwork render r.knot --view skeleton --under-gap none -o paths.svg
knotwork random --seed 42 --grid 12x8 --density 0.3 -o - | knotwork render - --format png -o - > r.png
knotwork analyze r.knot --json
knotwork compact decode K10203000093 -o plait.knot
knotwork schema document > knot.schema.json
```

For imports, see the [command-line reference](https://github.com/sagikazarmark/knotwork/blob/main/docs/reference/cli.md).

## Commands

Use `knotwork --help` for the command list and `knotwork render --help` for formats,
purposes and sizing. For example:

- Generate a Grid with `random`, fill an outline with `fill` or fit a Border with `fit`.
- Use `render` for drawings, print sheets, stencil previews, DXF, charts and
  solid models (STL, 3MF and OBJ; GLB is unavailable).
- Run `batch` for multiple sizes, `nest` for a sheet layout or `watch` to
  re-render on save.
- Make a worksheet with `worksheet` or build a collection with `pack`.
- Print the code and bundled typeface notices with `licences`.

`knotwork check` exits 2 when the Validation report has errors (or warnings with
`--strict`) and prints the `knot-report` document with `--json`.

Global flags, accepted before or after the subcommand: `--json`, `-q/--quiet`,
`-v/--verbose` (repeatable), `--color auto|always|never` (honours `NO_COLOR`),
`--presets-dir DIR` (or `KNOTWORK_PRESETS`), `--help`, `--version` (crate versions,
supported Document format range and the PRNG, `chacha8`).

**Inputs** are a `.knot` file (older format versions are migrated), an SVG or
PNG with an embedded Document, `-` for stdin, `compact:<CODE>`, or a share link
`…#k=<CODE>`. **Outputs** are a path (written atomically) or `-`; without `-o`
output goes to stdout. Binary output (png, pdf) is refused on a terminal unless
`--force-tty`.

**Sizes** are physical and always carry a unit: `--size 89mm` fits the Design's
longest side (Grid: `max(cols, rows) × cell`; Free graph: the vertex bounding
box) to 89 mm, `--size 89x60mm` fits inside the box, `--size 512px` is pixels at
`--dpi` (png only). `--cell 12` sets the cell pitch instead. A unitless size is a
usage error; cell counts go through `knotwork random --grid CxR`.

**Embedding.** svg and png outputs embed the Document by default
(`--no-embed` for minimal files), so `knotwork convert out.svg back.knot` recovers it.

## Exit codes and JSON

| exit | meaning |
|---|---|
| 0 | success (warnings allowed) |
| 1 | usage: unknown flag, bad value, unitless `--size`, binary output to a terminal |
| 2 | validation: export blocked by the Validation report (use `--force`), compact encode of a non-Grid Design |
| 3 | I/O or input: file not found, unreadable Document, nothing embedded, bad code or URL |
| 4 | internal: panic, or a Purpose/format not available in this build |

Human messages go to stderr. With `--json`, stdout carries exactly one envelope:

```jsonc
{ "schema": "knot.analyze/1",
  "tool": { "name": "knotwork", "version": "…", "core": "…", "prng": "chacha8" },
  "ok": true, "exit": 0, "forced": false, "body": { … } }
// on failure
{ "schema": "knot.error/1", "tool": { … }, "ok": false, "exit": 3,
  "error": { "code": "input_not_found", "message": "…", "details": { … } } }
```

`analyze` bodies are `{ design: { kind, cols, rows, breaks, masks, border },
knot: { strands, open_strands, crossings, regions, shadow_components, validity,
gcd, parity_ok, euler_ok, strand_list } }`. `gcd` is the Plait prediction
`{ cols, rows, gcd, predicted_strands, matches }` (null unless the Grid has no
Breaks, Masks, half rows or open border). `parity_ok` checks
`#strands ≡ gcd(cols, rows) + #breaks (mod 2)` on Grids whose Breaks are all edge
deletions (null otherwise); `euler_ok` checks `regions = crossings + 1 + shadow
components` for closed Knots. Each `strand_list` entry has `id`, `crossings`
(distinct), `passes`, `closed`, `route_steps`, `length_cells` (route steps ×
½√2 on a Grid: the polyline through the crossing sites, in cells) and
`length_mm` (the Centreline in a Screen layout).

## Determinism

`knotwork random --seed 42 --grid 12x8 --density 0.3 -o -` is byte-identical on every
platform (SHA-256 `a0cd9e319dee1490c9e099785a0e4dbbded3caf9bd7605b813afe5d2436cca19`,
asserted in `tests/cli.rs` and compared across the CI matrix); without `--seed`
a seed is drawn from OS entropy and echoed as `seed: N` on stderr. Renders contain
no timestamps.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
