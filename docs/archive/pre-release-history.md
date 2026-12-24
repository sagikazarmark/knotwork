# Pre-release engineering history

These are historical notes, including earlier plans and superseded behaviour.
See the [changelog](../../CHANGELOG.md) for the first public release candidate.
References here to seven languages describe translation files. Only English
is reviewed and available in the editor and its worksheet picker. The CLI
also accepts draft worksheets. Dedicated Classroom mode was subsequently removed.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
All crates of the workspace share one version. The `.knot` Document has its own
`format_version` (currently 1.6.0; Grid and Free Documents are still written as
1.0.0), versioned independently of the crates.

## Before the first public release

### Removed

- Dedicated Classroom mode, its URL/desktop launch options, teacher and hand-in
  controls, and session-scoped storage adapters. Lessons and exercises remain
  in Learn; construction playback, Explain, worksheets, Templates and Pattern
  packs remain part of Studio. Shared lesson locks and reveal presentation now
  live in `core/learning.rs`, without an application-wide Classroom flag.

### Added

- Restored the approved New Document prototype's visual hierarchy in Studio:
  illustrated Home entry cards, inspiration beside Recent Documents, Source
  descriptions, paired dimensions, inset previews, and an integrated modal
  footer with an explicit return destination. The chooser fills narrow screens.
- **Home and unified New Document.** Studio starts without an active Document.
  New offers Grid, Free graph, Polar, Lattice, Wrapped and Border creation,
  plus one searchable catalogue of built-in and installed pack Templates.
  Modal actions stay inside its footer; cancellation preserves the current
  Document and Undo history. Pack import is available within the chooser;
  lessons, exercises and corpus have a separate Learn destination. Recovery
  remains available without interrupting an explicit open. Seven UI languages.
