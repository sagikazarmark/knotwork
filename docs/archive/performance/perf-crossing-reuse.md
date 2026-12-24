# Exact-input Crossing reach reuse — 2026-11-02

Base: `346e185`; candidate is the uncommitted working tree. The original native
experiment used single-job Cargo in devenv, dev debug disabled and incremental
off. Browser verification resumed after an environment restart; see below.
No commits or pushes.

## Result

The native experiment retained Crossing reach reuse. Unlike the discarded piece-side cache
(`perf-piece-reuse.md`), it avoids a substantial measured cost. Profiling a
199×200 corner cycle found about **105 ms in 794 reach traces**, inside about
**167 ms of Crossing work**. Roughly 62 ms was the remaining Crossing work.
Fine-grained profiling perturbs timing; comparisons below disable it.

**Browser verdict:** small-Grid and repeated-state improvements are measurable,
but strict performance acceptance still fails. The distinct-interior 199×200
walk does not demonstrate a consistent gain and is slower at CPU ×4 in this
run. Do not generalise repeated-state savings to arbitrary local edits.

Initial one-generation paired layout measurements:

| Grid | Samples | Fresh median | Cached median |
|---|---:|---:|---:|
| 20×20 | 15 | 11.721 ms | 3.208 ms |
| 200×200 | 9 | 339.097 ms | 242.705 ms |
| 199×200 corner cycle | 9 | 387.856 ms | 390.488 ms |

Square Grids reused most traces after the first edit. The coprime Grid's corner
cycle changed all exact global-arc inputs and missed. Three bounded generations
were then retained to support Undo and repeated states, without relaxing keys.

## Final geometry strategy

`LayoutBuilder::with_reuse(Option<Arc<LayoutReuse>>)` enables lookup/population;
`finish_with_reuse` returns `(Scene, Option<Arc<LayoutReuse>>, LayoutReuseStats)`.
The ordinary `layout`/`finish` path remains the uncached reference.

The cache is consulted only after `straight_reach_dominates` declines the
analytic shortcut. Payload: the two floats returned by `traced_reach`.
Full ordered `u64` slices encode floating-point bits and structure; a BTreeMap
compares complete keys. No hash-only hit, topology identity or rounded geometry.

The key captures:

- Actual over-piece sliced BezPath and the over crossing's local distance.
- Dilation, outline and reach flatten tolerance.
- Both under edges' actual before/after slices, including every point, global
  arc length and vertex kind, signed half-width and orientation.
- The under path's segment geometry, lengths and **unmodified cumulative arc
  lengths** covering all subsequent offset queries, plus neighbours and a
  numerical margin.

The current slicing resolves interpolation-neighbour dependencies before lookup.
The over path can then be flattened and its halo built only on a miss. Refinement
queries interpolate within the keyed sample interval. Wrapping/clamping windows,
full pieces, large footprints and non-finite inputs bypass reuse. The interval
must be strictly inside the under path's length, making modulo/clamp the identity;
absolute cumulative lengths preserve the reference's subtraction rounding.
Keys are capped at 2,048 words; pieces at 32 segments / 100 mm.

Only direct closed integer-row Grids, plain weave, default effective Style,
Screen/Painted, default tolerances, no Masks/Flips/Terminations/Capsules/overrides
are eligible. `with_warp` disables reuse in either call order. Other inputs run
fresh. Every Scene item, warning, Region and CrossingInfo (including over_s_mm)
is emitted from current geometry and metadata.

Three immutable generations retain at most 8 MiB of estimated entry allocations;
each generation has an 8/3 MiB allowance. Arc slices share keys on hits. The
estimate includes a conservative 256 bytes per entry for map/value/Arc overhead;
small snapshot headers are excluded. One active builder adds at most one
generation. The app does not store generations in history. Destruction remains
synchronous but bounded; no hard disposal-latency claim is made.

`Derived` retains only accepted full-layout snapshots. A `DeriveJob` captures
the previous snapshot and publishes its replacement only through the existing
revision/glyph/mode checks in `accept_scene`. Skeleton publication never changes
the accepted snapshot. Cancellation discards job-local entries. Failed and stale
jobs cannot publish. Accepted ineligible geometry clears the cache.

