# Geometry reconstruction reuse experiment — 2026-11-04

## Result

**No measured gain; both cache prototypes were removed.** Production geometry
arithmetic and storage remain as at `a0d4a1b`. Retained changes are opt-in native
`layout-profile` timers and `edit_perf`'s `painted` argument. This does not achieve
the next-item-2 performance goal or establish any browser latency improvement.

## Profile before selecting the seam

Default Style, closed integer Grid, Screen/Painted geometry, Painted ScreenDetail.
Existing reach reuse enabled; three distinct Horizontal Breaks at row-3 Pivots,
following the cold Plait. Native release, jobs=1, all debug info=0, incremental=0.
Numbers below are medians over those three warm edits in milliseconds.

| Inclusive diagnostic | 200×200 | 199×200 |
|---|---:|---:|
| CentreBuild span generation | 8.66 | 9.10 |
| PieceBuild whole-path emission, length, bounds, finite checks | 4.67 | 4.97 |
| Curved Seg length construction (nested) | 0.24 | 0.24 |
| Interior curved inverse-arc parameters (nested across phases) | 2.55 | 2.83 |
| Ribbon build steps | 11.99 | 13.31 |
| Crossing stage | 69.46 | 71.16 |
| Ribbon side reconstruction (mostly item emission) | 52.53 | 66.80 |
| Complete instrumented layout | 266.48 | 295.46 |

An initial timer around **every** Seg parameter call saw ~3 million calls per
layout and badly perturbed timings (~474 ms for the long-Strand warm layout).
It was narrowed to curved interior inverse-arc work before choosing the cache
seam. The retained profiler excludes cheap line parameter/length calls. Existing
side/Crossing timers still have overhead; these totals are diagnostic, not the
before/after latency evidence. Nested rows must not be summed.

The important finding: ~250 ms of total geometry is not ~250 ms of repeated
segment metrics. The proposed metrics seam has a small warm-work ceiling.

## Paired complete-layout prototypes

Each run used 200×200 then 199×200, cold plus **15 distinct** row-3 edits. Baseline
and candidate both retained existing reach reuse. Their order alternated per
edit. Each builder stepped at budget 1500 and completed `finish_with_reuse` inside
the timer. Weave, full Scene equality, independent fresh layout, and destruction
of the returned Scene were outside the timer. No profiling clocks were enabled.
Snapshot finalization was included; prototypes printed one counters line there.

| Prototype | Grid | Baseline warm median | Candidate warm median | Change |
|---|---|---:|---:|---:|
| Curved metrics + inverse-arc | 200×200 | 227.749 | 230.572 | +2.823 ms |
| Curved metrics + inverse-arc | 199×200 | 272.667 | 274.075 | +1.408 ms |
| Above plus exact span memo | 200×200 | 233.790 | 242.260 | +8.470 ms |
| Above plus exact span memo | 199×200 | 283.377 | 291.959 | +8.582 ms |

Cold baseline/candidate milliseconds were 458.905/453.670 and 459.785/456.894
for metrics, 473.731/478.791 and 488.937/488.783 with spans. These small cold
differences are not evidence of a win. Workload and run variation are visible;
the warm candidate did not improve either Grid in either experiment.

### Exact keys and ownership

- First prototype: BTreeMap with inline `[u64; 10]` keys and `[f64; 5]` values.
  Keys contain operation namespace, segment type, all absolute control-point
  float bits, and offset bits for inverse arc. Unused point slots repeat the
  last point. ACC length (`1e-6`), whole-path length (`1e-3`) / bounds, and
  inverse-arc results occupy separate namespaces.
- Whole-path keys use the **effective** segment starting at the previous emitted
  endpoint. Segment lengths and whole-path totals accumulate in original global
  order. No translation, reversal, approximate matching, or arc-length
  reassociation was used. Lines bypass memoization: computing their metrics is
  cheaper than preparing and searching a full-coordinate key.
- A native-only feature scoped a thread-local workspace to each layout step.
  This was experimental plumbing, not a proposed production API. Only eligible
  default Screen/Painted-detail builders activated it. A disabled candidate
  control retained reach reuse. Fresh builds ran outside the workspace.
- Previous entries were immutable Arc-owned maps; the current workspace owned
  new entries, with no Scene/topology retention. First prototype capped each map
  at 16,384 entries using a conservative 256 bytes/entry estimate: 4 MiB previous
  plus 4 MiB current. Normal warm next maps were ~1.7–1.9 MiB estimated. The old
  128 MiB renderer cache was untouched.
- The second prototype partitioned each generation into 3 MiB metrics and 1 MiB
  spans. Span keys contained both absolute anchor positions and tangent float
  bits. It cached the non-Cusp span result, including Seg lengths, in original
  direction under the fixed default Style; no reoriented geometry was substituted.
  Values were limited to four Segs, with 512 bytes/entry estimated and 2,048
  entries. These are conservative allocation estimates, not measured peak RSS.

Metrics warm hits were high, e.g. square edit 15: 4,982 length hits, 5,922
parameter hits and 1,648 whole-path metric hits (4/475/4 misses). Nonetheless,
key/map work exceeded the saved calculation. Long-Strand reversals change exact
keys; edit 4 had only 30 whole-path hits and 1,574 misses. A bidirectional or
translated key was not substituted because that would require independently
consistent numerical construction, not an assumption of analytic equivalence.

Span storage filled with distinct absolute-coordinate line spans. At most about
2,048 of ~160,000 non-Cusp spans hit per warm layout, with ~158,000 misses.
Caching each cheap line span was particularly unhelpful. This experiment does
not rule out a future computed-consistent local-difference representation, but
it provides no evidence to ship one now.

## Verification and retained diagnostics

Both prototypes completed exact full-Scene comparisons against the paired
baseline **and an independent cache-free layout** for every cold/distinct state:
32 states per prototype, including the original one-Strand Plait and subsequent
joins/splits/reversals. No golden was regenerated.

Final retained-change checks:

- `cargo test -p knotwork-geom --all-features`: **141 passed**, including doctests
  and all seven golden/serialization tests. The first invocation hit the harness
  timeout after the goldens passed; a longer rerun completed the entire suite.
- Strict all-target/all-feature knotwork-geom Clippy passed.
- knotwork-geom `--no-default-features` check passed.
- Workspace formatting check and `git diff --check` passed.
- Direct Standards/Spec review of this session's diff against `a0d4a1b`:
  no remaining correctness finding. No subagent tool was available. Profiling
  fields explicitly document nested costs and their index order. The requested
  performance improvement remains unachieved; removed experiments are not
  presented as shipped reconstruction sharing.

Retained source changes: `crates/knotwork-geom/src/{profile,path,centre,layout}.rs`
and `crates/knotwork-geom/examples/edit_perf.rs`. All new clocks are feature-gated;
ordinary builds have no new cache, storage, or arithmetic. Existing unrelated
app/renderer changes were preserved. No commits, browser runs, or web builds.

Reproduce the profile (replace 200 with 199 for the long-Strand Grid):

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 \
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo run --release -p knotwork-geom --features layout-profile \
  --example edit_perf -- 200 200 3 paired browser-walk painted
```

`reconstruction_ms` / `reconstruction_calls` order is spans, whole-path steps,
curved lengths, interior curved inverse-arc parameters, Ribbon build steps.
Omit `--features layout-profile` for uninstrumented fresh/reach-cached timing.
The rejected cache feature and paired prototype executable were removed, so the
candidate timings above are historical experiment results, not a retained toggle.