- **Help ▸ About.** The `/help` page gains an About section: the version,
  the code licence (MIT or Apache-2.0, bundled content CC0, your outputs
  yours) and the bundled typeface — Atkinson Hyperlegible Next, its source
  and hash, and its full SIL OFL 1.1 notice behind a disclosure. The OFL asks
  that the copyright line and licence text travel with every copy of the
  font bytes (§2); the app ships them in the worksheet module, so this is
  the app's side of that, as `knotwork licences` is the CLI's. Seven languages.
  The worksheet module's size with the font is measured and recorded in
  `docs/archive/verification/web-release.md`: +171 KB raw / +83 KB gzip on that lazily loaded
  module alone; initial load and the Print module unchanged; within every
  budget, so the variable file stays. Filed for later: the dyslexia preset's
  own web-font copy with its preload (#1) and `about.toml` / cargo-about in
  CI (#2).
- **Worksheets set their text in a real typeface (ADR 0010, 0011).** The
  worksheet PDF — pupil pages and answer key, every level and language — sets
  its text as PDF text in an embedded, subsetted **Atkinson Hyperlegible
  Next** (OFL-1.1; the 2020 Atkinson Hyperlegible lacks the Welsh `ŵ ŷ`), so
  the text can be selected, searched, copied and read aloud, and every
  character of the seven languages prints (`ß ç œ ¿ ¡ ő ű ŵ ŷ`, which the
  stroke font never had). The new `knotwork-fonts` crate vendors the one pinned
  file (google/fonts `95f4904f`, SHA-256 asserted by a test) with its licence
  notice (`knotwork_fonts::OFL`), its character coverage (`uncovered`) and the
  fallback list (`FALLBACK = ['≡']`); `knotwork-fab` ships no font: a
  `Typeface` setting (`Stroke`, today's bytes; `Embedded(EmbeddedFont)`)
  reaches `WorksheetSpec`, metrics reach the `no_std` page layout through a
  `TextMetrics` trait object (`EmbeddedFont::parse` builds it with `skrifa`
  under `pdf`), and the PDF writer sets each run glyph by glyph through
  krilla's `draw_glyphs` — the second language in the face's Light weight,
  the Dyslexia preset with letter +0.05 em and word +0.12 em, `/Lang` from
  `WorksheetText::lang`, Strand numbers on the answer key still stroke
  glyphs (part of the drawing), a character the face lacks (`≡`) a stroke
  glyph at the same cap height, a character neither face has the Warning
  `fab-warn-glyph-missing`, a worksheet written with `Typeface::Stroke` the
  Note `fab-note-stroke-text`. The CLI's `knotwork worksheet` and the app's
  Worksheet dialog supply the font (`include_bytes!`: no fetch, no request
  after load); `knotwork licences` prints the notices (the OFL asks that they
  travel with every copy of the bytes; `OFL-1.1` is on the `deny.toml`
  allow list for `knotwork-fonts` alone, ADR 0008 amended). Three coverage
  tests keep the typeface honest: knotwork-fab's English, the CLI's seven
  drafts, and every pattern and variant of the worksheet, caption, count,
  status and fact messages in the app's seven locales. The parity fact
  prints its spelled-out `-sr` variant (`fact-parity-holds-sr`: "holds" /
  "fails" in each language), so no `✓`/`✗` reaches a PDF — and the stroke
  font gains both glyphs for the Print caption. Every cutter output, SVG and
  raster, and the pages the app previews as drawings (Print, Transfer sheet,
  dot grid) keep the stroke font. Still to follow (tickets): the chart key
  pages and the box wrap, the UI's own web-font copy with its preload, Help
  ▸ About, `about.toml`, the worksheet chunk's measured size, the tagging
  ADR. 03 §7, 07 §11, 08 §5.5/§7, 09 §5, 10 §Status amended.
- **The Ornament ring: a knot in a circle.** `Style.ornament:
  Option<Ornament::Ring(Ring { radius, width, colour })>` (02 §6.15a) draws a
  plain circular band around the finished drawing — the circle of carved
  roundels, pendants and the "knot in a circle" emblem. It is Style, not
  Source: it crosses nothing, so the Scaffold, Knot, Strands, Crossings,
  Regions and Validity are unchanged (an interlaced ring is a Strand; see the
  `triquetra-ring` Template). Centred on the drawing's bounds after every
  Strand, glyph and deformation; `radius` is the inner edge in mm, cells or
  Widths, `None` fits the drawing (circumradius plus half the band), and a
  given radius is never less than the circumradius; `width` defaults to one
  Width; `colour` to the outermost kerb's. One `Role::Ornament` item (an
  annulus of two circles) on the Strands layer, no provenance; it grows the
  Scene's bounds. Render: one group `ornament-1` (`GroupKind::Ornament`,
  `Labels::ornament`) after the glyphs — kerbs along both edges, the band
  filled even-odd — in Finished and X-ray, a thin outline in Skeleton, nothing
  in the Construction sheet. Fab: never in a stencil (Cut stencil, or a Laser
  with a Frame — a closed band would drop its centre as an Island; layout emits
  none there, `prepare` skips it with Windows); a plain Laser engraves it with
  the ribbon bodies and cuts it with them; a Plotter pen draws its two edges
  after the Strands, a knife cuts it with the outlines. **Format 1.6**:
  `style.ornament: { "kind": "ring", "radius"?, "width"?, "colour"? }`, a bare
  `{ "kind": "ring" }` the default ring; unknown kinds kept verbatim;
  `style_version` 1.6.0 with one, `FORMAT_VERSION_SUPPORTED` 1.6.0,
  `FORMAT_VERSION_1_5` named (a slid Grid stamps it); schemas and
  `docs/reference/format.md` §4.5 regenerated. App: **Ring around** in the
  Style panel's Width-and-shape fieldset — Off / Fine (½ Width) / Ribbon width
  / Bold (1½), fitted; a loaded ring the presets do not name shows as Custom
  and is kept (`RingChoice`, `StyleEdit::Ring`, one undo entry; seven
  languages). Glossary entry **Ornament**. Tests: `knotwork-geom/tests/ornament.rs`
  (centred on the drawing, clears its circumcircle, grows the bounds, honours
  radius / width / Purpose, every Source kind, stencils have none; the Strands'
  items are byte-identical with and without), `knotwork-render/tests/ornament.rs`
  (grouping and order per view, fill rule, own colour), the laser and plotter
  tests, `knotwork-format/tests/art.rs` (round trip, stamp, unknown kind,
  validation, schema), the Style proptest, `apply_edit`.
- **Five Templates** (`apps/knotwork-app/templates/`, CC0; `gen_templates`),
  with a new filter kind **Emblem** for the four-fold symbols: **Shield knot**
  — a Free-graph star (a centre and four leaves on the diagonals): one Strand,
  four Crossings, straight bars in a tic-tac-toe and a round lobe at each
  corner — the Bowen knot / St John's Arms; the same Knot is a 3×3 Grid with
  its corner cells masked; **Four hooks** — a 4×4 Grid with Breaks along the
  four Pivots round the centre Dot and across the four beside the corners
  (found by rendering every pair of Rot4 Break orbits of the 4×4 and matching
  the reference's piece structure): four round hooks about a cross-shaped
  hole, four diagonal bars, eight lobes in pairs, two Strands, sixteen
  Crossings; **Triquetra in a ring**
  — a seven-vertex Free graph (centre, three lobe pockets, three lobe tips)
  that is the Tait graph of a triquetra interlaced with a ring Strand through its
  lobes: two Strands, nine Crossings, alternating, drawn in arcs;
  **Solomon's knot, rounded** — the 2×2 Plait in Biarc with Round turns, turn
  offset 0.15 and Width 0.25 cell: the round-lobed, small-centred Solomon's
  knot of Roman mosaics; **Roundel** — the 3×3 interlaced rings inside an
  Ornament ring. Template Styles now come from `templates::build_style`. A
  heart was tried and dropped: its 8-crossing Tait graph (a triangle with two
  inner vertices) builds and is alternating, but the Free graph's
  midpoint-and-45° routing contorts the inner trefoil, and its point needs the
  per-vertex Cusp the format stores and geom does not yet draw.

- **Crossing slide on Grids: the carved Solomon's-knot proportion.** `Style.slide`
  (`crossing_slide`, in the format since 1.0 but honoured by Free graphs
  only) now moves a Grid's crossings along their **cell edges** — the
  fraction of the way from the edge's even-parity corner Dot to the odd
  one, ½ being the Pivot (02 §6.1). Below ½ the holes round the even Dots
  shrink and the lobes grow: a 2×2 at 0.3 has the small central diamond and
  full lobes of the carved and mosaic originals at an unchanged Width, which
  no Width, Gap or turn-offset setting could give; above ½ the reverse. The
  Wall and corner anchors follow the slid crossings (02 §6.2 item 5a): the
  biarc junction between two crossings, the single-arc position next to one,
  with the Style's turn offset kept as a bias so nothing moves at ½ and the
  two Strands at a Wall keep their spacing; the `GapOverlap` limit shrinks
  with the crossings' distance; run-offs stay on their Pivots. Style panel:
  "Crossing slide", a slider 0.2–0.8 with a tick at ½ on a Grid (0.05–0.95
  on a Free graph, hidden elsewhere), one undo entry, seven languages. On
  larger Grids the rule gives a chequerboard of small and large holes — meant
  for motifs, and the hint says so. Existing Documents are unchanged (½).
- **Dense weaves: a preset, honest hints and a readout.** The bundled Style
  preset `knot.dense` (Width 0.5 cell, Gap 0.1 W, outline 0.1 W, turn
  offset 0.3) gives the close weave of a Bain plait in one click. The Style
  panel's geometry hints now state the two real limits on a Grid, in cells,
  with the number to aim for: `GapOverlap` when half the Width + Gap +
  outline passes `cell/(2√2)` — half the distance between crossings; the
  earlier `width + gap > cell/2` fired on clean settings and missed the Wall
  case — and the new `WallOverlap` when Width + outlines pass the
  `2 × turn offset` between the two Strands at a Wall ("raise the turn
  offset above 0.29"). Under the Width slider: "0.41 cell between parallel
  runs" (`cell/√2 − Width`), the empty space a Grid's Width actually
  controls. Seven languages; 02 §6.8 and 07 §5.7 notes. Width 0.55–0.6 still
  notches the turn-backs — geometry, left for later.
- **Biarc Curve family** (02 §6.4a; format 1.5). `CurveFamily::Biarc { meta_offset }`:
  circular arcs through the Tangent Bézier family's anchors — a line where
  the tangents run along the chord, one arc where one fits both tangents
  (every symmetric span), the equal-length biarc otherwise — and a Pointed
  Cusp drawn as a pointed arch whose arms continue the neighbouring arcs to
  the apex: the vesica lobes of a triquetra and the sweeping corners of a
  Solomon's knot, which Tangent Bézier renders as teardrops and Arc-line (a
  Grid recipe with a fixed turn radius) as a polygon with fillets. Round
  Cusps keep the span's arcs through the turn; the arch is taken only where
  it is convex (else the mitre). `meta_offset` Auto is `(1 − 1/√2)·|e|` for
  this family — the offset at which a Grid turn-back is one arc centred on the
  Dot beyond the Wall — and is its shape knob (smaller: deeper turns, bigger
  lobes). Every piece is a line or an arc (the DXF writer still fits arcs to
  the flattened edges, so it does not yet make fewer entities). Style JSON `curve_family: { "kind": "biarc", "meta_offset": "auto" }`
  stamps the Document 1.5.0 (`FORMAT_VERSION_SUPPORTED`; `FORMAT_VERSION_1_4`
  names the previous line); a 1.4 reader keeps the kind verbatim and lays out
  with the Purpose's default. The Style panel offers it as "Arcs (biarc)" in
  seven languages; the geom goldens carry the new family; schemas and
  `docs/reference/format.md` regenerated.
- **Turn offset in the Style panel** (07 §5.7). The Tangent Bézier and Biarc
  families' `meta_offset` — where the turn-back point sits along the Wall,
  the one shape knob of both: smaller reaches deeper into the Break and makes
  bigger lobes round a Free vertex, larger is shallower — as an Auto tick and
  a slider, 0.05–0.45 of the edge, under the Curve family (hidden for
  Arc-line; seven languages; one undo entry). `MetaOffset::Ratio(f64)`, a
  fraction of the edge length, joins `Auto` and `Mm`: Auto's own
  parametrisation, so it means the same on a Grid cell and a Free edge and
  scales with the Design; in Style JSON a bare number (format 1.5; `0..=0.45`,
  else invalid). Schemas and `docs/reference/format.md` regenerated.
- **Pattern-pack exchange as files** (M6-05; 05 §6.5, ADR 0007, ADR 0008).
  `knotwork-format` feature `archive` (default): `pack::archive` writes a pack
  folder as a deterministic `.knotpack` ZIP (`pack.json` first, sorted, fixed
  1980 timestamps, Deflate via `miniz_oxide`; no zip crate) and reads one
  defensively — zip-slip paths, symlinks, duplicate names, bad CRC-32s,
  ZIP64, encryption refused; 64 MiB, 4096 members and a 100× ratio cap.
  `pack::content_hash` (dependency-free SHA-256 over the canonical file list)
  seals a pack as `content_sha256`; `pack::integrity` reports verified,
  unsealed or mismatch. Manifest gains `homepage`, `min_app_version`,
  `content_sha256` (`license` read as `licence`); `validate_pack` warns on a
  missing or non-SPDX licence, ids outside the pack's namespace or in
  `knot.*`, a newer format minor and a too-old app. Preset version policy:
  `presets::reconcile` uses a Document's `presets_inline` snapshot when the
  installed preset differs and reports `Notice::PresetVersionDiffers`.
  CLI: `knotwork pack new` (scaffold, CC0 `LICENSE`), `build` (validate, seal,
  zip; refuses errors and missing licences), `info`, `install` (into
  `<presets-dir>/packs` or `--packs-dir`, shadowing report, refuses damaged or
  invalid packs), `uninstall`, `list` of installed packs; installed packs'
  Presets resolve after loose preset files; `check` follows the version
  policy. App: `/packs` page — installed packs with source, licence, counts,
  seal and shadows; enable/disable, export as `.knotpack`, remove; import
  shows the validation report before Install; Save my work as a pack; pack
  Style presets in the Style panel; strings in all seven languages. Example
  community pack `packs/examples/acme-corners`; how-to
  `docs/reference/packs.md`; e2e `tests/e2e/packs.ts`.
- **Optional server add-on `knotwork-server`** (M6-01; ADR 0007, brief FR-94).
  New workspace package `apps/knotwork-server` (binary `knotwork-server`,
  `publish = false` — built from source), never
  required by anything else. **Render API** over the knotwork-wasm `api` module,
  so the server, the bindings and the CLI agree: `POST /v1/render` (`format`
  svg/png/pdf/dxf/3mf/stl/obj, `view`, `purpose`, `profile`, `material`,
  `size`, `cell`, `dpi`, `embed`, …; SVG and PNG drawings byte-identical to
  `knotwork render`), `POST /v1/analyze` (the `knotwork analyze --json` body, with
  `pd_code` and `symmetry`), `POST /v1/validate` (`knot-report`),
  `GET /v1/compact/{code}.svg|png` (stateless previews), `GET /healthz`.
  Errors are the CLI's `knot.error/1` envelope with its codes and exit kinds.
  **Private storage**: operator-issued API tokens (`knotwork-server token new`)
  kept as SHA-256 in a tokens file; `PUT/GET/DELETE /v1/docs/{id}` and the
  caller's own listing (`GET /v1/docs` is a 404 without a valid token);
  per-owner Document and byte quotas; a `Store` trait with a filesystem
  backend (temp file + fsync + rename, `0700`/`0600`, metadata rename as the
  commit point) and an in-memory one. **Single-Document share links**:
  `POST /v1/docs/{id}/share` returns a 256-bit URL-safe token once (stored as
  its hash), optional `expires_in`, listing by id and revocation one by one
  or all; `/s/{token}` is a script-free page under a hash-pinned
  Content-Security-Policy with the drawing, *Open in Knotwork Studio*
  (`#k=<Compact code>`) and the `.knot` download (the private underlay
  dropped). **Hardening**: 16 MiB bodies, a render work budget (grid side,
  Crossings, PNG pixels; 422 `design_too_large`/`raster_too_large`), a render
  worker pool with timeouts, a token-bucket rate limit per owner or address,
  request timeouts, CORS off unless origins are listed, `noindex` and
  `no-referrer` everywhere, logs with route templates only. No gallery,
  index, browse or search route exists. Configured by flags or
  `KNOTWORK_SERVER_*` variables; graceful shutdown on SIGTERM; a distroless
  Containerfile; CI job `server` (tests with live CLI parity over every
  fixture, and a TCP smoke run).

- **Welsh, German, Spanish, French and Italian — as drafts** (M5-05; 07 §9,
  08 §9 Q4). The app ships `cy`, `de`, `es`, `fr` and `it` for every message
  (1 451 ids and 36 attributes) and the bundled pack (`packs/knotwork-default`
  declares seven languages); every new string is a **machine-assisted draft
  awaiting native review** — 08 §9 Q4's human Welsh translator and
  Welsh-medium maths reviewer have not been involved, and `hu` is now marked
  draft too. `apps/knotwork-app/locales/STATUS.md` records translator, reviewer,
  date and coverage per language; `i18n::REVIEWED` (only `en`) is kept in
  step with it by a test; the language picker shows drafts with a suffix in
  their own language (`Cymraeg (drafft)`) and Settings says so. A
  `GLOSSARY.md` per language maps the CONTEXT.md terms (gcd = `ffcm`, `ggT`,
  `mcd`, `pgcd`, `MCD`). Welsh plural selectors name all six CLDR categories
  with the numeral mutations (`2 groesiad`, `3 chroesiad`); French `one`
  covers 0; a lint requires each language's categories wherever English
  counts, and the Pivot announcement and strand-count facts are tested at 0,
  1, 2, 3, 6 and 11 in every language. Number formatting per locale (`es`
  groups from five digits, `fr` with a narrow no-break space); typed unit
  suffixes in every language. Worksheets in every language alone or paired
  with English (`cy+en`), checked against the stroke font's character set;
  `knotwork worksheet --lang cy,en` (and `de`, `es`, `fr`, `it`); classroom
  `lang=cy`.

- **Bindings: the `knotwork-wasm` npm package and the `knotwork` Python module**
  (M6-02; brief FR-103). New crate **`knotwork-wasm`**: a binding-neutral `api`
  module (plain Rust over bytes, strings and JSON) — `load` (`.knot`, SVG/PNG
  with an embedded Document, Compact code, share link; migrated), `convert`
  (pretty, canonical or TikZ), `grid` (cols × rows with Breaks at Pivots),
  `random` (byte-identical to `knotwork random`), `compact_encode`/`decode`/`url`,
  `analyze` (counts, Validity, Strands, Crossings and Regions with mm
  positions, Explain facts as `{ id, args, formula, source }`), `render_svg`
  and `render_png` in the Finished, Skeleton, Construction sheet, X-ray and
  Stencil preview Views (byte-identical to `knotwork render`), `validate`
  (`knot-report` JSON) and `export` (Print/Transfer PDF, Cut stencil, Laser,
  Plotter and CNC SVG/DXF, Solid 3MF/STL/OBJ; blocked by Validation errors
  unless `force`), `presets`, `version`; one `Error` with a kind (usage,
  validation, input, internal) and the CLI's error codes; options that reject
  unknown keys. Its wasm-bindgen exports (feature `js`) and the hand-written
  `npm/index.js` + `index.d.ts` (`init()`, camelCase options, `KnotworkError`)
  make the `knotwork-wasm` package, built by `crates/knotwork-wasm/scripts/build.sh`
  (wasm-bindgen 0.2.129 `--target web`, `wasm-opt -Oz`; 4.5 MB, 1.7 MB
  gzipped). New crate **`knotwork-py`**: the `knotwork` module (PyO3 0.30, abi3 for
  CPython ≥ 3.9, built with maturin) mirroring the API with keyword
  arguments, docstrings, `knotwork.pyi` stubs and `KnotworkError` subclasses
  (`UsageError`, `ValidationError`, `InputError`, `InternalError`) carrying
  `kind`, `code` and `details`. Tests: native Rust, `wasm-bindgen-test` in
  Node, `node --test` and a Bun/Node smoke script on the built package, a
  `tsc --strict` check of the types, pytest on 3.9 and 3.13; both check the
  seed-42 random hash and, given `KNOTWORK_BIN`, byte parity with the CLI. CI jobs
  `bindings-js` and `bindings-py`; nothing is published. `.cargo/config.toml`
  sets `PYO3_BUILD_EXTENSION_MODULE` so the workspace builds, tests and lints
  without a Python interpreter.
- **Thermal-transfer preset, layered PSD / per-layer PNG** (M5-08; 04 §6.2,
  03 §6.11 notes). `knotwork-fab`: `TransferSheetSpec::thermal: Option<ThermalSpec>`
  — black lines at any weight in mm (T01 warning below 0.3 mm or 2 px), mirror
  on by default, `ThermalMedia` (8.5 in roll with 208.6 mm printable and
  2531.5 mm pieces, Letter, A4), 300 or 203 dpi; `thermal_plan` turns a design
  that is too wide to run along the feed, splits a long one into overlapping
  pieces with registration ticks and `k/n` labels, checks the width (C05);
  `thermal_png` (feature `raster`) writes a **1-bit greyscale PNG** per piece
  with `pHYs`, `thermal_pdf` the pieces as vector pages; the bundled Profile
  **`thermal_transfer`** (PNG, alt PDF) through `export`. `knotwork-render`:
  `RgbaImage`, `to_image`/`list_to_image`/`svg_to_image`, `encode_png`,
  `encode_png_mono`; **`layered_images`** (the Finished drawing in True mode as
  named full-canvas layers — background, regions, outline, one fill per strand
  colour, shading, marks, hidden stencil-line and guides — with the
  composite), `layer_pngs`, and **`write_psd`** (8-bit RGB + alpha, PackBits
  channels over tight bounds, Pascal + `luni` names, hidden flags, the dpi as
  ResolutionInfo; read back by a minimal PSD reader in the tests and by macOS
  ImageIO).
- **Pattern fills, bevel, 3D look and mock previews** (M5-10; 03 §6.10–6.11,
  02 §5 and 04 §6.5/§6.7 notes; format **1.4**). `Style::effects`: Ribbon and
  Region patterns (hatch, cross-hatch, dots, checker as SVG `<pattern>`s in
  `<defs>` — `DisplayList::defs`, `ResolvedPaint::pattern`, `defs_svg`; never
  in fabrication output), Bevel (opaque toned bands across the Ribbon) and
  Depth (tones from the lift: darker under, lighter over), in Painted pass 1
  and 2 and in True mode; Region patterns and translucent ink force True.
  `knotwork_geom::region_fills` / `with_region_fills` give the Scene its
  `RegionFill` items, so **Region colouring now draws**. Mock previews:
  `knotwork_render::wall_preview` (the knot painted on rough plaster, deterministic
  noise), `knotwork_fab::stitched_preview` (a chart worked in cross stitch, knitting
  or beads) and `knotwork_fab::engraved_preview` (a heightmap carved in wood or cut
  in metal). `style.effects` is format 1.4 (smallest-version stamping, unknown
  pattern kinds kept).
- **Animation** (M6-04; 03 §6.8). `knotwork-render` feature `anim`: `frames()`
  (Reveal by Strand or by Crossing, Travel with markers; `ceil(duration·fps)`
  frames plus the hold; empty first frame, the static drawing last), `to_gif`
  (one global NeuQuant palette from the last frame, `round(100/fps)` cs) and
  `to_apng` (`acTL`/`fcTL`); deterministic. New dependencies `gif` 0.14 and
  `color_quant` 1.1 (MIT / MIT OR Apache-2.0).
- `knotwork render`: `--thermal` (`--thermal-media`, `--line-weight`,
  `--no-mirror`; also `--profile thermal_transfer`) writing `OUT` or
  `OUT_p01.png`, … ; `--format psd|zip` and `png --layered`; `--preview
  wall|stitched|engraved` (`--finish wood|metal`); `--format gif|apng` with
  `--anim reveal-strand|reveal-crossing|travel`, `--duration`, `--fps`,
  `--hold`, `--no-loop`, `--marker`. The app: a Style panel **Effects**
  fieldset (patterns, Bevel, 3D look), the canvas's pattern defs and Region
  fills, and Export ▸ **More outputs** (layered PSD, layer PNG zip, wall /
  cross-stitch / wood / metal previews, GIF and APNG, thermal stencil at 300
  or 203 dpi); e2e `effects.ts` and the offline PSD/GIF check.
- **Variable width, deformation, Zoomorph glyphs and shape fill** (M5-06,
  M5-07; 02 §6.15, 01 §6.13 notes, format 1.3). `knotwork-geom`:
  `Style::variable_width` — a global **taper** towards Point ends (length,
  tip, linear/smooth ease, optionally run-offs), a **swell** or pinch at
  every Crossing, and per-Strand `WidthProfile`s by fingerprint; each
  varying Strand carries a `WidthTrack` (`StrandInfo::width`) and its Ribbon
  edges, halos, under-gaps and True trims use the local Width
  (`CrossingInfo::over_width_mm`); render draws varying Strands as filled
  outlines (`knotwork_geom::variable_outline`), and Painted/True still agree
  (99.52 % pinched, 99.28 % tapered; constant styles unchanged byte for
  byte). `Style::deformation` — a Coons-patch **Envelope** (arch, bulge,
  perspective presets), an **Arc** (cone) warp that bends a straight band
  into a curved one, and a Catmull–Rom **FlowField**; the `Warp` trait
  (`LayoutBuilder::with_warp`, `warp_path`) is the hook for any other field.
  Centrelines are warped before the Ribbons with Jacobian-mapped tangents,
  so the Width stays constant; `Warning::WarpFolds`. **Zoomorph glyphs**:
  `Glyph` with a neck port, the built-in CC0 set `knot.heads.hound`,
  `.bird`, `.serpent`, `knot.tails.fish`, `knot.feet.claw`, references
  `id[;mirror][;rotate=deg]`, `fit_glyph` at the end's anchor frame (neck =
  Width, tangent-continuous, kept upright), `Role::Glyph`/`GlyphEdge` items,
  `LayoutOptions::glyphs`, `Warning::MissingGlyph`; render groups each
  glyph (`glyph-N-start|end`), stencils cut them. `knotwork-core`:
  `shape_fill(outline, spacing, FillLattice::{Square, Hex})` — a
  boundary-following, planar, all-`Cross` Free graph (resampled outline
  ring, clipped lattice, Delaunay, quads). `knotwork-format`: format **1.3**
  (`style.variable_width`, `style.deformation`, smallest-version stamping
  via `document_version`), glyph files `heads/*.json` (`knot-glyph` 1.0,
  `parse_glyph`/`write_glyph`, pack `heads` list, `PackGlyph`,
  `glyph_library`, schema `glyph`), `import::outline_from_svg`/`_json`.
  `knotwork-fab`: glyphs in cut/engrave layers, `fab-note-missing-glyph`.
  `knotwork-cli`: `knotwork glyphs list|show`, `knotwork fill --outline … --spacing …
  --lattice …`, global `--pack DIR`. `knotwork-app`: Style panel Width and
  shape presets (taper, swell/pinch, Arc/Bulge/Arch/Perspective/Wave), a
  glyph picker with Mirror for Zoomorph cuts and Border ends, pack glyphs
  in every layout, File ▸ New Shape fill from underlay.
- **Classroom mode, lessons, exercises, corpus and worksheet sets in the
  app** (M5-01, M5-02) — `knotwork-app`: the bundled Pattern pack `knot.default`
  is embedded file by file (`examples/gen_pack_embed.rs`, checked against
  `packs/knotwork-default/` by a test) and user packs are imported as one
  `.knotpack` file (the pack folder zipped; stored or Deflate) through the
  platform's file picker, validated against the loaded packs, kept in Prefs
  and shadowing earlier packs by id; pack messages join the Fluent bundles
  per language. **Classroom mode** (08 §5.10): `?classroom=1&grid=5x7
  &lock=size,breaks&predict=strands&lang=hu&flow=default-six-step&step=n
  &teacher=1` (or `/classroom?…`, the form the address bar keeps) opens a
  locked-down shell — canvas, lesson runner, Explain/Validity after the
  reveal, hand-in; no Style, Export, packs, File menu or random. Locks are
  enforced on every edit, the what-if preview is forced off, counts and
  Validity stay hidden (also in the canvas summary and announcements) until
  the pupil predicts; Reveal colours the Strands with Okabe–Ito, numbers
  them, rings the Crossings, plays the construction (statically with reduced
  motion) and shows the step's Facts with "You said …; it is …"; the hand-in
  is the Compact code in large monospace groups with Copy and a local QR
  code; teacher controls show the counts, load a pupil's code and open a
  worksheet set; everything the tab remembers is in sessionStorage. **Lesson
  runner** in the editor (Templates ▸ Lessons: Start, Resume from the stored
  Checkpoint, Reset, Copy classroom link): step list, locks, number,
  −1/0/+1 and Validity questions with tolerance, reveal kinds, Checkpoints
  through Prefs. **Exercises** (prediction or construction, hints one at a
  time, Check, Reveal with the answer Design beside the learner's), the
  **historical corpus** browser (region filter, badges, citations, image
  licence note, reconstruction notes, no images; open read-only or as a
  copy) and the packs' Templates with **Allen's elementary knots** under
  their own heading with unverified badges. **Worksheet dialog** (`/worksheet`,
  from Print and the teacher controls): level or the three-level set, Bain
  steps, pitch, A4/Letter, en/hu/both, answer key, Dyslexia preset → one PDF
  through `knotwork_fab::worksheet_set` with the text from the app's Fluent
  messages. e2e `tests/e2e/classroom.ts` (1366 × 768, CPU ×4: load →
  interactive ≈ 1.7 s; zero requests after load).

- **Pattern packs** (M5-03) — `knotwork-format`: the `pack` module reads a pack
  folder from the platform's file entries (`pack::read`), writes it back
  canonically (`pack::write`) and resolves ids across packs with later packs
  shadowing earlier ones (`pack::resolve`). `pack.json` (05 §6.5) gains
  `languages` and `lessons`, `exercises`, `corpus` and `i18n` lists (scanned
  from their folders when absent); template entries gain `id`, `title_id`,
  `description_id`, `repeat` and `unverified`; one id space per pack
  (`PackError::DuplicateId`); unknown files are listed as extras. Typed
  education data (08 §4): `LessonFlow`/`LessonStep`/`Prediction` with
  `AnswerSource::compute` through `knotwork-core` (Strand, Crossing and Region
  counts, Validity, a Break's −1/0/+1, `gcd`), `RevealKind`, `Checkpoint`
  (JSON under `lesson/{flow}`), `ExerciseTemplate` with
  `HiddenAnswer::check`, `CorpusEntry` with `Citation`, `ObjectKind` and
  `Confidence`. `validate_pack` reports messages missing in a declared
  language, Designs that do not weave, unresolved Template and corpus
  references, uncomputable answers, incomplete citations, missing licence
  notes and `exact` entries without a reviewer. Schemas `knotwork schema
  pack|lesson|exercise|corpus` (`docs/reference/knot-*-1.schema.json`).
  `knotwork-cli`: `knotwork pack validate` (exit 2 on errors), `knotwork pack list`,
  `knotwork pack thumbs` (Finished-View SVGs into `thumbs/`).
- **The default pack** `packs/knotwork-default` (`knot.default`, CC0-1.0, no
  images; M5-03, M5-04) — the six-step lesson flow (plait → gcd → Breaks →
  symmetry → single Strand → history; answers 4 × 6 → 2, gcd(5, 7) = 1,
  6 × 9 → 3, the step-3 Break −1), seven exercises after Mercat's tutorial and
  Allen's No. 6 (our own work, cited as a courtesy), five Schematic corpus
  entries with catalogue citations, image licence notes and reconstruction
  notes (Lindisfarne Gospels f. 26v, the Aberlemno roadside cross-slab, Nigg,
  Hilton of Cadboll, and a Govan panel as the Non-alternating example), and J.
  Romilly Allen's eight elementary knots as Templates `knot.allen.1`–`8`
  (Nos. 1–2 on 1½-row strips; Nos. 1, 2, 4, 5, 7, 8 marked unverified against
  the plates), with English and Hungarian messages. Generated by
  `cargo run -p knotwork-format --example gen_default_pack`. Fixtures
  `1.0.0/allen-3` (2 Strands, 30 Crossings) and `allen-6` (1 Strand, 21).
- **Symmetry classification** (M5-09) — `knotwork-core`: `classify_symmetry`
  reports the dihedral class of a Grid's Break set (`Trivial`, `MirrorH`,
  `MirrorV`, `MirrorHV`, `Rot2`, `Rot4`, `Diag`, `Full`, with the exact fixing
  elements), what each element does to the weave (exact for rotations, turned
  over for mirrors, broken when the Flips are not invariant) and the one-sided
  frieze group of a Border Unit (all seven, with the period). `knotwork analyze
  --symmetry` prints it and adds `symmetry` to `--json`.
- **CNC: outlines, stopped V-carve centrelines, V-bit depths, inlay pairs**
  (M4-04) — `knotwork-fab`: `cnc_outlines` (the True Scene's ribbon pieces joined
  per Strand piece, every boundary once), `cnc_centrelines` (each Strand's
  Centreline cut `(w/2 + g + o)/|sin φ| + stop` either side of every
  under-crossing, `stop` default `w/2`, arcs kept), `depth_table` (90°, 60°,
  30° and the chosen bit; `fits_stock`), `cnc_inlay` (female = the outline
  polygons, male mirrored and inset by the glue gap via
  `apply_offset(PencilInset)`), `cnc_layers` → `cnc_svg` / `cnc_dxf` with
  layers `OUTLINE`, `VCARVE`, `INLAY_F`, `INLAY_M` (DXF 2000 layered), and
  `export(.., Purpose::Cnc, ..)` validating on the layers (job size incl. the
  plug, `CncSpec::bed`, N01 inlay depth notes and `fab-n01-layers`). `CncSpec`
  gains `outlines`, `centrelines`, `stop_mm`, `inlay`, `bed`. `knotwork-cli`:
  `knotwork render --purpose cnc --bit --stock --stop --inlay --format svg|dxf|png`
  (no longer exit 4; `generic_cnc` by default) and `knotwork check --bit --stock`.
- **CNC heightmap PNG** (M4-05) — `knotwork-fab`: `heightmap(scene,
  &HeightmapSpec)` rasterises the ribbon footprint (Gap = background 0) with
  heights from the lifted Centrelines — under Pass at `base`, over Pass at
  `base + h` — taken per piece from its own stretch of Centreline and blended
  by distance, flat or rounded; `heightmap_png` (new feature `png`, default
  on): 16- or 8-bit greyscale with `pHYs` and a `knot:heightmap` scale text.
  Profiles `carbide_create` and `generic_cnc` accept `png`. `knotwork render
  --purpose cnc --format png --heightmap [--px-per-mm N] [--grey-bits 8|16]
  [--rounded] [--weave-height]`.
- **Engrave shading and sheet nesting** (M4-08) — `knotwork-fab`: `hatch` /
  `hatch_segments` (hatch or cross-hatch lines clipped exactly to the Region
  or ribbon polygons, one global family, boustrophedon, optional inset) via
  `LaserSpec::shading` (the Engrave layer becomes stroked lines); `nest`
  (shelf or skyline bottom-left packing of bounding boxes with spacing,
  margin, 0°/90° turns, overflow sheets and utilisation), `nest_layered`,
  `sheet_svg`. `knotwork-cli`: `--shading hatch|crosshatch --hatch-spacing
  --hatch-angle --hatch-inset` on laser renders and batches, and the new
  `knotwork nest IN… --bed … --copies N` (one file per sheet).

- **Solid Purpose: rings and pendants as manifold 3MF/STL/OBJ, Blender
  curves** (M4-01, M4-02, M4-03) — `knotwork-geom`: `lift(scene, weave_height_mm,
  LiftProfile)` (02 §6.12: `±h/2` at over/under Passes, Glassner's
  `t(x, n) = s((2x)ⁿ/2)` with `n = 3.5` or a linear ramp between Crossings;
  self-crossings by tangent; one height on both drawings of a wrapped seam),
  `lift_paths` (per sub-path, with positions) and `with_lift`; layout fills
  `Scene::lift` for `Purpose::Solid` at weave height = Width. `knotwork-fab`:
  `solid(scene, &SolidSpec)` sweeps a `CrossSection` (round, half-round, D,
  flat, rounded rectangle) along the lifted Centrelines on a `Surface::Flat` or
  `Surface::Cylinder { inner_dia_mm }`: the union is fused at every Crossing and
  meshed as a closed two-sided height field (marching squares on the
  footprint's distance field, snapped grid, walls fanned round their centre,
  0.1 µm coordinates), so it is one shell, consistently oriented and free of
  self-intersections; on a cylinder the strip maps to the angle (the seam
  closes exactly) and the height to `r = ID/2 + band + h/2 + s/2 + z` (the inner
  diameter is preserved). `Mesh` with `manifold_check` (edges, orientation,
  fans, degenerate and coincident vertices, shells, volume), `solid_issues`
  (C13 manifold/shells/ring ID/stretch/wall/wire per Strand with
  `FixAction::ThickenStrand`, C03 clearance and detail, M01 triangles, notes
  with volume, `weight_g` and overhang), `solid_curves`; feature `mesh`:
  `mesh_3mf` (stored ZIP with fixed dates, `unit="millimeter"`, metadata, the
  Document as a MustPreserve part), `mesh_stl` (binary), `mesh_obj`
  (`# units mm`) and `blender_script` (Bezier curves with a round bevel, scene
  unit scale 0.001 so 1 unit = 1 mm). Profiles `mesh_3mf`, `mesh_stl`,
  `mesh_obj`; `export` emits `Purpose::Solid` through `ExportSettings::{solid,
  mesh_meta, embedding}`; `Error::RequiresClosedStrands`. `knotwork-cli`: `knotwork
  render --purpose solid --format 3mf|stl|obj|blender [--ring ISO:54]
  [--section round|half-round|d|rect|rounded-rect] [--thickness]
  [--weave-height] [--base-band] [--mesh-resolution]` (cylinder Sources are
  resized to the ring with `ring_run_cells`; default Material `silver_925`),
  `knotwork batch --ring ISO:50-66:2` (one Solid per size, Strand count and the
  size table's inner diameter per output), `knotwork check --purpose solid`.
  Fixture `ring-iso54-6mm` (format 1.1: a 20 × 2 cylinder, Width 1.0, Gap 0.5,
  inner diameter 17.189 mm, 4 Strands); example `solid_preview` renders shaded
  PNGs of rings and pendants.
- **Knitting and bead charts, word charts, `knotwork render --purpose chart`**
  (M4-07, and the CLI of M4-06) — `knotwork-fab`: `ChartMode::Knit(Gauge)` (stitches
  and rows per 10 cm, rows scaled so cells stay square, counted from the
  bottom-right) and `ChartMode::Bead(BeadSpec)` for peyote (columns offset by
  half a bead), brick (rows offset) and loom, Delica 11/0 by default;
  `word_chart` / `parse_word_chart` (`Row 1: 3 A, 2 B, …` in working order, RS/WS
  rows for knitting). `knotwork-cli`: `knotwork render --purpose chart [--material
  aida_14] [--mode cross|knit|bead-peyote|bead-brick|bead-loom] [--gauge 22x30]
  [--bead-size 1.6x1.3] [--stitches 6,2,1] [--no-backstitch] --format
  pdf|svg|png|txt`, with the chart in the `--json` body.
- **Stitch charts** (M4-06) — `knotwork-fab`: `chart(grid, knot, &ChartSpec,
  fabric) -> ChartModel` rasterises a Grid Knot to the stitch grid (`cell_st`
  stitches per cell, ribbons `ribbon_st` wide in every row, `gap_st` cut from
  each under Pass at its Crossing) from the Knot's routes — Crossings,
  border/Mask turns and both Wall states — with one symbol per thread from 24
  greyscale-distinct shapes, nearest-DMC threads, counts and skein estimates,
  backstitch outlines along the ribbon edges, finished and cut sizes with an
  11/14/16/18-count fabric table, and page splits with one row/column of
  overlap; `chart_pdf` (key page with legend and page map, then chart pages
  with bold lines and numbers every 10 and centre arrows), `chart_svg`,
  `text_chart`, C14 checks; Profile `chart_pdf`; `export` dispatches
  `Purpose::Chart` through `ExportSettings::chart`; `Error::{MissingSetting,
  InvalidSetting}`. Fixture `chart-14ct-bookmark` (3 × 12 at 6/2/1 → 18 × 72
  stitches, 3.3 × 13.1 cm on 14-count).
- **PD code export and SageMath snippet** (M4-09) — `knotwork-core`:
  `Knot::pd_code() -> Result<PdCode, Error>` with arcs numbered along each
  component (Strand order) and every Crossing `[a, b, c, d]` from the incoming
  under arc counter-clockwise on screen; `PdCode::{sign, writhe,
  linking_number}`; crossing-free components omitted and listed; open,
  terminated, torus and crossing-free Knots are `Error::Unsupported`.
  `knotwork-format`: `export::pd_code(&pd, PdDialect::{KnotTheory, SnapPy, Raw})`
  and `export::sage_snippet(&pd)`, with a comment line for Non-alternating
  Knots and omitted components. `knotwork-cli`: `knotwork analyze --pd-code [--dialect
  knottheory|snappy|sage|raw]` (text, or `pd_code` in `--json`). Codes for the
  trefoil, Solomon's knot, 7₄ and the Borromean rings checked with SnapPy 3.3.2.

- **Pen and touch, tablet layout, underlay, copy/paste, layers, per-Strand
  colours and Polar/lattice editing in the app** (M3-09, M3-11 without Capsule
  placement, M3-12; the editor side of M3-02/03/13) — `knotwork-app`: a pointer
  recogniser (`core/pointer.rs`) with 44 px touch / 20 px pen radii, Voronoi
  hits on small touch cells, pinch-zoom and two-finger pan, long press as the
  secondary action (clear the Break or a context menu), pen hover and palm
  rejection (touches ignored while a pen is down or for 600 ms after); collapsible
  side panels, 44 px targets after the first touch, and below 1024 px a bottom
  toolbar with drawer panels. Reference-image underlay (Import underlay… through
  `import_file(UNDERLAY_FILTER)` or a dropped image, `classify` deciding) drawn as
  a `data:` `<image>` under the knot with move/scale/rotate handles, opacity,
  lock, hide and remove; stored in `editor.underlay` with the bytes only up to
  1 MiB, never exported. Copy/Cut/Paste of Breaks and Masks as a JSON fragment
  (internal clipboard across Documents plus platform text) pasted at an even
  offset; per-Strand colours in `design.overrides.strands` that follow their
  Strand across edits, orphan reporting with Drop; per-vertex Cusp overrides of
  Free graphs stored verbatim; a Layers panel (Underlay, Knot, Construction,
  Guides: visible/locked, in `editor.layers`). File ▸ New Polar or lattice…
  (annulus with half rings, disc, rosette; triangle, hexagon, tilted Grid;
  cylinder and torus), Pivot sites matching knotwork-geom's embedding for hit-testing,
  Break/Mask/Select tools and the keyboard cursor on them, `PolarRot(k)`
  symmetry, Templates *Trefoil on an annulus* and *Borromean rings*.
  `tests/e2e/touch.ts` drives it with CDP touch emulation at 1180 × 820.

- **Borders and Capsules in the app; the Terminations library on the Cut
  tool** (M3-04 UI, M3-11 Capsule placement, M3-05 UI) — `knotwork-app`:
  File ▸ New Border… (straight length, rectangle w × h, polyline or closed path
  drawn point by point on the canvas, snapped to half cells; Unit size; Corner
  style) and a Border section in the Design panel: path sizes or Redraw, the
  Unit as an inline Grid or a library Capsule (with a small inline editor:
  Pivots cycle their Break, cells toggle their Mask), Plait / Mitre / Bend /
  dedicated Corner unit (with its own editor), fit policy and tolerance,
  `fit_candidates()` listed with millimetres from `knotwork_fab::fit_to_length` at
  the Style's cell, a repeat count override, Termination kinds for an open
  path's ends; *Fit to length…* now works on Borders (the path scaled to the
  usable length, the repeat count fixed). The canvas's Break tool, keys and
  right-click write through any repeat into the Unit (or Corner unit) and every
  repeat follows. Capsules: *Make Capsule from selection* (selected cells →
  library Capsule with its Breaks and Flips, unselected cells masked, ports on
  the sides facing more of the Grid or an Open border), a library with
  thumbnails, rename (references follow) and delete, *Place* onto the host Grid
  (follows the pointer, anchor snapped to primary dots, R turns, M mirrors;
  ports joined by adjacency to the Grid's Open-border stubs or an earlier
  placement's, straight or sealed), placements moved, turned, mirrored (the
  turned-over notice and the Global flip offer) and deleted; a Border's Unit
  saved as a Capsule. New commands `Op::SetSource`, `UnitBreaks`, `UnitMasks`,
  `SetCapsuleLibrary`, `SetPlacements`, each one undo entry. The sandbox's Cut
  tool makes Point, Loop, Merge (pick two ends) or Zoomorph (glyph id stored;
  drawing is M5) Terminations; *Move Termination by one Pass* uses
  `knotwork_core::fix_termination_parity`. Also: Polar and lattice Designs resize
  after creation (Breaks and Masks that still fit are kept); the canvas context
  menu takes the keyboard focus (↑/↓, Home/End, Esc back to the canvas) and
  opens at the Pivot cursor with Shift+F10 or the Menu key; *Include underlay*
  in SVG Screen exports (beneath the knot, never in the embedded Document).
  `tests/e2e/border.ts`.

- **Borders, Capsules and the Terminations library** (M3-04, M3-05) —
  `knotwork-core`: `BorderSource` (straight, rectangle, polyline and closed paths in
  cells; a Grid or Capsule Unit; Plait, Mitre, Bend or dedicated Corner units; fit
  policy or explicit repeats; open ends turned back or terminated) built as one strip
  of Units joined port by port, `BorderLayout` with the path mapping; the frame
  theorem `2·gcd(|p − q|, n)` holds for rectangle Borders. `Capsule`,
  `CapsulePlacement` (rotate, mirror, anchor, port links straight or sealed) with an
  inline `Design::capsule_library`; mirrored placements report `reversing`. `Merge`
  Terminations join two corners crosswise (`Scaffold::walk_next_half_pass`); the
  Termination parity rule makes the Validity `NonAlternatingOpen`
  (`Knot::termination_parity`); `move_termination_by_one_pass`,
  `fix_termination_parity`. `knotwork-geom`: Border embedding, Loop ends drawn as small
  rings, Merge connectors, `Scene::ends` with Zoomorph neck anchor frames, natural
  crossing angles on stretched cells. `knotwork-format` 1.2: the `border` Source,
  `design.capsules` and `design.capsule_library`; fixtures `1.2.0/border-straight-12u`,
  `border-rect-corners`, `capsule-placed` and `1.0.0/terminations-loop-merge`.
  `knotwork-cli`: `knotwork fit` (repeat counts for a length) and Border/Capsule fields in
  `knotwork analyze`. `knotwork-render` example `borders`.
- **knotwork-app** (new, M1) — the Dioxus 0.7 editor for the web and the desktop:
  SVG canvas with pan, zoom, mm rulers, culling and three levels of detail; the
  Grid tool as a pure reducer (tap-to-cycle Breaks, drag paint with parity
  snapping, Mask paint and flood fill, marquee selection); stepped derivation with
  identity-stable Strand colours; status bar with Strand count, Validity badge,
  Explain and the what-if hover preview; Join Strands, resize, Open/Closed border;
  symmetry toggles with ghosts and the Global flip offer; undo/redo with a History
  panel; document lifecycle (new, open, save or download, autosave and recovery,
  recent files, drag-and-drop); Templates page; Share (Compact code, `#k=` link,
  QR); Random and Import dialogs; Export (Screen/Print SVG and PNG with the
  Document embedded), Style panel with presets, View switcher and Print dialog
  (true-scale PDF, tiling, dot-grid sheets with the counts caption); Fluent i18n
  in English and Hungarian with locale number formatting; keyboard Pivot cursor,
  live regions, F6 regions, high-contrast, reduced-motion and dyslexia themes;
  PWA (manifest, service worker with update consent, offline use), a strict
  Content Security Policy, route-split wasm (0.94 MB gzip main module) and a macOS
  bundle with the `.knot` file association.
- **knotwork-platform** (new, M1-02) — `DocumentStore`, `Clipboard`, `Printer`,
  `Share`, `Prefs` and `Clock` with native, web and in-memory implementations,
  atomic writes, autosave slots, recent files and QR codes; contract test suites.
- **knotwork-core** — Explain facts (strand-count theorems, crossing, Region and
  parity facts, why a Pass is over, what a Break does, Validity reasons, known
  knots: trefoil, Solomon's knot, 7₄, Borromean rings); Breaks next to masked cells
  are kept inactive instead of rejected; nine resize anchors; public
  `is_user_pivot`/`is_active_pivot`; a fast identity match for same-shape
  Scaffolds.
- **knotwork-geom** — polygon Booleans on a 1 µm grid (`i_overlay`, `no_std`); pencil
  and kerf offsets with refusal (`apply_offset`, `apply_offset_with_gap`); the
  stencil material map with two Bridges per Crossing, their neck width and span,
  and the Island graph (`material_map`, `stencil_scene`, `LayoutOptions {
  frame_margin_mm, with_islands }`); Frame, Window, Bridge and Island Scene items;
  `scene_with_items`; `to_arc_polyline` for DXF.
- **knotwork-render** — public `paint_attrs` (the canvas and the SVG writer share
  paint attributes).
- **knotwork-fab** — printable dot-grid sheets with header, check bar and counts
  caption (M1-23). Materials, Profiles and beds (M2-04): the reviewed stencil and
  laser stock, Solid and Chart Materials, LightBurn/xTool/Glowforge/Ponoko, Cricut,
  Silhouette (SVG and DXF R13), CNC and generic Profiles; graded values with
  confidence and "tested by", `merge_material`, `record_test`, pencil-offset
  calibration. The Validation engine (M2-05): `check_registry`, `validate` and the
  `export` gate with C01–C12, S03–S12, N01 checks, locations, measured values,
  limits and "enlarge, don't thin" fixes. A DXF writer (M2-07, feature `dxf`): R13
  flat and 2000 layered, mm, LINE/ARC/LWPOLYLINE only. The Cut-stencil pipeline
  (M2-01, M2-03): Frame, windows with pencil inset, registration marks with an
  asymmetry notch, cut order, simplification, cutter gates; `apply_fix` for scale
  to legal, widen Gap, add Bridge and merge Island. Two-layer overs/unders sets and
  mat tiling (M2-08). Laser and plotter export (M2-06): Cut/Score/Engrave/
  Registration layers, Baked and CAM kerf, LightBurn, Glowforge and xTool SVG and
  DXF, plotter centrelines. Tool presets for carving tools, swivel knife and
  pyrography pen with check K01 (M2-14).
- **knotwork-format** — TikZ `celtic` import and export, KNOTS Zoo and ClanBadge
  font-tile import, Knotter XML import (M1-22); typed `MaterialDto`/`ProfileDto`/
  `ToolDto` presets with schemas, the bundled `*.material.json`, `*.profile.json`
  and `*.tool.json` files, and a generated `knot-report` schema (`ReportDto`).
- **knotwork-cli** — `import --from tikz|font|knotter` (with `--keymap`), `convert
  --format tex`; `knotwork check`; `render --profile/--material/--kerf/--strict/--report`
  and `--format dxf`; `render --purpose stencil|laser|plotter` with
  `--frame-margin`, `--pencil-offset`, `--repeat`, `--registration`, `--two-layer`,
  `--mat-tiles`, `--order`, `--layers`, `--engrave`, `--score`, `--pen-width`,
  `--under-gap none|break|<mm>` and `--tool`; `--view stencil`; bundled Materials,
  Profiles and Tools in `knotwork presets`; the report JSON now carries
  `format`/`format_version`.
- Documentation: `docs/web-release.md` (build, CSP, service worker, bundle sizes),
  `docs/device-matrix.md` (supported configurations, smoke checklist, performance),
  `docs/spec/hardware-log.md`; spec errata dated "Implementation notes (M1/M2,
  2026-10-26)".
- **Polar and lattice Sources** (M3-02, M3-03, M3-13). knotwork-core: `PolarSource`
  (annulus, disc, rosette; half-integer rings as an outer hub, F&M `gcd(2p, q)`),
  `LatticeSource` (triangular, hexagonal, tilted, cylinder and torus wraps),
  `Source::check_pivot`/`user_pivots`/`break_state` so `set_break`, `set_mask`,
  `toggle_break` and symmetry work on them, `SymmetryOp::PolarRot`,
  `Knot::unrolled`, `Scaffold::genus`; annulus and triangle theorems in Explain,
  Borromean recognition on any Source. knotwork-geom: Polar, lattice and tilted
  embeddings, per-edge natural crossing angles, wrapped Sources drawn as the
  unrolled strip, `Warning::RingRatio`. knotwork-format: format **1.1.0** with the
  `polar` and `lattice` kinds (Documents are stamped with the smallest version
  that holds them, so Grid and Free files stay 1.0.0), schema, fixtures under
  `docs/spec/fixtures/1.1.0/`. knotwork-cli: `analyze` reports the new kinds and the
  annulus/triangle predictions.

### Changed

- **knotwork-app — the language follows the whole preference list.** `Clock`
  gains `locales()` (most preferred first; the browser's
  `navigator.languages`, a single locale elsewhere) and `Lang::resolve`
  negotiates it against the seven shipped languages with `fluent-langneg`
  (already in the tree through fluent-bundle): a browser set to
  `["pt-BR", "es-419", "en"]` now gets Spanish where it got English because
  the first preference does not ship. `Lang::from_tag` is the same
  negotiation with one request (`hu_HU`, case and region as before).
- **knotwork-fab — smaller heightmaps.** The heightmap PNG filters each row
  with the PNG filter that compresses it best (`None`, `Sub`, `Up`,
  `Average`, `Paeth`; the sum-of-absolute-differences heuristic) where every
  row used `None`: a 1036 × 1036 16-bit heightmap's IDAT is 25 % smaller
  (342 → 257 KB). Pixels unchanged (the test decodes every one back);
  still `no_std` and deterministic.
- **knotwork-geom** — `CellGrid::with_cell` and `within` (fixed cells, every
  segment in each cell it covers, an ordered radius sweep) replace the lift's
  own bucket index, visiting the same segments in the same order; the
  stencil's dense Frame-anchored grid stays and says why (its ring order
  decides ties symmetric stencils do produce). knotwork-fab's two `rem_euclid`s
  are one.
- **knotwork-render** — the PSD writer's output is read back in tests by an
  independent reader as well (the `psd` crate, a dev-dependency): header,
  layer records and names (Unicode included), order and composite agree.
  It had only ever been checked by our own test reader and macOS `sips`.
- **knotwork-format — SVG outlines with transforms.** The outline importer
  (`import::outline_from_svg` / `svg_outline`, the shape fill's boundary)
  applies `transform` attributes — the shape's own and those of the groups
  above it, outer first, the root's included — where before a transform on
  the shape was an `Unsupported` error and one on a group was silently
  ignored (the outline landed in the wrong place). Lengths, the `viewBox`,
  `points` and transforms parse through `svgtypes` (`no_std`, kurbo 0.13):
  `pc` is a unit now, a `%` width leaves user units as mm as before, and a
  transform that does not parse is `Invalid` with its text. Element names
  come back without prefixes from the new XML reader, so `svg:rect` reads.
- **knotwork-app** — the underlay's natural PNG/JPEG size comes from `imagesize`
  (already in the tree through resvg; checks the signature where the hand
  IHDR read did not, and walks JPEG markers including APPn/EXIF segments)
  in place of the hand-written header readers; the SVG size reader stays.
- **knotwork-format** — `schema.rs`: the note that a full JSON Schema validator
  would bring an unpermitted licence was stale (`jsonschema` is MIT, `boon`
  MIT/Apache); the built-in validator is kept for its fail-loud coverage of
  exactly what `schemars` emits, and the comment now says so.
- **Well-maintained crates in place of hand-rolled primitives** (output
  identical; every golden, fixture and fingerprint unchanged; the raw
  `knotwork-wasm` release binary grows by 1.1 KB): `knotwork_format::pack::sha256`
  is a thin facade over RustCrypto's `sha2` (`no_std`; it was a 146-line
  FIPS 180-4 implementation of our own — correct, vector-tested, but unfuzzed
  and reviewed by nobody else); the Knotter and SVG-outline importers' XML
  reader (`import::xml`, 331 lines of tolerant hand-written parsing) is
  `roxmltree` (`no_std`, fuzzed, billion-laughs limits; a DOCTYPE with an
  internal subset and the entities it declares now read; names come back
  local, so `svg:path` is `path`) copied into the same small `Element` DOM,
  the 64-deep nesting cap and iterative copy kept; knotwork-fab's CRC-32 (its
  256-entry table rebuilt on every call) is `crc32fast` behind the `mesh`
  and `png` features, `no_std` without `std`; the app's `data:` URLs use the
  `base64` crate it already depended on rather than a second encoder; and
  its share-link fragment, classroom query string and pasted-link detection
  parse with `form_urlencoded` (one WHATWG decoder for the two divergent
  `percent_decode`s — one of which rejected a `%XX` escape at the very end
  of a code — `+` as space in both, keys decoded as well as values) and the
  classroom link takes its origin from `url::Url` (an opaque origin or a
  non-URL gives a root-relative link rather than `null`), both already in
  the web tree through dioxus-router. 00 §dependencies and 05 §notes
  updated.
