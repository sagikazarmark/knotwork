# Four integrated items — reviewed verification

2026-11-04. **Implementation is integrated; acceptance is not all complete.**
Small-edit gates and exact Undo/Redo colours pass this measurement. Large
full-detail latency and some main-thread task/workflow gates remain unmet.
Numbering below preserves the original order: **1 small, 2 large, 3 long tasks,
4 Undo**.

## Actual build and measurement provenance

- Candidate **`e66128c225874032`**, preserved at
  `/tmp/opencode/four-reviewed-public` after the actual pinned release build.
- HEAD **`a0d4a1b47006a50a2f177111088a47c7a8f8cafa`** plus the integrated working
  tree. `four-reviewed-build-manifest.json` records SHA-256 for every tracked and
  non-ignored untracked source and every preserved public artifact. Source hashes
  matched exactly before/after compilation. Source manifest digest:
  **`f10be47cfe4e92342036cb8973d793714397a5b40d0d143167851d16b9aad862`**.
  This report was added after the build and is excluded from the final source
  comparison; production and repository test sources were not changed here.
- Baseline `/tmp/opencode/ui-baseline-public`, **`21a3d36eb331e3f9`**, is the
  preserved initial a0d4 reference. Its historical attribution is recorded in
  [the earlier report](perf-next-four-final.md); it does not have this candidate's
  newly captured source-to-artifact manifest. Its entire public tree was hashed
  before compilation and verified unchanged afterward.
- `apps/knotwork-app/scripts/web-release.sh` passed through `devenv shell`, with its
  locked dependencies and pinned-tool checks: Rust **1.99.1**, dx **0.7.10**, Bun
  **1.4.0**, cargo-about **0.9.0**, Tailwind **4.3.3**. `/usr/local/bin` led PATH;
  jobs **1**, release/dev/test debug **0**, incremental **0**.
- Split check: **23,808 non-overlapping data symbols**. Release validation and
  all size gates passed: initial **7.45 MB raw / 1.96 MB Brotli**, all Wasm
  **4.86 MB gzip**. The existing dx debug-symbol warning appeared; the actual
  split check and validation succeeded with the pinned debug-zero procedure.
- Chromium **156.0.8078.79**, performance viewport **1366×768**, CPU **×4** proxy;
  full cycle/walk also ran **×1**. Native tests, Clippy and build completed before
  browser measurements. Browser suites ran sequentially, with process snapshots
  in each command manifest; no competing main compiler/browser was launched.
- Isolated order was **candidate small15 A → baseline small15 → candidate small15
  B**, exactly once each. Small-only runs performed their standard startup,
  20×20 Resize and 700 ms settling period; they are not cold-load measurements or
  proof of a warm service-worker cache. Full replays explicitly measured cold
  load and service-worker-cached warm reload. **Every first edit sample was kept**;
  no extra passing run was selected. No timing profiling/CSS probes, gate changes,
  colour exemptions or shortened completion windows were used.
- Tool-call timeouts were **2,400,000 ms** for full tests and **900,000 ms** for
  Clippy, build and browser suites. Free disk was about **14 GiB initially / 13 GiB
  afterward**; no debug cleanup was necessary.

## 1. Small edits — measured gates PASS

**Implemented:** compact `EditorList`/`EditorDisplayList` projects current item
metadata from already-complete geometry, with exact eager fallback for trailing
Glyphs/unsupported cases. Exact shared path payloads avoid repeated copies;
canvas culling and chunking consume the logical list. This does not defer
geometry until paint or weaken full-stage idle.

All isolated runs have **15 valid samples and zero errors**.

| Execution order | Median / p90 / maximum final paint, ms | Maximum task, ms | Strict result |
|---|---:|---:|---|
| Candidate A | 69.9 / 83.5 / 99.5 | 80 | PASS |
| Initial a0d4 baseline | 79.2 / 87.8 / 111.6 | 68 | PASS |
| Candidate B | 71.7 / 82.8 / 103.4 | 82 | PASS |

