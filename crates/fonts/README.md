# knotwork-fonts

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Embed Atkinson Hyperlegible Next in PDFs and check character coverage before printing.**

[Knotwork](https://github.com/sagikazarmark/knotwork) uses this typeface for
worksheets, stitch chart keys and box wraps.

## Quick start

From a project next to a Knotwork checkout, add this to `Cargo.toml`:

```toml
[dependencies]
knotwork-fonts = { path = "../knotwork/crates/fonts" }
```

In `main` in `src/main.rs`, check the label before passing the font bytes to your PDF writer:

```rust
use knotwork_fonts::{ATKINSON_HYPERLEGIBLE_NEXT, FAMILY, uncovered};

assert!(uncovered("Tidepool 80 mm").is_empty());
println!("{FAMILY}: {} bytes", ATKINSON_HYPERLEGIBLE_NEXT.len());
```

Run `cargo run` to print the family name and embedded file size.

## Font source and licence

The font is **Atkinson Hyperlegible Next** (variable `wght` 200–800), vendored
from [google/fonts](https://github.com/google/fonts) at commit
`95f4904fc8bcf26d3420fe315560c96417c6dec7`, path
`ofl/atkinsonhyperlegiblenext/`. Its SHA-256 is pinned by a test: the embedded
subset is cut from these bytes, so a different build of the file would change
every PDF.

Cargo builds use the bundled files directly.

Licence: the font is under the SIL Open Font License 1.1 — copyright
2020-2024 The Atkinson Hyperlegible Next Project Authors
(<https://github.com/googlefonts/atkinson-hyperlegible-next>), no Reserved
Font Name — see [the font licence](fonts/OFL.txt), also available as `OFL`. The code in this
crate is MIT OR Apache-2.0, as the rest of the workspace. Documents made with
the font are unrestricted (OFL §5).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
