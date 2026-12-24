# knotwork-format

Persistence for [Knotwork](https://github.com/sagikazarmark/knotwork), an open-source
toolkit for designing, rendering, analysing and fabricating Celtic knotwork. The
**Document** — one **Design** plus its **Style**, View and Fabrication settings — is
saved as versioned, human-readable `.knot` JSON with a deterministic writer, a
JSON Schema and a migration registry. The crate also derives the **Compact code**
(a short, checksummed, lossy text form of a Grid Design for links and QR codes), embeds the Document in the SVG and PNG files Knotwork exports so
they reopen as editable Designs, reads and writes **Preset** files, and imports
Designs from other tools with an honest report of what was lost. No file I/O:
everything takes and returns bytes.

## Place in the pipeline

```text
Source ──▶ Scaffold ──▶ Knot ──▶ Scene ──▶ Artifact
└─ Design ─┘                                  │
     ▲   knotwork-format: .knot Document ◀────────┘ (embedded in SVG/PNG)
```

`parse` runs bytes → sniff → limits → migrate → DTO → Document; `write` runs
Document → DTO (sorted) → JSON value → canonical emitter. The DTOs in `dto` are the
file contract; a private conversion layer is the only place they meet
`knotwork_core::Design` and `knotwork_geom::Style`.

## Quick start

```rust
use knotwork_core::{Design, GridSource};
use knotwork_format::{compact, parse, write, Document, Layout};
use knotwork_geom::Style;

let doc = Document::new(Design::grid(GridSource::new(2, 3)), Style::default());

// Deterministic, diff-friendly bytes; parse(write(d)) == d and write is idempotent.
let bytes = write(&doc, Layout::Pretty).unwrap();
let parsed = parse(&bytes).unwrap();
assert_eq!(parsed.document, doc);
assert!(parsed.notices.is_empty());
assert_eq!(write(&parsed.document, Layout::Pretty).unwrap(), bytes);

// The Compact code and its share link.
let code = compact::encode(&doc.design.compact_model().unwrap()).unwrap();
assert_eq!(code, "K10203000093");
assert_eq!(compact::url(&code, compact::DEFAULT_SHARE_BASE), "https://studio.knotwork.cc/#k=K10203000093");
let model = compact::decode("k1-0203-0000-93").unwrap(); // case and hyphens are forgiven
assert_eq!(Design::from_compact(&model).unwrap(), doc.design);
```

Embedding a Document in an SVG (feature `embed`, on by default) and getting it
back, with a check that the drawing was not edited since:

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

The `.knot` file shape, units, Breaks, Masks, Free graphs, Terminations, Style,
the unknown-field policy, versioning, the Compact code layout, the embedding
carriers and Preset files are documented in the
[format reference](https://github.com/sagikazarmark/knotwork/blob/main/docs/reference/format.md);
the generated JSON Schema is
[`docs/reference/knot-1.schema.json`](https://github.com/sagikazarmark/knotwork/blob/main/docs/reference/knot-1.schema.json)
(`schema::schema()` with feature `schemars`, or `knotwork schema document`).

## Features

| feature | default | what |
|---|---|---|
| `std` | yes | standard library; without it the crate is `no_std + alloc` |
| `embed` | yes | `embed`: payloads in SVG (`<metadata>` + comment) and PNG (`tEXt`) |
| `import` | yes | `import` / `export`: celtic-knot-maker links, ASCII maps, TikZ `celtic` (both ways), font-tile text (KNOTS Zoo, ClanBadge), Knotter files |
| `archive` | yes | `pack::archive`: `.knotpack` files — a deterministic ZIP writer and a defensive reader (zip-slip, symlinks, bombs refused); the `content_sha256` seal itself is always available |
| `schemars` | no | `schema`: JSON Schema (schemars 1.x, draft 2020-12) and a built-in validator; implies `std` |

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

```text
cargo run -p knotwork-format --example gen_fixtures
```

`tests/fixtures.rs` checks every fixture bytewise (Pretty and Canonical), its
Compact code, its S1 summary and the schema; `docs/spec/fixtures/0.9.0/` holds the
synthetic migration fixture.

## Specification

[`docs/spec/05-format.md`](https://github.com/sagikazarmark/knotwork/blob/main/docs/spec/05-format.md);
terms from [`CONTEXT.md`](https://github.com/sagikazarmark/knotwork/blob/main/CONTEXT.md).

## License

MIT OR Apache-2.0
