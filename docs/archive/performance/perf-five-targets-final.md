# Final five-target verification — 2026-11-03

**Release `a2b7b764a2c62665`: correctness/build checks pass; small-toggle acceptance
passes twice; overall performance acceptance remains FAIL.** The integrated
candidate includes exact RenderReuse caching and the Free graph layering fix.
No budgets were changed. No commits were made.

## Five-target result

| Target | Final result |
|---|---|
| 1 — Small UI | **PASS** isolated small15 twice: p90 **95.6 / 89.5 ms**, longest task **79 / 92 ms**. Full cycle/walk small-toggle p90 also passes: **91.9 / 97.0 ms**. Small resize tasks still fail at **266 / 293 ms**. |
| 2 — Geometry/rendering | **FAIL** large final-paint <500 ms: CPU ×4 medians **3.55–4.57 s**. Exact-cache/parity tests pass, but first geometry paint is not final-paint acceptance. |
| 3 — Free graph UI | Movement and Undo/Redo **PASS**, including churn; initial/churn adoption tasks **128 / 229 ms FAIL**. Functional Free graph tracer **13/13 PASS**. |
| 4 — Export/Print | All measured setting changes **PASS**; large Print opening passes. Large Export and small Export/Print opening tasks **118 / 211 / 152 ms FAIL**. Preview validity and UX checks pass. |
| 5 — Workflow/retention evidence | **106/106 valid samples**, zero errors, nine churn cycles; memory plateau **PASS**. All four gesture cadence/p95 gates pass, but zoom tasks **435 / 272 ms FAIL**. Overall **28 workflow budget overruns**. |

## Verification and provenance

| Check | Result |
|---|---|
| `cargo test --locked --workspace --all-features` | **1,381 passed, 0 failed, 4 ignored** |
| `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings` | PASS |
| `cargo fmt --all -- --check`; `git diff --check` | PASS |
| Pinned `apps/knotwork-app/scripts/web-release.sh` | PASS; 23,637 data symbols with no shared bytes; 23 precache entries |
| Release size gates | 3/3 PASS: initial **7.38 MB raw / 1.94 MB brotli**; all Wasm **4.82 MB gzip**; main **1.90 MB brotli** |
| Studio / Free graph / touch / UX polish | **33 / 13 / 17 / 20 PASS** |
| SVG paint / CSS-input-toggle equivalence | **9 / 12 PASS** |
| Bun regression helpers | **27 passed**, 9,517 assertions, six suites |

This final pass changed only `crates/knotwork-render/src/build.rs:188` and this report:
the strict manual-slice-size lint became `core::mem::size_of_val(...)`, preserving
byte accounting. The first Clippy failure is retained; `clippy-fixed` passes.
No stale tests needed correction. Full workspace tests ran after the lint repair,
with all features and no feature/dependency overrides.

- Rust **1.99.1**, dx **0.7.10**, Bun **1.4.0**, cargo-about **0.9.0**;
  release pins checked by the actual release script. `/usr/local/bin` precedes
  devenv tools for release execution.
- Native checks use dev/test debug **0**, jobs **1**, incremental **0** through
  devenv; release also sets release/wasm-release debug **0**. Existing target
  caches reused. The existing dx wasm-split/debug-symbol warning remains logged.
- Nix Chromium **156.0.8078.73**, **1366×768**, CPU **×4** proxy; full replays also
  collect ×1. Builds and browsers ran serially; process checks found no competing
  Cargo/rustc/dx/Chromium/Bun before timing. Each command had a **900,000 ms** outer
  timeout. Minimum sampled free disk: **20,928,790,528 bytes**.
- Tested public bytes are preserved at **`/tmp/opencode/perf-five-final-public`**
  and match `target/dx/knotwork-app/release/web/public`. UX uses the matching normal
  release directory; other browser suites use the preserved directory.
