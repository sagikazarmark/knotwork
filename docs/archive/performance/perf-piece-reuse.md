# Exact-input piece-side reuse experiment — 2026-11-02

Historical side-cache experiment. The subsequent **Crossing reach** cache showed
native gains and is recorded in [perf-crossing-reuse.md](perf-crossing-reuse.md),
including resumed browser verification: strict gates still fail and distinct
long-Strand edits do not show consistent gains. Raw evidence for this earlier
side-cache experiment was lost in the environment restart; the figures below
are the inherited record, not measurements rerun during browser verification.
Removal and retained-interface statements below describe this earlier experiment.

Base: clean `346e185277639e2ed599ac44fc646c7fcfc9af6b`.

**Result: abandoned.** A native geometry prototype preserved complete Scene
equality but produced no consistent layout speedup. Following the requested
stop condition, the experimental cache and its tests were removed before app
integration. No app cache API or lifecycle changes remain.

## Baseline cost

The retained `knotwork-geom` example `edit_perf` cycles Pivot `(2, 1)` through
None, Horizontal, Vertical, None. It weaves before starting each timer and
measures `layout`, including constructor and final Scene assembly. Initial
population is printed but excluded from the summary; the first edit is kept.
Scene destruction is outside the timer.

Native Cargo ran in the real devenv environment, one build job, dev debug
information disabled, incremental compilation disabled. Timings use the release
profile. No web builds or browser measurements were performed.

Opt-in `layout-profile` instrumentation measured:

| Grid | Layout median | Cubic offsets per edit | Offset time | All flatten time | Inclusive side time |
|---|---:|---:|---:|---:|---:|
| 20×20 | 13.263 ms | 304–310 | ≈0.11 ms | ≈0.23 ms | ≈0.57 ms |
| 199×200 | 439.116 ms | 3,176–3,182 | ≈1.12 ms | ≈10 ms | ≈67 ms |

Six edits per diagnostic case. Offset time is included in side time; flattening
includes other callers, not just cacheable curved sides. Fine-grained clocks
perturb timings, especially cheap straight operations. An uninstrumented
20×20 baseline over 12 edits had an 11.759 ms median.

This invalidated the premise that cubic offsets were a large fraction of
default-Style layout cost. Straight sides were deliberately excluded from caching.

## Prototype and optimization attempt

The prototype prepared constant-Width side operations after current
`Edge::slice`, `offset_point`, `pos_at` and `slice_segments` calls had resolved
global arc lengths. Keys held the complete ordered operation stream: tags,
segment types, all absolute control-point coordinate bits, signed half-width,
and tolerances. A BTreeMap compared full keys; no hash-only acceptance,
coordinate rounding, translation or direction normalization was used.

Payloads were immutable, Arc-shared, metadata-free. Fresh item emission supplied
current Strand/Crossing/Pass/piece provenance. Only direct integer-row closed
Grids with default Style, Screen/Painted geometry and no other Design overrides
were eligible. Retention had a 4 MiB estimated budget and a 16 KiB entry cap.
This was a prototype accounting estimate, not a verified allocator-level peak.

The first version cached only reconstructed side curves. After weak timing
results, the second also cached flattened/simplified RibbonEdge paths and
preserved the original two-side degeneracy check. The uncached offset callback
continued streaming segments, avoiding an extra allocation in the reference.

## Uninstrumented paired comparisons

Each pair laid out the same current Knot fresh and cached, alternating execution
order on every sample. Every pair asserted full `Scene` equality. Timers exclude
that comparison and destruction of the resulting Scenes. Both Scenes coexist
during a pair; these are native layout timings, not app responsiveness results.
The original callback's arithmetic was retained in the reference, with a shared
offset helper extracted for the experiment.

| Grid | Edit samples | Fresh median | Cached median | Change |
|---|---:|---:|---:|---:|
| 20×20 | 30 | 11.777 ms | 11.801 ms | +0.2% |
| 199×200, run 1 | 12 | 398.513 ms | 398.333 ms | −0.05% |
| 199×200, run 2 | 18 | 396.688 ms | 399.902 ms | +0.8% |
| 200×200, run 1 | 12 | 360.875 ms | 359.935 ms | −0.3% |
| 200×200, run 2 | 18 | 363.332 ms | 365.100 ms | +0.5% |

Negative change means faster. Medians use sorted sample index `n / 2`.
Run-to-run variation exceeds the small apparent improvements; the repeat runs
are slower. There is no demonstrated gain to justify retention or app integration.

### Hits and retained memory

| Grid | None→Horizontal | Horizontal→Vertical | Vertical→None | Estimated current snapshot |
|---|---:|---:|---:|---:|
| 20×20 | 290 / 302 | 284 / 302 | 282 / 304 | ≈294 KB |
| 199×200 | 6 / 3,174 | 3,160 / 3,174 | 0 / 3,176 | ≈3.05 MB |
| 200×200 | 3,170 / 3,182 | 3,164 / 3,182 | 3,160 / 3,184 | ≈3.06 MB |

Fractions are hits / eligible side evaluations. Previous and next snapshots
coexisted, so these numbers are not peak retained memory. Despite excellent
hits on the square Grid, preparation, lookup, copying and retention outweighed
the small saved calculation. Long-Strand joins/splits also changed exact side
inputs through cumulative arc-length rounding and traversal changes.

## Verification during the experiment

- The first reuse-counter test failed with zero hits before implementation.
- After implementation, reuse within a changed long Strand and complete fresh
  Scene equality passed.
- Two geometry tests passed: the focused reuse case and 40 derivations each on
  9×10 and 10×10, covering the corner cycle and seeded interior edits. Both
  sequences asserted actual increases and decreases in Strand counts.
- All large paired runs above also passed complete Scene equality.
- App Undo, cancelled Skeleton publication and custom-warp tests were not
  implemented: the measured no-gain stop condition was reached first.

## Retained diagnostic interface

Only `layout-profile` (opt-in, implies `std`), `profile::take() -> LayoutProfile`,
the three feature-gated timers and `examples/edit_perf.rs` remain. Normal builds
compile out the timers; no_std builds do not enable the profiling feature.

Reproduce the baseline:

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  devenv shell -- cargo run --release -p knotwork-geom --example edit_perf -- 199 200 18
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  devenv shell -- cargo run --release -p knotwork-geom --features layout-profile \
  --example edit_perf -- 199 200 6
```

The discarded candidate is not retained as a supported mode; the paired figures
above are the experiment record. The next measurement should separate Crossing
reach tracing, arc-length inversion, ribbon sampling/culling and item allocation.
These measurements do not support investing further in this side-offset cache.

## Checks on the retained changes

- `cargo test -p knotwork-geom --all-features`: 119 tests and 2 doctests passed.
  The first invocation exceeded the tool's 120-second limit; the complete retry
  passed with a longer timeout.
- `cargo check -p knotwork-geom --no-default-features`: passed.
- `cargo clippy -p knotwork-geom --all-features --all-targets -- -D warnings`: passed.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- Final diff review confirmed normal geometry code differs only by
  feature-gated timers; all experimental cache code was removed.
