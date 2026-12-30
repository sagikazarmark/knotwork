# 09 — Testing and quality

Status: v1.0. Consolidates the testing decisions of specs 01–08 into one strategy, so that every crate tests the same way at the same seams. Binding: `00-architecture.md` §3 (seams S1–S4), `brief.md` TR-30, TR-24, I1–I5, NFR-05, NFR-06.

## 1. Principles

1. **Test behaviour at seams, not internals.** Four seams carry almost all tests: S1 `Design → Knot`, S2 `Knot + Style → Scene`, S3 `Scene → Artifact`, S4 `bytes ↔ Document`. A test that reads a dart, a slotmap key or an SVG attribute that is not part of a published contract is a smell; the exceptions are `check_invariants` (01) and schema checks (05).
2. **Theorems are tests.** Every published result the research verified becomes a property test with a generator; if the code disagrees with Fisher & Mellor, the code is wrong.
3. **Oracles over assertions.** Where two independent computations must agree (grid parity shortcut vs face colouring; toggle prediction vs re-trace; `step()` vs one-shot; Painted vs True at the pixel), test them against each other on random inputs.
4. **Goldens are shared.** One fixture corpus (`docs/spec/fixtures/`) feeds S1–S4; a fixture is a `.knot` Document plus its expected Knot summary, Scene JSON, SVG/PNG/PDF-structure snapshots and Compact code. Changing a golden requires a reviewed snapshot update with a reason in the commit.
5. **Determinism.** CI compares a seeded Document and a rendered SVG across three native platforms. Wasm builds and browser checks run separately; they do not participate in this hash comparison.
6. **Fabrication is tested in millimetres.** Dimensional tests state the expected number (39.8 mm, 283.465 pt, 10.000 mm) and a tolerance; machine quirks (Cricut's 5,000 paths, Silhouette's DXF header) are asserted literally.
7. **Hardware is a test environment.** A fabrication release is not done until the I5 matrix has been run by a named person on a named machine with the result recorded in `docs/spec/hardware-log.md`.

## 2. Fixture corpus

| Fixture | Source | Known facts asserted at S1 | Used at |
|---|---|---|---|
| `plait-2x3` | Grid 2×3, Closed, no Breaks | 1 Strand, 7 Crossings (7₄), 2pq−p−q = 7, Alternating | S1–S4, all goldens |
| `solomon-2x2` | Grid 2×2, Closed | 2 Strands, 4 Crossings, every enclosed Region an Island in Cut stencil before bridging (5 enclosed Regions — see 04 §8) | S1–S4 |
| `frame-8x8-n2` | Grid 8×8 with 4×4 Mask hole (frame width 2) | 2·gcd(0, 2) = 4 Strands; the sixteen §4 Breaks around the hole are inactive (07 §5.2) | S1, S2, S4 |
| `l-shape-6x6-n2` | Grid 6×6 masked to an L of width 2 | gcd(0,2) = 2 Strands | S1 |
| `annulus-1x3-trefoil` | Polar annulus 1 ring × 3 sectors | 1 Strand (gcd(2,3)), trefoil | S1, S2 |
| `annulus-1.5x3-borromean` | Polar half-integer 1.5 × 3 | 3 Strands | S1 |
| `free-triangle-trefoil` | Free graph: triangle, all Cross | 1 Strand, 3 Crossings, Alternating | S1, S2 |
| `masked-L-6x6` | Grid with arbitrary L Mask | Strand count by trace; Euler check | S1, S4 |
| `open-border-4x4` | Grid 4×4, Open on the east side | Validity Open; 4 Terminations | S1, S2 |
| `with-terminations-pair` | Grid 6×2 strip with a paired Point Termination | Open, even parity → not NonAlternating | S1 |
| `flip-one-crossing` | plait-2x3 with one Flip | NonAlternating with exactly that Crossing listed | S1, S2 |
| `mirror-4x4` | Grid 4×4 with MirrorH-symmetric Breaks | Signs equal mirrored signs inverted (turned-over) | S1 |
| `random-seed-42-12x8` | `random(seed 42, 12×8, density 0.3)` | Fixed SHA-256 of canonical JSON | S1, S4, determinism |
| `border-straight-12u` | BorderSource straight, 12 Units | Fit candidates for 300 mm | S1, S3 (fit) |
| `stencil-plait-4x4-pet190` | Grid 4×4, Cut stencil, `pet_190` | 24 Crossings, 48 Bridge measurements, 0 Islands after bridging | S3 |
| `ring-iso54-6mm` | Solid, cylinder, ISO 54, band 6 mm, strand 1.0, gap 0.5 | ID 17.189 mm ± 0.02; manifold | S3 |
| `chart-14ct-bookmark` | Grid 3×12 stitch mode, cell 6, ribbon 2, gap 1 | 18×72 stitches; 3.3 × 13.1 cm at 14 count | S3 |
| `with-presets-inline` | plait-2x3 + inline Style/Material/Profile | Round-trip equality | S4 |
| `plait-20x20` | Grid 20×20 Closed | 20 Strands; performance and size budgets | S2, S3 (size), perf |
| `frame-5x7-breaks` | Grid 5×7 with a hand-made Break set | Count by trace; render goldens with Breaks | S2, S3 |
| `stencil-plait-4x4-pet360` | as `stencil-plait-4x4-pet190` with `pet_360` | different bridge minimum → different fix list | S3 |
| `unknown-fields` | plait-2x3 Document with extra top-level and nested fields | fields preserved on round-trip | S4 |
| `newer-minor` | plait-2x3 stamped with a higher *minor* format_version | parses; unknown variants tolerated | S4 |
| `unknown-source-kind` | a Document whose `design.source.kind` is unknown | opens; `Error::Unbuildable`; saves byte-identically | S4 |
| `allen-3`, `allen-6` | Allen's elementary knots Nos. 3 and 6 as 2-row strips (08 §5.9); *as built (M5-04):* `1.0.0/allen-3` 12 × 2, `allen-6` 9 × 2, the default pack's `knot.allen.3`/`6` | Strand count per recipe (2 and 30 Crossings; 1 and 21); Alternating | S1, S3 |

