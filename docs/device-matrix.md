# Device matrix and performance

The configurations Knotwork targets, the smoke pass each one needs before a
release, what has been run so far, and the performance measurements against
07 §7.5.
Automated parts: `apps/studio/tests/e2e/` (README there). Hardware runs are
also logged in [`spec/hardware-log.md`](spec/hardware-log.md).

## Current verification status

The editor and its worksheet picker offer English only. The CLI also accepts
draft worksheet translations.
Startup now shows Home; a Document is created or opened explicitly.

See [release readiness](release-readiness.md) for the latest candidate.
CI builds the split web app and runs production creation, lifecycle
focus, preferences, Studio, output, recovery, functional visuals and two-build
offline tests with pinned Chromium. The gallery, Compact link and tutorial PDF
also run in Playwright Firefox and WebKit. On `main`, CI runs both Chromium
performance workloads in strict mode and retains evidence even on failure.
Previews and releases run independently of the browser job.
Its evidence applies to the exact tested SHA. It does not certify Safari,
Firefox, mobile hardware, screen readers, native installers or physical prints.

Performance is measured with `perf.ts --runs 15 --strict` on the candidate.
The harness rejects missing/timed-out samples even without `--strict`; strict
mode additionally enforces budgets. CPU ×4 on a development host is a proxy,
not a result from a 4 GB Chromebook. Historical 200×200 CPU ×4 timings missed
the 500 ms target. Native benchmark timings do not establish browser paint
latency. Record SHA, tools, hardware, sample counts and JSON when reporting new
results. Real-device, assistive-technology and paper/cutter checks remain manual.

See the [archived device checks and performance baselines](archive/verification/device-matrix.md)
for the October and November 2026 measurements.

## 1. Target configurations

Acceptance is pending unless recorded in the [hardware log](spec/hardware-log.md).

| Id | Platform | Engine / shell | Layout | Assistive tech | Reference for |
|---|---|---|---|---|---|
| W1 | **Chromebook, 4 GB RAM**, ChromeOS stable | Chrome | ≥ 1280 px | ChromeVox | performance budgets (07 §7.5) |
| W2 | Windows 11 | Chrome, Edge (current stable) | ≥ 1280 px | NVDA | File System Access (Save in place) |
| W3 | Windows 11 | Firefox (current, ESR) | ≥ 1280 px | NVDA | download path, no FS Access |
| W4 | macOS 13+ | Safari 17+ | ≥ 1280 px | VoiceOver | PDF print opens a tab (`print_pdf_inline = false`) |
| W5 | macOS 13+ | Chrome | ≥ 1280 px | — | — |
| W6 | **iPad, iPadOS 17+, landscape** | Safari | ≥ 1024 px (07 §4.3) | VoiceOver | touch, IndexedDB autosave (7-day eviction), share sheet |
| W7 | Ubuntu LTS | Firefox | ≥ 1280 px | Orca (best effort) | — |
| D1 | Windows 11 desktop app | WebView2 | ≥ 1024 × 700 | NVDA | `.knot` association (installer) |
| D2 | macOS 11+ desktop app (`Knotwork Studio.app`) | WKWebView | ≥ 1024 × 700 | VoiceOver | `.knot` association (Info.plist) |
| D3 | Ubuntu LTS desktop app | WebKitGTK | ≥ 1024 × 700 | — | printing (weakest there, 07 §12) |

Portrait, pen and narrow-screen interactions have automated emulation coverage,
but no Android/phone or iPad hardware acceptance is recorded here. Every web
configuration must work in a plain tab without installing the PWA.

Expected platform differences (06 §5.2), not failures: Chromium on desktop
shows **Save** (in place); Firefox and Safari show **Download**; Safari
prints a PDF by opening it in a new tab; Firefox copies SVG as text only;
Recent entries on Firefox/Safari are names that prompt Open.

## 2. Smoke checklist

Run every item on every configuration with a release build (web:
`just build-web` output served over HTTPS or `localhost`; desktop:
`just build-desktop`). Mark ✓, ✗ (with an issue link) or n/a.

**S0 Start and privacy**
1. Cold start shows Home. Choose Create a Document, select Grid and create it;
   Studio shows the Knot and status bar with no console errors.
2. Browser devtools ▸ Network: after the first paint, no request leaves the
   app's own origin during S0–UC-21 (web).
3. Settings ▸ Offline says "Offline ready" (web, after the first load).

**Public entry points (web)**
1. Start on the landing page. Switch Tidepool to Centrelines and back. Open
   each example using its Edit link. Check the Strand counts: Tidepool 6,
   Copper seal 2, Bookplate 4, Porcelain 9, Vine border 6. Change the Width
   and undo it. Open a downloaded `.knot` file and compare the drawing.
