# Integrated targets 1–5 verification — 2026-11-02

**Candidate `015492610df49966` passes workspace tests, strict Clippy, release
build gates and functional browser checks. Performance acceptance still fails.**
Small15 median is below 100 ms, but its **117.8 ms p90 fails** the strict <100 ms
goal. Large final-paint latency remains several seconds. No budgets were relaxed.

## Provenance and isolation

- Integrated dirty working tree, all target agents finished. No commits made.
- Public directory: `target/dx/knotwork-app/release/web/public`; served build metadata
  and worker identity: **015492610df49966**.
- Rust **1.99.1**, dx **0.7.10**, Bun **1.4.0**, cargo-about **0.9.0**. Release
  tool pins were checked by `web-release.sh`. `/usr/local/bin` precedes devenv's
  PATH; cargo-about remains available through devenv.
- Nix Chromium **156.0.8078.73**, performance viewport **1366×768**, CPU ×4
  proxy; full cycle/walk also collect CPU ×1. This browser is the explicitly
  recorded local Nix build, not the CI Playwright revision.
- Every Cargo invocation used `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1`.
  Release additionally set `CARGO_PROFILE_RELEASE_DEBUG=0` and
  `CARGO_PROFILE_WASM_RELEASE_DEBUG=0`. Existing target/release caches reused.
- Builds and browsers ran serially. No competing builds or browsers were running
  during timing; process inspection preceded small15. Final native verification
  resumed only after workflow timing finished. No main/baseline timing run.
- Evidence prefix **`/tmp/opencode/perf-next-r3-`**. `summary.json` retains
  aggregate numbers and failed gates; `provenance.json` hashes public bytes,
  tracked/untracked source, HEAD and `source.diff`. Raw JSON retains unrounded
  samples. Each command has `.log`, `-status.json` and `-disk.jsonl` evidence.
  Runner elapsed times include up to 15 seconds of polling delay.
- Minimum sampled free disk **23,678,365,696 bytes** (about 22.1 GiB). No additional
  cache cleanup or duplicated target directory was needed.

## Verification

| Check | Result |
|---|---|
| `cargo test --locked --workspace --all-features` | **1,376 passed, 0 failed, 4 existing ignored** |
| `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings` | PASS |
| `cargo fmt --all -- --check`; `git diff --check` | PASS |
| Actual `apps/knotwork-app/scripts/web-release.sh` | PASS |
| Split/precache | 23,641 data symbols, none share bytes; 23 entries |
| Size gates | All 3 PASS: initial 7.37 MB raw / 1.94 MB brotli; all Wasm 4.82 MB gzip; main 1.90 MB brotli |
| Bun regression helpers (6 files) | 27 passed, 9,517 assertions |
| Studio | 33/33 PASS (log repeats the 33 results in its summary) |
| SVG paint | 9/9 PASS |
| CSS/input-toggle | 12/12 PASS, identical tested DOM paint/raster and native toggle styles |
| Free graph tracer | 13/13 PASS |
| Touch | 17/17 PASS |
| UX polish | 20/20 PASS |

The final workspace run is `workspace-tests-verified` (exit 0), after both lint
repairs. The earlier `workspace-tests-final` also passed. Existing Free UI tests
pass, including bounded initial mount, viewport culling/focus and static-path
reuse. Screen cooperative/synchronous SVG equality, Print content/path reuse,
glyph replacement invalidation, complete Scene parity, geometry reuse and
DisplayList index reuse all pass. The successful release retains dx's existing
wasm-split/debug-symbol warning; it is recorded in the build log.

### Integration repairs and rejected attempts

1. **Output test readiness (`tests/ux_output.rs`).** Initial workspace execution
   failed `print_buttons_follow_active_validity_and_footer_dom_order`: it expected
   enabled actions immediately after mounting the now-debounced preview. Replaced
   the immediate expectation and fixed 170 ms sleep with bounded polling of the
   actual footer readiness. Invalid input still disables both actions; direct
   dispatch still cannot print an invalid draft; corrected input prints once.
   Focused 10-test suite and both full reruns pass.
2. **Strict lint repairs in owning tests.** Collapsed nested `if let`/`if` in
   `core/export.rs` and `knotwork-geom/src/layout.rs`. All original equality and cache
   identity assertions retained; no lint allowance added.
3. **Free graph browser creation (`tests/e2e/free_graph.ts`).** The old script
   could attempt Source selection before the creation dialog became interactive,
   silently ignore an unclicked control, then cascade. It now waits for visible
   controls, asserts Source selection, and completes guarded replacement. Its
   later Grid playback setup now explicitly selects and creates a Grid through
   the current New dialog. All topology, export, wheel, Flip/fix and playback
   assertions remain and pass.
