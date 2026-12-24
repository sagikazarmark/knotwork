# Next four items — final integrated verification

2026-11-04. **Functional verification passes; overall latency acceptance remains
unmet.** Item numbering below follows the requested order.

## Build and measurement provenance

- Current integrated candidate: **`f56aebe5f4b3c661`**, preserved at
  `/tmp/opencode/ui-final-public`.
- HEAD: `a0d4a1b47006a50a2f177111088a47c7a8f8cafa`, plus the integrated working-tree
  changes. `/tmp/opencode/final-build-manifest.json` records every tracked and
  non-ignored untracked source SHA-256 and every preserved public artifact hash.
  The source manifests match exactly before and after the release build. Source
  manifest digest: `ba511a445d62a9f9fbe081417342d925fa9c48df1ee7269b213098fb5214f035`.
  This report was added after those measurements.
- Baseline: `/tmp/opencode/ui-baseline-public`, **`21a3d36eb331e3f9`**, from the
  initial `a0d4a1b` web build. As recorded in the earlier UI report, its web
  compilation preceded concurrent edits; precache postprocessing was completed
  separately. It has historical provenance, not the candidate's new source manifest.
- Before rebuilding, both the baseline and prior candidate `b31c6edf20d8ec9c`
  were copied to their respective `*-public-before-final` directories, and every
  byte verified. `/tmp/opencode/final-preserved-manifest.json` records those hashes.
- Pinned `web-release.sh` passed: Rust **1.99.1**, dx **0.7.10**, Bun **1.4.0**,
  cargo-about **0.9.0**, Tailwind **4.3.3**. Commands ran through `devenv shell`
  with `/usr/local/bin` first in PATH, debug **0**, jobs **1**, incremental **0**.
  Tool-call timeout was **900000 ms**. Split gate: **23,764** non-overlapping data
  symbols; release validation and all three size gates passed. Initial payload:
  **7.44 MB raw / 1.95 MB Brotli**; all Wasm **4.85 MB gzip**.
- Browser: Nix Chromium **156.0.8078.79**, 1366×768 for performance, CPU ×4 proxy;
  full cycle/walk also ran CPU ×1. All runs were sequential after native checks
  and the release build finished. No competing main build/browser was launched.
  Small runs used identical settings in **candidate A → baseline → candidate B**
  order. First samples were retained; budgets and colour assertions were intact.

## 1. Small edits — measured gates pass, limited margin

All isolated 20×20 runs contain 15 valid samples and zero errors.

| Run, in execution order | Median / p90 / max final paint, ms | Longest task, ms | Strict result |
|---|---:|---:|---|
| Candidate A | 70.4 / 77.6 / 108.4 | 85 | PASS |
| Baseline | 76.1 / 93.9 / 105.4 | 73 | PASS |
| Candidate B | 75.3 / 86.5 / 128.3 | 91 | PASS |

The unchanged small gate is **p90 < 100 ms** plus **no task > 100 ms**, not a
maximum-latency gate. Both candidates pass, but their maxima exceed 100 ms and
the baseline also passes. This pair does not establish a robust general speedup.
Candidate post-paint longest tasks were zero in both isolated runs.

Full candidate cycle15 and distinct-Pivot walk15 also pass the small toggle gate:
CPU ×4 p90 **85.5 / 91.7 ms**, longest toggle task **88 / 89 ms**, respectively.
Small Resize still violates the task gate (item 3).

## 2. Large full-detail completion — UNMET

Both replays contain 15 edits per Grid at each CPU rate, with no missing samples,
no runtime errors, actual Break changes, and full-stage idle checked. Strict
process exits are **1**, for budget failures.

| Workload | CPU ×4 200×200 median / max final paint, ms | CPU ×4 199×200 max, ms | CPU ×1 200×200 median / max, ms |
|---|---:|---:|---:|
| Repeated three-state cycle15 | 2816.1 / 3457.0 | 3454.4 | 596.2 / 1129.5 |
| Distinct interior walk15 | 2814.4 / 3124.2 | 3543.1 | 609.0 / 648.3 |

The unchanged **500 ms final-latency gates fail**. CPU ×4 first-geometry medians
for 200×200 are **393.3 / 403.2 ms**; these provisional pictures do not satisfy
full-detail acceptance. Completion medians including the 800 ms quiet window
are **3600.9 / 3620.4 ms** for 200×200, and **3960.3 / 3841.0 ms** for 199×200.

Workflows3 Grid200 adoption reaches first-ready at **994.4 ms**, final paint at
**5521.7 ms**, and completion including quiet at **5919.0 ms**, exceeding its
**5000 ms** completion limit. Cold-load acceptance passes in both full replays
(CPU ×4, 10 Mbit/s, 40 ms RTT: **2801.9 / 2887.4 ms**, below 5 s).

## 3. Main-thread tasks and workflows — UNMET

- Small Resize: **171 ms** in cycle15, **173 ms** in walk15 (limit 100 ms).
- 199×200 Resize: **124 ms** in cycle15; **92 ms** in walk15.
- Large toggles stay below the task limit: cycle/walk 200×200 maxima **62 / 63 ms**;
  199×200 **68 / 67 ms**. This does not compensate for final-latency failures.
