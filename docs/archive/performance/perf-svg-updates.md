# SVG update retention — 2026-11-02

Base commit: `eada20b`. Baseline release: `5c4f7b8e6dd7e440`.
Candidate release: `4bc05293652b056a` (uncommitted source changes).

## Result

The candidate performs **18.9% fewer SVG path attribute calls** and creates
**22.7% fewer path nodes** during the measured 20×20 Break cycle. Alternating
uninstrumented runs did **not** establish a consistent latency improvement.
Both the small-edit latency and longest-task budgets still fail at CPU ×4.

## Changes

- `ChunkPaths` now returns keyed paths as direct siblings. Previously an
  unkeyed loop-body wrapper prevented sibling matching after removal/reordering.
- Content-defined chunks use their ending boundary item as their key, rather
  than their first item. The original run identity and target length of eight
  remain unchanged. Exact content checks still protect chunk-cache reuse.
- SVG paint attribute spreads are sorted for Dioxus's merge diff. A regression
  demonstrated that removing a dash could otherwise incorrectly remove an
  unchanged opacity attribute. Both ordinary paths and pattern definitions use
  the sorted helper.
- Native VDOM tests check retained element identity, removals/reordering,
  visibility masks, live IDs, paint transitions, and Skeleton width overrides.
  The real-canvas replay also compares incremental rendering to a fresh result.

The direct-sibling fix alone reduced replacement operations but did not reduce
attribute initialization in the real corner-edit cycle. End-anchor chunk keys
produced the measurable reduction. Targets 16, 4 and 2 were tried and reverted:
16 increased churn; 4 and 2 traded additional savings for roughly twice/four
times as many chunk components. No new renderer-origin metadata was necessary.

## Browser measurements

Nix Chromium 156.0.8078.73, 1366×768, CPU ×4. Builds and browser runs were
sequential. The keyboard replay cycles the initial Pivot through None,
Horizontal, Vertical and None. The first toggle is retained.

Uninstrumented `perf-small.ts --runs 9 --strict`, alternating builds:

| Run | Paint median | p90 | Longest task |
|---|---:|---:|---:|
| Baseline 1 | 176.2 ms | 189.6 ms | 145 ms |
| Candidate 1 | 172.7 ms | 187.4 ms | 132 ms |
| Baseline 2 | 174.2 ms | 184.0 ms | 126 ms |
| Candidate 2 | 175.1 ms | 198.5 ms | 144 ms |

All runs had valid samples and no runtime errors; all failed both 100 ms
budgets. The mixed timing results do not support claiming a speedup.

Separate diagnostic `--runs 3 --svg-profile` totals:

| Measurement | Baseline | Candidate |
|---|---:|---:|
| SVG path attribute API calls | 8,105 | 6,570 |
| Calls changing the actual value | 7,540 | 6,175 |
| Calls leaving the actual value unchanged | 565 | 395 |
| Connected-node calls | 1,331 | 1,335 |
| Detached-node calls subsequently inserted into the canvas | 6,774 | 5,235 |
| New path objects | 847 | 655 |
| Retained path objects, summed across toggles | 6,108 | 6,300 |

All connected calls changed their target attributes; unchanged calls initialized
new detached paths. The savings primarily avoid remounts, rather than suppress
required updates to existing nodes. `setAttributeNS` is counted but was not used
in this workload. Attributes inherited through template cloning are not API
calls and are explicitly excluded from these totals.

The profiler tracks historical mutation ancestry so paths created and removed
inside a transient group before observer delivery are still attributed to the
canvas. A red/green regression covers that sequence. After the repair, all three
candidate profile objects exactly matched the original measurements. Diagnostic
instrumentation cannot be combined with `--strict`; timing acceptance uses the
uninstrumented complete input-to-quiet task window.

## Verification

- Native canvas VDOM tests: four passed; incremental canvas tests: three passed.
- Chunk/cache tests: four passed; focused native Clippy passed.
- Release split, precache, identity and size gates passed.
- Browser Studio, UX, touch and explicit SVG paint regression passed.
- Effects: four checks passed on both baseline and candidate after updating its
  stale legend selector to the current labelled group and visible controls.
- Profiler/gate tests: seven passed after transient-ancestry repair.
- Formatting and diff whitespace checks passed.

Evidence is local under `/tmp/opencode/svg-round3-*`: alternating JSON results,
separate diagnostic profiles, release log, functional logs and screenshots.

## Next decision

Retain the smaller mutation volume and the demonstrated key/paint correctness
fixes, but do not count them as meeting the latency target. Remaining connected
ID/Strand updates are meaningful. Stable origin identity and broader reconciliation
could further reduce remounts, but require preserving order, current metadata,
hover handlers and topology joins/splits. Profile that cost against geometry
generation before expanding the renderer interface; full-detail geometry reuse
remains the largest separate opportunity for large Designs.
