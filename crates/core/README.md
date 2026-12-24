# knotwork-core

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Trace the strands of a Celtic knot and predict how an edit will change the weave.**

Part of [Knotwork](https://github.com/sagikazarmark/knotwork). Use this crate
for topology, symmetry, strand joining and seeded generation. It works in model
units. Use `knotwork-geom` to lay out the result in millimetres.

## Quick start

Until the first release, clone `knotwork` beside your Rust project and add
this path dependency to your project's `Cargo.toml`:

```toml
[dependencies]
knotwork-core = { path = "../knotwork/crates/core" }
```

In `src/main.rs`, weave a 2 × 3 plait. A break turns the strands at a crossing
instead of letting them pass through it.

```rust
use knotwork_core::{Break, Design, GridSource, Pivot, Validity};

fn main() -> Result<(), knotwork_core::Error> {
    let mut design = Design::grid(GridSource::new(2, 3));
    let knot = design.weave()?;
    assert_eq!(knot.strands().len(), 1);
    assert_eq!(knot.crossings().len(), 7);
    assert_eq!(knot.validity(), &Validity::Alternating);

    // Pivots use doubled coordinates (x + y odd).
    let pivot = Pivot::new(2, 1);
    let effect = design.toggle_break(&knot, pivot, Break::Vertical)?;
    design.set_break(pivot, Break::Vertical)?;
    let after = design.weave()?;
    assert_eq!(after.strands().len() as i64, 1 + i64::from(effect.delta));
    assert_eq!(after.crossings().len(), 6);
    println!("{} crossings", after.crossings().len());
    Ok(())
}
```

Run `cargo run`. It prints `6 crossings` after checking that the new strand
count matches the prediction.

## Examples

For reproducible designs, pass the same seed to `ChaCha8Rng` on any platform:

```rust
use knotwork_core::{random, ChaCha8Rng, RandomSpec, SeedableRng};

let spec = RandomSpec::new(12, 8); // density 0.3, Break runs of 1–3, all filters on
let a = random(&spec, &mut ChaCha8Rng::seed_from_u64(42)).unwrap();
let b = random(&spec, &mut ChaCha8Rng::seed_from_u64(42)).unwrap();
assert_eq!(a, b);
```

## Documentation

- [Core specification](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/01-core.md)
- [Glossary](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md)

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `std` | ✅ | Implement `std::error::Error` for model errors |
| `serde` | | Serialize and deserialize designs and sources |

Disable default features for `no_std` with `alloc`. For the versioned `.knot`
file format, use `knotwork-format` rather than serializing a `Design` directly.

## Place in the pipeline

`Design::scaffold` builds a planar graph with a rotation system and an edge
state (`Cross`, `Flip`, `WallAlong` or `WallAcross`) on each edge.
`Knot::from_scaffold` traces the graph into strands, crossings and regions.
`Design::weave` combines both steps. For an interactive editor, `KnotBuilder`
can trace incrementally under a work budget.

The chequerboard rule alternates over and under unless a flip, a non-plain
weave or a termination breaks alternation. Inspect `Knot::validity` to check
the result. You can apply symmetric edits with `Design::apply_symmetric`,
join strands with `join_strands` and track them across edits with
`strand_identity_match`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
