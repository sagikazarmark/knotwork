# knotwork-core

The model of [Knotwork](https://github.com/sagikazarmark/knotwork), an open-source toolkit
for designing, rendering, analysing and fabricating Celtic knotwork. A **Design**
(a **Source** — a **Grid** with **Breaks** and **Masks**, or a **Free graph** — plus
per-element overrides) builds a **Scaffold**: a planar graph with a rotation system
and an Edge state (**Cross**, **Flip**, **Wall-along**, **Wall-across**) per edge.
Tracing the Scaffold yields the **Knot**: its **Strands**, **Crossings** with over/under,
**Regions**, statistics and **Validity**. The crate also predicts the effect of a Break
toggle without re-tracing, joins Strands, applies **Symmetry** and generates seeded
random Designs. It is `no_std + alloc`, deterministic, and has no geometry: there
are no millimetres here.

## Place in the pipeline

```text
Source ──▶ Scaffold ──▶ Knot ──▶ Scene ──▶ Artifact
└──────── knotwork-core ───────┘   knotwork-geom   knotwork-render / knotwork-fab
                                (Document persistence: knotwork-format)
```

`Design::scaffold` builds the Scaffold, `Knot::from_scaffold` (or `Design::weave`)
traces it; `KnotBuilder` does the same incrementally under a budget. Over/under
follows the chequerboard rule, so a Knot is **Alternating** unless a Flip, a
non-plain weave or a Termination breaks alternation — Validity is reported, never
enforced.

## Quick start

```rust
use knotwork_core::{Break, Design, GridSource, Pivot, Validity};

// A 2×3 Plait: gcd(2, 3) = 1 Strand and 2pq − p − q = 7 Crossings.
let mut design = Design::grid(GridSource::new(2, 3));
let knot = design.weave().unwrap();
assert_eq!(knot.strands().len(), 1);
assert_eq!(knot.crossings().len(), 7);
assert_eq!(knot.validity(), &Validity::Alternating);

// Pivots use doubled coordinates (x + y odd). Predict a Break, then apply it.
let pivot = Pivot::new(2, 1);
let effect = design.toggle_break(&knot, pivot, Break::Vertical).unwrap();
design.set_break(pivot, Break::Vertical).unwrap();
let after = design.weave().unwrap();
assert_eq!(after.strands().len() as i64, 1 + i64::from(effect.delta));
assert_eq!(after.crossings().len(), 6); // a Break removes its Crossing
```

Seeded generation is byte-identical on every platform (ChaCha8, ADR 0006):

```rust
use knotwork_core::{random, ChaCha8Rng, RandomSpec, SeedableRng};

let spec = RandomSpec::new(12, 8); // density 0.3, Break runs of 1–3, all filters on
let a = random(&spec, &mut ChaCha8Rng::seed_from_u64(42)).unwrap();
let b = random(&spec, &mut ChaCha8Rng::seed_from_u64(42)).unwrap();
assert_eq!(a, b);
```

Other entry points: `Design::free` with a `FreeSource` (vertices placed by hand,
edges with Edge states), `Design::apply_symmetric` and `orbits` (Symmetry),
`join_strands` (single-Strand repair), `strand_identity_match` (stable Strand
identity across edits), `Design::compact_model` (the data behind a Compact code),
`Scaffold::check_invariants`.

## Features

| feature | default | what |
|---|---|---|
| `std` | yes | `std::error::Error` impls; without it the crate is `no_std + alloc` (wasm32 friendly) |
| `serde` | no | `Serialize`/`Deserialize` on the Design and Source types (the file format itself is `knotwork-format`) |

## Specification

[`docs/spec/01-core.md`](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/01-core.md);
terms from [`CONTEXT.md`](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md).

## License

MIT OR Apache-2.0