Fixtures live at `docs/spec/fixtures/<format_version>/<name>/` (one directory per released format version; migration fixtures are earlier versions kept verbatim) — this is the layout 05 §6.2 and §8 refer to. Every fixture stores: `fixture.knot`, `fixture.expect.json` (S1 summary), `fixture.scene.json`, `fixture.{finished,skeleton,construction}.svg`, `fixture.png` (300 dpi), `fixture.compact.txt` (Grids only), and where applicable `fixture.lightburn.svg`, `fixture.silhouette.dxf`, `fixture.print.pdf.txt` (structure), `fixture.report.json`. *M0 status (2026-10-25):* the corpus is generated from code (`cargo run -p knotwork-format --example gen_fixtures`) and each `1.0.0/<name>/` directory holds `fixture.knot`, `fixture.canonical.json`, `fixture.expect.json` and, for Grids, `fixture.compact.txt`; the Scene, SVG and PNG goldens of S2/S3 live as `insta` snapshots in `crates/geom/tests/snapshots` and `crates/render/tests/snapshots`, keyed by fixture name. Polar, Border, stencil, ring, chart and Allen fixtures arrive with their milestones.

## 3. Test types per seam

### S1 — `knotwork-core`
- **Property** (`proptest`): generators for Grids (`cols, rows ∈ 1..=24`, random Breaks/Masks respecting rules), Polar, Free planar graphs; properties: theorems table (01 §6.6), crossings formula, alternation for Plain closed Knots, parity shortcut == face colouring, `toggle_break` == re-weave delta (and `|delta| == 1` on type-0-only Grids), identity match bijective, symmetry invariance/turned-over statement, filters leave no forbidden configuration, `KnotBuilder::step` == `weave`, `check_invariants` empty, Euler on the shadow, A&T enumeration (128/48).
- **Golden**: Strand routes and Validity per fixture.
- **Determinism**: compare the seed-42 Document and the `plait-2x3` SVG across native jobs (§5).
- **Performance** (`criterion`, native): 1000×1000 `scaffold + weave` < 1 s; 20×20 `toggle_break` < 1 ms.

### S2 — `knotwork-geom`
- **Golden** Scene JSON per fixture × family × mode × cusp (02 §8).
- **Property**: one over/under per Crossing; no self-intersection after culling; gap length formula; constant width; cusp-only diffs; arc offsets exact; no NaN; polygon validity; `LayoutBuilder` == `layout`; `apply_offset` refusal and dimensional results.
- **Determinism**: `scene_fingerprint` across the matrix.

### S3 — `knotwork-render` and `knotwork-fab`
- **Golden** SVG per fixture × View × StrokeStyle × flavour; PNG pixel identity across the matrix (`resvg`); Painted vs True ≥ 99.5 % pixel parity for Screen; forbidden-construct scans when `fabrication = true`; size budgets (20×20 Finished < 200 KB).
- **Profiles**: LightBurn export has exactly the three operation layers with the palette hexes; Cricut export counts ≤ 5,000 paths and contains no `clipPath/mask/text/image/pattern/gradient/transform`; Silhouette DXF has `$ACADVER = AC1012`, `$INSUNITS = 4`, only LINE/ARC/LWPOLYLINE; Glowforge export has one colour per operation.
- **Dimensional**: kerf 0.2 → 40 mm square cut at 39.8 outer / 40.2 hole (Cam) and 40.2 / 39.8 (Baked); pencil inset 0.25 → window 39.5; A4 PDF MediaBox 595.276 × 841.890 pt with a 283.465 pt (100 mm) scale bar; tile overlap 10 mm; V-bit depth table (90° → w/2; 60° → 0.866 w); ring IDs 16.552 / 17.189 / 19.099 / 22.282 mm vs ISO; chart 18×72 stitches.
- **Stencil**: islands on `solomon-2x2` = every enclosed Region before bridging; `stencil-plait-4x4-pet190` → 0 Islands after default bridging and 48 Bridge metrics ≥ 1.5 mm at the fixture's Width/Gap.
- **Mesh**: generated rings manifold (every edge in exactly two faces, consistent orientation, positive volume), 3MF `unit="millimeter"`. *M4 status (2026-10-26):* `crates/fab/tests/solid.rs` and `mesh.rs` check rings on ISO 52/60/70 with half-round and rounded-rectangle sections, with and without a 0.8 mm band, flat pendants from a plait (round, D, flat) and a Polar annulus, the `ring-iso54-6mm` fixture (`fixture.solid.json`: ID 17.189 ± 0.02, 4 Strands, volume, weight) and an ISO 50–66 size run with `manifold_check` and with an independent checker that reads the written STL (welded by position) and 3MF XML (`tests/common/meshcheck.rs`); `crates/cli/tests/solid.rs` covers render, batch (B5) and check. FreeCAD 1.1 (`Mesh`: `isSolid`, no non-manifolds, no self-intersections, one component) accepted every fixture mesh and a full ISO 50–66 run; no slicer was available.
- **Validation**: report JSON golden per fixture; property — `validate` never panics or returns `Err` on random Designs; `export` with errors returns the gated result unless `force`.
- **Round-trip**: SVG/PNG embedded Document re-imports equal (with 05).