- **knotwork-core / knotwork-geom / knotwork-render / knotwork-fab** — the scans that grew
  with the square of a knot's size now go through indexes, with the results
  pinned to the scans they replace (first among equals, the same arithmetic;
  every golden unchanged): `knotwork_geom::CellGrid` (items on a uniform grid,
  nearest by rings of cells) behind render's recovery of ribbon-edge cut
  directions (`TrueEdgesJob::fill_cuts`, once a scan of every edge end per
  unmatched end) and the animation plan's `Track::locate` (once a scan of the
  whole flattened Centreline per Crossing and per piece — 838 → 437 ms on a
  100×100 plait); a crate-private `BoxGrid` behind the stencil's Island probes
  (a piece's holes looked up by bounds rather than each tested) and the
  Region fills' centroid lookup (738 → 176 ms at 100×100);
  `knotwork_geom::nesting_depths` (containment depth with a bounding-box test
  before any edge test) behind the stencil's and the laser's `InnerFirst` cut
  order, whose contours were each tested against every other's edges
  (`order_cut` on a 60×60 plait 2.2 s → 0.26 s); a Border's `run_point` finds
  its segment by binary search over cumulative lengths kept on the
  `BorderLayout` instead of summing from the start per strip vertex; and a
  DisplayList's PNG is parsed by `usvg` once — its pixel size is known from
  the root's `mm` width, computed as usvg computes it (`usvg_px`, pinned to
  `usvg` by a test), so the flattening tolerance and the pixels are the same
  — where it was parsed, flattened by text and parsed again.