## Measured candidate

Paired execution alternates order and checks complete Scene equality. Initial
population is excluded from summaries; the first actual edit is retained.
Both results coexist for equality checks; destruction is outside layout timers.

Three-generation geometry, 199×200 corner cycle, 12 edits:
**401.871 → 298.696 ms**. First two edits still miss; repeated states then hit
793–794 traces. This is repeat-state reuse, not a claim of locality on those
first two edits.

To test genuine local reuse, a separate `paired walk` puts a new Horizontal or
Vertical Break at each successive interior Pivot (no no-op edits, no repeats).
On 199×200, nine edits measured **413.478 → 367.992 ms** median, with **194–574
hits per edit** out of 798–814 traces. One cached outlier was 605.672 ms versus
a fresh maximum of 428.087 ms; this run supports median savings, not a worst-case
latency improvement. Full Scene equality passed every pair.

### Real native app derivation

`layout_reuse_perf` measures `Derived::derive_sync`, including topology, Scene,
colour matching and DisplayLists. Two retained Derived instances are paired;
the cold side clears only its reach snapshot. Both therefore include cache
population overhead. Scene and Lists equality are asserted after each pair.
Old Scene/List garbage collection occurs after timing.

| Grid | Edits | Cold median | Retained median | Reduction |
|---|---:|---:|---:|---:|
| 20×20 | 12 | 14.159 ms | 4.199 ms | 70.3% |
| 200×200 | 12 | 646.193 ms | 540.059 ms | 16.4% |
| 199×200 corner cycle | 12 | 737.838 ms | 634.830 ms | 14.0% |

These app runs preceded the final conservative interpolation-margin widening;
the widened-key geometry rerun retained large gains (20×20 12.073 → 2.876 ms;
200×200 358.570 → 250.679 ms). Those reruns showed system timing outliers and
are not browser acceptance measurements. Final snapshot estimates: about
331 KB at 20×20, 3.45 MB at 200×200, and 3.54 MB after the long-Strand walk.

## Verification

- Geometry and app reuse-counter regressions each failed before implementation.
- Full Scene parity: corner cycle, actual joins/splits, 100 small seeded/stepped
  derivations with Skeleton checkpoints, dense Breaks, and large paired runs.
- A separate regression verifies nonzero reuse during distinct interior edits
  starting from a single long Strand, without revisiting prior states.
- App tests: real History Undo/Redo, fresh Scene parity, forced-True fallback,
  cancellation after Skeleton publication, stale finished-job rejection.
- Custom warp in either attachment order and non-default Style bypasses.
- Full knotwork-geom all-feature suite and full native knotwork-app suite passed; one
  pre-existing browser-only test is ignored.
- Strict Clippy passed for both crates. Native app all-target tests need
  `--features tokio/rt` for existing lifecycle tests; without it those tests
  do not compile. No dependency configuration was changed to mask that.
- `cargo check -p knotwork-geom --no-default-features` passed.

## Reproduction

Use `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` with:

```sh
devenv shell -- cargo run --release -p knotwork-geom --features layout-profile --example edit_perf -- 199 200 3
devenv shell -- cargo run --release -p knotwork-geom --example edit_perf -- 200 200 12 paired
devenv shell -- cargo run --release -p knotwork-geom --example edit_perf -- 199 200 9 paired walk
devenv shell -- cargo run --release -p knotwork-app --no-default-features --example layout_reuse_perf -- 20 20 12
```

Limits: default Style only; new long-Strand arc origins can miss globally;
key preparation and all non-reach geometry still run; bounded memory is an
allocation estimate, not RSS. Browser final-paint budgets remain unmet.

## Resumed browser verification — 2026-11-02

### Provenance and evidence limits

- Candidate public build **`1b3024405343777b`** survived the restart at
  `target/dx/knotwork-app/release/web/public`. It was copied to
  `/tmp/opencode/knot-reuse-candidate-public` before building the baseline,
  validated with `release.py validate`, and restored to the usual public path
  afterwards. These measurements identify those preserved bytes. The original
  candidate build log and temporary pre-interruption measurements are gone;
  its complete build procedure and source-to-byte correspondence were not
  independently reconstructed in this session.
