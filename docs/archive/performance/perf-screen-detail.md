# Explicit Painted Screen detail — native experiment, 2026-11-03

**2026-12-20 update:** the measurements below describe the original experiment.
The [web candidate](../../release-readiness.md) additionally avoids reconstructing
both sides of an interior straight piece when both offset runs are regular
and their exact arc-length intervals stay inside the checked line segments.
Curves, joins, seams and uncertain bounds take the general path. The profile
regression now requires fewer than half as many side reconstructions **and**
flatten calls as Full on the 20×20 Grid. The same full-projection oracle
passed three edits each on a 199×200 distinct walk and a 200×200 cycle,
including exact editor list equality. The physical output path still uses Full.

**Retained:** exact display/Tool/bounds parity, approximately 8–13% lower
native large full-derivation medians, and approximately 63 MiB less accounted
Scene item storage. This does **not** solve or demonstrate browser full-ready
<500 ms. No browser, web build, commit or budget change was made.

## Contract and scope

`LayoutOptions::detail: ScreenDetail` defaults to `Full`. `Painted` explicitly
requests a complete Screen representation without materialized `RibbonEdge`
items. `Scene::detail` records the representation and is preserved by cloning,
checkpoints and `scene_with_items`. Full Scene JSON omits the new field; its
existing golden JSON and fingerprints remain unchanged. Reduced JSON records
`"detail":"Painted"`. Scene only implements Serialize, not Deserialize; the
enum's Rust default is Full. No Document or Preset schema changed.

This is a deterministic function of the normal layout inputs **and explicit
options**, not viewport LOD, provisional geometry or a scheduling shortcut.
The requested representation is complete when layout finishes. The editor does
not schedule a later physical Scene for the same Painted request.

Eligibility: direct closed integer-row Grid, default effective Style and
tolerances, plain weave, no Masks, Flips/Global flip, Terminations, Capsules,
Strand overrides, frame/island request or custom warp. Breaks are supported.
Unsupported explicit requests return `UnsupportedScreenDetail`. Full callers
are unchanged. The editor selects Painted only for Finished and Skeleton;
its Scene key includes detail. Construction sheet and X-ray rederive Full True
geometry. Artifact preparation continues to request Full independently.

Only RibbonEdge omission is implemented. Centreline, OverSegment, UnderPiece,
UnderHidden, Cusp, Crossing/Strand/Region metadata, Construction, dimensions,
ends and warnings retain their exact values. Painted emitted no RibbonBody
before this change. Internal Ribbon sampling/culling and Crossing reach work
remain necessary and unchanged.

## Exact bounds and actual avoided work

Both side curves are still reconstructed. If every control point of both
nondegenerate sides is strictly inside the whole Centreline bounds inflated
by half-Width minus 1e-6 mm, their convex hull proves the omitted flattened
edges cannot expand the existing padded Centreline bounds. No Grid-pinning
assumption is used. Nonfinite coordinates fail that test.

Exceptional sides, including boundary-sensitive joins, take the old flatten /
simplify / polyline / finite-check / bounds path. Their RibbonEdge items are
discarded only after bounds processing. Crossing-free pieces likewise use
the conservative legacy computation. Bounds, including pre-editor bounds,
are checked with exact equality against a fresh Full projection.

The common path avoids edge flattening, simplification, polyline allocation,
item retention/indexing and later disposal. It does not avoid side-curve
reconstruction. A profile-counter regression proves fewer than half as many
flatten calls on 20×20, with equal side and Crossing computation counts.

## Consumer protection

- Renderer rejects reduced Scenes with non-Screen Purpose, non-Painted geometry,
  fabrication options, effects, True Finished, X-ray or Construction bands.
  Render-time alpha/Region forcing is checked through the resolved DrawMode.
  Skeleton and Construction overlays without bands remain supported.
- Animation rejects reduced Scenes. Existing physical entry points in fab
  reject with `NeedsFullScene`: central export (even `force`), Print/Transfer
  content, CNC, Laser layers/SVG, Plotter layers, stencil analysis, heightmaps
  and Solid input. Geometry stencil analysis also rejects the representation.
- Central fabrication and page validation return a blocking C08
  stroke-as-geometry report rather than treating missing physical geometry as
  valid. Existing raw path/metric helpers are not Artifact validation; K01 Tool
  checks deliberately accept reduced Scenes because their complete inputs
  (Centreline curvature, Width, Gap, bounds, Crossing presence) remain present.