- **Shared helpers in place of copies** — `knotwork_core::UnionFind` is public
  (the stencil's Island components and the mesh's shell count had their
  own, all path-halving with the least member as representative);
  `knotwork_core::Fnv1a` is the one FNV-1a 64 (Strand fingerprints, the Scene
  fingerprint and the app's autosave hash each spelled it out);
  `knotwork_geom::contour_contains` and `dist_to_segment` replace the stencil's
  and the laser's point-in-contour and the stencil's and the annotator's
  point-to-segment distance (the latter through `libm`, as geom's own, so it
  is the same on every target); `Rgba::hex` / `hex_rgb` replace the three
  `#rrggbb` formatters in render and format; geom's `glyph` uses `geo::left`
  and `ribbon::el_end` rather than its own, and `arcs`/`path` use kurbo's
  `PathSeg::end`.
- **knotwork-geom / knotwork-fab** — a Transfer sheet's stop-cut tick is the cut
  itself: the new `Role::GapCut` (True mode; the halo's boundary from one
  edge's cut point to the other's, two per Crossing) is what `stop_cut_ticks`
  draws, so the tick joins the visible piece's two edges exactly and follows
  the over Ribbon's edge where the Strands curve — every visible piece closes
  into an outline. Before, a 2 mm segment perpendicular to the under
  centreline stopped 0.5 mm short of each edge at the default Width and sat
  askew to the cut on curves. The `tick_mm` segment remains the fallback where
  there is no cut (a Painted Scene's centreline-only sheet; a gap that reaches
  a piece end beside a turn-back). `stop_cut_ticks` returns `BezPath`s.
- **knotwork-app** — the X-ray and the Construction sheet lay out a *True* Scene
  (`LayoutOptions::mode = Some(True)`) instead of drawing the Finished
  View's Painted Scene in True mode, so a fresh document's under-gaps in the
  X-ray are trimmed ribbons rather than butt-capped stroke ends and its
  translucent hidden passes are the exact `UnderHiddenBody` fills (the popover's
  "the under-gaps are real geometry" is now true for every document). The
  Scene's key carries the mode: switching between Finished/Skeleton and
  X-ray/Construction re-lays out with the Knot reused (the slow path on big
  Grids); switching within either group still only re-lists (07 §6.2 note).
- **knotwork-app** — a click into the canvas no longer shows the Pivot cursor's
  ring; it appears on keyboard navigation and goes when the pointer is
  pressed or focus leaves (the `:focus-visible` convention; 07 §5.1).
- **knotwork-app** — the hover highlight of a Strand ends flush at every
  under-gap (butt caps) instead of bulging into it with a half-disc, which in
  the X-ray View read as the hidden pass turning round.
- **knotwork-app** — the hover highlight and the what-if tint follow the Strand's
  *visible* centreline (its OverSegments and trimmed under pieces) instead of
  the whole centreline, so they no longer show through the under-gaps, where
  the pale blocks read as part of the hidden pass — in the X-ray View they
  competed with the translucent Ribbon and, being sized in px, moved with
  the zoom. A tint's dashes are in mm (0.6 Width), so they stay put too.
- **knotwork-geom / knotwork-render** — the X-ray View's `Translucent(a)` hidden pass
  is the hidden *Ribbon*: in True mode the new `Role::UnderHiddenBody` items
  (the exact complement of each trimmed under piece, so the translucent ends
  meet the visible cuts) filled at opacity `a`, on a Painted Scene the hidden
  centreline stroked at the Width. No outline: a translucent kerb along the
  hidden centreline's offsets ends on the centreline's normal rather than on
  the cut, which left notches against the visible kerb, and under the dashed
  edges it doubled the outline; where a Strand crosses its own colour the
  translucent body alone blends in, and the dashed edges (`Both`) show it.
- **knotwork-app** — a Free graph whose vertices lie outside the default
  200 × 140 mm artboard (the Trefoil Template, imports, fills around the
  origin) gets an artboard fitted around them, so the drawing is framed where
  it is instead of hanging off the default box's corner (07 §13 note).
- **knotwork-render** — the X-ray View's dashed hidden edges run along the kerb's
  centre line (`w/2 + o/2`), where the visible outline is, so a dashed edge
  continues the solid one.
- **knotwork-app** — dialogs put the primary action and Cancel at the right-hand
  end of their action row, Cancel in the corner; secondary outputs (Copy
  SVG, Copy PNG, Download PDF, Download preset, Reset) sit on the left.
- **knotwork-app** — the Export dialog keeps the Print and Transfer sheet
  Purposes inside itself (the Print settings, preview and issues render in
  place of the Screen panel) so the Purpose picker stays in reach; choosing
  Print or Transfer sheet no longer navigates to the Print dialog. `/print`
  still opens the Print dialog on its own.
- **knotwork-render** — the X-ray View's `Dashed` hidden passes are the hidden
  centreline *and the hidden Ribbon's two edges* as thin dashed lines in the
  kerb colour at half its width (hidden-line convention; 03 §6.3) instead of
  a stroke of the full Width in the Strand's colour, which painted dashed
  blocks across the over Ribbon and vanished where a Strand passed under
  itself. `Hidden::Both(a)` draws the translucent Ribbon with the dashed
  lines over it; the View options popover offers Dashed and Translucent as
  two checkboxes that combine (at least one stays on).
- **knotwork-geom** — the OverSegment's reach (the length of the Painted halo
  and of the True-mode trim region) is traced from the under Ribbon's actual
  edges instead of assuming straight centrelines at the crossing angle
  (02 §6.8 note). Where a Strand curves beside the over Pass — bending into
  a turn-back next to the crossing, oblique crossings on Polar and Free
  Sources — an under edge left the old halo through its end cap, which cut
  the Gap's edge with a notch or a step; it now leaves through the side, so
  the Gap's edge follows the over Ribbon. Per-side reach; still clamped to
  the over piece.
