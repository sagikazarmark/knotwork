# Workflow regression harness

For current results, see [release readiness](release-readiness.md).
Historical [targets 1–5 verification](archive/performance/perf-integrated-targets1-5.md),
build `015492610df49966`: 106/106 valid samples, zero errors, 30 budget overruns;
memory plateau passes. The focus setup now settles inspector disclosure before
asserting canvas keyboard focus and Move activation, then requires vertex 0's
singular focused overlay after Home. Setup remains outside measurement windows.

`apps/studio/tests/e2e/perf-workflows.ts` drives the **existing release UI** with
the dependency-free CDP client in `lib.ts`. It accepts a preserved public directory,
including a current main release: no candidate-only Rust test hooks are required.
It does not build the app. Stop competing browsers and builds before measuring latency.

## Run and compare

From the repository root, after preserving the main release and building the
candidate separately:

```sh
# Check the harness without building or launching the app.
bun test apps/studio/tests/e2e/perf-workflows.test.ts

# Baseline: budget overruns are evidence; invalid measurements still exit 1.
bun apps/studio/tests/e2e/perf-workflows.ts /path/to/main-public --label main --cpu 4 --runs 5 --json workflows-main.json

# Run sequentially, with the same browser, device, viewport and workload options.
bun apps/studio/tests/e2e/perf-workflows.ts /path/to/candidate-public --label target5 --cpu 4 --runs 5 --json workflows-target5.json

# Acceptance run: budget overruns now exit 1 as well.
bun apps/studio/tests/e2e/perf-workflows.ts /path/to/candidate-public --label target5-acceptance --cpu 4 --runs 5 --strict --json workflows-acceptance.json
```

Use the same harness revision for both directories. `label` is operator-supplied;
the report also records the served build's `knot-build` metadata, browser version,
options, effective budgets, raw samples, verification evidence and errors. A label
is not proof of a source revision. Preserve build provenance with each directory.
No automatic baseline-ratio gate is applied; compare corresponding named phases
and raw distributions, not pooled timings across workloads. Startup cache state,
CPU rate and workload parameters must match. A known-bad baseline can exit 0
without `--strict`, but `accepted: false` and individual failed gates remain visible.

Options: `--cpu 4`, `--runs 5`, `--free-side 40`, `--gesture-ms 3000`,
`--cycles 9`, `--warmup 3`, `--label TEXT`, `--json PATH`, `--budgets PATH`,
`--strict`. Six or more post-warmup memory samples and ≥2 seconds per gesture are
required. The default Free graph has 1,600 vertices and 3,120 Cross edges; changing
its size changes the workload. Budget JSON is a partial object using the keys in
`perf-workflows-model.ts`; unknown keys, nonfinite or nonpositive limits fail.
The report records all effective limits. Output parent directories must exist.

`CHROME`, `E2E_TMP`, `E2E_CDP`, `E2E_HOST` and `E2E_URL` follow `lib.ts`.
Default ports are HTTP **9781**, DevTools **9782**; override `E2E_PORT` and
`E2E_DEVTOOLS_PORT`. Profiles default to `knotwork-e2e` under the system temporary directory.
Set `E2E_TMP` to choose another directory.
An attached reference browser needs an isolated origin: the harness clears that
origin's storage and the browser cache before navigation. It does not impose
network throttling. CPU ×4 is a Chromebook proxy, not a real-device result.

## Workloads and non-no-op evidence

1. **Large Free graph adoption and movement.** Generate a deterministic connected
   planar rectangular Free graph as `.knot` JSON. A stubbed native picker delivers
   bytes to the production Open/parse/adopt path. Fixture generation/transfer and
   menu disclosure are setup; timing begins with Open. Dirty replacement includes
   the automatically answered confirmation. Verify the unique Document title,
   exact vertex/edge counts and changed Strand geometry. Move vertex 0 by a real
   keyboard arrow, check exactly 1 mm displacement and changed Centreline/Ribbon
   paths, then Undo and Redo with full geometry equality (colour identity is not
   required). Each adoption, move, Undo and Redo is a separate sample.
2. **Sustained pan/zoom and detail transition.** Adopt a 200×200 Grid. Start at the
   Skeleton threshold; send real CDP wheel input for each sustained pan/zoom
   window. Exercise pan at Skeleton, zoom into detail, pan at detail, and zoom back.
   Require repeated `viewBox` mutations, ≥10 inputs and frame coverage of at least
   80% of the requested duration. Require actual `crossing-*` geometry to appear
   on zoom-in and disappear on zoom-out; a mere viewBox/zoom number is insufficient.
   The producer aims for 60 Hz and reports delivered events. Zoom follows the same
   elapsed-time trajectory despite back-pressure. Report rAF cadence, p95/max frame
   interval, longest task and final settlement. Intervals use rAF timestamps;
   duplicate timestamps count diagnostically, not as additional zero-duration
   frames. Input-to-first-callback delay is reported and gated separately.
   **rAF is a main-thread cadence proxy,
   not proof that the compositor presented every frame.**
3. **Export and Print interaction.** On the 200×200 Grid and then a 20×20 Grid,
   measure opening each dialog and repeated Background/Paper changes. Require
   framework-created colour/custom-paper controls to appear/disappear and settings
   to survive closing/reopening. Small previews must change and decode; large
   previews may explicitly say they are paused. An old release that builds them
   synchronously is still measured, including its long tasks. The first large
   opening is labeled `first-route-use`, **not cold app load**: other routes and
   precaching may already have warmed its module. Output generation/download and
   the operating system Print dialog are not part of this workload.
