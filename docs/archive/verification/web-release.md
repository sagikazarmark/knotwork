# Release verification · October–November 2026

For current instructions see the [release guide](../../web-release.md). For the
latest checks see [release readiness](../../release-readiness.md).

## Final local verification — 2026-11-01

**Newer verification:** [2026-11-02 performance round 2](../performance/perf-round2-final.md)
tests build `5c4f7b8e6dd7e440` after the current performance/review edits. Build
and requested functional checks pass; six strict edit-performance gates fail.
The section below remains the historical 2026-11-01 record.

Verified the working tree based on `0216e67`, including inline Preset portability
and provisional Tool-warning fixes. The final release build ID is
**`9c797fb5e6436704`**, at `target/dx/knotwork-app/release/web/public`. This identifies
the tested bytes, not a clean commit or a published release.

Clippy and the release script ran inside `devenv shell` with
`CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` and
`PATH=/usr/local/bin:/tmp/opencode/cargo-about-0.9.0-x86_64-unknown-linux-musl:$PATH`
set inside that shell. Release tool pins passed: Rust 1.99.1, dx 0.7.10,
Bun 1.4.0 and cargo-about 0.9.0; app version 0.1.0, Tailwind 4.3.3.

| Check | Result |
|---|---|
| `cargo clippy --workspace --all-features --all-targets -- -D warnings` | PASS; 27.33 s, no lint changes needed |
| `cargo test --workspace --all-features` | PASS, including doctests; run with one build job and debug information/incremental compilation disabled to fit local disk/memory limits |
| `apps/knotwork-app/scripts/web-release.sh` | PASS; split/CSS/notices/identity/precache/size gates |
| `split_check` | 23,299 data symbols; none share bytes |
| Precache | 23 files; stale hashed assets pruned |
| `cargo test --locked -p knotwork-app --no-default-features --test effective_presets --test ssr_fab --test output_rendering` | PASS: 4 + 3 + 3 tests, including missing/changed Preset installations and provisional Tool geometry |
| `studio.ts` on final release | PASS: 33/33, including retained DOM/drafts, focus, responsive geometry and 200% UI scale |
| `ux_polish.ts` on final release | PASS: 20/20, including Print validation, playback, palette, dark appearance and touch targets |
| `offline.ts` from fixture `e3a67efee6380f06` to final release | PASS: 19/19; 433 same-origin requests, zero CSP violations, zero uncaught exceptions |
| `git diff --check` | PASS |

Browser checks ran sequentially in Nix Chromium 156.0.8078.73:
`/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium`,
with `E2E_TMP=/tmp/opencode/knot-release-browser`. The previous public tree was
`/tmp/opencode/knot-offline-previous-target/dx/knotwork-app/release/web/public`.
UX polish used a temporary `serveStatic` wrapper to supply the final release URL.

Exact sizes in bytes (`sizes.ts`, gzip -9 / brotli q11):

| Scope | Raw | gzip | brotli |
|---|---:|---:|---:|
| Main wasm | 6,927,432 | 2,607,378 | 1,850,858 |
| Initial | 7,202,706 | 2,656,434 | 1,891,432 |
| All wasm | 12,364,566 | 4,738,044 | 3,503,579 |
| All | 13,408,606 | 4,894,024 | 3,634,282 |

All three budgets pass: initial ≤10 MB raw, all wasm ≤10 MB gzip, and main wasm
≲3 MB brotli. Local evidence is under `/tmp/opencode/knot-release-browser/`:
`final-clippy.log`, `final-web-release-retry.log`, `final-targeted-tests.log`,
`final-studio.log`, `studio/report.json`, `final-ux-polish.log`,
`final-offline.log`, `final-sizes.json`, and Studio/UX screenshots.