- Baseline **`c057cbaf8567a272`** was built from a detached worktree at exact
  `346e185277639e2ed599ac44fc646c7fcfc9af6b`, located at
  `/tmp/opencode/knot-reuse-baseline-source`. No baseline tracked source was
  changed. The build used the primary `target` compile cache and the existing
  locked npm installation. Its public tree is preserved separately at
  `/tmp/opencode/knot-reuse-baseline-public`.
- The baseline ran the actual `scripts/web-release.sh`: tool/version checks,
  notices, CSS, dx release, split check (23,421 symbols, no shared bytes),
  precache (23 files), pruning, identity validation and all three size gates
  passed. dx build/bundle reported 183.03 s; this is not total script duration.
  Its existing debug-symbol warning remains in the log.
- Linux x86_64, Chromium **156.0.8078.73**, Rust **1.99.1**, dx **0.7.10**,
  cargo-about **0.9.0**, Bun **1.4.0** (`/usr/local/bin/bun`; default Bun is
  1.4.2). Chromium executable:
  `/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium`.
  CPU ×4 is an emulated proxy, not a physical reference-device measurement.
- All browser timings were sequential, after builds/native checks finished.
  Order: baseline small9, candidate small9, baseline small9, candidate small9,
  candidate full15, baseline full15, candidate walk15 (failed colour assertion),
  focused History probes, corrected candidate walk15, baseline walk15.
  No CPU/DOM/SVG tracing probes were enabled in accepted timing runs.
- Raw JSON/logs and `public-sha256.json` are under
  `/tmp/opencode/knot-reuse-evidence/`. They are temporary, not committed
  evidence. Tables here preserve rounded results if that directory disappears.
  Original native figures and pre-implementation failure claims above are the
  inherited experiment record; their lost raw evidence was not recreated.

### Alternating small9, CPU ×4

Nine measured edits each; first edit included. All samples valid, no exceptions.
Each strict invocation exited 1. Milliseconds:

| Run | Final median | p90 | Maximum | Derive median | Longest task |
|---|---:|---:|---:|---:|---:|
| Baseline 1 | 176.4 | 189.6 | 214.1 | 82.5 | 140 |
| Candidate 1 | 124.4 | 138.0 | 169.5 | 30.8 | 99 |
| Baseline 2 | 175.0 | 195.1 | 199.3 | 82.5 | 132 |
| Candidate 2 | 126.4 | 140.5 | 165.8 | 27.9 | 103 |

Both pairs improve median/p90, but neither candidate p90 meets 100 ms.
The candidate task gate passes only in round 1. Post-paint long tasks were zero
in all four runs. Evidence: `{baseline,candidate}-small9-{1,2}.{json,log}`.

### Full repeated-three-state cycle, 15 samples per Grid and CPU rate

Each build completed 90 toggles plus six resizes, with zero sample errors,
timeouts or runtime exceptions. All toggles reached full-stage idle. Both
strict processes exited 1: sample validity and cold load pass; all six edit
latency/task gates fail. The task gates include resizes, not just toggles.

Final toggle-to-paint milliseconds (B = baseline, C = candidate):

| CPU | Grid | B median / p90 / max | C median / p90 / max | B / C derive median |
|---|---|---|---|---|
| ×4 | 20×20 | 188.5 / 222.4 / 224.1 | 135.7 / 167.6 / 176.9 | 84.9 / 30.3 |
| ×4 | 200×200 | 6072.8 / 6432.8 / 6475.2 | 5240.1 / 5635.9 / 5894.4 | 4224.4 / 3452.0 |
| ×4 | 199×200 | 6797.4 / 7371.2 / 7455.3 | 5384.9 / 6006.4 / 6434.9 | 5131.7 / 3962.5 |
| ×1 | 20×20 | 43.8 / 47.8 / 58.3 | 30.6 / 33.7 / 43.7 | 20.2 / 6.9 |
| ×1 | 200×200 | 1045.9 / 1067.7 / 1150.8 | 897.5 / 946.3 / 960.3 | 852.5 / 714.8 |
| ×1 | 199×200 | 1160.5 / 1312.4 / 1384.0 | 1053.3 / 1149.9 / 1190.4 | 970.1 / 861.0 |

