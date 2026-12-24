# Final reviewed five-target verification — 2026-11-03

**Release `ab23724081558a58`: native/build and requested functional checks PASS;
overall performance acceptance FAIL.** The verification campaign finished, but
the five targets are **not all complete**. Small-toggle acceptance is variable,
large final paint remains above budget, and adoption/resize/output tasks still
exceed 100 ms. This pass made no production changes, lint repairs, test repairs,
budget changes or commits.

## Exact requested target matrix

This numbering supersedes the category mapping in the earlier reports.

| Target | Final reviewed result |
|---|---|
| **1 — Small** | **FAIL acceptance.** Isolated small15 A/B p90 **98.6 / 103.5 ms**, longest task **111 / 75 ms**: neither run passes both gates. Full cycle/walk small p90 **108.8 / 91.5 ms**. Fresh baseline p90 **149.2 ms** demonstrates improvement, not acceptance. |
| **2 — Make distinct long-Strand edits consistently faster** | **Implemented, with measured improvement.** Fresh matched walk9 versus `8f1e`: CPU ×4 long-Strand median **5613.8 → 3573.0 ms (36.4% lower)**; ×1 **1108.4 → 687.0 ms (38.0% lower)**. Earlier repeated **24.7% / 27.5%** reductions versus `a2b7` support the direction of improvement, with a different baseline. Canonical segment-local computation retains exact cached/fresh parity and an independent numerical oracle. |
| **3 — Reduce large-Design full-detail completion** | **Improved, but FAIL <500 ms acceptance.** Current walk15 medians are **3026.6 / 3590.2 ms** at CPU ×4. Explicit display detail removes unused RibbonEdges while preserving complete DisplayLists, hit geometry, Tool issues and bounds; Full remains the default for Artifacts. Reduced Scenes cannot enter incompatible physical consumers. Further progress requires reducing full-list reconstruction and remaining global geometry work, not relabeling Skeleton readiness as completion. |
| **4 — Long tasks** | **FAIL.** Small resize tasks **209 / 205 ms**; isolated toggle A **111 ms**; initial/churn Free graph adoption **139 / 191 ms**; small Export/Print opening **125 / 140 ms**, one Print setting **127 ms**. All four gesture task gates now pass (**0 / 0 / 0 / 54 ms**). Workflows have **18 budget overruns**, including two large-adoption latency gates. |
| **5 — Coverage** | **PASS requested execution/evidence coverage, not universal acceptance.** Full workspace/all-features tests, strict Clippy, pinned release, two small15 runs, cycle15, walk15, workflows3, fresh baseline small15 and matched walk9, and all seven requested functional suites completed. **106/106 workflow samples**, zero errors, nine churn cycles, JS/Wasm plateau PASS. Eight native tests remain explicitly ignored by the normal suite. |

## Verification

| Check | Result |
|---|---|
| `cargo test --locked --workspace --all-features` | **1,405 passed, 0 failed, 8 ignored**, complete rerun exit 0 |
| `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings` | PASS, no lint repairs |
| `cargo fmt --all -- --check`; `git diff --check` | PASS |
| Actual pinned `apps/knotwork-app/scripts/web-release.sh` | PASS; **23,694** data symbols, none share bytes; **23** precache entries |
| Release size gates | **3/3 PASS**: initial **7.40 MB raw / 1.95 MB brotli**; all Wasm **4.83 MB gzip**; main **1,905,688 bytes brotli** |
| Studio / Free graph / touch / UX polish | **33 / 13 / 17 / 20 PASS** |
| SVG paint / CSS-input-toggle equivalence | **9 / 12 PASS** |
| `a11y_focus.ts` | **19/19 PASS**, including hidden/inert target changes, immediate modal focus repair, and excluded-ancestor scan avoidance |
| Bun regression helpers | **27 passed, 0 failed**, 9,517 assertions across six suites |

The first full test attempt hit the **900-second outer timeout** after compilation,
while `knotwork-fab`'s `property::validation_never_panics` was running. No assertion
failure was logged. That interrupted log is retained and is not counted as a pass.
The complete rerun used a 2,400-second allowance and exited 0 after **330 seconds**.
The eight ignored tests are five native UI timing diagnostics, the lifecycle
browser-focus test, native clipboard, and the release-only renderer timing test.
The requested standalone accessibility fixture ran separately; it is not claimed
as execution of the ignored lifecycle test.

### Full-detail and reviewer regression coverage

