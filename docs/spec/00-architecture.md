# 00 — Architecture

Status: v1.0 of the detailed specification. This document fixes the pipeline, the crate boundaries, the test seams, the shared conventions and the dependency rules that every module spec (01–08) must obey. Terms are from `CONTEXT.md`; requirement IDs (FR-xx, TR-xx, NFR-xx) are from `docs/archive/requirements/brief.md`; algorithms and constants cite `docs/archive/research/`.

## 1. The pipeline

Everything in Knotwork is a pure transformation along one chain. Each arrow is a function; each box is an immutable value with a serde representation.

```
 Source ──build──▶ Scaffold ──weave──▶ Knot ──lay out──▶ Scene ──emit──▶ Artifact
 (Grid, Polar,     (planar graph,      (Strands,         (paths with     (SVG, PNG, PDF,
  Free, Border,     rotation system,    Crossings,        roles, layers,   DXF, 3MF, chart)
  Capsule)          Edge states)        Regions,          mm units)        + Validation
                                        Validity)                            report
          ▲                                     ▲                 ▲
          │ Design = Source + overrides         │ Style           │ Purpose + Profile + Material
          │                                     │                 │
       Document ────────────────────────────────┴─────────────────┘
```

Rules that follow from the shape:

- **Downstream never mutates upstream.** The editor mutates a Design; everything after is recomputed (incrementally where the module spec says so).
- **A Knot is a pure function of a Scaffold**; a Scene of (Knot, Style, Purpose); an Artifact of (Scene, Purpose, Profile, Material). Same inputs, byte-identical outputs (TR-24).
- **Validity is a value on the Knot**, never a reason to refuse to build it (FR-07). Only `emit` may refuse, and only when the Purpose requires a property the Knot lacks.
- **Units are mm inside Scene and Artifact.** Source and Style may hold other units; `lay out` converts.

## 2. Crates

```
knotwork/
├── Cargo.toml                 (workspace; MIT OR Apache-2.0)
├── CONTEXT.md
├── crates/
│   ├── core/                  Source → Scaffold → Knot; symmetry; generation; repair; compact code model
│   ├── geom/                  Knot + Style → Scene; curve families; ribbons; cusps; booleans; offsets
│   ├── render/                Scene → SVG string; Scene → raster (feature "raster"); views
│   ├── fab/                   Purpose/Profile/Material presets; validation; stencil/laser/plotter/CNC/solid/chart pipelines
│   ├── format/                Document schema, (de)serialisation, migration, compact code text, importers, embedding
│   ├── presets/               Profile and Material preset conversions
│   ├── fonts/                 bundled typeface for reading PDFs
│   ├── platform/              traits for files, clipboard, print, share + web and native implementations
│   └── cli/                   `knotwork` binary: thin wrapper over the crates
├── apps/
│   ├── studio/                Dioxus GUI (web + desktop); the only crate that depends on dioxus
│   └── server/                optional add-on: render API, private storage
└── docs/
```

| Crate | May depend on | Must not depend on | `no_std` |
|---|---|---|---|
| `knotwork-core` | `alloc`, `libm`, `rand_core`, `rand_chacha`, optional `serde` | kurbo, I/O or threads | yes with `--no-default-features` (`+ alloc`) |
| `knotwork-geom` | `knotwork-core`, `kurbo` (libm), `libm`, `i_overlay`, optional `serde` | std I/O, render/format crates | yes with `--no-default-features` |
| `knotwork-render` | `knotwork-core`, `knotwork-geom`, `libm`, `hashbrown`, `resvg`/`png` (`raster`), `gif`/`color_quant` (`anim`) | platform, format | yes with `--no-default-features` |
| `knotwork-fab` | `knotwork-geom`, `knotwork-render`, `krilla` and `skrifa` (`pdf`; text metrics for embedded typefaces, ADR 0010), `miniz_oxide` and `crc32fast` (`png`, `mesh`; the DXF, 3MF and STL writers are built in, see 04) | platform, app | partial (presets and validation are `no_std`; emitters need `std`) |
| `knotwork-format` | `knotwork-core`, `knotwork-geom` (for embedding checksums), `serde_json`, `schemars`, `semver`, `sha2`, `crc32fast`, `miniz_oxide`, `base64`, `roxmltree`, `svgtypes` (`import`) | render, fab | yes except `schemars` |
| `knotwork-presets` | `knotwork-format`, `knotwork-fab`, `knotwork-geom` | platform, app | no |
| `knotwork-fonts` | `skrifa` (character coverage); the one OFL-1.1 asset (ADR 0010/0011) | everything else | no |
| `knotwork-platform` | `knotwork-format`, `rfd`/`arboard` (native), `web-sys`/`js-sys`/`wasm-bindgen` (wasm32) | app | no |
| `knotwork-cli` | library crates | dioxus | no |
| `knotwork-studio` | library crates, `dioxus` 0.7 | CLI, server | no |
| `knotwork-server` | library crates, `axum`, `tokio` | Studio, CLI | no |