- **knotwork-geom** — `Warning::GapOverlap` when `Width + Gap + outline` exceeds
  half the cell on a Grid: the under-gap then reaches the parallel Ribbon
  half a cell away and is cut short by its halo's end (the stepped gap ends
  seen at Width 0.4–0.6 cell). The CLI prints it; the Style panel shows it as
  a hint. The Borromean rings Template ships at Width 0.2 cell for the same
  reason.
- Milestone tags (`M0` … `M6-05`) are gone from source comments, strings,
  locale files, CSS and the CLI's help text; `docs/archive/spec/10-milestones.md`
  remains the record. `CliError::not_in_build` no longer names a milestone.
- The `unknown-source-kind` fixture uses the kind `"x_lattice"` (`"lattice"` is a
  known kind since format 1.1).
- A torus of any size alternates: 01 §6.11's "Non-alternating at the seam for odd
  sides" (Q4) does not occur with the local over/under rule, and is documented as
  resolved.
- **knotwork-geom** — `LayoutBuilder::step` budgets in work units (about one per Pass,
  Crossing or piece) instead of whole Strands, and `finish` only moves data;
  **knotwork-render** — `DisplayListBuilder::step` budgets in list items: bounded
  slices for the editor and 1.4–2.2× faster one-shot paths.
- The wasm release profile uses `opt-level = "s"` rather than `"z"` (slightly
  larger, 10–20 % faster to recompute).
