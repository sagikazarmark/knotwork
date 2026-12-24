# 03 — `knotwork-render`: Scene → SVG, DisplayList, raster, Views

Status: v1.0 of the detailed specification. Terms from `CONTEXT.md`; crate rules from `00-architecture.md` §2–§4; requirement IDs from `docs/archive/requirements/brief.md` (FR-23…FR-26, FR-81, TR-04, TR-11, TR-14, TR-23, TR-24); techniques and constants from `docs/archive/research/curve-and-ribbon-rendering.md` §E, `impl-grid-tools-source.md` §1.7/§2.8/§6.4, `impl-graph-tools-source.md` §1.9/§8.7 and `docs/archive/requirements/research-fabrication-export.md` §8–§9. The embedding envelope is owned by `05-format.md` §6.4.

## 1. Problem statement

A Scene is paths in millimetres with roles, layers and provenance. Three consumers need it drawn and disagree about what that means. The **editor** (TR-11, ADR 0005) wants one `<path>` per strand in the DOM, stable ids for hit-testing and highlighting, resolved colours, and correct under-gaps at 60 fps on a 20×20 grid — without parsing SVG on every keystroke. **Export** wants a self-contained SVG that opens identically in Inkscape, Illustrator, a browser and LightBurn: mm units, `viewBox` at 1 unit = 1 mm, absolute coordinates, named layers, nothing a cutter rejects (research-fabrication §8), and byte-stability for golden tests and `knotwork-format`'s geometry checksum (05 §6.4). **Raster** (FR-81) wants a PNG at any DPI, with or without transparency, pixel-identical on Linux, macOS and wasm32, with a stable place for the `tEXt` chunk.

Over/under is the hard part. Of the four under-gap techniques (research §E.2) — painted halo redraw, geometric trimming, z-ordered strips, masks — painting is cheap, curve-family-agnostic and keeps outlines continuous through over-crossings, but needs an opaque background and leaves hidden geometry in the file; trimming is true to fabrication but needs the trimmed pieces `knotwork-geom` computes; masks are heavy and die on export. The renderer must fix one default order with exact widths, and switch to true geometry whenever painting would lie.

Add five Views, five colourings, kerbs and stacked outlines, a11y labels, print helpers, size budgets and (later) animation — all as a pure function: same inputs → same bytes on every platform (TR-24).

## 2. Solution

One **DisplayList builder**, two thin consumers. `display_list(scene, view, style, opts)` resolves View, draw mode, colouring and order into a flat z-sorted list whose path data is *already formatted* as SVG `d` strings (absolute, 3 decimals, origin-shifted). The SVG writer serialises it into groups and attributes; the app maps it to `rsx!` `<path>` elements. Both outputs share every coordinate byte, so the editor shows exactly what the export contains, and the app never parses SVG.

Two **draw modes**. *Painted* (default for Screen/Print on an opaque background) strokes each continuous centreline — all outlines, then all bodies — then per Crossing redraws the over segment between its inter-crossing midpoints as halo → outline → body with butt caps (research §E.2(a); celtic-knot-maker §2.8; TikZ `celtic` §6.4). *True* fills and strokes the Scene's provenance geometry — body polygons per piece, under pieces trimmed by the Gap, edge polylines — with `evenodd` where compound (research §E.2(b); Knotter §1.9). Transparency, region fills, translucent colours and every fabrication Purpose force True.

**Views** are variants on the same list; **Colouring** is a pure function of the Knot summary in the Scene (Single, PerStrand, PerBraid greedy, Region chequerboard, Custom), Okabe–Ito by default. **SVG conventions** follow TR-23 — mm root plus `0 0 W H` viewBox, Inkscape layer groups, `strand-N`/`crossing-N` ids, `<title>`/`<desc>`, hoisted attributes, a fixed insertion point for 05's `<metadata>` and comment — and a **fabrication mode** forbids every construct cutters reject and takes paints from a Profile-supplied `LayerColourMap`. **Raster** (feature `raster`) parses the crate's own SVG with `usvg` 0.51 and renders with `resvg`. **Animation** (later) yields a DisplayList per frame and encodes GIF or APNG.

## 3. User stories

Personas: Mark (maker, owner), Eszter (teacher), Bence (pupil), Tamás (laser/stencil user), Nia (Inkscape illustrator), Priya (screen-reader user), Dev (contributor), Ops (CLI/batch).

- **R1 Finished on screen.** Mark opens a 20×20 plait and sees outlined ribbons with clean gaps. AC: Painted mode; `display_list` < 16 ms native, < 50 ms wasm; no seam at over redraws at 1×–8× zoom.
- **R2 Transparent PNG.** Nia exports with no background. AC: `background = None` forces True mode; alpha present; gaps show transparency.
- **R3 Opens everywhere.** Nia's SVG is the same size in Inkscape, Illustrator and Chrome. AC: `width/height` in mm, `viewBox="0 0 W H"`, no `transform`, absolute coordinates.
- **R4 Inkscape layers.** AC: `<g inkscape:groupmode="layer" inkscape:label id="layer-…">` when `flavour = Inkscape`; omitted for `Plain`.
- **R5 Per-strand colour.** Mark's strand colours survive a Break toggle elsewhere. AC: keyed by stable strand index/fingerprint; Okabe–Ito default; wrap beyond palette length.
- **R6 Per-braid colour.** Strands that cross never share a colour. AC: greedy colouring of the strand-crossing graph; deterministic; warning when the palette is too small.
- **R7 Region chequerboard.** Eszter fills Regions in two alternating colours. AC: parity from Scene; True mode forced; strands above regions.
- **R8 Single and custom.** AC: `Colouring::Single`; `Custom` keyed by fingerprint; unmatched keys reported, not fatal.
- **R9 Kerbs.** Mark adds Edkins' coloured edge each side. AC: `DoubleLine` kerb then body; kerbs continue through over-crossings, break at under-crossings.
- **R10 Stacked outlines.** Up to four outlines. AC: outermost first across all strands (Knotter order); total outline width enters the halo width.
- **R11 Centreline only.** Tamás plots one continuous path per strand. AC: `Skeleton { under_gap: None }` → path count == strand count; `vpype linemerge` is a no-op.
- **R12 Skeleton with gaps.** AC: `under_gap: Break` splits under pieces; one `<g id="strand-N">` per strand.
- **R13 Construction sheet.** Eszter prints dots, break marks and faint bands for pupils to draw over. AC: all primary/secondary Dots; bands at `grey_k` (default 15 %K); bars across Pivots; greyscale only.
- **R14 Dots only.** Bence practises without bands. AC: `bands: false`; dots and breaks remain.
- **R15 X-ray.** Mark sees where hidden under passes run. AC: hidden pieces dashed (default) or translucent on top; over strands unchanged.
- **R16 Stencil preview.** Tamás sees material, holes, bridges and any Island in red before cutting. AC: Frame filled with material colour; windows via `evenodd`; Islands red at 60 % with `id="island-N"`; narrow Bridges dashed red.
- **R17 Fabrication SVG.** The laser file uses LightBurn colours and nothing LightBurn or Cricut rejects. AC: fabrication mode; paints from `LayerColourMap`; zero forbidden constructs; `evenodd` on compound stencil paths.
- **R18 Stable ids.** Dev highlights a strand by id. AC: `strand-N`, `crossing-N` identical in DisplayList and SVG for identical Scenes.
- **R19 Hit testing.** AC: `hit_test(list, point, tol)` returns the topmost Strand, Crossing, Pivot or Region; strands hit within `w/2 + tol`.
- **R20 App never parses SVG.** AC: DisplayItem carries `d`, resolved paint, z; `d` is byte-identical to the writer's.
- **R21 Golden SVG.** AC: identical bytes across platforms; no `HashMap` iteration; fixed 3-decimal formatting; sorted emission.
- **R22 Pixel-identical PNG.** AC: decoded `resvg` output equal byte-for-byte on Linux, macOS, wasm32.
- **R23 Any DPI.** AC: `px = round(mm/25.4 × dpi)`; a side > 16 384 px → `Error::RasterTooLarge`.
- **R24 Embedded source.** Ops runs `knotwork render --embed`. AC: render leaves the insertion point; 05's `inject_svg`/`inject_png` finish the file; `geometry_crc32` matches.
- **R25 Accessible SVG.** Priya hears "Celtic knot, 20 by 20 grid, 20 strands". AC: root `<title>`/`<desc>`; `<title>` per strand group; `xml:lang`; caller-supplied strings with English defaults.
- **R26 Size budget.** AC: 20×20 Finished < 200 KB Painted, < 400 KB True.
- **R27 Print helpers.** Tamás's print page carries a 100 mm scale bar, crop and registration marks. AC: drawn from positions fab supplies; labels are stroke-font paths, never `<text>`.
- **R28 High contrast.** Priya picks `Palette::HighContrast`. AC: every strand/background pair ≥ 3:1 (WCAG 1.4.11) on the background she chose — the palette has entries for both white and black backgrounds, not all of which suit both (§6.7); `check_contrast` reports lower pairs.
- **R29 CVD-safe default.** AC: Okabe–Ito default; Tol Bright alternative.
- **R30 Animated reveal (later).** AC: arc-length reveal frames; GIF with global palette; APNG alternative; deterministic.
- **R31 Scene untouched.** AC: `display_list` takes `&Scene`; 05's Scene fingerprint stays valid.
- **R32 Readable SVG.** Nia reads it in a text editor. AC: paints on groups; paths carry only `id` and `d`; optional pretty-print.