4. **Workflow focus setup (`tests/e2e/perf-workflows.ts`).** First run collected
   43 samples then timed out focusing vertex 0 during the second churn cycle.
   Inspector disclosure can restore focus after setup rendering. A 150 ms setup
   settle precedes canvas focus; the harness asserts active canvas and the Move
   tool before Home. This is outside timing windows. The complete rerun passes
   all 106 sample-validity checks and all nine churn cycles. Singular
   `data-vertex="0"` remains a focused-overlay assertion after Home; static
   batched vertices are not treated as singular nodes.
5. Initial Bun helper invocation lacked `CHROME`; two browser-backed SVG helper
   tests could not launch. Corrected invocation passes all 27 tests. This was an
   environment failure, not a suppressed test.

Failed attempts remain in evidence: `workspace-tests`, `clippy`, `clippy-final`,
`bun-tests`, `free-graph`, and `workflows`. Final evidence uses
`workspace-tests-verified`, `clippy-verified`, `bun-tests-final`,
`free-graph-retry`, and **`workflows-final`**. The first workflow JSON is invalid
partial evidence and must not be used for acceptance.

## Final candidate performance

| Replay | Validity | Strict acceptance |
|---|---|---|
| Small15 | 15 samples, 0 errors | Paint p90 **117.8 ms FAIL**; longest task **92 ms PASS** |
| Cycle9 | 54 toggles + 6 resizes, 0 errors/timeouts | 6 failed gates |
| Walk9 | 54 toggles + 6 resizes, 0 errors/timeouts | 5 failed gates; all 6 history checks pass |
| Workflows3 | **106/106**, 0 errors, 9 churn cycles | **30 budget overruns**; memory plateau passes |

All four strict timing invocations exit 1 for acceptance. Cycle/walk samples
reach full-stage idle; all 120 resize/toggle samples have derive diagnostics.
All six walk Undo/Redo checks restore exact geometry and palette colours.
No no-op edits, stuck progress states or runtime exceptions were reported by
the final runs. Output workflow checks decode changed small previews and verify
explicitly deferred large previews; no output readiness predicate repair was
needed for this candidate.

### Small15 (CPU ×4)

Paint **min / median / p90 / max: 84.6 / 96.5 / 117.8 / 126.6 ms**.
Median derive **35.3 ms**, commit **66.9 ms**, pre-DOM outside derive **32.2 ms**,
post-DOM **30.0 ms**. Longest task **92 ms**; no ≥50 ms post-paint task recorded.
The median does not satisfy the p90 acceptance rule on its behalf.

### Cycle and distinct-Pivot walk (CPU ×4)

Milliseconds; longest edit-task gates include resizes as well as toggles.

| Workload | Paint median / p90 / max | Longest toggle task | Resize paint / longest task |
|---|---:|---:|---:|
| Cycle 20×20 | 87.4 / **100.0** / 132.1 | 82 | 457.4 / 301 |
| Cycle 200×200 | 3906.0 / 4070.2 / 4217.7 | 72 | 5888.2 / 125 |
| Cycle 199×200 | 4425.7 / 4547.2 / 5055.7 | 57 | 4972.7 / 154 |
| Walk 20×20 | 104.7 / 122.4 / 122.9 | 90 | 464.0 / 293 |
| Walk 200×200 | 4338.2 / 4717.7 / 5107.0 | 75 | 6574.4 / 101 |
| Walk 199×200 | 4033.0 / 4423.7 / 4549.1 | 66 | 5745.8 / 96 |

Cycle small p90 is **exactly 100** in raw JSON and fails **<100**, not a rounding
artifact. All three paint gates fail in both runs. Cycle fails all three
resize-inclusive task gates; walk passes only the 199×200 task gate.
Cold interactive passes: cycle **2936.4 ms**, walk **3127.1 ms**, with 10 Mbit/s,
40 ms RTT. Warm interactive: **761.3 / 835.5 ms**.

First geometry paint is diagnostic, not final-paint acceptance. Median/max:
cycle 200×200 **423.8 / 628.9 ms**, cycle 199×200 **433.7 / 438.3 ms**;
walk 200×200 **431.2 / 715.9 ms**, walk 199×200 **453.4 / 629.1 ms**.
CPU ×4 layout/list compute medians are respectively **1721.2 / 1298.0**,
**2063.9 / 1418.8**, **1890.5 / 1435.6**, **2008.8 / 1281.2 ms**.
Large total compute remains substantial despite bounded toggle tasks.

CPU ×1 paint median/p90/max:

| Workload | Cycle | Walk |
|---|---:|---:|
| 20×20 | 21.1 / 27.5 / 31.7 | 24.0 / 28.2 / 35.4 |
| 200×200 | 818.8 / 845.2 / 851.7 | 855.0 / 884.7 / 904.9 |
| 199×200 | 845.6 / 861.7 / 862.5 | 904.6 / 941.3 / 984.7 |