| CPU ×4 Grid | B longest toggle / resize task | C longest toggle / resize task | B / C first geometry paint median |
|---|---|---|---|
| 20×20 | 153 / 304 | 90 / 292 | 188.5 / 135.7 |
| 200×200 | 75 / 147 | 91 / 117 | 541.8 / 530.7 |
| 199×200 | 73 / 136 | 64 / 150 | 518.7 / 470.4 |

Cold/warm interactive: CPU ×4 B **3094.4 / 806.9**, C **2981.0 / 627.2** ms;
CPU ×1 B **581.6 / 285.9**, C **604.2 / 372.9** ms.
CPU ×4 uses 10 Mbit/s, 40 ms network emulation for load. First geometry paint is
diagnostic and does not satisfy the final-latency gate. Evidence:
`{baseline,candidate}-perf15.{json,log}`.

### Distinct interior walk, separately measured

`--walk` resets each Grid to a fresh Plait and edits 15 previously unedited
interior Pivots `(6 + 2i, 3)`, checking cursor row 3, columns 3–17 and None→
Horizontal changes. No repeated states or no-op edits are pooled with the
cycle above. After each Grid, real Ctrl-Z / Ctrl-Shift-Z commands verify the
Break/Strand-count cursor, full-stage idle and ordered rendered geometry.

The first candidate run incorrectly required historical colour equality and
timed out after the 20×20 walk. A focused 15-edit replay reproduced it on both
builds: every path's `d` matched, but some stroke colours differed after Undo.
`ColourSlots::next` matches palette slots from the preceding Knot; History does
not restore them. The harness now asserts `d`, `stroke-width`, `opacity` and
`transform` equality and records fill/stroke equality separately. On both
builds and CPU rates, Undo colour equality is false for the square Grids and
true for 199×200; Redo colour equality is true throughout. This is a geometry
check, not a claim of exact historical colour restoration or cross-build pixel
parity. The failed run is retained as `candidate-walk15-colour-assertion-failed.*`
and contributes no accepted timing samples.

Corrected runs each completed **90 toggles, six resizes and six Undo/Redo
geometry checks**, with no errors, timeouts or exceptions. Both strict runs
exit 1: the three latency gates and 20×20 task gate fail; both large-Grid task
gates, load and sample validity pass.

| CPU | Grid | B median / p90 / max | C median / p90 / max | B / C derive median |
|---|---|---|---|---|
| ×4 | 20×20 | 183.2 / 188.1 / 208.4 | 133.7 / 149.6 / 154.4 | 93.1 / 42.9 |
| ×4 | 200×200 | 5854.1 / 6517.9 / 6644.3 | 5417.3 / 6088.4 / 6132.6 | 4066.5 / 3575.4 |
| ×4 | 199×200 | 5666.0 / 6199.5 / 6330.4 | 5952.1 / 6928.8 / 7111.4 | 4269.9 / 4342.9 |
| ×1 | 20×20 | 41.4 / 43.6 / 45.4 | 31.2 / 33.5 / 33.5 | 21.9 / 10.2 |
| ×1 | 200×200 | 994.1 / 1008.5 / 1012.8 | 858.4 / 893.2 / 894.1 | 821.9 / 696.9 |
| ×1 | 199×200 | 1121.4 / 1163.5 / 1641.4 | 1112.2 / 1221.5 / 1851.9 | 943.3 / 945.5 |

| CPU ×4 Grid | B longest toggle / resize task | C longest toggle / resize task | B / C first geometry paint median |
|---|---|---|---|
| 20×20 | 130 / 310 | 87 / 293 | 183.2 / 133.7 |
| 200×200 | 66 / 77 | 70 / 91 | 524.2 / 567.5 |
| 199×200 | 67 / 98 | 57 / 97 | 478.8 / 499.5 |

Cold/warm interactive: CPU ×4 B **2847.7 / 738.4**, C **2927.2 / 768.0** ms;
CPU ×1 B **528.8 / 258.3**, C **621.3 / 368.3** ms.
The 199×200 CPU ×4 median and maximum are worse by **5.0% / 12.3%**; CPU ×1
median is nearly unchanged and its maximum is worse. This single walk pair
does not establish a general long-Strand gain. Evidence:
`{baseline,candidate}-walk15.{json,log}`.