The full suite includes **11 Screen-detail integration tests** across app (4),
geometry (4) and fabrication (3), plus **22 renderer SVG tests**. Coverage includes:

- Entire reduced Scene equality to Full after removing only `RibbonEdge`, exact
  bounds, cached/checkpoint layouts, unchanged Full JSON, and less flatten work.
- Complete editor DisplayList equality, hover centrelines, Tool issues,
  Finished/Skeleton/Construction/X-ray and Style transitions, and stale-job rejection.
- Physical Scene entry points, layered/DXF conversion including Plotter Draw,
  forced export and Laser SVG guards; Full layered paths/DXF byte parity.
- `painted_reuse_can_be_activated_or_replaced_after_any_step`: activation after
  an uncached Crossing, activation/replacement across every builder step, exact
  DisplayList and SVG parity; reuse across edits, metadata refresh and cancellation.
- Canvas culling/order/identity tests and zoom quiet-timer cancellation/restoration.

The source-derived `a11y_focus.ts` fixture needs no public-directory argument. The
other functional suites use the preserved release; UX is served at an explicit
URL because `ux_polish.ts` accepts a URL, not a public directory. CSS equivalence
is a diagnostic functional run; no CSS overrides/profilers were enabled during
performance acceptance.

## Small15: fresh candidate A → baseline → candidate B

Same current harness, Chromium, 1366×768 viewport, CPU ×4, 15 samples, serialized:

| Build/run | Final-paint median / p90 / max, ms | Longest task, ms | Strict result |
|---|---:|---:|---|
| Candidate A `ab23724081558a58` | 85.7 / **98.6** / 151.0 | **111** | FAIL task |
| Baseline `8f1e306dd9f0cc09` | 134.3 / **149.2** / 165.5 | 95 | FAIL paint |
| Candidate B `ab23724081558a58` | 91.7 / **103.5** / 110.9 | 75 | FAIL paint |

Candidate medians are **36.2% / 31.7% lower**, p90 **33.9% / 30.6% lower** than
the baseline. All three have zero errors and no post-paint ≥50 ms tasks. Gates
remain p90 **<100 ms** and longest task **≤100 ms**. The earlier **95.6 / 89.5 ms**
passing p90 pair belongs to `a2b7b764a2c62665`; it is not this release's result.

## Cycle15 and distinct-Pivot walk15

Each replay contains **90 toggles + 6 resizes**, across CPU ×4 and ×1. All samples
are valid, have full-stage idle and candidate derive diagnostics, and report zero
errors. Strict exits are **1**: cycle fails **6** gates, walk **3**. CPU ×4, ms:

| Workload | Final-paint median / p90 / max | Longest toggle task | Resize paint / task |
|---|---:|---:|---:|
| Cycle 20×20 | 93.8 / 108.8 / 138.0 | 97 | 461.5 / **209** |
| Cycle 200×200 | 3440.1 / 3764.2 / 3984.9 | 73 | 6194.4 / **124** |
| Cycle 199×200 | 3750.3 / 4031.7 / 4033.9 | 70 | 4009.5 / **130** |
| Walk 20×20 | 86.0 / 91.5 / 93.0 | 65 | 463.3 / **205** |
| Walk 200×200 | 3026.6 / 3094.8 / 3341.4 | 65 | 5106.0 / 91 |
| Walk 199×200 | 3590.2 / 4074.9 / 4263.8 | 74 | 5052.7 / 95 |

CPU ×1 large final-paint medians are **619.8 / 766.7 ms** (cycle) and
**643.2 / 730.0 ms** (walk). CPU ×4 first-geometry paint medians **411–434 ms**
are diagnostic only. Cold interactive **3060.9 / 2910.9 ms PASS**, warm
**821.4 / 761.6 ms**. Cold ×4 uses 10 Mbit/s and 40 ms RTT.

All six walk15 history checks restore geometry and full-stage idle. **Undo palette
equality is false for 20×20 and 200×200 at both CPU rates (4/6)**; Redo palette
equality is true in all six. This existing observation is not hidden or repaired;
geometry equality does not prove historical colour equality.

### Fresh matched walk9 against the requested preserved baseline

Order **baseline → candidate**; same harness, nine distinct interior Pivots per
size, CPU ×4 then ×1, **54 toggles + 6 resizes per build**. Both finish with valid
samples, full-stage idle, zero errors and strict exit 1 for performance budgets.