### S4 — `knotwork-format`
- Every fixture of every released `format_version` parses; `write(parse(x)) == x` canonical; schema validates all fixtures; Compact code round-trips every Grid fixture and random Grids, and rejects every single-character substitution of every fixture code except the two pinned escapes in `plait-20x20` (05 §6.3 erratum); migration tests on synthetic prior versions; importer goldens (celtic-knot-maker URL, TikZ, ASCII, font tiles, Knotter).
- **Conformance:** *every fab setting has a DTO field* (05 §5, review B6.5/G13) — Materials and Profiles since M2-04: `knotwork-cli`'s `fabconv` destructures `knotwork_fab::Material`/`Profile` exhaustively into `MaterialDto`/`ProfileDto` (a new fab field without a DTO field does not compile), round-trips every shipped preset through JSON, and asserts the bundled `*.material.json`/`*.profile.json` files equal `shipped_materials()`/`shipped_profiles()` (`KNOTWORK_BLESS=1` rewrites them). Still pending: the per-Purpose `fabrication.specs` (raw JSON; stencil/laser/plotter/CNC spec DTOs land with M2-03/M2-06). *Every 01 Source field has a DTO field* (review G5) — Grid and Free are covered by the fixture round-trips; Polar/Border/Lattice land with M3-02/M3-04/M3-13. *Fab and geom agree on the Frame* (04 Q12) — M2-02.

### Platform and CLI (06)
- In-memory and temporary-directory store tests; browser checks for downloads and IndexedDB recovery; CLI `--help` snapshots and command integration tests.

### App (07)
- Reducer unit tests (Grid tool state machine); headless interaction tests (click cycles; drag paints parity-correct; symmetry orbits; Global flip offer); keyboard-only end-to-end for UC-01 and UC-05; `axe-core` on Editor/Export/Print; performance script on 20×20 and 200×200; device matrix smoke (Chromebook 4 GB, iPad Safari, Windows/macOS/Linux).

## 4. Tooling

`just test` builds the Studio stylesheet and runs the Rust suites, including `proptest` properties and `insta` snapshots. Browser checks use Bun, Chromium and Playwright. See the [local checks](../../DEVELOPMENT.md#development-shell-and-checks), [CI workflow](../../.github/workflows/ci.yaml) and [web release checks](../web-release.md).

## 5. CI matrix and gates

| Job | Targets | Gate |
|---|---|---|
| unit + property + golden | Linux, macOS, Windows | `cargo test --workspace --all-features` |
| wasm | `wasm32-unknown-unknown` libraries and Studio | build and lint |
| determinism | compare SHA-256 artefacts from the three native jobs | identical |
| web release | split Studio build | size gate in [Artifacts](../../.github/workflows/artifacts.yaml), browser and performance checks in [CI](../../.github/workflows/ci.yaml) |
| dependencies | `cargo audit`, `cargo deny` | no vulnerabilities or policy violations |
| docs | `cargo doc`, doc-tests | green |
| fabrication release (manual) | hardware log | entries for Cameo, Maker, LightBurn+CO₂, Glowforge, Carbide Create, SLA printer, Chromebook, iPad |

## 6. Quality bars per milestone

- **M0**: S1/S2/S4 property and golden suites complete; determinism job green; crates documented with compiling examples; CLI goldens.
- **M1**: S3 render goldens; app reducer and keyboard e2e; axe-core clean on Editor; performance budgets met on the reference Chromebook.
- **M2**: S3 fab goldens and dimensional tests; hardware log entries for Cameo, Maker, LightBurn; validation JSON schema stable.
- **M3–M5**: fixtures added per feature (Polar, Border, Free, Chart, Solid, worksheets); no regression in any golden without review.

## 7. Open questions

1. Golden tolerance for PNG parity (proposed 99.5 % identical pixels; alternatively ΔE-based).
2. Whether to vendor `resvg` output per platform or require identity (proposed identity; `resvg` is deterministic without fonts).
3. Fuzzing budget in CI (proposed 60 s per target on the nightly job).
