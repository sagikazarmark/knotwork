# knotwork-render

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Render Celtic knotwork as SVG, an editor display list or a raster image.**

Part of [Knotwork](https://github.com/sagikazarmark/knotwork). Draw a scene
from `knotwork-geom` as a finished design, a skeleton of strand centrelines,
a construction sheet or an X-ray view that reveals the underpasses.

## Quick start

Until the first release, clone `knotwork` beside your Rust project and add
these path dependencies to your project's `Cargo.toml`:

```toml
[dependencies]
knotwork-core = { path = "../knotwork/crates/core" }
knotwork-geom = { path = "../knotwork/crates/geom" }
knotwork-render = { path = "../knotwork/crates/render" }
```

In `src/main.rs`, draw a 2 × 3 plait and compare the two ways to render its skeleton:

```rust
use knotwork_core::{Design, GridSource};
use knotwork_geom::{layout, LayoutOptions, Purpose, Style};
use knotwork_render::{display_list, to_svg, write_svg, SvgOptions, UnderGap, View};

fn main() -> Result<(), knotwork_render::Error> {
    let design = Design::grid(GridSource::new(2, 3));
    let knot = design.weave().expect("valid 2 × 3 plait");
    let style = Style::default();
    let scene = layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default())
        .expect("default screen layout");
    let opts = SvgOptions::default();
    let svg = to_svg(&scene, &View::finished(), &style, &opts)?;
    assert!(svg.contains(r#"id="crossing-6""#));
    println!("{svg}");

    // One continuous path per strand.
    let view = View::skeleton(UnderGap::None);
    let list = display_list(&scene, &view, &style, &opts)?;
    assert_eq!(write_svg(&list, &opts), to_svg(&scene, &view, &style, &opts)?);
    Ok(())
}
```

Run `cargo run > plait.svg` and open the file in a browser. You'll see a single
strand with seven crossings. One SVG user unit represents one millimetre.

## Examples

From the Knotwork repository root, render several designs as both SVG and PNG
in the `knotwork` subdirectory of your system's temporary directory:

```bash
cargo run --locked -p knotwork-render --features raster --example render
```

## Documentation

- [Rendering example](https://github.com/sagikazarmark/knotwork/blob/main/crates/render/examples/render.rs)
- [Rendering specification](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/03-render.md)
- [Glossary](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md)

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `std` | ✅ | Enable standard library support in the renderer and its dependencies |
| `raster` | | Rasterize SVG and write PNG images through `resvg`; enables `std` |
| `anim` | | Generate animation frames and encode GIF or APNG; enables `raster` |

With default features disabled, SVG and display lists work with `no_std` and `alloc`.

## Place in the pipeline

`display_list` resolves the view, draw mode, colours and draw order into
formatted paths. `write_svg` serialises the same paths an editor displays.
Painted scenes redraw each overpass on a background-coloured halo. True
scenes use trimmed ribbon bodies.

SVG output uses absolute coordinates at three decimals, no `transform`, stable
IDs (`strand-N`, `crossing-N`) and a fixed layer order. The root start tag
occupies its own line so `knotwork-format` can embed the document after it.

With the `raster` feature, `to_png(&scene, &view, &style, &opts, &RasterOptions { dpi:
300.0, ..Default::default() })` rasterises the crate's own SVG with `resvg` (pixel
identical across platforms; `pHYs` carries the DPI) and `svg_to_png` rasterises any
SVG string. `hit_test` maps a point to a Strand, Crossing or Pivot;
`check_contrast` reports colour pairs below a WCAG ratio; `crop_marks`,
`registration_marks`, `scale_bar` and `stroke_text` are the print helpers
`knotwork-fab` composes.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