- Evidence prefix **`/tmp/opencode/perf-next-final-`**: `source-before.json`
  records HEAD, dirty status, tracked/untracked SHA-256 hashes and binary diff
  hash. Its SHA-256 is
  **`91324b2638812840040987e8530d7cb26bd9073ff5a654d1338708bea1429891`**.
  `provenance.json` hashes candidate and baseline public trees. Build-time source
  equality was verified; final `source-after.json` permits only this report to
  differ. `summary.json` retains aggregates; raw replay JSON retains every sample.
  Each command has `.log`, `-status.json` and `-disk.jsonl` evidence.

## Isolated baseline matchup

Same current harness, browser, viewport, CPU ×4 and 15 samples per run; sequential
order **candidate A → baseline → candidate B**, without diagnostic probes:

| Build/run | Paint median / p90 / max (ms) | Longest task (ms) | Strict result |
|---|---:|---:|---|
| Candidate A `a2b7b764a2c62665` | 84.6 / **95.6** / 111.0 | 79 | PASS |
| Baseline `8f1e306dd9f0cc09` | 127.6 / **156.7** / 167.9 | 98 | FAIL paint |
| Candidate B `a2b7b764a2c62665` | 87.7 / **89.5** / 123.4 | 92 | PASS |

Candidate medians are **31–34% lower**, p90 **39–43% lower** in this local
comparison. This compares the integrated candidate against the preserved
`/tmp/opencode/knot-reuse-final-public8f1e`, not RenderReuse alone and not a newly
built clean main. Maximum individual paints still exceed 100 ms; the specified
small gate is **p90 <100 ms**, alongside longest task **≤100 ms**. No post-paint
≥50 ms tasks or errors were observed in these three runs.

