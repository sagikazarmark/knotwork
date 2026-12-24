# 04 — `knotwork-fab`: Purpose, Profile, Material → Artifact + Validation report

Status: v1.0 of the detailed specification. Terms are from `CONTEXT.md`; requirement IDs from `docs/archive/requirements/brief.md`; pipeline and crate rules from `00-architecture.md`; the Scene contract and geometry operations from `02-geom.md` §4.1, §5, §6.8–6.12; SVG and print helpers from `03-render.md` §4.2, §5; machine and material facts from `docs/archive/requirements/research-fabrication-export.md` (cited as *RFE*) and `docs/archive/requirements/stencil-rules-review.md` (cited as *SRR*). Values marked **V/S/C/U** carry the confidence grades of SRR §3. Anything not traceable to a source is marked "(derived)".

## 1. Problem statement

A Scene is correct geometry in millimetres, but no machine, printer, bureau or needle accepts a Scene. Each downstream world has its own file type, unit convention, layer vocabulary, forbidden constructs, size limits and physical minimums, and each punishes mistakes differently: a stencil whose background Regions are not bridged falls apart on the mat (RFE §2.4 "one-piece lattice"); a PDF printed with "fit to page" is silently 4 % small (RFE §7); a laser file whose cut and score layers share a colour is cut twice (RFE §2.1); a 3MF with an open edge is rejected by the slicer (RFE §5.1); a chart that distinguishes strands only by colour is unreadable in greyscale (UC-14).

The brief fixes the shape of the answer (FR-80a): *every export names a Purpose, and the Purpose selects one pipeline* — painted or True under-gap geometry, layer structure and colour map, units, which validation checks run, and which Purpose-specific settings are offered. Purposes are presets over one pipeline, not separate code paths (ADR 0003). Within a Purpose, a **Profile** carries the conventions of one program or machine (LightBurn, Glowforge, Cricut, Silhouette, Carbide Create, VCarve, generic) and a **Material** carries the physical limits of what is being cut, printed or stitched. The brief further requires (FR-62, FR-65, D16) that convention-grade numbers ship as *editable* presets with a "tested by" field and two short in-app calibrations, that validation is a report with locations and offered fixes rather than a refusal, and that fixes "enlarge, don't thin".

`knotwork-fab` is the crate that owns this: the preset schema and shipped data, the per-Purpose pipeline from Scene to bytes, the Validation engine, and the small set of fabrication-only geometry decisions (frame, bridges, islands, registration marks, cut order, kerf baking, V-bit depth, sweeps, stitch tiles) built on `knotwork-geom`'s operations. It must do so deterministically (TR-24), with presets and validation usable under `no_std` (00 §2), and without ever depending on `knotwork-format`, `knotwork-platform` or the app.

## 2. Solution

`knotwork-fab` exposes one entry point, `export(scene, purpose, profile, material, settings) -> Result<Artifact>`, that dispatches on the Purpose to one of seven emitters, all of which share three stages:

1. **Prepare** — take the Scene (already in the geometry mode `knotwork_geom::mode_for(purpose, style)` produced, 02 §5), add fabrication geometry with geom operations (frame rectangle, pencil inset via `apply_offset`, kerf via `apply_offset`, bridge metrics via `bridges`, island graph via `true_geometry(..).with_islands(frame)`, lift via `lift`), and place marks (positions chosen here, drawn by `knotwork_render` print helpers, 03 §5).
2. **Validate** — run the check registry for (Purpose, Profile, Material) over the prepared geometry and produce a `ValidationReport` of `Issue`s, each with a `Location` and zero or more `Fix`es. Validation never returns `Err` for a user-fixable problem (00 §4).
3. **Emit** — serialise to the Profile's format: SVG through `knotwork_render::to_svg` with `SvgOptions { fabrication: true, layer_colours: Some(profile.layer_colours.clone()) }` (03 §4.2); the Scene passed to render is `knotwork_geom::scene_with_items(base, fab_items, bounds)` (02 §5) so Frame/Window/Bridge/Mark items are ordinary SceneItems; PDF through `krilla`; DXF through the `dxf` crate; meshes through `threemf`/`stl_io`; charts through the PDF path. The Artifact carries the bytes, the report, export notes, and the opaque embedding payload the caller obtained from `knotwork-format`.

The Purpose → pipeline table is normative (FR-80a):

| Purpose | Geometry mode (02 §5 `mode_for`) | Default Curve family (02 §6.3–6.4) | Layers emitted | Units | Checks run (§6.9 codes) | Settings exposed |
|---|---|---|---|---|---|---|
| **Screen** | Painted (True when transparency or Region fill) | Tangent Bézier | Strands, Regions, Construction (opt) | mm; px at `dpi` for PNG | C10 units, C15 round-trip, render contrast warnings | colouring, background, dpi, View |
| **Print** | Painted | Tangent Bézier | Strands, Regions, Construction, Marks | mm → PDF pt (×72/25.4) | C05 page fit/tiling, C10, C15 | Paper, margin 5, tiling on/off, overlap 10, crop marks, registration crosses, scale bar, mirror, construction grey %K, page map |
| **Transfer sheet** | Painted, lines only, no fills | Tangent Bézier | Strands (RibbonEdge or Centreline), Construction, Marks | mm → pt | as Print + T01 line weight ≥ 0.25 | line weight 0.25/0.35/0.5, edges-only / centreline-only, stop-cut ticks, grey %K or non-photo blue, depth annotations, mirror |
| **Cut stencil** | True | Arc-line | Cut (windows), Frame, Registration, Preview | mm | C01 islands, C02 bridge, S03 bridge length, C03 feature, S05 min piece (knife), S06 material↔cutter, S07 frame, C12 pencil sanity, S09 scale-to-legal, C09 budget, C06/C07/C08 open/dup/forbidden, C10, S12 notes | Material, cutter Profile, pencil offset, frame margin 15, registration kind, two-layer set, mat tiling, cut order, simplify tolerance |
| **Laser** | True | Arc-line | Cut, Score, Engrave, Registration (tool layer) | mm | C05 bed fit, C06 open, C07 dup, C03 feature/breathing, C04 min part, C11 layer map, C10, C01 (when cut-through stencil), kerf sanity | Profile, bed preset, kerf mode Baked\|Cam, kerf value, score under-gaps on/off, engrave fills, tabs note |
| **Plotter** | True (fill) or Centreline (pen) | Arc-line | Cut (or Draw), Registration | mm (+72-DPI note for Silhouette SVG) | C09 budget, C08 forbidden, C05 mat fit, C10, C06/C07 | mat preset, budget + simplify tolerance, Draw vs Cut, DXF flavour |
| **CNC** | True | Arc-line | OUTLINE, VCARVE, INLAY_F, INLAY_M | mm | C06/C07, C05 job size 610×610, N01 depth vs stock, C10 | V-bit angle 90/60/30, stock thickness, inlay glue gap, centreline stop, formats SVG/DXF |
| **Solid** | True + lift (02 §6.12) | Arc-line (Tangent Bézier allowed) | one mesh object (+ base band) | mm (3MF `unit="millimeter"`) | C13 manifold/orientation/volume, min wall/wire/detail/clearance, ring ID vs table, triangle budget | surface, cross-section, weave height, base band, ring size + system, size run, printability Material, format 3MF/STL/OBJ |
| **Chart** | stitch tiles on the Grid Source (not a Scene mode) | n/a | chart grid, symbols, backstitch, legend, page map | stitches ↔ mm via count | C14 chart dims, legend capacity, page overlap, greyscale distinctness | fabric count 11/14/16/18, cell/ribbon/gap in stitches, thread brand, backstitch, page size |

Where the table says "True", the emitter requires `scene.mode == GeometryMode::True` and returns `Error::WrongGeometryMode` otherwise — the caller re-lays-out with the right Purpose; fab never re-runs geom's layout.

Everything fabrication-specific but not Purpose-specific — fit-to-length and fit-to-field in millimetres, size runs, filename templates, calibration arithmetic — lives in two small modules (`fit`, `batch`) so that `knotwork-cli` (06 §6.14) and the app call the same code.

## 3. User stories

Acceptance criteria (AC) reuse the brief's use cases where one exists.

### Print and transfer (UC-05, FR-60, FR-61)

- **F01 Print at 100 %.** As Tamás, I export an A4 PDF of my knot. AC: the PDF is vector; the MediaBox is exactly 595.276 × 841.890 pt; a 100 mm scale bar with 10 mm ticks appears on every page; the page carries the text "Print at 100 % / Actual size — do not fit to page"; a printed bar measures 100 ± 0.5 mm (UC-05).
- **F02 Choose paper.** As Anne, I pick A4, A3, Letter, Legal or Tabloid and a printable margin. AC: all five presets exist with the mm sizes of RFE §11; margin default 5 mm; a custom size in mm or in is accepted (FR-60).
- **F03 Tile a poster.** As Ingrid, I print a 600 × 400 mm knot on A4. AC: tiles overlap 10 mm; crop marks and registration crosses coincide across adjacent tiles when overlaid; every tile is numbered "row-col" and "n of N"; page 1 is a page map (UC-05).
- **F04 Never auto-scale.** As any user, I expect the PDF to refuse to fit. AC: if the design exceeds the printable area and tiling is off, validation emits an *error* (C05) with fixes "enable tiling" and "choose A3"; the emitter never scales (UC-05).
- **F05 Mirror for transfer.** As Rhiannon, I mirror the whole sheet for iron-on transfer. AC: geometry is mirrored about the vertical axis of each page; the scale bar and instruction text are not mirrored (RFE §7).
- **F06 Construction lines in grey.** As Anne, I print the Construction sheet with dots and breaks in light grey. AC: a `grey_k` percent (default 15, 03 §4.2) sets the grey; a `non_photo_blue` option replaces it for scanning.
- **F07 Transfer-sheet line weights.** As Tamás, I export a transfer sheet for carving. AC: lines are exactly 0.25, 0.35 or 0.5 mm; no fills anywhere in the file; "edges only" or "centreline only" is selectable (FR-61).
- **F08 Stop-cut ticks.** As Tamás, I want ticks where the under Strand should stop. AC: at every Crossing a short tick is drawn perpendicular to the under Centreline at each Gap boundary, on the Marks layer (FR-61).
- **F09 Depth annotations.** As Tamás carving a 60° V-bit relief, I want depths printed beside the ribbon. AC: an annotation "d = 1.73 mm" appears once per Strand (or per Crossing on request) in the single-stroke font (03 §5 `stroke_text`), using §6.5's formula.

### Cut stencil (UC-06, UC-07, FR-62, FR-63, D5, D6, D16)

- **F10 Pick a Material preset.** As Bronwen, I pick `pet_190` for my Cameo. AC: the preset shows thickness 0.19 mm, min bridge 1.5 mm (C), min feature 1.0 mm (C), compatible cutters, confidence grade and an empty "tested by" field (SRR §3.1).
- **F11 Islands are errors with locations.** As Bronwen, I export a plait stencil with Gap 0 and no outline. AC: every enclosed Region is reported as an Island (C01) with a clickable centroid location; export is blocked until zero errors (UC-06).
- **F12 Fixes in the right order.** As Bronwen, I click Fix on a thin bridge. AC: the first offered fix is "scale design to ×s" with the new overall size shown against the mat; then "widen Gap at this crossing"; then "add bridge here"; then "merge island" — never "thin ribbon" (SRR §3.2 rule 4).
- **F13 Preset change re-validates.** AC: switching `pet_190 → pet_360` re-runs the checks in < 100 ms on a 10×10 stencil and the error list updates (UC-06).
- **F14 Pencil offset at export.** As Bronwen, I set 0.30 mm for a 0.5 mm pencil. AC: every window is inset by 0.30 mm in the exported file only; the preview shows both the design edge and the cut edge; the offset is refused with an error if ≥ half the smallest Gap (SRR §3.2 rule 5).
- **F15 Calibrate the pencil offset.** As Bronwen, I cut the 20 mm calibration square, trace it and type three measurements. AC: the wizard computes `(mean − 20)/2`, stores it on my Material preset with "tested by" and date (SRR §5).
- **F16 Registration for a repeating border.** As Bronwen, I export a 300 × 80 mm border stencil. AC: crosshair slots with 6 mm arms and slot width `max(1.0, min_feature)` sit in the frame at both ends exactly one repeat `L` apart; one asymmetry notch is present; the pencil-tick variant is a ⌀ 2.0 mm hole (SRR §3.3).
- **F17 Two-layer over/under set.** As Bronwen, I export overs and unders as two files. AC: identical registration slot positions in both; the junction overlap defaults to 0.75 mm; a composite painted preview is available (UC-07).
- **F18 Cricut path budget.** As Bronwen on Design Space, I export a 20×20 stencil. AC: if the file exceeds 5,000 paths, validation offers "simplify at 0.05 mm" and reports the resulting count; the export never contains `<text>`, `<clipPath>`, gradients or images (UC-06, RFE §1.1).
- **F19 Mat tiling.** As Bronwen, I cut a 700 mm border on a 12 in mat. AC: the stencil is split into frame-bearing sections ≤ 292 mm, each with numbered tabs and shared registration marks (FR-64).
- **F20 Cutter gates.** As Bronwen, I pick `ply_3` with the Cricut profile. AC: an error says "plywood is laser-only"; `vinyl_adhesive` with any laser Profile is an error "never laser PVC"; PET on a laser adds the note "cut one sheet at a time" (SRR §3.2 rules 8, §4 check 6).
- **F21 Knife Blade limits.** As Bronwen using a Knife Blade on 1.0 mm LDPE, AC: errors if thickness > 2.4 mm or width > 279 mm; a warning for any waste piece < 19 mm (SRR §3.1 hard constraints).
- **F22 Export notes.** AC: the Artifact's notes include "weed negatives" for plotter film and "tape all four sides, ≤ 11 in" for Knife Blade (SRR §4 check 12).

### Laser and plotter (UC-08, UC-09, FR-64, FR-66, FR-82, D7)

- **F23 Three LightBurn layers.** As Gareth, `knotwork render coaster.knot --profile lightburn --size 89mm --kerf 0.15`. AC: exactly three layers in the SVG, coloured `#FF0000`, `#0000FF`, `#000000` with LightBurn's labels; all cut paths closed; zero duplicate segments; mm `width`/`height` (UC-08).
- **F24 Kerf baked or left to CAM.** AC: with `--kerf 0.15` and `Baked`, outer contours grow by 0.075 mm and holes shrink by 0.075 mm; with `Cam` the geometry is untouched and a note says "set kerf 0.15 in LightBurn" (FR-66).
- **F25 Score the under-gaps or not.** AC: a toggle removes the `UnderPiece` boundaries from the Score layer so only Centrelines are scored (UC-08).
- **F26 Glowforge colours.** As Gareth on a Glowforge, AC: strokes are cuts, fills are engraves, each operation has its own colour, and the file is Plain SVG with no text (RFE §2.2).
- **F27 Silhouette DXF.** As Bronwen on Basic Edition, AC: the DXF header has `$ACADVER = AC1012`, `$INSUNITS = 4`; entities are only LINE, ARC and LWPOLYLINE; no blocks or groups; a note says Studio may ignore size (RFE §1.2, §10).
- **F28 Bed fit.** AC: a design larger than the Glowforge 279 × 495 mm bed (including kerf and marks) is an error with fixes "rotate 90°" and "tile" (RFE §12 check 5).
- **F29 One-piece check from the CLI.** As Gareth, `knotwork check --material ply3`. AC: JSON report with pieces, min bridge, islands and fixes; exit non-zero on errors unless `--force` (UC-09).
- **F30 Pen-plotter centrelines.** As Priya, AC: path count equals Strand count and vpype `linemerge` is a no-op (UC-20).

### CNC (UC-11, FR-68)

- **F31 V-carve layer.** As Gareth, AC: DXF layer `VCARVE` holds open polylines that stop at every under-crossing; Carbide Create imports them unchanged (UC-11).
- **F32 Depth report.** AC: for ribbon width `w` and bit angle θ the report prints `d = w/(2·tan(θ/2))`; a warning fires when `d > stock − 1 mm` (RFE §4, §11).
- **F33 Inlay pair.** AC: the female outline and the mirrored male outline, offset inward by the glue gap, correspond within 0.02 mm after offset (UC-11).
- **F34 Job size.** AC: a job over 610 × 610 mm warns "exceeds VCarve Desktop limit" (RFE §4).

### Solid (UC-10, UC-12, FR-69)

- **F35 A ring as a manifold 3MF.** As Ingrid, AC: one object; every edge shared by exactly two triangles; outward normals; `unit="millimeter"`; Title/Designer/Application metadata; the Knotwork document in a MustPreserve part (RFE §5.1).
- **F36 Inner diameter preserved.** AC: for ISO 52 the innermost surface measures ⌀ 16.55 ± 0.02 mm; width is measured along the surface (UC-10, UC-12).
- **F37 Silver printability.** AC: strand ≥ 0.8 mm wall, ≥ 1.0 mm wire, 0.3 mm detail, 0.3 mm clearance checked; a failing strand is located by Strand id (RFE §5.2).
- **F38 Size run with constant Gap.** AC: ISO 50–66 in 2 mm steps produces one Artifact each; Gap stays 2.0 ± 0.05 mm; strand count reported per size (UC-10).
- **F39 Weight estimate.** AC: the report gives `volume × density` in grams for the chosen material with the ≈ 3 % casting-shrink note (FR-69 C).

### Chart (UC-14, FR-70)

- **F40 Stitch chart PDF.** As Megan, AC: 14-count, cell 6, ribbon 2, gap 1, 3×12 plait → 18 × 72 stitches; bold lines every 10; centre arrows; legend with DMC codes and counts; finished size 3.3 × 13.1 cm (UC-14).
- **F41 Greyscale-safe.** AC: every Strand has a distinct symbol, not just a colour; no two symbols differ only in colour.
- **F42 Backstitch layer.** AC: backstitch follows the ribbon edges and breaks at every under-crossing.
- **F43 Fabric and pages.** AC: fabric table for 11/14/16/18 with 3 in margins; multi-page charts overlap one row with a page map.

