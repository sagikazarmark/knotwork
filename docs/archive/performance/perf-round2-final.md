# Final performance verification — 2026-11-02

**Build `5c4f7b8e6dd7e440`: build and functional checks pass; strict performance
acceptance fails six edit gates.** Budgets are unchanged.

The tested working tree is based on `07bce65` plus the current performance and
review fixes. The build ID identifies the tested bytes, not a clean commit.

## Build and environment

Clippy, followed by the web release script, ran through `devenv shell -- env`:

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
PATH=/usr/local/bin:/tmp/opencode/cargo-about-0.9.0-x86_64-unknown-linux-musl:$PATH
cargo clippy --workspace --all-features --all-targets -- -D warnings
apps/knotwork-app/scripts/web-release.sh
```

- Strict Clippy: PASS, 35.148 s on retry. The first invocation failed after
  49.544 s on `field_reassign_with_default` in an Export test. The only Rust
  change in this verification is the equivalent `PrintOptions` initializer.
- Release: PASS, 187.405 s on retry. The first invocation was terminated by the
  tool's 120-second timeout. The retry passed tool/version, notices, CSS, split,
  identity, precache and size checks. The existing dx debug-symbol warning remains.
- Split check: 23,421 data symbols, none share bytes; 23 precached entries.
- Release directory: `target/dx/knotwork-app/release/web/public`.
- Preserved final bytes: `/tmp/opencode/knot-final-5c4f7b8e6dd7e440`.
  Recursive comparison with the release directory passed after browser checks.
- Browser: `/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium`.
- No competing Cargo builds or browser runs during performance measurement.
  Browser checks ran sequentially after the build; no further build ran.
- CPU ×4 is a local Chromium proxy, not a physical reference-device measurement.

Main wasm: 6,987,307 bytes raw, 2,629,347 gzip, 1,866,410 brotli.
Initial: 7.26 MB raw / 2.68 MB gzip / 1.91 MB brotli.
All wasm: 12.41 MB raw / 4.75 MB gzip / 3.51 MB brotli.
All: 13.45 MB raw / 4.91 MB gzip / 3.65 MB brotli.
All three size budgets passed.

## Full performance run

```sh
bun apps/knotwork-app/tests/e2e/perf.ts \
  /home/laborant/knot.orig/target/dx/knotwork-app/release/web/public \
  --runs 15 --strict --json /tmp/opencode/perf-round2-final.json
