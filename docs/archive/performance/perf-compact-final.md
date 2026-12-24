# Compact EditorList — final web measurement

2026-11-04. Candidate **`44d234baba78bec5`**. Overall acceptance remains unmet:
small-edit acceptance is variable, large full-detail latency and main-thread task
gates fail, and exact Undo/Redo restoration passes. An intermittent touch failure
is retained below and is not declared fixed.

## Provenance and protocol

- Actual pinned `apps/knotwork-app/scripts/web-release.sh` passed through `devenv
  shell`: Rust 1.99.1, dx 0.7.10, Bun 1.4.0, cargo-about 0.9.0, Tailwind 4.3.3.
  `/usr/local/bin` led PATH; jobs 1, release/dev/test debug 0, incremental 0.
  The script used locked Cargo dependencies, route splitting and release validation.
- Split check: **23,787 non-overlapping data symbols**. Initial payload **7.45 MB
  raw / 1.96 MB Brotli**; all Wasm **4.86 MB gzip**. All three size gates pass.
- HEAD `a0d4a1b47006a50a2f177111088a47c7a8f8cafa` plus the existing working tree.
  Source hashes match exactly before/after compilation. Source manifest SHA-256:
  `b6161d56af0bd65cd606423bdf37c3a089db54660ad9341187a088d6875ca4e8`.
  This report was added after the build. No production or test source was edited
  in this verification session.
- Candidate preserved at `/tmp/opencode/compact-final-public`. Every public byte
  is hashed in `/tmp/opencode/compact-final-build-manifest.json`, alongside every
  tracked and non-ignored untracked source hash.
- Original comparison: `/tmp/opencode/ui-baseline-public`, build
  **`21a3d36eb331e3f9`**, historically attributed to the initial a0d4 build.
  Pre-compact comparison: `/tmp/opencode/item3-final-public`, build
  **`3616cf081a4da9ff`**, documented in `perf-item3-resize-followup.md`.
  Both directories were present and hashed before this build; their contents were
  preserved. Their historical source attribution is not a newly reconstructed
  source-to-binary manifest.
- Chromium **156.0.8078.79**, 1366×768 for performance, CPU ×4 proxy and ×1 for
  full replays. Browser/build work ran sequentially in the main task. There was
  no competing compiler/browser at the initial process inspection.
- All first samples retained. No budgets, quiet windows, colour assertions or
  workloads changed; no profiling or CSS probes in acceptance timing runs.
  Every full replay used `--strict`; every walk used mandatory colour equality
  (`allowLegacyColours: false`, `baselineDiagnosticsOnly: false`).

## Target 1 — small edits: VARIABLE / not a clean pass

Matched isolated small15 execution order supplies candidate/baseline/candidate
comparisons for both preserved releases:

| Run | Median / p90 / maximum final paint, ms | Maximum task, ms | Strict result |
|---|---:|---:|---|
| Candidate A | 70.8 / **100.6** / 103.6 | 76 | FAIL |
| a0d4 baseline | 79.0 / 99.7 / 112.9 | 73 | PASS |
| Candidate B | 78.7 / 88.0 / 107.4 | 80 | PASS |
| 3616 baseline | 72.6 / 77.1 / 102.7 | 79 | PASS |
| Candidate C | 72.5 / 78.9 / 102.1 | 78 | PASS |

All five have 15 valid samples, zero errors and zero post-paint long tasks.
The gate is **p90 < 100 ms and no task > 100 ms**, not maximum paint < 100 ms.
Candidate full cycle15/walk15 small p90 is **98.4 / 84.0 ms**, passing both.
These results do not establish a reliable small-edit speedup; the first candidate
failure remains part of acceptance evidence.

## Target 2 — full-detail final latency < 500 ms: UNMET

Both candidate full15 replays have 15 edits for each of three Grids at each CPU
rate, valid samples, real Break changes, full-stage idle and zero runtime errors.
Both strict exits are 1 for budgets.