- No changes to canvas culling, chunk coordinates, list offsets or bounds
  pinning. Concurrent culling work in the existing dirty tree was retained.

## Native measurements

Release, Linux native, through devenv; build jobs 1, dev/test/release debug 0,
incremental off. Timings are sequential after compilation. Paired order
alternates each sample; both results coexist for equality checks outside the
timer. Cold population is reported separately and excluded from edit medians;
first actual edit is included. Scene/List destruction is outside the timers.

`apps/knotwork-app/examples/screen_detail_perf.rs` has two paths:

1. Default: cache-disabled layout plus all editor lists, weaving outside timing.
2. `app`: DeriveJob through accepted Scene and complete Lists, including topology,
   colour matching, retained layout/render caches and publication. The Full
   reference changes only the job detail before layout, then restores the
   requested editor key before acceptance; its actual Scene remains Full.
   This is benchmark plumbing, not a production fallback or detail-policy change.

Both paths assert the entire Full Scene projected by removing only RibbonEdge
equals the reduced Scene, plus complete Lists equality.

| Workload | Edits | Full median ms | Reduced median ms | Reduction |
|---|---:|---:|---:|---:|
| Cache-disabled 199×200 distinct walk | 9 | 629.290 | 558.626 | 11.2% |
| Cache-disabled 200×200 distinct walk | 9 | 601.431 | 537.445 | 10.6% |
| App 199×200 distinct walk, run 1 | 15 | 548.285 | 499.235 | 8.9% |
| App 199×200 distinct walk, run 2 | 15 | 528.911 | 484.370 | 8.4% |
| App 200×200 distinct walk | 15 | 492.729 | 426.207 | 13.5% |
| App 199×200 corner cycle | 12 | 567.776 | 492.663 | 13.2% |
| App 20×20 distinct walk | 15 | 5.020 | 4.921 | 2.0% |

App cold Full/reduced: 199×200 **888.996/746.043** and **910.277/774.424**;
200×200 **834.328/739.660** ms. Some individual reduced samples are slower
(e.g. first long-walk edit 13: **577.185/592.387**); this is a median gain,
not a worst-case guarantee.

Cold 199×200 Scene items: **634,407 → 317,603**. Accounted item bytes:
**148,628,480 → 82,718,272**, a **65,910,208-byte (62.86 MiB)** reduction.
The accounting includes item Vec capacity and live path elements, but excludes
spare path capacity, allocator overhead, shared caches and other Scene fields;
it is not RSS, peak allocation or browser Wasm capacity. Finished DisplayItems
remain **237,605**. This remaining list work is still a major bottleneck.

Reproduce with:

```sh
devenv shell -- env CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo run --release --locked -p knotwork-app --no-default-features \
  --example screen_detail_perf -- 199 200 15 app
target/release/examples/screen_detail_perf 200 200 15 app
target/release/examples/screen_detail_perf 199 200 12 app cycle
target/release/examples/screen_detail_perf 199 200 9
```

## Verification

- Exact Full projection: small closed Grids, dense/interior Breaks, joins/splits,
  cached and uncached stepped layout with checkpoints, and every large timed pair.
- Complete DisplayList equality includes hit regions, bounds, offsets, groups,
  paint and metadata. Hover paths and all shipped Tool issues also compare exactly.
- View/style transitions, stale jobs, unsupported Purpose, alpha, effects,
  forced export and custom warp rejection covered. Existing real Undo/Redo and
  cancellation tests pass using the new editor selection.
- Full `cargo test --locked --workspace --all-features` passed, including
  doctests, physical consumers, serialization goldens and canvas culling tests.
  Initial run exposed a hit-test fixture requesting Construction bands from
  the now-reduced editor Scene; it now requests the actual band-free editing
  overlay, retaining every Pivot/Strand hit assertion.
- Strict workspace all-feature/all-target Clippy passed after correcting two
  new test initializers. Geometry no-default-features check passed.
- Final direct review caught the Laser SVG entry point's caller-supplied
  options: it now requires Full even when fabrication options were omitted.
  The focused editor/consumer tests and strict workspace Clippy passed after
  that guard. Formatting and `git diff --check` passed. Review was performed
  directly; no sub-agent tool was available in this session.
- No browser claim follows from these native numbers. Full-ready <500 ms
  remains unverified and is not solved by this experiment.
