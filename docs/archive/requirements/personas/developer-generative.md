# Persona interview — Priya (developer / generative artist)

Status: persona review of `overview.md` and `features.md` draft v0.1. Written in Priya's voice. Facts marked **[verified]** were checked against the cited source; **[guess]** is from memory.

## 1. Profile

Priya, 35, Toronto. Backend engineer by day (Rust + TypeScript). Evenings: AxiDraw V3/A3 plotter drawings, GLSL shaders, Godot game-jam assets. Maintains two small crates on crates.io. Stable Rust only, Linux CI. Wants knotwork as a **component** for her own pipelines, not another app to click in.

## 2. Current workflow

1. Hand-roll a knot generator per project (grid → breaklines → strand tracing → Bézier arms). Re-implement over/under every time; get alternation wrong at borders and notice only after plotting.
2. Emit SVG by string-building; one `<g>` per colour.
3. `vpype read out.svg linemerge linesort layout a3 write -d axidraw out.hpgl` (or axicli on the SVG **[guess]**).
4. Plot. Under-gaps come out as hundreds of tiny segments → pen-up storm; ribbon outlines double every line.
5. Game textures: rasterise via Inkscape CLI, check tiling by eye, fix seams by hand.
6. 3D: SVG → Blender curves → mesh → extrude; over/under height is lost because SVG is flat, so I displace crossings manually.

Where it breaks: no reusable, tested core; random layouts aren't reproducible; nothing records which segment is "under"; designs live in code so I can't diff or share them.

## 3. Reaction to the vision

The library-first stance and "every design is a planar graph with a proven alternating weave" are exactly what I'd adopt — that is the part I keep getting wrong. CLI in scope from day one is right.

**Crate split**: `knotwork-core / knotwork-geom / knotwork-render / knotwork-fab / knotwork-format` is sensible, with caveats. `knotwork-core` must be `no_std + alloc`, zero heavy deps, serde feature-gated. `knotwork-geom` should use `kurbo` as its vocabulary type (`BezPath`, `PathSeg`) rather than inventing another `Point`. The geom/render boundary is blurry: geometry (centrelines, ribbon outlines, over/under tags) is one crate; emitting SVG/PNG is another. `knotwork-fab` and `knotwork-format` consume `knotwork-geom`, never the reverse.

**Dioxus**: fine, as long as the GUI is a leaf crate — no `dioxus` in the library dependency graph, no app-state types leaking into `knotwork-core`. Dioxus is pre-1.0 and moves fast; its churn must not gate library semver. My real worry is the enormous feature list: the GUI will absorb the effort while the crates sit at 0.x forever.

## 4. Feature review

**Must-haves (top 10)**

- A1 — the planar-graph model is the product; must be `Serialize/Deserialize` and `Clone + Eq`.
- A2 — rectangular grid constructor covers 90% of what I make.
- A7 — strand tracing with stable per-strand identity (I need it for path ordering and colouring).
- A10 — seeded generation; determinism is non-negotiable (see §5).
- C1 — pluggable curve families; at least Bézier and arc+line.
- C6 — skeleton/centreline view is the plotter output.
- F1 — SVG grouped by strand/layer, mm `viewBox`, no transforms.
- G1 — versioned human-readable format, parseable without the app.
- H2 — CLI `render / convert / random / analyze / batch`.
- H3 — crates.io, semver, docs. (I1/I2 are table stakes, not features.)