- **knotwork-fab** — `batch::ring_run_cells` keeps both Width and Gap in mm under
  `Keep::Gap` and `Keep::Width` (04 §6.6 "Size runs"); `check_registry` lists C13
  and M01 for `Purpose::Solid`; `default_profile(Solid)` is `mesh_3mf`.
- **knotwork-cli** — `batch --ring` on a Source that is not a cylinder exits 1
  (`ring_needs_cylinder`) instead of 4; `render --format 3mf|stl` and `--purpose
  solid` no longer exit 4 (`glb` still does).
- **knotwork-app** — *Fit to length…* moved from the Grid's Design panel to the
  Border section: it fits a Border's Units (it used to resize a Grid strip).
- **knotwork-app** — the Editor and its modal routes (`/export`, `/print`,
  `/worksheet`, `/settings`, `/classroom`) share one Router layout that keeps
  the editor shell mounted under a dialog; opening or closing a dialog no
  longer rebuilds the canvas, the panels' local state or the dialog's opener.
  In the route-split web build the shell lives in the main module instead of
  five route modules (all wasm 16.4 → 11.2 MB raw; the initial load one round
  trip fewer). **The Editor is the one page:** Settings, Templates and Packs
  are dialogs over it (they were full pages) — a changed language, text size,
  contrast or dyslexia preset is seen on the editor as it is set, *Save my
  work as a pack* is about the Design behind the dialog, and opening a
  Template is a pick over the work, not a departure from it. Help stays a
  page. `Modal` takes a `size` (`Default`, `Wide`, `Large`) in place of `wide`.