## 4. Domain model

### 4.1 What render needs from a Scene (owned by 02-geom)

**Normative definition: `02-geom.md` §4.1.** The listing below is a convenience copy for readers of this spec; where it differs, 02 wins (review 2026-10-24). Additional fields present in 02 and used here: `Scene.frame: Option<Rect>`, `Scene.mode` (render MUST draw True when `scene.mode == True`), `Scene.bridges`, `Scene.islands`.

```rust
pub struct Scene {
    pub bounds: Rect,                       // mm, +y down (00 §4)
    pub purpose: Purpose,                   // Screen | Print | TransferSheet | CutStencil | Laser | Plotter | Cnc | Solid | Chart
    pub items: Vec<SceneItem>,              // in 02's canonical order
    pub strands: Vec<StrandInfo>,           // index == stable strand order; { key, fingerprint, crossings: u32, closed: bool }
    pub crossings: Vec<CrossingInfo>,       // { key, at: Point, over: StrandIdx, under: StrandIdx, over_tangent: Vec2 }
    pub regions: Vec<RegionInfo>,           // { key, parity: bool }
    pub construction: Option<Construction>, // primary/secondary dot positions, pivots with Break, cell size (Grid/Polar only)
    pub summary: SceneSummary,              // source label ("20×20 grid"), validity, strand/crossing counts
    pub width_mm: f64, pub gap_mm: f64, pub outline_mm: Vec<f64>,   // resolved from Style by 02
}

pub struct SceneItem { pub path: kurbo::BezPath, pub role: Role, pub layer: Layer, pub prov: Provenance, pub z: u32 }   // copy of 02 §4.1 (authoritative)

pub enum Role {
    Centreline,          // one continuous path per strand (closed when the strand is closed)
    OverSegment,         // over strand between the two inter-crossing midpoints around one Crossing
    UnderPiece,          // under strand centreline trimmed by the Gap (one per inter-crossing stretch)
    UnderHidden,         // the trimmed-away complement (X-ray)
    UnderHiddenBody,     // True mode: closed outline of what the Gap trimmed away (X-ray translucent)
    RibbonBody,          // closed polygon per inter-crossing piece (True mode)
    RibbonEdge,          // open polyline per side per piece (True mode outline)
    GapCut,              // True mode: the cut across an under piece at a Gap boundary (stop-cut ticks)
    RegionFill,          // closed polygon per Region
    Cusp,                // cusp segments (for style-only tests; drawn as part of body)
    Mark,                // fab-supplied: scale bar, crop/registration marks
    Frame, Window, Bridge, Island,   // stencil geometry from fab
}

pub struct Provenance { pub strand: Option<StrandIdx>, pub crossing: Option<CrossingIdx>, pub pass: Option<PassKind /* Over | Under */>, pub piece: u32 }
pub enum Layer { Strands, Regions, Construction, Marks, Cut, Score, Engrave, Frame, Registration, Preview }
```

### 4.2 Render types

`StrokeStyle`, `Colouring` and `Palette` are *defined normatively here* but hosted as plain data in `knotwork_geom::Style` so `knotwork-format` can serialise them without depending on this crate (00 §2). This spec owns their meaning.

```rust
pub enum DrawMode { Auto, Painted, True }      // Auto = Painted unless §6.1 forces True

pub enum View {
    Finished     { mode: DrawMode },
    Skeleton     { under_gap: UnderGap /* None | Break */, width_mm: f64 /* default 0.35 */ },
    Construction { dots: bool, breaks: bool, bands: bool, cell_lines: bool, grey_k: u8 /* bands, default 15 */ },
    XRay         { hidden: Hidden /* Dashed | Translucent(f32) */ },
    StencilPreview { material: Rgb, paper: Option<Rgb>, highlight_islands: bool, highlight_bridges: bool },
}

pub enum StrokeStyle {
    Ribbon     { outline: Option<Kerb> },                   // body w; optional single outline
    DoubleLine { kerb: Kerb, separator: Option<Kerb> },     // Edkins: coloured edge, optional thin dark line between edge and body
    Stacked    { outlines: Vec<Kerb> },                      // Knotter borders, index 0 = innermost, ≤ 4
    Centreline { width_mm: f64 },                            // line-art knot; gap clearance in line widths
}
pub struct Kerb { pub width_mm: f64, pub colour: Paint }

pub enum Colouring {
    Single(Rgba),
    PerStrand { palette: Palette, overrides: BTreeMap<Fingerprint, Rgba> },
    PerBraid  { palette: Palette },
    Region    { a: Rgba, b: Rgba, strands: Rgba },
    Custom    { map: BTreeMap<Fingerprint, Rgba>, fallback: Rgba },
}
pub enum Palette { OkabeIto, TolBright, HighContrast, Greys, Custom(Vec<Rgb>) }
pub enum Paint { Colour(Rgba), Background, Strand /* inherit the strand's resolved colour */ }

pub struct SvgOptions {
    pub flavour: Flavour,                   // Plain | Inkscape (adds xmlns:inkscape, groupmode/label)
    pub fabrication: bool,                  // forbidden-construct set enforced; LayerColourMap required
    pub layer_colours: Option<LayerColourMap>,
    pub background: Option<Rgba>,           // None = transparent (forces True in Finished)
    pub a11y: bool,                         // <title>/<desc> on root and strand groups (default true)
    pub labels: Labels,                     // Labels { title, desc, strand, strand_open }: format strings ({source} {strands} {crossings} / {validity} {width} {gap} {view} / {n}); English defaults. knotwork-fab has its own page Labels (04 §4)
    pub lang: Option<String>,               // xml:lang
    pub pretty: bool,                       // newline + 1-space indent per depth; default true
    pub xml_decl: bool,                     // <?xml …?> line; default true
    pub ids: bool,                          // emit strand-N / crossing-N ids; default true
    pub generator: Option<String>,          // appended to <desc>; default "Knotwork {CARGO_PKG_VERSION}"
}
pub struct LayerColourMap { pub entries: BTreeMap<Layer, LayerPaint> }
pub struct LayerPaint { pub label: String, pub stroke: Option<Rgb>, pub stroke_width_mm: f64, pub fill: Option<Rgb> }

pub struct DisplayList {
    pub size: Size,                         // mm; viewBox is 0 0 size.w size.h
    pub offset: Vec2,                       // Scene → list translation (list = scene − bounds.min)
    pub background: Option<Rgba>,
    pub mode: DrawMode,                     // the resolved mode
    pub layers: Vec<LayerInfo>,             // { layer, label, id, visible }
    pub items: Vec<DisplayItem>,            // sorted by (layer order, z, id)
    pub strands: Vec<StrandLabel>,          // { id: "strand-N", title, colour }
    pub warnings: Vec<Warning>,             // PaletteExhausted, LowContrast{a,b,ratio}, ModeForced{reason}, OrphanOverride
}
pub struct DisplayItem {
    pub id: Option<String>,                 // "strand-3" | "crossing-17" | "region-4" | "island-0" | "dot-p-3-4" (construction only when ids==true); `pivot-x-y` ids are app-owned overlay ids (07 §2), never emitted by render
    pub role: Role, pub layer: Layer, pub z: u32,
    pub group: Option<String>,              // parent group id, e.g. "strand-3"
    pub d: String,                          // absolute SVG path data, 3 decimals, origin-shifted
    pub bbox: Rect,                         // mm, list coordinates; for the app's culling index (07 §7) so `d` is never re-parsed
    pub paint: ResolvedPaint,
    pub hit: Option<HitRegion>,
}
pub struct ResolvedPaint {
    pub fill: Option<Rgba>, pub fill_rule: FillRule /* NonZero | EvenOdd */,
    pub stroke: Option<Rgba>, pub stroke_width: f64,
    pub linecap: LineCap /* Butt | Round */, pub linejoin: LineJoin /* Round | Miter */,
    pub dash: Option<Vec<f64>>, pub opacity: f32,
}
pub struct HitRegion { pub target: HitTarget, pub shape: HitShape }
pub enum HitTarget { Strand(StrandIdx), Crossing(CrossingIdx), Pivot(IVec2), Region(RegionIdx), Island(u32) }
pub enum HitShape { Stroke { half_width: f64 }, Disc { centre: Point, r: f64 }, Polygon }

pub struct RasterOptions { pub dpi: f64 /* 300 — the product default (06 §10); fab passes 96 for thumbnails */, pub background: Option<Rgba>, pub max_px: u32 /* 16384 */ }

pub struct AnimationSpec {               // later
    pub kind: Anim /* Reveal | Travel { marker_mm: f64 } */,
    pub order: RevealOrder /* ByStrand | ByCrossing */,
    pub duration_s: f64, pub fps: u8 /* 24 */, pub loop_: bool, pub hold_last_s: f64,
}

pub enum Error {
    EmptyScene,
    MissingRole { view: &'static str, role: Role },     // e.g. X-ray without UnderHidden items
    MissingLayerColour(Layer),                          // fabrication mode without a LayerColourMap entry
    ViewNotApplicable { view: &'static str, purpose: Purpose },
    RasterTooLarge { w: u32, h: u32, max: u32 },
    SvgParse(String),                                   // usvg rejected our own output: internal bug, surfaced
    Encode(String),                                     // png/gif encoder
}
```