2. On W4 and W6, include Safari 26 where available. In a single tab, go
   through the five examples, Help, Lessons, Templates and Home six times,
   returning to the site between launches. Keep the same cache and browser
   settings. Record the first error or blank page, its URL, visit number,
   OS and browser version in the [hardware log](spec/hardware-log.md).
3. Follow the [first-knot tutorial](first-knot.md) from Home. One tap on
   the marked dot must give 3 Strands and 23 Crossings. Save the PDF and
   check the 80 mm motif and scale bar in UC-05. For a first-time user,
   record elapsed time to download separately from time at the printer.

**UC-01 Design a Grid knot with live feedback**
1. Tap/click a Pivot: crossing → Horizontal → Vertical → crossing; the Strand
   count and Validity badge update without visible lag (budget < 100 ms on W1).
2. Drag along a row paints Breaks; the Mask tool switches cells off.
3. Hover (desktop) highlights a whole Strand; the what-if preview names the
   resulting count.
4. Resize 5×7 → 9×7 keeps the Breaks that fit; undo/redo restore them.
5. Keyboard only: F6 to the canvas, arrows move the Pivot cursor, Enter
   toggles, the screen reader reads the announcement.
6. 20×20: toggling still feels immediate; 200×200: the status bar shows
   progress and the UI stays responsive.

**UC-02 (basic) Fit to a size**
1. Export ▸ Size ▸ Artwork · longest side, 89 mm: check the longer side of
   the Finished SVG is 89 mm. Switch to Grid · longest side: the Grid now
   measures 89 mm and the proof reports the artwork separately. Check that
   each suggested filename identifies the selected boundary.
2. PNG at 300 dpi has the pixel size the dialog predicted. Reopen the original
   Document and check that output sizing has not changed its cell pitch.
3. Cut stencil ▸ Including Frame, 100 mm: a 15 mm margin leaves 70 mm for the
   motif. Change the margin to 5 mm. Check that one correction is offered,
   Force moves focus to confirmation and Escape returns to Force. Enter an
   invalid length: no successful validation or Force action should remain.
4. At 390 × 844 and 200% UI scale, reach the Print settings, page proof and
   actions by keyboard. Disable the scale bar and check the reminder. With
   an A4 margin of 99 mm, follow the error beside Print to the issue.

**UC-04 Make it one Strand**
1. A 4×4 Plait shows "4 Strands"; Join Strands (Design panel) reaches
   "1 Strand", still Alternating; undo returns to 4.
2. Explain lists the facts behind the count.

**UC-05 Print at true scale**
1. Print ▸ A4, 100 %: the PDF is vector; the "Print at 100 %" banner is
   visible; scale is locked.
2. A 40×30 Grid tiles across pages with 10 mm overlap, crop and registration
   marks and a page map.
3. On paper, the 100 mm bar measures 100 ± 0.5 mm.
4. Mirror and the transfer presets (no fills) produce the expected sheet.
5. Keyboard only: the Print dialog can be completed and Download PDF pressed
   without a pointer.
6. **iPad**: Print opens the PDF in a new tab → Share → Print → (pinch out
   on the preview) → Share → Save to Files, *or* print to an AirPrint
   printer; measure the bar.

**UC-21 Save, reopen, share**
1. Save (Chromium: in place; others: Download), reopen the file: identical
   Design and Style; the title has no "●".
2. Share shows the Compact code, link and QR; opening the `#k=` link in a
   new tab opens the Design and removes the fragment.
3. Desktop: double-click a `.knot` file opens it (title shows its name);
   closing with unsaved changes asks to save.

**A Autosave and recovery**
1. Edit, wait for "Autosaved" (30 s default), close the tab / quit the app
   without saving. Reopen, choose **Recover unsaved work** on Home and
   confirm **Recover**. Check that the last saved Break is present.
2. Refuse write permission when saving. Confirm that the editor offers a
   retry and the recovery copy remains available. Grant permission and retry,
   then reopen the saved file and verify the edit.

**O Offline and update (web)**
1. Load once online, then go offline (airplane mode / devtools Offline);
   reload: the Editor starts; open a Template; Print ▸ Download PDF works.
2. Deploy a new build; reload once online: "Update available — reload"
   appears; nothing changes until it is clicked.
3. Keep a second old-build tab open. Accept in the first tab, then disconnect
   the network and first open Export in the old tab. Its lazy module must load
   without losing work. Close the old tab; collection may now remove its cache.
4. Reload offline and verify the notices at `/THIRD-PARTY-NOTICES.txt` and
   `/OFL.txt` remain available. Browser storage eviction can require a new
   online preparation; preserve important Documents outside browser storage.
