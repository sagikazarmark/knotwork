# Developing Knotwork

The [editor](apps/studio), CLI and optional server share one
Rust pipeline. For a first project, start with the [illustrated tutorial](docs/first-knot.md).

## Development shell and checks

From the repository root, [devenv](https://devenv.sh/) provides the pinned Rust
and Studio toolchains. Start the editor with `devenv up studio:serve`. The
`studio:assets` task builds the stylesheet first, then Dioxus watches for changes.
Use the URL printed by the server (port 8080 when available).

```sh
devenv shell
just                 # list workspace recipes
just studio          # list Studio recipes, also available inside apps/studio/
just fmt clippy test # formatting, native and web lints, workspace tests
just wasm doc        # no_std and wasm32 builds, documentation and doctests
just server          # live CLI parity and HTTP smoke test on port 18080
just audit deny      # advisories, licenses, bans and sources
```

`just ci` runs the local checks, including the two-build [browser and performance
suite](docs/web-release.md#ci-two-build-verification-and-promotion). Use
`devenv -P browser shell -- just ci` for the same pinned browsers as Linux CI.
Run `devenv -P msrv shell -- just check` separately for the minimum Rust version
in `Cargo.toml`. GitHub Actions also compares `just determinism` hashes from
Linux, macOS and Windows.

## Preview the website and editor

With the [web release tools](docs/web-release.md) installed, run from the repository root:

```sh
just build-web
just preview
```

Open [the local site](http://127.0.0.1:8819/). Its editor links point to
[the local build](http://127.0.0.1:8818/) so you can test the gallery,
tutorial and downloads before deployment. Refresh the browser after editing
`site/index.html`. Rebuild the editor after changing bundled `.knot` files.

The gallery documents in `site/patterns/` are the source for both the
editor and the artwork. Use `knotwork render site/patterns/seal.knot -o site/patterns/seal.svg`
to refresh a picture. For Tidepool’s second view, use `knotwork render site/patterns/tidepool.knot --view skeleton --under-gap none -o site/patterns/skeleton.svg`.
Run `cargo test --locked -p knotwork-cli --test cli gallery_artwork` to compare
the six SVGs with new renders and recover the original editable documents.

### Fonts

Cargo builds use the files in Git. Run `just pdf-fonts` from the repository
root to restore the variable TTF and `OFL.txt` with Python 3.

Nix derivations can use the font directory directly as a build input:

```nix
pdfFonts = pkgs.callPackage ./crates/fonts { };
```

Both use the same [Google Fonts revision and SHA-256 pins](crates/fonts/google-fonts.json).
When upgrading, update the pins and the source and hash reported in
`crates/fonts/src/lib.rs`, restore the files, and run
`cargo test --locked -p knotwork-fonts`.

For web fonts and optional static subsets, install
[Fontsource](https://github.com/sagikazarmark/fontsource-rs) with
`cargo install --locked fontsource-cli`.

- `just site-fonts` restores the landing page's variable WOFF2 and `site/OFL.txt`.
  To upgrade, run `fontsource sync --update --manifest deploy/site/fontsource.toml`
  first, then `just site-fonts`. Commit the updated lockfile and site assets.
- `fontsource sync --locked --manifest crates/fonts/fontsource.toml` downloads
  the Light and Regular TTF subsets to `crates/fonts/target/fontsource/` and
  checks character coverage. These static files are not used in PDFs.

## Pipeline and crates

```text
Source ──▶ Scaffold ──▶ Knot ──▶ Scene ──▶ Artifact
(Design)   planar graph  Strands,  centrelines,  SVG, PNG, PDF
           + Edge states Crossings ribbons, gaps  + Validation report
```

| crate | what it does | spec |
|---|---|---|
| [`knotwork-core`](crates/core) | Grid, Free graph, Polar, Lattice, Wrapped and Border designs, Scaffold, Knot topology, Validity, Break-toggle prediction, Symmetry, Strand joining, seeded generation; `no_std` | [01](docs/spec/01-core.md) |
| [`knotwork-geom`](crates/geom) | Knot + Style + Purpose → Scene: Curve families, Ribbons, Cusps, Painted and True under-gaps, in mm | [02](docs/spec/02-geom.md) |
| [`knotwork-render`](crates/render) | Scene → SVG, editor display list and PNG; Views (Finished, Skeleton, Construction sheet, X-ray), colourings, palettes | [03](docs/spec/03-render.md) |
| [`knotwork-fab`](crates/fab) | Purposes, Profiles, Materials → Artifacts with a Validation report; true-scale PDF print and transfer sheets with tiling | [04](docs/spec/04-fab.md) |
| [`knotwork-format`](crates/format) | The `.knot` Document (JSON, schema, migrations), Compact codes, SVG/PNG embedding, Presets, importers | [05](docs/spec/05-format.md) |
| [`knotwork-fonts`](crates/fonts) | Embedded worksheet typeface, licence and character coverage | [ADR 0011](docs/adr/0011-pdf-typeface.md) |
| [`knotwork-presets`](crates/presets) | Validated conversions between saved presets and fabrication settings | [05](docs/spec/05-format.md) |
| [`knotwork-cli`](crates/cli) | The `knotwork` command: render, convert, random, analyze, schema, compact, presets, import | [06](docs/spec/06-platform-cli.md) |
| [`knotwork-studio`](apps/studio) | Knotwork Studio, the web and desktop editor | [07](docs/spec/07-app.md) |
| [`knotwork-server`](apps/server) | Optional, self-hosted: render API, private storage, single-Document share links — no gallery (not published) | ADR 0007, FR-94 |

The words used throughout — Design, Scaffold, Strand, Pivot, Break, Gap, Purpose,
Profile and the rest — are defined in the glossary, [`CONTEXT.md`](CONTEXT.md).

## Quick start (CLI)

```text
cargo install --locked --path crates/cli                 # from the repository root
knotwork random --seed 42 --grid 12x8 -o r.knot          # a reproducible random Grid Design
knotwork analyze r.knot                                  # 2 Strands, 167 Crossings, alternating
knotwork render r.knot -o r.svg                          # finished SVG in mm, Design embedded
knotwork render r.knot --format png --size 512px -o r.png
knotwork render r.knot --format pdf --size 600mm --tile -o poster.pdf   # true scale, tiled A4
knotwork compact encode r.knot --url                     # a share link that never reaches a server
knotwork convert r.svg back.knot                         # the SVG reopens as the Design
```

Every command takes `--json` for one machine-readable envelope on stdout and
exits with a documented code. See the [CLI reference](docs/reference/cli.md).

## Quick start (library)

Use path dependencies from a local checkout. For a project beside the `knotwork`
directory, add these entries to `Cargo.toml`:

```toml
[dependencies]
knotwork-core = { path = "../knotwork/crates/core" }
knotwork-geom = { path = "../knotwork/crates/geom" }
knotwork-render = { path = "../knotwork/crates/render" }
```

```rust
use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{layout, LayoutOptions, Purpose, Style};
use knotwork_render::{to_svg, SvgOptions, View};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A 4×4 Plait (gcd(4, 4) = 4 Strands) with one Break, in doubled coordinates.
    let mut design = Design::grid(GridSource::new(4, 4));
    design.set_break(Pivot::new(4, 3), Break::Horizontal)?;
    let knot = design.weave()?;
    println!("{} strands, {:?}", knot.strands().len(), knot.validity()); // 3 strands, Alternating

    let style = Style::default();
    let scene = layout(&knot, &design, &style, Purpose::Screen, &LayoutOptions::default())?;
    let svg = to_svg(&scene, &View::finished(), &style, &SvgOptions::default())?;
    std::fs::write("knot.svg", svg)?;
    Ok(())
}
```

Saving and sharing go through [`knotwork-format`](crates/format) (`write`,
`parse`, `compact::encode`); print-ready PDFs through [`knotwork-fab`](crates/fab)
(`print_pdf`). Each crate's README has a compiling example.

## Optional server

Nothing in Knotwork needs a server. For people who want one, [`apps/server`](apps/server)
is a small, self-hosted add-on (ADR 0007): a render API over the same crates
(an SVG from `POST /v1/render` equals `knotwork render`'s, byte for byte), private
storage of an owner's own Documents behind an operator-issued token, and
single-Document share links that expire or are revoked. It has **no public
gallery, index or browse endpoint**, keeps tokens only as hashes, logs no
content and loads no third-party assets. Not published; run it from the
repository or its Containerfile:

```text
cargo run --release -p knotwork-server                    # render API on 127.0.0.1:8080
curl --data-binary @r.knot 'http://127.0.0.1:8080/v1/render?format=png' -o r.png
```

## Documentation

- [`docs/spec/`](docs/spec/README.md) — the implementation specification (architecture, one document per crate, testing)
- [`docs/reference/format.md`](docs/reference/format.md) — the `.knot` Document, Compact code and embedding reference; [JSON Schema](docs/reference/knot-1.schema.json)
- [`docs/reference/cli.md`](docs/reference/cli.md) — every `knotwork` command, flag, exit code and JSON envelope
- [`docs/reference/packs.md`](docs/reference/packs.md) — making, licensing, sharing and installing Pattern packs (`.knotpack`); example pack [`packs/examples/acme-corners`](packs/examples/acme-corners)
- [`docs/adr/`](docs/adr) — architecture decisions; [`CONTEXT.md`](CONTEXT.md) — the glossary
- [`docs/web-release.md`](docs/web-release.md) — pinned release tools, offline PWA, notices, browser gates, tested-SHA promotion and manual desktop signing
- [`docs/device-matrix.md`](docs/device-matrix.md) — measured support, performance budgets and outstanding device checks
- [`docs/archive/`](docs/archive/README.md) — research, original requirements, milestones, design studies and earlier test results
- [`CHANGELOG.md`](CHANGELOG.md)

## Build the editor

Use `devenv shell`, or install `just` 1.59 or newer, the versions in
`apps/studio/scripts/release-tools.toml`, Python ≥ 3.11,
Node 22.19+/npm and Rust's `wasm32-unknown-unknown` target. Ubuntu 24.04 prerequisites
are in `apps/studio/scripts/linux-prerequisites.sh`.

```sh
just studio build-assets # before a plain cargo build (alias: just build-css)
just build-web       # split web build, including CSS and offline assets
just build-desktop   # unsigned local bundle on the destination OS
just studio build    # package Studio for Cloudflare without deploying
just build-site      # package the landing page for Cloudflare without deploying
just build-workers   # web build plus both Cloudflare Static Assets trees
just check-workers   # verify Studio's build output and dry-run both deployments
just studio browsers # install pinned Playwright drivers and browsers
just studio test     # Bun and Python tests; CHROME overrides the Chromium binary
```

[Deploy Studio and site](.github/workflows/deploy.yaml) posts both preview links
on same-repository, non-bot PRs. Pushes to `main` deploy to `staging.knotwork.cc`
and `studio-staging.knotwork.cc`. Stable `vX.Y.Z` tags deploy to production.
See [Cloudflare Workers](docs/web-release.md#cloudflare-workers) for local previews.

Run [Release](.github/workflows/release.yaml) from `main` to bump the shared
version, publish the CLI and its seven libraries to crates.io and create a GitHub
release. See [crate releases](docs/web-release.md#crate-releases) for initial
setup, dry runs and the production tag check.

Web CI tests two genuinely different split builds, records browser evidence and
packages the tested candidate with notices and checksums. `app-promote.yml`
accepts the exact SHA and successful main-branch CI run ID; it promotes those
bytes without rebuilding. See the [release commands](docs/web-release.md#ci-two-build-verification-and-promotion).
Signing/notarisation and real-device acceptance are manual.

See [feature status](docs/feature-status.md) for what is implemented and
[release readiness](docs/release-readiness.md) for outstanding acceptance checks.
