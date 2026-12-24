# Five-target final follow-up — 2026-11-03

**Candidate `4373276ba91ee6c1`: correctness/build checks PASS; overall performance
acceptance FAIL.** Two fresh matched comparisons against preserved `a2b7b764a2c62665`
show **24.7% / 27.5% lower long-Strand final-paint medians at CPU ×4**. Large edits
remain above 500 ms. Isolated small15 passes once and fails once. No production
edits, lint repairs, budget changes, commits or pushes were made in this pass.

## All five requested targets

| Target | Current result |
|---|---|
| 1 — Small UI | **Mixed / acceptance FAIL:** isolated small15 p90 **102.2 / 89.1 ms**, tasks **80 / 65 ms**. Full cycle/walk small-toggle p90 **89.0 / 89.1 ms PASS**; small resize tasks **264 / 334 ms FAIL**. |
| 2 — Geometry/rendering | **Improved, acceptance FAIL:** matched distinct-Pivot walk9 long-Strand medians improve **24.7% / 27.5%**; 200×200 improves **19.5% / 17.1%** at CPU ×4. Current cycle15/walk15 large medians **2.78–3.46 s**, above 500 ms. Exact Scene, renderer and culling tests pass. |
| 3 — Free graph UI | Movement and Undo/Redo, including churn, **PASS**. Initial/churn Free graph adoption tasks **134 / 245 ms FAIL**. Functional tracer **13/13 PASS**. |
| 4 — Export/Print | Large settings and small Export settings **PASS**. Opening tasks **121 / 116 / 201 / 160 ms FAIL** (large Export/Print, small Export/Print); one small Print setting task **135 ms FAIL**. Preview/invalid-input UX checks pass. |
| 5 — Workflow/retention evidence | **106/106 valid samples**, zero errors, nine churn cycles; JS/Wasm plateau **PASS**. All four gesture cadence/p95 gates pass; zoom tasks **281 / 217 ms FAIL**. **31 workflow budget overruns**. |

Target 2 is the large geometry/rendering workload; Target 5 is the workflow and
retention harness. Culling affects gestures, but its native seam timing is not
browser final-paint or long-task acceptance.

## Verification

| Check | Result |
|---|---|
| `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings` | PASS, no repairs |
| `cargo test --locked -p knotwork-app -p knotwork-geom --all-features --test screen_detail` | **8 passed** |
| `cargo test --locked -p knotwork-app --all-features --lib ui::canvas::tests` | **13 passed, 2 timing diagnostics ignored** |
| `cargo test --locked -p knotwork-render --all-features --test svg` | **21 passed** |
| `cargo fmt --all -- --check`; `git diff --check` | PASS |
| Actual pinned `apps/knotwork-app/scripts/web-release.sh` | PASS; **23,651** data symbols, none share bytes; **23** precache entries |
| All release size gates | **3/3 PASS**: initial **7,387,587 raw / 1,941,359 brotli bytes**; all Wasm **4,827,446 gzip bytes**; main **1,900,935 brotli bytes** |
| Studio / Free graph / Touch / UX polish | **33 / 13 / 17 / 20 PASS** |
| SVG paint / CSS-input-toggle equivalence | **9 / 12 PASS** |
| Bun regression helpers | **27 passed**, 9,517 assertions, six suites |

The full native workspace suite had already passed for these source changes;
this pass reran the requested focused suites, not the full workspace. The earlier
full-suite evidence and native performance experiment are described in
[Screen detail](perf-screen-detail.md). Its native 8–13% improvement and the prior
~101→0.7 ms culling seam result are not remeasured or substituted for browser data.

The eight Screen-detail tests verify the **entire Full Scene projected by removing
only RibbonEdge**, exact bounds, cached/checkpoint layouts, fewer flatten calls,
and unchanged Full JSON. Editor tests compare complete DisplayLists, hit regions,
hover geometry and Tool issues; exercise Finished/Skeleton/Construction/X-ray and
Style transitions; and reject stale jobs. Full remains the API default; eligible
editor requests explicitly select Painted. Reduced Scenes reject incompatible
renderer use and physical output, including forced export and Laser SVG. The
canvas property test compares indexed culling/scoped draw against linear order,
including paint/IDs, duplicate identity, offscreen cache removal and LOD counts.

## Matched baseline/candidate walk9, repeated twice

