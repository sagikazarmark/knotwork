# UI small-edit and workflow follow-up — 2026-11-04

**Partial implementation; overall performance acceptance remains unmet.**

## Changes owned by this pass

- `ui/canvas.rs`: dense decorative Pivot overlays use batches of 64 exact SVG
  circles encoded as arc subpaths. All visible Pivots remain represented. Compact
  overlays retain individual IDs; hit testing and keyboard navigation remain
  model-based. A native geometry regression checks count and rounded bounds.
- `ui/design_panel.rs`: separate the size draft form from fixed Grid controls;
  memoize Source-kind and fixed-control inputs. Resize dispatch yields one task
  after draft reconciliation and rejects a superseded generation or Document
  revision before applying it.
- No budgets, first-sample policy, Design size limits or geometry completion
  semantics were changed. No controller/history colour hooks were edited.

## Build and evidence

HEAD started clean at `a0d4a1b`. No compiled public tree survived restart. The
baseline dx build completed before concurrent history edits; native release
postprocessing then failed on the temporarily missing `Derived.colour_position`.
Its web bytes were preserved and precache metadata generated separately:

- Baseline: `/tmp/opencode/ui-baseline-public`, `21a3d36eb331e3f9`.
- Candidate: `/tmp/opencode/ui-candidate-public`, `b31c6edf20d8ec9c`.

The **one candidate release build passed** the pinned release script, split gate
(23,764 data symbols), validation and all three size gates. Initial payload:
7.44 MB raw / 1.95 MB Brotli; all Wasm 4.85 MB gzip. Candidate includes concurrent
renderer shared-path and history-colour work; timings are integrated, not a
UI-only attribution. Rust 1.99.1, dx 0.7.10, Bun 1.4.0, cargo-about 0.9.0.
Build used devenv, `/usr/local/bin` first, debug 0, incremental 0, jobs 1.

Chromium 156.0.8078.79 from Nix, 1366×768, CPU ×4. Profiles and raw JSON are
`/tmp/opencode/ui-*`; coordination notes are `ui-perf-status.md`. Several early
runs overlapped other agents' native builds despite status announcements and
must not support speedup claims. Later commands waited for Cargo/rustc/native
perf processes to exit; continuous process isolation was not recorded.

## Measurements

All small15 runs retain the first sample and use the unchanged strict gates.

| Run | Median / p90 / max final paint, ms | Longest task | Result |
|---|---:|---:|---|
| Candidate A | 77.9 / 88.2 / 112.7 | 81 | PASS |
| Candidate B | 72.1 / 85.1 / 103.3 | 80 | PASS |
| Final baseline | 77.1 / 85.7 / 114.9 | 75 | PASS |

Both candidate runs pass, but the final baseline also passes. This does **not**
establish reliable improvement or margin across workflows. The full perf3 replay
has small p90 **125.8 ms** and a small resize task **188 ms**, so small acceptance
is still variable. CPU ×4 large toggle median **2893.8 ms** and long-Strand maximum
**3486.1 ms** remain above 500 ms. CPU ×1 large median is **647.6 ms**. Full replay
samples are valid, zero errors, strict exit 1.

Workflows3: **106/106 valid samples, zero errors, 13 budget overruns**, strict
exit 1. Baseline workflows1 had 90/90 valid samples and 17 overruns, but these
different run counts are not a paired acceptance comparison.

| Candidate workflow | Maximum measured task, ms |
|---|---:|
| Initial Free graph adoption | 119 |
| Churn Free graph adoption | 174 |
| Churn Grid adoption | 83 |
| Small Export opening | 98 |
| Small Print opening | 141 |
| Small Print settings | 125 |
| Large Export / Print opening | 82 / 85 |

Grid200 adoption completion **5799 ms** exceeds its 5000 ms gate; first-ready
960.6 ms passes. All gesture gates pass. JS plateau passes (26,012-byte tail
range, 5226 bytes/cycle slope); Wasm capacity remains 313,982,976 bytes across
the six post-warmup samples. All small previews decode; large previews explicitly
defer. Artifact download and OS printing are outside the performance windows.

## Profile findings

Baseline modal `checkVisibility` forces style recalculation over roughly 3,800
elements; one Export recalculation alone took 102.6 ms. Removing root-modal or
all `:has()` selectors diagnostically did not eliminate it. Those CSS probes
were not shipped. Pivot batching reduces the candidate modal restyle population
to roughly 3,000, but substantial style work remains (candidate Export profile
97.6 ms). Resize still has a 136.6 ms task in its targeted instrumented profile;
splitting the form is insufficient. Free adoption also retains a 133.9 ms task
after initial modal work. These are profiling runs, not acceptance timings.

## Verification

- Native canvas tests: **18 passed, 3 timing diagnostics ignored**; includes
  exact path/raster retention and provisional/final canvas behaviour.
- Native performance contracts **7**, SSR **2**, Studio shell **5** passed.
  Use `--no-default-features --features tokio/rt`; an initial invocation without
  `tokio/rt` failed to compile the pre-existing runtime-dependent tests.
- Browser Studio **33**, touch **17**, Free graph **13**, SVG paint **9**,
  accessibility focus **19** passed.
- Studio verifies size changes and Undo/Redo, retained drafts, guarded adoption,
  route canvas identity, focus and responsive layouts. Touch verifies actual
  Pivot edits, pinch/pan, pen and palm rejection. Free graph verifies an SVG
  Artifact download. SVG paint verifies complete attributes and restoration.
- `git diff --check` passed. This pass did not run full-workspace tests or strict
  Clippy; other agents' results are not claimed here.

Remaining: reliably sub-100-ms small edits; bound initial resize, Free inspector
replacement and Print preparation/style tasks; large full-detail completion.
The two passing small15 runs alone do not close those targets.