The unchanged gate is **p90 < 100 ms and no task > 100 ms**, not maximum final
paint <100 ms. Candidate B's 103.4 ms maximum is retained. All three runs have
zero post-paint long tasks. Candidate p90 is modestly lower in this bracket, but
the baseline also passes; this is not evidence of a robust general speedup.

Full cycle15/walk15 small CPU×4 p90 is **78.2 / 87.0 ms**, with toggle task maxima
**67 / 65 ms**. Both pass. Earlier variable outcomes remain in
[the previous compact measurement](perf-compact-final.md); this fresh result
does not erase them or prove the earlier intermittent touch issue fixed.

## 2. Large full-detail completion — UNMET

**Implemented:** exact prepared path/hit sharing, traversal-direction-aware
reuse, compact editor metadata, and eager compatibility projection. Full-detail
geometry, paint, bounds and hit targets remain exact before publication.

**Rejected:** geometry metrics/inverse-arc and span cache prototypes. They did
not produce a measured gain and were removed. Only opt-in native
`layout-profile` reconstruction diagnostics and the example's `painted` argument
remain; the ordinary app has no new metrics cache or profiling timers. See
[the experiment report](geometry-reconstruction-experiment.md).

Both full replays contain **15 edits per Grid per CPU rate**, actual Break
changes, full-stage completion, no missing samples and zero reported runtime
errors. Both strict commands exit **1** for acceptance-budget failures.

| Workload | CPU×4 200×200 median / max, ms | CPU×4 199×200 median / max, ms | CPU×1 200×200 median / max, ms |
|---|---:|---:|---:|
| Repeated three-state cycle15 | 2545.6 / 2809.3 | 2922.4 / 3493.8 | 533.6 / 586.7 |
| Distinct interior Pivot walk15 | 2412.1 / 2737.8 | 2804.9 / 3212.1 | 543.9 / 1049.0 |

The unchanged **500 ms final-paint gates fail**: observed 200×200 medians were
**2.41–2.55 s**. The intermediate estimate of roughly 2.3 s was not an acceptance
target and does not replace the 500 ms requirement.
CPU×4 200×200 first-geometry medians **384.5 / 384.0 ms** are provisional-picture
diagnostics, not final-detail acceptance. Completion medians including the
800 ms quiet window are **3340.5 / 3200.3 ms**; 199×200 is **3720.1 / 3600.4 ms**.

Workflows3 Grid200 adoption: first-ready **956.6 ms**, final paint **5085.1 ms**,
completion including quiet **5479.1 ms**, over its **5000 ms** gate. Cold-load
acceptance passes: CPU×4 at 10 Mbit/s, 40 ms RTT **2733.6 / 2905.7 ms**; warm
service-worker reloads **728.7 / 580.0 ms**, respectively.

### Compatibility and retained-cache tradeoffs

- `DisplayItem` now constructs **`path: Arc<DisplayPath>`**, replacing the old
  `d` struct-literal field: use `path: DisplayPath::from(d).into()`. Deref/COW
  preserves `item.d` reads, String methods and assignment; moving the String out
  requires an explicit clone. `HitShape` path storage is now `Arc<BezPath>`.
  These are public Rust source API changes; workspace consumers were adapted.
- `EditorList::header()` contains root/group metadata and the eager base only;
  it is not the complete logical item vector. Use `len`, `item`, bounds/run
  visitors, or explicit **`to_display_list()`** for eager consumers and oracles.
  The trailing-Glyph fallback is covered by the full native suite.
- Prepared renderer record ceiling is explicitly larger: **64 → 128 MiB**,
  at most **262,144 entries**, with two traversal-direction candidates per
  physical position. Cache misses remain correct when retention is refused.
  Hash-table allocation, geometry pinned by live lists, compact list bindings,
  membership/index data and allocator overhead are additional: **128 MiB is not
  a total browser-memory cap**.