`completion` in JSON includes the harness's 300/800 ms quiet period and polling;
it is not a pure app completion timer. JS heap/DOM snapshots are recorded but
do not measure Wasm allocations, process RSS, peak retention or leaks.

### Checks rerun after restart

With `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` in devenv:

- `cargo test --locked -p knotwork-geom --all-features`: **124 tests + 2 doctests** pass.
- `cargo test --locked -p knotwork-app --no-default-features --features tokio/rt`:
  **436 tests** pass; **1** browser-only test ignored.
- `cargo clippy --locked -p knotwork-geom --all-features --all-targets -- -D warnings`
  and app equivalent with `--no-default-features --features tokio/rt`: pass.
- `cargo check --locked -p knotwork-geom --no-default-features`,
  `cargo fmt --all -- --check`, `git diff --check`: pass.
- Bun `perf-gate`, `perf-small-tasks`, `perf-svg-profile` tests: **7 pass**.
  Initial SVG tests could not find Chromium; rerun with explicit `CHROME` passed.
- Full corrected walk replay exercises the changed harness's History check.
  No production source changes were made during this verification session.

### Browser reproduction

Use the preserved public trees above, with the current primary-worktree harness:

```sh
export CHROME=/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium
export E2E_TMP=/tmp/opencode/knot-reuse-browser
# Run sequentially, substituting baseline/candidate and distinct JSON paths.
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-small.ts /tmp/opencode/knot-reuse-candidate-public --runs 9 --json /tmp/opencode/small.json --strict
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf.ts /tmp/opencode/knot-reuse-candidate-public --runs 15 --json /tmp/opencode/perf.json --strict
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf.ts /tmp/opencode/knot-reuse-candidate-public --runs 15 --json /tmp/opencode/walk.json --strict --walk
```

## Native overhead follow-up — 2026-11-02

Scope: reuse implementation and `layout.rs::reach_key`, native examples and
regressions. App publication/lifetime logic needed no change. All commands used
devenv with `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`. No browser or web build was run;
the browser verdict above still stands. No commits or pushes.

### Reproduction matters

Before changing the implementation, the existing 15-edit native `paired walk`
was repeated: fresh/cached medians **402.439/364.191 ms**, then
**414.098/354.071 ms**. Its centre-row alternating Horizontal/Vertical edits are
different from the browser's all-Horizontal row-3 walk.

The examples now accept `browser-walk`, matching the browser's 15 distinct
Pivots `(6 + 2i, 3)`. With diagnostic counters added but the original cache
strategy intact, two unprofiled runs were **384.173/384.790 ms** and
**389.292/386.748 ms**. Thus the near-flat median is reproducible natively on
the matching edit sequence. All paired runs assert complete Scene equality;
the app example also asserts DisplayLists equality.

Across those edits, the exact hit sequence is:

```text
2, 5, 776, 7, 7, 767, 9, 11, 757, 11, 15, 747, 13, 19, 737
```

Two edits in three compute almost every reach again (795–809 misses); every
third edit benefits substantially. Older generations add only 0–6 hits per edit
on this walk. This is measured exact-input churn, not a basis for rebasing or
rounding the keys. It explains why the repeated-state result cannot predict
the walk median. No sampled low-hit bypass was retained: it could suppress the
next edit's large benefit.

### Isolated costs and one-generation experiment

`layout-profile` now records key preparation, lookup, fresh computation and
retention separately, plus thread-local generation destruction time. Ordinary
builds contain no timing clocks. Work counters include previous-generation hits,
lookup probes, key words and buffer-growing preparations.

On the original miss-heavy 199×200 browser walk, diagnostic costs per edit were:

| Work | Native milliseconds |
|---|---:|
| Key preparation | 2.65–3.06 |
| Lookup, after three generations fill | 0.82–0.92 |
| Fresh reach computation | 105–109 |
| Map retention, excluding miss Arc allocation in this original probe | 0.17–0.21 |
| Retired-generation destruction | 0.046–0.146 |

These are instrumented costs, not unprofiled latency estimates. Destruction
counts actual last-owner entry destruction, not Arc decrements. The native
geometry example transfers its previous snapshot into the builder, so retirement
is within its cached layout timer; the app retains the accepted owner until
publication, also within `derive_sync` timing.