Package names use the `knotwork-` prefix, e.g. `apps/studio` builds `knotwork-studio`. Dependency direction is strictly left-to-right in the pipeline plus `platform`/`cli`/`studio`/`server` on top. No crate under `crates/` imports `dioxus`. Core, geom, render, fab and format enable `std` by default. Each also builds with `--no-default-features`. Fab defaults to `pdf`, `dxf`, `mesh` and `png` in addition to `std`; format adds `embed`, `import` and `archive`. Raster rendering is opt-in.

## 3. Test seams

Following the project's testing discipline, tests target external behaviour at the fewest, highest seams possible. Four seams are fixed; module specs add none without justification.

| Seam | Input → output | What is asserted | Prior art |
|---|---|---|---|
| **S1 Knot** | `Design` (any Source) → `Knot` | Theorems: `gcd(cols,rows)` strands for a Plait, `gcd(2p,q)` for an annulus, `2·gcd(|p−q|,n)` for a frame; alternation for every closed Knot; `crossings = 2pq − p − q − #breaks`; ±1 law on Break toggle; parity `#strands ≡ gcd + #breaks (mod 2)` for Horizontal/Vertical-only grids; determinism of `random(seed)` | `docs/archive/research/literature-supplement.md` §1–2; property tests in `proptest` |
| **S2 Scene** | `Knot + Style + Purpose` → `Scene` | Every Crossing yields exactly one over and one under Pass geometry; ribbon edges never self-intersect after culling; under-gap length equals the Gap; cusp style changes only the cusp segments; Scene is identical across targets | golden `Scene` JSON snapshots (`insta`) |
| **S3 Artifact** | `Scene + Purpose + Profile + Material` → `Artifact` | SVG validates against the Profile (units, forbidden constructs, layer ids/colours, path budget); PNG pixel-identical via `resvg`; Validation report lists expected islands/bridges on constructed fixtures; round-trip: embedded Document re-imports equal | golden SVG/PNG/PDF-text snapshots; fixture library in `docs/spec/fixtures/` |
| **S4 Document** | bytes → `Document` → bytes | Every fixture of every released `format_version` loads; `save(load(x))` canonical-equal; compact code round-trips Grid Designs; schema validates all fixtures | fixture corpus per version |

The GUI is tested through S1–S4 plus a thin layer of Dioxus component tests for interaction state (selection, undo), never through pixel tests of the DOM.

## 4. Shared conventions