### Cross-cutting (FR-65, UC-02, UC-03, UC-10)

- **F44 Fit a border to length.** As Rhiannon, 1,100 × 38 mm belt with buckle exclusions. AC: ≥ 2 integer repeat candidates within ±5 % stretch or with a spacer; closure within ±0.5 mm; sizes to 0.1 mm (UC-03).
- **F45 Fit to a field.** AC: given field, margin and strand width, ≥ 2 candidate cell counts with exact resulting size (UC-02).
- **F46 Validation is never a panic.** AC: any Scene, any Purpose/Profile/Material yields a report; property-tested.

## 4. Domain model

Rust-flavoured pseudocode. `no_std + alloc` for everything in this section; serde derives behind `serde`.

```rust
// ── Purpose, Profile, Material ─────────────────────────────────────────────
pub use knotwork_geom::Purpose;   // { Screen, Print, TransferSheet, CutStencil, Laser, Plotter, Cnc, Solid, Chart } — defined in 02 §4.1 (review 2026-10-24)

pub struct Profile {
    pub id: ProfileId,                       // "lightburn", "glowforge", "cricut", "silhouette_dxf", …
    pub label: FluentId,
    pub purposes: Vec<Purpose>,              // which Purposes this Profile serves
    pub format: Format,                      // primary file type
    pub alt_formats: Vec<Format>,
    pub layer_colours: knotwork_render::LayerColourMap,   // Layer → { label, stroke, stroke_width_mm (hairline 0.1), fill } (03 §4.2)
    pub dxf_layers: BTreeMap<Layer, DxfLayer { name: String, aci: u8 }>,   // DXF-only naming, separate from colours
    pub units: UnitDecl,                     // SvgMm { note_72dpi: bool } | DxfInsunits(4) | PdfPt | MeshMm
    pub forbidden: ForbiddenSet,             // clip, mask, pattern, text, image, gradient, transform, use, stroke_as_geometry
    pub budget: Budget,                      // { max_paths: Option<u32>, max_nodes: Option<u32>, simplify_start_mm: f64 }
    pub bed: Option<Bed>,                    // { w_mm, h_mm, label } — mat or bed
    pub kerf_default: KerfMode,              // Baked | Cam | None
    pub cut_order: CutOrder,                 // InnerFirst | SmallFirst | AsIs
    pub registration_output: RegOutput,      // Cut | ToolLayer | Omit
    pub dxf: Option<DxfFlavour>,             // R13Flat | R2000Layered
    pub cutter: Option<CutterLimits>,        // thickness/width/min piece/clearance gates
    pub notes: Vec<FluentId>,
}

pub enum Format { Svg, Png, Pdf, Dxf, ThreeMf, Stl, Obj, Json }
pub enum KerfMode { Baked, Cam, None }
pub enum DxfFlavour { R13Flat, R2000Layered }
pub struct CutterLimits {
    pub max_thickness_mm: Option<f64>,       // Cricut Knife Blade 2.4 (V)
    pub max_width_mm: Option<f64>,           // 279 (V)
    pub min_piece_mm: Option<f64>,           // 19 (V)
    pub clearance_mm: Option<f64>,           // Silhouette 1/2/3/5 by model (V)
    pub blade_exposure_mm: Option<f64>,      // Silhouette 1/2/3 by blade (V)
    pub laser: bool,                         // this Profile drives a laser
}

pub struct Material {
    pub id: MaterialId,                      // "pet_190", "ply_3", "silver_925", "aida_14", …
    pub label: FluentId,
    pub class: MaterialClass,                // Film | Sheet | Board | Vinyl | Metal | Polymer | Resin | Fabric | Paper
    pub thickness_mm: Option<f64>,
    pub min_bridge_mm: Option<Graded<f64>>,
    pub min_feature_mm: Option<Graded<f64>>,
    pub min_piece_mm: Option<Graded<f64>>,   // fall-through / disintegration
    pub max_bridge_length_mm: Option<Graded<f64>>,   // off unless Some
    pub bridge_k: f64,                       // 0.25; bridge ≥ max(min_bridge, k·width) (C)
    pub kerf_mm: Option<Graded<f64>>,
    pub laser: LaserPolicy,                  // Allowed | Only | Never
    pub cutters: Vec<ProfileId>,             // compatible cutter Profiles
    pub printability: Option<Printability>,  // Solid materials
    pub density_g_cm3: Option<Graded<f64>>,  // Solid weight estimate
    pub fabric: Option<Fabric>,              // Chart materials: { count_per_in, pitch_mm }
    pub pencil_offset_mm: Option<Graded<f64>>,   // user calibration lands here
    pub hidden: bool,                        // pp_sheet until tear-tested
    pub notes: Vec<FluentId>,
}
pub struct Graded<T> { pub value: T, pub confidence: Confidence, pub tested_by: Option<TestedBy> }
pub enum Confidence { Verified, Supported, Convention, Unverified }   // SRR §3's V, S, C, U (`Confidence::letter()`); serialised "verified" | "supported" | "convention" | "unverified"
pub struct TestedBy { pub who: String, pub date: Date, pub tool: String, pub protocol: Protocol }
pub enum Protocol { TearTest(TearRecord), PencilTrace(PencilRecord), KerfVernier { d_e_mm: f64 }, Other(String) }
pub struct Printability { pub min_wall_mm: f64, pub min_wire_mm: f64, pub detail_mm: f64, pub clearance_mm: f64, pub shrink_pct: Option<f64> }

// ── Print ──────────────────────────────────────────────────────────────────
pub struct Paper { pub id: PaperId, pub w_mm: f64, pub h_mm: f64, pub margin_mm: f64 /* 5 */, pub landscape: bool }
pub struct TilingSpec { pub enabled: bool, pub overlap_mm: f64 /* 10 */, pub crop_marks: bool, pub registration: bool, pub numbering: bool, pub page_map: bool }
pub struct PrintSpec {
    pub paper: Paper, pub tiling: TilingSpec, pub scale_bar: bool /* true */, pub mirror: bool /* false */,
    pub instruction: bool /* "Print at 100 %" */, pub grey_k: u8 /* 15 */, pub non_photo_blue: bool,
    pub view: View /* 03 §4.2 */, pub thumbnail: bool,
}
pub struct TransferSheetSpec {
    pub print: PrintSpec, pub line_mm: LineWeight /* W025 | W035 | W050 */, pub lines: TransferLines /* EdgesOnly | CentrelineOnly | Both */,
    pub stop_cut_ticks: bool, pub tick_mm: f64 /* 2.0 */, pub depth_annotations: Option<DepthAnnot> /* { bit_deg, per: Strand|Crossing } */,
}

// ── Cut stencil ────────────────────────────────────────────────────────────
pub struct StencilSpec {
    pub frame_margin_mm: f64 /* 15, min 10 */, pub pencil_offset_mm: f64 /* from Material or 0 */,
    pub registration: RegistrationKind /* None | CrosshairSlots { arm_mm: 6, slot_mm } | PencilTick { dia_mm: 2.0 } */,
    pub repeat_mm: Option<f64> /* L for Borders */, pub asymmetry_notch: bool /* true */, pub flip_set: bool,
    pub two_layer: Option<TwoLayerSpec> /* { overlap_mm: 0.75, shared_marks: true } */,
    pub cut_order: CutOrder, pub simplify_mm: Option<f64> /* 0.05 start */,
    pub mat_tiling: Option<MatTiling> /* { mat: Bed, tabs: bool } */,
    pub bridge_k: f64 /* from Material */, pub max_bridge_length_mm: Option<f64>,
}

// ── Laser / Plotter ────────────────────────────────────────────────────────
pub struct LaserSpec {
    pub bed: Bed, pub kerf: KerfMode, pub kerf_mm: f64, pub score_under_gaps: bool /* true */,
    pub engrave_regions: Option<RegionParity> /* A | B | Both */, pub stencil: bool /* cut-through: run C01 */,
    pub tabs_note: bool, pub rotate_to_fit: bool,
}
pub struct PlotterSpec { pub mat: Bed, pub mode: PlotterMode /* Cut | Draw */, pub budget: Budget, pub dxf: Option<DxfFlavour> }

// ── CNC ────────────────────────────────────────────────────────────────────
pub struct CncSpec {
    pub bit_deg: f64 /* 90 | 60 | 30 */, pub stock_mm: Option<f64>, pub outlines: bool, pub centrelines: bool,
    pub inlay: Option<InlaySpec> /* { glue_gap_mm: 0.05..0.1, default 0.05 } */, pub format: Format /* Svg | Dxf */,
}

// ── Solid ──────────────────────────────────────────────────────────────────
pub enum Surface { Flat, Cylinder { inner_dia_mm: f64, height_mm: f64 }, Torus { major_r_mm: f64, minor_r_mm: f64 }, Disc { outer_dia_mm: f64, hole_dia_mm: Option<f64> } }
pub enum CrossSection { HalfRound, D { flat_frac: f64 }, Flat { thick_mm: f64 }, RoundedRect { thick_mm: f64, r_mm: f64 } }
pub struct SolidSpec {
    pub surface: Surface, pub cross_section: CrossSection, pub weave_height_mm: f64, pub lift: LiftProfile /* 02 §6.12 */,
    pub base_band_mm: Option<f64>, pub ring_size: Option<RingSize>, pub size_run: Option<SizeRunSpec>,
    pub printability: MaterialId, pub bail: Option<BailSpec> /* { opening_mm: 4 } later */,
    pub format: Format /* ThreeMf | Stl | Obj */, pub max_triangles: u32 /* 500_000 */,
}
pub enum RingSystem { Iso, Us, Uk, DiameterMm }
pub struct RingSize { pub system: RingSystem, pub value: f64 }    // Uk: A=0 … Z=25, half sizes +0.5

// ── Chart ──────────────────────────────────────────────────────────────────
pub struct ChartSpec {
    pub fabric: MaterialId /* aida_14 */, pub cell_st: u8 /* 6 */, pub ribbon_st: u8 /* 2 */, pub gap_st: u8 /* 1 */,
    pub closed_ends: bool, pub thread: ThreadBrand /* Dmc | Anchor */, pub bold_every: u8 /* 10 */, pub centre_arrows: bool,
    pub backstitch: bool, pub paper: Paper, pub page_overlap_rows: u8 /* 1 */, pub margin_in: f64 /* 3 */,
    pub knitting: Option<KnitSpec> /* later: gauge or 4:5 */, pub beads: Option<BeadSpec> /* later */,
}

// ── Validation ─────────────────────────────────────────────────────────────
pub struct ValidationReport {
    pub purpose: Purpose, pub profile: ProfileId, pub material: Option<MaterialId>,
    pub size_mm: Size, pub summary: Summary, pub issues: Vec<Issue>, pub notes: Vec<FluentId>,
}
pub struct Summary { pub pieces: u32, pub islands: u32, pub min_bridge_mm: Option<f64>, pub min_feature_mm: Option<f64>,
    pub paths: u32, pub nodes: u32, pub open_paths: u32, pub duplicate_segments: u32, pub bed_fit: bool, pub scale_to_legal: Option<f64> }
pub struct Issue { pub code: CheckCode, pub severity: Severity /* Error | Warning | Note */, pub message: FluentMsg /* { id, args } */,
    pub location: Location, pub fixes: Vec<Fix> }
pub enum Location { Global, Point { x_mm: f64, y_mm: f64 }, Strand(StrandIdx), Crossing(CrossingIdx), Bridge { crossing: CrossingIdx, side: u8 },
    Island(u32), Region(RegionIdx), Path(u32), Page(u32), Layer(Layer) }
pub struct Fix { pub id: FixId, pub label_id: FluentId, pub params: Params, pub auto: bool /* false for geometry edits: AddBridge, MergeIsland */, pub action: FixAction }   // M2: label split into label_id + params, as serialised (§6.9, 05 §6.8)
pub enum FixAction {
    ScaleToLegal { s: f64, new_size_mm: Size }, WidenGap { crossing: CrossingIdx, to_mm: f64 }, AddBridge { island: u32, at: Point, width_mm: f64 /* M2: no dir — the rectangle runs from `at` to the nearest Frame-connected material */ },
    MergeIsland { island: u32 }, SimplifyPaths { tol_mm: f64 }, RotateToFit, EnableTiling, ChoosePaper(PaperId), AutoClose { tol_mm: f64 },
    RemoveConstruct(Construct), RemoveDuplicate { path: u32 }, SwitchProfile(ProfileId), SwitchMaterial(MaterialId), SetPencilOffset(f64), SetKerfMode(KerfMode),
    ReduceDepth { bit_deg: f64 }, ThickenStrand { to_mm: f64 }, WidenGapAll { to_mm: f64 }, SplitPages, Ignore, SetFrameMargin(f64) /* M2 */,
}

// ── Artifact ───────────────────────────────────────────────────────────────
pub struct Artifact {
    pub format: Format, pub mime: &'static str, pub ext: &'static str, pub bytes: Vec<u8>,
    pub report: ValidationReport, pub pages: Option<u32>, pub notes: Vec<FluentId>,
    pub embedding: EmbedState,               // Deferred (SVG/PNG: caller injects via knotwork-format) | Embedded { where: EmbedSlot }
    pub parts: Vec<ArtifactPart>,            // two-layer sets, mat tiles, size runs: { name_suffix, bytes, report }
}
pub enum EmbedSlot { PdfAttachment, ThreeMfMustPreservePart, DxfComment999 }

// ── Batch ──────────────────────────────────────────────────────────────────
pub struct BatchSpec { pub template: FilenameTemplate, pub sizes: Option<SizeRunSpec>, pub rings: Option<RingRunSpec>, pub keep: Keep /* Gap | Width | Cells */ }
pub struct SizeRunSpec { pub sizes: Vec<Length> }
pub struct RingRunSpec { pub system: RingSystem, pub from: f64, pub to: f64, pub step: f64 }
pub struct FilenameTemplate(Vec<Piece>);     // grammar in §6.10
```

Shipped preset ids (embedded JSON, §7):

- **Profiles**: `screen`, `print`, `transfer`, `generic_svg`, `generic_dxf2000`, `lightburn`, `glowforge`, `xtool` (alias of `lightburn`), `cricut_12x12`, `cricut_12x24`, `cricut_knife`, `silhouette_svg`, `silhouette_dxf`, `ponoko`, `carbide_create`, `vcarve`, `easel`, `mesh_3mf`, `mesh_stl`, `mesh_obj`, `chart_pdf`.
- **Materials — stencil/laser** (SRR §3.1; RFE §11): `pet_100`, `pet_190` (plotter default), `pet_250` (durable default), `pet_360`, `petg_laser`, `pp_sheet` (hidden), `ldpe_1000`, `lldpe_1600`, `lldpe_3200`, `ply_3`, `acrylic_3`, `vinyl_adhesive`, `card_diode` (kerf 0.06).
- **Materials — solid** (RFE §5.2): `silver_925`, `brass_tin`, `pa12_sls`, `resin_sla` (U).
- **Materials — chart** (RFE §6): `aida_11`, `aida_14`, `aida_16`, `aida_18`.
- **Papers** (RFE §11): `a4`, `a3`, `letter`, `legal`, `tabloid`.
- **Beds** (RFE §11): `glowforge_perf` 279×495, `aura` 305×305, `generic_12x20` 305×508, `cricut_12x12` 292×292, `cricut_12x24` 292×595, `cricut_joy` 114×165 (U), `cameo_12x12`, `cameo_12x24` (U), and `vcarve_desktop` 610×610 (the VCarve Desktop 24 × 24 in job limit of §6.5, as a bed so C05 can check it).
- **Tools** (M2-14, FR-67; check K01 in §6.9): `swivel_knife`, `beveller_3`, `v_tool_60_6`, `gouge_8`, `gouge_6`, `pyrography_pen`.

**Implementation notes (M2, 2026-10-26).** *(a) Shipped set.* `knotwork-fab` ships 20 Profiles: the 17 above that are not Solid/Chart (`screen`, `print`, `transfer` and `ponoko` included) plus `generic_laser`, `generic_plotter` and `generic_cnc` (the generic Profiles 06 §5.1 already names); `mesh_3mf`, `mesh_stl`, `mesh_obj` and `chart_pdf` arrive with M4. The 13 stencil/laser, 4 Solid and 4 Chart Materials and the 9 Beds above ship as listed, as Rust `static` data (see §7); the Solid printability and Chart Materials are data only until M4. *(b) Tools.* `Tool { id, label, kind: ToolKind, width_mm, angle_deg, min_width_mm, min_gap_mm, min_radius_mm: Option<Graded<f64>>, notes }` with `shipped_tools()`, `shipped_tool(id)` and `tool_issues(scene, tool)` (K01); most values are the personas' own practice and graded U or C. Tool presets have their own preset kind (`*.tool.json`, 05 §6.5) and the CLI flag `--tool` (06 §5.1). *(c) Confidence* uses full variant names (above); `Graded::new(value, confidence)`; `Confidence::letter()` gives the SRR letter.

## 5. Interfaces

Rust-flavoured pseudocode. Milestones: **M1** = Print/Transfer PDF, presets, validation engine, fit helpers; **M2** = Cut stencil, Laser, Plotter, DXF, kerf, batch, calibration (lands with 03 §5 M2 print helpers and 02 §5 M2 `bridges`/`apply_offset`); **M4** = CNC, Solid, Chart (with 02 §5 M4 `lift`). Functions without a feature note are `no_std + alloc`; emitters are `std` behind `pdf`, `dxf`, `mesh`.