Temporarily reducing retention to one generation measured **397.721/394.020 ms**
on the walk. It removed all hits in the corner cycle, measuring
**397.195/399.163 ms** over nine edits. Three generations were restored: the
small lookup cost does not justify losing repeat-state reuse. The one-generation
experiment retained the same total byte ceiling, so its per-generation allowance
was larger; these inputs were below either allowance.

### Retained optimization

- Refill one builder-local `Vec<u64>` instead of allocating/growing a new
  temporary key for every traced Crossing. Copy to an exact-sized Arc slice only
  for a retained miss; previous keys remain shared on hits.
- Return immediately for a current-generation hit; it is already retained.
- Remove the second `contains_key` traversal before insertion: the first lookup
  already proved absence. Check the generation byte budget before allocating
  a miss's owned key.
- Keep every key word, bit representation, eligibility check, generation count,
  byte bound and publication rule. Traced reach arithmetic is untouched.

Buffer-growing preparations dropped from **794–826 to 1 per large layout**.
Instrumented key preparation became **2.28–2.49 ms** on miss-heavy edits and
**1.92–2.12 ms** on hit-heavy edits, approximately 0.4–0.5 ms lower. Retention
now includes Arc allocation and measured 0.26–0.31 ms on miss-heavy edits;
its timer is therefore not directly comparable to the original retention probe.
Lookup and disposal remained small. Retained bytes and hit counts are identical.

Unprofiled paired measurements after the optimization:

| Sequence | Edits | Fresh median | Cached median |
|---|---:|---:|---:|
| 199×200 browser walk, run 1 | 15 | 392.591 | 383.235 |
| 199×200 browser walk, run 2 | 15 | 413.263 | 390.376 |
| 199×200 alternating centre walk | 15 | 399.776 | 359.404 |
| 199×200 repeated corner cycle | 12 | 392.816 | 292.232 |
| 20×20 browser walk | 15 | 14.482 | 5.061 |

The second optimized browser-walk run had a **567.696 ms cached outlier** versus
442.229 ms fresh maximum. Run-to-run drift exceeds the isolated preparation
saving. These tables preserve partial and repeated-state advantages, but do
not establish a robust end-to-end speedup attributable to this small change.

Real native app browser walk: **746.368 ms cold / 738.843 ms retained** median.
Both sides populate caches; this is not a cache-disabled baseline and there was
no pre-change app walk measurement in this follow-up. Scene/List equality passed.

### Regression and verification

`miss_heavy_walk_reuses_key_workspace` exercises seven real row-3 states on a
29×30 Grid, fresh Scene parity and a bounded number of buffer-growing
preparations. It failed before the fix with **114** on the initial layout, then
passed (one per layout). A cache-level test covers same-generation duplicate
retention, previous-generation hits, one-bit float changes, signed zero, and
shorter keys after longer preparations.

- Full `knotwork-geom --all-features`: **126 tests + 2 doctests passed**.
- App `layout_reuse` tests: **2 passed**, including real Undo/Redo, cancellation,
  stale publication rejection and forced-True fallback.
- Strict all-target/all-feature geometry Clippy and native app example Clippy
  passed; geometry `--no-default-features` check passed.
- Formatting and diff whitespace checks passed.

Additional reproduction (same environment variables as above):

```sh
devenv shell -- cargo run --release --locked -p knotwork-geom --example edit_perf -- 199 200 15 paired browser-walk
devenv shell -- cargo run --release --locked -p knotwork-geom --features layout-profile --example edit_perf -- 199 200 15 paired browser-walk
devenv shell -- cargo run --release --locked -p knotwork-app --no-default-features --example layout_reuse_perf -- 199 200 15 browser-walk
devenv shell -- cargo test --locked -p knotwork-geom --test reuse miss_heavy_walk_reuses_key_workspace
```

## Final current-source browser build — 2026-11-02

**Conclusion:** the key-buffer candidate improves small Grids and the 200×200
walk, but does **not** establish consistent long-Strand improvement or absence
of regression. Strict performance acceptance remains unmet. These
comparisons measure the entire reuse candidate against clean `346e185`, not the
isolated benefit of the key-buffer optimization.

