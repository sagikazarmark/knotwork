# knotwork-format

[![Rust version](https://img.shields.io/badge/rust-1.92-blue?style=flat-square)](https://github.com/sagikazarmark/knotwork/blob/main/Cargo.toml)

**Save editable knotwork as `.knot` JSON, embed it in images or share a grid as a Compact code.**

Part of [Knotwork](https://github.com/sagikazarmark/knotwork). A `Document`
keeps the design, style, view and fabrication settings together. The library
reads and writes bytes, so you control file and network access. Compact codes
are lossy: keep the document to preserve styling and edits.

## Quick start

Until the first release, clone `knotwork` beside your Rust project and add
these path dependencies to your project's `Cargo.toml`:

```toml
[dependencies]
knotwork-core = { path = "../knotwork/crates/core" }
knotwork-format = { path = "../knotwork/crates/format" }
knotwork-geom = { path = "../knotwork/crates/geom" }
```

In `src/main.rs`, round-trip a document and encode its grid:

```rust
use knotwork_core::{Design, GridSource};
use knotwork_format::{compact, parse, write, Document, Layout};
use knotwork_geom::Style;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doc = Document::new(Design::grid(GridSource::new(2, 3)), Style::default());
    let bytes = write(&doc, Layout::Pretty)?;
    let parsed = parse(&bytes)?;
    assert_eq!(parsed.document, doc);
    assert!(parsed.notices.is_empty());
    assert_eq!(write(&parsed.document, Layout::Pretty)?, bytes);

    let grid = doc.design.compact_model().ok_or("expected a grid with whole rows")?;
    let code = compact::encode(&grid)?;
    assert_eq!(code, "K10203000093");
    println!("{}", compact::url(&code, compact::DEFAULT_SHARE_BASE));
    let model = compact::decode("k1-0203-0000-93")?;
    assert_eq!(Design::from_compact(&model).expect("valid plait"), doc.design);
    Ok(())
}
```

Run `cargo run`. It prints `https://studio.knotwork.cc/#k=K10203000093`.
Compact codes accept whole-row grids up to 64 × 64 cells. Check
`Design::compact_losses` before sharing a more complex design.

## Examples

With the default `embed` feature, insert a document into SVG and check that
the drawing still matches the embedded geometry when you read it back:

```rust
use knotwork_core::{Design, GridSource};
use knotwork_format::embed::{extract_svg, inject_svg, svg_payload, EmbedOptions, Match};
use knotwork_format::Document;
use knotwork_geom::Style;

let doc = Document::new(Design::grid(GridSource::new(2, 3)), Style::default());
let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 30\">\n<path d=\"M0 0L20 30\"/>\n</svg>\n";
let payload = svg_payload(&doc, None, svg, &EmbedOptions::default()).unwrap();
let with_doc = inject_svg(svg, &payload);
let found = extract_svg(with_doc.as_bytes()).unwrap().unwrap();
assert_eq!(found.document, doc);
assert!(found.checks.doc_ok);
assert_eq!(found.checks.geometry, Match::Same);
```

## Documentation

- [File format, Compact codes, embedding and presets](https://github.com/sagikazarmark/knotwork/blob/main/docs/reference/format.md)
- [Generated JSON Schema](https://github.com/sagikazarmark/knotwork/blob/main/docs/reference/knot-1.schema.json) (`schema::schema()` with `schemars`, or `knotwork schema document`)
- [Format specification](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/05-format.md) · [Glossary](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md)

## Feature flags

| Feature | Default | Description |
|---|:---:|---|
| `std` | ✅ | Enable standard library support in the model, geometry and parsers |
| `embed` | ✅ | Store documents in SVG metadata and comments or PNG `tEXt` chunks |
| `import` | ✅ | Exchange ASCII maps and TikZ `celtic` text; read Knotter files, SVG outlines, font tiles and celtic-knot-maker links |
| `archive` | ✅ | Read and write `.knotpack` ZIP archives with `pack::archive` |
| `schemars` | | Generate JSON Schema (draft 2020-12) and validate documents; enables `std` |

With default features disabled, `.knot` parsing, writing, migrations, Compact
codes and the `content_sha256` pack seal work with `no_std` and `alloc`.

## Place in the pipeline

`parse` checks the input and size limits, migrates older versions and converts
the file types in `dto` to a `Document`. `write` converts the document back to
file types and emits JSON in deterministic key order. Importers report what
they could not preserve.

## Unknown data

Unknown keys are kept at every object level and re-emitted after the known keys in
bytewise order; members of tagged unions with an unknown `kind` are kept verbatim
and written back in place (see `Document` and `Ext`). An unknown `kind` inside
`design` (Source, weave mode, a Termination) or any Capsule makes the Design
*unbuildable*: `Document::design()` returns `Error::Unbuildable`, while `meta` and
`style` stay editable. An unknown Style member falls back to the default for that
part with `Notice::UnknownKind`. Keys beginning `x_` are reserved for third-party
tools and will never be claimed by the format.

## Fixtures and presets

`docs/spec/fixtures/1.0.0/` and `presets/*.style.json` are generated from code:

```bash
cargo run -p knotwork-format --example gen_fixtures
```

`tests/fixtures.rs` checks every fixture bytewise (Pretty and Canonical), its
Compact code, its S1 summary and the schema; `docs/spec/fixtures/0.9.0/` holds the
synthetic migration fixture.

## Security considerations

`parse` limits input to 16 MiB. The archive reader rejects path traversal,
symlinks and oversized expansions. Checksums detect corruption or edits;
they don't establish who created a document or pack.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
