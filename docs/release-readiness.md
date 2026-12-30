# First web release · 0.1.0

**Performance budgets remain unmet.** Strict timings can fail Studio E2E on
`main` without blocking previews or releases. The checks below
were run locally on Linux x86-64 on 2026-12-20, on a working tree based on
`1fe1b67`. The tested editor build was **`979accf28de32862`**. The Release
workflow builds its own archive from the versioned commit.

The new build separates parsing a file from replacing the drawing and
batches dialog scroll locking with background isolation. Print and Export
now pass the task limit. Large Grid edits, opening a 200 × 200 Grid and
repeatedly opening a 40 × 40 Free graph still exceed their budgets.

## What changed after the audit

| Area | Finding and resolution |
|---|---|
| Documents | A production browser test now closes a tab after a real autosave, recovers the edited drawing from IndexedDB, interrupts a simulated file write and retries. The failed write leaves the recovery copy available; only the successful save clears it. Cancelling a replacement preserves edits made during a slow file read. Native picker permissions still need testing. |
| Geometry | A random 4 × 2 Grid exposed a hole in the ribbon near an Ogee turn. Limit the crossing halo when the overpass has already doubled back. The failing property seed is checked in; the coverage assertion is unchanged. |
| Keyboard and layout | Fixed focus restoration after cancelling a nested replacement and returning to a scrolled inspector. The application menu’s accessible name includes its visible label. Resize, 200% UI scale and modal return paths are exercised in Chromium. |
| Print and fabrication | Grid, artwork and frame sizes are distinguished in the proof. Repeated diagnoses share remedies. Scale changes output only; changing Gap requires an explicit Document edit with Undo. A PDF proves file geometry; physical dimensions depend on the printer. |
| Build | Corrected the Tokio runtime feature, Bun pin and dependency policy for Dioxus icons. Repaired private and unresolved links that broke strict Rust documentation builds. Updated the lockfile to clear five vulnerability findings. |
| Public entry points | `site/` and the editor run on separate origins. The gallery loads only bundled IDs. The browser check follows all five examples, verifies download contents and reproduces the tutorial PDF from a blank Grid. |
| Sharing | The CLI and native app had different defaults during preparation. Both now use the same `https://studio.knotwork.cc/` constant. Browser links retain the installed editor’s origin and path. The browser check opens the tutorial link in another tab and verifies the edited weave. |
| Edit latency | Root theme and dialog selectors made Chromium restyle the whole drawing on every edit. Replaced both with explicit state from the existing preferences and focus managers. Grid resizing now matches strand colours by Pivot and dart end. Straight interior pieces avoid redundant offsets; the unbroken hover drawing can reuse identical checkpoint paths. Finished crossings and hit targets still have to be built. |

## Verification