Fresh sequential order: **baseline A → candidate A → candidate B → baseline B**.
Each replay uses the same current harness, browser, viewport, nine distinct
interior Pivots per size, and CPU ×4 then ×1. Each contains **54 toggles + 6
resizes**. All four runs have valid samples, full-stage idle, derive diagnostics
and no errors; strict exits are 1 for performance budgets. Times below are
**final-paint medians**, ms; reductions compare corresponding medians only.

| CPU / workload | Baseline A → candidate A | Reduction | Baseline B → candidate B | Reduction |
|---|---:|---:|---:|---:|
| ×4, 200×200 | 3590.8 → 2889.9 | **19.5%** | 3610.0 → 2993.3 | **17.1%** |
| ×4, 199×200 long Strand | 4333.3 → 3263.2 | **24.7%** | 4524.2 → 3281.2 | **27.5%** |
| ×1, 200×200 | 765.8 → 606.0 | **20.9%** | 775.8 → 621.9 | **19.8%** |
| ×1, 199×200 long Strand | 894.2 → 671.0 | **25.0%** | 891.1 → 722.3 | **18.9%** |

CPU ×4 long-Strand p90: **4843.6→3479.1 / 4807.1→3665.4 ms**;
max: **4956.6→3902.9 / 5244.2→3871.7 ms**. Its layout/list compute medians:
**2066.4/1291.2→1692.8/948.8**, then **2227.8/1374.9→1772.3/886.3 ms**.
These are integrated-source gains against a preserved dirty release, not clean
main or an attribution to ScreenDetail alone. Cycle15/walk15 below are separate
acceptance workloads; their different edit counts are not used in these ratios.

## Current small15 and full cycle15/walk15

Isolated small15 A: median/p90/max **83.2/102.2/112.5 ms**, task **80 ms**, strict
exit **1**. B: **79.2/89.1/98.5 ms**, task **65 ms**, exit **0**. Both have zero
errors and no post-paint ≥50 ms tasks. No diagnostic probes were enabled. The
previous release's two passing small15 runs are historical, not a current pass.

Each full run has **90 toggles + 6 resizes**, complete full-stage idle/diagnostics,
zero errors, strict exit **1**. Cycle fails five gates; walk fails three. CPU ×4:

| Workload | Paint median / p90 / max, ms | Longest toggle task | Resize paint / task, ms |
|---|---:|---:|---:|
| Cycle 20×20 | 79.0 / 89.0 / 121.4 | 88 | 407.4 / 264 |
| Cycle 200×200 | 2776.0 / 3067.9 / 3193.4 | 65 | 5112.2 / 108 |
| Cycle 199×200 | 3458.8 / 3760.3 / 3901.5 | 64 | 3755.6 / 126 |
| Walk 20×20 | 83.6 / 89.1 / 89.2 | 64 | 507.9 / 334 |
| Walk 200×200 | 2823.0 / 3061.9 / 3156.2 | 74 | 4776.8 / 94 |
| Walk 199×200 | 3265.8 / 3746.7 / 3750.9 | 78 | 4874.0 / 90 |

CPU ×1 large medians: cycle **619.7 / 754.2 ms**, walk **595.4 / 674.1 ms**.
CPU ×4 first geometry paint medians **402–420 ms** are diagnostic, not final
acceptance. Cold interactive **2804.9 / 2930.8 ms PASS**; warm **705.9 / 678.0 ms**.
Walk15 Undo/Redo restores geometry and full-stage idle in all six checks. Undo
historical palette equality remains false for 20×20 and 200×200 at both CPU rates
(4/6); Redo palette equality is true in all six. This was not repaired or hidden.

## Workflow details

CPU ×4, three repetitions, nine churn cycles. Median first-ready / completion /
maximum task, ms; completion includes **400 ms quiet time**. Zero task means no
≥50 ms Long Tasks entry. Large previews explicitly defer; small previews decode
and change. This harness does not time final Artifact downloads or OS printing.

| Workflow | n | Ready / completion / task |
|---|---:|---:|
| Initial Free graph adoption | 3 | 377.0 / 1138.5 / 134 |
| Free graph move / Undo / Redo | 3 each | 170.0 / 800.0 / 0; 129.8 / 800.2 / 0; 131.9 / 799.9 / 0 |
| Churn movement | 36 | 119.4 / 780.0 / 0 |
| Churn Free graph / Grid adoption | 9 each | 242.4 / 1020.7 / 245; 396.1 / 759.8 / 350 |
| Large Export / Print opening | 1 each | 207.8 / 681.4 / 121; 165.0 / 661.0 / 116 |
| Large Export / Print settings | 3 each | 44.3 / 599.4 / 0; 34.0 / 579.9 / 0 |
| Small Export / Print opening | 1 each | 266.7 / 1219.7 / 201; 195.1 / 1082.1 / 160 |
| Small Export / Print settings | 3 each | 37.4 / 880.9 / 63; 41.2 / 621.4 / 135 |