```rust
// ── Entry points ────────────────────────────────────────────────────────────
pub struct ExportSettings { pub print: Option<PrintSpec>, pub transfer: Option<TransferSheetSpec>, pub stencil: Option<StencilSpec>,
    pub laser: Option<LaserSpec>, pub plotter: Option<PlotterSpec>, pub cnc: Option<CncSpec>, pub solid: Option<SolidSpec>, pub chart: Option<ChartSpec>,
    pub embedding: Option<EmbeddingPayload> /* opaque bytes + mime from knotwork-format */, pub force: bool, pub labels: Labels /* knotwork_fab::Labels { print_at_100, scale_bar, tile, page_of, page_map, title } — page strings; the SVG strings are knotwork_render::Labels (03 §4.2) */ }

pub fn export(scene: &Scene, purpose: Purpose, profile: &Profile, material: Option<&Material>, settings: &ExportSettings) -> Result<Artifact, Error>;   // M1
    // Err only for: WrongGeometryMode, UnsupportedPurposeForProfile, MissingSetting, FeatureDisabled, Blocked(report) when !force and errors exist, Internal
pub fn validate(scene: &Scene, purpose: Purpose, profile: &Profile, material: Option<&Material>, settings: &ExportSettings) -> ValidationReport;        // M1
    // never Err, never panics; runs prepare + check registry; identical to the report inside export()
pub fn apply_fix(fix: &Fix, scene: &Scene, settings: &ExportSettings) -> FixOutcome;                                                                      // M2
    // FixOutcome::{ Settings(ExportSettings) | Geometry(FabGeometry) | DesignEdit(DesignDelta) | Unapplicable(FluentMsg) }
    // DesignDelta (scale, gap change) is returned for the caller to apply upstream — fab never mutates a Design (00 §1)

// ── Print (feature "pdf") ───────────────────────────────────────────────────
pub fn print_pdf(scene: &Scene, style: &Style, spec: &PrintSpec, labels: &Labels) -> Result<Artifact, Error>;              // M1
pub fn transfer_pdf(scene: &Scene, style: &Style, spec: &TransferSheetSpec, labels: &Labels) -> Result<Artifact, Error>;   // M1
pub fn tile(bounds: Rect, paper: &Paper, tiling: &TilingSpec) -> Tiling;        // { tiles: Vec<Tile { row, col, scene_rect, page_origin }>, cols, rows }; pure, M1
pub fn page_marks(tile: &Tile, tiling: &TilingSpec, scale_bar: bool) -> Vec<DisplayItem>;   // positions chosen here, drawn with 03 §5 helpers; M1

// ── Cut stencil (M2) ────────────────────────────────────────────────────────
pub fn stencil(scene: &Scene, spec: &StencilSpec, material: &Material, profile: &Profile) -> Result<StencilGeometry, Error>;
    // StencilGeometry { frame: Polygon, windows: Vec<Polygon>, bridges: Vec<BridgeMetric>, islands: Vec<Island>, marks: Vec<Mark>, pieces: Vec<Piece>, cut_order: Vec<u32> }
// islands are NOT computed here: geom owns `Scene.islands: IslandGraph` with `MaterialPiece { polygon_idx, area_mm2, centroid, touches_frame, nearest_material }` (02 §4.3, §6.8); fab reads them and derives `bridge_candidates` in 6.3
pub fn two_layer(scene: &Scene, spec: &StencilSpec, material: &Material, profile: &Profile) -> Result<(StencilGeometry /* overs */, StencilGeometry /* unders */), Error>;
pub fn mat_tiles(geom: &StencilGeometry, mat: &Bed, spec: &StencilSpec) -> Vec<StencilGeometry>;
pub fn simplify(geom: &mut StencilGeometry, tol_mm: f64) -> (u32 /* paths */, u32 /* nodes */);

// ── Laser / Plotter (M2) ────────────────────────────────────────────────────
pub fn laser_layers(scene: &Scene, spec: &LaserSpec, profile: &Profile, material: Option<&Material>) -> Result<Layered, Error>;   // Layered { cut, score, engrave, registration: Vec<Path> }
pub fn laser_svg(scene: &Scene /* built via knotwork_geom::scene_with_items */, profile: &Profile, opts: &SvgOptions) -> Result<String, Error>;   // via knotwork_render::to_svg with fabrication=true
#[cfg(feature = "dxf")] pub fn laser_dxf(layered: &Layered, flavour: DxfFlavour, tol_mm: f64) -> Result<Vec<u8>, Error>;         // uses knotwork_geom::to_arc_polyline
pub fn bake_kerf(layered: &Layered, kerf_mm: f64) -> Result<Layered, Error>;   // apply_offset(KerfOuter, kerf/2); Err if a hole would vanish
pub fn bed_fit(bounds: Rect, bed: &Bed, kerf_mm: f64, marks: &[Mark]) -> BedFit;   // Fits | FitsRotated | Exceeds { by: Size }

// ── CNC (M4) ────────────────────────────────────────────────────────────────
pub fn cnc_outlines(scene: &Scene) -> Vec<Polygon>;                              // closed RibbonBody outlines, shared edges once
pub fn cnc_centrelines(scene: &Scene, spec: &CncSpec) -> Vec<Polyline>;         // open, stopped at under-crossings (§6.5)
pub fn vbit_depth(width_mm: f64, bit_deg: f64) -> f64;                           // w / (2·tan(θ/2))
pub fn cnc_inlay(scene: &Scene, spec: &InlaySpec) -> Result<(Vec<Polygon> /* female */, Vec<Polygon> /* male, mirrored */), Error>;
#[cfg(feature = "dxf")] pub fn cnc_dxf(scene: &Scene, spec: &CncSpec) -> Result<Vec<u8>, Error>;   // layers OUTLINE/VCARVE/INLAY_F/INLAY_M, R2000Layered

// ── Solid (M4, feature "mesh") ──────────────────────────────────────────────
pub fn solid_mesh(scene: &Scene, spec: &SolidSpec, material: &Material) -> Result<Mesh, Error>;   // Mesh { vertices, triangles, volume_mm3, bbox, manifold: ManifoldReport }
pub fn manifold_check(mesh: &Mesh) -> ManifoldReport;    // { edges_non_2: u32, inconsistent: u32, inward: bool, volume_mm3: f64, ok: bool }
pub fn mesh_3mf(mesh: &Mesh, meta: &MeshMeta, embedding: Option<&EmbeddingPayload>) -> Result<Vec<u8>, Error>;
pub fn mesh_stl(mesh: &Mesh) -> Vec<u8>;  pub fn mesh_obj(mesh: &Mesh) -> Vec<u8>;
pub fn ring_inner_diameter(size: RingSize) -> f64;                               // §6.6 formulas; exact to f64
pub fn ring_size_from_diameter(d_mm: f64, system: RingSystem) -> f64;           // inverse, unrounded
pub fn size_run(spec: &RingRunSpec) -> Vec<RingSize>;                           // inclusive, step > 0
pub fn weight_g(volume_mm3: f64, density_g_cm3: f64) -> f64;

// ── Chart (M4, feature "pdf") ───────────────────────────────────────────────
pub fn chart(source: &GridSource, knot: &Knot, spec: &ChartSpec, fabric: &Material) -> Result<ChartModel, Error>;   // ChartModel { cols_st, rows_st, cells: Grid<Symbol>, backstitch: Vec<Segment>, legend: Vec<LegendRow>, pages: Vec<ChartPage>, finished_mm: Size, fabric_cut_mm: Size }
pub fn chart_pdf(model: &ChartModel, spec: &ChartSpec, labels: &Labels) -> Result<Artifact, Error>;

// ── Fit (M1) ────────────────────────────────────────────────────────────────
pub fn fit_to_length(target_mm: f64, exclusions: &[Exclusion], unit: &UnitRepeat, candidates: &[knotwork_core::FitCandidate] /* from knotwork_core::fit_border (01 §5) */, stretch_pct: f64 /* 5 */) -> Vec<LengthFit>;
    // LengthFit { repeats, cell_mm, resulting_mm, stretch_pct, spacer_mm: Option<f64>, closes_within_mm }
pub fn fit_to_field(field: Size, margin_mm: f64, width: Quantity, candidates: &[(u32, u32)] /* cols, rows */) -> Vec<FieldFit>;
    // FieldFit { cols, rows, cell_mm, resulting: Size, slack: Size }  — sizes to 0.1 mm

// ── Calibration (M2) ────────────────────────────────────────────────────────
pub fn calibrate_pencil_offset(measured_mm: &[f64] /* ≥ 3 */, nominal_mm: f64 /* 20 */) -> Result<f64, Error>;   // (mean − nominal)/2
pub fn tear_test_result(record: &TearRecord) -> TearOutcome;    // { min_bridge_mm: 1.25 × smallest surviving, max_bridge_length_mm }
pub fn record_test(material: &mut Material, field: GradedField, protocol: Protocol, who: &str, date: Date, tool: &str);

// ── Presets (M1) ────────────────────────────────────────────────────────────
pub fn shipped_profiles() -> &'static [Profile];  pub fn shipped_materials() -> &'static [Material];  pub fn shipped_papers() -> &'static [Paper];  pub fn shipped_beds() -> &'static [Bed];
impl TryFrom<knotwork_format::ProfileDto> for Profile; impl TryFrom<knotwork_format::MaterialDto> for Material;   // 05 §5 parses; fab validates and converts (no JSON parsing in fab)
pub fn merge_material(base: &Material, overrides: &MaterialPatch) -> Material;   // user edits over shipped; confidence of edited fields becomes U unless tested_by is set
pub fn check_registry(purpose: Purpose, profile: &Profile, material: Option<&Material>) -> Vec<CheckId>;   // which checks will run (for the GUI's checklist)

// ── Batch (M2) ──────────────────────────────────────────────────────────────
pub mod batch {
    pub struct SizeBase { pub cell_mm: f64, pub cols: u32, pub rows: u32, pub width_mm: f64, pub gap_mm: f64, pub surface_dia_mm: Option<f64> }   // numbers only: fab must not depend on knotwork-format
    pub fn size_run(base: &SizeBase, sizes: &[Length], keep: Keep) -> Vec<SizeStep>;   // SizeStep { requested, cell_mm, cols, rows, width_mm, gap_mm, resulting_mm }; the CLI/app rewrites the Document's Source/Style from each step
    pub fn size_run_cells(base_cell_mm: f64, base_cols: u32, base_rows: u32, target: Length, keep: Keep) -> SizeStep;   // { cols, rows, cell_mm, width_mm, gap_mm }
    pub fn ring_run_cells(base_cell_mm: f64, base_cols: u32, surface_dia_mm: f64, keep: Keep) -> SizeStep;
    pub struct FilenameTemplate;  impl FilenameTemplate { pub fn parse(s: &str) -> Result<Self, Error>; pub fn expand(&self, ctx: &NameContext) -> String; }
}
```

Contracts:

- `validate(..)` and the report inside `export(..)` are the same function applied to the same prepared geometry; a caller that validates first and exports second sees no new issues.
- `export` with `force = true` emits even when errors exist; the Artifact's report still lists them and `notes` gains `fab-note-forced`.
- All functions are deterministic; `Vec` orders are canonical (Scene item order, then geometric sort keys); no `HashMap` reaches an output (00 §4).
- Interfaces take `&Scene` and `&Style`, never a `Knot` or `Design`, except `chart` (which needs the Grid Source's stitch structure) and the `fit`/`batch` helpers (which are arithmetic over Source parameters).

**Implementation notes (M2, 2026-10-26).** Signatures as shipped where they differ from the block above: `apply_fix(fix, scene, settings)` uses the Purpose's default Profile and no Material, `apply_fix_for(fix, scene, profile, material, settings) -> FixOutcome` is the full form (`FixOutcome::{Settings, Geometry(FabGeometry), DesignEdit(DesignDelta), Unapplicable}`; geometry edits are also recorded in `StencilSpec.edits` so a later `export` cuts the same thing); `bed_fit(w_mm, h_mm, bed) -> BedFit` takes a size and `layered_bed_fit(layered, bed, kerf_mm)` adds the kerf to the layered bounds (registration marks are part of the layers); laser output is `laser_layers` → `Layered` → `layered_scene` (via `scene_with_items`) → `laser_svg`, or `layered_svg` in one call, plus `plotter_paths`/`plotter_layers`/`plotter_svg` for pens and `order_cut`; stencil output adds `stencil_svg`, `stencil_layered` (for DXF), `stencil_preview_scene` and `stencil_parts` (two-layer and mat-section files); the DXF entry points are `laser_dxf`, `profile_dxf` and `write_dxf` (feature `dxf`). `export`/`validate` keep the signatures above.

## 6. Algorithms

### 6.1 Purpose → pipeline

`export` is a dispatch table, not a chain of `if`s (FR-80a):

```
prepare(scene, purpose, profile, material, settings) -> Prepared
  Screen | Print | TransferSheet  → Prepared::Pages(pages, marks)                         (6.2)
  CutStencil                      → Prepared::Stencil(stencil(..))                        (6.3)
  Laser | Plotter                 → Prepared::Layered(laser_layers(..) [+ bake_kerf])     (6.4)
  Cnc                             → Prepared::Cnc(outlines, centrelines, inlay)           (6.5)
  Solid                           → Prepared::Mesh(solid_mesh(..))                        (6.6)
  Chart                           → Prepared::Chart(chart(..))                            (6.7)
report  = run_checks(check_registry(purpose, profile, material), &prepared)              (6.9)
if report.has_errors() && !settings.force → Err(Error::Blocked(report))
bytes   = emit(prepared, profile.format)                                                  (6.2–6.7)
Artifact { bytes, report, notes: profile.notes ∪ material.notes ∪ S12 notes, embedding, parts }
```

Preconditions checked before `prepare`: the Profile lists the Purpose; `scene.mode` matches the table in §2 (`Error::WrongGeometryMode { expected, got }`); True-mode Purposes that need bridges or islands require `scene.bridges`/`scene.islands` to be present — the caller must have passed `LayoutOptions { frame_margin_mm: Some(spec.frame_margin_mm), with_islands: true }` to `knotwork_geom::layout` (02 §5); geom owns `Scene.frame` and fab reads it (review 2026-10-24). Validity gating (00 §1): Solid and Chart refuse `Validity::Open` Knots when the surface is closed (`Error::RequiresClosedStrands`); every other Purpose exports Open and Non-alternating Knots with a Note.

### 6.2 Print and Transfer sheet

**Pages and true scale.** The page size in points is `w_pt = w_mm × 72 / 25.4` (RFE §7: 1 pt = 1/72 in). `krilla` is given the page size exactly and the Scene is drawn in a user-space transform of `72/25.4` with no other scaling; `UserUnit` is not used. The emitter never fits: if the drawn rectangle (Scene bounds plus marks) exceeds the printable area `(paper.w − 2·margin) × (paper.h − 2·margin)` and tiling is off, check C05 raises an Error with fixes `EnableTiling`, `ChoosePaper(next larger)`, and the Artifact is not produced unless forced (UC-05 "fit to page cannot silently rescale").

**Tiling** (RFE §7, §11; derived geometry). Let the printable area be `P = (Pw, Ph)`, overlap `o = 10 mm`, design bounds `D = (Dw, Dh)` including marks. Tile pitch `pitch = P − o`; tile counts `cols = max(1, ceil((Dw − o) / pitch.w))`, `rows = max(1, ceil((Dh − o) / pitch.h))`. Tile `(r, c)` covers Scene rect `[c·pitch.w, c·pitch.w + Pw] × [r·pitch.h, r·pitch.h + Ph]` offset from `bounds.min`; the last row/column are not shrunk, so adjacent tiles always share an `o`-wide strip of identical geometry. Tiles are centred as a block on the paper only when `cols == rows == 1`. Each tile carries:

- **Crop marks** at the four corners of the tile's *trim* rectangle (the printable area), `crop_marks(trim, 5, 3)` (03 §5): 5 mm long, 3 mm outside the trim.
- **Registration crosses**, `registration_marks(centres, 5)`, at the midpoints of each overlap strip's inner and outer edges — i.e. at Scene points `x = c·pitch.w + o/2` for a vertical seam — so the same Scene point is printed on both neighbours and the crosses coincide when overlaid.
- **Numbering** in the single-stroke font (`stroke_text`, 03 §5): `"{r+1}-{c+1}"` and `"{i} / {N}"` in the bottom margin, 3 mm high; arrows on the edges that have a neighbour.
- **Scale bar** `scale_bar(origin, 100, 10, "100 mm")` in the bottom margin of every page, outside the trim; when the printable width is < 110 mm the bar is 50 mm and labelled accordingly (derived).
- **Instruction text** `labels.print_at_100` ("Print at 100 % / Actual size — do not fit to page") beside the bar.
- **Page map** as page 1 when `tiling.page_map` and `N > 1`: a thumbnail of the whole design (via `knotwork_render::svg_to_png` at 96 dpi, 03 §5) with the tile grid and numbers drawn over it.

**Mirror.** When `mirror` is set, the Scene is reflected about the vertical centre line of each tile's trim rectangle *before* marks are placed; marks, numbering, scale bar and instruction text are never mirrored (RFE §7: graphite paper needs no mirror; iron-on does). The Artifact's notes gain `fab-note-mirrored`.

**Construction grey.** Construction items are drawn with `grey = 100 − grey_k` percent luminance as a K-only grey in the PDF (device gray) so photocopiers reproduce it predictably; `non_photo_blue` substitutes `#A4DDED` (RFE §7 convention; derived colour).

**Transfer sheet** (FR-61). The View is `Finished { mode: Painted }` restricted to strokes: `RibbonEdge` paths (edges-only), `Centreline` paths (centreline-only) or both, stroked at exactly `line_mm ∈ {0.25, 0.35, 0.5}` with butt caps; no `RibbonBody`, `RegionFill` or background is emitted and check T01 confirms there is no fill operator in the page stream. **Stop-cut ticks**: for every Crossing `c` with under Strand `u`, at each of its two Gap boundaries, the Scene's `GapCut` (02 §6: the halo's boundary from one edge's cut point to the other's — the line the visible piece's edges end on) is drawn on the Marks layer, so the tick joins the two edges exactly and runs along the over Ribbon's edge however the Strands curve; the visible piece closes into an outline. Where the Scene has no cut for a boundary (a Painted Scene; the rare gap that reaches the piece's end beside a turn-back) the tick is a segment of `tick_mm` (default 2.0) centred on the under Centreline at `t_c ± (w/2 + g + o)/|sin φ|` and perpendicular to its tangent. (*Changed 2026-10-28:* the perpendicular `tick_mm` segment was drawn everywhere; at the default Width it stopped 0.5 mm short of each edge, and on curves it sat askew to the cut.) **Depth annotations**: when `depth_annotations = Some { bit_deg, per }`, the text `"d = {vbit_depth(width_mm, bit_deg):.2} mm"` is placed with `stroke_text` at 2.5 mm height beside the Strand's longest straight-ish piece (per Strand) or beside each Crossing (per Crossing), offset by `w/2 + 2 mm` along the normal; depths use §6.5's formula.

**Thumbnail and embedding.** The PDF carries the document title and generator in the Info dictionary and, when `embedding` is supplied, the payload as an embedded file (`EmbedSlot::PdfAttachment`, MIME from the payload) so `knotwork-format` can recover the Document from a PDF.

**Implementation notes (M0, 2026-10-25).** `knotwork-fab` 0.1 refines the geometry above in two places. *(a) Tile area.* The tiling `P` is not the whole printable area: each tiled page keeps `TILE_ROOM_MM = 8` mm on the top, left and right of the trim rectangle for the crop marks (3 mm offset + 5 mm length) and the neighbour arrows, and every page (tiled or not) reserves a `FOOTER_MM = 20` mm strip at the bottom of the printable area for the scale bar, its label, the tile numbers and the "Print at 100 %" instruction; so `P = (paper.w − 2·margin − 16, paper.h − 2·margin − 8 − 20)` mm on a tiled page and the design area of an untiled page is the printable area minus the footer. *(b) Transfer sheet.* "`Finished { mode: Painted }` restricted to strokes" cannot produce `RibbonEdge` paths — Painted Scenes have none (02 §6.8); `transfer_pdf` therefore requires a **True-geometry** Scene (`LayoutOptions { mode: Some(GeometryMode::True), .. }`) whenever edges are drawn and returns `Error::WrongGeometryMode` otherwise; centreline-only sheets accept either mode.

**Implementation notes (M3-10, 2026-10-26) — depth annotations and box wrap.** *(a) Depth annotations* live on `PrintSpec::depth_annotations: Option<DepthAnnotations { bit_deg, per: DepthPer::{Strand, Crossing}, label: "d = {d} mm" }>` (not on `TransferSheetSpec`), so Print and Transfer sheet share them; the Transfer sheet reads `spec.print`. They are design items (Layer Marks, part of `print_content` / `transfer_content`, so they move and mirror with the design and the app preview shows them), drawn in the single-stroke font's mixed-case face at 2.5 mm and stroked at 0.25 mm (a T01 weight). The depth uses `Scene::width_mm`. Per Strand: beside the longest straight run of the flattened Centreline (direction within 2°), offset `w/2 + 2 mm` along the normal, upper side first, pushed out in 2 mm steps (at most five) until the label clears every Centreline by `w/2 + 0.5 mm` (Q11's proposal); with no clear spot it goes above the design at its anchor's x, stacked. Per Crossing: along the four bisectors of the two Centrelines at the distance where the label is `w/2 + 2 mm` from the nearer one, upper first, same push-out; with no clear spot it stays at the first candidate. *(b) Box wrap* (FR-71 / E30, wood-carver §5.4) is `PrintSpec::box_wrap: Option<BoxWrap { width_mm W, depth_mm D, height_mm H, layout: Net | Strips, scale_to_fit }>` and replaces page planning (`plan_box_wrap` → `BoxPlan` of pages with per-side placements: a clip panel and a Scene → page affine): the design is **one band** whose left end is the front-left corner, running front (W) → right (D) → back (W) → left (D); its length is the Grid's extent (construction dots, so a 40-cell Border at 10 mm is exactly 400 mm), and side *i* shows the stretch `[sᵢ, sᵢ + lenᵢ]`, centred on H, clipped to the side. **Net** (default): one page, the lid `W × D` in the middle with the sides folded out (front below, right, back above, left), every side's top edge against its fold, rotated so the band reads left to right from outside the box (determinant +1, never mirrored unless `mirror`); fold lines dashed `[3, 2]` mm, the cross-shaped cut outline solid, side names inside the lid. The lid is drawn empty: a second Design for it is later work. **Strips**: four strips (front, right, back, left) one under the other, each with its cut outline, 4 mm corner marks above and below both ends and a label, on as many pages as needed. Checks (replacing the page checks, all `C05`): Error `box-wrap-invalid` (a non-positive dimension); Error `box-wrap-page-fit` when the net or a strip does not fit the design area (fixes RotateToFit, ChoosePaper); Warning `box-wrap-perimeter` when the band length (after `scale_to_fit`) differs from `2(W + D)` by more than 0.5 mm; Warning `box-wrap-height` when the band is taller than H + 0.5 mm (clipped). Notes `fab-note-box-wrap`, `fab-note-box-wrap-scaled`. Tiling does not apply to a box wrap (the CLI refuses `--box-wrap --tile`).

**Implementation notes (M5-08, 2026-10-27) — thermal-transfer preset** (brief E29, FR-71; tattoo persona §5–§6; `thermal.rs`). A Transfer sheet for direct-thermal stencil printers is `TransferSheetSpec::thermal: Option<ThermalSpec>` — the same `transfer_content` (edges by default, `ThermalSpec::transfer()` turns stop-cut ticks off: on skin they read as lines), stroked **black** at `ThermalSpec::line_mm` (any weight, default 0.35 mm; `LineWeight` is ignored) — laid out by `thermal_plan` instead of the page planner: *(a) media* `ThermalMedia { width_mm, printable_mm, sheet_mm: Option, max_length_mm, lead_mm }` — `roll_8in5` (Brother PJ-7xx 8.5 in roll: 215.9 mm, **208.6 mm printable**, pieces up to 2531.5 mm, PJ-773 specification), `letter` (208.6 mm printable) and `a4` (203.2 mm printable, unverified); *(b) orientation* — `ThermalRotate::Auto` turns the design a quarter turn when it is wider than the printable width but its height fits across (an armband runs along the roll), `Never`/`Always`; *(c) mirror* on by default (the stencil goes on face down), about the vertical centre after turning; *(d) pieces* — the length along the feed is split into `n = ceil((L − o)/(P − o))` equal pieces of `(L − o)/n + o` when it exceeds `P = min(max_length, max_px/dpi·25.4) − 2·lead` (o = 10 mm overlap); every piece of a split gets 3 mm registration ticks at both edges of the printable width at its overlap lines and a `k/n` label in the lead; *(e) pages* — a roll piece is a page `printable_mm` wide and `piece + 2·lead` long (6 mm leads), a sheet piece a full sheet with the piece under its lead. Output: `thermal_png` (feature `raster`: `knotwork-render` with resvg) rasterises each page's SVG (`thermal_svg`, white page, the piece clipped) at `ThermalSpec::dpi` (300 for PJ-7xx, 203 for PJ-6xx and most tattoo stencil printers) and writes a **1-bit greyscale PNG** with `pHYs` (`encode_png_mono`, threshold 128) per piece; `thermal_pdf` writes the same pages as a vector PDF through the print writer. Checks (in the plan's report, Profile `thermal_transfer`): Error `C05 fab-c05-thermal-width` when the design is wider than the printable width after turning; Warning `T01 fab-t01-thermal-thin` below 0.3 mm or below 2 px at the dpi (persona §6: thinner lines transfer unreliably); `T01 fab-t01-fill` as for every Transfer sheet; S12 Note; notes `fab-note-mirrored`, `fab-note-thermal-rotated`, `fab-note-thermal-split`. **Profile** `thermal_transfer` (Purpose Transfer sheet, format **PNG**, alt PDF, `svg_mm` units, note `fab-note-thermal-dpi`; bundled as `thermal_transfer.profile.json`): `export` with it applies `ThermalSpec::default()` when `settings.transfer.thermal` is unset; a Transfer sheet export as **PNG** is always the thermal raster and returns the first piece (`Artifact::pages` counts them; `thermal_png` returns all). No Material: the paper has no limits the checks would use. Not verified on a printer (hardware log).