### Provenance and checks

- Rebuilt the actual current source as **`8f1e306dd9f0cc09`**, preserved at
  `/tmp/opencode/knot-reuse-final-public` and left at the normal release public
  path. SHA-256 manifests cover tracked and untracked source before the build,
  verify unchanged source afterward, and identify every resulting public file.
  Source-manifest SHA-256:
  `efe4321f999c69f8e2c7eb47637ea4cd87b391585500c50ef49b713526ae89c3`.
- Baseline **`c057cbaf8567a272`** remains at
  `/tmp/opencode/knot-reuse-baseline-public`, from exact clean tracked source
  `346e185277639e2ed599ac44fc646c7fcfc9af6b`. Both its bytes and the preserved
  earlier candidate **`1b3024405343777b`** matched the previous public manifest.
- `devenv shell -- cargo clippy --locked --workspace --all-features --all-targets
  -- -D warnings` passed. Actual `scripts/web-release.sh` passed tool checks,
  notices, CSS, dx build, split check (**23,429** non-overlapping data symbols),
  precache (**23** entries), pruning, identity validation and all size gates.
  dx build/bundle: **169.07 s**, not total script time. Initial raw/gzip/brotli:
  **7.28/2.68/1.91 MB**; all Wasm gzip **4.76 MB**; main Wasm brotli **1.87 MB**.
- After final browser verification, `cargo test --workspace --all-features`
  passed across the complete workspace, including doctests, using one build job
  with dev/test debug information and incremental compilation disabled.
- Build environment: `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`, real devenv, Rust **1.99.1**,
  dx **0.7.10**, cargo-about **0.9.0**, `/usr/local/bin/bun` **1.4.0** first on
  PATH inside devenv. Existing split/debug-symbol warning remains.
- Browser: the same Nix Chromium **156.0.8078.73** path documented above.
  All builds and browsers ran sequentially, with 900-second command deadlines,
  no competing builds/browser sessions, and no diagnostic timing probes.
  No production or harness edits were needed. No commits or pushes.
- Evidence: `/tmp/opencode/knot-reuse-evidence/final-*` (JSON, logs, command
  arguments/exit codes, source/public manifests). Temporary evidence is not
  committed; the rounded millisecond figures below preserve the results.

### Distinct interior walk: nine edits, repeated comparisons

Execution order: B1, C1, B2, C2, B3, C3, C3-retry. C1 failed sample validity
because CPU ×1 200×200 resize recorded `commit = −6 ms`; C3 similarly failed
the CPU ×1 199×200 resize timestamp. Both completed all toggles and History
checks, but are excluded as whole acceptance matrices. The unchanged harness
was retried; no threshold or sample validation was relaxed. Accepted pairs are
B2/C2 and B3/C3-retry (the latter has the rejected C3 between them).

Each accepted matrix has **54 valid toggles, six resizes, six Undo/Redo checks**,
zero timeouts/exceptions and full-stage idle. Geometry and recorded colours
match on Undo/Redo for this nine-edit sequence. All strict invocations exit 1.
Both accepted candidates pass load, sample validity and large-Grid task gates;
all three latency gates and the 20×20 task gate fail.

Final paint latency, **median / p90 / maximum**, milliseconds:

