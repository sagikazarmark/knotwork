# Hardware log

Runs of Knotwork on real machines and devices, by a named person on a named
machine (09 §1.7). A fabrication release is not done until its matrix has
entries here (09 §5: Cameo, Maker, LightBurn + CO₂, Glowforge, Carbide Create,
SLA printer, Chromebook, iPad); the M1 device matrix and its smoke checklist
are in [`../device-matrix.md`](../device-matrix.md).

Add one row per run; never edit an earlier row — add a correcting one.

| Date | Who | Device / machine (model, OS, RAM) | Software (browser / driver / firmware) | Knotwork build | What was run | Result | Notes / artefacts |
|---|---|---|---|---|---|---|---|
| 2026-10-26 | automated | Apple M4 Max, macOS 15.7, 36 GB | headless Chromium 137 | web release, cache `knot-1411c709f86ed72a` (`2b0a3ba` + M1-19 working tree) | `tests/e2e/offline.ts`, `tests/e2e/perf.ts` (CPU ×1, ×4) | offline 14/14 pass; perf: load pass, L1/L2/L3 fail at ×4 | numbers in [device measurements](../archive/verification/device-matrix.md#4-historical-performance); ×4 is a proxy, not the Chromebook |
| 2026-10-26 | automated | Apple M4 Max, macOS 15.7 | `Knotwork Studio.app` (WKWebView), unsigned | `dx bundle --platform desktop --release` | launch with a `.knot` argument | opens the file | GUI checklist pending |
| 2026-10-26 | automated | Apple M4 Max, macOS 15.7, 36 GB | headless Chromium 137 | web release at `b2ac6ae` (chunked canvas, pinned bounds, Skeleton-first, MessageChannel yields) | `tests/e2e/perf.ts` (CPU ×1, ×4), two runs | corrects the first row: L1 pass at ×4 (20×20 median 67–70 ms), L3 pass (longest task < 50 ms after the first toggle), L2 fail at ×4 (200×200 median ≈ 1.6 s) but pass at ×1 (334–340 ms); load pass | [device measurements](../archive/verification/device-matrix.md#4-historical-performance) "after" columns; still a proxy, not the Chromebook |

## Required before release

| Milestone | Entry | Status |
|---|---|---|
| M1 | Chromebook 4 GB: device-matrix W1 checklist + `perf.ts` via `E2E_CDP` | pending — device and tester to be named |
| M1 | iPad Safari landscape: device-matrix W6 checklist incl. print-to-PDF via the share sheet and the 100 mm bar on paper | pending — device and tester to be named |
| M1 | Windows 11, Ubuntu LTS (web and desktop), macOS Safari: device-matrix checklist | pending |
| M2 | Cricut Maker, Silhouette Cameo, LightBurn + CO₂ laser (I5 matrix) | not started |
| M2+ | Glowforge, Carbide Create, SLA printer | not started |