- Workflows3: **106/106 valid samples, zero errors, 13 budget overruns**; strict
  exit **1**. Includes three large Free graph edit/Undo/Redo repetitions and nine
  Document/history churn cycles.

| Workflow | Maximum task, ms |
|---|---:|
| Initial Free graph adoption | 160 |
| Churn Free graph adoption | 150 |
| Small Export opening | 97 |
| Small Print opening / settings | 137 / 123 |
| Large Export / Print opening | 83 / 63 |

The 13 overruns comprise initial Free graph adoption, nine churn Free graph
adoptions, small Print opening and one setting, plus Grid200 completion.
All gesture gates pass. Small previews decode; large previews explicitly defer
Artifact construction. Artifact download and OS printing are outside these
performance windows.

### Cache, history cap and browser memory

- Prepared renderer record ceiling is **128 MiB** (previously 64 MiB), with at
  most **262,144** entries and two traversal-direction candidates per physical
  position. Hash-table allocation and geometry pinned by live lists are additional;
  128 MiB is not a total-memory ceiling.
- Earlier native allocation evidence in
  [`docs/archive/performance/full-detail-shared-paths.md`](full-detail-shared-paths.md)
  reports approximately **14.5 MiB** table upper bound, **66.28 MiB** cache estimate
  for its 200×200 sequence, **115.20 MiB** for 199×200, and **131.14 MiB** for an
  alternate central-Pivot sequence. Those are earlier probe observations, not
  fresh browser live-allocation measurements.
- History remains capped at **32 MiB web / 64 MiB native**. Published colour
  fingerprints and palette slots are included in history byte accounting;
  snapshots retain no Knot or geometry. Native tests pass for a **2500-byte**
  folding/coalescing/branch cap, growing coalesced gestures, and release of the
  nearest snapshot after navigation publication. The browser churn does not
  itself saturate the 32 MiB cap.
- Fresh workflows3 post-warmup JS heap: **3,334,312 → 3,360,476 bytes** across six
  samples; range **26,164 bytes**, slope **5057.8 bytes/cycle**. Plateau gate passes.
- Wasm capacity is **313,982,976 bytes (299.4375 MiB)** throughout all nine churn
  samples; post-warmup growth and slope are zero. Plateau gate passes. This is
  linear-memory capacity, not live allocations or process RSS.
- DOM counters remain **5 documents / 7911 nodes / 44 listeners** throughout
  churn. Renderer RSS is unavailable in this harness.

## 4. Exact Undo tint restoration — PASS

All six browser walk checks pass: 20×20, 200×200 and 199×200 at CPU ×4 and ×1.
Each performs 15 distinct interior edits, captures the real rendered state before
and after the last edit, then invokes real Undo and Redo. Exact geometry,
`fill`/`stroke` arrays, cursor state and full-stage idle match those captures.
Every `undoColoursEqual` and `redoColoursEqual` is **true**.

Colour equality is mandatory by default. Both reports record
`allowLegacyColours: false` and `baselineDiagnosticsOnly: false`. The cycle replay
has no history checks; the walk supplies the browser Undo/Redo evidence.

All **8 native history-colour tests pass**, including complete 15-step backward
and forward walks for 20×20 and 200×200, jump-to-origin display-list equality,
palette shrink/grow, explicit overrides, exact SVG Artifact restoration,
branching before navigation publishes, unpublished positions, cancellation,
stale slow jobs, coalescing and cap folding. Studio independently passes its
painted-colour edit/Undo test. No stale-history failure recurred.

## Verification and final changes

- `cargo test --workspace --all-features`: **1417 passed, 0 failed, 9 ignored**
  including doctests. Ignored tests are the existing explicit diagnostics,
  browser/clipboard-dependent tests and large native oracle.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: PASS.
- `cargo fmt --all -- --check`, `git diff --check`: PASS.
- Bun harness tests: **23 passed**, including mandatory colour-policy checks.
- Functional browser checks: Studio **33**, touch **17**, Free graph **13**,
  UX polish **20**, SVG paint **9**, accessibility-focus fixture **19** — all PASS.
  UX ran against a static server serving the preserved candidate. Accessibility
  focus uses the production script in a standalone fixture.
- The first full test invocation exposed a stale synchronous Resize expectation
  in `apps/knotwork-app/tests/creation_validation.rs`. Its fixture now drives the
  Tokio timer and waits, with a bounded deadline, for the real deferred Resize
  state. The targeted test and complete workspace rerun pass. No production
  changes were required during this final verification pass.

Evidence lives under `/tmp/opencode/final-*`: build/source/preservation manifests,
workspace and Clippy logs, small15 A/baseline/B, cycle15, walk15, workflows3 and
functional logs. Screenshots are in the corresponding `/tmp/opencode` browser
directories. No commits or pushes were made.

**Remaining acceptance work:** large full-detail final latency; small Resize
tasks; initial/churn Free graph adoption tasks; small Print preparation tasks.
Passing small p90 and exact Undo colours do not close those items.
