# knotwork-presets

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Convert saved presets to validated fabrication settings and back.**

[Knotwork](https://github.com/sagikazarmark/knotwork) Studio and the CLI use this crate to convert saved
material, tool and profile presets from `knotwork-format` into validated
`knotwork-fab` settings and back.

## Quick start

From a project next to a Knotwork checkout, add this to `Cargo.toml`:

```toml
[dependencies]
knotwork-presets = { path = "../knotwork/crates/presets" }
```

In `main` in `src/main.rs`, resolve the purpose stored in a document:

```rust
use knotwork_presets::{purpose_from_id, purpose_id};

let purpose = purpose_from_id("cut_stencil").expect("known purpose");
println!("{}", purpose_id(purpose));
```

Run `cargo run` to see `cut_stencil`. Unknown purpose IDs return `None`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
