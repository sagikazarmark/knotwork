# Full-detail prepared DisplayItem reuse

Baseline: `a0d4a1b`. Native Linux release builds, `CARGO_PROFILE_RELEASE_DEBUG=0`
and `CARGO_BUILD_JOBS=1`; four available CPUs. No browser or web build. These
native times do not establish the CPU-throttled browser's 500 ms goal.

## Implementation

- `DisplayItem.path: Arc<DisplayPath>` retains final formatted geometry across
  complete lists. Deref/DerefMut preserve `item.d` as a String and detach on
  mutation. Existing reads, String methods and assignment remain supported;
  struct literals now construct `path: DisplayPath::from(d).into()`. Moving
  `d` out of an item requires an explicit clone. This is a public constructor
  API change, with the repository's render/fabrication constructors adapted.
- `HitShape` paths are `Arc<BezPath>`. Prepared body hit geometry is translated
  once. Hits retain fresh targets and current stroke widths.
- Prepared paths emit directly, bypassing Pending path/string copies and the
  formatting queue. Bounds are still eagerly inflated for the current paint.
- Physical positions plus traversal direction select cache candidates. Exact
  input path bits, extension values and origin still authorize reuse. Two
  directions avoid evicting each other when Strand merges reverse traversal.
- The per-list hoister retains at most 32 resolved paints and their formatted
  attributes, avoiding repeated allocation for interleaved Strand colours.

The metadata vector is still eagerly built in draw order. It is not a persistent
vector or a lazy list: every DisplayItem, paint, ID, group, hit target, warning,
and bound is complete before publication. Existing ScreenDetail requirements and
Idle/full-completion semantics are unchanged. No derive, ColourSlots, history,
or geometry implementation changes were needed for this optimization.

## Allocation-first probe

An external native harness at `/tmp/opencode/detail-probe` wraps System's
allocator, recording requested allocation/reallocation bytes, calls, live bytes
and peak live bytes. It measures each renderer work-label step, compares every
complete main list with reuse disabled, then builds all app lists. Setup and
finish are included; equality/SVG work is outside timed spans. Reallocation
counts the entire new request, not merely the capacity increase. Instrumentation
adds overhead. Its standalone lock resolved a few newer transitive dependencies;
baseline and candidate used the same probe dependency set.

Sequence: cold Plait, Pivot (100,99) Horizontal/Vertical/None, then six distinct
Horizontal Breaks at x=104,108,...124, y=99. Repeated/distinct rows are medians
of three/six edits, respectively. Measurements are single-run observations,
not statistical confidence bounds.

| Grid | Main-list workload | Baseline ms | Candidate ms |
|---|---|---:|---:|
| 200×200 | cold | 288.44 | 229.42 |
| 200×200 | repeated | 190.17 | 142.32 |
| 200×200 | distinct | 194.12 | 148.77 |
| 199×200 | cold | 231.21 | 194.03 |
| 199×200 | repeated | 235.01 | 145.88 |
| 199×200 | distinct | 248.00 | 160.12 |

Representative warm 200×200 main-list allocation: **144.91 → 98.00 MiB**, and
**1,205,706 → 332,217 allocation calls**. All app lists: **179.17 → 132.21 MiB**.
At the last distinct 199×200 edit: **204.08 → 100.61 MiB**, and
**1,289,866 → 317,170 calls**. All app lists: **154.19 → 134.46 MiB**.

For 200×200 edit 1, renderer phases (baseline → candidate ms):

| Phase | Before | After |
|---|---:|---:|
| setup/index | 2.26 | 2.30 |
| Painted endpoints | 15.50 | 14.57 |
| Painted extension/cache validation | 75.47 | 71.39 |
| halo emission | 25.59 | 14.39 |
| redraw emission | 67.89 | 34.10 |
| other formatting | 2.90 | 2.69 |
| finish | 0.51 | 0.47 |