### Fixed

- **knotwork-app** — more space between dropdown text and carets; the New Document
  Template action is “Create”; close/remove controls use the shared Lucide X
  throughout, including Playback, notifications and prototypes. Modal and
  Playback close controls sit nearer the top corner.
- **knotwork-fab** — Transfer sheets with ribbon edges and stop-cut ticks now
  stroke continuous contours of the visible ribbon bodies. This retains short
  sections near tight turns and replaces undersized fallback marks with cuts
  that span the Ribbon, without internal piece seams.
- **knotwork-geom / knotwork-fab** — the `no_std` builds compile again: the Ornament
  ring's circumradius used `f64::hypot`, the Biarc junction's sweep
  `f64::rem_euclid` and the Transfer sheet's stop-cut distance `f64::sqrt`,
  all `std`-only; they go through `libm` (`hypot`, `sqrt`) and `geo::wrap_tau`
  (the same remainder) as the rest of the crates do. Every golden unchanged.
- **knotwork-app** — resizing the window below 1024 px (the tablet layout) made
  the drawing vanish: the shell grid's implicit column took the min-content
  width of the non-wrapping bottom toolbar, so the canvas grew to twice the
  viewport and the knot was centred off-screen. The column is now
  `minmax(0, 1fr)`.
- **knotwork-app** — a click on the backdrop closes a dialog (every `Modal`,
  Export and Print), as Esc and × already did.
