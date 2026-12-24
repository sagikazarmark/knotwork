# Workflow comparison

See the [workflow harness](../../perf-workflows.md) for the measurement method
and [release readiness](../../release-readiness.md) for current results.

## Measured preserved releases (2026-11-02)

Runtime: `/usr/local/bin/bun` **1.4.0**, Nix Chromium **156.0.8078.73**,
1366×768, CPU ×4, `--runs 3 --strict`, default 40×40 Free graph, 3-second
gestures, nine churn cycles/three warmup cycles. No production changes were made.
Browsers ran sequentially. Native compilation was permitted by the coordinator
and observed during earlier attempts; these are workstation proxy observations,
not statistically isolated proof of small baseline/candidate differences.

Final same-harness evidence:

| | Baseline | Candidate |
|---|---|---|
| Public directory | `/tmp/opencode/knot-reuse-final-public8f1e` | `/tmp/opencode/perf-next-candidate-public` |
| Served build metadata | `8f1e306dd9f0cc09` | `9723f2da4238361d` |
| JSON | `/tmp/opencode/workflows-main-complete.json` | `/tmp/opencode/workflows-candidate-complete.json` |
| Valid samples / planned | 106 / 106 | 106 / 106 |
| Runtime/measurement errors | 0 | 0 |
| Strict budget overruns | 239 | 242 |
| Process outcome | **exit 1: acceptance failure** | **exit 1: acceptance failure** |

The candidate-complete run preceded the final baseline-complete rerun; both use
the same corrected probe. Earlier attempts remain separately named in `/tmp/opencode`.
`workflows-candidate.json` and `workflows-candidate-final.json` are **invalid partial
attempts**, not the candidate acceptance report. A baseline attempt was externally
terminated by the initial 120-second tool deadline; complete runs used a 600-second
outer deadline. No success is claimed for that interrupted attempt.

Times below are **median first-ready / median completion / maximum long task**, ms.
Adoption/movement/settings have three samples; dialog openings and Grid adoption
have one. Churn is separate, not pooled into the initial Free graph samples.

| Workflow | Baseline | Candidate |
|---|---:|---:|
| Initial large Free graph adoption | 2581.0 / 3620.3 / 1017 | 2361.7 / 3385.2 / 856 |
| Large Free graph vertex movement | 801.5 / 2300.4 / 421 | 834.0 / 2201.2 / 426 |
| Large Free graph Undo | 869.9 / 2400.3 / 462 | 773.1 / 2159.0 / 446 |
| Large Free graph Redo | 825.3 / 2221.5 / 497 | 817.8 / 2179.7 / 419 |
| 200×200 Grid adoption | 1720.3 / 9717.3 / 859 | 1675.4 / 8400.2 / 754 |
| Large Export first route use | 244.9 / 639.6 / 142 | 270.5 / 659.8 / 137 |
| Large Export setting changes | 56.5 / 599.1 / 0 | 55.1 / 607.0 / 52 |
| Large Print first route use | 306.7 / 688.4 / 235 | 270.6 / 658.9 / 207 |
| Large Print setting changes | 202.1 / 739.2 / 227 | 187.2 / 802.0 / 199 |
| Small Export reopening | 329.0 / 656.9 / 304 | 480.2 / 770.6 / 454 |
| Small Export setting changes | 47.7 / 838.6 / 376 | 60.9 / 848.9 / 318 |
| Small Print reopening | 721.2 / 869.2 / 556 | 543.2 / 770.9 / 488 |
| Small Print setting changes | 62.2 / 817.0 / 221 | 70.5 / 782.3 / 186 |

Large previews were explicitly deferred on both builds; small previews decoded
and changed. These do not measure Artifact generation. Cold **Home** readiness
was 682.3 / 657.8 ms, not cold editor readiness; seed editor setup finished at
1571.5 / 1491.9 ms from navigation. Completion includes quiet detection.

| 200×200 gesture | Baseline fps / p95 ms / longest task ms | Candidate fps / p95 ms / longest task ms |
|---|---:|---:|
| Pan at Skeleton | 59.67 / 16.8 / 0 | 59.34 / 16.7 / 0 |
| Zoom into detail | 23.30 / 150.1 / 451 | 30.49 / 83.2 / 412 |
| Pan at detail | 34.62 / 50.0 / 85 | 48.88 / 33.4 / 56 |
| Zoom to Skeleton | 24.67 / 150.1 / 380 | 28.49 / 100.1 / 246 |

Both runs verified 0 → **65** visible Crossing paths → 0. Wheel delivery is
back-pressured, so event counts and pan endpoints differ and remain in JSON;
zoom's total delta is fixed. Frame/long-task failures remain even where mean fps
passes. Five duplicate rAF timestamps were observed in baseline, one in candidate.

**Memory plateau passed on both:** post-warmup JS used-heap range **75,776 /
59,076 bytes**, slope **14,796.69 / 11,497.49 bytes per cycle**. Wasm capacity
remained **393,609,216 / 370,999,296 bytes** (zero tail growth/slope). These are
retained JS and linear-memory capacity measurements, not live Rust memory or RSS.
RSS remains unavailable. Nine cycles are bounded retention evidence, not proof
of leak freedom. All 36 churn moves plus nine Undo/Redo pairs per build changed
geometry; candidate churn moves had a 989 ms maximum first-ready and 474 ms
maximum task, so passing memory does not imply responsive churn.

### Bottlenecks to hand back to main

The measured long-task windows point to large adoption, Free graph editing,
detail transitions and synchronous preview preparation. Candidate initial adoption
still has an **856 ms** task (churn adoption reaches **1091 ms**), movement **426 ms**,
zoom-in **412 ms**, and small Print opening **488 ms**. Large Print settings still
reach **199 ms despite deferred previews**. Inspect the corresponding production
paths in `ui/ctl.rs`, `core/free_session.rs`, `ui/canvas.rs`, `ui/export.rs` and
`ui/print.rs`. These are investigation entry points, **not profiler-proven internal
attribution**: the Long Tasks API identifies blocked windows, not Rust stacks.

Harness fixes demonstrated by actual runs: wait for visible discard confirmation;
start Export settings with Transparent (Style and initial Colour were both white);
use rAF timestamps and count duplicate presentation ticks without inflating fps;
checkpoint interrupted runs as invalid. No acceptance limits were relaxed.

Exact reproduction (run sequentially; each is expected to exit 1 on budgets):

```sh
export CHROME=/nix/store/cfxpl6qy25sgq5sa7shj4dbdsxwwp286-chromium-156.0.8078.73/bin/chromium
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-workflows.ts /tmp/opencode/knot-reuse-final-public8f1e --label main-8f1e --cpu 4 --runs 3 --strict --json /tmp/opencode/workflows-main-complete.json
/usr/local/bin/bun apps/knotwork-app/tests/e2e/perf-workflows.ts /tmp/opencode/perf-next-candidate-public --label candidate-9723f --cpu 4 --runs 3 --strict --json /tmp/opencode/workflows-candidate-complete.json
/usr/local/bin/bun test apps/knotwork-app/tests/e2e/perf-workflows.test.ts
```