The probe also measured native upstream work. Representative candidate 200×200
edit 1: Knot phase 11.35 ms / 55.03 MiB requested, layout phase 263.73 ms /
615.43 MiB requested, acceptance 0.91 ms, all-list preparation 154.97 ms. Layout
still dominates upstream allocation. Scaffold work inside the stepped job is
included in the phase label active at that step; these are not independent
Scaffold timings.

### Counters and retention

- 200×200 cold: 0 hits / 79,600 misses. Repeated edits: 79,597/2,
  79,201/398, 79,598/2. Distinct edits retain two misses each in this sequence.
- 199×200 cold: 0/79,201. First direction-changing edit: 19,898/59,302.
  Subsequent repeated edits: 79,198/2 and 79,199/2. Six distinct edits:
  79,198/2 down to 79,193/2; baseline had 58,506 down to 54,526 misses.
- Cache estimate after this sequence: 200×200 **60.23 → 66.28 MiB**;
  199×200 **59.94 → 115.20 MiB**. The alternate central-Pivot sequence in the
  repository example reaches **131.14 MiB**, retaining 158,203 entries.
- Record cap increases **64 → 128 MiB**; table upper bound approximately
  **5.5 → 14.5 MiB**. At most 262,144 entries, two directional candidates per
  encountered physical position. Capacity limits can reduce coverage; exact
  checks preserve correctness. Shared geometry pinned by older live lists is
  additional to the cache's own cap.
- Probe live heap after Trash: 200×200 **280.62 → 266.99 MiB**;
  199×200 **283.07 → 319.17 MiB**. Process peak through both workloads:
  **625.29 → 638.04 MiB**. These include oracle/builder overlap, so are not app
  RSS measurements. The 199×200 increase buys retention of reversed traversal.

An experiment retaining exact neighbouring extension-budget dependency paths
was removed: its small warm-time benefit did not justify cold work and an
additional ~43 MiB for the 199×200 sequence.

## Uninstrumented app example

```
CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_BUILD_JOBS=1 cargo run --release \
  -p knotwork-app --no-default-features --example perf -- --renderer-reuse --distinct
CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_BUILD_JOBS=1 cargo run --release \
  -p knotwork-app --no-default-features --example perf -- --derive-render-reuse
```

Candidate complete main-list medians across nine edits: 200×200 **146.62 ms**
(uncached 209.35); 199×200 **181.33 ms** (uncached 237.34). The complete
synchronous app chain's three repeated-edit medians were **432.25 ms** and
**451.37 ms**; baseline observations were **470.03 ms** and **528.56 ms**.
Cold candidate full derivations were **703.12 ms** and **629.60 ms**. Concurrent
history/UI work is present in final app-chain timings, so isolated renderer
measurements are the attribution evidence. The full derivation timing excludes
subsequent sliced Trash disposal and browser mounting.

## Verification

- Renderer all-feature suite and fabrication all-feature suite passed.
- Renderer all-target clippy with `-D warnings`, plus no-default-feature check,
  passed.
- Storage-sharing/COW tests prove Arc pointer reuse and independent mutation.
- Direction-cache test compares full semantic DisplayList and SVG bytes across
  24 edits including reversions.
- Explicit large native oracle compares complete cached Painted-detail lists
  against independently laid out Full geometry for 200×200 and 199×200, five
  cold/distinct states each; all pass. Run with:
  `cargo test --release -p knotwork-render --all-features --test shared_paths -- --include-ignored`.
- App screen_detail, rendering_correctness, and canvas_incremental tests passed.
- Broad app library run: 344 passed, six ignored, one concurrent pivot-dot
  rounded-bounds failure. Broad integration compilation also encountered the
  concurrent SSR fixture's missing `lifecycle` module. The UI agent owns those
  blocks. The UI agent subsequently corrected the pivot-dot tolerance and its
  targeted rerun passed. Native library tests require `--features tokio/rt`.

Review against the requested scope found no stale metadata or lazy completion
path. Public construction changes and higher retained-cache ceiling are the
explicit tradeoffs. Further reducing the eager metadata vector or extension
validation cost remains separate work.