| CPU / workload | Baseline → candidate final-paint median, ms | Reduction |
|---|---:|---:|
| ×4, 200×200 | 5791.1 → 2980.8 | **48.5%** |
| ×4, 199×200 long Strand | 5613.8 → 3573.0 | **36.4%** |
| ×1, 200×200 | 909.1 → 607.9 | **33.1%** |
| ×1, 199×200 long Strand | 1108.4 → 687.0 | **38.0%** |

CPU ×4 long-Strand p90 **6371.4 → 4052.8 ms**, max **6374.5 → 4484.2 ms**.
The older `8f1e` build has **no derive-timing diagnostics** (`null`); candidate
diagnostics are present. Final-paint clocks remain comparable. This is one fresh
paired experiment of integrated releases, not clean main or cache-only attribution.

The [previous repeated matched experiment](perf-five-targets-detail-followup.md#matched-baselinecandidate-walk9-repeated-twice)
against `a2b7` remains evidence for **24.7% / 27.5%** long-Strand median reductions
at ×4. It measured `4373276ba91ee6c1`, before the final UI/reviewer fixes; those
percentages are not relabeled as fresh measurements of this release.

## Workflows3, long tasks and retention

CPU ×4; **106/106 valid samples**, zero errors, **18 budget overruns**. Times below
are median first-ready / completion / maximum task, ms. Completion includes the
**400 ms quiet tail**; zero task means no ≥50 ms Long Tasks entry.

| Workflow | n | Ready / completion / task |
|---|---:|---:|
| Initial Free graph adoption | 3 | 479.0 / 1199.0 / **139** |
| Free graph move / Undo / Redo | 3 each | 189.4 / 819.5 / 0; 154.1 / 821.1 / 0; 174.4 / 819.9 / 71 |
| Churn movement | 36 | 114.1 / 800.3 / 0 |
| Churn Undo / Redo | 9 each | 144.3 / 859.8 / 0; 141.9 / 840.3 / 0 |
| Churn Free graph / Grid adoption | 9 each | 401.1 / 1078.2 / **191**; 317.2 / 899.0 / **107** |
| Large Export / Print opening | 1 each | 170.9 / 680.5 / 91; 133.9 / 661.4 / 83 |
| Large Export / Print settings | 3 each | 27.3 / 580.2 / 0; 33.4 / 580.0 / 0 |
| Small Export / Print opening | 1 each | 180.5 / 1022.0 / **125**; 124.7 / 1022.9 / **140** |
| Small Export / Print settings | 3 each | 39.8 / 920.0 / 65; 47.9 / 620.6 / **127** |

Large Grid adoption misses first-ready **1034.8 >1000 ms** and completion
**6220 >5000 ms**; its task is 86 ms. Small initial Grid adoption has a 101 ms task.
Thus **16 task gates + 2 adoption latency gates** fail. Large output previews are
explicitly deferred; small previews decode and change. Final Artifact downloads
and OS printing are not timed by this harness.

| 200×200 gesture, about 3 seconds | fps / frame p95 ms / longest task ms |
|---|---:|
| Pan at Skeleton | 60.00 / 16.7 / 0 |
| Zoom into detail | 60.00 / 16.7 / 0 |
| Pan at detail | 60.00 / 16.7 / 0 |
| Zoom to Skeleton | 59.00 / 16.8 / 54 |

All gesture gates pass. Actual detail transition **0 → 65 Crossing paths → 0**
is verified. Pan-at-detail ends at its starting viewBox because the trajectory
reverses; the harness verifies at least ten viewBox mutations, rather than treating
equal endpoints as proof of movement. Cadence measures rAF, not compositor
presentation. These workflow results are not a fresh paired gesture comparison.

**Memory plateau PASS**, nine churn cycles, three discarded warmup cycles:

- Post-GC JS tail **3,341,556–3,367,620 bytes**: range **26,064 bytes**, slope
  **5,184.1 bytes/cycle**; limits **16 MiB / 1 MiB per cycle**.
- Wasm capacity **316,932,096 bytes (302.25 MiB)** throughout: range/slope **0**;
  limits **64 MiB / 4 MiB per cycle** are plateau limits, not absolute capacity caps.
- Runtime `RenderReuse` record-data cap remains **64 MiB**, with **512 entries per
  shard** and hash-table/allocator/transient overhead outside the record-data cap.
  No cap was changed. Wasm capacity is a high-water mark, not live cache occupancy;
  RSS/live Rust allocation and indefinite leak freedom are not established here.

## Provenance, disk and reproduction

- Dirty tracked/untracked source manifest SHA-256:
  **`67e882a8422ae22ea7229a4d79adcf371a26f99594e09aa95dccfa10f2040c7a`**.
  `source-before.json` records full HEAD, git status, per-path SHA-256, binary diff
  SHA-256 and baseline public hashes. Source equality was verified across native
  checks and the build. Final `source-after.json` permits only this report to differ.
- Tested candidate **`/tmp/opencode/perf-reviewed-public`** is byte-identical to
  `target/dx/knotwork-app/release/web/public`. Baseline
  **`/tmp/opencode/knot-reuse-final-public8f1e`** is unchanged. Earlier final/detail
  snapshots remain preserved. `provenance.json` hashes both tested public trees.
- Rust **1.99.1**, dx **0.7.10**, Bun **1.4.0**, cargo-about **0.9.0**; actual
  release script checked pins. Chromium **156.0.8078.73**, viewport **1366×768**,
  CPU ×4 proxy; full replays also ×1. This is not a physical Chromebook measurement.
- Native checks use devenv, dev/test debug **0**, jobs **1**, incremental **0**.
  Release additionally uses release/wasm-release debug **0**, `/usr/local/bin`
  first on PATH. The existing dx wasm-split/debug-symbol warning is retained.
- Initial free disk was **4.6 GB**; `cargo clean --profile dev` removed **24.6 GiB**
  from the explicitly disposable workspace target. Release caches were retained.
  Final debug cache is **6.5 GB**, release **3.2 GB**; final free disk about **22 GB**.
  Minimum sampled free space after cleanup: **23,276,277,760 bytes**. Disk cache
  cleanup is unrelated to the application's runtime cache cap.
- Builds, native tests and browsers ran serially. Before each browser suite the
  runner checked for competing Cargo/rustc/dx/Bun/Chromium/native-app processes;
  process snapshots are retained in `*-isolation.txt`.
- Evidence prefix **`/tmp/opencode/perf-next-reviewed-`** contains raw JSON, logs,
  command/status JSON, 15-second disk samples, source manifests/diff, provenance
  and `summary.json`. The interrupted first test has log/disk evidence but no
  successful status record. All strict performance exit codes remain recorded;
  batch continuation does not convert them to passes.

Native and build command forms:

```sh
devenv shell -- env CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo test --locked --workspace --all-features
devenv shell -- env CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
devenv shell -- bash -c 'export PATH="/usr/local/bin:$PATH" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_WASM_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1; exec sh apps/knotwork-app/scripts/web-release.sh'
```

Browser reproduction uses `/tmp/opencode/perf-reviewed-browser.py`, sequential
modes **`small`, `cycle15`, `walk15`, `pair`, `workflows`, `functional`**. It invokes
the unchanged repository scripts with `--runs 15 --strict` for small/full,
`--walk --runs 9 --strict` for the pair, and `--cpu 4 --runs 3 --strict` for
workflows. Exact commands are in each status JSON. Helpers:
`/tmp/opencode/perf-reviewed-{provenance,summary}.py` and
`/tmp/opencode/perf-reviewed-ux.ts`. Replays write to the same evidence names;
preserve this evidence before rerunning.

**Conclusion:** reviewer correctness checks pass, distinct long-Strand edits are
demonstrably faster, and the requested workflow coverage is exercised. Targets
**1, 3 (absolute completion budget), and 4 remain open**.

## Remaining work

- **Small edits:** establish margin beneath 100 ms rather than relying on a
  passing pair. Retain the first sample, all long tasks and both independent runs.
  The current candidate improves on the baseline but has occasional >100 ms
  paint or task samples.
- **Large completion:** retained-path caches still construct current metadata,
  allocate DisplayItems and regenerate unaffected global geometry. A persistent
  local geometry/display representation needs explicit ownership and invalidation
  across Strand joins/splits. Worker isolation could improve task responsiveness,
  but does not itself meet the final-completion budget.
- **Remaining tasks:** separately profile small resizes, cross-Source inspector
  replacement during adoption, and initial modal/preview opening. Cooperative
  geometry, disposal, batched Free overlays and active-zoom LOD are implemented;
  these successful mechanisms do not bound every remaining DOM/style operation.
- **Historical Undo colours:** the newly exercised walk records palette changes
  on Undo in both baseline and candidate. Exact geometry restoration passes; this
  observation needs a separate colour-identity decision/regression fix.