- Earlier allocation probes report approximately **14.5 MiB** table upper bound
  and retained estimates **66.28 MiB (200×200)**, **115.20 MiB (199×200)**, and
  **131.14 MiB** for an alternate central-Pivot sequence. These historical native
  estimates include costs beyond the record limit; they are not new browser
  live-allocation measurements. See
  [shared payloads](full-detail-shared-paths.md) and
  [compact lists](compact-editor-list.md).

## 3. Long tasks and workflows — partly improved, UNMET overall

**Implemented:** 50 ms paired-field Resize coalescing and cooperative derivation;
batched decorative Pivot circles for overlays above 128 dots (64 per path,
GridFrame-based interaction retained); owned Blob-URL Print previews; toolbar
visibility reads batched before tabindex writes across toolbars. Conservative
Print preview stroke grouping retains raster/paint exclusions.

| CPU×4 task window | Cycle15 maximum, ms | Walk15 maximum, ms |
|---|---:|---:|
| 20×20 Resize | 82 | 88 |
| 200×200 Resize | 94 | 90 |
| 199×200 Resize | **126 — FAIL** | 95 |
| 200×200 toggles | 52 | 64 |
| 199×200 toggles | 87 | 66 |

Small Resize passes in both runs. The 199×200 cycle Resize failure remains;
the passing walk is not substituted for it.

Workflows3: **106/106 valid samples, zero runtime errors, 13 budget overruns,
strict exit 1**. Three large Free graph edit/Undo/Redo repetitions, four sustained
pan/zoom gestures and nine Document/history churn cycles completed. All gesture
gates pass. Small previews decode and settings survive remount; large previews
explicitly defer Artifact construction. Download and OS printing are outside
these performance windows.

| Workflow | Maximum task, ms |
|---|---:|
| Initial Free graph adoption | **108** |
| Nine churn Free graph adoptions | **150** |
| Large Export first route use | **106** |
| Small Export reopening | **102** |
| Small Print opening / settings | 92 / 99 |
| Large Print opening | 84 |

The 13 overruns are the initial and nine churn Free adoptions, two Export
windows, and Grid200 completion. Print passes this run with limited margin;
this does not close all workflow tasks.

### Memory, history cap and Blob lifecycle

- History remains **32 MiB web / 64 MiB native**. Published colour fingerprints,
  palette slots and owned branch baselines count toward command-history bytes;
  no Knot or Scene is retained by a colour snapshot. Folding retains at least
  one undoable entry, so the cap is not an absolute bound for one oversized
  gesture. Native cap/coalescing/branch and nearest-snapshot-release tests pass.
  Browser churn does not itself saturate the 32 MiB cap.
- Workflows3 post-warmup JS heap: **3,342,144 → 3,370,332 bytes** across six
  samples; range **28,188 bytes**, slope **5381.8 bytes/cycle**. Plateau PASS.
- Wasm linear-memory capacity: **271,974,400 bytes (259.375 MiB)** throughout all
  nine cycles; post-warmup range/slope **zero**. Plateau PASS. This is capacity,
  not live allocations or process RSS; renderer RSS is unavailable.
- DOM counters are stable at **5 documents / 7911 nodes / 44 listeners** across
  all nine cycles. No total runtime-memory ceiling is inferred from these values.
- A separate, untimed browser lifecycle test on the same preserved candidate
  opened 20×20 Print three times, changed paper each time, decoded the previews,
  and closed each route: **6 Blob URLs created, 6 revoked, 0 live**. Every SVG
  contains geometry; replaced URLs fail fresh image loading. Exactly one URL
  remains while a preview is mounted. The original canvas and SVG DOM identities
  survive replacements and route closes. **12 lifecycle checks plus no runtime
  exceptions pass.** This is bounded lifecycle evidence, not an indefinite soak.
- The first version of this temporary probe failed at `fetch(blob:)` under
  production `connect-src 'self'`. The fixture was repaired to inspect the Blob
  at creation and test revoked URLs through permitted image loading. The initial
  failure log is retained as `four-reviewed-blob.log`; the successful check is
  `four-reviewed-blob-repaired.log` and `four-reviewed-blob.json`. CSP and
  production code were unchanged.

