# Current-source round-two verification — 2026-11-02

**Release `900b380b014fa98d`: strict Clippy, release gates and functional checks
pass. Strict performance acceptance still fails.** The isolated small replay
passes the longest-task gate but misses the paint budget. No budgets were changed.

## Environment and scope

- Current dirty working tree; build metadata identifies bytes, not a clean commit.
- Rust 1.99.1 / dx 0.7.10 through devenv; pinned `/usr/local/bin/bun` 1.4.0;
  Nix Chromium 156.0.8078.73; 1366×768; CPU ×4 proxy plus ×1 in full replays.
- `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
  CARGO_INCREMENTAL=0`; existing `target` reused, no target duplication.
- Browsers ran sequentially after compilation, without competing builds/browser
  runs. Native verification resumed only after the browser measurements finished.
- This pass owns three simple Rust lint repairs, `perf.ts` diagnostics/readiness
  repair, and documentation. Existing broad performance changes were retained.
- No baseline workflow rerun or alternating small A/B was performed. Earlier
  `8f1e306dd9f0cc09` / `9723f2da4238361d` results are historical context only;
  this report makes no causal speedup claim against those runs.
- Evidence prefix: `/tmp/opencode/perf-next-r2-`. Raw JSON preserves unrounded
  values; tables below round milliseconds to one decimal. Runner durations in
  `*-status.json` include up to 15 seconds of polling delay.

## Build and verification

| Check | Result |
|---|---|
| `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings` | PASS |
| `apps/knotwork-app/scripts/web-release.sh` | PASS |
| Split / precache / identity | 23,498 data symbols, none share bytes; 23 entries |
| Size gates | All three PASS; initial 7.33 MB raw / 1.93 MB brotli; all Wasm 4.78 MB gzip |
| Bun gate/task/workflow/CSS tests | 20 passed, 9,488 assertions |
| Focused native Trash tests | 3 passed |
| `cargo fmt --all -- --check`, `git diff --check` | PASS |

Clippy first flagged `large_enum_variant` and `single_match` in `derive.rs`, then
`items_after_test_module` in `scene.rs`. Repairs box `SceneDisposal`, use `if let`
for the single successful unwrap, and move the unchanged disposal test module to
the end. No lint allowances were added. The first focused native test invocation
omitted `--features tokio/rt` and could not compile existing lifecycle tests;
the corrected invocation passed. Both logs are retained.

Public directory: `target/dx/knotwork-app/release/web/public`. Main Wasm is 7,060,041
bytes raw / 2,657,663 gzip / 1,887,729 brotli. The existing dx split/debug-symbol
warning remains in the successful build log. About 7.4 GiB remained available;
the summary records sampled disk values and the provenance JSON hashes public
bytes and the dirty source snapshot.

## All five evidence areas

| Area | Exact result |
|---|---|
| Isolated small15, strict | 15 valid samples, no errors; paint p90 **123.3 ms FAIL** (<100); longest task **94 ms PASS** (≤100) |
| Full repeated cycle9, strict | 54 toggles + 6 resizes valid, zero timeouts/exceptions; **6 failed gates** |
| Full distinct-Pivot walk9, strict | 54 toggles + 6 resizes valid, zero timeouts/exceptions; **5 failed gates**; all 6 history checks pass |
| Functional Studio / SVG / CSS | **33/33**, **9/9**, **12/12** pass |
| Workflow candidate, runs3 strict | **106/106 valid samples**, 0 errors, **183 budget overruns**; memory plateau passes |

The three timing replays and workflow run exit 1 because acceptance fails.
Functional processes exit 0. All measured resizes/toggles reached full-stage idle;
there were no reported no-op edits, stuck progress states or canvas alerts in
the final full runs. This is completion evidence, not proof of smooth progress
animation. Browser long tasks and scheduler synchronous-segment diagnostics are
different clocks.

### Small15

Paint median/p90/max: **113.8 / 123.3 / 158.6 ms**. Median derive **34.7 ms**,
commit **72.6 ms**, pre-DOM time outside derive **37.5 ms**, post-DOM **41.2 ms**.
No ≥50 ms post-paint long task was recorded. The 94 ms longest-task pass is
specific to this replay; walk9 below includes a 104 ms small-toggle task.

### Final full runs, CPU ×4

| Workload | Paint median / p90 / max | Longest toggle task | Resize paint / longest task |
|---|---:|---:|---:|
| Cycle 20×20 | 104.6 / 112.5 / 132.2 | 79 | 446.0 / 284 |
| Cycle 200×200 | 4235.9 / — / 4790.1 | 85 | 5725.3 / 120 |
| Cycle 199×200 | — / — / 6122.9 | 66 | 6224.8 / 153 |
| Walk 20×20 | 111.7 / 127.3 / 152.0 | 104 | 455.0 / 304 |
| Walk 200×200 | 4408.7 / — / 4812.9 | 78 | 5687.1 / 110 |
| Walk 199×200 | — / — / 5253.3 | 72 | 5608.1 / 98 |

Cycle fails all three paint gates and all three resize-inclusive task gates.
Walk fails all three paint gates and the small/200×200 task gates; its 199×200
task gate passes. Cold interactive passes at **3146.5 / 3033.3 ms** respectively
(10 Mbit/s, 40 ms RTT). CPU ×1 results remain in the full JSON and logs.

First geometry paint is diagnostic, not final-paint acceptance. CPU ×4 median /
maximum: cycle 200×200 **476.2 / 667.0 ms**, cycle 199×200 **503.4 / 594.4 ms**;
walk 200×200 **464.9 / 689.3 ms**, walk 199×200 **432.0 / 712.8 ms**.
All six walk Undo/Redo checks restore exact geometry and palette colours.

