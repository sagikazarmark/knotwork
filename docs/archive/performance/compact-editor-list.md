# Compact editor Crossing passes — 2026-11-04

## Result

Implemented through renderer, derivation, chunks and canvas. The default Painted
ScreenDetail editor path emits compact Crossing passes directly, without first
constructing eager Crossing DisplayItems. Geometry, hit paths and SVG path strings
are complete before publication. Item access projects metadata only.

Native complete main-list medians (15 distinct row-3 edits, first edit included):

| Grid | Eager ms | Compact ms | Difference |
|---|---:|---:|---:|
| 200×200 | 145.30 | 106.80 | −38.50 ms (26.5%) |
| 199×200 | 174.47 | 105.46 | −69.01 ms (39.6%) |

These include renderer Scene indexing, final metadata, runs and culling index.
Cold eager/compact: 238.97/196.06 ms and 169.64/155.35 ms. First long-Strand
edit: 276.07/168.19 ms. An earlier paired run, before final storage changes,
measured 137.73/98.99 and 163.97/103.70 ms; run-to-run variation remains.
This is a worthwhile first slice, **not evidence of 500 ms CPU×4 completion**.
No browser or web build ran in this session.

## Representation and invariants

- `DisplayListBuilder::for_editor().finish_editor()` returns an
  `EditorDisplayList`. Ordinary `finish()` and `display_list()` retain their eager
  public result and export semantics. `finish()` explicitly projects if the
  caller selected compact preparation.
- Eligibility is Screen/Painted ScreenDetail, Painted Finished View, default
  effective Style except resolved colouring/palette, no effects/extras/Ornament,
  indexed Glyphs or variable Width. Other inputs use the eager adapter. Activation after work
  has started is ignored, preventing mixed flat/compact emission.
- Whole-Strand base items remain eager. Three ordered Crossing passes retain
  shared prepared geometry, numeric current Crossing/over-Strand bindings,
  per-Strand paints, group references and exact drawable membership. Halos,
  kerbs and bodies retain the existing pass order, including omitted degenerate
  geometry; no per-Crossing interleaving.
- Geometry bindings are immutable Arc blocks of at most 256 records. Pass
  membership is Arc-shared. Current IDs, z, groups, paints, bounds and hit targets
  are projected on access. No Scene, LayoutBuilder or render builder is retained
  by the completed representation; getters cannot request geometry work.
- The app's `EditorList` is the explicit consumer seam: `header`, `len`, `item`,
  `bbox`, `role_group`, `visit_bounds`, `visit_runs`, `to_display_list`.
  `header().items` is **only the eager base**, not the logical count. All canvas
  count/access sites use the logical interface. Eager integration fixtures
  project explicitly at their call boundaries.
- The complete culling index is built before `Lists.complete`. Its immutable
  Arc storage is shared by list clones. It uses logical ordinals over immutable
  physical geometry handles, with exact bounds rechecked during queries.
  **This slice still rebuilds compact bindings and the bounds index per revision**;
  it does not implement delta-patched cross-revision spatial pages.
- No viewport-specific preparation or deferred full-detail job is introduced.
  Existing LOD policy selects from already complete geometry. Visible chunk
  materialization copies prepared strings and constructs current metadata only.
- Retirement consumes the published-list type into `EditorListDisposal`; one
  step retires at most 256 geometry references, then existing Trash disposes the
  eager header. A list being retired cannot still be accessed as a ready list.
- ColourSlots/history publication and restoration logic is preserved. Only
  three colour-test reads gained explicit eager projection.

## Allocation evidence

External diagnostic binary:
`/tmp/opencode/detail-probe/src/bin/editor.rs`, using the existing standalone
probe Cargo manifest and the repository target directory. System allocator
wrapper counts requested alloc/realloc bytes and calls around complete list
preparation including runs/index. Reallocation counts the full new request.
Equality checks and upstream layout are outside measured spans. These are
allocation totals, not peak live bytes or RSS; its dependency lock differs from
the workspace lock, equally for both adapters.

| Sample | Eager MiB / calls | Compact MiB / calls |
|---|---:|---:|
| 200×200 cold | 238.91 / 1,619,814 | 194.82 / 1,308,333 |
| 200×200 edit 1 | 103.54 / 341,806 | 59.44 / 30,307 |
| 200×200 edit 3 | 103.53 / 341,670 | 59.44 / 30,135 |
| 199×200 cold | 241.15 / 1,598,347 | 197.04 / 1,284,105 |
| 199×200 edit 1 | 239.25 / 1,577,452 | 195.15 / 1,263,214 |
| 199×200 edit 2 | 106.70 / 326,868 | 62.60 / 12,649 |
| 199×200 edit 3 | 107.04 / 333,133 | 62.94 / 18,903 |