All nine churn Undo/Redo pairs pass. Large Grid adoption completion **5760.2 ms**
exceeds 5000 ms, with a **110 ms** task; small initial Grid adoption has **355 ms**.

| 200×200 gesture, 3 seconds | fps / frame p95 ms / longest task ms |
|---|---:|
| Pan at Skeleton | 60.00 / 16.8 / 0 |
| Zoom into detail | 39.24 / 50.0 / **281** |
| Pan at detail | 60.00 / 16.7 / 0 |
| Zoom to Skeleton | 38.67 / 66.7 / **217** |

Actual detail transition **0→65 Crossing paths→0** passes. Compared with the
historical a2b7 workflow's **435/272 ms**, zoom tasks are lower but still fail;
this is not a freshly paired workflow speedup. Native culling gains do not imply
equivalent end-to-end zoom gains. rAF cadence is not compositor presentation.

**Memory plateau PASS:** six post-warmup JS samples **3,397,080–3,430,744 bytes**,
range **33,664 bytes**, slope **6300.91 bytes/cycle**; unchanged limits **16 MiB /
1 MiB per cycle**. Wasm capacity is **305,070,080 bytes (290.9375 MiB)** throughout,
range/slope zero; limits **64 MiB / 4 MiB per cycle**. Historical a2b7 capacity was
**390,266,880 bytes**, an observed **81.25 MiB** difference. Capacity is an allocator
high-water mark, not live Scene storage, RSS or a proof of indefinite leak freedom.

## Source identity, isolation and reproduction

- HEAD **`8e7d342`**, dirty tracked/untracked source manifest SHA-256:
  **`4b276e392d2b35df1825e15301a7106514d0bf3ce310d88a28cf4b80f48f1f4c`**.
- Evidence prefix **`/tmp/opencode/perf-next-detail-`**: `source-before.json`,
  `source.diff`, `provenance.json`, `summary.json`, raw replay JSON, and each
  command's `.log`, `-status.json`, `-disk.jsonl`. Source equality checked across
  the build; final `source-after.json` permits only this new report to differ.
- Baseline **a2b7b764a2c62665**, **`/tmp/opencode/perf-five-final-public`**, verified
  against its existing public manifest before rebuild. Its original source
  manifest SHA-256 is **`91324b2638812840040987e8530d7cb26bd9073ff5a654d1338708bea1429891`**.
  It was not overwritten. Current candidate **`/tmp/opencode/perf-detail-public`**
  is byte-identical to `target/dx/knotwork-app/release/web/public`; UX uses that matching
  normal release directory. Both public trees are SHA-256 manifested and rechecked.
- Rust **1.99.1**, dx **0.7.10**, Bun **1.4.0**, cargo-about **0.9.0**; pinned release
  script verified tools. Chromium **156.0.8078.73**, viewport **1366×768**, CPU ×4
  proxy (full replays also ×1). Builds and browser runs were serialized; no
  competing Cargo/rustc/dx/Chromium/Bun process was present before timing.
- All native checks use dev/test debug **0**, incremental **0**, jobs **1** through
  devenv; release also sets release/wasm-release debug **0**, `/usr/local/bin` first
  on PATH. Existing dx wasm-split/debug-symbol warning remains logged. Minimum
  sampled free disk **5,401,993,216 bytes (5.03 GiB)**; no cache cleanup required.
- Reproduce with `/tmp/opencode/perf-detail-browser.py` modes `small`, `cycle15`,
  `walk15`, `pair-a`, `pair-b`, `workflows`, `functional`, in that order. It executes
  the existing Bun scripts with `--strict`, counts 15/9/3 as named, and preserved
  public paths. Individual strict exits are retained even though the batch runner
  continues collecting evidence. Exact commands are in the status JSON files.
  Summary/provenance helpers: `/tmp/opencode/perf-detail-{summary,provenance}.py`.

See [prior final report](perf-five-targets-final.md), [Screen-detail contract and
native results](perf-screen-detail.md), and [workflow budgets](../../perf-workflows.md).