```

Wall time 285.047 s; exit 1. All 90 toggle samples were valid, with zero timeouts
and zero browser exceptions. JSON records build `5c4f7b8e6dd7e440` and full
unrounded samples. Times below are milliseconds, rounded to one decimal.

| Load | CPU ×1, localhost | CPU ×4, 10 Mbit/s / 40 ms RTT |
|---|---:|---:|
| Cold interactive | 565.7 | 2848.4 |
| Cold FCP | 232.0 | 2096.0 |
| Cold longest task | 115.0 | 326.0 |
| Warm interactive | 373.9 | 702.4 |
| Warm longest task | 0.0 | 142.0 |

| CPU | Toggle | Final paint median / p90 / max | Derive median | DOM commit median | Event Timing median | Longest task |
|---|---|---:|---:|---:|---:|---:|
| ×1 | 20×20 | 38.9 / 44.6 / 54.6 | 18.1 | 26.0 | 48.0 | 0.0 |
| ×1 | 200×200 | 978.2 / 986.8 / 1406.9 | 815.9 | 4.3 | 16.0 | 0.0 |
| ×1 | 199×200 long Strand | 1092.2 / 1104.1 / 1105.5 | 924.6 | 3.4 | 32.0 | 0.0 |
| ×4 | 20×20 | 168.1 / 191.7 / 234.2 | 75.8 | 110.3 | 176.0 | 146.0 |
| ×4 | 200×200 | 4941.6 / 5240.5 / 5509.4 | 3601.6 | 19.3 | 40.0 | 73.0 |
| ×4 | 199×200 long Strand | 5172.6 / 5517.5 / 5573.0 | 4033.5 | 13.5 | 48.0 | 53.0 |

| CPU | Resize | Final paint | Derive | DOM commit | First geometry paint | Longest task |
|---|---|---:|---:|---:|---:|---:|
| ×1 | 20×20 | 104.2 | 24.4 | 18.1 | 97.5 | 72.0 |
| ×1 | 200×200 | 1193.5 | 953.8 | 23.5 | 1193.5 | 0.0 |
| ×1 | 199×200 | 1134.1 | 943.9 | 3.7 | 173.5 | 0.0 |
| ×4 | 20×20 | 415.4 | 82.9 | 61.9 | 411.1 | 273.0 |
| ×4 | 200×200 | 6015.3 | 4077.7 | 78.1 | 6015.3 | 106.0 |
| ×4 | 199×200 | 5208.8 | 4053.2 | 17.9 | 692.0 | 123.0 |

The CPU ×4 gates fail at 191.7 ms p90 versus <100 ms for small toggles, and
5509.4 / 5573.0 ms maxima versus <500 ms for large toggles. The task gates include
resizes, so all three fail: 273 / 106 / 123 ms versus ≤100 ms. Large-toggle-only
tasks staying under 100 ms do not clear the resize-inclusive task gates.
Cold interactive <5 s and sample integrity pass.

First geometry paint is **diagnostic**, not final-completion acceptance:

| CPU | Toggle | First geometry paint median / p90 / max |
|---|---|---:|
| ×1 | 20×20 | 38.9 / 44.6 / 54.6 |
| ×1 | 200×200 | 109.1 / 116.3 / 125.6 |
| ×1 | 199×200 | 120.5 / 125.9 / 139.0 |
| ×4 | 20×20 | 168.1 / 191.7 / 234.1 |
| ×4 | 200×200 | 457.0 / 503.9 / 506.3 |
| ×4 | 199×200 | 448.7 / 472.1 / 475.3 |

A zero longest-task result means no Long Tasks API entry in the measured window;
it does not mean no main-thread work occurred.

## Small replay and controlled preserved-candidate comparison

Every run used `perf-small.ts <public> --runs 9 --strict --json <path>`, CPU ×4,
1366×768, fresh browser launch/profile, with the first toggle retained.
No CSS override, tracing, CPU profiling or invalidation instrumentation was used.
The corrected task window includes input through quiet completion, including
deferred work after paint. Harness tests passed: 4 tests / 23 assertions.

After the standalone final replay, A/B ran in the requested order:
baseline, candidate, baseline, candidate. Here **baseline means preserved
`5d6d5ab2665b9ded`**, and candidate means final `5c4f7b8e6dd7e440`.

| Run | Paint median / p90 / max | Commit median | Derive median | Post-DOM median | Longest task | Wall seconds |
|---|---:|---:|---:|---:|---:|---:|
| Standalone final | 161.3 / 172.1 / 187.8 | 107.1 | 75.2 | 53.5 | 129 | 7.788 |
| Baseline 1 | 190.4 / 199.8 / 208.7 | 110.6 | 75.2 | 79.8 | 129 | 7.819 |
| Candidate 1 | 170.4 / 185.4 / 192.4 | 111.9 | 75.9 | 58.9 | 129 | 7.900 |
| Baseline 2 | 196.5 / 206.2 / 219.3 | 116.3 | 78.1 | 81.4 | 134 | 7.988 |
| Candidate 2 | 176.8 / 184.7 / 193.4 | 116.6 | 77.0 | 61.9 | 131 | 7.913 |

All five runs exit 1: both strict small budgets fail. All have zero errors and
zero recorded post-paint long tasks, post-paint longest task and post-paint
long-task time. This does not rule out post-paint tasks below the API threshold.

The two controlled pairs improve median paint by 20.0 and 19.7 ms, and median
post-DOM time by 20.9 and 19.5 ms (26.2% and 24.0%). Derive/commit medians are
similar. This is consistent with reduced style-processing cost but does not
isolate CSS from every other change between the two real builds.

Earlier `small-5d6-baseline.json` versus the served CSS replacement in
`small-5d6-coarse-fix.json` reported post-DOM medians 78.0 → 56.9 ms, paint
188.3 → 178.3 ms and longest tasks 123 → 131 ms. Those are **historical diagnostic
probe results**, with the earlier task-window implementation; they cannot certify
the corrected all-task gate. The final real-build replay confirms a similar
post-DOM improvement while continuing to fail that gate. Trace/invalidation and
destructive-selector probes are not controlled latency comparisons.

Original baseline `9c797fb5e6436704` is not available as a complete public tree
in `/tmp/opencode`; its earlier assets were pruned. Its JSON survives as
`perf-07bce65-baseline.json` (despite the filename, build ID is `9c797fb5e6436704`):
only three samples per case, CPU ×4 small median/p90 217.1/255.0 ms and large
median/max 5471.7/6009.2 ms. This is historical context, not a controlled final A/B.
The complete preserved `5d6d5ab2665b9ded` artifact remains intact.

## Functional verification

All checks used the real final release, sequentially, with the same Chromium.

| Check | Result | Wall seconds |
|---|---|---:|
| `studio.ts` | PASS 33/33 | 27.279 |
| `ux_polish.ts`, release URL supplied through `serveStatic` | PASS 20/20 | 3.941 |
| `scripts/browser-lifecycle.ts` (default `new_document`) | PASS 16/16 | 6.049 |
| `touch.ts` | PASS 17/17 on retry | 6.748 |
| `perf-small.ts --check-coarse` | PASS; real touch persists global coarse-input class to Settings; language control 44 px | 3.598 |
| `git diff --check` | PASS | — |

The first touch run (20.178 s) failed three cascading Polar checks. A minimal
browser probe showed the Polar button existed while `clickText` still returned
false because it was not visible; the ignored result left Grid selected. The
test now waits for visibility using the existing `data-testid=creation-source`
hook and checks the click result. The original full touch test then passed.
This was a test-only readiness/selector repair, with no production behavior change.

## Implemented optimizations and next bottlenecks

- Narrowed retained UI subscriptions and shared dirty-state/presence memos.
  Work-count regressions retain exact Document comparisons (including direct
  persisted edits) while avoiding repeated checks by individual UI consumers.
  Ten pointer updates reduced dirty comparisons from 30 to 10 and retained Style
  body renders from 10 to zero. Geometry-only edits no longer reconstruct
  unchanged output-settings JSON.
- Bounded selected Profile/Material conversion caches reconcile against the
  installed revision, selected Document snapshot and calibration. Ten repeated
  lookups now perform one conversion. A delayed first-save regression protects
  output edits and incomplete drafts while newly captured snapshots are reconciled.
- Shared Scene-bound renderer indexes eliminate duplicate immutable lookup
  preparation for Skeleton, overlay and Finished Views. Construction geometry
  emission and endpoint-map cleanup advance in bounded batches.
- Closed-Strand centreline/ribbon construction, piece preparation and Cusp scans
  are resumable. Crossing/item work receives phase-appropriate budget charges.
  Exact reference and Scene parity tests guard these changes. A conservative
  straight-Crossing shortcut avoids tracing only when its assumptions hold.
- Replaced the document-wide `html:has(.shell.coarse)` selector with the existing
  global coarse-input class and a shell-local fallback. The trace and alternating
  real-build comparison above distinguish style costs from derivation.

The complete workspace tests and doctests passed after the geometry/renderer
changes; 52 focused native tests and four harness tests passed after the final
save-race and task-window corrections. Strict final Clippy and browser checks
are recorded above.

Next priorities, in measured order:

1. Small edits still spend about 76 ms deriving, 34 ms in pre-DOM work outside
   derivation, and 54–62 ms after the first DOM mutation at CPU ×4. Investigate
   the 1,841–3,213 measured SVG attribute writes per toggle and scope invalidation
   to changed Strand chunks. Keep Scene geometry and accessibility equivalent.
2. Large edits still spend 3.6–4.0 seconds deriving full detail at CPU ×4. Reuse
   unaffected Crossing/piece geometry after local Break edits, with fresh-derivation
   equality as the oracle. Topological Strand joins/splits require explicit
   invalidation rather than assuming a local edit has only local consequences.
3. Profile resize independently: its longest tasks remain 106–273 ms even though
   large-toggle-only tasks now stay below 100 ms. Bound remaining constructor,
   open-Strand/deformation, whole-path, allocation and disposal work.

A threshold-300 experiment routed 20×20 through the yielding path. It reduced
the observed longest task but increased median paint to 288 ms versus 166 ms in
the matched fast build, so it was reverted. The existing fast-path threshold and
all acceptance budgets remain unchanged. Worker isolation and local-edit geometry
reuse are subsequent work, not implemented by this pass.

## Evidence and scope

- Full performance: `/tmp/opencode/perf-round2-final.json` and `.log`.
- Small final: `/tmp/opencode/perf-small-round2-final.json` and `.log`.
- Controlled A/B: `/tmp/opencode/perf-small-round2-ab-{baseline1,candidate1,baseline2,candidate2}.{json,log}`.
- Build/functional logs: `/tmp/opencode/round2-final-*.log`.
- Browser screenshots/Studio report: `/tmp/opencode/knot-release-browser/`.

This verification added only the Rust test initializer lint fix, the touch test
repair, and this report/documentation link. Existing production performance and
review edits were retained. No budgets were weakened. No commit or push occurred.