### 6.3 Cut stencil

The stencil pipeline operates on the material, not on the Knot (D5): the material is `Frame ∖ ⋃ windows`, windows are the ribbons, and Gaps are what remain as bridges.

**Frame.** `scene.frame` (computed by geom as `bounds.inflate(frame_margin_mm)`), default margin 15 mm, hard minimum 10 mm (SRR §3.2 rule 7; S07 Error below 10). The Frame polygon is emitted on `Layer::Frame` as the outermost closed contour, cut last.

**Windows.** All `RibbonBody` polygons of the True Scene (02 §4.1), which already have the under pieces trimmed by `g + o` (02 §6.8). Adjacent pieces of one Strand are unioned into one window per Strand segment between cusps so the file holds one contour per connected cut-away area (derived; keeps path count minimal). Windows are emitted on `Layer::Cut` with provenance.

**Bridges.** `scene.bridges` from geom (02 §6.9; `material_map`/`stencil_scene`): two per Crossing, one on each side of the over Ribbon, each with `min_width_mm` (the neck between the two cut edges, `g + o` by construction at any angle) and `length_mm` (the span along the over Centreline, `≈ w/|sin φ|`). Fab adds the rule (SRR §3.2 rule 2) `required_i = max(material.min_bridge, k · width_mm)`, `k = material.bridge_k` (default 0.25, range 0–0.5), and the optional `max_bridge_length` (off by default, 20 × bridge width when on; SRR §3.2 rule 3).

**Islands** (SRR §3.2 rule 1; RFE §2.4). From `scene.islands` (02 §6.8: nodes are the material pieces before bridging, edges the Bridges) — every component across Bridges that contains no piece reaching the Frame is an Island; fab reports one per physical piece with its area, centroid and the nearest point on material connected to the Frame (`MaterialPiece.nearest_material`). Islands are **re-tested on the cut geometry** after fix edits (below). With Gap 0 *and no outline* there are no Bridges and *every* enclosed Region is an Island; with the default outline (Kerb `0.15·w` clamped to 0.2–0.6 mm, i.e. 0.45 mm at w = 3 mm) a Gap of 0 still leaves `g + o = 0.45 mm` Bridges, so the knot does **not** fall apart but fails C02 instead. With a positive Gap the Bridges connect Regions pairwise across each under Ribbon, so the Island set is normally empty for alternating knots and non-empty exactly where a Mask, Termination or very small Region leaves a component unconnected.

**Checks** (SRR §4, normative; codes in §6.9): islands (Error, fixes bridge/merge/scale); min bridge per Material (Error; narrowest bridge and location); bridge length (Warning, off by default); min feature / slot width (laser 1 mm V; film C); min piece 19 mm for knife blades (Warning); Material ↔ cutter compatibility (Error); frame present and margin ≥ 10, marks inside frame outside design (Error); pencil-offset sanity `offset < 0.5 × min_gap` (Error) and `offset > 0` on a paint/spray preset (Warning); scale-to-legal computed whenever bridge or feature fails; path budget incl. registration slots; open/dup/forbidden; export notes.

**Fix order** ("enlarge, don't thin", SRR §3.2 rule 4). For each failing geometry check, fixes are offered in this order and never include thinning a ribbon or shrinking a Gap:

1. `ScaleToLegal { s }` with `s = max_i( min_bridge / bridge_i, min_feature / feature_i )` over all failing bridges and features; the label states the new overall size `s × size` and whether it still fits the mat/bed.
2. `WidenGap { crossing, to_mm }` at the failing Crossing, `to_mm = required_i − (bridge_i − g)` (derived: bridge width grows one-for-one with Gap at a 90° crossing; at angle φ the increase is divided by `|sin φ|`); offered as `WidenGapAll` when more than a quarter of bridges fail.
3. `AddBridge { island, at, width_mm, dir }` — a rectangle of width `max(min_bridge, k·w)` and length equal to the local window width, placed at the Island's narrowest separation from non-island material (the shortest segment from the Island polygon to the nearest material polygon, found by sampling the Island boundary at 0.1 mm), oriented along that segment. The rectangle is subtracted from the window; the Island is re-tested.
4. `MergeIsland { island }` — the Island polygon is added to the adjacent window so it is cut away deliberately (a filled Region in the painted result).

**Pencil inset** (SRR §3.2 rule 5; D6). `apply_offset(windows, pencil_offset_mm, PencilInset)` (02 §6.10) shrinks every window so the traced line lands on the design edge; geom refuses when `δ ≥ ½ · min(gap_mm, min window width)` and fab reports C12 with fix `SetPencilOffset(0.45 × min_gap)`. Defaults: 0.5 mm pencil 0.30 (S, JIS lead 0.55–0.58), 0.7 mm pencil 0.40 (U), 0.4 mm fineliner 0.20 (U), brush/roller/spray 0 (S). The preview Artifact (StencilPreview View, 03 §4.2) shows both the design edge and the inset cut edge.

**Registration marks** (SRR §3.3). Emitted when `repeat_mm = Some(L)` (Borders and tiled repeats), for two-layer sets, or on request (`registration_pair`, Q3). With a repeat: a start and an end mark on the long axis of the design, centred on the design and `L` apart, at the middle of the Frame margin beside the design (between the design bounds and the Frame edge on the cross axis). Without a repeat: a pair at the midpoints of the two Frame margins at the ends of the long axis. A cut mark outside the Frame (with 1 mm of material) or over the design is counted as misplaced and reported by S07. Default crosshair: two slots of arm length 6 mm and slot width `max(1.0, min_feature)` crossing at the mark centre. Pencil-tick variant: a ⌀ 2.0 mm round hole (≥ 3 × lead diameter). Asymmetry: one 1.5 × 1.5 mm notch (`NOTCH_MM`, derived size) on the +x side of the "start" mark only, so a flipped stencil is detectable; with `flip_set`, a second pair labelled "F" (stroke text) carries the mirrored notch — in the other margin with a repeat, offset by a quarter of the design's cross-axis extent without. Marks go to `Layer::Registration`, which the Profile routes to Cut (stencils), to a tool layer (lasers: LightBurn T1 `#F36926`, no output) or omits (`registration_output`). Slots count toward the path budget.

**Two-layer sets** (UC-07, FR-63). `two_layer` splits the True Scene by Pass: the *overs* stencil's windows are the over pieces around each Crossing plus the inter-crossing pieces assigned to the over half of each Strand's alternation; the *unders* stencil takes the complement. At every junction between an over piece and an under piece on the same Strand the two windows overlap by `overlap_mm` (default 0.75): each piece is extended along its Centreline by **half** the overlap into its neighbour (a `w × overlap/2` rectangle on the straight join at the inter-crossing midpoint), so the two windows overlap by exactly `overlap_mm` (derived construction: the overlap is a tangent extension, not an offset, so widths stay exact; *corrected M2, 2026-10-26* — the draft extended each piece by the full 0.75 mm, a 1.5 mm overlap). Both stencils share the Frame and identical registration mark positions; the composite preview paints overs after unders.

**Cut order** (FR-64). `CutOrder::InnerFirst` (default): windows sorted by containment depth descending, then by area ascending (small inner pieces cut before the material around them is weakened), registration slots first, Frame last. `SmallFirst`: area ascending only. Order is realised as path order in SVG and entity order in DXF; it is a hint — cutters may reorder.

**Path and node budget** (RFE §1.1; SRR §4 check 10). Paths = number of top-level sub-paths; nodes = number of path commands after flattening at the Profile's curve tolerance. Cricut: `max_paths = 5,000`; bureaus: `max_nodes = 3,000` (Ponoko, RFE §2.4). When exceeded, C09 is an Error with fix `SimplifyPaths { tol_mm }` starting at 0.05 mm (RFE §2.1 LightBurn's curve tolerance) and doubling to at most 0.2 mm; `simplify` runs Ramer–Douglas–Peucker on flattened windows (derived choice) and the label reports the new counts. Simplification happens after pencil inset so the inset stays exact.

**Mat tiling** (FR-64; RFE §1.1). When the Frame exceeds the mat's cut area (Cricut 292 × 292 or 292 × 595 on 305 mm mats) and does not fit turned either, the stencil is split along its **long axis** into sections. Windows are **never cut**: each goes whole to one section, **greedily** in order of their centres along the axis, so that every section's content plus two Frame margins stays within the mat; a section's Frame spans its windows plus the margin, the full height of the original Frame across. At each cut (the midpoint between two sections' contents) a crosshair pair is cut in both sections' margins (the top one with the asymmetry notch), so sections align like repeats; with `tabs` each section carries its number ("1", "2", …) as a scored 4 mm stroke-text label (`TAB_MM`) in the top-left of its Frame margin. A stencil too wide across for the mat, or with a single window longer than a section can be, is returned unsplit (and C05 still fails). Sections are Artifact `parts` (`_s01`, `_s02`, …). *Changed in M2 (2026-10-26):* the draft assigned straddling windows by centroid and extended them by the registration overlap; the implementation keeps every window whole and sizes each section's Frame to its windows instead.

**Cutter gates** (SRR §3.1 hard constraints, §4 checks 5–6, 12; all V unless noted). Cricut Knife Blade: thickness ≤ 2.4 mm, width ≤ 279 mm, Maker only, min waste piece 19 mm (Warning), note "tape all four sides, ≤ 11 in". Silhouette: Material thickness ≤ model clearance (1/2/3/5 mm) and ≤ blade exposure (1/2/3 mm) else Error. `ply_3`/`acrylic_3` with any plotter Profile: Error "laser only" (Cricut acrylic = engrave only). `vinyl_adhesive` with any laser Profile: Error "never laser PVC". PET film with a laser or hot-knife Profile: Note "cut one sheet at a time". Plotter film: Note "weed negatives". `pp_sheet` is hidden until a tear test is recorded (`hidden = false` after `record_test`).

**Implementation notes (M2, 2026-10-26).** What `knotwork-fab` 0.2's stencil pipeline (M2-01, M2-03, M2-08) does where the text above is silent or the draft differed:

- *Pipeline order.* `stencil(scene, spec, material, profile) -> StencilGeometry` requires a True Scene laid out with `LayoutOptions { frame_margin_mm: Some(m), with_islands: true }` (or passed through `knotwork_geom::stencil_scene`): Frame = `scene.frame`; windows = geom's `Window` items; then the user's recorded **fix edits** (`StencilSpec.edits: Vec<StencilEdit>` — `MergeIsland` unions the Island into the windows, `AddBridge` subtracts a bridge rectangle), after which Islands are **re-tested on the cut geometry** (`Frame ∖ windows`) and the Island graph updated; pencil inset with `apply_offset_with_gap(.., PencilInset, gap)` (geom's refusal becomes C12); registration marks; Ramer–Douglas–Peucker simplification; cut order (registration first, deepest containment then smallest, holes before outlines, Frame last).
- *Validation runs on the stencil geometry.* For `CutStencil`, `validate` stages the stencil first (04 §6.1 `Prepared::Stencil`) and every check — C01 Islands, C02 Bridges, C03 features, C09 budget, S07 marks, C12 offset — measures the geometry that will be cut, so a recorded `AddBridge`/`MergeIsland` edit or a pencil inset changes the report. `stencil_preview_scene` turns the same geometry into a Scene for the Stencil preview View (03 §5 note).
- *Fix lists as implemented.* C01: `AddBridge` (rectangle of `max(min_bridge, k·w)` from the Island's nearest point to Frame-connected material) and `MergeIsland` — both `auto: false` because they edit geometry — with no `ScaleToLegal` (scaling cannot connect an Island). C02: `ScaleToLegal` then `WidenGap` at the Crossing, or `WidenGapAll` when more than a quarter of the Bridges fail; `AddBridge` is not offered for a Bridge that exists but is too narrow. The §6.9 table is updated accordingly.
- *Scale to legal is exact.* `DesignDelta::Scale { s }` (applied upstream with `DesignDelta::apply_to_style`) rewrites the Style's cell pitch, Width, Gap **and outline (kerb) widths** as exact millimetres × `s`, and multiplies absolute turn and cusp radii. Scaling only the cell would not work: a Width-ratio kerb is clamped to 0.2–0.6 mm by layout (02 §4.2) and would not grow, so a Bridge `g + o` would fall short of `s ×` its old width. Free-graph vertex positions are the caller's to scale. `s` is rounded **up** to 0.001.
- *Widening the Gap has a ceiling.* A Bridge's neck is `g + o`, and the under piece between two Crossings vanishes when its two trims meet: on a Grid at 90°, `w/2 + g + o ≥ cell/(2√2)`, i.e. `g + o ≲ cell/(2√2) − w/2` ≈ **2.035 mm** on 10 mm cells with the default Width 3 mm. `WidenGap(All)` is offered without checking that ceiling; above it only `ScaleToLegal` helps (Q13).
- *Two-layer split.* Geom cuts Strands at inter-crossing midpoints, so every `RibbonBody` piece is centred on one Crossing: the overs stencil takes the pieces that pass over their Crossing (and crossing-free Strands), the unders stencil the pieces that pass under it, Gap-trimmed. This answers Q2 without a parity rule. Both share the Frame and identical registration marks.
- *Defaults.* Pencil offset: `StencilSpec.pencil_offset_mm`, else the Material's calibrated value, else the `TracingTool`'s default (`Pencil05` 0.30 S — the default tool —, `Pencil07` 0.40 U, `Fineliner04` 0.20 U, `Paint` 0 S); with `TracingTool::Paint`, any positive offset is a C12 Warning.

### 6.4 Laser and Plotter

**Layer map** (RFE §2.1, §11; FR-64). Scene layers map to Profile layers:

| Scene layer / role | LightBurn (`lightburn`, `xtool`) | Glowforge | Cricut | Silhouette SVG | DXF 2000 layer (ACI) |
|---|---|---|---|---|---|
| Cut (RibbonBody outlines, Frame, windows) | stroke `#FF0000` (LB 02), hairline | stroke `#FF0000`, no fill | fill `#000000`, no stroke | stroke `#000000`, no fill | `CUT` (1 red) |
| Score (Centreline, UnderPiece edges) | stroke `#0000FF` (LB 01) | stroke `#0000FF` (user switches to Score) | Draw `#0000FF` (user sets Draw + Attach) | stroke `#0000FF` | `SCORE` (5 blue) |
| Engrave (RegionFill, RibbonBody fills) | fill `#000000` (LB 00), even-odd | fill `#000000` | — | — | `ENGRAVE` (7) |
| Registration | stroke `#F36926` (LB T1, no output) | omitted | fill `#000000` (cut) | stroke `#000000` | `REG` (30 orange, derived) |

Hairline stroke width is `0.1 mm` (derived; LightBurn ignores it, Glowforge ignores it, RFE §2.2); exact palette colours are required so LightBurn creates the right layers (RFE §2.1). Glowforge: "strokes become cuts and fills become engraves; each colour is a different step" — so each operation has one colour, text is never emitted, and the SVG is plain (RFE §2.2). Cricut imports every vector as Cut and separates by colour (RFE §1.1), so the stencil is a filled compound path per layer with `fill-rule="evenodd"` and no strokes-as-geometry.

**Kerf** (RFE §2.4, §11; SRR §3.2 rule 6; FR-66, D6). Stored per Material (`acrylic_3` 0.20 V, `ply_3` 0.20, PET 0.10–0.15 U, `card_diode` 0.06) and overridable per export. `KerfMode::Baked`: `apply_offset(cut, kerf/2, KerfOuter)` grows outer contours and shrinks holes by `kerf/2` so parts come out to size (Ponoko: a 40 mm square drawn uncompensated cuts to 39.8 mm, a 40 mm hole to 40.2 mm at kerf 0.2). `KerfMode::Cam`: geometry untouched; the note `fab-note-kerf-cam { kerf_mm }` tells the user to set the value in the CAM (LightBurn's Kerf Offset, closed shapes only, RFE §2.1). Defaults: `lightburn`/`xtool` → Cam; `glowforge`, `ponoko`, `generic_*` → Baked (no CAM kerf setting); plotters → None (kerf 0). Baking is applied to the Cut layer only, never to Score or Engrave, and never to registration marks on a tool layer. *Implementation note (M2, 2026-10-26) — kerf convention:* the beam removes `kerf/2` on each side of the drawn line. `Cam` leaves the drawing as designed (the CAM offsets). `Baked` (`bake_kerf`, via `apply_offset(.., KerfOuter)` on the Cut contours read as nested parts) grows contours at **even nesting depth** (parts) and shrinks contours at **odd depth** (holes) by `kerf/2`, so at kerf 0.2 a 40 mm part is drawn 40.2 mm and a 40 mm hole 39.8 mm, and both cut to 40.0. `bake_kerf` refuses (`Error::KerfTooLarge`) when a hole, or a neck of one, is narrower than the kerf and would vanish, **and** when two parts are closer than the kerf and would merge; open Cut paths (a C06 error) pass through unchanged; curves come back as polylines on geom's 1 µm grid. `kerf_for(spec, profile, material)` resolves the mode (`spec.kerf`, else the Profile's default) and width (`spec.kerf_mm`, else the Material's kerf, else 0; 0 for `None`).

**No shared edges, no duplicates** (UC-08; RFE §2.4 "double lines"). Cut contours come from geom's `RibbonEdge` dedup (`shared_edges`, 02 §6.8) and are then re-checked by C07: any two segments coincident within 1 µm after rounding are an Error with fix `RemoveDuplicate`. The Frame and windows never share an edge by construction (margin ≥ 10).

**Engrave fills.** Region fills are emitted as non-overlapping polygons; nested polygons on the same fill layer are combined into one compound path with even-odd so LightBurn fills the area between (RFE §2.1 nested fills) rather than engraving the inner area twice. Which Regions to engrave is `engrave_regions: A | B | Both` by Region parity (CONTEXT: Regions two-colour like a chequerboard).

**Score under-gaps.** With `score_under_gaps = true` the `UnderPiece` boundaries are scored so the weave reads on the engraved surface; with `false` only Centrelines are scored (UC-08 "under-gaps omittable from the score layer").

**SVG** (RFE §8, §1.2). Root `width="{w}mm" height="{h}mm" viewBox="0 0 {w} {h}"` so 1 user unit = 1 mm; Silhouette Designer Edition retains size only at 72 DPI, so the `silhouette_svg` Profile adds the note `fab-note-72dpi` and emits both width/height and viewBox (RFE §1.2). The SVG is produced by `knotwork_render::to_svg` with `SvgOptions { fabrication: true, layer_colours, flavour: Plain, a11y: false, ids: false }` — a11y titles are off because `<title>` is text-like in some importers (derived).

**Forbidden-construct filter** (RFE §1.1, §12 check 8). The fabrication SVG never contains `<clipPath>`, `<mask>`, `<pattern>`, `<text>`, `<image>`, `<linearGradient>`/`<radialGradient>`, `<use>`, `<filter>` or `transform` attributes; C08 is a post-emit assertion over the produced string (an Internal error if it ever fires, since render's fabrication mode must not emit them — 03 §4.2).

**DXF** (RFE §10, §1.2; FR-82, D7). Two flavours through a small built-in writer (feature `dxf`; *M2 note:* not the `dxf` crate — the writer emits only the entities below with sequential handles, which keeps output byte-stable), both with `$INSUNITS = 4`, `$MEASUREMENT = 1`, `$EXTMIN`/`$EXTMAX` from the bounds:

- `R13Flat` (`$ACADVER = AC1012`) for Silhouette: no blocks, no groups, entities limited to `LINE`, `ARC`, `LWPOLYLINE` (with bulges) — geom's `to_arc_polyline` (02 §6.11) converts Bézier pieces to biarcs within 0.02 mm; Arc-line family output is already arcs and lines. Everything on layer `0`. Note `fab-note-dxf-size` ("Studio ignores size; check 1 unit = 1 mm after import").
- `R2000Layered` (`$ACADVER = AC1015`) for CAM: layers `CUT`, `SCORE`, `ENGRAVE`, `REG` with ACI colours 1, 5, 7, 30 so LightBurn's colour mapping and auto-detect units work (RFE §2.1); closed `LWPOLYLINE` flag set for closed contours; no `SPLINE` by default (`allow_splines` opt-in).

Segments are joined into polylines before writing (Easel: "disjointed DXF paths must be joined", RFE §4) and C06 confirms every Cut entity is closed.

**Bed fit** (RFE §12 check 5). `bed_fit(bounds ⊕ kerf/2 ⊕ marks, bed)` returns `Fits`, `FitsRotated` (swap axes) or `Exceeds { by }`; C05 is an Error with fixes `RotateToFit` (when it helps), `SplitPages`/mat tiling (stencils) or `ChoosePaper`-style `SwitchProfile(larger bed)`. Glowforge printable area shrinks for engraves (RFE §2.2) → a Warning when engrave geometry is within 6 mm of the bed edge (derived margin).

**Tabs note.** Knotwork emits no hold-in tabs; LightBurn's tabs (0.5 mm × 2 per shape, skip inner shapes, RFE §2.1, §11) are CAM-side and are *not* a substitute for designed bridges (RFE §2.4). The note `fab-note-tabs` says so when the Profile is LightBurn and the Purpose is Laser with `stencil = true`.

**Plotter pen mode** (UC-20). `PlotterMode::Draw` emits Centrelines only, one open path per Strand (closed for closed Strands), stroke `#000000`, so the path count equals the Strand count and vpype `linemerge` is a no-op.

**Implementation notes (M4-08, 2026-10-26) — engrave shading and sheet layout.** (`engrave.rs`, `nesting.rs`; both `no_std`.)

- *Engrave shading.* `LaserSpec::shading: Option<Shading { pattern: Hatch | CrossHatch, spacing_mm: 0.5, angle_deg: 45, inset_mm: 0 }>` replaces the Engrave fills (the polygons `engrave_regions`/`engrave_parity`/`engrave_ribbons` select) by vector lines — `hatch(&Polys, &Shading) -> Vec<BezPath>`, `hatch_segments(&Polys, spacing, angle)`, `hatch_frame(angle)`. Lines run along `(cos θ, sin θ)` (θ from +x, clockwise on screen since +y is down) at offsets `k·spacing` along the normal from the Scene origin — one global family, so neighbouring polygons line up —, strictly inside each polygon's extent; each is clipped by an exact scanline against every contour (half-open in the offset, so a vertex on the line counts once; crossings paired even-odd, so holes stay clear) and alternate lines run in opposite directions. Cross-hatch adds θ + 90°. `inset_mm` shrinks the polygons first with a Boolean buffer. More than 500,000 segments is `Error::InvalidSetting`. The Engrave layer then holds open paths, so its paint is turned from a fill into a stroke of the same colour (`shading_profile`; LightBurn `C00` black — the user sets it to Line mode); DXF puts the lines on `ENGRAVE`. Tests: every segment's interior lies inside the polygons and its ends on their outline, offsets are integer multiples of the spacing and consecutive per polygon, `Σ length × spacing ≈ area`; through the laser pipeline every hatch midpoint lies in a Region and on no ribbon, and cross-hatch doubles the length. The persona's "darker band on the under-strand near each crossing" is not done.
- *Sheet layout.* `nest(&[NestPart], &NestSpec) -> Nest { placements: [Placement { part, sheet, x_mm, y_mm, rotated, w_mm, h_mm }], unplaced, sheets, utilisation }` packs parts by their bounding rectangles (`NestPart::of_layered(&Layered, kerf)`); `NestSpec { sheet_w_mm, sheet_h_mm, spacing_mm: 2, margin_mm: 5, rotate: true, strategy, max_sheets: 100 }`. Spacing and margin are exact: slots of `(w + s) × (h + s)` in a `(W − 2m + s) × (H − 2m + s)` area. `NestStrategy::Shelf` is first-fit decreasing height (each part turned to its lower orientation); `BottomLeft` (default) a skyline packer — largest area first, each at the lowest top edge, then leftmost, in whichever orientation is lower (the sheet's origin corner, top-left on screen, is "bottom"). A part that fits neither way is `unplaced`; a full sheet opens the next. Utilisation = placed box area / sheet area, per sheet. `nest_layered(&[&Layered], &Nest, sheet, &spec, kerf)` moves every part's layers into place (`placement_affine`: a quarter turn clockwise on screen when rotated) with the sheet as bounds; `sheet_svg` renders it through `layered_scene` with the page = the sheet. Deterministic (ties keep input order). Tests: no two placements on a sheet closer than the spacing, all within the margin, every part placed or listed, copies overflow to new sheets (10 × 100 mm squares on 212 mm → 3 sheets, on 211 mm → 10), determinism, bottom-left ≤ shelf in sheets on a mixed set. True-shape nesting (parts in holes, interlocking outlines) is later. The CLI is `knotwork nest` (06 §5.1), not `batch --nest`: a sheet is one output from many inputs.

### 6.5 CNC

**Outlines** (RFE §4; FR-68). `cnc_outlines` emits the closed `RibbonBody` polygons of the True Scene on layer `OUTLINE` for pocket or V-carve-between-vectors toolpaths; shared edges once; C06 asserts closure and C07 absence of self-intersection and duplicates (Vectric's Vector Validator rejects overlaps, RFE §4).

**Stopped centrelines** (UC-11). `cnc_centrelines` emits each Strand's Centreline as open polylines on layer `VCARVE`, cut at every under-crossing: along the under Centreline the open interval `|t − t_c| < (w_over/2 + g + o)/|sin φ| + w_under/2` is removed — geom's trim interval (02 §6.8) plus half the under ribbon's own carved width, so the V-groove's surface edge ends exactly at the Gap boundary (derived). Over passes are continuous. A closed Strand with no under-crossings stays one closed polyline. Centrelines are flattened to `to_arc_polyline` for DXF so Carbide Create imports them unchanged.

**V-bit depth** (RFE §4). `vbit_depth(w, θ) = w / (2·tan(θ/2))`: 90° → `0.500·w`; 60° → `0.866·w`; 30° → `1.866·w`. The report lists depth per distinct ribbon width; a Warning N01 `fab-cnc-depth-stock` fires when `depth > stock_mm − 1.0` (derived floor: 1 mm floor remaining), with fix `ReduceDepth { bit_deg: next wider }`; narrowing the ribbon is **not** offered (consistent with "enlarge, don't thin" — the remedy is a wider bit or thicker stock). Job size > 610 × 610 mm → Warning (VCarve Desktop 24 × 24 in, RFE §4).

**Inlay pairs** (UC-11). Female = `OUTLINE` polygons (pocket). Male = the same polygons mirrored about the vertical axis of the bounds (so the male reads correctly when flipped into the pocket) and offset *inward* by `glue_gap_mm` (default 0.05, range 0.05–0.1) via `apply_offset(.., PencilInset)`; layers `INLAY_F`, `INLAY_M`. The test in §8 confirms correspondence within 0.02 mm after offset.

**Heightmap** (FR-68; RFE §4, §11). A 16-bit greyscale PNG at a declared resolution from the lift (`z` → grey). *Landed in M4-05 (was "M5+"); see the implementation notes below.*

**Implementation notes (M4-04, M4-05, 2026-10-26) — CNC.** What `knotwork-fab` ships (`cnc.rs`, `heightmap.rs`; the geometry is `no_std`, the DXF writer feature `dxf`, the PNG writer feature `png`):

**Implementation notes (M5-10, 2026-10-27) — engraved mock preview** (FR-24 "S"; `mock.rs`). `engraved_preview(&Heightmap, &EngravePreview { finish: Wood | Metal, light_deg: 135, relief: 2, seed })` lights the heightmap as a carved surface, one pixel per heightmap pixel: normals from central differences of the heights (× `relief · px_per_mm`), Lambert light from `light_deg` (top left) normalised so a flat surface is 1, ambient 0.45 (wood) or 0.35 (metal). Wood: a light/dark ramp by height (cut floor darker) with growth rings warped by fbm noise and fibre noise along x; metal: a grey ramp, brushed noise along x and a Blinn–Phong highlight (exponent 60). Deterministic (`knotwork_render::mock` noise). `knotwork render --preview engraved [--finish metal]` builds the heightmap at `--dpi`.

- *API as shipped.* `cnc_outlines(scene) -> Vec<BezPath>` (closed contours with curves kept, not `Vec<Polygon>`: prepare's 1 µm join of the `RibbonBody` pieces per Strand piece, so a boundary shared by two pieces of one Strand disappears and nothing is written twice — one contour per ribbon piece between two under-crossings, i.e. one per Crossing on a plait); `cnc_centrelines(scene, &CncSpec) -> Vec<BezPath>` (one open path per piece, cut on the Scene's own segments so arcs stay arcs); `stop_half_length(scene, spec, crossing)`; `depth_table(widths, spec, stock) -> Vec<DepthRow { width_mm, bit_deg, depth_mm, selected, fits_stock }>` over 90°, 60°, 30° and the spec's bit, with `carved_widths` (the Width, plus the plug's `w − 2g` with an inlay); `cnc_inlay(scene, &InlaySpec) -> InlayPair { female: Polys, male: Polys, axis_x_mm, glue_gap_mm }`; `cnc_layers(scene, &CncSpec) -> CncLayers { outline, vcarve, inlay_f, inlay_m, bounds, male_offset }`; `cnc_svg(&CncLayers, Option<&Profile>)`; `cnc_dxf(scene, &CncSpec)` and `cnc_layers_dxf(&CncLayers, Option<&Profile>, tol)`. `CncSpec { bit_deg, stock_mm, outlines, centrelines, stop_mm, inlay: Option<InlaySpec>, bed }` (`format` comes from `ExportSettings::format`); `InlaySpec { glue_gap_mm: 0.05, pocket_depth_mm, start_depth_mm, side_by_side: true }`. `export(.., Purpose::Cnc, ..)` validates on the layers (the job extent includes the plug; an inlay whose glue gap closes a plug is the N01 Error `fab-n01-layers`) and writes SVG, DXF or — with `Format::Png` — the heightmap.
- *Stop distance.* The removed interval around each under-crossing is `(w/2 + g + o)/|sin φ| + stop` along the under Centreline, `stop = CncSpec::stop_mm` (`--stop`), default `w/2` as in the text above; `stop = 0` ends the line at the Gap boundary. Piece count: a closed Strand with `k ≥ 1` under-passes gives **k** open pieces, an open Strand `k + 1`, a closed Strand with none one closed path (*§8's "Σ under-passes (+1 for closed Strands)" has the +1 on the wrong kind of Strand; corrected here*). The test checks the count and that the kept length plus `Σ 2·half-length` equals the Centreline length to 1 µm per Crossing; on curving stretches the chord to the Crossing is a little shorter than the arc, so end positions are checked within 5 %.
- *Inlay.* Female = the outline polygons (union of the flattened outlines); male = female mirrored about the vertical centre line of its bounds (contours reversed), then `apply_offset(.., g, PencilInset)` — area `≈ A − P·g`, bounds `2g` smaller; mirrored back and grown by `g` it matches the female to a mean deviation < 0.02 mm (§8). In the layered file the female replaces `OUTLINE` (two coincident copies would be duplicate vectors) and the male is moved `width + 10 mm` (`INLAY_SPACING_MM`) to the right. Depths for a V-carve inlay toolpath are reported, not cut: N01 Note `fab-n01-inlay { pocket, start, gap, plug_width }` (pocket = the V-bit depth unless given, start depth = half of it unless given) and Warning `fab-n01-pocket-stock`.
- *Files.* DXF 2000 layered, LWPOLYLINE with bulges; layers `OUTLINE` (ACI 7), `VCARVE` (5) — or the Profile's Cut/Score DXF names —, `INLAY_F` (1), `INLAY_M` (3). SVG: written by `cnc_svg`, not render's fabrication mode (the Profile layer map has no inlay layers): `width`/`height` in mm, `viewBox 0 0 w h`, one `<g id=… inkscape:label=… inkscape:groupmode="layer">` per non-empty layer, hairline strokes (outline black or the Profile's cut stroke, V-carve blue, female red, male green), no fills, text, transforms or comments; C08 scans it. Profiles `carbide_create` and `generic_cnc` now also accept `png` (the heightmap; RFE §4: Carbide Create Pro loads heightmaps); `vcarve` and `easel` do not. The CLI uses `generic_cnc` when no Profile is given.
- *Job fit.* C05 for CNC reads `CncSpec::bed`, else the Profile's (`vcarve`: `vcarve_desktop`), and stays a Warning.
- *Heightmap.* `heightmap(scene, &HeightmapSpec) -> Heightmap { width_px, height_px, px_per_mm, origin, max_height_mm, bit_depth, heights }`, `heightmap_png(&Heightmap)` (feature `png`, zlib through `miniz_oxide`), `heightmap_text`. `HeightmapSpec { px_per_mm: 10, bit_depth: Sixteen | Eight, weave_height_mm (h, default w/2), base_mm (default w/2), profile: Flat | Rounded { edge }, margin_mm: 1, lift }`. Heights: background 0; a ribbon pixel's top is `base + h/2 + z` at its Centreline (`z` from `lift_paths`), so an under Pass sits at `base` and an over Pass at `base + h` = white. The footprint is the `RibbonBody` pieces (the Gap is background). Each piece is centred on one Crossing pass (`prov.crossing` is `CrossingInfo::index`, not the position in `Scene::crossings`) and takes heights only from its Strand's lifted Centreline between the neighbouring passes — so a self-crossing never shows the other passage; where a neighbour is the other passage of the same Crossing (a Strand looping back over itself round a frame corner) a Width's worth next to it is left out. geom does not end a piece at the lift's arc-length midpoint, so restricting by the sign of `z` (the first attempt) left steps at the joins; within the stretch the height is the mean of the samples within `d₀ + r/2` of the pixel, weighted linearly by distance, which also runs smoothly across the mitre of a square corner (largest step between neighbouring ribbon pixels ≤ 3 % of the full height at 20 px/mm in the tests). `Rounded { edge }` multiplies by `edge + (1 − edge)·√(1 − (d/r)²)`. Grey = `round(h / max × (2^bits − 1))`, at least 1 inside a ribbon. PNG: greyscale, `pHYs` = `px_per_mm × 1000` per metre, `tEXt` `Software` and `knot:heightmap` (`px_per_mm=… max_height_mm=… levels=… mm_per_level=…`), no time chunk; at most 40 M pixels.

### 6.6 Solid

**Surface mapping** (FR-69; UC-12). The Scene is laid out flat with width `W_mm` and height `H_mm`. On a `Cylinder { inner_dia, height }` the section centroid radius is `r_c = inner_dia/2 + base_band + h/2 + s/2` where `h = weave_height_mm`, `s` = section thickness, `base_band` = 0 when `None`; the Scene's x axis maps to angle `θ = x / r_c`, so **width along the surface is arc length** at the section's centroid radius and the flat repeat must satisfy `W_mm = 2π·r_c` (the size-run helper recomputes columns so this holds, §6.10). The y axis maps to the cylinder axis. The lift `z(t) ∈ [−h/2, h/2]` (02 §6.12, Glassner's blend) is added radially: the under Pass sits at `r_c − h/2`, the over at `r_c + h/2`, so the innermost surface of any section is exactly `inner_dia/2 + base_band` — **the inner diameter is preserved** by construction; the band is never scaled to fit the size. `Torus { R, r }` maps x to the major angle and y to the minor angle with the same arc-length rule at `R`; `Disc { outer, hole }` maps y to radius and x to angle at the mid radius with a Warning when the inner/outer arc-length ratio distorts cells by more than 10 % (derived). `Flat` is a plain extrusion for pendants and tiles.

**Sweep.** At each lift sample (spaced `flatten_mm`, 02 §6.12) the cross-section (`HalfRound` ⌀ `w`; `D` with a flat inner face; `Flat` `w × thick`; `RoundedRect`) is placed in the Frenet-like frame `(tangent, surface normal, binormal)` of the mapped Centreline and the rings of vertices are stitched into triangle strips; closed Strands close the strip. Each Strand is one closed surface. The optional base band is a closed tube `inner_dia/2 .. inner_dia/2 + base_band` of height `height_mm`.

**Union and manifold check** (RFE §5.1 3MF §4.1). Strand meshes and base band are unioned (robust boolean on the 1 µm integer grid; where two Strands' surfaces do not intersect — the normal case, since the Gap separates them — the union is a disjoint-sum and no boolean runs). `manifold_check` asserts: every edge is shared by exactly two triangles; adjacent triangles have opposite edge direction (consistent orientation); the signed volume is positive (outward normals); no degenerate triangle; one connected shell unless `allow_multi_shell`. A failing mesh is C13 Error and the Artifact is not written (no bureau accepts it).

**Formats.** 3MF via `threemf`: `<model unit="millimeter">`, metadata `Title`, `Designer`, `Description`, `CreationDate`, `Application = "Knotwork {version}"`, vendor metadata under a `knot:` namespace, and the embedding payload as an OPC part `/Metadata/knot.json` with a MustPreserve relationship (RFE §5.1; `EmbedSlot::ThreeMfMustPreservePart`). STL binary (no units, secondary export, note `fab-note-stl-units`); OBJ with a `# units mm` comment.

**Ring sizing** (RFE §5.3). `ring_inner_diameter`: ISO 8653 size is the inner circumference `C` → `ID = C/π` (52 → 16.55, 60 → 19.10, 70 → 22.28); US `d = 0.8128·s + 11.63`; UK letter `n` (A = 0 … Z = 25, half sizes +0.5) → `C = 40 + 1.25·n` → `ID = C/π`; `DiameterMm` is identity. `size_run` expands `from..=to` by `step` in the system's own unit; the CLI's `--ring ISO:50-66:2` maps here (06 §6.14).

**Size runs** (UC-10). `Keep::Width` and `Keep::Gap` hold the Style's mm values and recompute the repeat: `cols = round(2π·r_c / cell_mm)`, with the Plait/Border strand count re-derived upstream and reported per size; `Keep::Cells` scales `cell_mm` so the column count stays (Gap and Width then scale and the report says so). Inner diameter is never scaled.

**Printability** (RFE §5.2; FR-69). Materials `silver_925` 0.8/1.0/0.3/0.3, `brass_tin` 0.8/1.0/0.35/0.3, `pa12_sls` 0.7/0.8/0.2/0.5, `resin_sla` 0.5/0.6/0.3/0.3 (U) as min wall / min wire / detail / clearance. Checks: section thickness ≥ min wall (Error, per Strand); section width ≥ min wire where a Strand is unsupported (Error); Gap ≥ clearance between distinct shells (Error, per Crossing); any feature < detail (Warning). Shrink note ≈ 3 % after polish for cast metals; ring ID unaffected because bureaus hold it within ±0.05–0.10 mm (RFE §5.2). **Weight** = `volume_mm3 / 1000 × density_g_cm3` with densities on the Material (`silver_925` 10.4, `brass_tin` 8.5, `pa12_sls` 1.01, `resin_sla` 1.15; all C — handbook values, not fetched).

**Implementation notes (M4-01, M4-02, M4-03, 2026-10-26) — Solid.** What `knotwork-fab` ships (`solid.rs`, `mesh.rs`; writers `threemf.rs`, `blender.rs` behind feature `mesh`; the mesh and its checks are `no_std`):

- *API as shipped.* `solid(scene, &SolidSpec) -> Result<Solid { mesh, stats: SolidStats }, Error>` and `solid_mesh(scene, &SolidSpec) -> Result<Mesh, Error>` (no Material argument: the mesh does not depend on it); `solid_issues(&Solid, &SolidSpec, Option<&Material>) -> Vec<Issue>`; `solid_curves(scene, &SolidSpec)` (the lifted Centrelines on the surface, joined across a ring's seam); `manifold_check(&Mesh) -> ManifoldReport { edges_non_2, inconsistent, nonmanifold_vertices, degenerate, coincident_vertices, shells, inward, volume_mm3, ok }`; `mesh_3mf(&Mesh, &MeshMeta, Option<&EmbeddingPayload>)`, `mesh_stl(&Mesh)`, `mesh_obj(&Mesh, name)`, `blender_script(scene, &SolidSpec, &MeshMeta)`; `weight_g`. `SolidSpec { surface: Surface::{Flat, Cylinder { inner_dia_mm }}, cross_section: CrossSection::{Round, HalfRound, D { flat_frac }, Flat { thick_mm }, RoundedRect { thick_mm, r_mm }}, weave_height_mm: Option (None = section thickness), lift: LiftProfile, base_band_mm, ring_size, resolution_mm, max_triangles, allow_multi_shell }`; `SolidSpec::ring(size)`, `centroid_radius_mm(w)`, `surface_diameter_mm(w)` (= `2·r_c`, the `SizeBase::surface_dia_mm` of a ring run). `Round` (⌀ w, s = w) is added and is the default; the band height is the design's, so `Cylinder` has no `height_mm`; `Torus` and `Disc` are not implemented. `ExportSettings` gains `solid`, `mesh_meta` and `embedding`; `export(.., Purpose::Solid, ..)` validates, gates and writes 3MF/STL/OBJ from the mesh it validated. Profiles `mesh_3mf` (default for Solid), `mesh_stl` (note `fab-note-stl-units`), `mesh_obj` (`fab-note-obj-units`).
- *How the body is built (one shell).* Each Strand's section is placed across its plan tangent with its height along the surface normal, so at plan distance `u` from the lifted Centreline it occupies `[z + lo(u), z + hi(u)]`. The union is closed into **one interval per plan point**: where an over Pass covers an under Pass the space between them is filled, so the Strands are **fused at every Crossing** and the knot is one body without a boolean. (A clearance between Pass shells at Crossings, §6.6 "Gap ≥ clearance", is therefore not modelled; C03 checks the openings between Strands against the Material's clearance instead, and the plan Gap does not shape the mesh.) The base band adds `[−h/2 − s/2 − band, −h/2 − s/2]` under the whole strip (cylinder) or the footprint's box (flat), which fills the openings — a relief on a band. The union is meshed as a two-sided height field: the footprint's signed distance (distance to the nearest lifted Centreline − w/2, or the band's box) is sampled on a regular grid (default `w/12`, 0.04–1 mm, at most 3 M samples), samples within `0.2·res` of the boundary are moved off it along the gradient, boundary points are root-found on the grid edges (marching squares, saddles resolved at the cell centre), each cell's inside polygon is emitted on the upper and the lower surface (quads split along the ridge, the same diagonal on both), and walls stand along the boundary, fanned round their centre. A section's last `1.5·res` before its edge is linear in the distance (a round edge sampled on the grid saw-tooths) and keeps a 20 µm wall (`MIN_EDGE_MM`); boundary points take every Strand whose edge is within `0.75·res`, so a re-entrant corner of a Crossing carries a short wall spanning both Passes. Mesh coordinates are kept at 0.1 µm (`MESH_DECIMALS = 4`, finer than §7's 3 decimals: a 0.5 µm rounding on a steep wall folded µm-thin triangles). The result is closed, consistently oriented and free of self-intersections by construction — verified on the fixtures and a full ISO 50–66 run with FreeCAD 1.1's `Mesh` module (`isSolid`, `hasNonManifolds`, `hasSelfIntersections`, `countComponents`).
- *Surfaces.* `Flat`: `y` flipped so the design reads from above, the lowest point at `z = 0`. `Cylinder`: the strip `x ∈ [x₀, x₀ + W)` comes from the Construction sheet's dots (a wrapped Source draws it from the seam), the Centrelines are clipped to it and the seam drawings joined, `θ = 2π (x − x₀)/W` (exact seam, always), `r = r_c + z` with `r_c = ID/2 + band + h/2 + s/2` (the lowest section surface is at `ID/2 + band`, the band's inside at `ID/2`), the ring axis is `z = y_max − y`. A stretch `W/(2π·r_c) − 1` beyond 0.5 % is a C13 Warning (`fab-c13-ring-stretch`); a Source that is not wrapped gets the Note `fab-c13-seam`. Open Strands on a cylinder are `Error::RequiresClosedStrands`.
- *Checks.* C13: manifold (Error with the counts), more than one shell unless `allow_multi_shell` (Error), measured inner diameter vs `ring_inner_diameter(ring_size)` within `RING_ID_TOL_MM = 0.02` (Error), section thickness < `min_wall` and Width < `min_wire` (Errors, one per Strand at `Location::Strand`, fix `thicken_strand` = `FixAction::ThickenStrand { to_mm }`, `auto: false`, the caller changes the Width or section), Notes `fab-c13-mesh` (triangles, volume, shells, section, width, thickness, weave height, inner/outer diameter), `fab-c13-weight` (`weight_g` with the Material's density) and `fab-c13-overhang` (share of the area facing down more than 45° as placed). C03: narrowest opening (twice the largest distance to a Ribbon inside a hole of the footprint, measured to 1 mm) < `clearance` (Error); weave height < `detail` (Warning). M01: triangles > `max_triangles` (Warning). Report notes add `fab-note-casting-shrink` for Materials with a shrink. The engine registry lists C13 and M01 for Solid; `summary.pieces` is the shell count, `size_mm` the mesh's plan extent.
- *Rings and size runs.* `batch::ring_run_cells` now keeps **both** Width and Gap in mm under `Keep::Gap` and `Keep::Width` (as this section says; it used to scale the Width under `Gap`); the CLI resizes a cylinder Source's columns and cell from it (`cols = round(2π·r_c / cell)`, `cell = 2π·r_c / cols`), iterating when `Keep::Cells` moves `r_c`. Fixture `ring-iso54-6mm` (format 1.1): a 20 × 2 cylinder at cell 3.0142 mm, Width 1.0, Gap 0.5 → 4 Strands, measured ID 17.188 mm (17.189 in the table), volume ≈ 285.9 mm³, 2.97 g in `silver_925` (`fixture.solid.json`). ISO 50–66 by 2 gives 1, 1, 4, 1, 1, 2, 1, 1, 4 Strands.
- *3MF.* `[Content_Types].xml`, `_rels/.rels`, `3D/3dmodel.model` (`<model unit="millimeter">`, `Title`, `Designer`, `Description`, `CreationDate` only when given, `Application = Knotwork {version}`, vendor `knot:*` metadata, one object, one build item) and, with a payload, `/Metadata/knot.json` (Override content type from the payload, `application/vnd.knot+json` from the CLI) with a MustPreserve relationship — written by a small stored-ZIP writer (CRC-32, DOS date 1980-01-01, fixed order), not the `threemf` crate; `read_stored_zip` reads it back. STL is binary with an 80-byte header naming the unit.
- *Blender hand-off (M4-03).* `blender_script` writes a Python script: the scene's unit system metric, `scale_length = 0.001`, length unit millimetres (1 Blender unit = 1 mm), one collection with one Bezier curve per Strand piece (closed across a ring's seam; points simplified within 5 µm, AUTO handles) with a round bevel of the Width. Non-round sections are bevelled round (the exact section is in the mesh). Run with `blender --python FILE.py`. Not executed in Blender here (none installed); its Python was run against a stub `bpy` to check units, closure and coordinates.

### 6.7 Chart

**Stitch model** (UC-14; RFE §6). A Chart is built from the Grid Source, not from the Scene: each Grid cell is `cell_st × cell_st` stitches (default 6), the ribbon is `ribbon_st` wide (2), the Gap `gap_st` (1). Chart dimensions: `cols_st = cols × cell_st`, `rows_st = rows × cell_st` (3 × 12 at 6 → 18 × 72). Finished size `= stitches × 25.4 / count` mm (14-count → 1.814 mm/stitch → 32.7 × 130.6 mm ≈ 3.3 × 13.1 cm).

**Tile selection.** Every cell is classified from the Scaffold at its centre vertex and its four Pivots: *straight* (two opposite ports), *turn* (adjacent ports; a cusp at a Wall), *crossing-over*, *crossing-under*, *terminal* (Termination), *masked*. A curated tile library (bitmaps at `cell_st` resolution for `cell_st ∈ {4, 6, 8}` and `ribbon_st ∈ {1, 2, 3}`) paints the ribbon stitches per tile; where a cell's tile does not exist for the parameters the ribbon is rasterised from the Arc-line Centreline at stitch resolution and a Note says the tile is generated (derived). `closed_ends` selects turn tiles at the border instead of open ends.

**Symbols and legend.** One symbol per Strand colour drawn from a fixed ordered set of ≥ 24 glyphs (filled/hollow shapes, crosses, bars) chosen for greyscale distinctness — two Strands never differ only by colour (UC-14). The legend lists symbol, thread code (DMC or Anchor from a shipped colour-to-code nearest-match table), stitch count, and a skein estimate `ceil(count × k_t × pitch_mm / skein_m / 1000)` with `k_t = 4.5` thread lengths per stitch at 2 strands and `skein_m = 8 × 3` (U; convention). A backstitch row is listed when enabled.

**Grid conventions.** Bold line every 10 stitches counted from the chart's top-left; centre arrows on all four edges at `cols_st/2`, `rows_st/2`; row and column numbers every 10. **Backstitch** segments follow the ribbon edges at stitch-grid resolution and break at every under-crossing (so the over Strand reads continuous). **Fabric table**: for counts 11/14/16/18 the finished size and the fabric cut size `finished + 2 × 3 in` (76.2 mm each side). **Pages**: when the chart exceeds the paper's printable area at a 3 mm stitch cell, it is split with one-row/column overlap and repeated numbers (RFE §6 convention, 1–2 rows), and page 1 carries a page map. Chart PDFs reuse §6.2's page machinery (scale bar off, since a chart is not true-scale).

**Later**: knitting charts (gauge or 4:5 aspect, RS right-to-left, RFE §6), peyote/brick bead charts with half-bead offsets and word charts (Delica 11/0 1.6 × 1.3 U), Ink/Stitch two-rail satin SVG (min 1.5 mm).

**Implementation notes (M4-06, 2026-10-26) — chart pipeline.** `chart(source, knot, spec, fabric: Option<&Material>) -> Result<ChartModel, Error>` (`chart.rs`, `no_std`); `chart_pdf(model, material) -> Artifact` (`chart_pdf.rs`, feature `pdf`); `chart_svg(model) -> String`; `chart_issues`/`chart_report` (C14). Where the text above differs:

- *No tile library; one raster rule.* Instead of curated bitmaps per `(cell_st, ribbon_st)` with a rasterised fallback (Q8), every Strand is turned into a polyline on the physical grid and sampled at stitch centres. The polyline is derived from the Knot's routes without any Scene: a Pass through a Crossing is the straight diagonal through the Pivot; a turn round a side with no neighbour (border, Mask) goes round it with the ribbon's outer edge on the cell boundary (corner points at `cell/2 − w/2` from the cell centre); a **Wall-across** edge turns the strand back `w/2 + g/2` short of the wall, a **Wall-along** edge runs it alongside at that distance; an isolated vertex's circle is an octagon. The *band rule*: a sample belongs to a segment when, for a steep segment (`|dy| ≥ |dx|`, 45° counted steep), its row crosses the segment inside the segment's half-open y-range and the sample lies in `[x_c − w/2, x_c + w/2)`; shallow segments swap x and y. A diagonal ribbon is therefore exactly `ribbon_st` stitches in every row; even widths sit half a stitch to one side by construction. At every Crossing the under Pass loses each sample that lies within the over Pass's band widened by the Gap (`w/2 + g`) and within `cell/2 + w/2` of the Pivot (Chebyshev), so the over Strand reads continuous and the under Strand stops `gap_st` stitches short (at `gap_st = 1` the cut ends touch the over ribbon only at a stitch corner). `cell_st ≥ ribbon_st + 2`, `ribbon_st ≥ 1`, whole rows and a planar Grid are required (`Error::InvalidSetting`); cross stitch needs a Material with `fabric` (`Error::MissingSetting`).
- *ChartSpec as shipped:* `{ cell_st, ribbon_st, gap_st, mode: ChartMode::{Cross, Knit(Gauge), Bead(BeadSpec)}, colours: Vec<Rgba> (per Strand), background, bold_every, centre_arrows, backstitch, paper, page_overlap, margin_in, cell_mm (drawn stitch, 3), title, generator }`; `ChartSpec::for_grid(g)` takes the Grid's `StitchParams`. `closed_ends` and `thread: Dmc | Anchor` are not implemented (DMC only).
- *Threads and symbols.* A 39-entry DMC table (`THREADS`: code, name, approximate sRGB — U) with redmean nearest match; default Strand colours cycle 16 well-separated DMC codes (`DEFAULT_THREADS`). One legend row per distinct thread (Strands sharing a thread share a symbol); `SYMBOL_COUNT = 24` shapes (filled/hollow square, circle, triangles, diamond, bars, cross, plus, slash, asterisk, dot, ring, half square, hourglass, bow tie, tee, boxed cross) — distinct shapes, so the chart reads in greyscale; more than 24 threads repeat symbols with a C14 Warning. Cells are drawn tinted halfway to white with the symbol in black (white on dark tints). Skeins: `ceil(count × 4.5 × pitch / 1000 / 24)`, at least 1.
- *Backstitch* is the outline of the sampled raster: every stitch edge between a Strand's stitch and fabric or another Strand, merged into maximal horizontal/vertical runs (`Segment`s in stitch-corner coordinates). It breaks at every under-crossing because the Gap separates the cut ends from the over ribbon. Listed as DMC 310, 1 strand, metres and skeins (48 m per skein, U).
- *Pages.* A chart page is the paper less margins, a 14 mm header, an 8 mm footer and 8 mm gutters for numbers and arrows; at 3 mm per stitch A4 portrait holds 61 × 83 stitches. Columns and rows are split with `page_overlap` (1) repeated at each join (`split_pages`). The PDF's page 1 is the key: sizes, the fabric table (11/14/16/18 with `margin_in` = 3 in), the legend (symbol, key letter, thread, Strands, count, skeins), backstitch, and a page map with the chart page numbers; chart pages follow with bold lines every 10 counted from the chart's top-left, numbers every 10 on all four sides and centre arrows on all four edges. The 3.3 × 13.1 cm bookmark is fixture `chart-14ct-bookmark` (`fixture.chart.json` holds its expectations).
- *Export.* `ExportSettings::chart: Option<ChartModel>` carries the Chart into `export(.., Purpose::Chart, ..)` (Profile `chart_pdf`, PDF or SVG); its report is `validate`'s plus C14 (`fab-c14-symbols-repeat`, `fab-c14-colour-unused`, `fab-c14-pages`, `fab-c14-empty`) and it is gated like every Purpose; without a model the export is `Error::MissingSetting`.

**Implementation notes (M4-07, 2026-10-26) — knitting and beads.** The same raster rule samples other grids (`ChartMode::Knit(Gauge)`, `ChartMode::Bead(BeadSpec)`; `beads.rs`). *Knitting*: a gauge of `st × rows` per 10 cm gives stitches `100/st × 100/rows` mm; a cell stays physically square (`cell_st` stitches wide, `round(rows_cells × cell_mm / row_mm)` rows over the whole chart, e.g. 22 × 30 turns 4 cells of 6 stitches into 33 rows), so the knot keeps its proportions; drawn cells keep the stitch aspect (proportional graph paper instead of a fixed 4:5); every stitch is worked, the background being the main colour (key `A`); lines and numbers count from the bottom-right (`col_label`, `row_label`); no backstitch or fabric table. *Beads* (`BeadKind::{Peyote, Brick, Loom}`, `BeadSpec { kind, diameter_mm: 1.6, length_mm: 1.3 }` — Delica 11/0, U): peyote and loom beads lie with the hole across (1.3 wide × 1.6 high), brick beads stand (1.6 × 1.3); peyote offsets odd columns by half a bead down (`CellLayout::ColumnOffset`), brick odd rows by half a bead right (`RowOffset`), loom is aligned; every bead is placed (background `A`). *Word charts* (`word_chart`, `parse_word_chart`, `word_rows`, `row_runs`): a header (size, reading order, key) and one `Row n: 3 A, 2 B, …` line per row in working order — beads from the top, peyote and brick alternating direction, loom left to right; knitting from the bottom row, right-side rows `(RS)` right to left, wrong-side `(WS)` left to right; cross stitch top down with `-` for fabric. Bead and yarn colours are named by the nearest DMC colour name. Not done: brand bead colour tables (Miyuki numbers), yarn quantities, odd-count peyote and two-drop variants.

**Implementation notes (M5-10, 2026-10-27) — stitched mock preview** (FR-24 "S"; `mock.rs`). `stitched_preview(&ChartModel, &StitchPreview { px_per_stitch: 14, fabric: #f3eee2, margin_st: 4, seed })` works the chart: Aida fabric with weave noise and a darker hole at every stitch corner (cross stitch), each stitched cell as two anti-aliased round-capped legs (`\` under, `/` on top, half-width 0.23 of a stitch, shaded across like a twisted thread) in the legend row's DMC colour (its chart colour without a thread), backstitch runs in the backstitch thread; knitting draws a V of two legs per stitch (main colour included), beads a lit oval with a highlight, peyote/brick offsets kept; non-square stitches keep the chart's aspect; dpi from the stitch pitch. `knotwork render --preview stitched` (`--mode`, `--stitches`, `--material`; 14-count Aida by default) and the app's Export ▸ More outputs.

### 6.8 Fit-to-length and fit-to-field (mm layer)

`knotwork-core` produces integer candidates (repeat counts for a Border; `cols × rows` pairs for a Grid). Fab converts them to millimetres (UC-02, UC-03):

- **Fit to length.** Usable length `L_u = target − Σ exclusions` (buckle, holes). For each candidate `n`: `cell_mm = L_u / (n × unit.cells_per_repeat)`; `stretch = cell_mm / nominal_cell − 1`; accepted when `|stretch| ≤ 5 %`; otherwise a `spacer_mm = L_u − n × unit.repeat_nominal` is proposed when `0 < spacer < repeat_nominal`. `closes_within_mm = |n × cell_mm × cells_per_repeat − L_u|` (0 by construction without spacer; reported for spacer fits). Results are rounded to 0.1 mm for display, kept exact internally; at least two candidates are returned when any exist (the nearest below and above nominal).
- **Fit to field.** `avail = field − 2·margin`; `cell_mm` from `Width` when the unit is `CellRatio` (`cell = width / ratio`) or from the candidates when `Width` is mm; for each `(cols, rows)`: `resulting = (cols, rows) × cell_mm`, `slack = avail − resulting`; candidates with negative slack are dropped; sizes to 0.1 mm. Changing the margin later rescales `cell_mm` without touching Breaks (the Design is untouched).

*Implementation note (M3-04, 2026-10-26).* `knotwork fit` (06 §5) exposes Fit to length: for a Border Document the Unit is its `cols` cells at the Style's cell size and the Corner units come from the path (`BorderSource::corners`), or a bare Unit is given with `--unit`/`--cells`/`--corners`; `knotwork_core::fit_border` runs in nominal cells and `fit_to_length` converts to mm. `--policy spacer` reports nominal Units with the spacer (fab's function alone would prefer a stretch fit within the tolerance) and `--policy exact` keeps only exact fills.

### 6.9 Validation engine

**Report shape (normative; 05 serialises it, 06 emits it):** `{ "format": "knot-report", "format_version": "1.0.0", document?, ok, forced?, purpose, profile, material, size_mm, summary: Summary, issues: [Issue], notes }` with `Issue { code: "C01"…"S12", "K01", … (this spec's codes), severity: error|warning|note, message_id, params, location, measured, limit, fixes: [{ id, label_id, params, auto, action }] }`. There is no separate errors/warnings split and no other code vocabulary.

**Registry.** `check_registry(purpose, profile, material)` returns the ordered list of `CheckId`s to run; each check is a pure `fn(&Prepared, &Ctx) -> Vec<Issue>` with no I/O and no allocation beyond its output, so the engine is `no_std`. The normative list is RFE §12 (C01–C15) plus SRR §4 (S03, S05, S06, S07, S09, S12), plus three Purpose-local checks (T01 transfer fills, N01 CNC depth, M01 mesh budget):

| Code | Check | Purposes | Severity | Fixes |
|---|---|---|---|---|
| C01 | Islands / floating pieces | CutStencil, Laser(stencil) | Error | AddBridge, MergeIsland |
| C02 | Min bridge width per Material | CutStencil | Error | ScaleToLegal, WidenGap (WidenGapAll when > ¼ fail) |
| S03 | Bridge length > max (off by default) | CutStencil | Warning | — |
| C03 | Min feature / breathing room | CutStencil, Laser, Solid | Error | ScaleToLegal |
| C04 | Min part size for free pieces (6 mm) | Laser | Warning | MergeIsland |
| S05 | Min waste piece for knife blade (19 mm) | CutStencil(knife) | Warning | MergeIsland |
| S06 | Material ↔ cutter compatibility | CutStencil, Laser, Plotter | Error | SwitchProfile, SwitchMaterial |
| S07 | Frame present, margin ≥ 10, marks placed | CutStencil | Error | settings |
| C05 | Bed/mat/page fit incl. kerf and marks | Print, Laser, Plotter, Cnc | Error (Warning for CNC job size) | RotateToFit, EnableTiling, ChoosePaper, SplitPages |
| C06 | Open paths on closure layers | Laser, Plotter, Cnc | Error | AutoClose |
| C07 | Self-intersections / duplicate segments | Laser, Plotter, Cnc, CutStencil | Error | RemoveDuplicate |
| C08 | Forbidden constructs | all SVG | Error (Internal) | RemoveConstruct |
| C09 | Path/node budget | CutStencil, Plotter, Laser(bureau) | Error | SimplifyPaths |
| C10 | Units declared | all | Error (Internal) | — |
| C11 | Layer/colour map matches Profile | Laser, Plotter | Error (Internal) | — |
| C12 | Pencil-offset sanity | CutStencil | Error / Warning on paint preset | SetPencilOffset |
| S09 | Scale-to-legal computed | CutStencil | Note | ScaleToLegal |
| C13 | Mesh manifold, orientation, volume, walls, ring ID | Solid | Error | ThickenStrand, WidenGapAll |
| C14 | Chart dims, legend capacity, page overlap, greyscale | Chart | Error / Warning | SplitPages |
| C15 | Round-trip embedding present and checksum | all | Warning | — |
| T01 | No fills in transfer sheet; line weight ∈ set | TransferSheet | Error | — |
| N01 | V-bit depth vs stock | Cnc | Warning | ReduceDepth |
| M01 | Triangle budget | Solid | Warning | — |
| K01 | Tool constraints (M2-14, FR-67): Ribbon Width, Gap and the tightest inside radius of a ribbon edge (Centreline radius of curvature − w/2) against the `Tool` preset (`swivel_knife`, `beveller_3`, `v_tool_60_6`, `gouge_8`, `gouge_6`, `pyrography_pen`) | any, when a Tool is given (`--tool`) | Warning | ScaleToLegal, WidenGapAll |
| S12 | Export notes generator | CutStencil, Laser, Plotter | Note | — |

**Aggregation.** Issues are sorted by (severity, code, location) for determinism; `Summary` is filled from the prepared geometry independent of which checks ran; `scale_to_legal` is set whenever C02 or C03 fails (S09). **Gating**: `has_errors()` blocks `export` unless `force`; Warnings and Notes never block. **JSON** is the `knot-report` 1.0.0 document of 05 §6.8 (schema `docs/reference/knot-report-1.schema.json`, `knotwork schema report`): fab derives `Serialize` for `ValidationReport`, `Issue { code, severity, message_id, params, location, measured, limit, fixes }`, `Location` (tagged by `kind`: `global`, `point`, `strand`, `crossing`, `page`, `island`, `bridge`, `path`, `layer`, with `at: [x, y]` in mm where a point applies) and `Fix { id, label_id, params, auto, action }` with `FixAction` tagged by `action` (`{ "action": "scale_to_legal", "s": 1.25, "new_size_mm": [w, h] }`); the caller (`knotwork-cli`, the app) adds the envelope keys `format`, `format_version`, `document`, `ok`, `forced` and round-trips the result through `knotwork_format::ReportDto`. Fluent message ids are `fab-{code}-{what}` (e.g. `fab-c01-island`, `fab-c02-bridge`), fix labels `fab-fix-{id}` (e.g. `fab-fix-scale-to-legal`), with named params — numbers, `{ value, unit }` quantities or text. *Corrected M2 (2026-10-26):* the draft's `{ message: { id, args }, location: { kind, id?, x_mm, y_mm }, fixes: [{ id, label }] }` under `"schema": "knot.report/1"` was superseded by the shape above (review B6.1).

### 6.10 Batch, size runs, filename templates, calibration

**Size runs** (06 §6.14 delegates here). `batch::size_run(&SizeBase, sizes, keep)` yields one `SizeStep` per requested size: `Keep::Gap` holds `gap_mm` and scales `cell_mm` and `width_mm` together while re-deriving the integer repeat so the overall size lands within one cell of the request (the exact resulting size is reported); `Keep::Width` holds `width_mm`; `Keep::Cells` holds the cell counts. For rings, `ring_run_cells` uses §6.6's `r_c` so the band circumference is exact. Each step is validated independently; the CLI exits 2 if any fails without `--force` but writes the passing ones.

**Filename templates** (06 §4.2 grammar, implemented here):

```
template := ( literal | "{" token [":" width] "}" )*
token    := design | profile | purpose | material | view | format | ext | size | w | h | cell
          | system | ring | seed | index | strands | date
```

Defaults: `{design}.{ext}`; `{design}_{size}.{ext}` for size runs; `{design}_{system}{ring}.{ext}` for ring runs; `{design}_{profile}_{size}.{ext}` when a Profile is given; two-layer sets append `_overs`/`_unders`, mat tiles `_s{index:02}`. Unknown tokens are `Error::Template`; expansions are sanitised (`/ \ : * ? " < > |` → `-`); `{w}`/`{h}` are mm to one decimal; `{date}` is `YYYYMMDD` supplied by the caller (fab has no clock).

**Calibration data** (SRR §5). *Pencil offset*: the wizard cuts a 20.00 mm square window; the user traces and measures the outer graphite edge three times; `calibrate_pencil_offset` returns `(mean − 20)/2`, rejects fewer than 3 readings or a spread > 0.2 mm (derived), and `record_test` stores it as `Graded { value, confidence: S, tested_by: { who, date, tool, PencilTrace } }` on the user's Material copy. *Tear test*: a coupon with bridges 0.5–3.0 mm × 5–40 mm, 20 trace cycles, 20 roller passes, 5 wipes; the record lists the first failing (width, length) pairs; `tear_test_result` sets `min_bridge = 1.25 × smallest surviving width` and `max_bridge_length` to the longest surviving at that width; `record_test` upgrades the field's confidence to S, sets `tested_by`, and un-hides `pp_sheet`. *Kerf*: the LightBurn vernier value `D.E/40` is recorded as `KerfVernier` (RFE §2.1).

## 7. Implementation decisions

- **Presets are embedded JSON.** Shipped Profiles, Materials, Papers and Beds are JSON files compiled in with `include_str!` and parsed once (lazily) with `serde_json` using its `alloc` feature so the preset layer stays `no_std`. The JSON shape is the Preset schema that `knotwork-format` publishes (05 §6.5); fab does not depend on `knotwork-format`, so the schema conformance test lives in 09 and the fab types derive `serde` directly. User presets arrive as the same JSON through `load_*`/`merge_material`; edited numeric fields drop to confidence U unless `tested_by` is supplied. *Implementation note (M2, 2026-10-26):* the shipped presets are Rust `static` data in `knotwork-fab` (no JSON parsing in fab, no `serde_json` dependency); the bundled `*.material.json`/`*.profile.json`/`*.tool.json` files live in `crates/format/presets/`, and `knotwork-cli`'s `fabconv` and `toolconv` tests assert that every file equals fab's shipped value field for field and that every fab setting round-trips through its DTO (09 §3 S4). User presets are parsed by `knotwork-format` and converted in `knotwork-cli`/`knotwork-studio`.
- **Emitters behind features.** `pdf` → `krilla`; `dxf` → `dxf`; `mesh` → `threemf` + `stl_io`; all `std`. Without any feature the crate still builds `no_std` with presets, validation, `fit`, `batch`, `stencil`/`laser_layers` geometry (via `knotwork-geom`'s `alloc` path) and `Artifact` as pure data — the app on wasm32 enables `pdf` only.
- **Validation is `no_std` and pure.** Checks are plain functions over `Prepared`; the registry is a static table; no check allocates a map. `validate` wraps everything in a defensive guard so a geometric degenerate (empty Scene, zero-area window) yields `Issue`s, never a panic (00 §4; property test in §8).
- **Messages are Fluent ids plus args.** `FluentMsg { id: &'static str, args: Vec<(&'static str, Arg)> }`; no English in the crate except `Labels` defaults passed in by the caller (03 §4.2 pattern). The `fab-*` ids are enumerated in a generated list for the i18n test.
- **Artifact carries the format's embedding payload opaquely.** `EmbeddingPayload { bytes, mime }` is produced by `knotwork-format` and passed in; fab embeds it where the format allows (PDF attachment, 3MF MustPreserve part, DXF `999` comment lines) and reports `EmbedState::Deferred` for SVG/PNG so the caller composes with `knotwork-format::inject_svg/inject_png` (03 §5 contract). Fab never computes checksums; C15 compares the payload's declared fingerprint with `knotwork_geom::scene_fingerprint`.
- **Determinism.** All collections are `Vec`/`BTreeMap`; issue and item orders are canonical; floats are rounded to 3 decimals before any emission; `krilla` is driven with a fixed document id and no timestamps unless the caller supplies `CreationDate`; 3MF ZIP entries use stored compression and fixed ordering; DXF handles are sequential. Same inputs → byte-identical Artifacts on x86_64, aarch64, wasm32 (TR-24).
- **Size budgets.** Default caps surface as Warnings before they become machine errors: SVG 5,000 paths / 3,000 nodes per Profile; PDF pages ≤ 100 per Artifact (tiling beyond that is almost certainly a wrong paper choice); mesh ≤ 500,000 triangles (M01) with `max_triangles` adjustable; DXF ≤ 5 MB (Easel, RFE §4).
- **Geometry stays in geom.** Fab never implements offsets, booleans or flattening itself; every polygon operation goes through `knotwork_geom::apply_offset`/`apply_offset_with_gap`, `material_map`/`stencil_scene` (the M2 names of `true_geometry`/`bridges`, 02 §5), the `Booleans` trait on `Polys`, `to_arc_polyline`, `flatten`, `lift`. The only new geometry here is placement (frames, marks, bridge rectangles, inlay mirroring, sweeps), which keeps the 1 µm integer convention by calling geom.
- **Incremental form.** `stencil` and `solid_mesh` expose `*_builder().step(budget)` iterators for Scenes over 2,000 crossings (TR-05); PDF tiling is per page. *M2 status (2026-10-26):* there is no `stencil_builder` yet — `stencil` is one call; geom's material map (windows, Bridges, Island graph) is already built in steps inside `LayoutBuilder`'s stencil stage (02 §6.16).

## 8. Testing decisions (seam S3)

Tests target `Scene + Purpose + Profile + Material → Artifact` (00 §3) with fixtures in `docs/spec/fixtures/<format_version>/<name>/` (09 §2); goldens are taken after 3-decimal rounding.

- **Island and bridge fixtures.** `stencil-plait-4x4-pet190`: 24 Crossings (`2·4·4 − 4 − 4`), 48 bridge metrics (two sides per Crossing), zero Islands at the preset Gap, every `min_width_mm ≥ 1.5`; with Gap 0 **and no outline** the Island count equals the enclosed Region count (with the default outline a Gap of 0 leaves 0.45 mm Bridges: zero Islands, C02 Errors instead). `solomon-2x2`: every enclosed Region — the four cell-centre lenses and the central diamond (Euler: 6 Regions incl. the outer one, derived) — is an Island before bridging; after bridging at the preset Gap, zero Islands and the report offers no fixes. A Masked L-shape fixture has exactly one Island whose `AddBridge` fix, applied, yields zero.
- **Fix order.** On `stencil-plait-4x4-pet360` with `min_bridge = 1.0` artificially raised to 3.0, the first fix is `ScaleToLegal` with `s = 3.0 / min(bridge_i)`, then `WidenGap`, then `AddBridge`; `MergeIsland` appears only for Islands. No fix ever reduces `width_mm` or `gap_mm`.
- **Golden SVG per Profile.** `lightburn`: exactly three `<g>` layers with `#FF0000`/`#0000FF`/`#000000` and LightBurn labels; all Cut paths end in `Z`; zero coincident segments. `cricut_12x12`: path count asserted (`≤ 5000`), all `fill-rule="evenodd"`, no stroke attributes, `width="…mm"`. `glowforge`: one colour per operation, no `<text>`. `silhouette_svg`: `width`/`height` in mm plus `viewBox`. Forbidden-construct scan over every golden.
- **Silhouette DXF header.** `$ACADVER = AC1012`, `$INSUNITS = 4`, `$MEASUREMENT = 1`, `$EXTMIN/$EXTMAX` equal the bounds; entity set ⊆ {LINE, ARC, LWPOLYLINE}; no `BLOCK`. `generic_dxf2000`: `AC1015`, layers `CUT/SCORE/ENGRAVE/REG` with ACI 1/5/7/30.
- **Kerf dimensional tests.** A 40 × 40 mm square window inside a 60 mm frame at kerf 0.20: `Cam` mode leaves geometry at 40.000 and the report's note predicts a 39.8 mm part / 40.2 mm hole (RFE §2.4); `Baked` mode emits the outer contour at 40.200 and the hole at 39.800 so the physical part is 40.0. `bake_kerf` returns `Err` when a hole narrower than the kerf would vanish.
- **PDF structure snapshot.** For `a4`: MediaBox `[0 0 595.276 841.890]`; the scale bar path spans exactly `283.465 pt` (100 mm); instruction text present; no `UserUnit`. Tiling a 600 × 400 mm Scene on A4 portrait with margin 5 and overlap 10 yields `cols = ceil((600 − 10)/190) = 4`, `rows = ceil((400 − 10)/277) = 2`, plus a page map; registration cross centres coincide across neighbours to 1 µm. Mirror leaves marks unmirrored (text path bytes identical).
- **Transfer sheet.** No fill operators in any page stream; stroke widths ∈ {0.25, 0.35, 0.5} mm in pt. With ribbon edges and stop-cut ticks enabled, stroke the union of the visible `RibbonBody` items as closed contours: cuts span the visible Ribbon and meet its edges, including one-sided slivers and cuts at piece ends, with internal piece seams removed. With ticks disabled, draw open `RibbonEdge` paths. Centreline-only sheets use the separate `stop_cut_ticks` marks: count = 2 × Crossings; a tick on a True Scene is a `GapCut` whose ends are corners of the trimmed body, a fallback tick is `tick_mm` long and ⟂ the under tangent within 1e-6.
- **V-bit depth table.** `vbit_depth(w, 90) = 0.5·w`; `(w, 60) = 0.8660·w`; `(w, 30) = 1.8660·w` to 4 decimals; stock warning at `stock = depth + 0.99`, none at `depth + 1.01`. Stopped centrelines: open polyline count = Σ under-passes per Strand (+1 for closed Strands with ≥ 1 under-pass); gap between consecutive pieces equals `2·((w/2 + g + o)/|sin φ| + w/2)` within 1 µm.
- **Inlay.** Female and male (mirrored back) correspond within 0.02 mm after inverse offset.
- **Ring ID vs ISO table.** ISO 52 → 16.552, 60 → 19.099, 70 → 22.282 (±0.005); US 7 → 17.320; UK N (n = 13) → `C = 56.25` → 17.905; `ring_size_from_diameter` inverts to 1e-9. Size run `ISO:50-66:2` yields 9 sizes.
- **Manifold checks on generated rings.** For ISO 52/60/70 plaits with `HalfRound` and `RoundedRect` sections, `base_band ∈ {None, Some(0.8)}`: `manifold_check.ok`, volume > 0, innermost vertex radius = `ID/2 + base_band` within 2 µm, strand width measured as arc length at `r_c` = `width_mm` within 0.05 mm (UC-10). 3MF unzips with `unit="millimeter"`, required metadata and the MustPreserve relationship.
- **Chart stitch counts.** UC-14 fixture: `cols_st = 18`, `rows_st = 72`, finished 32.7 × 130.6 mm, bold lines at 10/20/…, centre arrows at 9 and 36, legend rows = Strand count (3), symbols pairwise distinct in greyscale; backstitch breaks = under-crossings. Page split of a 40 × 200 stitch chart on A4 overlaps one row and emits a page map.
- **Validation JSON golden.** The `knot-report` 1.0.0 document (05 §6.8) for `stencil-plait-4x4-pet190` with Gap 0 and no outline under `cricut_12x12`: C01 Errors with locations, S09 Note with `s`, S12 notes; byte-identical across platforms.
- **Property: validation never panics.** `proptest` over random Grid Designs (1–30 cells, random Breaks/Masks), random Purposes/Profiles/Materials and random settings within type ranges: `validate` returns; `export` returns `Ok` or a typed `Err`; `apply_fix` on every offered fix returns an outcome. Also: for every preset pair, `check_registry` is non-empty and contains C10.
- **Presets.** Every shipped JSON parses; every C/U field has a `confidence`; `pp_sheet.hidden == true`; `vinyl_adhesive.laser == Never`; `ply_3.laser == Only`; `merge_material` with a numeric override and no `tested_by` yields U.

## 9. Out of scope

- GUI, file I/O, clipboard, printing dialogs (06, 07); fab returns bytes only.
- Generating the embedding payload, document checksums, compact codes (05); fab only places an opaque payload.
- Chip-carving mode (FR-71, later; the thermal-transfer preset landed in M5-08, §6.2 implementation notes); nesting by true shape (part-in-hole), a darker under-band in the shading. Nesting by bounding boxes and engrave hatch shading landed in M4-08 (§6.4 implementation notes). Box wrap landed in M3-10 (§6.2 implementation notes); a lid Design of its own is later.
- G-code generation, toolpath simulation, V-carve inlay toolpaths (CAM is the user's program). The heightmap PNG landed in M4-05 (§6.5 implementation notes).
- Ink/Stitch two-rail satin SVG (FR-70 C; §6.7 "later"); knitting, bead and word charts landed in M4-07 (§6.7 implementation notes).
- Bails and pendant attachments, Blender add-on, IGES/STEP curves (FR-69 C).
- Layered PSD export for Procreate (UC-13) — a render concern; landed in M5-08 (03 §6.11).
- Any mutation of a Design: fixes that change the Design (scale, Gap) are returned as `DesignDelta` for the caller to apply upstream.
- Material science: fab ships the published and convention values and the protocols that measure them; it does not derive bridge strengths.

## 10. Open questions

1. **Bridge rectangle placement when the shortest separation crosses a Crossing.** The narrowest separation from an Island may land on an over Ribbon where a bridge would break the weave reading. *Proposed default*: search the Island boundary for the shortest separation that does **not** intersect an over piece; fall back to the global shortest with a Warning.
2. ~~**Two-layer split rule for Strands with an odd number of Crossings or Terminations.**~~ **Resolved by the M2 implementation (2026-10-26):** every `RibbonBody` piece is centred on one Crossing, so it goes to the stencil of its Pass at that Crossing; crossing-free Strands go to the overs (§6.3 implementation notes). Terminated pieces are untested until Terminations reach the editor.
3. ~~**Registration marks on non-repeating stencils.**~~ **Decided as proposed (M2, 2026-10-26):** `StencilSpec.registration_pair` (and every two-layer set) places a pair at the midpoints of the Frame margins at the ends of the long axis without a repeat (§6.3).
4. **Kerf default for `glowforge`.** Glowforge has no CAM kerf setting, so Baked is proposed, but bureaus differ. *Proposed default*: Baked with the Material's kerf; `ponoko` Cam-off/Baked as well, with the note recommending a test cut.
5. **Hairline stroke width in fabrication SVG.** 0.1 mm proposed; some importers treat < 0.25 pt as invisible. *Proposed default*: 0.1 mm, user-editable on the Profile.
6. **Default `base_band` for rings.** An open lattice ring (no band) is faithful to the knot but weak at small sizes. *Proposed default*: `None`, with C13 Warning when any Strand section would be unsupported for more than `10 × min_wire` of length.
7. **Skein estimate constants.** `k_t = 4.5`, skein 8 m × 3 for 2 strands are conventions. *Proposed default*: ship as U, editable per thread brand; collect field data.
8. **Tile library coverage for Chart.** Hand-curated tiles for `cell_st ∈ {4, 6, 8}` only; other values rasterise. *Proposed default*: accept, Note the fallback.
9. **DXF for CNC: `R2000Layered` vs R12 `POLYLINE/VERTEX`.** Older CAM may lack `LWPOLYLINE`. *Proposed default*: `R2000Layered` only; add an R12 flavour if a Profile needs it.
10. **Simplification algorithm.** RDP on flattened polylines loses arcs. *Proposed default*: RDP for Cricut/Silhouette SVG (consumers flatten anyway); for DXF prefer dropping biarc segments shorter than the tolerance instead.
11. **Depth annotation placement** beside Strands can collide with marks. *Proposed default*: per-Strand placement on the longest piece, pushed outward until clear of other items; per-Crossing only on request.
12. ~~Where does `frame_rect` live?~~ **Decided (review 2026-10-24):** geom owns `Scene.frame` via `LayoutOptions.frame_margin_mm`; fab passes the margin and reads the result.
13. **WidenGap beyond the geometric ceiling** (M2 finding, 2026-10-26). The under piece between two Crossings vanishes once `w/2 + g + o ≥` half the inter-crossing distance (≈ `g + o ≥ 2.035 mm` on 10 mm cells at the default Width), yet C02 offers `WidenGap`/`WidenGapAll` to any required width. *Proposed default*: compute the ceiling per failing Bridge from its two neighbouring Crossings and offer WidenGap only below it, leaving `ScaleToLegal` as the only fix above.
14. **Gap 0 with an outline** (M2 finding). With the default outline a Gap of 0 still yields `o`-wide Bridges (0.45 mm at w = 3 mm), so the user story "every enclosed Region is an Island" (F11) holds only with no outline. *Proposed default*: keep the geometry (the kerb is material) and let the Stencil preview show the 0.45 mm Bridges failing C02.