The first probe exposed an unused full DisplayItem-vector reservation inherited
from Builder construction. Reservation now occurs at first step, after selection,
so compact lists never allocate that ~51 MiB empty vector.

The existing **128 MiB prepared-record cap was not increased**. Geometry cache
estimates are identical between adapters: 65.96 MiB for the square sequence;
65.65 cold and 130.67 MiB after long-Strand edit 3, including table accounting.
As previously documented, table allocations and geometry held by live lists are
additional to the record cap. Compact bindings/membership/index are also outside
that cache cap, sized by the current Scene; no unbounded revision chain is kept.

## Complete native app chain

`perf --derive-render-reuse`, three central-Pivot edits, retained renderer side:

| Grid | Session baseline ms | Final compact ms |
|---|---:|---:|
| 20×20 | 4.44 | 4.02 |
| 200×200 | 414.24 | 382.80 |
| 199×200 | 444.45 | 402.53 |

Before/after are separate runs; isolated paired list measurements above are the
stronger attribution evidence. Baseline cold large derivations were 706.27/627.66
ms; final 667.64/607.62 ms. The example's uncached side disables renderer reuse,
not geometry reuse, and now both sides use compact lists. Equality and sliced
Trash disposal are outside the timer. It is not the browser row-3 workload.

## Verification and review

- `cargo test --workspace --all-features`: **1,424 passed, 0 failed, 9 ignored**,
  including doctests. Full log is captured by the harness at
  `/home/laborant/.local/share/opencode/tool-output/tool_1a6b84c41001p0TdarfKxVr3G7`.
- `cargo test --release -p knotwork-render --all-features --test shared_paths -- --include-ignored`:
  **3 passed**, including both large Grids, independent Full geometry, complete
  DisplayList and SVG byte equality for cold/distinct states.
- New renderer tests cover distinct/dense edits, cache enabled/disabled,
  options/colouring, exact role/group/bounds/item projection, fallback, geometry
  pointer sharing, clone retirement and late activation.
- New app test covers warm offscreen edits followed by exact access/visibility
  at multiple viewports, full eager parity with current ColourSlots, unchanged
  render-preparation counters and derivation diagnostics.
- All **8 history-colour tests** pass, including the 200×200 history walk.
- Strict workspace all-target/all-feature Clippy, renderer no-default-feature
  check, formatting and diff whitespace checks pass.
- Direct Standards/Spec review (no subagent tool available): corrected the
  unused flat reservation, protected late activation, made pass membership and
  culling storage immutable/shared, and separated disposal from the ready type.
  No remaining correctness finding identified. Cross-revision spatial delta
  maintenance and borrowed visible-item metadata are future improvements, not
  claimed here. The eager header/base distinction is an explicit interface cost.

## Reproduction / source review map

All native builds used jobs 1, release/dev/test debug 0, incremental 0. No
commits or pushes. Base HEAD `a0d4a1b`; shared-path, history and UI/Print changes
were already dirty or concurrently owned and were preserved.

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 \
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo run --release -p knotwork-app --no-default-features --example editor_list_perf

CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 \
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo run --release -p knotwork-app --no-default-features --example perf -- --derive-render-reuse
```

Primary implementation: `crates/knotwork-render/src/{editor,build,svg,lib}.rs`,
`apps/knotwork-app/src/core/{editor_list,derive,chunks,mod}.rs`, and
`apps/knotwork-app/src/ui/canvas.rs`. Small header-access adapters are in
`core/free_session.rs` and UI `ctl`, `layers`, `views`, `style_panel`,
`shell_prototype`. Test/example call-boundary updates are explicit projections.

Next measured seam: endpoint/extension validation still dominates the compact
renderer, and all-Strand Centreline/Ribbon reconstruction still dominates the
complete app chain. This change removes eager Crossing metadata construction;
it does not establish the requested sub-500 ms browser result.

### Review correction: trailing Glyphs

An extended Painted Scene can attach a drawable Glyph to an existing Strand
through `scene_with_items`, despite default Style. Glyph emission follows the
Crossing passes, which violated the compact representation's eager-base-first
invariant. Eligibility now requires every indexed Strand glyph list to be empty;
these extended Scenes use the exact eager adapter.

The regression failed before the fix with logical length **95 instead of 96**.
It uses a real rectangle Glyph, default Style/options, and cache enabled/disabled;
it verifies eager fallback, complete list equality, logical length, unique `z`
ordinals, indexed and visited bounds, role/group projection and SVG byte equality.
All **5 editor-list renderer tests** pass after the fix; targeted all-feature
renderer Clippy and diff whitespace checks pass. No web build or commit.

Other trailing operations were checked: effects are excluded by `fx.is_none()`
and default effective Style, Ornament/extras by their index guards, hidden passes
by the Finished-only View guard. This correction adds the missing Glyph guard.
