# Browser end-to-end scripts

See [release readiness](../../../../docs/release-readiness.md) for the latest
candidate and `.github/workflows/app-web.yml` for the required release sequence.
`recovery.ts <public dir>` closes an edited tab, recovers the Grid from real
IndexedDB, interrupts a simulated file write and retries it. The recovery copy
must survive until the write succeeds.

`public_site.ts <public dir> [chromium|firefox|webkit]` defaults to the CI
Chromium build. Run the other two engines by name. Follow the
[local setup](../../../../docs/web-release.md#ci-two-build-verification-and-promotion)
for `NODE_PATH`: Chromium and Firefox share a Playwright installation, while
WebKit has its own pin. WebKit repeats the navigation sequence six times
in the same tab to catch intermittent failures. Every visit must open the
expected build. These are desktop browser engines, not iPad or Mac Safari.

Historical integrated targets 1–5 evidence (build `015492610df49966`):
[`docs/archive/performance/perf-integrated-targets1-5.md`](../../../../docs/archive/performance/perf-integrated-targets1-5.md).

Historical round-two evidence (build `900b380b014fa98d`):
[`docs/archive/performance/perf-current-round2.md`](../../../../docs/archive/performance/perf-current-round2.md).

`perf-workflows.ts <public dir> --label main --cpu 4 --runs 5 --json <report>`
measures large Free graph adoption/movement, sustained 200×200 pan/zoom through
detail transitions, Export/Print settings, and repeated Document/history memory
churn. It supports a preserved main release; `--strict` opts into the explicitly
documented acceptance defaults. Missing samples, no-ops, timeouts and runtime
errors always fail. Run measurements one at a time. See
[`docs/perf-workflows.md`](../../../../docs/perf-workflows.md) for clocks, budgets,
baseline commands and the distinction between JS heap, Wasm capacity and RSS.

`perf.ts <public dir> --walk --runs 15 --strict --json <report>` measures
previously unedited interior Pivots separately from the repeated three-state
cycle. It verifies cursor locations, actual Break changes, full-stage idle and
Undo/Redo geometry and colours. Release CI requires both workloads to pass. Use the
same build/browser/settings for both workloads when evaluating geometry reuse.
See [`docs/archive/performance/perf-crossing-reuse.md`](../../../../docs/archive/performance/perf-crossing-reuse.md).

Each `perf.ts` resize/toggle sample also records `deriveTimings`, parsed from the
status element's `data-derive-timings` after its timing promise resolves. This
diagnostic includes stage compute totals and scheduler slices, yields, waits and
publications on supporting builds; older builds report `null`. Reading it is
outside the measurement window and does not change the acceptance clocks/gates.

`perf-small.ts <public dir> --runs 3 --svg-profile --json <report>` diagnoses
SVG path mutation volume, retained/new node identity, and connected versus
detached initialization. It includes namespaced calls and transient descendants;
template-cloned attributes are not API calls. Diagnostic runs cannot use
`--strict`; run timing acceptance separately without profiling. See
[`docs/archive/performance/perf-svg-updates.md`](../../../../docs/archive/performance/perf-svg-updates.md).

`ux_polish.ts [<url>]` checks Print draft validation and pinned dialog actions,
playback Tab navigation and live reduced motion, checked menu semantics, Style
scope and palette editing, dark appearance, touch targets, and Help. Without a
URL, run from the workspace root to serve `target/dx/knotwork-studio/debug/web/public`.

`new_document.ts <public dir|url>` checks production Home, retained creation drafts,
keyboard creation, guarded replacement, Undo, Template adoption and the
integrated modal footer on a narrow viewport. Editor-only scripts explicitly
create a 2×3 Grid via `Cdp.startDocument()`; startup itself no longer creates one.

`studio_navigation.ts` checks persistent edge navigation, single-line labels,
readable menus, the consolidated View popover, and pointer/keyboard inspector
resizing. Run `bun studio_navigation.ts [<public dir>]` or
`bun studio_navigation.ts --url http://127.0.0.1:8082`.

`studio_analysis.ts` verifies retained Style drafts, Explain maths, on-demand
playback state/DOM and warning refresh. Run it against the release build with
`bun studio_analysis.ts [<public dir>]`; strict latency budgets remain in
`perf.ts --strict`.

Headless-Chromium checks of the **web release build** use [Bun](https://bun.sh)
and the Chrome DevTools Protocol. `public_site.ts` also imports Playwright
from the pinned browser installation via `NODE_PATH` (see the
[release commands](../../../../docs/web-release.md#ci-two-build-verification-and-promotion)).
They run separately from `cargo test`.

| Script | What | Spec |
|---|---|---|
| `public_site.ts` | Landing page on a separate origin, images and font, mobile and desktop widths, centrelines, download bytes, all five example launches, Help, Learn, Templates, a Compact link round trip and a real first-knot PDF compared to `site/first-knot.pdf` | [Tutorial](../../../../docs/first-knot.md) |
| `recovery.ts` | Browser storage across tab loss and failed file write through successful retry; edit protection while Open reads a file | 07 |
| `studio.ts` | Rendered production Studio: one shell/unique IDs; native menus and modal focus; rail keyboard; Width/colour edit and Undo; counts/History; native field Undo; retained inspector DOM, scroll, disclosures and invalid Quantity drafts; guarded adoption; canvas DOM identity across Export; 390×844, 900×600, 900×820, 1280×800, 1440×900 and 200% UI scale. Real CDP pointer/keyboard input with visible, hit-tested controls; shell overflow diagnostics and screenshots | 11 |
| `free_graph.ts` | Document ▸ New ▸ Free graph, three vertices, an Edge chain → 1 Strand, 3 Crossings, Alternating, "trefoil" in Explain → SVG export; a wheel gesture begun on the Export dialog does not pan the canvas once Esc has closed it (and a fresh wheel does); Edge state + undo; sandbox Flip → Validity chip and fix; construction playback steps 1–8 and keyboard; screenshots of the editor and of step 4 | 07 §13; 08 §5.2–§5.4 |
| `touch.ts` | Polar editing on an iPad-like viewport (1180 × 820, CDP touch emulation): one-finger tap cycles a Break, long press clears it, 44 px targets, pinch-zoom and two-finger pan without edits, palm rejection with a pen (`pointerType: "pen"`), one collapsible inspector with retained Design/Style bodies, portrait in-flow sheet, vertical/horizontal rail at 640/639 px, a dropped PNG as underlay, Document ▸ New ▸ Polar, a Polar tap and a 3-fold orbit; screenshots | 07 §3 K, §4.3, §5.2, §12.x, §13; 11 |
| `border.ts` | Document ▸ New ▸ Border (rectangle), the Border panel, pick a fit candidate, a Break on the canvas through one repeat edits the Unit (Strand count changes), the inline Unit editor, a polyline drawn on the canvas; a Grid selection → Make Capsule → Place twice (ports joined by adjacency), mirror (turned-over notice, Global flip offer), undo; Shift+F10 context menu focus; screenshots of the Border editor and the Capsule placement | 07 §12.x, §13 |
| `prefs.ts` | start-up Prefs in the route-split build: main-module `format!` canary `knot.boot`; stale Hungarian preference falls back to reviewed English, scale/high contrast survive reload (21 px, `knot-hc`); Settings offers only English and persists English/scale; no `""` localStorage key | 07 §5.14, §9.1; docs/web-release.md (Route splitting) |
| `packs.ts` | `knotwork pack build` makes the example `.knotpack`; /packs ▸ Import pack… (picker stubbed) shows the validation report before anything is installed (seal verified), Install lists it (Imported, CC0-1.0, sealed) and stores it; its Templates on /templates, Open one (1 Strand), a reload keeps it; the switch hides and restores its Templates; Export .knotpack… returns the imported bytes; the bundled pack exports sealed (`knotwork pack info`: verified); a pack edited after its build is reported (mismatch) and not installable; Remove; zero foreign requests, no exceptions | 05 §6.5; 07 §5.9 |
| `offline.ts` | Two real compiled builds with distinct main and Export wasm; precache, offline reload, Template, edit, Share, PNG/PSD/GIF and PDF; failed-install retry, consent in one tab, old tab's first lazy Export offline after worker restart, last-tab cache collection, offline notices; zero foreign requests/CSP violations | 06 §6.9; 07 §10.4, §10.7, §12 |
| `effects.ts` | The Style inspector's Effects (Bevel, 3D look, Ribbon hatch, Background dots) draw on the canvas, the canvas defines `pattern-ribbon` and `pattern-region`, undo restores the plain Style; screenshots | 03 §6.10; 07 §5.7 |
| `perf.ts` | cold/warm load → interactive, 20×20 toggle → paint, 200×200 resize/toggle and longest main-thread task, at CPU ×1 and ×4 | 07 §7.5, §12; 09 §3 |
| `perf-small.ts` | Isolated 20×20 replay at CPU ×4 (or `--cpu 1`), mutation counts and optional Chrome trace/CPU profile; same 100 ms budgets | 07 §7.5 |
| `studio_analysis.ts` | Style draft/control identity across Analysis navigation and geometry-warning refresh after reopening; Explain maths retention and refreshed facts; on-demand construction playback, stable DOM across inspector navigation and retained preferences after close/reopen | 08 §5.2–§5.4; 11 |
| `sizes.ts` | raw / gzip / brotli per file, initial vs lazy, budget gate | 09 §5 |
| `lib.ts` | static server (brotli, SPA fallback, cache headers), Chromium launcher, CDP client, visible-control / native-disclosure / typed inspector helpers, report | — |

See [release readiness](../../../../docs/release-readiness.md) for current
results and the [archive](../../../../docs/archive/README.md) for earlier runs.

For a short, build-free performance loop:

```sh
bun perf-small.ts <preserved-public-dir> --runs 9 --json small.json --strict
bun perf-small.ts <preserved-public-dir> --runs 3 --trace --profile --json small-trace.json
```

Tracing writes `.trace.json` (Chrome Performance import) and `.cpuprofile`
alongside the summary. `traceStages` attributes the post-DOM interval to style,
layout, paint, layerization and script, and reports the styled-element count.
`--invalidation` adds expensive selector-invalidation records; `--dom-profile`
times DOM API calls. These diagnostic runs are not latency comparisons.
The strict longest-task gate covers input through quiet completion, including
deferred disposal after final paint. `postPaintLongestTask`,
`postPaintLongtasks` and `postPaintTaskTime` report that work separately;
paint latency still ends at the final painted mutation.
`--css-coarse-fix` serves the narrow coarse-selector replacement against an
older public directory; `--disable-root-has`, `--disable-theme-has`,
`--disable-coarse-has` and `--disable-all-has` are destructive CSS probes only.
`--check-coarse` checks a real touch event followed by 44 px Settings controls.
No probe changes the public directory. Stop competing builds/browser runs
before comparing candidates; compare identical CPU rate, viewport and run count.

## Selectors

Scripts reach HTML elements by `data-testid`, `id`, `role` or another
attribute — never by a styling class (ADR 0009: Tailwind utilities and
daisyUI component classes may be added to or replace any `class` at any
time). A testid is the element's stable name (`canvas-wrap`, `statusbar`,
`doc-modal`, `strand-count`, …) and the same on every repeat of a repeated
element (`template-card`, `placement-row`). The SVG hook classes (`strands`,
`pivot-dot`, `overlay`, `is-hover`, `halo`, `placed-capsule`, `underlay`, …)
are not styling and stay class selectors; so do state tokens checked with
`classList.contains` (`coarse`, `disabled`, `.ok`). The same rule holds for
the `dioxus-ssr` tests in `tests/*.rs`: assert on `data-testid="…"`, or on
class-token membership through a small helper, never on an exact `class="…"`
string of an HTML element.

### Studio navigation

* Use `setDisclosure(c, summarySelector)` to open native menus before selecting
  their actions. File is `[data-testid=file-menu] > summary`; app routes
  (Templates, Packs, Settings, Help) are under
  `summary[aria-controls="studio-application-menu"]`. Share and Save are header
  buttons; Export and Print are header links. `clickText` chooses a **visible**
  match and returns false when none is visible, including when a matching
  command exists inside a closed menu.
* Use `openInspector(c, 'Design' | 'Style' | 'Analysis' | 'History' | 'Learn')`
  and `closeInspector(c)`. Navigation uses `data-inspector-open` and
  `data-inspector-close`; Design and Style bodies stay mounted while hidden.
  Explain and Validity belong to Analysis. History entries may be read while
  their retained body is inactive, but controls must be revealed before use.
* Reveal inspector disclosures through their summaries, e.g.
  `#studio-layers-section > summary`, `#studio-capsules-section > summary`, and
  `#studio-effects-section > summary`. `setDisclosure` clicks the summary; it
  never assigns `details.open`. Reopen Capsules after placement when needed.
* Below 1024 px the inspector is an in-flow sheet below the canvas. The tool
  rail remains vertical until **below 640 px**, then runs horizontally above
  the canvas. Wide and compact inspector visibility preferences are independent.
* View selection uses `#view-select`; options use
  `summary[aria-controls="view-options"]`. Language is only in Settings
  (`#set-lang`), currently offering reviewed English only.
* Scope geometry counts to `[data-testid=canvas-wrap] svg.canvas` (and
  `.strands` where appropriate). Studio has decorative SVG icons, so global
  SVG/path counts do not measure Knot geometry.

## Running

From the root, `just studio ci` runs the two-build release suite. For
individual checks, `just studio browsers` installs the pinned drivers under
`target/` and any browsers not supplied by the devenv `browser` profile. See the
[release recipes](../../../../docs/web-release.md#ci-two-build-verification-and-promotion).

```sh
# 1. the release build (dx, split check, precache list, size report)
just build-web
# 2. the checks (default build dir: $CARGO_TARGET_DIR or <repo>/target)
cd apps/studio/tests/e2e
bun new_document.ts <public dir>             # also accepts a running app URL
bun visual_polish.ts [<public dir>]          # also accepts a running app URL
bun offline.ts <previous public dir> <candidate public dir> # exits 1 on any FAIL
bun free_graph.ts [<public dir>]              # exits 1 on any FAIL; PNGs in $E2E_TMP/free-graph-downloads
bun touch.ts [<public dir>]                   # exits 1 on any FAIL; PNGs in $E2E_TMP/touch
bun border.ts [<public dir>]                  # exits 1 on any FAIL; PNGs in $E2E_TMP/border
bun effects.ts [<public dir>]                 # exits 1 on any FAIL; PNGs in $E2E_TMP/effects
bun prefs.ts [<public dir>]                   # exits 1 on any FAIL
bun studio.ts [<public dir>]                  # exits 1 on any FAIL; screenshots/geometry/report JSON in $E2E_TMP/studio
bun studio.ts --url http://127.0.0.1:8082      # explicit dev URL; does not start a static server or validate release delivery
bun packs.ts [<public dir>]                   # needs Cargo for the CLI and Python 3 for the edited ZIP fixture
bun perf.ts [<public dir>] [--runs 15] [--json perf.json] [--strict]
bun sizes.ts [<public dir>] [--json]          # exits 1 over budget
```

`<public dir>` is `<target>/dx/knotwork-studio/release/web/public`.
For the two-build fixture, pinned browser installation, CI packaging and promotion
commands, see [`docs/web-release.md`](../../../../docs/web-release.md).
The previous build must be preserved before compiling the candidate into a shared
target directory; changing only the worker ID cannot satisfy this test.

Wait for the release build containing the current Studio changes to finish
before running these scripts. Each script starts its own static server;
`E2E_URL` changes the browser-facing address of that server, not the build
source. A running dev URL does not replace the required release build,
especially for offline precaching and performance checks.

For a syntax-only check while the release build is in progress (from the E2E
directory; this does not execute browser tests or typecheck):

```sh
bun -e 'const t = new Bun.Transpiler({loader: "ts"}); for (const name of ["lib", "free_graph", "touch", "border", "prefs", "offline", "effects", "perf"]) { t.transformSync(await Bun.file(`${name}.ts`).text()); console.log(`PASS ${name}.ts`); }'
```

After the build, run `free_graph.ts`, `touch.ts`, `border.ts`, `prefs.ts`,
`effects.ts`, and `offline.ts`, then `perf.ts --runs 15 --strict` for the CPU ×4
proxy budgets. Run scripts sequentially: some default ports are shared.

Environment:

* `CHROME` — the Chromium binary (default: `/opt/homebrew/bin/chromium`,
  `/usr/bin/chromium`, …). Any Chromium ≥ 120 works; Playwright's
  `chromium` download does too.
* `E2E_NO_SANDBOX=1` — pass `--no-sandbox` to Chromium launched by the CDP
  helper on isolated runners where user namespaces are restricted.
* `E2E_TMP` — scratch directory for profiles and downloads (default
  `knotwork-e2e` in the system temporary directory).
* `E2E_CDP`, `E2E_HOST`, `E2E_URL` — run on another device, e.g. the
  reference 4 GB Chromebook: start its Chrome with
  `--remote-debugging-port=9222` (developer mode) and make the port
  reachable (`ssh -L 9222:localhost:9222 chromebook`), then
  `E2E_CDP=http://127.0.0.1:9222 E2E_HOST=0.0.0.0 E2E_URL=http://<this machine's LAN IP>:9681 bun perf.ts`.
  The device then loads the build from this machine. Service workers need
  a secure context, so over plain LAN HTTP the warm-load and offline checks
  do not apply; run them through `localhost` port forwarding instead
  (`ssh -R 9681:localhost:9681 chromebook` and leave `E2E_URL` unset).

Ports: offline 9661 (DevTools 9662), free_graph 9671 (DevTools 9372), touch 9691 (DevTools 9291), border 9195 (DevTools 9196), prefs 9701 (DevTools 9702), packs 9611 (DevTools 9612), perf 9681 (DevTools 9683/9686);
Studio uses 9471 (DevTools 9472; `--url` uses only the DevTools port);
override with `E2E_PORT` and `E2E_DEVTOOLS_PORT` (perf adds the CPU rate to
the latter) when other runs use them.

## What each number means

* **cold load → interactive**: navigation start until the frame after the
  Editor's DOM holds the drawn Knot and the status bar (a MutationObserver
  plus `requestAnimationFrame` → `setTimeout`). The ×4 run also throttles the
  network to 10 Mbit/s with 40 ms RTT. **warm**: the same after the service
  worker has precached the build.
* **toggle → paint**: an Enter keydown on the canvas (the keyboard path of a
  tap — same command, 07 §5.5) until the frame after the last mutation of the
  canvas and status bar, once they have been quiet for 300 ms (800 ms on
  200×200, where the slow path yields) and show no progress; `title`
  (tooltip) changes are not painted and do not count. On 200×200 at the
  fit zoom (Skeleton LOD) the Editor draws as soon as the Skeleton is built
  and finishes the full-detail list in the background (07 §7.2), so this is
  the time to the final picture, not to the end of all work. Also reported:
  `derive` — the Editor's own stage total including that background work
  (`Derived::timings`, the status bar's `data-derive-timings` attribute); `DOM
  commit` — keydown to first mutation; the Event Timing API duration of the
  keydown; the longest `longtask` entry.
* CPU ×4 (`Emulation.setCPUThrottlingRate`) stands in for the reference
  Chromebook until it is measured; `--strict` makes the 07 §7.5 budgets fail
  the run.