- **knotwork-app** — scrolling a dialog and closing it while a trackpad's wheel
  momentum still ran panned the canvas (the browser re-targets the gesture's
  tail once the dialog leaves the DOM). A wheel gesture now stays with the
  overlay it began on until it ends.

## [0.1.0] - unreleased (prepared 2026-10-25)

First release: milestone M0 — the libraries and the command-line tool
(`docs/archive/spec/10-milestones.md`).

### Added

- **knotwork-core** — Grid Sources (Breaks at Pivots, Masks, open or closed border,
  half-integer rows) and Free graph Sources; the Scaffold (planar graph with a
  rotation system and the four Edge states Cross, Flip, Wall-along, Wall-across);
  medial traversal into Strands with Terminations; over/under from the chequerboard
  rule with Flips and Global flip; Regions, statistics and Validity (Alternating,
  Non-alternating, Open); incremental `KnotBuilder`; Break-toggle prediction
  without re-tracing; Symmetry orbits with the turned-over flag; Strand joining;
  seeded random generation (ChaCha8) with Antonsen–Taalman filters; stable Strand
  identity and fingerprints; the Compact-code model. `no_std + alloc`.
- **knotwork-geom** — Knot + Style + Purpose → Scene in millimetres: Tangent Bézier and
  Arc-line Curve families, Cusps (Pointed, Round, Ogee, Polygonal), Ribbons,
  Painted and True under-gap geometry with provenance, Region and
  Construction-sheet data, the default Style and Quantities with units,
  `LayoutBuilder`, Scene fingerprints.
- **knotwork-render** — DisplayList builder and SVG writer (plain and Inkscape
  flavours, stable ids, 3-decimal coordinates); Views Finished, Skeleton,
  Construction sheet and X-ray; per-Strand, per-braid, Region, single and custom
  colourings; Okabe–Ito, Tol Bright, high-contrast and grey palettes; hit testing;
  print helpers (crop and registration marks, scale bar, single-stroke text); PNG
  through `resvg` (feature `raster`).
- **knotwork-fab** — Purposes; true-scale Print and Transfer-sheet PDFs through
  `krilla` with poster tiling, crop and registration marks, numbering, a page map,
  a 100 mm scale bar, the "Print at 100 %" instruction, mirroring and stop-cut
  ticks; paper presets; the Validation report model with the C05 and T01 checks.
- **knotwork-format** — the `.knot` Document v1 (DTOs, deterministic Pretty and
  Canonical writers, unknown-field preservation, limits), the migration registry,
  JSON Schemas (feature `schemars`), Compact codes and share links, Document
  embedding in SVG and PNG with integrity and geometry checksums, Style presets
  (`knot.classic`, `knot.bold`, `knot.line_art`), celtic-knot-maker and ASCII
  importers and the ASCII exporter; the fixture corpus `docs/spec/fixtures/1.0.0`.
- **knotwork-cli** — the `knotwork` binary: `render` (SVG, PNG, PDF), `convert`, `random`,
  `analyze`, `schema`, `compact encode|decode`, `presets list|show`, `import`;
  physical, unit-mandatory sizes; `--json` envelopes; documented exit codes;
  byte-identical output across platforms.
- Documentation: crate READMEs with compiled examples, the
  [format reference](../reference/format.md) with generated JSON Schemas, the
  [CLI reference](../reference/cli.md).
- Release tooling: `dist` (cargo-dist) configuration for prebuilt `knotwork` binaries
  (Linux x86_64/aarch64, macOS x86_64/aarch64, Windows x86_64) with shell and
  PowerShell installers and SHA-256 checksums.

[Unreleased]: https://github.com/sagikazarmark/knotwork/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/sagikazarmark/knotwork/releases/tag/v0.1.0
