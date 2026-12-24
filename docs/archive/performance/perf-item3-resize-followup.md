# Item 3: resize and output follow-up

2026-11-04. **Resize task gate improved to PASS; remaining workflow gates are
not closed.** Baseline is the preserved `f56aebe5f4b3c661` release in
`/tmp/opencode/ui-final-public`. Final candidate is `3616cf081a4da9ff` in
`/tmp/opencode/item3-final-public`. No commits or pushes.

## Source changes

- `ui/design_panel.rs`: 50 ms quiet interval for field-change resize, retaining
  both drafts until commit. Enter and the Resize button use a zero-delay task.
  A generation/revision guard rejects stale work. Two field changes produce one
  history entry, rather than an intermediate 20×3 and then 20×20 Design.
- `ui/ctl.rs`: Resize uses the existing adoption cooperative threshold. This
  small addition to `act` leaves history-colour publication hooks intact. Local
  Break edits retain their inline path. Geometry readiness remains the existing
  provisional/full-stage contract.
- `core/print.rs`: bounded preview serialization merges consecutive, disjoint,
  identical opaque strokes. Fills, translucent paints, patterns and dashes stay
  separate. In the measured preview this removes only 74 of 2326 paths; it does
  **not** provide a reliable task-budget win. PDF Artifact construction is unchanged.
- `tests/creation_validation.rs`: actual mounted input/timer regression for paired
  changes, one-step Undo and cancellation by an intervening Design revision.
  `core/print.rs` tests exact preview raster equality, sensitive paint exclusion
  and existing cached/fresh serialized-preview parity.

## Actual profiling and iteration

The baseline targeted trace reproduced resize **103 + 174 ms** tasks and actual
20×3 / 20×20 geometry commits. Debounce alone removed the intermediate commit but
left a **210 ms** synchronous task. Reusing cooperative derivation then reduced
the profiled maximum to **72 ms** and uninstrumented maximum to **85 ms**.

Print has separate stages: modal mounting/isolation and forced style recalculation
(roughly 3000 elements), then preview SVG decode/style/layout after controls are
visible. Baseline late tasks were **139–143 ms**. `decoding=async` did not remove
them. An aggressive diagnostic path merge lowered them to **73–84 ms**, but native
raster parity rejected that merge and a later reorder experiment. Neither unsafe
variant shipped. The conservative merge passes parity but leaves late tasks
around **115–126 ms**. Free adoption still has a separate **115–129 ms** replacement
task after modal work; no Free-specific production change was made.

Evidence: `/tmp/opencode/item3-{before,after,final-profile}-*.trace.json` and
`.cpuprofile`, plus corresponding JSON mutation/task records. `item3-baseline.json`
and `item3-final.json` are uninstrumented targeted replays (both strict task
failures overall). Their MutationObserver is diagnostic bookkeeping; official
acceptance uses the unchanged repository performance harnesses.

## Before/after results

CPU ×4, Chromium 156.0.8078.79, viewport 1366×768; native builds/tests and browsers
ran serially. No competing compiler/browser was present at checked boundaries.

| Check | Baseline | Final candidate |
|---|---:|---:|
| Targeted resize maximum task | 172 ms | **85 ms** |
| Repository resize maximum task | 173 ms (walk15) | **84 ms** (perf3) |
| Repository resize final paint | 385.2 ms | 396.4 ms |
| Small15 A p90 / maximum task | 77.6 / 85 ms (prior report) | **84.8 / 77 ms** |
| Small15 B p90 / maximum task | 86.5 / 91 ms (prior report) | **80.5 / 79 ms** |

Both candidate small15 gates pass with all first samples retained and zero
post-paint long tasks/errors. The three-sample full replay has small p90 **112.7
ms** (max/first sample), longest toggle task **89 ms**. This does not replace the
15-sample gate, and is not hidden. Large final latency still fails. The long-Strand
resize task gate also still fails in perf3. Full replay strict exit is 1.

Workflows3 completes **106/106 valid samples, zero errors**, strict exit 1:
**14 overruns**, versus the previous report's 13. All nine churn Free adoptions
remain over budget; one small Export opening also exceeds the limit this run.

| Workflow maximum task | Previous workflows3 | Candidate workflows3 |
|---|---:|---:|
| Initial Free adoption | 160 | 121 ms |
| Churn Free adoption | 150 | 149 ms |
| Small Export opening | 97 | 116 ms |
| Small Print opening | 137 | 142 ms |
| Small Print settings | 123 | 128 ms |

These single runs do not establish an improvement or regression in unchanged
paths. Grid200 completion is **5138.9 ms**, still above 5000 ms. All gestures
pass; small previews decode and settings survive reopening. See
`/tmp/opencode/item3-workflows3.json`, `item3-perf3.json`, and
`item3-small15-{A,B}.json` for raw samples.

## Verification

- Print native tests: **10 PASS**, including exact raster comparison.
- Creation validation: **6 PASS**, including both mounted resize tests.
- History colours: **8 PASS**, including the complete 200×200 walk.
- Browser Studio: **33 PASS** (resize/Undo/Redo, guarded adoption, retained drafts,
  modal canvas identity, focus and responsive controls).
- `cargo clippy --locked -p knotwork-app --all-features --all-targets -- -D warnings`:
  PASS. `git diff --check`: PASS.
- Both candidate pinned release builds passed split/validation/size gates; final
  split gate has 23,768 nonoverlapping symbols. Rust1.99.1/dx0.7.10/Bun1.4.0/
  cargo-about0.9.0, devenv, debug0/jobs1/incremental0. First candidate
  `c9c1497e2043758e` remains preserved at `/tmp/opencode/item3-public`.

**Remaining:** Free inspector replacement, modal isolation/style costs, Print
preview decode, and large completion. Resize coalescing without cooperative
derivation was insufficient; cooperative work is the measured successful fix.