**Nice-to-haves**: A3 (torus identification is how I'd get tileable textures — borderline must), A5, A6, C2, C7 (frame export for shaders), D1, E4, E6, G2, A8, H3 bindings.

**Don't-cares**: B1–B13 except B3, D2–D4, E3, E7, E8, A11, A13, G4–G6.

**Objections**

- H3 says bindings "later". WASM has to be designed in now: no `std::fs`, no threads, no `f64` platform-specific math in `knotwork-core`.
- H4 Rhai/Lua: if the Rust API and npm package are good this is a third surface to maintain for no gain.
- G1 offers RON/TOML/JSON — pick one. TOML is poor for nested graphs.
- F1 "embedded source model" must be a documented, namespaced `<metadata>` element, not opaque base64.
- I2's "200×200 interactive" is a GUI budget; the library needs its own (1000×1000 trace in < 1 s).
- No licence is stated anywhere. That alone decides whether I use it.

## 5. Missing features and new ideas

**API shape**

```rust
// knotwork-core: no_std + alloc, serde optional
let mut g = Grid::new(12, 8).closed();
g.set_break(Pivot::new(3, 4), Break::Horizontal);
let knot: Knot = g.build()?;                  // alternation proven here
for s in knot.strands() { /* Strand: ordered crossings, stable id */ }

// knotwork-geom: depends on kurbo
let geom = knot.geometry(&CurveStyle::bezier().tension(0.6).crossing_angle(45.0));
let centre: kurbo::BezPath = geom.strand(s.id()).centreline();
let ribbon = geom.ribbon(Width::mm(3.0), Gap::ratio(0.5));  // Vec<BezPath> + over/under tags

// knotwork-render
knotwork_render::svg::write(&geom, &SvgOpts::mm().group_by(GroupBy::Strand), &mut out)?;
```

**Extension traits**: `trait Lattice` (so I can supply my own grid), `trait CurveFamily { fn arm(&self, ctx: &ArmContext) -> PathSeg }`, `trait Renderer`. Keep the model closed and the geometry/rendering open.

**Determinism**: pin a named PRNG (ChaCha8 or xoshiro256**) in the public contract; `rand::StdRng` is explicitly not stable across versions. Same seed + same minor version → byte-identical model on x86, ARM and wasm32. Golden-file tests in CI.

**Plotter output**: `--view centreline --order strand` → one closed path per strand, pre-ordered so vpype's `linemerge` is a no-op; `--under-gap none|mm` to choose whether centrelines break at under-crossings; top-level `<g>` per layer in Inkscape's layer convention; `--flatten 0.05mm` for polylines. Don't write HPGL yourselves — vpype does that.

**Games**: `--tile` on a torus-identified knot → PNG whose edges wrap; print the period in mm. Optional SDF PNG for shaders.

**3D**: glTF 2.0 (`.glb`) with weave height and UVs, not only STL. Also polyline-with-z (CSV/PLY) so I can sweep in Geometry Nodes.

**Bindings**: a `knotwork-wasm` crate via wasm-pack with generated TypeScript types; no Dioxus, no PNG encoder in the bundle.

**CLI UX**: `-` for stdin/stdout, `--json` on `analyze`, `knotwork schema` dumps the document JSON Schema, non-zero exit on invalid knot, `watch`.

## 6. Technical constraints and expectations

- **[verified]** vpype has a global `--seed`, `linemerge`, `linesort` (greedy, optional `--two-opt`), and writes HPGL via `write -d <device> out.hpgl`. So: emit clean SVG with pre-ordered paths; let vpype do device output. — https://vpype.readthedocs.io/en/latest/reference.html
- **[verified]** `wasm-pack build` produces `pkg/` with `.wasm`, JS wrapper, `.d.ts`, `package.json`; `--target bundler|nodejs|web|no-modules|deno`; `--scope`. The rustwasm org was sunset in July 2025 and docs moved to drager.github.io — the toolchain is community-maintained; don't over-couple. — https://rustwasm.github.io/docs/wasm-pack/commands/build.html
- **[verified]** Godot imports SVG via ThorVG, rasterised at import time, with "limited" feature support; the docs recommend pre-rendering complex vectors to PNG. SVG is not a game asset; PNG tiles and glTF meshes are. — https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_images.html
- **[verified]** kurbo 0.13.1 is Apache-2.0 OR MIT, `std` by default or `libm` for no_std (needs `alloc`), optional `serde`; provides `BezPath`, `stroke`, `offset`, `simplify`, `flatten`, `fit_to_bezpath`. Reuse it. — https://docs.rs/kurbo/latest/kurbo/
- Expectations: `#![forbid(unsafe_code)]` in core; `thiserror` not `anyhow` in public APIs; stated MSRV; `cargo-semver-checks` and `cargo-deny` in CI; criterion benches; cargo-fuzz on tracing; CHANGELOG; pinned resvg/tiny-skia for PNG determinism.

## 7. Platform preferences

CLI and crates first; web GUI second (good for share links and demos); desktop GUI I won't open. Fully offline — CI runners have no network. Licence: MIT OR Apache-2.0 for every library and the CLI; AGPL on the optional server is fine. Contribution: GitHub, `CONTRIBUTING.md`, ADRs for format changes, CI on Linux/macOS/Windows/wasm32. Docs: rustdoc with compiling examples plus an mdBook cookbook (plotter, tile, glTF pipelines).

## 8. User stories

1. **Plotter**: `knotwork render d.knot --view centreline --order strand -o d.svg`. *AC*: path count == strand count; `vpype read d.svg linemerge stat` reports no merges; units mm; plots on A3 with pen-ups ≤ strands + 1.
2. **Seeded CI render**: `knotwork random --seed 42 --size 12x8 --density 0.3 --single-strand`. *AC*: identical sha256 on Linux, macOS, wasm32; PRNG documented; different seed → different design.
3. **Library**: `cargo add knotwork-core knotwork-geom`, implement `Lattice` for a hex grid, get `BezPath`s. *AC*: `knotwork-core` builds with `--no-default-features` for `wasm32-unknown-unknown`; doc examples compile under `cargo test --doc`.
4. **Tile**: torus 8×8 → `--tile --format png --size 512`. *AC*: left/right and top/bottom edge pixel rows identical; period printed.
5. **Mesh**: `--format glb --weave-height 1.5mm`. *AC*: imports into Blender 4.x and Godot 4 without warnings; crossings visibly offset in z.

## 9. Questions back to the team

1. What licence?
2. Will `knotwork-core` be `no_std + alloc` and kurbo-free?
3. One document format — which, and is a JSON Schema published?
4. Which PRNG, and what cross-version determinism do you promise?
5. Is the CLI a thin wrapper over the crates, so everything it does is possible in code?
6. How is over/under carried in SVG output?
7. Library performance budget, separate from the GUI's?
8. Who absorbs Dioxus churn without blocking library releases?
9. Would you accept a PyO3 binding from a contributor?

## 10. Five-line summary

Library-first with a provable core is the right bet; I'd use it tomorrow if the crates were real.
Must-haves: A1, A2, A7, A10, C1, C6, F1, G1, H2, H3.
Missing: ordered single-stroke plotter output, seeded byte-determinism contract, glTF + tileable PNG.
Risks: no licence stated, Dioxus churn, GUI eating the roadmap, bindings deferred.
Adoption depends on `cargo add` working with good docs before the GUI exists.
