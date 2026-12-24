# knotwork-geom

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Turn a woven knot into ribbon outlines, centrelines and cut paths in millimetres.**

Part of [Knotwork](https://github.com/sagikazarmark/knotwork). Combine a knot
from `knotwork-core` with a style and an output purpose. The resulting `Scene`
contains the curves, cusps, crossing gaps and regions used by `knotwork-render`
and `knotwork-fab`.

## Quick start

Until the first release, clone `knotwork` beside your Rust project and add
these path dependencies to your project's `Cargo.toml`:

```toml
[dependencies]
knotwork-core = { path = "../knotwork/crates/core" }
knotwork-geom = { path = "../knotwork/crates/geom" }
```

In `src/main.rs`, compare the screen and cut geometry for a 2 × 3 plait:

```rust
use knotwork_core::{Design, GridSource};
use knotwork_geom::{layout, GeometryMode, LayoutOptions, Purpose, Quantity, Role, Style};

fn main() -> Result<(), knotwork_geom::Error> {
    let design = Design::grid(GridSource::new(2, 3));
    let knot = design.weave().expect("valid 2 × 3 plait");
    let style = Style { width: Quantity::cell(0.25), ..Style::default() };
    let scene = layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default())?;
    assert_eq!(scene.mode, GeometryMode::Painted);
    assert_eq!(scene.crossings.len(), 7);
    assert_eq!(scene.width_mm, 2.5);
    assert!(scene.warnings.is_empty());
    let centrelines = scene.items.iter().filter(|i| i.role == Role::Centreline).count();
    assert_eq!(centrelines, 1);
    println!("Ribbon width: {} mm", scene.width_mm);

    let opts = LayoutOptions { mode: Some(GeometryMode::True), ..LayoutOptions::default() };
    let cut = layout(&knot, &design, &style, Purpose::Screen, &opts)?;
    assert!(cut.items.iter().any(|i| i.role == Role::RibbonBody));
    Ok(())
}
```

Run `cargo run`. It prints `Ribbon width: 2.5 mm`, a quarter of the default
10 mm cell pitch, and checks that the second layout contains closed ribbon bodies.

## Documentation

- [Geometry specification](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/02-geom.md)
- [Glossary](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md)

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `std` | ✅ | Enable standard library support in `knotwork-core` and `kurbo` |
| `layout-profile` | | Collect layout timing diagnostics; enables `std` |
| `serde` | | Serialize scenes and serialize or deserialize styles; enables `knotwork-core/serde` and `kurbo/serde` |

Disable default features for `no_std` with `alloc`.

## Place in the pipeline

`mode_for` chooses the geometry for your purpose and style. Override it with
`LayoutOptions::mode` when you need to inspect a different representation.

- `GeometryMode::Painted` keeps ribbons whole for opaque screen or print
  output. A renderer redraws overpasses with a background-coloured halo.
- `GeometryMode::True` trims each underpass at the gap and emits closed polygons
  for cutters, transparency and region fills.

Curve families include Tangent Bézier after Kaplan & Cohen and Bain's Arc-line.
Quantities carry units — `Quantity::mm`, `Quantity::inches`, `Quantity::cell` (a ratio
of the cell pitch), `Quantity::width` (a ratio of the Width), `Quantity::stitches` —
and resolve to millimetres through `resolve` and a `UnitContext`. The Scene and
everything downstream is always in mm. `LayoutBuilder` produces the same Scene in
budgeted steps for interactive editors; `scene_fingerprint` hashes it after the
3-decimal rounding every golden uses.

### Explicit Screen detail

`LayoutOptions::detail` defaults to `ScreenDetail::Full`, preserving ordinary
geometry and serialized Scene JSON. Editors may explicitly request `Painted`
for default-Style closed integer-row Grids with Breaks and no other extensions
(`ScreenDetail::supports_painted`). Only materialized `RibbonEdge` items are
omitted; internal Ribbon geometry, Crossing reaches, warnings, bounds and every
other Scene field retain their Full values. Unsupported requests fail.

`Scene::detail` records the contract. Full JSON omits the field; reduced JSON
includes it. The complete Painted representation supports Finished, Skeleton,
band-free Construction overlays and Tool metrics. True Views and physical
Artifacts need a fresh Full Scene. Renderer and fabrication entry points reject
incompatible use rather than substituting approximate geometry. This option is
independent of zoom, LOD and cooperative checkpoints.

### Segment-local reach reuse

Default Screen/Painted closed integer-row Grids prepare Crossing reaches from
bounded windows of original Centreline segments and retained segment-local
Ribbon sample addresses. Interpolation and offset refinement use local sums;
they do not subtract rounded whole-Strand arc origins. Smooth windows between
neighbouring Crossings are rebuilt and sampled in a canonical geometric direction
before computation. Absolute coordinates, sample kinds and all numerical
computation inputs remain exact key inputs. Original join/cull windows keep the
directional local calculation. Culled/unavailable samples and oversized windows use the original
global calculation. The three-generation, estimated 8 MiB cache bound is unchanged.
Sample-address metadata adds temporary per-Strand storage; it is not retained
in cache snapshots. Scheduling limits are described by `LayoutBuilder::step`.

A same-site full-field comparison found reversed paths, different endpoint
window lengths and independently rounded sample points/addresses. Reversing the
old payload cannot equate those inputs. Moreover, a single canonical over reach
with swapped before/after answers failed the old oracle by **0.00224 mm** because
flattened halo arc coordinates are direction-dependent. The cache therefore
retains **two independently computed over-direction pairs** from canonical
geometry. Caller orientation selects the pair; it never enters the shared key
or blindly swaps a payload. Fresh uncached layout computes only its requested
direction. Cold cache population pays for both directions (1,580 traces versus
794 in the measured 199×200 initial state); subsequent novel edits amortise it.

**Parity:** cached and fresh new-pipeline Scenes must be exactly equal. Compared
with `8e7d342`, localisation can change float bits: it is not a general promise
of byte-identical Scenes. The retained original reach implementation is selected
by a test-only builder flag. Differential tests require unchanged topology,
metadata, item/element order and types, and at most **1e-6 mm** displacement of
path control points and `over_s_mm` (one thousandth of the existing 1e-3 mm offset
tolerance). Eight 199×200 distinct browser-walk states were exactly Scene-equal;
raw reaches differed by at most **1.12e-10 mm**. Forty seeded 9×10 join/split states
had maximum Scene geometry difference **1.02e-11 mm**. Their 3-decimal fingerprints
agree; sampled OverSegment SVG geometry at nine decimals and its 300 dpi raster
are byte-identical. Existing golden snapshots and Painted/True raster tests pass
without updates. No serialized golden/Artifact byte changes were observed in
these checks; unrounded Scene float bytes can change as noted above.

Native diagnostic reproduction (one build job, no debug information):

```bash
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 cargo run --release -p knotwork-geom --features layout-profile --example edit_perf -- 199 200 18 paired browser-walk
```

This adds distinct Horizontal Breaks at `(6 + 2i, 3)`, not repeated centre edits.
Each state checks full fresh/cached Scene equality. Measured native profiled
medians were **438.5 ms fresh / 336.1 ms cached** over 18 edits; these are layout
times, not browser latency. First-six misses changed from exact-global baseline
`796,795,26,797,799,41`, through directional-local `794,9,20,784,9,20`, to
**`11,9,7,11,9,7`**. That bounded miss pattern continued through all 18 distinct
edits; cached times ranged **321.6–372.4 ms** (previous directional-local run:
321.8–449.0 ms). Retained estimate after 18 edits: **3,587,808 bytes**; one key
buffer growth per state. Local preparation is included in Crossing/layout time;
`key_ms` measures encoding after preparation. Timings are diagnostic,
not performance assertions; counters and parity are regression-tested.

### Resize scheduling diagnostics

`examples/resize_perf.rs` measures a two-axis resize sequence starting at 4×4,
retaining Horizontal/Vertical Breaks, then shrinking and restoring a column.
It reports Source/weave time separately from the geometry constructor, per-phase
step count/total/maximum, finish and retired Scene disposal. Every stepped Scene
is compared exactly with a fresh layout outside the timed event.

```bash
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 cargo run --release -p knotwork-geom --example resize_perf -- 199 200 200
# Same sequence with deformation or open-border run-offs:
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 cargo run --release -p knotwork-geom --example resize_perf -- 20 20 200 warp
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 cargo run --release -p knotwork-geom --example resize_perf -- 49 50 200 open
```

The constructor moves its owned Knot instead of cloning it twice. Default Grid
embedding yields between vertices/edges; deformation yields between subdivided
segments and Crossings; open-border run-offs use the resumable Centreline builder.
Other Terminations retain the reference implementation. Centreline bounds and
finite checks accumulate during piece preparation. These changes preserve exact
geometry against the original embedding, Centreline and deformation oracles.

Native before/after observations (budget 200, shared machine, not browser results):

| Work | Before | After |
|---|---:|---:|
| First 199×200 constructor | 13.66 ms | 4.96 ms |
| Warm 199×200 return constructor | 3.16 ms | 0.79 ms |
| 19×20 deformed long-Strand indivisible work / new max deformation step | 1.02 ms | 0.17 ms |
| Large retired Scene synchronous drop / cooperative max step | 21.63 ms | 4.24 ms |

`SceneDisposal` is an opt-in ownership/scheduling seam: a UI must recover unique
Scene ownership and call `step` across yields. It bounds the number of item-path
destructors, not the allocator latency of a single large path/flat array. The
example uses it; merely updating geometry does not integrate it into a UI.
Large event totals were 524/462/419 ms before and 545/432/422 ms after: there is
no consistent total-time win. Item maxima still reached 7.4 ms on first growth.
One Knot clone, allocations, non-default embedding, Construction, non-run-off
Terminations and individual Crossing/Boolean operations remain synchronous.
The 20×20 native Source/weave cost was about 0.1–0.2 ms; these measurements do
not account for a 292–315 ms throttled browser resize task.

## Fabrication geometry

For cutters the Scene also carries the **stencil**: with
`LayoutOptions { frame_margin_mm: Some(15.0), with_islands: true, .. }` a Cut stencil
or Laser layout gets its **Frame**, the **windows** (unioned Ribbon bodies), two
**Bridges** per Crossing with their measured width and length, and the **Island**
graph of the material — the same as `stencil_scene` adds to an existing True-mode
Scene, or `material_map` returns as polygons. `Polys` with the `Booleans` trait
(backend `IntOverlay`: `i_overlay` on a 1 µm integer grid) does the polygon work;
`apply_offset` applies the pencil inset or bakes the kerf and refuses offsets that
would close a window; `to_arc_polyline` turns paths into lines and arcs in bulge
form for DXF.

```rust
use knotwork_core::{Design, GridSource};
use knotwork_geom::{layout, LayoutOptions, Purpose, Style};

let design = Design::grid(GridSource::new(2, 2)); // Solomon's knot
let knot = design.weave().unwrap();
let opts = LayoutOptions { frame_margin_mm: Some(15.0), with_islands: true, ..LayoutOptions::default() };
let scene = layout(&knot, &design, &Style::default(), Purpose::CutStencil, &opts).unwrap();
assert_eq!(scene.bridges.len(), 8); // two per Crossing, one each side of the over Ribbon
let islands = scene.islands.as_ref().unwrap();
assert_eq!(islands.unbridged_island_count(), 5); // every enclosed Region…
assert_eq!(islands.island_count(), 0); // …is held by Bridges
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