- **Identity.** Vertex and Edge keys are indices into a Scaffold. Strand fingerprints support matching across edits; the core spec defines the matching rule.
- **Coordinates.** Grid Sources use doubled integer coordinates: cell corners (primary dots) at (even, even), cell centres (secondary dots) at (odd, odd), Pivots at mixed parity (`x + y` odd). The Scaffold of a Grid is the grid graph on **cell centres** (the "inner grid"); a Break between primary dots maps to **Wall-across** (edge deletion), a Break between secondary dots to **Wall-along** (edge contraction) — per Gross & Tucker Theorem 3.6 (`literature-supplement.md` §1.2). Geometry uses a right-handed mm frame with +y down in Scene (SVG convention) and the module spec states conversions.
- **Over/under rule.** Decided locally from the face 2-colouring of the Scaffold (equivalently, Pivot column parity on a Grid): with the default chirality, at a Pivot with even x the "\" Pass is over. One `global_flip: bool` on the Design inverts all. Never decided by walking a Strand.
- **Shared enums.** `Purpose` is defined in `knotwork-geom` (it selects the geometry mode) and re-exported by `knotwork-fab`; `Scene`, `Role`, `Layer`, `Provenance` are defined in `knotwork-geom` and *referenced* (never redefined) by 03 and 04; the Validation report shape is defined in `knotwork-fab` and serialised by `knotwork-format` (`report_schema()`); bundled Profile/Material ids are bare (`cricut_12x12`, `pet_190`, `lightburn`) and the `knot.` prefix is reserved for Templates, glyphs, units and Style presets.
- **Units.** `Quantity { value: f64, unit: Unit }` with `Unit ∈ {Mm, In, Pt, Px(dpi), CellRatio, WidthRatio, Stitch}`; conversion to mm requires a context (cell size in mm; Width in mm; stitch pitch). Scene and Artifact are always mm.
- **Determinism.** PRNG is `rand_chacha::ChaCha8Rng` seeded from a `u64`; no `HashMap` iteration reaches an output; floats are emitted with fixed precision (SVG 3 decimals in mm; booleans at a fixed integer scale of 1 µm). Same seed + same minor version → byte-identical Design on x86_64, aarch64, wasm32 (TR-24, FR-102).
- **Errors.** Each crate has one `Error` enum (`thiserror` under `std`, hand-written `Display` under `no_std`); fallible builders return `Result`; validation never returns `Err` for a user-fixable problem — it returns a report.
- **Incremental APIs.** Any operation that may exceed 16 ms on a 200×200 Grid exposes a `step()`/iterator form (TR-05).
- **Naming.** Code identifiers follow `CONTEXT.md` (e.g. `EdgeState::WallAlong`, `Break::Horizontal`, `Purpose::CutStencil`); UI strings go through Fluent ids named after the same terms.

## 5. Module specs

| # | Spec | Crate(s) | Covers FR |
|---|---|---|---|
| 01 | `01-core.md` | `knotwork-core` | FR-01…FR-16, FR-50, FR-102 |
| 02 | `02-geom.md` | `knotwork-geom` | FR-20…FR-22 |
| 03 | `03-render.md` | `knotwork-render` | FR-23…FR-26, FR-81 (PNG) |
| 04 | `04-fab.md` | `knotwork-fab` | FR-60…FR-71, FR-80a, FR-82 |
| 05 | `05-format.md` | `knotwork-format` | FR-80 (embedding), FR-83 (compact code), FR-85, FR-90…FR-91 |
| 06 | `06-platform-cli.md` | `knotwork-platform`, `knotwork-cli` | FR-92, FR-93, FR-100, FR-101 |
| 07 | `07-app.md` | `knotwork-studio` | FR-30…FR-43 |
| 08 | `08-analysis-education.md` | across core/app | FR-50…FR-54 |
| 09 | `09-testing-quality.md` | all | TR-30, I1–I5 |
| — | [Interfaces](../archive/spec/REVIEW-interfaces.md), [terms and traceability](../archive/spec/REVIEW-terms-traceability.md) | — | Archived consistency reviews; their §H edits are applied or tracked in 10 §0 |
| 10 | [Milestones (archived)](../archive/spec/10-milestones.md) | all | §8 of the brief, split into tickets |

Each module spec uses the same template: Problem → Solution → User stories → Interfaces (types and function signatures in Rust-flavoured pseudocode; no file paths) → Algorithms (with research citations) → Implementation decisions → Testing decisions → Out of scope → Open questions.

## 6. Architecture decisions recorded

ADRs live in `docs/adr/`: 0001 planar-graph scaffold as the only model; 0002 validity reported not enforced; 0003 Purpose-driven export pipeline; 0004 JSON document with derived Compact code; 0005 SVG-in-DOM editor rendering; 0006 `no_std` core with injected RNG and pinned PRNG; 0007 no public gallery, local-first; 0008 licence (MIT OR Apache-2.0, CC0 assets); 0009 Tailwind + daisyUI styling; 0010 PDF text through krilla, injected typeface; 0011 the PDF typeface by coverage test.