Baseline full/workflow evidence in [workflow results](workflow-results.md#measured-preserved-releases-2026-11-02)
is historical and had different isolation conditions. It is not a fresh large-workload
A/B speedup claim. Likewise, [prior integrated results](perf-integrated-targets1-5.md)
are context rather than proof of a cache-only improvement: the long-Strand workload
still has substantial cost and did not uniformly improve.

## Full cycle15 and distinct-Pivot walk15

Both runs have **90 toggles + 6 resizes**, zero errors, complete full-stage idle
and derive diagnostics. Strict exits are **1**: cycle has **5** failed gates,
walk **4**. CPU ×4 results, milliseconds:

| Workload | Paint median / p90 / max | Longest toggle task | Resize paint / task |
|---|---:|---:|---:|
| Cycle 20×20 | 81.2 / 91.9 / 131.1 | 98 | 416.0 / 266 |
| Cycle 200×200 | 3584.0 / 3771.3 / 3928.6 | 69 | 5567.2 / 105 |
| Cycle 199×200 | 4489.3 / 4800.4 / 4990.5 | 83 | 4623.8 / 118 |
| Walk 20×20 | 89.1 / 97.0 / 103.1 | 76 | 466.5 / 293 |
| Walk 200×200 | 3548.9 / 4104.3 / 4591.4 | 68 | 5094.5 / 94 |
| Walk 199×200 | 4572.6 / 5081.3 / 5240.4 | 122 | 5569.4 / 95 |

Large layout/list compute medians (cycle 200, cycle 199, walk 200, walk 199):
**1712/1061, 2030/1619, 1737/1073, 2112/1413 ms**. First geometry paint medians
are **406–415 ms**, diagnostic only. At CPU ×1, large final-paint medians remain
**774 / 977 ms** (cycle) and **758 / 871 ms** (walk).

Cold interactive at CPU ×4, 10 Mbit/s and 40 ms RTT: **2829.3 / 2839.7 ms PASS**;
warm **735.5 / 678.2 ms**. All six walk history checks restore exact geometry
and full-stage idle. **Undo palette equality is false for 20×20 and 200×200 at
both CPU rates (4/6); Redo palette equality is true in all six.** The existing
harness reports historical colours separately from geometry; it was not changed
here. Geometry success does not establish historical colour equality.

## Workflow and memory details

Times are median first-ready / completion / maximum task, ms. Completion includes
the **400 ms quiet tail**; zero task means no ≥50 ms Long Tasks entry.

| Workflow | n | Ready / completion / task |
|---|---:|---:|
| Initial Free graph adoption | 3 | 349.3 / 1118.7 / 128 |
| Free graph move / Undo / Redo | 3 each | 131.7 / 779.5 / 0; 136.9 / 780.2 / 0; 78.5 / 740.8 / 0 |
| Churn movement | 36 | 111.5 / 780.2 / 0 |
| Churn Free graph / Grid adoption | 9 each | 250.4 / 1039.5 / 229; 400.1 / 760.0 / 370 |
| Large Export / Print opening | 1 each | 209.6 / 681.0 / 118; 130.7 / 640.2 / 92 |
| Large Export / Print settings | 3 each | 39.0 / 596.3 / 0; 28.6 / 578.8 / 0 |
| Small Export / Print opening | 1 each | 259.0 / 1142.5 / 211; 173.4 / 1042.5 / 152 |
| Small Export / Print settings | 3 each | 33.8 / 862.2 / 62; 42.2 / 622.4 / 0 |

All nine churn Undo/Redo pairs pass their budgets. Large Grid adoption completion
**5860 ms** exceeds its **5000 ms** default. Small previews decode and change;
large previews are explicitly deferred, not completed Artifacts.

| 200×200 gesture (3 seconds each) | fps / frame p95 ms / longest task ms |
|---|---:|
| Pan at Skeleton | 60.00 / 16.8 / 0 |
| Zoom into detail | 30.0013 / 66.7 / **435** |
| Pan at detail | 56.32 / 33.3 / 0 |
| Zoom to Skeleton | 32.33 / 83.3 / **272** |

Actual detail transition verified **0 → 65 Crossing paths → 0**. Zoom-in cadence
only narrowly passes ≥30 fps; rAF cadence is not compositor presentation evidence.

**Memory plateau PASS**, nine cycles with three warmup cycles discarded:

- Post-GC JS used-heap tail **3,413,356–3,445,328 bytes**; range **31,972 bytes**,
  slope **6,050.86 bytes/cycle**. Unchanged limits: **16 MiB range / 1 MiB/cycle**.
- Wasm linear-memory capacity stays **390,266,880 bytes (372.1875 MiB)** throughout
  the six tail samples; range/slope **0**. Unchanged limits:
  **64 MiB range / 4 MiB/cycle**, not an absolute capacity cap.
- Prior integrated capacity was **372,899,840 bytes**: observed difference
  **17,367,040 bytes (16.5625 MiB)**. The expected ~60 MiB increase was **not**
  observed in this workload; capacity is an allocator high-water mark, not live
  cache occupancy. RenderReuse bounds **record data at 64 MiB**, with up to about
  **5.5 MiB hash tables** additionally, excluding allocator/transient overhead.
  These limits are distinct from JS/Wasm plateau budgets. RSS/live Rust allocation
  is not measured; this bounded run does not prove indefinite leak freedom.

## Reproduce / evidence

Native and pinned build commands are unchanged from the
[integrated reproduction instructions](perf-integrated-targets1-5.md#reproduce).
Use the Chromium path above via `CHROME`, `/usr/local/bin/bun`, and run serially:

```sh
public=/tmp/opencode/perf-five-final-public
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-small.ts "$public" --runs 15 --strict --json /tmp/opencode/replay-small-a.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-small.ts /tmp/opencode/knot-reuse-final-public8f1e --runs 15 --strict --json /tmp/opencode/replay-baseline.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-small.ts "$public" --runs 15 --strict --json /tmp/opencode/replay-small-b.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf.ts "$public" --runs 15 --strict --json /tmp/opencode/replay-cycle.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf.ts "$public" --walk --runs 15 --strict --json /tmp/opencode/replay-walk.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-workflows.ts "$public" --label final-a2b7b764a2c62665 --cpu 4 --runs 3 --strict --json /tmp/opencode/replay-workflows.json
```

Exact executed commands, including functional suites, are in the evidence
`*-status.json`; summary/provenance tools are
`/tmp/opencode/perf-five-final-{summary,provenance}.py`.
See [workflow definitions and budget authority](../../perf-workflows.md),
[output investigation](perf-output-target4.md), and
[earlier round-two evidence](perf-current-round2.md) for supporting context.