## 5. Interfaces

Rust-flavoured pseudocode; `no_std + alloc` unless marked. Milestone tags (aligned with [the original milestone plan](../archive/spec/10-milestones.md)): **M0** = first vertical slice (Grid plait → Finished/Skeleton/Construction SVG and DisplayList) **and PNG**; **M1** = remaining colourings, **X-ray**, **print helpers** (scale bar, crop/registration marks — needed by M1-13); **M2** = fabrication mode, Stencil preview (lands with 04-fab stencil/laser); **later** = animation, QR.

```rust
// ── Core (M0) ───────────────────────────────────────────────────────────────
pub fn display_list(scene: &Scene, view: &View, style: &Style, opts: &SvgOptions) -> Result<DisplayList, Error>;
pub fn to_svg(scene: &Scene, view: &View, style: &Style, opts: &SvgOptions) -> Result<String, Error>;
    // == write_svg(&display_list(..)?, opts)
pub fn write_svg(list: &DisplayList, opts: &SvgOptions) -> String;      // pure serialiser, infallible
pub fn hit_test(list: &DisplayList, at: Point, tol_mm: f64) -> Option<HitTarget>;   // topmost first

// ── Colouring (M0: Single, PerStrand; M1: PerBraid, Region, Custom) ────────
pub fn resolve_colours(scene: &Scene, colouring: &Colouring, background: Option<Rgba>) -> (Vec<Rgba> /* per StrandIdx */, Vec<Warning>);
pub fn colour_per_braid(scene: &Scene, palette: &Palette) -> BTreeMap<StrandIdx, usize>;   // palette index per strand
pub fn palette_colours(p: &Palette) -> &[Rgb];
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64;                                   // WCAG 2.x relative luminance
pub fn check_contrast(colours: &[Rgba], background: Rgba, min: f64 /* 3.0 */) -> Vec<Warning>;

// ── Print helpers (M2; positions chosen by knotwork-fab, drawn here) ───────────
pub fn scale_bar(origin: Point, length_mm: f64 /* 100 */, tick_mm: f64 /* 10 */, label: &str) -> Vec<DisplayItem>;
pub fn crop_marks(trim: Rect, length_mm: f64 /* 5 */, offset_mm: f64 /* 3 */) -> Vec<DisplayItem>;
pub fn registration_marks(centres: &[Point], diameter_mm: f64 /* 5 */) -> Vec<DisplayItem>;
pub fn stroke_text(at: Point, text: &str, height_mm: f64) -> kurbo::BezPath;   // built-in single-stroke font: 0-9 . % × m c i n -

// ── Raster (feature "raster", std; M1) ──────────────────────────────────────
pub fn to_png(scene: &Scene, view: &View, style: &Style, opts: &SvgOptions, raster: &RasterOptions) -> Result<Vec<u8>, Error>;
pub fn svg_to_png(svg: &str, raster: &RasterOptions) -> Result<Vec<u8>, Error>;  // used by tests and by knotwork-fab for PDF thumbnails
pub fn png_size(size_mm: Size, dpi: f64) -> (u32, u32);

// ── Animation (feature "anim", std; later) ──────────────────────────────────
pub fn frames<'a>(scene: &'a Scene, view: &'a View, style: &'a Style, opts: &'a SvgOptions, spec: &'a AnimationSpec)
    -> impl Iterator<Item = Result<DisplayList, Error>> + 'a;                  // TR-05: one frame per step()
pub fn to_gif(frames: impl Iterator<Item = DisplayList>, opts: &SvgOptions, raster: &RasterOptions, spec: &AnimationSpec) -> Result<Vec<u8>, Error>;
pub fn to_apng(frames: impl Iterator<Item = DisplayList>, opts: &SvgOptions, raster: &RasterOptions, spec: &AnimationSpec) -> Result<Vec<u8>, Error>;

// ── QR (feature "qr"; later; consumed by 06 `qr_png`) ──────────────────────
pub fn qr_svg(text: &str, module_mm: f64) -> String;
#[cfg(feature = "raster")] pub fn qr_png(text: &str, px: u32) -> Result<Vec<u8>, Error>;
```

Contracts:

- `display_list` never mutates the Scene and never allocates ids from a hash: `strand-N` uses `N = StrandIdx` (02's stable order), `crossing-N` uses `N = CrossingIdx`.
- `to_svg` output's root start tag is on its own line and is followed by a newline; `knotwork-format::inject_svg` inserts after that newline. Render never emits `<metadata>` or a root-level comment.
- `to_png` returns a PNG with `IHDR`, `IDAT`, `IEND` only (plus `pHYs` carrying the DPI); `knotwork-format::inject_png` adds `tEXt`. Composition of the two happens in `knotwork-cli` or the app, since neither crate may depend on the other (00 §2); `knotwork-fab` may not depend on `knotwork-format` either and only receives an opaque embedding payload (04 §5).
- Every function is deterministic: same inputs → identical bytes on x86_64, aarch64 and wasm32.

**Implementation notes (M1/M2, 2026-10-26).** Public in `knotwork-render` but missing from the block above:

- `paint_attrs(paint: &ResolvedPaint, fabrication: bool) -> Vec<(&'static str, String)>` (*new in M1*) — the SVG attributes the writer emits for one `ResolvedPaint` (`fill`, `fill-rule`, `stroke`, `stroke-width`, caps, joins, dash, opacities; opacity attributes are dropped in fabrication mode). The app's canvas uses it so DOM attributes equal the exported SVG's (07 §7.1).
- `MITER_LIMIT = 3.0` (since M0) — the `stroke-miterlimit` of every `LineJoin::Miter` stroke, the same `3·h` limit at which 02 §6.6 bevels the True outer edge of a Pointed Cusp; joins follow the Cusp as in the M0 note of §6.1.
- `DisplayListBuilder` and `layer_key` (since M0); `step` is budgeted in items since M1 (§7 "Incremental").
- `View::StencilPreview` (since M0) now has real input: it draws the `Window`, `Frame`, `Island` and `Bridge` items that `knotwork_geom::stencil_scene` adds (02 §5), and fab's `stencil_preview_scene` feeds it the cut geometry (M2).
- **QR is not rendered here.** `knotwork_platform::qr_svg(url) -> Result<String>` (06 §6.8) draws it directly with the `qrcode` crate (error correction M, 4-module quiet zone), so `knotwork-render` has no `qr` feature and no `qr_svg`/`qr_png`; the "QR" block above is superseded.

**Implementation notes (M5-08, M5-10, M6-04, 2026-10-27).** Added to the public API:

- **Pixels** (feature `raster`): `RgbaImage { width, height, data /* straight RGBA8 */, dpi }` (no feature; `new`, `get`, `set`, `blend`, `flattened`); `to_image` / `list_to_image` / `svg_to_image` (the decoded pixmap of `to_png` / a DisplayList / an SVG), `encode_png(&RgbaImage)` (`IHDR`, `pHYs`, `IDAT`, `IEND`) and `encode_png_mono(&RgbaImage, threshold)` — a **1-bit greyscale** PNG, black where Rec. 601 luma over white is below the threshold (`mono_black`); fab's thermal-transfer preset writes it (04 §6.2 notes). `to_png`/`svg_to_png` are now `encode_png(to_image(..))`, byte-identical to before.
- **Effects** (§6.10): `ResolvedPaint::pattern: Option<String>` (the id of a `PatternDef` that paints the fill, or the stroke when there is no fill), `DisplayList::defs: Vec<PatternDef { id, tile_mm, shapes }>`, `defs_svg(&DisplayList)` (the `<pattern>` elements as the writer emits them, for editors that draw the list as DOM), `tone(c, t)`, `RIBBON_PATTERN_ID` / `REGION_PATTERN_ID`; `paint_attrs` writes `url(#id)` for a patterned paint and never in fabrication mode.
- **Layered export** (§6.11; feature `raster`): `layered_images(scene, style, opts, &LayeredOptions) -> (Vec<LayerImage>, RgbaImage)`, `layer_pngs`, and (no feature) `write_psd(&[LayerImage], &composite)`, `composite`, `packbits`.
- **Mock previews** (§6.11): `WallPreview` + `wall_preview(&paint, &spec)`; `knotwork_render::mock::{value_noise, fbm, sample, mul, mix}` (integer-hash noise, shared with fab's stitched and engraved previews).
- **Animation** (§6.8; feature `anim` = `raster` + `gif` 0.14 + `color_quant` 1.1, MIT/Apache): `Anim { Reveal, Travel { marker_mm } }`, `RevealOrder { ByStrand, ByCrossing }`, `AnimationSpec` (with `frame_counts`, `time`), `frames`, `to_gif`, `to_apng`, `gif_delay_cs`. The signatures are those of §5.

## 6. Algorithms

### 6.1 Painted under-gap draw order (Finished, default)

Inputs: `w` = ribbon Width, `g` = Gap clearance per side, `o` = total outline width per side (`Σ kerb widths`, 0 for plain Ribbon), `bg` = opaque background colour. Strand strokes (kerbs, bodies, halos) take their join from the Cusp: **Pointed** → `stroke-linejoin="miter"` with `stroke-miterlimit="3"` (the 3·h mitre cap of 02 §6.6), every other Cusp → `stroke-linejoin="round"`. *Implementation note (M0, 2026-10-25):* a round join on a Pointed Cusp rounds the outer mitre that True geometry keeps, so Painted/True parity (§8, ≥ 99.5 %) fails at every cusp; following the Cusp restores it. The Scene supplies `Role::Centreline` per strand and `Role::OverSegment` per Crossing — the over strand's centreline from the inter-crossing midpoint before the Crossing to the midpoint after (celtic-knot-maker §2.8; hanzi §1.7 "over half-segments").

**Pass 1 — strands, continuous, round caps** (closed strands have no caps; open strands use `round`):

| step | for | stroke | width | colour |
|---|---|---|---|---|
| 1.k | each kerb k, **outermost first**, over *all* strands | Centreline | `w + 2·Σ_{j≤k} o_j` | kerb k colour (Knotter §1.9) |
| 1.s | each strand in StrandIdx order | Centreline | `w` | strand colour |
| 1.d | separator (DoubleLine only), each strand | both `RibbonEdge` polylines | separator width | separator colour (§6.3) |

**Pass 2 — per Crossing in CrossingIdx order, `stroke-linecap="butt"`** on the `OverSegment` path *P*:

| step | stroke | width | colour | path |
|---|---|---|---|---|
| 2.h halo | P | `w + 2o + 2g` | `bg` | P, unextended |
| 2.k kerbs | P, outermost first | `w + 2·Σ_{j≤k} o_j` | kerb colour | P extended by ε at each end |
| 2.s body | P | `w` | over strand colour | P extended by ε at each end |

The extension **ε = o/√2** (0 when `o = 0`): the ends of P lie at inter-crossing midpoints, which on a Grid sit on 45° diagonals, so moving the butt end o/√2 along the tangent advances it o/2 in each axis — enough to cover the anti-aliased soft end of the redrawn kerb (celtic-knot-maker's "covers the soft end of their edge", §2.8; hanzi's `ext = outlineW`, §1.7) while staying well short of the neighbouring Crossing's halo. The halo is *not* extended, because beyond the midpoint it would erase the strand's own continuation. Extension is along the end tangent (`kurbo::ParamCurveDeriv` at t = 0 / t = 1) and clamped to ¼ of P's arc length.

The halo erases the under strand's body and kerbs within `w/2 + o + g` of the over centreline, between the two midpoints; the visible clearance beyond the over ribbon's edge is exactly `g` per side, matching the geometric Gap in True mode (so Painted and True are pixel-comparable, §8). Defaults come from 02 §4.2's default Style (`g = 0.5·w`); for `StrokeStyle::Centreline` the clearance is `1.5·line width` (research §E.4). 02 owns the Quantity and the unit conversion; this spec carries no competing numbers.

**Forcing rule.** `DrawMode::Auto` resolves to **Painted** unless one of the following holds, in which case it resolves to **True** — and an explicit `DrawMode::Painted` is *overridden* to True with `Warning::ModeForced`: `opts.background` is `None`; any resolved strand or kerb colour has alpha < 1; `Colouring::Region` is in use; `scene.purpose` is not `Screen | Print | TransferSheet`; the View is not `Finished`. Painted mode's correctness depends on an opaque, single-colour background behind every halo; none of those cases provides one. Style constraints in 02 (`w/2 + o + g <` half the minimum inter-crossing distance) guarantee a halo never reaches a neighbouring Crossing's over strand; render does not re-check.

### 6.2 True-geometry drawing

Uses provenance polygons from 02. For each inter-crossing *piece* of each strand: `RibbonBody` (closed polygon; under pieces already trimmed by `g` on each side of the over ribbon's outline edge) and two `RibbonEdge` polylines (open at under-ends, so edges stop at the gap, K&C style — research §E.2(b), §E.3).

Order (z ascending): regions (`RegionFill`, `fill-rule="nonzero"`, no stroke) → for each kerb outermost first, over all pieces: stroke each piece's two **`RibbonEdge` polylines** at `2·Σ_{j≤k} o_j` with `stroke-linejoin="round"`, `stroke-linecap="butt"` (half the stroke lands inside the body, where the later fill covers it, leaving an `o`-wide kerb outside; stroking the edge *polylines* rather than the body polygon is what avoids a kerb "cap" across every gap end — research §E.2(b)) → all **under** piece body fills → all **over** piece body fills (Kaplan & Cohen z order, research §E.2(c)) → separators as thin `RibbonEdge` strokes. Because under pieces are trimmed by `g` beyond the over ribbon's outer kerb edge, no under geometry overlaps any over kerb, so "all kerbs, then all bodies" is safe. Fills use `fill-rule="evenodd"` only for compound paths (stencil windows, Islands); strand bodies are simple polygons and use `nonzero` so the culled offset loops 02 removes cannot reappear as holes.

Pieces are grouped per strand (`<g id="strand-N">`) and the `d` of a strand's pieces is concatenated into **one** path per pass when the paint is identical (`M…Z M…Z`), which keeps path counts near the Painted budget. Open strands (Terminations) use the Termination geometry 02 supplies as part of the end pieces; render adds nothing.

### 6.3 DoubleLine and stacked outlines

Rule: **continuous over, broken under**. Kerbs and separators must run unbroken through an over-crossing and stop at the gap at an under-crossing (research §E.3 "fill+stroke order"). Painted mode gets this for free because pass 2 redraws kerbs then body on the over segment; True mode gets it because the under pieces are geometrically trimmed and kerbs are strokes of the trimmed edge polylines.

`Stacked { outlines }`: `≤ 4` kerbs; cumulative width `W_k = w + 2·Σ_{j≤k} o_j` (Knotter `border_width_cache`, §1.9); draw order widest first across all strands, then bodies. `o = Σ o_j` feeds the halo in §6.1.

`DoubleLine { kerb, separator }` (Edkins' third strand type): kerb at `w + 2·o_k` (edge colour), then body at `w`, then — if `separator` is set — the two body edges as thin lines at `width = separator.width_mm` (default 0.2 mm, default colour `#000000`), i.e. the Centreline offset by `±(w/2)` in Painted mode (02 supplies `RibbonEdge` polylines for both modes so render never computes offsets). In Painted mode separator redraw joins pass 2 after 2.s.

`Centreline { width_mm }`: pass 1 strokes the centreline at `width_mm`, pass 2 halo at `width_mm·(1 + 2·1.5)` = 4 line widths (research §E.4: TikZ `knots` uses 3, Inkscape LPE 5), then body redraw. No kerbs.

### 6.4 Views

- **Finished** — §6.1/§6.2 with `Colouring` and `StrokeStyle`. Background: a `<rect>` only when `opts.background` is `Some` *and* the Purpose is Screen/Print (a background rect would be a cut path for a cutter).
- **Skeleton** — one `<path>` per strand from `Role::Centreline` when `under_gap = None` (path count == strand count, R11); with `Break`, per strand the `UnderPiece` paths plus the over stretches, concatenated into one `d` per strand so the count still equals strand count, but with `M` breaks at every under-gap. Stroke `width_mm` (default 0.35), `#000000`, `round` caps/joins, no fill. Colouring applies if not Single.
- **Construction sheet** — layers `Construction` and `Strands`. Primary Dots: filled circles `r = 0.04·cell` at cell corners; secondary Dots: circles `r = 0.03·cell`, `stroke 0.15 mm`, no fill, at cell centres (CONTEXT "Dot"); Break marks: bars of length `0.5·cell`, stroke `0.3 mm`, centred on the Pivot, along the Break direction (Horizontal/Vertical); cell lines optional at 10 %K, `0.15 mm`. Bands = the Finished ribbons in True mode at `grey_k` (default 15 %K) with no kerbs, drawn **under** the dots. Greys: `k %K → v = round(255·(1 − k/100))`, `#vvvvvv`. Everything else `#000000`. The sheet is always greyscale; `Colouring` is ignored.
- **X-ray** — Finished (True mode forced) plus `Role::UnderHidden` pieces on top: `Dashed` → the hidden centreline and the hidden Ribbon's two edges (the centreline offset by `±w/2`, mitred) as thin dashed lines in the first kerb's colour at half its width (`0.05·w` without a kerb; clamped to 0.15–0.35 mm) with `stroke-dasharray = [0.25·w, 0.15·w]`, `stroke-dashoffset = 0`, opacity 1 — the hidden-line convention, so the over Ribbon stays legible (*changed 2026-10-27:* a stroke of the full `w` in the under strand's colour painted blocks over the over Ribbon and vanished where a Strand passes under itself); `Translucent(a)` → the hidden *Ribbon* at opacity `a` (default 0.35): in True mode the Scene's `Role::UnderHiddenBody` items (02 §6.8: the exact complement of each trimmed under piece, so the translucent ends meet the visible cuts) filled in the under strand's colour, on a Painted Scene the hidden centreline stroked at `w` (*changed 2026-10-28*; before, the stroke on every Scene, whose butt ends missed the True cuts). No kerbs: a translucent kerb stroked along the hidden centreline's offsets ends on the centreline's normal, not on the cut, so it notched against the visible kerb (which ends flush with the cut, §6.2), and under the dashed edges it doubled the outline; where a Strand crosses its own colour the translucent body blends in and `Both` shows it; `Both(a)` → the translucent Ribbon with the dashed lines over it. Over strands are unchanged. Missing `UnderHidden` → `Error::MissingRole`.
- **Stencil preview** — requires `Role::Frame`, `Window` (fab's cut geometry, 04) — otherwise `Error::ViewNotApplicable`. Draw: paper rect (`paper`, default `#ffffff`; `None` → transparent) → Frame polygon with windows as one compound path, `fill = material` (default `#d9d2c5`), `fill-rule="evenodd"`, hairline stroke `0.1 mm #8a7a66` → Bridges as `0.1 mm #8a6d3b` strokes (`highlight_bridges`: those fab flags as below the Material minimum get `stroke 0.4 mm #e03a3a`, dash `[1, 0.6]`) → Islands as fills `#e03a3a` at `fill-opacity 0.6`, `id="island-N"`, hit target `Island(N)`.

### 6.5 SVG structure

```
<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" [xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"]
     width="W mm" height="H mm" viewBox="0 0 W H" version="1.1" [xml:lang="en"]>
                                                  ← insertion point for 05 (<!-- knot-document --> and <metadata>)
 <title>…</title>
 <desc>…</desc>
 [<rect id="background" width="W" height="H" fill="#rrggbb"/>]
 <g id="layer-regions" [inkscape:groupmode="layer" inkscape:label="Regions"] fill-rule="nonzero">…</g>
 <g id="layer-strands" [inkscape:…] fill="none" stroke-linejoin="miter|round" [stroke-miterlimit="3"]>   (join follows the Cusp, §6.1)
  <g id="pass-kerb-1" stroke="#…" stroke-width="…" stroke-linecap="round">
   <path d="…"/>                     one per strand, StrandIdx order
  </g>
  <g id="pass-body" stroke-width="w" stroke-linecap="round">
   <g id="strand-0" stroke="#…"><title>Strand 1</title><path d="…"/></g>
   …
  </g>
  <g id="pass-over-halo" stroke="#bg" stroke-width="w+2o+2g" stroke-linecap="butt"><path d="…"/>…</g>
  <g id="pass-over-kerb-1" …><path d="…"/>…</g>
  <g id="pass-over-body" stroke-width="w" stroke-linecap="butt">
   <path id="crossing-0" stroke="#…" d="…"/>      one per Crossing, CrossingIdx order
  </g>
 </g>
 <g id="layer-marks" …>…</g>
</svg>
```

Rules: layers in fixed order Regions, Construction, Strands, Marks, Cut, Score, Engrave, Frame, Registration, Preview (empty layers omitted). Each group hoists every paint attribute shared by all its children; a path carries only `id` (when it has one), `d`, and any attribute that differs from its group. Coordinates absolute, origin-shifted so `viewBox` starts at `0 0`; **no `transform` anywhere**. Numbers: fixed 3 decimals in mm, trailing zeros and `.` trimmed, `-0` → `0`, no exponent; single-space separators, no commas; commands `M L C Q Z` explicit (implicit repetition saves 1 byte per segment and risks tool compatibility). Colours lowercase `#rrggbb`; alpha via `fill-opacity`/`stroke-opacity`, never `#rrggbbaa`. `stroke-linecap`, `stroke-linejoin` and `fill-rule` always explicit on the nearest group. `<title>` = `labels.title` formatted with the Scene summary (default "Celtic knot — {source_label}, {strands} strands, {crossings} crossings"); `<desc>` = "{validity}; width {w} mm, gap {g} mm; view {view}; {generator}"; strand titles "Strand {N+1}" (1-based for people, 0-based ids). Pretty mode indents one space per depth; compact emits one element per line; they differ only in inter-tag whitespace, so both parse to the same tree with the same `geometry_crc32` (05 §6.4).

Fabrication mode additionally: no `xml:lang`, no background `<rect>`; layers come from `LayerColourMap` (`id="layer-{key}"`, `inkscape:label` = `LayerPaint.label`) and every path takes its layer's `stroke`/`stroke-width`/`fill`; forbidden: `<use> <defs> <clipPath> <mask> <pattern> <text> <image> <style> <linearGradient> <radialGradient> <filter> <foreignObject>` and attributes `transform opacity fill-opacity stroke-opacity class style stroke-dasharray` — the writer has no code path that emits them when `fabrication` is set; a present layer without a map entry → `Error::MissingLayerColour`. `<title>`/`<desc>` stay unless `a11y = false`.

### 6.6 Raster

**Decision: parse our own SVG with `usvg`, render with `resvg`**; a direct `DisplayList → tiny-skia` path is rejected. (1) Parity: the PNG must match what a browser or Inkscape shows for the SVG we ship, and rasterising the same bytes is the only guarantee. (2) One stroking/dashing/even-odd implementation instead of two that drift. (3) `resvg` is "guaranteed to work everywhere where you can compile the Rust itself, including WASM" with reproducible pixels (research-rust-dioxus-stack §4) — what S3 goldens need. (4) The cost is parsing ≤ 400 KB of XML (single-digit ms) and ~1–2 MB of WASM behind a lazily loaded feature; the direct path would save that and nothing else.

`to_png`: `svg = to_svg(..)` → `usvg::Tree::from_str(&svg, &Options { dpi, .. })` with an **empty** `fontdb` (no `<text>` is ever emitted) → `png_size`: `px = round(mm/25.4·dpi)`, `Error::RasterTooLarge` beyond `max_px` → `Pixmap::new`, filled with `raster.background` when `Some`, else transparent → `resvg::render(&tree, Transform::from_scale(px_w/W, px_h/H), &mut pixmap)` → `pixmap.encode_png()` (`png` crate, fixed default compression; deterministic for identical pixels) → add `pHYs` = `dpi/0.0254` px/m. `raster.background = None` is passed through as `opts.background = None`, so §6.1 forces True mode and no halo paints an opaque colour.

### 6.7 Colouring

**Per strand.** `colour[i] = palette[(i + rotation) mod len]` with `i = StrandIdx` (02's stable order, which is the strand fingerprint order so a Break toggle elsewhere does not shuffle colours — R5); overrides by Fingerprint win; unmatched override keys → `Warning::OrphanOverride`. `len > strands` is fine; `strands > len` wraps with `Warning::PaletteExhausted`.

**Per braid.** Build the strand-crossing graph `G`: vertices = strands; edge `{a, b}` if some Crossing has `over = a, under = b` with `a ≠ b` (self-crossings ignored). A **braid** is a connected component of `G`. Within each component, Welsh–Powell greedy colouring: order vertices by (degree desc, StrandIdx asc), assign each the smallest palette index unused by its already-coloured neighbours. Components are processed in order of their smallest StrandIdx and each restarts from index 0, so unconnected braids reuse colours. If a strand needs an index ≥ `len`, wrap and emit `PaletteExhausted`. Planar-derived knots rarely need more than 4; the Okabe–Ito 8 suffices in practice. Deterministic: no hashing, all orders explicit.

**Region two-colouring.** `regions[k].parity` from the Scene (face 2-colouring, 00 §4) selects `a` or `b`; strands use `strands`. Forces True mode (§6.1).

**Palettes.** `OkabeIto` = `#e69f00 #56b4e9 #009e73 #f0e442 #0072b2 #d55e00 #cc79a7 #000000` (hanzi §1.7 uses the same set); `TolBright` = `#4477aa #ee6677 #228833 #ccbb44 #66ccee #aa3377 #bbbbbb`; `HighContrast` = `#000000 #ffffff #ffd700 #0057e7 #d62d20 #008744` (*corrected 2026-10-25:* each entry reaches ≥ 3:1 against **at least one** of the default backgrounds `#ffffff`/`#000000`, not both — `#ffffff` is 1:1 and `#ffd700` ≈ 1.4:1 against white, so on a white background they rely on the kerb, and `check_contrast` reports them when the Stroke has no outline); `Greys` = 5 steps 20 %K…90 %K. Palette colours are what the Document stores by name; `Custom` stores the list.

**Contrast check.** WCAG 2.x: relative luminance `L` from sRGB with the 0.03928/12.92/2.4 linearisation; `ratio = (L1 + 0.05)/(L2 + 0.05)`. `check_contrast` tests every strand colour against the background and, for PerBraid, every pair of adjacent (crossing) strands; pairs below `min` (3.0, non-text contrast) become `Warning::LowContrast`. Never an error.

### 6.8 Animation (M6-04)

`frames` yields one DisplayList per frame, `n = ceil(duration_s·fps)`. Each strand's Centreline is arc-length parameterised once (`kurbo::ParamCurveArclen`, accuracy 0.01 mm), giving total length `L_i`. **Reveal/ByStrand**: strand i is drawn over `[t_i, t_i + L_i/ΣL]` of the timeline; at frame t the visible portion is `subsegment(0, s)` with `s = L_i · clamp((t − t_i)/(dt_i))`; Painted mode is used with over-segment redraws included only once the over strand has reached that Crossing's second midpoint (so a half-drawn strand never shows a gap for a strand that is not yet there). **Reveal/ByCrossing**: Crossings sorted along the first strand's travel; all strands grow simultaneously to the next Crossing in that order — the "weave appears" effect. **Travel**: full knot plus a marker (round-capped dash of `marker_mm`) at `s(t)` on every strand. `hold_last_s` repeats the final frame.

Encoders (feature `anim`): each frame → `svg_to_png`-equivalent pixmap. **GIF** (`gif` crate): a single global palette computed once from the *last* frame (NeuQuant, sample factor 10) so colours do not flicker between frames; frames written as full frames, disposal `Keep`, delay = `round(100/fps)` centiseconds (GIF's 10 ms unit means 24 fps becomes 25 fps; `fps` is documented as "nominal"). **APNG** via the `png` crate's animation API (`set_animated(n, loops)`, `set_frame_delay(1, fps)`, `write_image_data` per frame); full-frame, no blend. Both deterministic.

*Implementation notes (M6-04, 2026-10-27).* A frame is `display_list` of a **frame Scene**: the Scene with each Strand's Centreline item replaced by the drawn arc-length range of its flattened polyline (tolerance 0.01 mm, sub-paths kept; `Track`), and `OverSegment` items included or not; every other Strand item is dropped until `t = 1`, where the frame *is* the Scene — so the last motion frame and the hold are the static drawing byte for byte (tested pixel-equal). A frame with nothing drawn is the full list with its items, groups and hits removed (background only; `display_list` refuses an empty Scene). Timeline: `t_i = i/(n − 1)` for a reveal (frame 0 empty, frame `n − 1` complete), `i/n` for a travel (it loops); `hold = round(hold_last_s · fps)` more frames at `t = 1`; `frame_counts()` gives `(ceil(duration·fps), hold)`. **ByStrand** as specified, the redraw of a Crossing included once its over Strand has passed both ends of the OverSegment (`max` of their arc positions, so a segment across a closed Strand's start waits for the whole Strand). **ByCrossing**: Crossings are visited along Strand 0's travel, then Strand 1's, … (each once); Crossing `k` of `N` owns the time slot `[k/N, (k+1)/N]`, during which every Strand through it grows a window from the Crossing out to the midpoints with its neighbouring Crossings on that Strand (whole Strand ends beyond the first and last Crossing of open Strands; wrapping on closed ones), and its OverSegment grows from the middle by the same fraction — so the halo only cuts where the over Strand is already drawn and the over/under is right at every frame. A Scene in True geometry reveals by piece (a `RibbonBody`, `RibbonEdge` or `UnderPiece` item appears once its far end is reached). **Travel** markers: a round-capped stroke of `marker_mm` (default 2·Width) at `0.6·w` in the strand colour toned 85 % to white, on top of the drawing, with the stretches inside an under-gap (`w/2 + o + g` either side of each under Crossing on that Strand) cut out, so the marker visibly passes under. GIF frames are flattened onto the list's background (white without one) before quantising; a GIF wider or taller than 65 535 px is `RasterTooLarge`.

### 6.10 Surface effects (M5-10; FR-23 "S")

`Style::effects` (02 §4.2 data; format 1.4) carries a **Ribbon pattern**, a **Region pattern**, a **Bevel** and the **3D look** (`Depth`). They are drawn in the Finished and X-ray Views only, never in fabrication output, the Construction sheet's bands, the Skeleton, or on variable-width Strands (02 §6.15; their outlines are filled, not stroked).

- **Patterns** are SVG `<pattern patternUnits="userSpaceOnUse" x="0" y="0">` tiles in `<defs>` (emitted after `<title>`/`<desc>`, before the background), so they are allowed in Screen and Print output and forbidden by construction in fabrication mode (§6.5). Kinds: hatch (lines at 0/45/90/135° — the angle snaps so the tile repeats without a `patternTransform`; a diagonal tile is `s·√2` for a spacing `s`), cross-hatch (a grid at 0/90, diagonals at 45/135), staggered dots (radius = weight), checker (squares of side `s`). Spacing and weight are Quantities (default 0.3 and 0.05 Width). A Ribbon pattern is one more item per Strand (pass 1) and per Crossing redraw (pass 2): a stroke of the same path at the body width with `stroke="url(#pattern-ribbon)"` in Painted mode, a fill of the Strand's `RibbonBody` pieces in True mode. A Region pattern fills every non-outer `RegionFill` (after its Region colour, if any). Translucent ink and any Region pattern force True mode (`Warning::ModeForced` "translucent pattern ink" / "region pattern"), because a Painted halo would show as a hole in a pattern underneath or double a translucent one where redraws overlap.
- **Bevel** `{ depth ∈ [0, 1], steps ∈ 1..=8 }`: `steps` concentric opaque strokes of the strand colour, widths `r_k = (n − k)/n` of the body width, toned `depth·(−0.5 + 1.1·(1 − r_k²))` (towards black below 0, white above; `tone`) — dark edges, a light rounded middle. The gradient across a curved Ribbon that one SVG gradient cannot give, offline-friendly and cutter-safe in structure. Opaque bands are what keep Painted mode exact: a pass-2 redraw paints the same colour on the same pixels as pass 1, so overlapping redraws never accumulate.
- **3D look** `{ shadow, highlight ∈ [0, 1], levels ∈ 1..=8 }`: the 2.5D lift of 02 §6.12 (`lift_paths` with `h = 2`, so `z ∈ [−1, 1]`, step `w/4`) indexed in a grid (`LiftIndex`); every effect path is resampled at that step, each sample takes the height of the nearest lift sample of its Strand moving the same way (`|cos| ≥ 0.3`, so a Strand crossing itself reads the right passage), the height is quantised to `round(z·levels)`, and the path is cut where the level changes. Each level `ℓ` shifts every band's tone by `shadow·ℓ/levels` below 0 and `highlight·ℓ/levels` above: under passes darken into the gap, over passes lighten. Without a bevel the 3D look draws one full-width band per non-zero level. Butt caps between levels; Painted pass 1 draws effects on the whole Centreline after the bodies (op `PaintedEffects`, group `pass-shade`), pass 2 on each extended over redraw after its body (`pass-over-shade`), True mode on each Strand's run after the bodies (`TrueEffects`).
- **Regions** come from geometry: `knotwork_geom::region_fills` / `with_region_fills` (02 §5 note) add the `RegionFill` items (the bounding box minus the untrimmed Ribbons, outer component removed, each matched to a `RegionInfo` by its centroid). Callers add them when the Style uses Region colouring or a Region pattern (the CLI and the app do), which also makes Region colouring draw (before, render only warned `NoRegionGeometry`).

### 6.11 Layered export and mock previews (M5-08, M5-10)

**Layered** (`layered_images`): the Finished View in **True** mode (Painted halos cannot be split into layers), its items grouped into full-canvas layers, bottom first — `background` (the Style's, a flat fill), `regions`, `outline` (kerbs, kerb caps and ends, separators, glyph edges), one `fill #rrggbb` per strand colour in order of appearance, `shading` (effects), `marks`; then two **hidden** layers: `stencil-line` (the Scene's `RibbonEdge`s — broken Centrelines for a Painted Scene — stroked black at `LayeredOptions::stencil_line_mm`, default 0.35 mm) and `guides` (the Construction sheet's dots and Break bars without bands, moved onto the canvas). Each layer is its items rasterised alone over transparency at the same size (`list_to_image` of a subset list — group paints still hold for any subset); the composite is the visible layers alpha-composited and equals the True render to anti-aliasing (tested < 1 % of pixels off by more than 3/255). `layer_pngs` names them `NN-name.png` (`01-background.png`, `03-fill-e69f00.png`, …). **PSD** (`write_psd`, no feature): version 1, RGB, 8 bits, 4 channels; one `ResolutionInfo` (0x03ED) resource with the dpi; layer records with the tight bounds of the non-transparent pixels, channels −1 (alpha), 0, 1, 2 each PackBits-compressed with per-row counts, blend `norm`, opacity 255, flag bit 1 for hidden layers, the name as a Pascal string padded to 4 (ASCII, `?` elsewhere) and in full as `luni`; an empty global mask; the composite RLE-planar. Deterministic. Checked by a minimal reader in the tests (header, resources, records, channel lengths, pixels inside and transparency outside the bounds, the composite) and opened by macOS ImageIO (`sips`); not yet tried in Photoshop, Procreate or GIMP.

**Painted wall** (`wall_preview`, no feature): the Finished drawing rendered over transparency (`to_image`) placed on plaster with a margin (default 10 mm). Plaster height = 0.7 fbm(3 mm lumps, 3 octaves) + 0.3 fbm(0.3 mm grit); its slope towards the top-left light shades wall and paint alike (`1 + texture·(0.6·slope + 0.12·(h − ½))`); the paint is sampled bilinearly at a position displaced by up to `roughness_mm` (wandering brush edges) and thinned by up to `patchiness` where a third noise is high (dry brush). Noise is an integer hash of the lattice point (SplitMix-style), smoothstep-interpolated, so previews are identical on every platform. The stitched and engraved previews are fab's (04 §6.7, §6.5 notes): they need the chart model and the heightmap.

### 6.9 Determinism and size

Emission is sorted: layers in fixed order; passes in the order of §6.1/§6.2; strands by StrandIdx; crossings by CrossingIdx; regions by RegionIdx; construction dots by (y, x) in doubled grid coordinates. `BTreeMap` everywhere a map reaches output; no `HashMap`, no float formatting from `Display` (a fixed 3-decimal formatter rounds half away from zero and strips zeros). No timestamps or versions in output except the opt-in `generator` string in `<desc>` (tests pass `generator: None`).

Budget: 20×20 Plait, Finished, Painted, Ribbon with one kerb, Inkscape flavour, pretty — **< 200 KB**. Estimate: 760 Crossings × 3 redraw paths × ~45 B ≈ 103 KB; 20 strands × 2 passes × (76 `L` segments × 16 B + 4 border cubics × 50 B) ≈ 56 KB; ids and groups ≈ 20 KB; total ≈ 180 KB. True mode target **< 400 KB**; Skeleton `under_gap: None` **< 40 KB**. `<use>` could remove the second strand pass (open question 2) but is forbidden in fabrication mode and gains nothing for redraws, so it is not used in v1. DisplayList memory: ≤ 3 × SVG byte size.

## 7. Implementation decisions

- **One builder, two writers.** `display_list` is the only place that knows Views, modes, colouring and order; `write_svg` and the app's `rsx!` mapping are decision-free serialisers. A draw-order change is one function and appears in both outputs.
- **`d` strings are formatted once**, in the builder (`BezPath` → `String`, 3 decimals, origin shift); the writer copies them. That is what makes "app shows what export contains" a byte-level guarantee and keeps 05's `geometry_crc32` independent of pretty/compact mode.
- **Hand-written XML emitter** over `core::fmt::Write` into a `String` (TR-04; research-rust-dioxus-stack §4 advises against the slow-moving `svg` crate). The builder computes attribute hoisting (group paint = intersection of children's paint); the writer only escapes `& < > "` and indents.
- **Render owns no geometry.** No offsets, intersections, trimming or booleans; `kurbo` is used only for arc length, end tangents (ε) and `subsegment` (animation). Geometry a View lacks is `Error::MissingRole`, never a local computation — 02 owns Scene correctness and S2 tests it.
- **Painted is default because it is cheap; True is the truth.** Three short strokes per Crossing, no polygon fills, 60 fps in the DOM on 20×20. True is forced wherever painting could lie (§6.1); pixel parity on Screen is a test (§8), not an assumption.
- **ε = o/√2 is a constant.** The sources use ad-hoc pixel values (1.5/√2 px, `outlineW`); tying it to outline width makes it resolution-independent and zero when there is nothing to cover.
- **No text, ever.** Scale-bar and mark labels use a built-in single-stroke font (12 glyphs, 0.25 mm polylines): no `fontdb` in the raster path, cutter-safe, font-independent PNG goldens. *Amended (ADR 0010/0011, 2026-10-28):* no text in anything a machine receives, in any SVG or raster, or in a page the app previews as a drawing (Print, Transfer sheet, dot grid); PDFs for reading â the worksheet, and in turn the chart key pages and the box wrap â set their text in the bundled Atkinson Hyperlegible Next through krilla (`knotwork_fab::Typeface::Embedded`, `knotwork-fonts`), the stroke font the visual fallback for a character it lacks (`â¡`). The marks here are unchanged.
- **`no_std + alloc` without `raster`/`anim`**; `resvg`/`usvg`/`tiny-skia`, `png`, `gif`, `qrcode` sit behind features and `std`.
- **Palettes by name in the Document, by value here.** Changing a built-in list is a minor-version visual change noted in the changelog; `Custom` is the escape hatch.
- **Warnings, not errors**, for anything a user can fix (palette exhausted, low contrast, orphan override, mode forced) — 00 §4.
- **Incremental.** A 200×200 grid (~79 000 Crossings) exceeds 16 ms, so `DisplayListBuilder::new(scene, view, style, opts)?` then `step(budget_items) -> Progress` / `finish() -> Result<DisplayList>`; `display_list` drains it. The app uses `step()`. *Implementation note (M1, 2026-10-26):* the budget is in **items**, not layers/passes: a unit is one list item built from one Scene item (a Crossing's redraw, a Region, a mark), one Scene item of a per-Strand item (a body, kerb or run counts every Scene item it is made from), or about eight path elements of `d` formatting — long paths are formatted across several steps; True-mode edges and kerb ends are computed whole for one Strand at a time. A budget of one or two thousand gives ≈ 1–2 ms slices on 200×200.
- **Wrapped backend.** `resvg` calls live behind a small `raster` module so `vello_cpu` (research §4) could replace it without touching builder or writer.

## 8. Testing decisions (seam S3, render part)

Fixtures live in `docs/spec/fixtures/<format_version>/<name>/` (09 §2) as Scene JSON produced by 02 (S2 goldens) so render tests do not re-run core/geom: `plait-2x3`, `plait-20x20`, `frame-5x7-breaks`, `free-triangle-trefoil`, `annulus-1x3-trefoil`, `open-border-4x4`, `stencil-plait-4x4-pet190` (with Frame/Window/Bridge/Island roles from 04) — names as in 09 §2.

- **Golden SVG.** `insta` snapshots of `to_svg` for each fixture × View (Finished Painted, Finished True, Skeleton None, Skeleton Break, Construction with and without bands, X-ray dashed, Stencil preview) × StrokeStyle (Ribbon, DoubleLine, Stacked×3, Centreline) × flavour (Plain, Inkscape). Snapshots are reviewed diffs; any byte change must be intentional.
- **PNG pixel identity.** `to_png` at 96 and 300 dpi for `plait-2x3` and `frame-5x7-breaks`, opaque and transparent; decoded RGBA compared byte-for-byte against committed PNGs; the job runs on Linux, macOS and `wasm32-wasip1` via `wasmtime` in CI (`resvg` reproducibility is the premise; this test is the proof).
- **Painted-vs-True parity (Screen).** For each fixture, rasterise Finished Painted and Finished True at 300 dpi on an opaque white background; assert ≥ 99.5 % of pixels equal and every differing pixel lies within 2 px of an over-segment end or a kerb edge (anti-aliasing seams), never inside a gap. Guards §6.1's halo width against §6.2's trimming.
- **Forbidden constructs (fabrication mode).** For every fixture, `to_svg` with `fabrication: true` and a LightBurn-style `LayerColourMap`: parse with `roxmltree`; assert no element or attribute from the §6.5 forbidden list; `viewBox` origin `0 0`; every `<path>` ancestor chain includes a layer group with the map's `stroke`/`stroke-width`; `fill-rule="evenodd"` present on the stencil compound path; missing map entry → `Error::MissingLayerColour`.
- **Structure and ids.** `strand-N` count == `scene.strands.len()`; `crossing-N` count == `scene.crossings.len()` in Painted; Skeleton `under_gap: None` path count == strand count (R11, 06 B11); ids unique; `<title>` as first element child of each strand group; root `<title>`/`<desc>` present when `a11y`, absent otherwise; `xml:lang` reflects `lang`.
- **Determinism.** Render each fixture 3× in one process and once in a fresh process; all outputs identical. Property test (`proptest`): random Finished options (palette, kerbs ≤ 4, background) → `to_svg` twice → equal. Pretty vs compact output parse to identical trees and identical `geometry_crc32` (05 §6.4).
- **Size budgets.** `plait-20x20` Finished Painted Inkscape pretty < 200 KB; True < 400 KB; Skeleton None < 40 KB; assert in CI with a 5 % slack warning threshold.
- **Colouring.** PerBraid: for every Crossing, `colour[over] ≠ colour[under]` when `over ≠ under` (fixture `frame-5x7-breaks` has 2 braids); palette-exhaustion warning on a synthetic 12-strand pairwise-crossing Scene; PerStrand stability: `plait-20x20` vs the same with one Break toggled share colours for every strand whose fingerprint is unchanged. Contrast: every `HighContrast` entry ≥ 3:1 against `#ffffff` **or** `#000000` (the better of the two; `#ffffff` and `#ffd700` fail against white); `check_contrast` flags `#f0e442` on white (ratio ≈ 1.3).
- **Hit testing.** On `plait-2x3`: a point on a strand centreline → `Strand`; at a Crossing point → `Crossing` (topmost); at a Pivot in Construction view → `Pivot`; outside bounds → `None`.
- **Raster limits.** 1 000 mm at 600 dpi → `Error::RasterTooLarge`; `pHYs` chunk equals `round(dpi/0.0254)`.
- **Animation (M6-04; `crates/render/tests/anim.rs`).** Frame count == `ceil(duration·fps) + hold`; first frame empty, last frame pixel-equal to the static Finished render; GIF decodes with a single global palette; APNG `acTL` frame count matches.

Not tested here: curve quality, offsets, trimming, cusps (S2, 02); Profile validation of the emitted SVG beyond the forbidden list (S3 in 04); DOM behaviour (07).

## 9. Out of scope

Curve families, ribbon offsets, gap trimming, cusps and Terminations geometry (02); PDF, DXF, 3MF, chart emitters and the tiling/page layout that *positions* scale bars and marks (04); Profile and Material presets and the Validation report (04); embedding payload codecs (05) — render only leaves the insertion point; SVG *import* (05, M5+); ~~mock previews, bevel/3D-look and pattern fills (FR-24/FR-23 "S")~~ — landed in M5-10 (§6.10, §6.11); Style presets and packs (FR-25, 05); DOM diffing, viewport culling and level-of-detail (07, TR-11); GPU or canvas rendering (`vello_gpu` is a future backend, research §4); fonts and real text; animation in M0 (open question 5; landed in M6-04, §6.8).

## 10. Open questions

1. **Default outline (kerb) width.** Proposed: `0.15·w` with a floor of `0.2 mm` and a ceiling of `0.6 mm` (celtic-knot-maker ≈ 0.15 w, research §E.4; hanzi 0.07 cell ≈ 0.18 w at its 0.38 cell ribbon). 02 holds the Quantity; this is the shipped Style preset value.
2. **`<use>` for repeated geometry.** Proposed: **no** in v1. It would save ~28 KB on a 20×20 by referencing the strand path for the kerb pass, but splits the `d` byte stream 05 checksums, is forbidden in fabrication mode anyway, and complicates attribute hoisting. Revisit if Border/Unit tiling (M4) makes repeated Units dominate file size.
3. **Colour-blind palette set.** Proposed: Okabe–Ito default, Tol Bright and High-contrast built in, `Greys` for print; no automatic CVD simulation in-app. Alternative: add Tol *Muted* (9 colours) for large strand counts.
4. ~~**PNG text chunk: `tEXt` vs `iTXt`.**~~ Closed by 05 §6.4 (review G10): follow 05 — `tEXt` keyword `knot:document`, ASCII payload; render emits neither and merely guarantees `IEND` is last and no other text chunks exist. If 05 moves to `iTXt` nothing changes here.
5. **Animation in M0.** Proposed: **no**. `frames`/`to_gif`/`to_apng` are specified so the DisplayList shape accommodates partial strands, but implementation waits for FR-26 (priority C). The `anim` feature does not exist in M0's `Cargo.toml`.
6. **Separator default colour/width** (DoubleLine). Proposed: `#000000`, `0.2 mm`, matching Edkins' "black line between edge and body"; Style preset may override.
7. **Strand `<title>` text for open strands.** Proposed: "Strand {N+1} (open)"; Terminations are otherwise invisible to a11y.
8. **Halo reach check.** Proposed: render trusts 02's Style constraint and does not verify that `w/2 + o + g` stays below half the minimum inter-crossing distance. Alternative: compute the minimum in `display_list` (cheap: one pass over Crossings) and emit `Warning::HaloOverlap`. Leaning towards adding the warning in M1.