4. **Document/history churn.** Without reload/storage reset, repeatedly adopt the
   large Free graph, perform four real vertex moves, Undo/Redo the last, and replace
   it with the same 20×20 Grid. Each post-cycle memory sample has the same retained
   Design and cleared history. Wait one second for disposal/autosave and request
   CDP garbage collection outside all timing windows. Nine cycles, discarding the
   first three **only for memory statistics**, are the acceptance defaults.
   Keep every interaction sample, including the first after each collection.
   This tests disposal/retention through
   Document replacement and history allocation; it does **not** fill the history
   byte cap (07 §5.6, §14.10) or prove unlimited-duration leak freedom.

### Reproducing slow file opens

On `b5e98eef746591c0` a short diagnostic in Chromium 141 at CPU ×4 switched
between a 20×20 Grid and the 40×40 Free graph, without opening Print, Export
or a 200×200 Grid. After `HeapProfiler.collectGarbage` at the two first
Grid boundaries, the next Free opens produced 180 and 157 ms tasks. The
next three opens without explicit collection took 68, 69 and 67 ms in
their longest task. This isolates a useful reproduction condition, not a
cause. The first replacement in the full replay also exceeded 100 ms
*before* that replay's first explicit collection. The release workload
retains collection and its original task limit.

## Clocks and validity

The cold startup diagnostic is **navigation → Home ready**, with cache and origin
storage cleared. It uses localhost with no school-Wi-Fi network model and is not
the <5 s editable-Document gate in 07 §7.5. Seed editor readiness includes scripted
creation/setup and is reported separately, never presented as cold editor latency.

Workflow clocks begin at capture of the actual input event, before its handler.
**First ready** is the post-rAF timer after workload-specific observable readiness
and a relevant DOM mutation. For geometry edits, both vertex movement and a Strand
mutation are required. **Final paint proxy** is the last post-rAF mutation marker.
**Completion** requires readiness, full-stage `.updating` idle for the canvas (or
decoded/explicitly deferred preview for dialogs), and 400 ms DOM quiet. It includes
that quiet tail; it is not raw derivation duration. Readiness is an observable UI
contract, not internal worker/allocator quiescence. Long tasks cover input through
completion, including the tail. A zero longest task means no ≥50 ms Long Tasks API
entry; the observer must be available. Geometry equality reads are outside timing.

Runtime exceptions, resource/unhandled rejection errors, canvas/persistence
errors, missing Long Tasks support or Wasm memory samples, missing/invalid frame
samples, no-ops, incomplete geometry, timeouts and missing cycles always exit 1,
even without `--strict`. CDP commands have a 90 s deadline; samples have a 60 s
deadline. Partial JSON is written after a failed workflow when possible.

## Budgets: sourced versus explicit acceptance defaults

| Metric | Limit | Authority |
|---|---:|---|
| Longest task during interaction | ≤100 ms | [07 §3 L3](spec/07-app.md), NFR-06; applied here to all interaction windows |
| 200×200 pan/zoom cadence | ≥30 fps | [07 §7.5](spec/07-app.md); measured with the rAF proxy above |
| Free graph adoption, first ready / completion | ≤1,000 / 5,000 ms | **Acceptance defaults**, no exact Free graph spec budget |
| Vertex movement or Undo/Redo, first ready / completion | ≤500 / 2,000 ms | **Acceptance defaults**; not the Grid-toggle budget |
| Dialog open/settings, first ready / completion | ≤500 / 2,000 ms | **Acceptance defaults**, not Artifact generation budgets |
| Gesture frame p95 | ≤100 ms | **Acceptance default**, additional to the mean cadence gate |
| Post-GC JS heap tail range / slope | ≤16 MiB / 1 MiB per cycle | **Acceptance defaults** |
| Wasm capacity tail range / slope | ≤64 MiB / 4 MiB per cycle | **Acceptance defaults**, capacity stabilization only |

All limits are inclusive in this harness. `--strict` opts into these acceptance
defaults or an explicitly recorded override. They need reference-device calibration;
they are not silently promoted into project specifications.

## Memory interpretation

* **JS used/total heap:** CDP `Runtime.getHeapUsage`, post forced JS GC. Used heap
  measures live JS allocation; total is reserved heap capacity. Neither is Rust
  allocation nor process RSS. Embedder/backing-storage counters are recorded when
  available and never added to Wasm capacity (they can overlap).
* **Wasm linear-memory capacity:** exported `WebAssembly.Memory.buffer.byteLength`,
  summed across distinct live memories. Instantiation wrappers install before app
  bootstrap; WeakRefs avoid retaining retired instances. This includes unused
  allocator capacity/high-water pages. It is **not live Rust bytes** and is not
  expected to shrink after freeing a Document. Plateau growth detects continuing
  capacity expansion, not all leaks inside already allocated pages.
* **RSS:** explicitly `null`, with an unavailable reason. CDP JS heap is never
  relabeled as renderer/browser RSS. This portable harness does not collect RSS;
  collect process-specific OS evidence separately if required.
* **Plateau:** after the warmup cycles, gate both max–min retained size and ordinary
  least-squares bytes/cycle slope. Raw points remain in JSON. Repeated adoption,
  history, recent-Document metadata and runtime caches all contribute; an upward
  trend needs investigation, not an automatic claim that a particular allocator leaks.

## CI and verification status

The existing App web workflow runs `perf-workflows.test.ts` with its pure Bun
checks. Browser invocation is intentionally documented here for a **serialized**
performance slot after baseline validation; it has not yet been added as a new
packaging gate. The existing `perf.ts` and its gates are unchanged.

See the [November 2026 comparison](archive/performance/workflow-results.md)
for the first baseline and candidate runs. Valid measurements can still fail
acceptance. Preserve failed JSON as well as successes. During a run, JSON is
checkpointed after every collected sample with `valid:false`, `accepted:false`,
`inProgress:true`, so an externally killed process cannot leave a success report.