### Harness repair and stage diagnostics

`perf.ts` reads `data-derive-timings` in a separate CDP evaluation **after** each
measurement promise resolves. All 120 final resize/toggle samples have payloads.
Older releases return `null`. Collection does not extend the measurement window.

Two preliminary walk runs exposed negative commit times: **−0.3 ms** on CPU ×1
199×200 resize in the first, then a different resize in the retry. The general
MutationObserver accepted pending inspector/focus mutations between arming and
the actual input. It now ignores records while the input start is unset, as the
geometry observer already did. Clock definitions, quiet tails and budgets remain
unchanged. Both full workloads were rerun with the corrected harness and passed
sample validity. Preliminary attempts remain as `walk9` and `walk9-retry`; only
`cycle9-final` and `walk9-final` are the final full evidence.

CPU ×4 stage medians, ordered Scaffold / Knot / layout / list:

| Workload | Compute ms | Pause wait ms | Yields by stage | Publications by stage |
|---|---|---:|---|---|
| Cycle 20×20 | 0.5 / 0.6 / 21.0 / 9.1 | 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| Cycle 200×200 | 17.2 / 57.2 / 1877.1 / 1343.6 | 874.7 | 2 / 2 / 177 / 142 | 1 / 0 / 24 / 15 |
| Cycle 199×200 | 16.7 / 56.2 / 2307.0 / 1626.0 | 1000.1 | 2 / 2 / 206 / 163 | 1 / 0 / 28 / 17 |
| Walk 200×200 | 18.7 / 55.6 / 1949.1 / 1370.0 | 916.0 | 2 / 2 / 178 / 148 | 1 / 0 / 25 / 16 |
| Walk 199×200 | 15.5 / 45.3 / 2056.5 / 1340.0 | 695.2 | 2 / 1 / 202 / 142 | 1 / 0 / 24 / 15 |

These are independently calculated medians, not an additive decomposition of a
median sample. Small synchronous derivations have zero slow-scheduler counters.
Wait includes host scheduling/rendering/input, not just timer overhead. Scheduler
wall excludes later Trash/DOM completion. Layout/list compute dominates large
edits; final-paint failure cannot be explained solely by pause waits. Publication
callback time is 0.4–1.2 ms median on the large workloads, but excludes downstream
render work and cannot establish the cost of each signal notification.

### Workflow details

Initial large Free graph adoption: median first-ready/completion **2246.2 /
3128.0 ms**, maximum task **876 ms**. Vertex movement **819.4 / 1997.1 ms**, task
**434 ms**; Undo **773.7 / 1926.0 ms**, task **453 ms**; Redo **805.9 / 1982.3 ms**,
task **527 ms**. Churn adoption reaches **942 ms** tasks. Completion includes the
quiet tail and is not derive time.

| 200×200 gesture | fps | Frame p95 ms | Longest task ms |
|---|---:|---:|---:|
| Pan at Skeleton | 60.00 | 16.7 | 0 |
| Zoom into detail | 24.46 | 100.0 | 430 |
| Pan at detail | 49.00 | 33.4 | 0 |
| Zoom to Skeleton | 27.15 | 83.4 | 295 |

Both zoom transitions fail cadence and task budgets; both pan windows pass.
Visible Crossing paths transition **0 → 65 → 0**. rAF is a cadence proxy, not a
compositor presentation measurement.

Large Export settings pass (maximum task **50 ms**), but first opening reaches
**129 ms**. Large Print opening/settings reach **197 / 200 ms** tasks. Small
Export opening/settings reach **396 / 302 ms**, small Print **521 / 178 ms**;
small Print opening also misses first-ready at **561.7 ms**. Small previews
changed/decoded; large previews were explicitly deferred.

Nine churn cycles, first three discarded: post-GC JS used-heap range **57,552
bytes**, slope **11,180.57 bytes/cycle**; Wasm capacity constant **371,654,656
bytes**, zero range/slope. Both plateau gates pass. These are JS retention and
Wasm capacity, not live Rust allocation/RSS or unlimited-duration leak evidence.

## Reproduction and evidence

Set `CHROME=/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium`.
Run the following sequentially with `/usr/local/bin/bun`, using
`target/dx/knotwork-app/release/web/public` as `<public>`:

```sh
bun apps/knotwork-app/tests/e2e/perf-small.ts <public> --runs 15 --strict --json /tmp/opencode/perf-next-r2-small15.json
bun apps/knotwork-app/tests/e2e/perf.ts <public> --runs 9 --strict --json /tmp/opencode/perf-next-r2-cycle9-final.json
bun apps/knotwork-app/tests/e2e/perf.ts <public> --walk --runs 9 --strict --json /tmp/opencode/perf-next-r2-walk9-final.json
bun apps/knotwork-app/tests/e2e/studio.ts <public>
bun apps/knotwork-app/tests/e2e/svg-paint.ts <public>
bun apps/knotwork-app/tests/e2e/css-input-toggle.ts <public> --json /tmp/opencode/perf-next-r2-css-input-toggle.json
bun apps/knotwork-app/tests/e2e/perf-workflows.ts <public> --label round2-900b380b014fa98d --cpu 4 --runs 3 --strict --json /tmp/opencode/perf-next-r2-workflows.json
```

Each invocation has a corresponding prefixed `.log`, `-status.json` and disk
sample log. Studio evidence is `/tmp/opencode/perf-next-browser/studio`.
`perf-next-r2-summary.json` includes every failed workflow gate and summarized
diagnostics; `perf-next-r2-provenance.json` and `perf-next-r2-source.diff` identify
the tested tree/public bytes. No commits were made.
