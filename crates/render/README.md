# knotwork-render

The renderer of [Knotwork](https://github.com/sagikazarmark/knotwork), an open-source
toolkit for designing, rendering, analysing and fabricating Celtic knotwork. It
draws a **Scene** (from `knotwork-geom`) in a **View** — **Finished**, **Skeleton**
(Centrelines only), **Construction sheet** (Dots, Breaks and bands) or **X-ray**
(under Passes visible) — with the **Style**'s colouring, palette and outline, as an
SVG in millimetres, as a display list an editor maps to DOM elements, or as a PNG.
Painted Scenes are drawn with the halo technique (all Ribbons, then every over
segment redrawn on a background-coloured halo); True Scenes as trimmed bodies.

## Place in the pipeline

```text
Source ──▶ Scaffold ──▶ Knot ──▶ Scene ──▶ Artifact (SVG, PNG)
       knotwork-core           knotwork-geom      knotwork-render
```

One builder, `display_list`, resolves the View, draw mode, colours and draw order
into a flat list of already-formatted paths; `write_svg` serialises it and an
editor renders the same items, so both share every coordinate byte. Output is
deterministic: absolute coordinates at 3 decimals, no `transform`, stable ids
(`strand-N`, `crossing-N`), layers in a fixed order, the root start tag on its own
line so `knotwork-format` can embed the Document after it.

## Quick start

```rust
use knotwork_core::{Design, GridSource};
use knotwork_geom::{layout, LayoutOptions, Purpose, Style};
use knotwork_render::{display_list, to_svg, write_svg, SvgOptions, UnderGap, View};

let design = Design::grid(GridSource::new(2, 3));
let knot = design.weave().unwrap();
let style = Style::default();
let scene = layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default()).unwrap();

// A finished SVG, 1 user unit = 1 mm, with stable ids for styling and hit-testing.
let opts = SvgOptions::default();
let svg = to_svg(&scene, &View::finished(), &style, &opts).unwrap();
assert!(svg.contains(r#"id="crossing-6""#));

// The editor path: the display list that `to_svg` serialises.
let view = View::skeleton(UnderGap::None); // one continuous path per Strand
let list = display_list(&scene, &view, &style, &opts).unwrap();
assert_eq!(write_svg(&list, &opts), to_svg(&scene, &view, &style, &opts).unwrap());
```

With the `raster` feature, `to_png(&scene, &view, &style, &opts, &RasterOptions { dpi:
300.0, ..Default::default() })` rasterises the crate's own SVG with `resvg` (pixel
identical across platforms; `pHYs` carries the DPI) and `svg_to_png` rasterises any
SVG string. `hit_test` maps a point to a Strand, Crossing or Pivot;
`check_contrast` reports colour pairs below a WCAG ratio; `crop_marks`,
`registration_marks`, `scale_bar` and `stroke_text` are the print helpers
`knotwork-fab` composes.

## Features

| feature | default | what |
|---|---|---|
| `std` | yes | standard library; without it the crate is `no_std + alloc` |
| `raster` | no | PNG output through `resvg` (`to_png`, `svg_to_png`, `png_size`); implies `std` |

## Specification

[`docs/spec/03-render.md`](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/03-render.md);
terms from [`CONTEXT.md`](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md).

## License

MIT OR Apache-2.0