| Workload | CPU×4 200×200 median / max, ms | CPU×4 199×200 median / max, ms | CPU×1 200×200 median / max, ms |
|---|---:|---:|---:|
| Cycle15 | 2527.0 / 2693.8 | 3017.7 / 3155.2 | 533.3 / 595.9 |
| Distinct walk15 | 2579.4 / 2791.8 | 2860.8 / 3490.7 | 570.4 / 778.2 |

CPU×4 200×200 first-geometry medians **404.2 / 408.1 ms** are provisional and do
not satisfy final-detail acceptance. Completion medians including the unchanged
800 ms quiet window are **3321.5 / 3380.6 ms** (200×200) and **3820.4 / 3659.8
ms** (199×200). CPU×1 199×200 medians/maxima are **627.2/649.6** and
**618.1/717.7 ms**.

Cold-load gates pass: CPU×4 at 10 Mbit/s, 40 ms RTT **3212.8 / 2837.2 ms**.
Workflows3 Grid200 adoption first-ready/final-paint/completion is
**945.3 / 4818.1 / 5219.2 ms**; completion exceeds its 5000 ms limit.

### Paired full walk9 against pre-compact 3616

Ran baseline → candidate, then repeated baseline → candidate because variance
could affect attribution. Same nine distinct Pivots, both CPU rates, all first
samples retained; all four runs valid, exact-history checks pass, strict exits 1.

| Pair | CPU | 200×200 median: baseline → compact, ms | 199×200 median: baseline → compact, ms |
|---|---:|---:|---:|
| A | ×4 | 2877.8 → 2624.8 (**−8.8%**) | 3218.7 → 3099.2 (**−3.7%**) |
| B | ×4 | 3014.0 → 2733.4 (**−9.3%**) | 3205.1 → 2932.7 (**−8.5%**) |
| A | ×1 | 613.7 → 545.2 (−11.2%) | 677.5 → 625.2 (−7.7%) |
| B | ×1 | 633.1 → 540.5 (−14.6%) | 671.7 → 627.7 (−6.6%) |

Both pairs support lower large-toggle medians, with variable magnitude. They do
not establish 500 ms acceptance. CPU×4 200×200 Resize final paint is mixed:
**4914.6 → 4949.0 ms** and **4819.4 → 5614.4 ms**, so no general Resize latency
improvement is claimed.

## Target 3 — main-thread tasks: UNMET

| Candidate CPU×4 workload | Cycle15 maximum task | Walk15 maximum task |
|---|---:|---:|
| Small Resize | 88 ms | 81 ms |
| 200×200 Resize | 88 ms | 89 ms |
| 199×200 Resize | **122 ms** | **104 ms** |
| Small toggles | 80 ms | 77 ms |
| 200×200 toggles | 57 ms | 61 ms |
| 199×200 toggles | 100 ms | 69 ms |

Matched walk9 long-Strand Resize tasks: baseline **97 / 95 ms**, compact
**107 / 111 ms**. Both baseline gates pass and both compact gates fail. This
repeatable measured regression is retained alongside the toggle improvement.

Workflows3: **106/106 valid samples, zero errors, 14 budget overruns**, strict
exit 1. Thirteen task overruns: initial Free graph adoption **104 ms**, all nine
churn Free graph adoptions (**127–160 ms**), small Export reopening **109 ms**,
small Print reopening **139 ms**, one Print setting **131 ms**. The fourteenth
is Grid200 completion above. Large Export/Print opening tasks are **87/92 ms**.
All gesture gates pass. Small previews decode; large previews defer Artifact
construction. Download/OS-print work is outside these performance windows.

### Memory with the existing 128 MiB cache cap

Prepared-record cap remains **128 MiB** (`crates/knotwork-render/src/build.rs`), not
a total-memory limit. Table allocation, live geometry, bindings and indices are
additional. History caps remain 32 MiB web / 64 MiB native; no cap was increased.