## 4. Exact Undo tint restoration — PASS

**Implemented:** stable history-position colour snapshots and guarded
publication, including pending/unpublished positions, branch inheritance,
coalescing, cap folding, cancellation and stale slow jobs.

All **six browser walk history checks** pass: 20×20, 200×200 and 199×200 at CPU×4
and ×1. Each makes 15 distinct interior edits, captures the rendered states
before/after the last edit, then uses real Undo and Redo. Geometry, exact
fill/stroke arrays, cursor positions and full-stage idle match. Every
`undoColoursEqual` and `redoColoursEqual` is **true**. Reports explicitly record
**`allowLegacyColours: false`** and **`baselineDiagnosticsOnly: false`**; the
summary independently asserts these flags and all six checks. Cycle15 has no
history checks; the walk supplies that evidence.

All **10 native history-colour integration tests** pass, including complete
15-step backward/forward 20×20 and 200×200 walks, origin equality, palette and
override changes, exact SVG restoration, pending branch baselines and stale-job
rejection. Studio's painted-colour edit/Undo contract also passes.

## Verification ledger and reproduction

| Check | Result |
|---|---|
| `cargo test --workspace --all-features` | **1428 passed, 0 failed, 9 ignored**, including doctests |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | PASS |
| `cargo fmt --all -- --check`; `git diff --check` | PASS |
| Bun performance harness tests | **23 passed**, 6345 assertions |
| Studio / touch / Free graph | **33 / 17 / 13 passed** |
| UX polish / SVG paint / latest accessibility-focus fixture | **20 / 9 / 20 passed** |
| Additional Blob lifecycle / runtime check | **12 + 1 passed** after fixture repair |

The full suite includes Screen-detail, canvas incremental/offscreen list,
shared-path COW/direction reuse, trailing-Glyph fallback, Print raster equality,
coalesced mounted Resize and output-route mount/binding checks. The **9 ignored**
tests remain explicitly ignored diagnostics/platform-dependent cases, including
the large native full-geometry oracle; they were not silently counted as passes.
No native lint/test repairs were needed. The only fixture repair during this
verification was the temporary Blob probe described above.

Raw evidence is `/tmp/opencode/four-reviewed-*`: source/build/baseline manifests,
command argv/environment/process snapshots/exit status/disk records, logs, JSON
samples, and the preserved public directory. Functional screenshots are under
`/tmp/opencode/four-reviewed-browser`. Accessibility uses the current production
JavaScript extracted into a standalone fixture; UX uses a static server over the
preserved release. Acceptance commands were:

```sh
bun apps/knotwork-app/tests/e2e/perf-small.ts /tmp/opencode/four-reviewed-public --runs 15 --cpu 4 --strict --json /tmp/opencode/four-reviewed-small15-A.json
bun apps/knotwork-app/tests/e2e/perf-small.ts /tmp/opencode/ui-baseline-public --runs 15 --cpu 4 --strict --json /tmp/opencode/four-reviewed-small15-baseline.json
bun apps/knotwork-app/tests/e2e/perf-small.ts /tmp/opencode/four-reviewed-public --runs 15 --cpu 4 --strict --json /tmp/opencode/four-reviewed-small15-B.json
bun apps/knotwork-app/tests/e2e/perf.ts /tmp/opencode/four-reviewed-public --runs 15 --strict --json /tmp/opencode/four-reviewed-cycle15.json
bun apps/knotwork-app/tests/e2e/perf.ts /tmp/opencode/four-reviewed-public --walk --runs 15 --strict --json /tmp/opencode/four-reviewed-walk15.json
bun apps/knotwork-app/tests/e2e/perf-workflows.ts /tmp/opencode/four-reviewed-public --label four-reviewed --cpu 4 --runs 3 --strict --json /tmp/opencode/four-reviewed-workflows3.json
```

**Remaining acceptance:** large final-detail latency, 199×200 Resize task
variability, initial/churn Free graph adoption tasks, Export tasks and Grid200
workflow completion. No commits or pushes were made.