This run predates the [current release commands](web-release.md#ci-two-build-verification-and-promotion).
It used Playwright 1.56.1 for Chromium and Firefox, 1.66.1 for WebKit,
Rust 1.99.1, dx 0.7.10, Bun 1.4.2 and cargo-about 0.9.0. The browser CPU proxy runs on a Ryzen 5
8400F. It is not a Chromebook measurement.

| Check | Local evidence |
|---|---|
| Workspace | `cargo test --locked --workspace --all-features --no-fail-fast`: 1,434 passed, 9 ignored, 0 failed. The ignored lifecycle focus check also passed separately. |
| Static checks | Formatting, strict workspace and release web Clippy, strict Rustdoc, Wasm library lint and `no_std` core build passed. |
| Tooling | 24 Bun service-worker, input and performance harness tests; 3 Python release bookkeeping tests passed. |
| Split release | All size gates passed: 7.50 MB initial raw / 1.97 MB Brotli, 4.94 MB all Wasm gzip, 1.93 MB main Wasm Brotli. Split validation found 24,222 data symbols with no shared bytes. Worker and index agree on the build ID; 24 files precached. |
| Chromium 141.0.7390.37 | Passed creation (16 checks), public site (9), preferences (5), Studio (66), output proofs (27), recovery (3), offline (19) and visual interaction (87). The five screenshots in `site/images/` are captures of `b5e98eef746591c0`. |
| Accessibility | Automated axe checks reported no violations on the landing page at 320 and 1366 px or in the sampled Home, Studio, Print, Export and stencil states. Manual screen reader checks remain open. |
| Styles and focus | All 20 focus and 15 CSS checks passed, including system light/dark, the three named themes, forced colours and dialog scroll locking. Four Grid states and a hover halo matched the reference canvas exactly. Only the pixel comparison disables partial raster and GPU acceleration, to avoid one-level rounding differences at button corners. The timing runs use normal rendering. |
| Offline upgrade | `87a59036d3e49018` → `979accf28de32862`: 400 same-origin requests, no CSP violations or uncaught exceptions. Offline PNG, PSD, GIF and PDF downloads worked; an old tab could load its own Export module after the other tab upgraded. |
| Deployment rehearsal | The [origin checker](../apps/studio/scripts/verify-deployment.ts) passed on two local origins with a test manifest. It rejected stale Brotli Wasm, a mismatched PDF and an older server’s incorrect PDF MIME type. The promotion script accepted a matching test archive and rejected missing site metadata, a wrong commit and mismatched files in either tree. No archive has been promoted. |

### Correctness and recovery

- The release-mode [geometry comparison](archive/performance/perf-screen-detail.md) checked both
  200 × 200 and 199 × 200 Grids against fresh full drawings. Across three
  edits each, native Full/Painted medians were 504.68/296.66 ms for the
  square Grid and 811.21/440.99 ms for the long Strand. The separate
  20 × 20 native display-list median was 1.34 ms over 15 runs (budget 16 ms).
  Neither result measures browser paint.
- On the 40 mm stencil job, 225 errors reduce to two diagnoses. Expanding
  them exposes the individual locations. Applying the reviewed Scale fix
  produces 63.08 mm artwork in a 93.08 mm frame, preserving the 80 mm Grid.
  Undo restores the original job. The separate Gap action changes the
  Document and has its own Undo.
- All five gallery SVGs exactly match `knotwork render` and converting each SVG
  back recovers its `.knot` bytes. Tidepool’s centrelines match the same
  document with `--view skeleton --under-gap none`. The site’s typeface and
  licence match the bundled files.
- The [tutorial](first-knot.md) goes from a blank 4 × 4 Grid to 3 Strands,
  23 Crossings and one A4 page. The [reference PDF](../site/first-knot.pdf)
  has SHA-256 `c568e831c671865117194de1ee50ca183940873e38779179f4a4423a21db837e`.
  Chromium 141.0.7390.37, Firefox 142.0.1 and WebKit 27.2 each generated
  exactly those bytes. The two-minute estimate covers generating the file.
  A timed study with first-time users and a ruler check on paper are outstanding.

### Performance · failed

The [strict Chromium replay](../apps/studio/tests/e2e/perf.ts) ran 15 edits
per Grid at each CPU setting. The cycle revisits one Pivot; the walk edits
15 different Pivots. All **180** edits finished with valid samples. All six
walk checks restored geometry and exact colours on Undo and Redo, with full
detail idle. Both workloads passed cold start, small edits and main-thread
task limits. **Both failed full-detail latency on the two large Grids.**

| CPU ×4, milliseconds | Cycle | Walk | Required |
|---|---:|---:|---:|
| Cold start to interactive, 10 Mbit/s, 40 ms latency | 3,960.1 | 2,866.5 | <5,000 |
| Warm reload | 758.9 | 727.1 | diagnostic |
| 20 × 20 edit, p90 | 78.6 | 75.6 | <100 |
| 200 × 200 edit, median / max | 1,984.6 / 2,344.3 | 1,888.6 / 2,461.2 | max <500 |
| 199 × 200 edit, median / max | 2,181.9 / 2,368.3 | 2,027.2 / 2,608.5 | max <500 |
| Longest task during 20 × 20 resize or edit | 76 | 67 | ≤100 |
| Longest task during 200 × 200 resize or edit | 88 | 95 | ≤100 |
| Longest task during 199 × 200 resize or edit | 76 | 94 | ≤100 |

Before the CSS change, `c6115b3f0c06e9cd` recorded 20 × 20 p90s of
133.4 / 212.0 ms. Chromium traces showed that either root `:has()` rule
alone could trigger style recalculation across roughly 2,955 elements.
The [styling decision](adr/0009-tailwind-daisyui-styling.md) covers both fixes.

The early drawing appeared in 404–420 ms (medians across the large Grids).
In the 200 × 200 walk, median layout alone took 1,008 ms and display-list
construction took 571 ms. In the 199 × 200 walk these took 1,074 and 648 ms.
Even at CPU ×1 the long Strand reached 1,106 ms in the cycle and 552 ms in
the walk. The next performance work needs to reuse unchanged pieces across
edits in both stages, checking against fresh complete drawings and retaining
hit targets, colours and history. Shorter scheduling slices alone cannot
close this gap.

A native diagnostic compared freshly laid-out Painted scenes before and
after each of the 15 walk edits. It paired overpass paths by the exact
crossing coordinates and compared them in drawing order, without reversing
curves. On the first 200 × 200 edit, 79,597 of 79,599 paths were identical,
but only eight whole scene items matched once their provenance was included.
On the first 199 × 200 edit, just 1,192 of 79,200 paths matched. A cache
keyed by position alone would be incorrect, and a cache of unchanged
directed paths would miss almost the entire first long-Strand edit.

The separate [workflow replay](perf-workflows.md) at CPU ×4 (`--runs 5
--strict`) collected 122/122 valid samples with no runtime errors and
**eight budget overruns**. The 200 × 200 Grid took 5,239 ms to open,
including the quiet window (limit 5,000 ms). The first five 40 × 40 Free
graph opens passed. In the nine later replacements, seven tasks took
106–123 ms, over the 100 ms limit. On `b5e98eef746591c0`, all nine
exceeded it, peaking at 169 ms. The [short reproduction](perf-workflows.md#reproducing-slow-file-opens)
also exposed the slowdown without a large Grid or output dialogs.

The longest tasks reopening Export and Print fell from 127 and 134 ms
to 83 and 82 ms respectively. All four sustained pan and zoom
checks passed at 59.7–60.0 frames/s, going from 0 to 70 visible Crossing paths
and back. Large previews were explicitly deferred; these times exclude
generating a large output file.

The nine replacement cycles passed both retention checks. After three
warmups, JS heap varied by 23,920 bytes, with a fitted slope of 4,930
bytes/cycle. Wasm capacity stayed at 263,520,256 bytes. This short run
does not measure process memory or live Rust allocations.

### Dependency and licence checks

`cargo audit`, `cargo deny --locked check` and the npm audit passed. The
five vulnerability findings cleared with `cookie` 0.18.2 → 0.18.4,
`serde_json` 1.0.154 → 1.0.157 and `url` 2.5.8 → 2.5.9. RustSec
still reports unmaintained `fxhash`, `paste` and `proc-macro-error`, and
unsoundness warnings for `glib` 0.18.5 and `rand` 0.7.3. None of these five
versions appear in the web editor's normal dependency tree for
`wasm32-unknown-unknown` with `web,wasm-split` and no default features.
Track GLib through desktop GTK and the old Rand through `phf_codegen` in the
Wry dependency tree before qualifying desktop builds.

### Browser stability

Linux Playwright WebKit 26.0 was intermittent during qualification. A web
process exited during an earlier run. On build `990432e550fdcea4`, navigating
through several examples once produced a Wasm memory error opening Copper
seal. On `c6115b3f0c06e9cd`, a successful full replay was followed by a Wasm
trap opening Templates and another opening Copper seal. A diagnostic with
the JavaScriptCore JIT disabled completed 54 navigations. WebKit 27.2
completed the same 54 navigations with default JIT settings, plus the full
gallery, share and PDF test. This narrows the failure but does not establish
its cause.

On `b5e98eef746591c0`, WebKit 26.0 opened all five examples but timed out
waiting for the first click to change the tutorial drawing. WebKit 27.2
passed four gallery, share and PDF replays and a separate 54-navigation
stress run. On `979accf28de32862`, both WebKit 26.0 and 27.2 passed all
54 visits, sharing and the tutorial PDF. CI runs the 27.2 check, visiting
all five examples, Help, Learn, Templates and Home six times in one tab.
A single pass on 26.0 does not resolve the earlier intermittent failure.
Repeat on [Apple hardware](device-matrix.md#2-smoke-checklist).

An earlier Firefox test clicked before the canvas had finished resizing.
The test now waits for the SVG viewport to match the measured canvas before
clicking the marked dot. Both subsequent Firefox replays on that build passed.

## Gates before launch

1. **Performance:** pass `perf.ts --runs 15 --strict` on the release commit
   with and without `--walk`. Repeat the separate workflow qualification.
   The first Skeleton is progress feedback. Only the completed drawing counts
   for the latency gate. Keep the 100 ms task budget and check Undo/Redo
   colour and geometry equality.
2. **Devices and accessibility:** complete the [device matrix](device-matrix.md),
   including a 4 GB Chromebook, iPad Safari, Windows, Ubuntu, macOS Safari,
   assistive technology and native file permissions. Check the printed
   [sample](../site/first-knot.pdf) at actual size: 80 mm motif, 100 mm bar.
   Record the machine and result in the [hardware log](spec/hardware-log.md).
3. **Distribution:** confirm the public source repository, configure DNS and
   HTTPS for both hosts, promote the tested SHA and verify the
   [deployed origins](web-release.md#publishing-knotworkcc). Neither host
   resolved in the local audit. The proposed public GitHub URL returned 404.
4. **Separate qualification:** complete real cutter, laser and fabrication
   trials before advertising machine support. Native installers also need
   platform signing, installation and file-association checks.

[Current features](feature-status.md) · [Changelog](../CHANGELOG.md)
