# Device checks and performance baselines · October–November 2026

See the [device matrix](../../device-matrix.md) for target configurations and the
smoke checklist, and [release readiness](../../release-readiness.md) for current results.
The translation tests below exercised drafts.

## Historical verification

Local verification on 2026-11-01 covered the working tree based on `0216e67`
after inline Preset portability and provisional Tool-warning fixes. Release
**`9c797fb5e6436704`** passed strict workspace Clippy, all web-release gates,
10 targeted Rust tests, Studio **33/33**, UX polish **20/20**, and two-build
offline **19/19** in Nix Chromium 156.0.8078.73. The offline upgrade from
`e3a67efee6380f06` recorded 433 same-origin requests, zero CSP violations and
zero uncaught exceptions. All size budgets passed. Exact commands, sizes and
local evidence paths are in [`web-release.md`](web-release.md#final-local-verification--2026-11-01).
No production error was observed. These are local working-tree results;
performance acceptance for this build remains unverified.

## Retained performance baseline

The November 1 report is
`/tmp/opencode/knot-release-browser/perf-final.json`, dated
`2026-11-01T22:48:02.622Z`, for build **`ac5da5c9a2da696d`**. It **predates the
inline Preset snapshot fix** and does not measure final build `9c797fb5e6436704`.
No full performance rerun was requested during final verification. This Linux
host's Nix Chromium CPU ×4 results remain a proxy, not W1 hardware acceptance.

All three edit cases had 15/15 valid samples at each of CPU ×1 and ×4, with no
timeouts or browser exceptions. At CPU ×4:

| Measure | Result | Budget | Verdict |
|---|---:|---:|---|
| Cold load → interactive | 2,792.9 ms | <5,000 ms | PASS |
| 20×20 toggle → paint p90 | 228.8 ms | <100 ms | FAIL |
| 200×200 toggle → paint maximum | 6,156.4 ms | <500 ms | FAIL |
| 199×200 long-Strand toggle → paint maximum | 6,098.0 ms | <500 ms | FAIL |
| Longest task, 20×20 edits | 133 ms | ≤100 ms | FAIL |
| Longest task, 200×200 edits | 184 ms | ≤100 ms | FAIL |
| Longest task, 199×200 edits | 183 ms | ≤100 ms | FAIL |

The report passes sample validity and cold-load gates but fails six timing/task
gates. That known baseline failure remains a release blocker; final functional
passes do not establish a performance pass. Reference devices, other browser
engines, assistive technology, native installers and physical fabrication retain
the pending acceptance described below. No commit or publishing was performed.

## 3. Historical results

Build: workspace at `2b0a3ba` plus the M1-19/M1-20 working tree, web build
from `scripts/web-release.sh` (cache `knot-1411c709f86ed72a`; the perf run used the build before it, with the same main wasm and only a comment changed in `sw.js`), macOS bundle
from `dx bundle --platform desktop --release`.

| Config | Date | By | S0 | UC-01 | UC-02 | UC-04 | UC-05 | UC-21 | A | O | Notes |
|---|---|---|---|---|---|---|---|---|---|---|---|
| macOS 15.7, headless Chromium 137 (stand-in for W5; automated) | 2026-10-26 | agent, `offline.ts` + `perf.ts` | ✓ (0 foreign requests of 218, 0 CSP violations, 0 exceptions) | partial ✓: keyboard toggle + undo, 20×20 and 200×200 toggles, resize | – | – | partial ✓: Download PDF (valid `%PDF`), not printed | partial ✓: Share code + QR; Template open | – | ✓ incl. update flow | pointer/hover, paper measurement, save/reopen and autosave not in this run (an earlier headless smoke for M1-09 covered them) |
| macOS 15.7, headless Chromium (M5-05 languages; automated) | 2026-10-27 | agent, `offline.ts` + throwaway CDP screenshots | ✓ (15/15 `offline.ts` checks; 0 foreign requests of 252, 0 CSP violations, 0 exceptions) | – | – | – | – | – | – | ✓ incl. update flow | Editor in `cy`, `fr`, `de` and `en` at 1400×900 and 1024×700, language switched with the menu-bar picker (labels "Cymraeg (drafft)", "Français (ébauche)", "Deutsch (Entwurf)"): no page-level horizontal overflow in any language; at 1024 px the toolbar wraps to three rows in every language (as in `en`), at 1400 px to three in `cy` against two in `en`; "Curve family" option shortened after the check; the Style panel scrolls horizontally in every language including `en` because the Tool select lists long English tool names (pre-existing). Found, not fixed (outside M5-05): in the release split build no `ui.*` pref is applied at start-up (`ui.lang`, `ui.scale` tested) — a stored language only takes effect after choosing it again (fixed 2026-10-27, next row) |
| macOS 15.7, headless Chromium (split-build Prefs fix; automated) | 2026-10-27 | agent, `offline.ts`, `free_graph.ts`, `touch.ts`, `border.ts`, `classroom.ts`, `effects.ts`, `prefs.ts` | ✓ (`offline.ts` 15/15, 0 foreign requests, 0 CSP violations, 0 exceptions) | partial ✓: `free_graph.ts` 12/12, `touch.ts` 16/16, `border.ts` 14/14, `effects.ts` 4/4 | – | – | partial ✓: Download PDF (`offline.ts`) | partial ✓: Share code + QR, Template open | – | ✓ incl. update flow | fresh `scripts/web-release.sh` build with `build.rs`'s wasm-ld `-O0` (`split_check`: 20 394 data symbols, none overlapping; 33 before). `prefs.ts` 5/5: start-up `format!` canary `knot.boot` (was `""`), stored `ui.lang = hu` / `ui.scale = 150` / `ui.high_contrast` applied after reload, menu-bar picker → `de` and Settings ▸ UI scale 125 % survive a reload. `classroom.ts` 23/23 with the `push_str` workarounds reverted to `format!` (Checkpoint resumes after reload). Cause and fix: docs/web-release.md, Route splitting |
| D2 macOS 15.7 (Apple M4 Max), `Knotwork Studio.app` | 2026-10-26 | agent | ✓ launches; `.knot` argument opens the file (title "plait-5x7.knot — Knotwork Studio") | pending | pending | pending | pending | partial ✓ (open by argument) | pending | n/a | needs a person at the Mac (GUI); bundle unsigned, so Finder double-click needs right-click ▸ Open |
| W1 Chromebook 4 GB | — | pending | | | | | | | | | needs: a 4 GB Chromebook (model to be fixed and recorded), a tester; also `perf.ts` with `E2E_CDP` (developer mode) for the real L1/L2 numbers |
| W2 Windows 11 Chrome / Edge | — | pending | | | | | | | | | needs: Windows 11 machine or VM, NVDA |
| W3 Windows 11 Firefox | — | pending | | | | | | | | | as W2 |
| W4 macOS Safari 17+ | — | pending | | | | | | | | | needs: a person (VoiceOver); Playwright WebKit could automate S0/O later |
| W5 macOS Chrome | — | pending | | | | | | | | | headless row above covers the automated part |
| W6 iPad Safari landscape | — | pending | | | | | | | | | needs: iPad (iPadOS 17+), a printer or Save to Files, a tester; check the 1024 px layout and touch tap-cycling |
| W7 Ubuntu Firefox | — | pending | | | | | | | | | needs: Ubuntu LTS machine or VM |
| D1 Windows desktop | — | pending | | | | | | | | | needs: `dx bundle` on Windows; `.knot` association has no dx 0.7.10 setting (docs/web-release.md) |
| D3 Ubuntu desktop | — | pending | | | | | | | | | needs: `dx bundle` on Linux, a printer; `.desktop` MIME registration not generated by dx |

## 4. Historical performance

Measured with `tests/e2e/perf.ts` on the then-current web build (opt-level "s",
LTO, routes split; docs/web-release.md) in headless Chromium 137 on an Apple
M4 Max (macOS 15.7), window 1366 × 768, served with brotli from localhost.
"×4" adds `Emulation.setCPUThrottlingRate(4)` and, for loads, 10 Mbit/s
with 40 ms RTT — the stand-in for the reference Chromebook until W1 is
measured. Toggles are the keyboard path of a tap (Enter on the Pivot cursor;
same command); n = 15 on 20×20, 3 on 200×200.

"Before" is `b4b1dbc` re-measured on the same day and machine as "after"
(the M1-20 numbers it replaces were within a few per cent); "after" is the
canvas rendering work below, two runs (the second in brackets where it
differs by more than noise). Longest tasks come from the `longtask` API,
which reports only tasks over 50 ms ("< 50").

| Measure | ×1 before | ×1 after | ×4 before | ×4 after | Budget (07 §7.5) | ×4 verdict |
|---|---:|---:|---:|---:|---|---|
| Cold load → interactive (run-to-run noise) | 115–279 ms | 127–165 ms | 1 222–1 224 ms | 1 262–1 270 ms | < 5 s on W1 (UC-16) | pass |
| Warm load (service worker) | 39 ms | 39 ms | 157 ms | 188 (164) ms | — | — |
| Transferred on cold load | 0.88 MB | 0.89 MB | 0.88 MB | 0.89 MB | main ≲ 3 MB brotli | pass |
| 20×20 toggle → paint, median | 30 ms | 18 (17) ms | 123 ms | 67 (70) ms | < 100 ms on W1 (L1) | **pass** |
| 20×20 toggle → paint, p90 / max | 33 / 37 ms | 24 / 26 (19 / 27) ms | 148 / 159 ms | 75 / 88 (74 / 87) ms | | |
| — of which derive (median) | 5.3 ms | 5.9 (5.2) ms | 20.2 ms | 20.0 ms | | |
| — keydown → first DOM mutation (median) | 24 ms | 11 ms | 98 ms | 40 ms | | |
| — Event Timing duration (median) | 48 ms | 48 (40) ms | 144 ms | 88 ms | | |
| 20×20 longest task | < 50 ms | < 50 ms | 131 ms | 60 ms (first toggle; later ones 45–47 ms) | no task > 100 ms (L3) | pass |
| 20×20 resize (from 2×3) | 47 ms | 45 ms | 180 ms | 198 (206) ms | — | — |
| 200×200 resize (from 20×20) | 826 ms | 665 (634) ms | 3 686 ms | 3 436 (3 522) ms | — | — |
| 200×200 toggle → paint, median / max | 666 / 778 ms | 334 / 404 (340 / 401) ms | 2 750 / 3 190 ms | 1 582 / 1 919 (1 614 / 1 875) ms | < 500 ms (L2) | **fail** (pass at ×1) |
| — of which derive (median) | 423 ms | 435 (453) ms | 1 805 ms | 1 155 ms¹ | | |
| 200×200 longest task | < 50 ms | < 50 ms | 68 ms (resize 94 ms) | < 50 ms (resize 79–86 ms) | no task > 100 ms (L3) | pass |

¹ The status bar's `derive` tooltip is read when the canvas has been quiet
for 800 ms. At the fit zoom of a 200×200 Grid the full-detail list is
finished in the background after the drawn result (below); at ×4 that has
not happened yet when the tooltip is read, so the figure is the work up to
the drawn result. At ×1 it includes the background work.

**What each change gave** (20×20 ×4 median / p90 / longest task; 200×200
×1 and ×4 median; the builds were measured one after another):

| Step | 20×20 ×4 | 200×200 ×1 / ×4 |
|---|---|---|
| before | 123 / 148 / 131 ms | 666 / 2 750 ms |
| A. Keyed, memoised chunks (`core/chunks.rs`) alone | 133 / 147 / 134 ms | 699 / 3 094 ms |
| B. + Scene bounds pinned to the Grid; a11y script ignores SVG mutations; Pivot dots keyed by Pivot | 71 / 78 / 60 ms | 660 / 2 655 ms |
| C. + slow-path yields through a `MessageChannel`; a11y script only for toolbar/dialog mutations; no freeing inside the event | 71 / 74 / 60 ms | 495 / 2 474 ms |
| D. + Skeleton-first lists at the Skeleton LOD; `checkVisibility` in the a11y script | 69 / 77 / < 50 ms | 323 / 1 565 ms |

Chunk size (mean items per memoised chunk) 4, 8 and 16 measured the same
within noise; 8 is used.

Earlier, **before / after M1-19** (dx's default release build, 7.7 MB wasm,
vs. the size-tuned one): cold load ×4 1 901 → 1 222 ms, transferred 1.66 →
0.88 MB, warm load ×4 237 → 154 ms; toggles unchanged (the wasm profile
barely matters for them: ×4 medians `opt-level` 3 123 ms, "s" 116–126 ms,
"z" 133 ms at the time).

**Findings**

1. *Why A alone did nothing.* A DisplayList is origin-shifted by the
   bounds of its geometry, and a Break near the border moves a Cusp and with
   it the bounds: every `d` string changed by ~0.08 mm, and every one of the
   2 320 `<path>`s was replaced (the drawing also jumped by that much).
   The Editor now widens its Scene's bounds to the Grid's cell rectangle
   (`derive::pin_bounds`; exports lay out their own Scenes), and a 20×20
   toggle touches 150–350 `<path>`s plus ~660 in-place `id` updates (the
   `crossing-N` ids after a removed Crossing renumber). Items are keyed by
   what they draw (`d` and paint), runs of Strand groups by their content
   and pass groups by name — not by list index (`z`), which shifts on every
   insertion, nor by `id`, which renumbers (07 §7.1 still describes `id`/`z`
   keys).
2. *Forced layouts.* The focus-management script (`ui/a11y.rs`) re-ran its
   toolbar roving on every DOM mutation and measured visibility with
   `getClientRects`, forcing a synchronous layout of the whole canvas (6 ms
   of a 30 ms toggle at ×1) and rewriting ~50 `tabindex` attributes. It now
   runs only for mutations in or of toolbars and dialogs, writes only
   changes and uses `checkVisibility` (style only).
3. *20×20 (L1, L3).* At ×4 a toggle is now one ~45 ms task (derive 20 ms,
   Dioxus render and mutations ~22 ms) and one ~22 ms rendering task (style,
   layout, paint, layerize of the 2 320-path SVG). The first toggle after
   load or a resize takes 60–87 ms: the wasm diff paths are compiled and
   tiered up on first use (`wasm.CompileLazy` in the trace) and the first edit
   also enables Undo. Steady-state tasks stay under 50 ms.
4. *200×200 (L2).* Every slow-path yield was a `setTimeout(0)`, which
   browsers clamp to ≥ 4 ms once nested: ~50 idle gaps per toggle. And the
   239 200-item full-detail list (≈ 55 % of the derivation) was built before
   anything was drawn, although at the fit zoom the canvas draws the
   Skeleton (one path per Strand). Now the Skeleton and construction-overlay
   lists are built first; when the canvas is at the Skeleton LOD they are
   published at once (status bar and announcement included) and the full
   list follows in the background, with the canvas held at the Skeleton LOD
   until it arrives (`Lists::complete`; the final DOM is identical, which
   `tests/canvas_incremental.rs` checks). The budget now passes at ×1
   (334 ms) but not at ×4 (1.6 s): Scaffold, weave and layout alone are
   ~1.1 s at ×4, in `knotwork-core`/`knotwork-geom` (an incremental re-layout of
   the changed Strands would be the next lever). The slow path yields
   (longest task < 50 ms at ×4) and shows progress.
5. *Load.* 1.2 s to an editable Knot at ×4 and 10 Mbit/s, well inside 5 s.

Whether the real Chromebook is faster or slower than the ×4 proxy is
unknown until W1 is measured; ADR 0005's canvas fallback is decided on that
device only.
