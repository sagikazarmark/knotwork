# Target 4: Print / Screen output stalls

Final integrated verification supersedes the incomplete shared-workspace run
below: [targets 1–5 report](perf-integrated-targets1-5.md), release
`015492610df49966`. All 1,376 workspace tests and strict Clippy pass with dev/test
debug info disabled. Browser output settings pass their workflow budgets;
dialog-opening task overruns remain.

Native development profile, `CARGO_PROFILE_DEV_DEBUG=1`, no browser or release build.
Probe: `apps/knotwork-app/examples/output_perf.rs`, 20×20 Grid, default Style,
five samples per measurement. Shared workspace had concurrent geometry/UI work;
these are local observations, not isolated release-performance claims.

| Operation | Before (ms/op) | After (ms/op) |
| --- | ---: | ---: |
| Paper edit → first-page URI | 112.33 | 5.35 (retained content) |
| Unchanged Print render: SVG + URI | 11.81 | <0.01 (retained URI reference) |
| Cold Screen preview | 92.27 | 93.04 (stepped) |
| Cold Print preview | 112.33 | 100.20 (stepped) |

The after run also measured the synchronous paper path at 103.46 ms. An earlier
after run measured cached paper edits at 6.12 ms. Cold total time is not the main
gain: LayoutBuilder and DisplayListBuilder now yield between bounded work units,
while paper edits bypass both. Topology construction, Region/pattern expansion,
transfer line generation and final SVG/URI encoding still have synchronous phases;
the existing large-Design automatic-preview limit is retained.

Captions use Source dimensions and Knot counts directly. The isolated caption
probe remained about 5–6 ms (including localization); captions are now memoized in
the UI and retained with topology/language in the Print cache, rather than doing
that work for every field render or paper plan.

## Verification

- Native no-default-features typecheck passed after introducing the pipeline.
- Focused Print tests: 9 passed; Screen export tests: 6 passed.
- Debounce/input/stale publication test: passed.
- `ux_output`, `output_preview`, `output_rendering`: 14 passed, including invalid
  draft blocking, installed glyph replacement, and preview/validation agreement.
- Full app-suite build attempted with `CARGO_PROFILE_TEST_DEBUG=1` and
  `--features tokio/rt` (existing lifecycle tests need Tokio's runtime). Linking
  ran out of shared disk space. Running the available library-test executable
  yielded 326 passed, 2 ignored, 2 failures in concurrently edited `ui::free::tests`
  (`hover_focus_pointer_and_style_do_not_rebuild_static_paths`,
  `initial_mount_is_bounded_and_viewport_culls_without_losing_focus`).

Small `knotwork-fab` APIs expose conversion of an already built Print DisplayList and
validation of prepared Print/Transfer content. This keeps preview geometry and
reports identical without a second DisplayList/transfer-content build.

## Opening follow-up after candidate `4373276ba91ee6c1`

Reviewed `perf-five-targets-detail-followup.md` and the raw
`/tmp/opencode/perf-next-detail-workflows3.json` artifact. Browser opening tasks
remain **121/116 ms** for large Export/Print and **201/160 ms** for small
Export/Print. This follow-up uses **native tests only**; it does not supersede
those acceptance failures or attribute their entire duration to Rust mounting.

### Native mount and executor-poll evidence

Added `ui/output_mount_tests.rs`: a retained editor controller and output host,
mounted router, production Export/Print dialogs, real VDOM route-entry updates,
SSR serialization timed separately, and three effect-processing turns. Geometry
and host adoption precede timing. The 200×200 case intentionally supplies topology
without deriving a preview, as the automatic-preview guard defers it. This seam
does not include browser DOM/style work, Wasm module loading, or the full editor
shell's response to navigation.

Debug **0**, incremental **0**, jobs **1**, existing all-features dependencies:

| Native phase, ms | Before | After |
|---|---:|---:|
| 20×20 Export controls mount | 1.043 | 1.150 |
| 20×20 Print controls mount | 0.994 | 0.883 |
| 200×200 Export controls mount | 1.059 | 1.106 |
| 200×200 Print controls mount | 0.961 | 0.951 |
| Reopened controls mount, range | 0.739–0.812 | 0.646–0.690 |
| SSR serialization, range | 0.212–0.247 | 0.207–0.322 |
| Screen preview: before first yield | 0.178 | 0.014 |
| Screen preview: final poll | 2.109 | 0.191 |
| Print preview: final poll | 6.912 | 0.094 |
| Print preview: longest poll | 6.912 | 2.499 |
| Screen preview total compute | 100.477 | 96.919 |
| Print preview total compute | 105.048 | 107.378 |

Single-run diagnostics, not statistically significant mount improvements. The
first exploratory cold Export mount included **31.8 ms** of lazy localization;
the editor normally initializes localized controls before output opens. Later
comparisons warm localization explicitly. Output serialization, Profile/Material
reference conversion, and dirty checks all counted **zero** at mount, both before
and after. Existing effective/selected Preset caches already cover those lookups;
no speculative dropdown/preset rewrite was made.

### Changes

- Descendant output dialogs inherit the host's output binding instead of mounting
  duplicate persisted-setting snapshot memos and synchronization effects.
  Standalone dialogs still install their own binding. A regression test cycles
  through opening/closing both routes, checks zero snapshot/serialization/preset
  work, then verifies a field edit persists through the retained host exactly once.
- Render-time summaries borrow the Document and extract only the title, Source
  dimensions, pitch and background instead of cloning the full Document.
- Screen preparation yields before sizing/cloning the Document.
- Print path serialization yields every 32 drawable items; paper planning and
  page assembly have separate boundaries. SVG data-URI encoding yields every
  16 KiB for both previews. UTF-8 bytes, escaping and cancellation are tested
  against the synchronous encoder; only complete images are published.
- Controls remain mounted immediately; readiness and invalid-draft gates retain
  their actual meanings. No artificial ready placeholder or delayed controls.

Remaining indivisible phases include topology construction, individual long-path
formatting, Print content/pattern conversion, transfer lines and SVG writing.
These native results justify smaller preview publication slices, not a claim that
the measured browser opening tasks now pass.

### Reproduction and checks

```sh
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo test --locked -p knotwork-app --all-features --lib ui::export::output_mount_tests -- --include-ignored --nocapture --test-threads=1
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 cargo test --locked -p knotwork-app --all-features --lib --test ux_output --test output_preview --test output_rendering --test ssr_output --test ssr
```

Results: **338 library tests passed, 5 ignored; 21 integration tests passed**.
Both timing diagnostics and the new host-binding regression passed separately.
App all-features library/tests Clippy with `-D warnings`, touched-file rustfmt
checks and `git diff --check` passed. Free disk after checks: **4.2 GiB**.
No browser, web/release build or commits in this follow-up.