| Pair | CPU | Grid | Baseline | Candidate | B / C derive median |
|---|---|---|---|---|---|
| 2 | ×4 | 20×20 | 191.2 / 198.8 / 212.7 | 136.4 / 144.6 / 154.1 | 93.9 / 40.0 |
| 2 | ×4 | 200×200 | 5766.5 / 6403.5 / 6638.0 | 4817.6 / 5086.9 / 5096.7 | 3976.1 / 3221.2 |
| 2 | ×4 | 199×200 | 5862.5 / 6681.7 / 6699.8 | 6078.8 / 6391.0 / 6689.2 | 4417.4 / 4553.1 |
| 2 | ×1 | 20×20 | 42.9 / 43.2 / 44.3 | 30.7 / 32.1 / 33.5 | 21.5 / 9.4 |
| 2 | ×1 | 200×200 | 1026.3 / 1041.7 / 1042.9 | 906.6 / 913.3 / 918.0 | 838.0 / 714.5 |
| 2 | ×1 | 199×200 | 1169.9 / 1207.6 / 1224.6 | 1155.1 / 1175.6 / 1185.1 | 979.4 / 977.6 |
| 3/retry | ×4 | 20×20 | 192.0 / 199.8 / 201.9 | 136.7 / 146.0 / 152.4 | 93.3 / 44.1 |
| 3/retry | ×4 | 200×200 | 5744.2 / 6135.5 / 6216.9 | 4583.0 / 4781.0 / 5049.8 | 4003.8 / 3159.8 |
| 3/retry | ×4 | 199×200 | 6625.4 / 6687.4 / 6867.8 | 5659.4 / 5993.5 / 6294.8 | 4943.9 / 4310.4 |
| 3/retry | ×1 | 20×20 | 43.5 / 44.6 / 45.2 | 30.5 / 33.2 / 33.9 | 21.9 / 9.6 |
| 3/retry | ×1 | 200×200 | 1049.4 / 1062.9 / 1150.5 | 826.2 / 860.8 / 865.4 | 852.3 / 678.2 |
| 3/retry | ×1 | 199×200 | 1095.3 / 1141.6 / 1207.6 | 1147.7 / 1189.9 / 1213.3 | 930.8 / 967.9 |

Long-Strand median changes are **+3.7% / −14.6%** at CPU ×4 and
**−1.3% / +4.8%** at CPU ×1: inconsistent, with regressions. Rejected C1/C3
also had slower CPU ×4 long-Strand medians (**7074.0 / 7354.7 ms**) than their
baselines (**6240.7 / 6625.4 ms**); exclusion is not evidence of improvement.

### Isolated small9, CPU ×4

Order B1/C1/B2/C2; all samples valid, zero exceptions/post-paint long tasks.
All strict runs exit 1. Candidate task gates pass; candidate p90 still exceeds
100 ms. Median reductions are **28.2% / 30.9%**.

| Run | Final median | p90 | Maximum | Derive median | Longest task |
|---|---:|---:|---:|---:|---:|
| B1 | 168.9 | 191.5 | 203.2 | 79.7 | 145 |
| C1 | 121.3 | 138.3 | 152.3 | 31.2 | 89 |
| B2 | 181.0 | 198.4 | 228.0 | 82.2 | 157 |
| C2 | 125.1 | 133.4 | 161.1 | 29.0 | 86 |

### Final candidate cycle15 and functional checks

Same repeated-three-state harness/settings as the earlier baseline cycle15;
that retained baseline is a historical comparator, not a new alternating pair.
Candidate: **90 valid toggles + six resizes**, no timeouts/errors/exceptions.
Sample validity and load pass; **all six edit latency/task gates fail**, exit 1.

| CPU | Grid | Final median / p90 / maximum | Derive median | Longest toggle / resize task |
|---|---|---|---:|---|
| ×4 | 20×20 | 121.6 / 137.1 / 165.2 | 28.8 | 79 / 282 |
| ×4 | 200×200 | 4528.6 / 4755.8 / 5046.2 | 3106.2 | 72 / 103 |
| ×4 | 199×200 | 5626.0 / 6064.1 / 6814.3 | 4078.6 | 58 / 143 |
| ×1 | 20×20 | 28.8 / 43.6 / 45.7 | 6.7 | 0 / 76 |
| ×1 | 200×200 | 888.7 / 920.0 / 954.4 | 712.2 | 0 / 0 |
| ×1 | 199×200 | 993.7 / 1227.3 / 1256.1 | 819.6 | 0 / 0 |

Cold/warm interactive: CPU ×4 **2810.3 / 696.9 ms**, CPU ×1
**605.3 / 286.9 ms**. Repeated-state gains do not change the walk verdict.

Against the rebuilt release: **Studio 33**, **UX polish 20**, **touch 17**, and
**offline/update 19** checks passed. The preserved earlier candidate supplied
distinct main and Export Wasm bytes/URLs for the real two-build offline test:
old-tab lazy Export after worker restart, update consent, cache collection and
candidate offline startup/notices all passed; zero foreign requests, CSP
violations or runtime exceptions. Formatting and diff whitespace checks passed.