### Workflow results (CPU ×4)

Times are median first-ready / median completion / maximum task, ms. Completion
includes the 400 ms quiet tail; first-ready for dialogs means usable settings,
not completed preview generation. Zero task means no ≥50 ms Long Tasks entry.

| Workflow | First ready / completion / task |
|---|---:|
| Initial large Free graph adoption (3) | 370.3 / 1179.6 / **144** |
| Vertex movement (3) | 155.4 / 860.1 / 0 |
| Undo (3) | 143.4 / 859.8 / 0 |
| Redo (3) | 149.3 / 859.6 / 0 |
| Churn movement (36) | 122.9 / 820.2 / 0 |
| Churn Free adoption (9) | 250.9 / 1059.2 / **224** |
| Churn 20×20 adoption (9) | 411.3 / 760.7 / **349** |
| Large Export opening | 203.5 / 660.6 / **134** |
| Large Export settings (3) | 30.6 / 580.0 / 0 |
| Large Print opening | 155.1 / 661.1 / **102** |
| Large Print settings (3) | 33.9 / 579.2 / 0 |
| Small Export opening | 241.3 / 1142.7 / **207** |
| Small Export settings (3) | 38.2 / 864.8 / 72 |
| Small Print opening | 169.8 / 1044.2 / **201** |
| Small Print settings (3) | 53.3 / 630.6 / 0 |

All movement/history and dialog-setting samples pass their workflow budgets.
The 200×200 adoption completion **6658.7 ms** fails its 5000 ms default.

| 200×200 gesture | fps | Frame p95 ms | Longest task ms |
|---|---:|---:|---:|
| Pan at Skeleton | 60.00 | 16.8 | 0 |
| Zoom into detail | **28.20** | 83.4 | **514** |
| Pan at detail | 55.36 | 33.3 | 0 |
| Zoom to Skeleton | 30.17 | 100.0 | **294** |

Both pans pass. Zoom-in fails cadence and task; zoom-out passes cadence/p95 but
fails task. rAF is a cadence proxy, not compositor presentation evidence.

Memory: nine cycles, first three discarded. Post-GC JS used-heap tail range
**32,456 bytes**, slope **6,190.29 bytes/cycle**; Wasm capacity constant
**372,899,840 bytes**, zero range/slope. Both plateau gates pass. These measure
retained JS and Wasm capacity, not live Rust allocations or RSS.

## Coordination handback

- **Target 1 / small UI:** <100 ms p90 remains unmet; isolate the remaining
  derive, pre-DOM and post-DOM costs rather than accepting the passing median.
- **Target 2 / geometry:** large layout/list compute and final paint remain far
  above 500 ms. First geometry paint and task slicing do not replace that gate.
- **Target 3 / Free UI:** movement/history budgets pass; adoption still exceeds
  the 100 ms task budget, including replacement during churn.
- **Target 4 / output:** settings now pass; first/reopened dialogs still exceed
  the task budget. Cooperative/synchronous output equivalence tests pass.
- **Target 5 / measurement:** complete workflow evidence is valid after focus
  setup repair. Zoom transitions and small-Grid replacement are remaining task
  hotspots. These are measured windows, not profiler-proven internal attribution.

Earlier round-two results are historical context, not a same-harness isolated
A/B speedup claim. All fixes in this coordinator pass are test/harness repairs;
no production behavior was changed here.

## Reproduce

Run sequentially from the repository root, with a 900,000 ms outer timeout for
Cargo/build commands:

```sh
devenv shell -- env CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo test --locked --workspace --all-features
devenv shell -- env CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
devenv shell -- bash -c 'export PATH="/usr/local/bin:$PATH" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_WASM_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1; exec sh apps/knotwork-app/scripts/web-release.sh'
export CHROME=/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium
export E2E_TMP=/tmp/opencode/perf-next-r3-browser
public=target/dx/knotwork-app/release/web/public
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-small.ts "$public" --runs 15 --strict --json /tmp/opencode/perf-next-r3-small15.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf.ts "$public" --runs 9 --strict --json /tmp/opencode/perf-next-r3-cycle9.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf.ts "$public" --walk --runs 9 --strict --json /tmp/opencode/perf-next-r3-walk9.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-workflows.ts "$public" --label integrated-015492610df49966 --cpu 4 --runs 3 --strict --json /tmp/opencode/perf-next-r3-workflows-final.json
```

Functional invocations and the release-serving UX wrapper are recorded verbatim
in the corresponding status JSON. The local summary/provenance generator is
`/tmp/opencode/perf-next-r3-summary.py`.