- Nine churn cycles; six post-warmup JS heap samples **3,333,460 → 3,358,932
  bytes**, growth **25,472 bytes**, slope **5085.4 bytes/cycle**: plateau PASS.
- Wasm capacity **271,974,400 bytes (259.375 MiB)** for every churn cycle;
  post-warmup growth/slope zero: plateau PASS.
- DOM stable: **5 documents / 7911 nodes / 44 listeners**. RSS unavailable.
  Wasm capacity is not live allocation or RSS. These are fresh candidate
  observations, not a matched baseline memory experiment.

## Target 4 — exact Undo tint restoration: PASS

Candidate walk15 passes all six checks: 20×20, 200×200 and 199×200 at CPU ×4/×1.
After 15 distinct edits, real Undo and Redo restore captured geometry, exact
`fill`/`stroke` arrays, cursor state and full-stage idle. All `undoColoursEqual`
and `redoColoursEqual` values are true. Each candidate walk9 repeats six passing
checks; the two 3616 walk9 comparisons also pass. Cycle replay does not supply
Undo evidence. Studio's independent painted-colour edit/Undo check passes.

## Functional verification and unresolved touch result

- Studio **33**, Free graph **13**, UX **20**, SVG paint **9**, accessibility-focus
  fixture **19** checks PASS. UX served the preserved release; accessibility
  fixture exercises the production script separately.
- CSS comparison **12 checks PASS each** on candidate and original a0d4 public:
  exact DOM/paint/raster for Grid states and hover; accessible Pivot; toggle
  states/sizes across light/dark/high-contrast and forced colours. It compiles
  original/current styles in memory, separate from timing runs. Local locked
  Tailwind dependencies are present (4.3.3); tests used `bun --no-install`.
- Bun harness/plugin checks: **25 PASS**, zero failures. Prior native evidence
  remains **1424 PASS / 9 ignored**, strict Clippy passed, as recorded in
  `docs/archive/performance/compact-editor-list.md`; native suites were not rerun here.
- **Initial touch run: 15 PASS / 2 FAIL.** Grid tap did not produce the expected
  history entry; the subsequent long press also timed out (the expected Break
  had not been established). No uncaught browser exception occurred.
- Unchanged 3616 diagnostic run: 17 PASS. Unchanged candidate full rerun:
  17 PASS. Twelve additional fresh-browser candidate startup/tap diagnostics:
  12 PASS. One captured a **37.5 px vertical Pivot movement between coordinate
  sampling and pointer dispatch**, consistent with a setup/viewport timing race,
  but that diagnostic tap still succeeded. This does **not** prove the original
  failure's cause. No speculative production or harness fix was applied;
  intermittent touch failure remains unresolved, so functional verification is
  not presented as unconditionally clean.

## Evidence and reproduction

All raw timing samples, logs, command/exit/environment records and manifests:
`/tmp/opencode/compact-final-*`. Functional screenshots/downloads:
`/tmp/opencode/compact-final-browser`. The initial failed touch log is retained
separately from its successful rerun; later touch runs replaced screenshot paths.
The explicitly diagnostic touch probe and event JSON are retained in `/tmp/opencode`.

Reproduction uses existing harnesses:

```sh
bun apps/knotwork-app/tests/e2e/perf-small.ts <public> --runs 15 --cpu 4 --strict --json <report>
bun apps/knotwork-app/tests/e2e/perf.ts <public> --runs 15 --strict --json <report>
bun apps/knotwork-app/tests/e2e/perf.ts <public> --walk --runs 15 --strict --json <report>
bun apps/knotwork-app/tests/e2e/perf.ts <public> --walk --runs 9 --strict --json <report>
bun apps/knotwork-app/tests/e2e/perf-workflows.ts <public> --label compact-final --cpu 4 --runs 3 --strict --json <report>
```

No commits or pushes. Remaining acceptance: consistent small p90, large final
latency, long-Strand Resize and workflow tasks, and resolution of intermittent
touch input verification.
