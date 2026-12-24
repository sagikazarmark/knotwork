# Item 3 UI diagnostics — 2026-11-04

**Partial improvement; workflow acceptance remains open.** No full release build
or acceptance run was made in this pass. Diagnostic browser interventions used
the preserved `44d234baba78bec5` public tree at
`/tmp/opencode/compact-final-public`. They do not constitute a compiled candidate.

## Named trace findings

Chromium 156.0.8078.79, CPU ×4, 1366×768 launch dimensions, existing real
Document-adoption and Print controls. Raw traces, CPU profiles, mutation records
and samples are `/tmp/opencode/ui-owned-*`. The runner is
`/tmp/opencode/item3-profile.ts`; trace summary is `ui-owned-trace.py`.

- Baseline Free adoption: **149 ms** task, containing **110.5 ms** Wasm/DOM work
  followed by **36 ms** accessibility observer work, including GC and layout.
- Function-level `ui-phase-*` markers distinguish `syncDialogs`, `syncDropdowns`,
  `syncInspector` and `rove`. In the later Blob diagnostic, the **129.9 ms** Free
  task contains **106.4 ms** Wasm/DOM work and **18.5 ms `rove`**. It is not
  `syncInspector`. Modal isolation is a separate **44–90 ms** style recalculation
  over roughly 2,940 elements.
- Baseline Print opening: **155.6 ms** mount task, with **96.6 ms** main-document
  style recalculation over 3,027 elements. A separate **142.2 ms** late task
  includes SVG-image style/layout over 2,256 elements. Letter change: **146.9 ms**.
- Grouping consecutive paint attributes in SVG `<g>` elements did not solve the
  late task (**118–134 ms**); this diagnostic was not implemented.
- Replacing only the Print image data URL with a Blob URL separates SVG loading
  from the DOM commit. Two diagnostic opening late tasks were **91 ms**; paper
  tasks in the second run were **93/94/92 ms**. Later runs retained **109/108 ms**
  outliers. This is promising task splitting, not reliable sub-100-ms acceptance.
- Browser raster comparison of the same complete SVG through Blob and data URLs:
  **exact equality**, 794×1123 pixels. No paths, paints or transforms were changed.
- After the first adoption, the original targeted runner used clean Documents,
  unlike workflow churn. Later `--dirty-churn` diagnostics perform a real edit
  before the second Free adoption. With source a11y injected, these still show
  **106–107 ms** replacement tasks and **123–127 ms** initial adoption tasks.

## Implemented changes

- `apps/knotwork-app/src/ui/print.rs`: mounted Print preview owns a Blob URL on web,
  revoked on replacement/unmount; retains the data URL if Blob creation fails.
  Native rendering retains the data URL. SVG serialization and PDF construction
  are unchanged. `apps/knotwork-app/Cargo.toml` explicitly enables the web-sys APIs.
- `apps/knotwork-app/src/ui/a11y.rs`: read all toolbar visibility before writing any
  roving tabindex values. Reject nested toolbar and popover items before their
  CSS visibility read. This removes a proven read/write interleave, but does not
  eliminate the main Free adoption cost.
- `apps/knotwork-app/tests/e2e/a11y_focus.ts`: real Chromium regression for simultaneous
  toolbar replacement. It fails on the old per-toolbar write order and passes
  with the batching change; existing focus/isolation contracts remain passing.

No production phase probes were added. The named markers and URL interventions
exist only in the temporary diagnostic runner. Existing working-tree changes
belonging to other work were retained.

## Verification

- Accessibility fixture: **20 PASS**. Confirmed red/green for the new regression.
- Web compile check: **PASS**:
  `cargo check --locked -p knotwork-app --no-default-features --features web --target wasm32-unknown-unknown`.
- Native mounted output binding regression: **1 PASS**.
- `ssr_output`: **2 PASS** with `--no-default-features --features tokio/rt`.
- Targeted rustfmt check and `git diff --check`: PASS.

The initial browser command lacked `CHROME` and failed before launch; subsequent
runs name the preserved Chromium path. An early Blob diagnostic attempted a
`fetch(blob:)` prohibited by the page's connect CSP; it stopped after opening.
The corrected diagnostic captures SVG before conversion and successfully checks
image decode/raster. This did not require changing the production CSP.

Geometry compilation was observed during the session. All timings above are
diagnostic; none is presented as isolated acceptance evidence. No native timing
benchmarks, commits, or full release builds were run.

## Remaining work / build boundary

Free adoption's Wasm/DOM portion needs finer component attribution. The stripped
release CPU profile identifies numeric Wasm functions, not enough to justify a
component-specific rewrite. The Studio spec §11 requires mounted inspector bodies
and retained native disclosures; deferring whole sections was therefore not
implemented. Print's modal mount/isolation task also remains over budget.

After integration and a coordinated release build, verify Blob URL lifetime in
the compiled browser, then run unchanged workflows3 and focus/Print functional
checks without competing compilers or native benchmarks. Keep first samples and
all outliers. Until then, the 14-overrun acceptance finding remains open.