The first release invocation was terminated by the tool's 120-second timeout;
the retry completed with a longer timeout. dx still emits its documented
`wasm-split requires debug symbols` warning (see [Route splitting](../../web-release.md#bundle-size-and-route-splitting)).
No production error was observed and no source/test repair was required.

**Performance remains a release blocker.** The last full performance run measures
`ac5da5c9a2da696d`, **predates the inline Preset snapshot fix**, and fails six
CPU ×4 timing/task gates; it is not performance evidence for `9c797fb5e6436704`.
See [`device-matrix.md`](device-matrix.md#retained-performance-baseline) for exact
baseline values and remaining acceptance limits. No commit, packaging, promotion
or publishing was performed.

### Stabilization work recorded in November

The list below is historical. December verification adds browser-native
IndexedDB recovery, interrupted writes and a broader workflow replay.
See [release readiness](../../release-readiness.md) for what remains.

- Full-detail derivation still rebuilds global geometry after a local Break edit.
  The early Skeleton checkpoint improves feedback but does not complete the work
  or clear the busy state. Split whole-Strand/Boolean work and reuse unaffected
  geometry before expecting the strict edit/task budgets to pass.
- The performance harness now retains all samples, first geometry paint, final
  completion, errors and timeouts. Add dedicated large Free-graph, sustained
  pan/zoom, output-dialog and repeated memory-churn browser scenarios; the current
  timed matrix covers Grids, including a single long Strand.
- Complete browser-native IndexedDB recovery and file-handle permission/retry
  qualification, plus the physical-device and desktop installation matrix.
  Memory-adapter tests and Chromium UI checks do not certify those environments.
- `cargo audit` still reports five transitive warnings: `fxhash`, `paste`,
  `proc-macro-error` (unmaintained), `glib` 0.18.5 (RUSTSEC-2024-0429) and
  `rand` 0.7.3 (RUSTSEC-2026-0097). These are not fixed by this pass. Resolve
  applicability and compatible upstream upgrades before desktop qualification;
  the GLib chain comes through Dioxus/GTK on Linux.
- Signing/notarisation, Windows/Linux installation and Document associations,
  deployed-origin acceptance, and reference-device measurements need their
  respective credentials, operating systems or hardware. The repository contains
  release/signing hooks and checklists, not evidence those steps were completed.

## Two-build offline check

On 2026-11-01 the final gate passed **19/19** locally in Nix Chromium
156.0.8078.73, upgrading fixture `e3a67efee6380f06` to final candidate
`9c797fb5e6436704`. Both main wasm bytes and the Export bytes/URLs differed.
The run covered PNG, PSD, GIF and PDF downloads offline, failed-install retry,
one-tab consent, old lazy Export after worker restart and last-tab collection;
433 requests stayed on the app origin, with zero CSP violations or uncaught
exceptions. These are working-tree build IDs, not a promoted commit SHA or
performance/real-device acceptance. Later source changes require a fresh gate.

## Single-build offline check

The M1 results below predate the two-build gate. The initial October 26
measurements used an Apple M4 Max, macOS 15.7, headless Chromium 137 and dx 0.7.10.

| Step | Result |
|---|---|
| online load; worker installs, 19 files precached | PASS |
| Settings: "Offline ready" | PASS |
| server stopped + `Network.emulateNetworkConditions offline` on page and worker; reload | Editor drawn, `navigator.onLine` false |
| open Template "Solomon's knot" | PASS (2 Strands) |
| edit (Enter on the Pivot cursor) and undo | PASS |
| Share: code + QR | PASS |
| Export PNG (raster lives in the lazily loaded Export module) | PASS, valid PNG |
| Print ▸ Download PDF | PASS, `%PDF-` file |
| every offline request answered by the worker | 12 URLs, all from cache |
| back online with a changed `sw.js`: bar appears, old cache still current | PASS |
| click "Update available — reload": reload under the new worker, old cache deleted | PASS |
| requests to other origins (page + worker, whole run) | **0** of 218 |
| CSP violations / uncaught exceptions | 0 / 0 |

## Bundle size (historical measurements)

Main = the wasm instantiated at start; initial = what a cold start of the
Editor fetches (index, JS glue, main wasm, Editor module, shared chunks, CSS,
manifest); all = the whole build (what the worker precaches). Measured with
`tests/e2e/sizes.ts` (gzip -9, brotli q11) on the same source.

| Build | main raw | main gzip | main br | initial gzip | all gzip | all br |
|---|---:|---:|---:|---:|---:|---:|
| before: dx defaults (`opt-level s`, no LTO, 16 CGUs, debug symbols on) | 7.69 MB | 2.30 MB | 1.63 MB | 2.32 MB | 2.39 MB | 1.71 MB |
| + `--debug-symbols false` | 5.42 MB | 2.12 MB | 1.49 MB | 2.15 MB | 2.21 MB | 1.58 MB |
| + LTO, 1 CGU, `opt-level s` | 4.77 MB | 1.90 MB | 1.37 MB | 1.92 MB | 1.98 MB | 1.46 MB |
| + LTO, 1 CGU, `opt-level z` | 3.98 MB | 1.61 MB | 1.21 MB | 1.63 MB | 1.69 MB | 1.30 MB |
| `z` + route split | 1.98 MB | 0.83 MB | 0.65 MB | 1.00 MB | 2.14 MB | 1.69 MB |
| **`s` + route split (shipped)** | **2.30 MB** | **0.94 MB** | **0.71 MB** | **1.14 MB** | **2.49 MB** | **1.89 MB** |

(The earlier M1 note of 7.3 MB / 2.2 MB gzip was dx's default build of an
older revision.) Budgets: 09 §5 "≤ 10 MB initial" — 2.87 MB raw; CM-12 "wasm
≤ 10 MB compressed" — 2.40 MB gzip for all wasm; 07 §7.5 "main chunk ≲ 3 MB
brotli" — 0.71 MB. All pass with a wide margin.

Shipped build, per file: main wasm 2.30 MB; Editor module 0.48 MB; Print
module 1.76 MB (krilla PDF + knotwork-fab); Export module 1.42 MB (resvg PNG);
Templates 0.06 MB; Settings 0.05 MB; Help 0.02 MB; JS glue 63 KB.

M5-01/M5-02 (2026-10-26): the bundled Pattern pack (81 KB of JSON and Fluent,
read at start-up) and the classroom start-up live in the main module — main
wasm 3.14 → 3.56 MB raw (1.27 → 1.41 MB gzip; the pack validator stays out of
it: stored user packs are only read), initial 1.67 → 1.87 MB gzip; the new
`/worksheet` route module (krilla + the worksheet layout) is 2.45 MB raw /
0.92 MB gzip, loaded on demand and precached; all wasm 5.81 MB gzip (CM-12:
≤ 10 MB). Classroom cold load → interactive at CPU ×4, 10 Mbit/s: 1.7–1.8 s.

**The Editor shell in the main module (2026-10-27).** The modal routes
(`/export`, `/print`, `/worksheet`) and `/classroom` used to render their own
`EditorShell` beside the dialog, so the splitter copied the shell into each
of those route modules and into `routeEditor`; and each open or close of a
dialog re-mounted the shell. They are now leaves of one Router
`#[layout(EditorLayout)]` (07 §4.1 note) that renders the shell once with
the dialog in its `Outlet`. The derive lazily loads leaves only, so the
shell moved into the main module. Same source, before → after, raw: main
4.40 → 5.54 MB; `routeEditor` 1.26 MB → 1.3 KB; `routeClassroom` 1.26 MB →
1.8 KB; `routeExport` 4.01 → 2.80 MB; `routePrint` 2.51 → 1.30 MB;
`routeWorksheet` 2.50 → 1.24 MB; **all wasm 16.42 → 11.23 MB** (4.33 MB
gzip). The initial wasm (main + the `/` module) is 5.66 → 5.54 MB with one
round trip fewer; initial 2.14 MB gzip / 1.54 MB brotli, main 1.50 MB
brotli (07 §7.5 ≲ 3 MB). `split_check`: 21 198 data symbols, none shared.
Classroom cold load → interactive at CPU ×4, 10 Mbit/s: 1.96 s, 1.54 MB
transferred. The main-module template hazard in the [release guide](../../web-release.md#bundle-size-and-route-splitting) now covers the shell's
templates too; `build.rs`'s `-O0` and `split_check` are what guard it.

**The embedded typeface in the worksheet module (ADR 0010/0011, 2026-10-28).**
Worksheet PDFs set their text in Atkinson Hyperlegible Next, `include_bytes!`
through `knotwork-fonts` into the `/worksheet` route module (no fetch, no
request after load). Same source and toolchain, before (`0774e89`) → after
(`d5b2e2e`): worksheet module 1 232 404 → 1 403 132 B raw (**+171 KB**: the
114 552 B font plus ≈ 56 KB of krilla's text, `subsetter` and `skrifa` code
that LTO and wasm-opt had dead-stripped until `draw_glyphs` became live),
475 789 → 559 267 B gzip (+83 KB), 368 841 → 436 654 B brotli (+68 KB);
Print module −280 B, main wasm +1 116 B; initial unchanged at 2.20 MB gzip /
1.58 MB brotli; all wasm 4.47 → 4.56 MB gzip (CM-12 ≤ 10 MB). Within budget,
so the variable file stays (ADR 0011's static Regular + Light fallback,
≈ 60 KB back, is not needed). `split_check`: 21 612 data symbols, none
shared. The dyslexia preset's own `@font-face` copy of the file is not yet
bundled (07 §11; a ticket).

## Desktop bundle verification

`Dioxus.toml [bundle]`: identifier `cc.knotwork.studio`, publisher, category
GraphicsAndDesign, short/long description, copyright, icons
`bundle/icons/knot-{32,128,256,512,1024}.png`.

* **macOS** — `dx bundle --platform desktop --release` builds `Knotwork Studio.app`
  (18 MB) and `Knot_0.1.0_aarch64.dmg` (7.6 MB). dx 0.7.10's bundler writes
  no document types, so `[bundle.macos] info_plist_path` points to a complete
  `bundle/macos/Info.plist` declaring `CFBundleDocumentTypes` (role Editor,
  rank Owner) and the exported UTI `cc.knotwork.document` (`.knot`,
  `application/vnd.knot+json`, conforms to `public.json`); `[macos.raw]
  info_plist` injects the same into `dx build --platform desktop`'s .app.
  Smoke: launching the bundled binary with `templates/plait-5x7.knot` as its
  argument opened it (window title "plait-5x7.knot — Knotwork Studio"), no panic in 10 s.
  Not signed or notarised (no identity configured); Gatekeeper will block it
  on other Macs until it is.
* **Windows / Linux** — not built here. dx 0.7.10 has no file-association
  setting for MSI/NSIS or `.deb`/AppImage (`[linux] mime_types` is parsed
  but unused), so `.knot` association on those platforms needs a WiX
  fragment / NSIS hook and a `.desktop` + shared-mime-info file — open item.
