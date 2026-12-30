# `knotwork` — command-line reference (knotwork-cli 0.1)

The `knotwork` binary renders, converts, generates, analyses and shares Celtic
knotwork. It is a thin wrapper over the Knotwork crates: every step of the pipeline
(Source → Scaffold → Knot → Scene → Artifact) is one call into `knotwork-core`,
`knotwork-geom`, `knotwork-render`, `knotwork-fab` or `knotwork-format`. This page documents what
0.1 implements; the design is in [`docs/spec/06-platform-cli.md`](../spec/06-platform-cli.md)
(§5.1 lists what lands later) and the terms are those of [`CONTEXT.md`](../../CONTEXT.md).
Use `knotwork --help` to list commands and `knotwork <command> --help` for
options. See also the [CLI help snapshots](../../crates/cli/tests/snapshots).

- [Install](#install) · [Conventions](#conventions) · [Global options](#global-options)
- Commands: [`render`](#knotwork-render) · [`check`](#knotwork-check) · [`convert`](#knotwork-convert) · [`random`](#knotwork-random) ·
  [`analyze`](#knotwork-analyze) · [`fit`](#knotwork-fit) · [`schema`](#knotwork-schema) · [`compact`](#knotwork-compact) ·
  [`presets`](#knotwork-presets) · [`import`](#knotwork-import) · [`batch`](#knotwork-batch) · [`watch`](#knotwork-watch) ·
  [`nest`](#knotwork-nest) · [`worksheet`](#knotwork-worksheet) · [`pack`](#knotwork-pack) · [`glyphs`](#knotwork-glyphs) · [`fill`](#knotwork-fill) · [`licences`](#knotwork-licences)
- [Exit codes](#exit-codes) · [JSON output](#json-output) · [Determinism](#determinism)

## Install

After the first release, install from crates.io with `cargo install --locked knotwork-cli`.
To build the current checkout instead:

```text
cargo install --locked --path crates/cli      # from the repository root
```

`knotwork --version` prints the crate versions, supported Document format range
and PRNG. Each Document is saved with the earliest [format version](format.md)
its features require.

```text
knotwork 0.1.0
knotwork-core 0.1.0
knotwork-geom 0.1.0
knotwork-render 0.1.0
knotwork-fab 0.1.0
knotwork-format 0.1.0 (document format 1.0.0 through 1.6.0)
prng: chacha8
```

## Conventions

**Inputs.** Wherever a command reads a Design (`<IN>`), it accepts:

- a `.knot` file — any supported `format_version`; older majors are migrated on the
  fly (see the [format reference](format.md#9-versioning-and-migration));
- an SVG or PNG exported by Knotwork with an embedded Document;
- `-` for standard input (any of the above);
- `compact:<CODE>` — a Compact code, e.g. `compact:K10203000093`;
- a share link `…#k=<CODE>`.

**Outputs.** `-o <path>` writes atomically (a temporary file, then a rename); `-o -`
or no `-o` writes to standard output. Binary output (`png`, `pdf`) is refused on a
terminal unless `--force-tty`. With `--json` the envelope owns standard output, so
the Artifact must go to a file (`-o <path>`).

**Human output** — one summary line per result, warnings, errors — goes to standard
error; `-q` keeps errors only.

**Sizes are physical and always carry a unit** (`mm`, `cm`, `in`, `px`):
`--size 89mm` fits the Design's longest side (Grid: `max(cols, rows) × cell`; Free
graph: the vertex bounding box) to 89 mm; `--size 89x60mm` fits inside the box;
`--size 512px` is pixels at `--dpi` (png only). `--cell 12` sets the cell pitch in mm
instead. A unitless `--size` is a usage error (exit 1); cell counts go through
`knotwork random --grid CxR`.

For a Grid, `--size` corresponds to **Grid · longest side** in the editor.
The artwork's outer edges can fall inside or outside that extent. The editor's
**Artwork · longest side** and **Including Frame** measure different boundaries.

## Global options

Accepted before or after the subcommand.

| option | meaning |
|---|---|
| `--json` | Print exactly one JSON envelope on stdout instead of human output ([JSON output](#json-output)). |
| `-q`, `--quiet` | Errors only on stderr. |
| `-v`, `--verbose` | More detail on stderr: `-v` info with timings, `-vv` debug. |
| `--color auto\|always\|never` | Colour human output on stderr. `auto` (default): when stderr is a terminal and `NO_COLOR` is unset. |
| `--presets-dir <DIR>` | Directory of user preset files (`*.style.json`, `*.material.json`, `*.profile.json`). Its `packs/` subfolder holds the packs `knotwork pack install` installs; their Presets resolve after the loose files and before the bundled ones ([`knotwork pack`](#knotwork-pack)). Env: `KNOTWORK_PRESETS`. |
| `--pack <DIR>` | A Pattern pack folder whose Zoomorph glyphs (`heads/*.json`) Designs may name; repeatable, later packs shadow earlier ones and all shadow the built-in glyphs. Used by `render`, `check`, the fabrication renders and `glyphs`. Without it a glyph that is not built in prints `Zoomorph glyph … is not installed` and its ends are drawn as points. |
| `-h`, `--help` | Help (`-h` short, `--help` long). |
| `-V`, `--version` | Versions (above). |

## `knotwork render`

Render a Document to SVG, PNG, PDF or DXF — or, for the Solid Purpose, to a 3MF, STL
or OBJ mesh or Blender curves; a layered PSD, layer PNGs, mock previews, animated GIF/APNG
and thermal-transfer stencils are the [Art outputs](#art-outputs).

```text
knotwork render [OPTIONS] <IN>
```

| option | values | default | meaning |
|---|---|---|---|
| `-o`, `--output <OUT>` | path or `-` | stdout | Output. |
| `--format <FORMAT>` | `svg`, `png`, `pdf`, `dxf`, `txt`, `3mf`, `stl`, `obj`, `blender`, `psd`, `zip`, `gif`, `apng` | from the output extension, else `svg` | `svg`: SVG in mm (for `laser`/`plotter`: the fabrication SVG with the Profile's layer colours). `png`: PNG at `--dpi` (for `laser`/`plotter`: a preview of that SVG). `pdf`: true-scale PDF (Print or Transfer sheet). `dxf`: DXF in mm for the fabrication Purposes — R13 flat (`$ACADVER AC1012`, everything on layer `0`, LINE/ARC/LWPOLYLINE only) for `silhouette_dxf`, 2000 layered (`AC1015`, layers `CUT`/`SCORE`/`ENGRAVE`/`REG` or the Profile's names) otherwise. For `cnc`: `svg`/`dxf` are the CNC layers and `png` a preview of them, or the relief heightmap with `--heightmap` — see [CNC](#cnc). `3mf`, `stl`, `obj` and `blender` (a `.py` script) are the Solid outputs — see [Solids](#solids) — and imply `--purpose solid` (with another Purpose they exit 1); `glb` exits 4; `tex` is a Document export — use `knotwork convert --format tex` (exit 1). `txt`: the word chart of `--purpose chart` (any other Purpose exits 1). |
| `--purpose <PURPOSE>` | `screen`, `print`, `transfer`, `stencil`, `laser`, `plotter`, `cnc`, `solid`, `chart` | implied by `--profile`; else `screen` for svg/png, `print` for pdf, `laser` for dxf, `solid` for 3mf/stl/obj/blender | The declared intent. `transfer` = Transfer sheet: Ribbon edges at a fixed line weight. `laser` and `plotter` write svg, png and dxf; `stencil` writes svg and dxf (and the Stencil preview as svg or png, see `--view stencil`); `cnc` writes the CNC layers as svg or dxf and the relief heightmap as png — see [CNC](#cnc); without `--profile` it uses `generic_cnc`. `chart` writes a stitch, knitting or bead chart of a Grid Design — see [Charts](#charts). `solid` writes a printable mesh or Blender curves — see [Solids](#solids). |
| `--profile <ID\|FILE>` | e.g. `lightburn`, `cricut_12x12`, `silhouette_dxf`, `my.profile.json` | the Purpose's generic Profile (`generic_dxf2000` for dxf) | The machine or program (`knotwork presets list --kind profile`). A Profile implies its Purpose: `lightburn`, `xtool`, `glowforge`, `generic_laser`, `ponoko` → laser; `cricut_*`, `silhouette_*`, `generic_plotter` → stencil (or plotter with `--purpose plotter`); `carbide_create`, `vcarve`, `easel`, `generic_cnc` → cnc. A `--purpose` the Profile does not serve is a usage error. |
| `--material <ID\|FILE>` | e.g. `pet_190`, `ply_3`, `my.material.json` | none | The stock (`knotwork presets list --kind material`): its limits drive the Validation report. |
| `--kerf <MM>` | number | the Material's | Laser kerf. A Baked-kerf Profile (`glowforge`, `generic_laser`, `ponoko`) grows outer cut contours and shrinks holes by kerf/2 so parts cut to size; a Cam-kerf Profile (`lightburn`, `xtool`) leaves the geometry and the report notes the value to set in the CAM. A kerf that would close a hole or merge two parts exits 2. |
| `--order <ORDER>` | `strand`, `layer`, `inner-first` | laser cuts: the Profile's (`inner-first`); pens: `strand` | Laser/plotter path order. `inner-first`: holes and nested contours (or Strands) before the ones around them, the Frame last. |
| `--layers <LIST>` | comma list of `cut`, `score`, `engrave`, `registration` | all | Laser/plotter: the operation layers to write. Plotter: `--layers cut` cuts the ribbon outlines with a knife; otherwise pen Centrelines on the draw layer. |
| `--engrave <ENGRAVE>` | `regions`, `regions-a`, `regions-b`, `ribbons`, `none` | `regions` | Laser: the engrave fills — every enclosed Region (the background between Ribbons), one chequerboard parity, or the ribbon bodies; one even-odd compound path. |
| `--score <SCORE>` | `centrelines`, `edges`, `none` | `centrelines` | Laser: the score layer — Centrelines (broken where each under Ribbon ends unless `--under-gap none`) or the ribbon edges (a swivel-knife or V-tool guide). |
| `--pen-width <MM>` | number | `0.35` | Plotter: stroke width of the pen layer. |
| `--tool <ID\|FILE>` | e.g. `swivel_knife`, `v_tool_60_6`, `my.tool.json` | none | The tool the result is worked with (`knotwork presets list --kind tool`): check `K01` warns when the Width, Gap or tightest inside radius is finer than the tool allows. |
| `--frame-margin <MM>` | number | `15` | Stencil: Frame margin around the design (`S07`: at least 10). |
| `--pencil-offset <MM>` | number | the Material's calibration, else 0.30 (0.5 mm pencil) | Stencil: every window is inset by this so the traced line lands on the design edge (`C12`; `0` for paint). |
| `--repeat <MM>` | number | none | Stencil: repeat length L of a Border; a start and an end registration mark L apart in the Frame margin, the start one with a 1.5 mm asymmetry notch. |
| `--registration <KIND>` | `crosshair`, `tick`, `none` | `crosshair` with `--repeat` or `--two-layer`, else none | Stencil: crosshair = two 6 mm slots `max(1, min feature)` wide; tick = a ⌀ 2 mm hole. Given without `--repeat`, a pair at the midpoints of the long-axis margins. |
| `--two-layer` | flag | off | Stencil: also write the overs and unders stencils (`OUT_overs.EXT`, `OUT_unders.EXT`) with identical registration marks; windows overlap 0.75 mm at every over/under junction. Needs `-o`. |
| `--mat-tiles` | flag | off | Stencil: when the Frame exceeds the Profile's mat, also write sections that fit (`OUT_s01.EXT`, …), each with its own Frame, shared registration marks at every cut and a scored section number; the bed-fit error becomes a note. Needs `-o`. |
| `--style <PRESET-ID\|FILE>` | e.g. `knot.bold`, `my.style.json` | the Document's Style | Replace the Style with a Preset (`knotwork presets list --kind style`) or a Style preset file. |
| `--view <VIEW>` | `finished`, `skeleton`, `construction`, `xray`, `stencil` | `finished` | Finished: Ribbons, outlines and under-gaps. Skeleton: Centrelines only. Construction: dots, Breaks and faint bands. X-ray: Finished plus the hidden under Passes. Stencil (with `--purpose stencil`; also what stencil png output draws): the Stencil preview — material, cut windows with the design edge, Bridges (narrower than the Material's minimum dashed red) and Islands (red). |
| `--size <L[unit]\|WxH[unit]>` | `89mm`, `3.5in`, `9cm`, `89x60mm`, `512px` | the Document's size | Physical size (see [Conventions](#conventions)). |
| `--cell <MM>` | number | the Document's `cell_size` | Cell pitch in mm (instead of `--size`). |
| `--keep <WHAT>` | `gap`, `width`, `cells`, `none` | `none` | With `--size` or `--cell`: the Style length kept in mm. `gap` keeps the Gap (the ribbon scales with the cell), `width` keeps the Width (the Gap scales), `cells` scales both, `none` keeps the Document's units as stored (ratios scale, mm stay). |
| `--under-gap <none\|break\|MM>` | `none`, `break`, a length (`0.8mm`) | `none` (laser score: `break`) | Skeleton View and plotter pens: `none` = one continuous path per Strand (path count = Strand count, `vpype linemerge` is a no-op); `break` = break at every under-crossing where the Ribbon's under-gap ends; `<mm>` (plotter) = stop the under line that far from the over Centreline (`<mm>/sin φ` of arc length each side). Laser: `none` scores whole Centrelines. |
| `--dpi <N>` | number | `300` | Raster resolution for png (and `px` sizes). |
| `--paper <PAPER>` | `A5`, `A4`, `A3`, `Letter`, `Legal`, `Tabloid`, `WxHmm` | `A4` | PDF paper; the orientation follows the design. |
| `--margin <MM>` | number | `5` | PDF printable margin. |
| `--tile` | flag | off | PDF: tile across several sheets with 10 mm overlap, crop and registration marks, numbering and a page map. |
| `--mirror` | flag | off | PDF: mirror the design (iron-on transfer); marks and text are not mirrored. |
| `--no-scale-bar` | flag | off | PDF: omit the 100 mm scale bar. |
| `--depth-annotations <DEG[,strand\|crossing]>` | `60`, `90,crossing` | none | PDF, `print` or `transfer` (04 §6.2): the V-bit depth `d = w / (2·tan(θ/2))` for the Ribbon Width — 90° → 0.5 w, 60° → 0.866 w — as `d = 2.60 mm` (2.5 mm single-stroke text, 0.25 mm line) once beside each Strand's longest straight piece (`strand`, default) or beside every Crossing. A label with no clear spot beside its Strand goes above the design. Any other output or Purpose is a usage error. |
| `--box-wrap <WxDxH[mm]>` | `120x80x30` | none | PDF, `print` or `transfer`: wrap the design around a box of W (front/back) × D (sides) × H (height) mm. The design is one band 2·(W+D) long that starts at the front-left corner and runs front → right → back → left; each side shows its stretch at true scale, centred on the height. A band whose length differs from the perimeter by more than 0.5 mm (for a Grid: cols × cell) is a `C05` warning `box-wrap-perimeter`; a band taller than H is `box-wrap-height` (clipped); a layout that does not fit the page is the error `box-wrap-page-fit` (fixes: rotate, larger paper). Not with `--tile`. |
| `--box-layout <LAYOUT>` | `net`, `strips` | `net` | With `--box-wrap`: `net` = the box net on one page — the lid (empty, labelled) with the four sides folded out around it, every side's top edge against the lid, fold lines dashed (3/2 mm), the cut outline solid; `strips` = four strips (1 front, 2 right, 3 back, 4 left) one under the other, each with its cut outline and 4 mm corner marks above and below both ends, on as many pages as needed. |
| `--box-fit` | flag | off | With `--box-wrap`: scale the design uniformly so its length equals the perimeter (the Width scales too; note `fab-note-box-wrap-scaled`). |
| `--mode <MODE>` | `cross`, `knit`, `bead-peyote`, `bead-brick`, `bead-loom` | `cross` | Chart: counted cross stitch on Aida, stranded knitting at `--gauge`, or beads. |
| `--gauge <STxROWS>` | `22x30` | `22x30` | Chart, knitting: stitches × rows per 10 cm; the rows per cell scale so cells stay square, and the chart is drawn on proportional graph paper. |
| `--bead-size <DxL>` | `1.6x1.3` | `1.6x1.3` (Delica 11/0, U) | Chart, beads: bead diameter × length along the hole, mm. Peyote and loom beads lie with the hole across (L wide, D high), brick beads stand (D wide, L high). |
| `--stitches <CELL,RIBBON,GAP>` | `6,2,1` | the Grid's `stitch` parameters, else `6,2,1` | Chart: stitches (or beads) per cell, ribbon width and Gap at under-crossings. Needs RIBBON ≥ 1 and CELL ≥ RIBBON + 2. |
| `--no-backstitch` | flag | off | Chart, cross stitch: no backstitch outlines. |
| `--ring <SYS:SIZE>` | `ISO:54`, `US:7`, `UK:N½`, `DE:17.2` | the Source's own diameter | Solid: a ring of this size. A cylinder Source (a lattice wrapped round its y axis) is resized so its strip is exactly the circumference at the section centroid (`--keep gap` or `width` keep both Width and Gap in mm, `cells` scales them); any other Source exits 1. |
| `--section <SECTION>` | `round`, `half-round`, `d`, `rect`, `rounded-rect` | `round` | Solid: the cross-section swept along every Strand — round wire ⌀ Width; half-round (flat face inward, half as thick); D (round with a flat inner face 0.7 × Width); a flat strip Width × `--thickness` with square or 0.2 mm rounded edges. |
| `--thickness <MM>` | number | 0.8 × Width | Solid: the strip thickness of `rect` and `rounded-rect`. |
| `--weave-height <MM>` | number | the section thickness (heightmap: half the Width) | Solid: how far an over Pass sits above the under Pass it crosses (centreline to centreline). CNC heightmap: the same step between over and under in the relief. |
| `--base-band <MM>` | number | none (openwork) | Solid: a solid band this thick under the knot — a smooth inside for a ring, a backing plate for a pendant. |
| `--mesh-resolution <MM>` | number | Width / 12 (0.04–1 mm) | Solid: the mesh grid spacing. |
| `--bit <DEG>` | `90`, `60`, `30`, any angle in (0, 180) | `90` | CNC: the V-bit angle. The report and the JSON body give the depth `d = w / (2·tan(θ/2))` per carved width for 90°, 60°, 30° and this bit (90° → 0.5 w, 60° → 0.866 w, 30° → 1.866 w). |
| `--stock <MM>` | number | the Material's thickness | CNC: stock thickness; `N01` warns when `d > stock − 1 mm` (fix: the next wider bit — never a thinner ribbon). |
| `--stop <MM>` | number | half the Width | CNC: how far past the Gap boundary of every under-crossing the V-carve centreline stops (measured along it). The default ends the groove's surface edge exactly at the Gap boundary; `0` stops the line itself there. |
| `--inlay <MM>` | number (0.05–0.1 usual) | none | CNC: also write an inlay pair — the pocket (`INLAY_F`, the outlines; it replaces `OUTLINE`) and the plug (`INLAY_M`): the outlines mirrored left–right and inset by this glue gap, placed 10 mm to the right. The report notes the pocket depth (the V-bit depth) and a plug start depth (half of it) for the CAM's V-carve inlay toolpath. A gap that would close a plug exits 2 (`N01 fab-n01-layers`). |
| `--heightmap` | flag | off | CNC, png: write the relief heightmap instead of a preview — see [CNC](#cnc). With svg or dxf it is ignored with a warning, so a batch may mix formats. |
| `--px-per-mm <N>` | number | `10` | Heightmap resolution. |
| `--grey-bits <BITS>` | `8`, `16` | `16` | Heightmap grey depth. |
| `--rounded` | flag | off (flat tops) | Heightmap: an elliptical section across every ribbon, the edge at half the centre height. |
| `--shading <SHADING>` | `none`, `hatch`, `crosshatch` | `none` (fills) | Laser: engrave the `--engrave` polygons (Regions or ribbon bodies) with vector lines clipped exactly to them instead of fills; the Engrave layer is then stroked in its colour (LightBurn `C00` black: set it to Line mode). Lines are one global family (offsets `k × spacing` from the origin), alternate direction to save travel, and never cross a hole. |
| `--hatch-spacing <MM>` | number | `0.5` | Laser: distance between hatch lines. |
| `--hatch-angle <DEG>` | number (negative allowed) | `45` | Laser: line direction, degrees from +x, clockwise on screen; cross-hatch adds the family at +90°. |
| `--hatch-inset <MM>` | number | `0` | Laser: keep hatch lines this far inside the outlines. |
| `--layered` | flag | off | png: one PNG per layer, `OUT-01-background.png`, `OUT-02-outline.png`, … — see [Art outputs](#art-outputs). `--format psd` and `--format zip` are always layered. |
| `--preview <KIND>` | `wall`, `stitched`, `engraved` | none | png: a mock preview of the made piece instead of the drawing — see [Art outputs](#art-outputs). |
| `--finish <FINISH>` | `wood`, `metal` | `wood` | `--preview engraved`: carved wood or engraved metal. |
| `--anim <ANIM>` | `reveal-strand`, `reveal-crossing`, `travel` | `reveal-strand` | gif/apng: Strand after Strand; Crossing after Crossing (the weave appears); or the whole knot with a marker running along every Strand. |
| `--duration <S>` | seconds | `4` | gif/apng: length of the motion; `ceil(duration · fps)` frames. |
| `--fps <N>` | 1–60 | `24` | gif/apng: nominal frame rate (GIF delays are whole centiseconds: 24 fps plays at 25). |
| `--hold <S>` | seconds | `1` | gif/apng: the last frame repeated `round(hold · fps)` times. |
| `--no-loop` | flag | off (loops) | gif/apng: play once. |
| `--marker <MM>` | number | 2 × Width | `--anim travel`: marker length. |
| `--thermal` | flag | off | Transfer sheet for a thermal stencil printer (Profile `thermal_transfer`, also implied by `--profile thermal_transfer`): 1-bit PNG pieces at `--dpi` (300 or 203) or a PDF — see [Art outputs](#art-outputs). |
| `--thermal-media <MEDIA>` | `roll`, `letter`, `a4` | `roll` | `--thermal`: 8.5 in roll (208.6 mm printable, pieces up to 2531.5 mm), Letter or A4 thermal sheets. |
| `--line-weight <MM>` | number | `0.35` | `--thermal`: line weight; below 0.3 mm (or 2 px at the dpi) is a `T01` warning. |
| `--no-mirror` | flag | off (mirrored) | `--thermal`: do not mirror. |
| `--embed` / `--no-embed` | flag | embed | Embed the Document in svg/png output so `knotwork convert` can recover it. |
| `--force` | flag | off | Write the Artifact despite Validation errors (the envelope says `"forced": true`). |
| `--strict` | flag | off | pdf, dxf, laser/plotter/stencil svg: treat Validation warnings as errors (exit 2, nothing written). |
| `--report <PATH>` | path | — | pdf, dxf, laser/plotter/stencil svg: also write the Validation report (`knot-report` JSON) to a file. |
| `--force-tty` | flag | off | Allow binary output (png, pdf, dxf, 3mf, stl) to a terminal. |

A PDF never shrinks to fit: a design larger than the printable area is a Validation
error (`C05`, exit 2) with the fix "enable tiling". A dxf export runs the same checks
as [`knotwork check`](#knotwork-check) and is blocked by errors unless `--force`. Warnings
(for example `neighbouring ribbons touch` when the Width exceeds ≈ 0.293 cell) do not
change the exit code unless `--strict`.

```text
knotwork render plait.knot -o plait.svg                          # finished SVG in mm
knotwork render plait.knot --format png --size 512px -o p.png    # 512 px longest side at 300 dpi
knotwork render panel.knot --format pdf --size 600mm --tile -o poster.pdf
knotwork render panel.knot --format pdf --purpose transfer --mirror -o iron-on.pdf
knotwork render d.knot --view skeleton --under-gap none -o d.svg  # one path per Strand
knotwork render d.knot --style knot.bold --cell 12 -o bold.svg
knotwork render d.knot --profile silhouette_dxf --material pet_190 --size 150mm -o d.dxf
knotwork render coaster.knot --profile lightburn --format dxf --size 89mm --kerf 0.15 -o c.dxf
knotwork render coaster.knot --profile lightburn --size 89mm --kerf 0.15 -o coaster.svg   # B1: cut/score/engrave layers
knotwork render coaster.knot --profile glowforge --material ply_3 -o gf.svg     # kerf baked, one colour per step
knotwork render belt.knot --profile xtool --score edges --layers score -o belt.svg  # swivel-knife guide on leather
knotwork render coaster.knot --profile lightburn --shading crosshatch --hatch-spacing 0.4 --hatch-angle 30 -o hatch.svg  # engrave lines, not fills
knotwork render d.knot --purpose plotter --profile generic_plotter --view skeleton --order strand --under-gap none -o d.svg  # B11
knotwork render d.knot --purpose plotter --profile cricut_12x12 --under-gap 0.8mm --pen-width 0.4 -o pen.svg
knotwork render plait.knot --purpose stencil --profile silhouette_svg --material pet_190 -o plait.svg   # opens at size in Silhouette Studio
knotwork render plait.knot --purpose stencil --profile silhouette_dxf --material pet_190 --format dxf -o plait.dxf
knotwork render border.knot --profile cricut_12x12 --material pet_190 --repeat 100 --mat-tiles -o border.svg   # border.svg + border_s01.svg …
knotwork render plait.knot --purpose stencil --material pet_190 --two-layer --pencil-offset 0 -o set.svg  # set_overs.svg, set_unders.svg
knotwork render plait.knot --purpose stencil --material pet_190 --view stencil -o preview.png
knotwork render d.knot --format pdf --purpose transfer --depth-annotations 60 -o carve.pdf   # d = 0.866 × Width per Strand
knotwork render border.knot --cell 10 --format pdf --box-wrap 120x80x30 --paper A3 -o box.pdf   # 40-cell border = 400 mm perimeter
knotwork render border.knot --cell 10 --format pdf --box-wrap 120x80x30 --box-layout strips -o strips.pdf
knotwork render armband.knot --thermal --dpi 203 -o arm.png                 # 1-bit, mirrored, along the roll; arm_p01.png … when split
knotwork render d.knot -o d.psd                                              # layered PSD for Procreate
knotwork render d.knot --preview wall --dpi 150 -o wall.png                  # mock previews: wall, stitched, engraved
knotwork render d.knot --anim reveal-crossing --duration 4 --fps 24 -o d.gif
```

**JSON body** (`knot.render/1`): `input`, `output`, `format`, `purpose`, `view`,
`cell_mm`, `strands`, `crossings`, `validity`, `warnings` (strings), `size_mm`
`[w, h]`, `embedded`; png adds `size_px` `[w, h]` and `dpi`; pdf adds `paper` `{ id,
w_mm, h_mm, orientation }`, `pages` and `report`. dxf: `input`, `output`, `format`,
`purpose`, `profile`, `material`, `dxf` (flavour), `size_mm`, `notes` and `report`.
`report` is the `knot-report` 1.0.0 document (see [`knotwork check`](#knotwork-check)).
Laser and plotter (svg, png, dxf): `input`, `output`, `format`, `purpose`, `profile`,
`material`, `mode` (`laser`, `pen` or `knife`), `kerf` `{ mode, mm }` (laser),
`strands`, `size_mm`, `embedded`, `notes` and `report`. `--tool` on any other render
adds `tool` and `tool_issues`.
Stencil (svg, dxf): `input`, `output`, `format`, `purpose`, `profile`, `material`,
`dxf`, `size_mm` (the Frame), `crossings`, `bridges`, `islands`, `min_bridge_mm`,
`paths`, `embedded`, `parts` `[{ output, suffix, size_mm, paths }]`, `notes` and
`report`; the Stencil preview: `input`, `output`, `format`, `purpose`, `view`,
`profile`, `material`, `size_mm`.

**Laser and plotter files** (04 §6.4). The SVG is written by the renderer's
fabrication mode: `width`/`height` in mm with a `0 0 w h` viewBox, one group per
operation layer with the Profile's colours and labels (LightBurn/xTool: `C02` cut
`#FF0000`, `C01` score `#0000FF`, `C00` engrave fill `#000000`, registration on the
no-output tool layer `T1`; Glowforge: Plain SVG, strokes cut and score, fills engrave,
one colour per step; Cricut: Plain SVG, pen lines blue, cuts as one filled even-odd
compound path), 0.1 mm hairlines, and none of `<text>`, `<clipPath>`, `<mask>`,
`<pattern>`, `<image>`, gradients, `<use>`, `<filter>` or `transform` (C08). Cut
contours are the closed ribbon outlines joined per Strand piece, so a shared edge is
cut once. The Document is embedded in laser SVGs (not in cutting-plotter SVGs, whose
importers reject metadata). **Kerf convention**: the beam removes kerf/2 on each side of
the line, so an uncompensated 40 mm square part cuts to 39.8 mm and a 40 mm hole to
40.2 mm at kerf 0.2; a Baked Profile draws them at 40.2 and 39.8 so both come out at
40.0; a Cam Profile draws 40.0 and leaves the compensation to the CAM. **Engrave
shading** (`--shading`): the engrave polygons become hatch (or cross-hatch)
lines clipped exactly to them, on the same Engrave layer but stroked in its colour —
in the SVG and on the DXF `ENGRAVE` layer; set that layer to Line mode in LightBurn.

**Cut stencil files** (04 §6.3). The material is the Frame minus the windows; the
windows are the ribbons (geom's union of the trimmed ribbon bodies), so every Gap is a
Bridge. Each window is inset by the pencil offset (a 40 mm window cuts at 39.5 mm with
`--pencil-offset 0.25`); registration slots are cut first, then the windows (nested
ones first, then smallest first, holes before outlines), the Frame last. Cricut gets
one filled even-odd compound path, Silhouette and generic plotters black hairline
outlines, one path per window; `width`/`height` in mm and a `0 0 W H` viewBox (the
Frame); no `<text>`, `<metadata>` or `transform`. The Document is embedded only for
`generic_svg`. A Silhouette DXF is R13 flat, LWPOLYLINE only. A stencil export runs
the same checks as `knotwork check` and is blocked by errors unless `--force`.

### Art outputs

**Thermal transfer** (`--thermal`, or `--profile thermal_transfer`; 04 §6.2
notes). The Transfer sheet for direct-thermal stencil printers (Brother PJ, tattoo
stencil printers): the Ribbon edges in pure black at `--line-weight` (default 0.35 mm),
mirrored unless `--no-mirror`, laid out on the `--thermal-media`. A design wider than
the printable width (208.6 mm on the 8.5 in roll) whose height fits across is turned
to run along the feed; a design longer than a piece (the roll's 2531.5 mm, a sheet,
or 16 384 px at the dpi) is split into overlapping pieces (10 mm) with registration
ticks and `k/n` labels. `png` writes a **1-bit greyscale PNG** per piece at `--dpi`
(use 300 or 203; others warn) — `OUT` for one piece, `OUT_p01.png`, `OUT_p02.png`, …
for several; `pdf` writes the pieces as true-scale vector pages. A design still too
wide is a `C05` error (exit 2 unless `--force`); thin lines a `T01` warning. JSON
body: `input`, `output`, `format`, `purpose`, `profile`, `dpi`, `media`, `mirror`,
`line_mm`, `files`, `pages`, `size_mm`, `report`.

**Layered** (`--format psd`, `--format zip`, or `png --layered`; 03 §6.11).
The Finished drawing in True mode split into full-canvas layers at `--dpi`, bottom
first: `background`, `regions`, `outline` (kerbs), one `fill #rrggbb` per strand
colour, `shading` (Style effects), `marks`, then the hidden `stencil-line` (Ribbon
edges in black, 0.35 mm) and `guides` (Construction dots and Break bars). `psd` is a
layered Photoshop file (8-bit RGB with transparency, RLE, named layers, the dpi as its
resolution; Procreate's Gallery Import keeps the layers); `zip` holds
`01-background.png`, `02-outline.png`, …; `png --layered` writes them beside `OUT` as
`OUT-01-background.png`, …. JSON body adds `layers` `[{ name, visible }]`, `size_px`,
`dpi` (and `files` for `--layered`).

**Mock previews** (`--preview`, png). `wall`: the knot painted on rough
plaster at `--dpi`, with a 10 mm margin; `stitched`: the chart of a Grid Design
worked in cross stitch on Aida (or knitted / beaded with `--mode`; `--stitches`,
`--material`, `--no-backstitch` as for charts; 14 px per stitch at 300 dpi);
`engraved`: the relief heightmap at `--dpi` lit as carved wood (`--finish metal`:
engraved brushed metal). JSON body adds `preview`, `size_px`, `dpi`.

**Animations** (`--format gif` or `apng`, 03 §6.8). `--anim reveal-strand`
draws one Strand after another, each over a share of `--duration` proportional to its
length; `reveal-crossing` grows every Strand around one Crossing after another;
`travel` shows the whole knot with a marker running along every Strand (cut where it
passes under). `ceil(duration · fps)` frames then `round(hold · fps)` copies of the
last; the first reveal frame is empty and the last is the static drawing. GIF: one
global 256-colour palette from the last frame, full frames, delay `round(100/fps)`
cs; APNG: 8-bit RGBA frames of `1/fps` s. Frames are rendered at `--dpi` (mind the
size: 300 dpi is large for an animation; try `--dpi 96`). JSON body adds `frames`,
`fps`, `delay_cs` (gif), `dpi`.

Region colouring and Region patterns (Style `effects`, format 1.4) draw the Regions
in every render: the CLI adds the Region fills to the Scene when the Style needs them.

### Charts

`--purpose chart` (04 §6.7) draws a **Grid** Design (other Sources
exit 2) as a chart: pdf (page 1 is the key — size, the 11/14/16/18-count fabric
table with 3 in margins, the legend with symbol, key letter, DMC thread, Strands,
count and skeins, backstitch, page map; then the chart pages, bold lines and numbers
every 10, centre arrows, one row/column repeated where pages join), svg or png (the
whole chart on one sheet) or txt (the word chart). Profile `chart_pdf`; cross stitch
takes `--material aida_11`…`aida_18` (default `aida_14`; another Material exits 1),
knitting and beads ignore `--material`. `--paper`/`--margin` set the PDF pages.

```text
knotwork render bookmark.knot --purpose chart --material aida_14 -o bookmark.pdf
knotwork render bookmark.knot --purpose chart --mode knit --gauge 22x30 -o hat.pdf
knotwork render bookmark.knot --purpose chart --mode bead-peyote --format txt -o -
```

```text
Bookmark 3×12 on 14-count Aida
Peyote stitch, 18 × 59 beads (1.6 × 1.3 mm beads), finished 23.4 × 95.2 mm
Reading: Row 1 is the top row; odd rows read left to right, even rows right to left.
Key:
  A = background #f5f0e1 (Ecru): 548
  B = colour #0e365c (Very Dark Royal Blue) [filled square], strand 1: 171
  …
Row 1: 1 A, 3 B, 3 A, 3 C, 3 A, 3 D, 2 A
Row 2: 2 D, 1 A, 2 D, 1 A, 2 C, 1 A, 2 C, 1 A, 2 B, 1 A, 3 B
```

Word charts list every row as runs of key letters in working order: beads from the
top row (peyote and brick alternate direction, loom reads every row left to right);
knitting from the bottom row, right-side rows (`(RS)`) right to left; cross stitch top
down, `-` for unstitched fabric. Knitting and bead charts work every position, so the
background is key `A`.

**JSON body** (chart): `input`, `output`, `format`, `purpose` (`chart`), `profile`,
`material`, `stitches` `{ cell, ribbon, gap }`, `strands`, `size_mm` (finished),
`notes`, `report`, and `chart` `{ mode, cols, rows, pitch_mm, finished_mm,
fabric_cut_mm, count_per_in, fabric_table: [{ count, finished_mm, cut_mm }], legend:
[{ key, symbol, background, colour, thread: { brand, code, name } | null, strands,
count, skeins }], backstitch_segments, backstitch_m, chart_pages, page_grid }`.

### Solids

`--purpose solid` (04 §6.6) sweeps a cross-section along every
Strand's lifted Centreline — over Passes `h/2` above, under Passes `h/2` below the
section's middle, blended between Crossings by Glassner's curve (02 §6.12) — and
writes one closed, outward-oriented mesh in millimetres: `3mf` (Profile `mesh_3mf`;
`<model unit="millimeter">`, Title/Designer/Application and `knot:` metadata, and the
Document at `/Metadata/knot.json` with a MustPreserve relationship unless
`--no-embed`), binary `stl` (`mesh_stl`; STL has no units, the numbers are mm) or
`obj` (`mesh_obj`; `# units mm`). Where an over Pass covers an under Pass the space
between them is filled, so the Strands are **fused at every Crossing** and the knot
is one shell; Regions stay open (openwork) unless `--base-band` puts a solid band
under them.

- **Rings.** A cylinder Source (a square lattice wrapped round its y axis, format
  1.1) is wrapped round the ring: the strip's x becomes the angle, so the seam closes
  exactly, its y the ring's axis, and the height the radius
  `r = ID/2 + band + h/2 + s/2 + z` — the innermost surface is at the inner diameter
  by construction. `--ring ISO:54` (ISO circumference, US, UK letters, DE diameter)
  resizes the band first: the columns become `round(2π·r_c / cell)` and the cell
  `2π·r_c / cols`, so the width along the surface is arc length at the section's
  middle and the Width and Gap stay in mm (`--keep cells` scales them instead). The
  Strand count changes with the columns and is reported. Without `--ring` the inner
  diameter is what the strip gives.
- **Pendants.** Every other Source is extruded flat: on the bed at z = 0, `y` up.
- **Checks** (`C13`, `C03`, `M01`): the mesh is closed, consistently oriented, one
  shell, free of pinched and coincident vertices, with positive volume; the measured
  inner diameter is within 0.02 mm of the ring size; the section against the
  Material's minimum wall and wire, one Error per Strand (fix `thicken_strand`);
  openings between Strands against its clearance and the weave height against its
  detail; more than 500,000 triangles warns. Notes give the triangle count, volume,
  the weight (`volume × density`) and the share of overhanging surface. The default
  Material is `silver_925`; `--material resin_sla`, `pa12_sls` or `brass_tin` switch
  limits and density. Errors block the file unless `--force`.
- **Blender curves** (`--format blender`, a `.py` file): one Bezier curve per Strand
  — closed across a ring's seam — with a round bevel of the Width, in the mesh's
  coordinates. Run `blender --python ring.py` (or open it in Blender's Scripting
  workspace and press Run Script): the scene's unit scale becomes 0.001 with
  millimetre lengths, so 1 Blender unit = 1 mm and nothing is rescaled.

```text
knotwork render ring.knot --purpose solid --format 3mf -o ring.3mf
knotwork render ring.knot --ring ISO:60 --section d --base-band 0.8 -o ring60.3mf
knotwork render ring.knot --ring US:7 --material resin_sla -o ring.stl
knotwork render pendant.knot --section half-round --weave-height 1.5 -o pendant.obj
knotwork render ring.knot --format blender -o ring.py && blender --python ring.py
knotwork batch ring.knot --ring ISO:50-66:2 --format 3mf --name "{design}_{system}{ring}.{ext}" --out-dir run/   # B5
```

```text
ring.3mf: 3mf ring ISO 54 (ID 17.189 mm), 4 strands, round 1 mm, 185376 triangles, 2.97 g in silver_925
```

**JSON body** (solid): `input`, `output`, `format`, `purpose` (`solid`), `profile`,
`material`, `size_mm`, `notes`, `report`, and `solid` `{ surface, section, width_mm,
thickness_mm, weave_height_mm, base_band_mm, strands, triangles, shells, volume_mm3,
weight_g, manifold }` plus, on a cylinder, `inner_dia_mm`, `measured_inner_dia_mm`,
`outer_dia_mm`, `iso_size`, `ring { system, size, value }` and, after `--ring`,
`cols`, `cell_mm`, `circumference_mm`.

### CNC

`--purpose cnc` (04 §6.5), implied by `carbide_create`, `vcarve`,
`easel` and `generic_cnc` (the default), writes what a CAM program imports:

- **Layers** (svg and dxf). `OUTLINE`: the closed ribbon outlines of the True
  geometry, one contour per ribbon piece between two under-crossings, every boundary
  written once (Vectric's Vector Validator rejects overlaps) — for pocket or
  V-carve-between-vectors toolpaths. `VCARVE`: every Strand's Centreline as open paths
  stopped short of each under-crossing — the interval `(w/2 + g + o)/|sin φ| + stop`
  either side of the Crossing is removed, so with the default `stop = w/2` the
  V-groove's surface edge ends exactly at the Gap boundary; over passes run through, a
  Strand that never passes under stays one closed path; curves stay arcs in the DXF.
  With `--inlay`, `INLAY_F` (the pocket, in place of `OUTLINE`) and `INLAY_M` (the plug:
  mirrored, inset by the glue gap, 10 mm to the right). DXF: 2000 layered (`AC1015`,
  `$INSUNITS 4`), LWPOLYLINE with bulges, ACI 7/5/1/3 (or the Profile's names for the
  first two). SVG: `width`/`height` in mm, `viewBox 0 0 w h`, one group per layer with
  `id` and `inkscape:label` = the layer name, hairline strokes (`OUTLINE` black,
  `VCARVE` blue, `INLAY_F` red, `INLAY_M` green), no fills, text or transforms.
- **Checks**: `N01` notes the depth and warns when it leaves less than 1 mm of stock;
  `C05` warns when the job (the inlay plug included) exceeds the Profile's limit
  (`vcarve`: the VCarve Desktop 610 × 610 mm job); `C06`/`C07` closed outlines and no
  duplicate segments.
- **Heightmap** (`--format png --heightmap`; Profiles `carbide_create` — Carbide Create
  Pro loads heightmaps — and `generic_cnc`): a greyscale relief at `--px-per-mm`
  (pixel centres, the design plus 1 mm), background 0, every ribbon raised: the
  height runs along each Strand from `base` (an under Pass) to `base + h` (an over
  Pass, white) with the Solid's Glassner blend, `base = h = Width/2` unless
  `--weave-height` sets `h`; the Gap is background, so the under Ribbon drops away
  beside the over one. 16-bit by default (`--grey-bits 8`), `pHYs` in pixels per
  metre, and a `tEXt` `knot:heightmap` chunk `px_per_mm=… max_height_mm=… levels=…
  mm_per_level=…` giving the depth scale; flat tops or `--rounded`.

```text
knotwork render sign.knot --profile carbide_create --bit 90 --stock 6 -o sign.svg          # US4: OUTLINE + VCARVE, d = 0.5 × Width
knotwork render sign.knot --profile vcarve --bit 60 -o sign.dxf                            # DXF 2000, d = 0.866 × Width
knotwork render coaster.knot --profile carbide_create --inlay 0.08 -o inlay.svg             # US5: pocket + mirrored plug
knotwork render panel.knot --profile carbide_create --format png --heightmap --px-per-mm 10 --rounded -o relief.png
```

```text
sign.svg: svg (carbide_create), 48.858 × 68.858 mm, 53 outlines, 53 v-carve paths; V-bit 60° depth 2.6 mm
```

**JSON body** (cnc): `input`, `output`, `format`, `purpose`, `profile`, `material`,
`mode` (`vectors` or `heightmap`), `bit_deg`, `stock_mm`, `width_mm`, `depths`
`[{ width_mm, bit_deg, depth_mm, selected, fits_stock }]` (90°, 60°, 30° and `--bit`;
with an inlay also for the plug's width), `layers` `{ outline, vcarve, inlay_f, inlay_m }`,
`inlay` `{ glue_gap_mm, pocket_depth_mm, start_depth_mm, plug_width_mm }`, `heightmap`
`{ size_px, px_per_mm, bits, max_height_mm, mm_per_level, profile }`, `strands`,
`size_mm`, `notes` and `report`.

## `knotwork check`

Validate a Design for a Purpose, Profile and Material: the Validation report, with
locations, measured values, limits and offered fixes. Nothing is written.

```text
knotwork check [OPTIONS] <IN>
```

| option | values | default | meaning |
|---|---|---|---|
| `--purpose <PURPOSE>` | as `render` | implied by `--profile`, else the Document's `fabrication.purpose`, else `screen` | The declared intent. |
| `--profile <ID\|FILE>` | as `render` | the Document's, else the Purpose's generic Profile | Machine or program; implies the Purpose. |
| `--material <ID\|FILE>` | as `render` | the Document's, else none | Stock. |
| `--style`, `--size`, `--cell` | as `render` | the Document's | Check at another Style or size. |
| `--kerf <MM>` | number | the Material's | Laser kerf (counts toward bed fit when baked). |
| `--frame-margin <MM>` | number | `15` | Cut stencil Frame margin (`S07`: at least 10). |
| `--pencil-offset <MM>` | number | the Material's calibration, else 0.30 (0.5 mm pencil) | Cut stencil window inset (`C12`). |
| `--stencil` | flag | off | Laser: the cut is a through-cut stencil (Frame and island check). |
| `--tool <ID\|FILE>` | e.g. `swivel_knife`, `gouge_8`, `my.tool.json` | none | Check `K01` (Warnings): Ribbon Width, Gap and the tightest inside radius of a ribbon edge against the tool's limits, with "scale to legal" / "widen the Gap" fixes. |
| `--bit`, `--stock`, `--stop`, `--inlay` | | | CNC: as for [`knotwork render`](#knotwork-render) — `N01` reads the bit and the stock (else the Material's thickness); an inlay adds its depth note and, when its glue gap would close a plug, the error `fab-n01-layers`. |
| `--ring <SYS:SIZE>` | `ISO:54`, … | the Document's `fabrication.specs.solid.ring`, else the Source's own diameter | Solid: check the ring at this size (the cylinder Source is resized as for `render`). |
| `--section`, `--thickness`, `--weave-height`, `--base-band`, `--mesh-resolution` | as `render` | the Document's `fabrication.specs.solid`, else as `render` | Solid settings. |
| `--strict` | flag | off | Warnings fail too (exit 2). |
| `--force` | flag | off | Exit 0 despite errors; the report says `"forced": true`. |
| `--report <PATH>` | path | — | Also write the report to a file. |

Exit 0 when the report has no errors (and no warnings with `--strict`), 2 otherwise.
For a Cut stencil (and a Laser `--stencil`) the Scene is laid out with its Frame,
windows, Bridges and Island graph, so Islands (`C01`) and Bridge widths (`C02`) are
measured; fixes follow "enlarge, don't thin": scale to legal, then widen the Gap,
then add a Bridge or merge the Island — never thinner ribbons.

```text
$ knotwork check knot.knot --profile cricut_knife --material lldpe_3200
knot.knot: cut_stencil / cricut_knife / lldpe_3200 — 16 errors, 1 warning, 3 notes
  error   C02 fab-c02-bridge at crossing 0 (10, 5) mm: 1.949 mm vs 3 mm  [fix: scale_to_legal, widen_gap_all]
  …
  error   S06 fab-s06-laser-only  [fix: switch_profile, switch_material]
  error   S06 fab-s06-thickness: 3.2 mm vs 2.4 mm  [fix: switch_material, switch_profile]
  warning S05 fab-s05-small-piece at cut path 6: 7.242 mm vs 19 mm  [fix: scale_to_legal]
  note    S09 fab-s09-scale-to-legal  [fix: scale_to_legal]
  note    S12 fab-s12-note fab-note-knife-tape
  note    S12 fab-s12-note fab-note-weed-negatives
  size 49.758 × 59.758 mm, 8 paths, 1 piece, 0 islands, min bridge 1.949 mm, scale to legal ×1.539
$ knotwork check lattice.knot --purpose laser --material ply_3 --stencil --json   # B2
$ knotwork check plait.knot --profile cricut_12x12 --material pet_190 --strict
$ knotwork check belt.knot --purpose transfer --tool swivel_knife   # K01: width, gap, inside radius
```

The checks (04 §6.9 codes): `C01` Islands, `C02` Bridge width (`max(min_bridge,
0.25 · width)`), `S03` Bridge length (off unless set), `C03` minimum feature (window
after the pencil inset; the Gap on a laser), `C04` free parts under 6 mm (laser),
`S05` waste pieces under 19 mm (Knife Blade), `S06` Material ↔ cutter (laser-only
stock on a blade, PVC on a laser, thickness vs blade/clearance, Knife Blade width,
untested Material), `S07` Frame and margin, `C05` bed/mat/page fit (kerf included;
CNC job size is a warning), `C06` open cut paths, `C07` duplicate segments, `C08`
stroked lines instead of outlines, `C09` path/node budget (Cricut 5,000 paths, Ponoko
3,000 nodes), `C10` units, `C11` layer map, `C12` pencil offset, `S09`
scale-to-legal, `C13` mesh, ring inner diameter, wall and wire (Solid), `M01` triangle
budget, `N01` V-bit depth vs stock (CNC), `T01` transfer-sheet line weights,
`S12` export notes ("cut one sheet at a time", "weed negatives", "tape all four
sides", kerf in the CAM, Studio ignores DXF size) and Validity notes.

**JSON body** (`knot.check/1`): the `knot-report` 1.0.0 document —
[`knot-report-1.schema.json`](knot-report-1.schema.json), `knotwork schema report`:
`format`, `format_version`, `document`, `ok`, `forced`, `purpose`, `profile`,
`material`, `size_mm`, `summary { errors, warnings, notes, pages, bed_fit, pieces,
islands, min_bridge_mm, min_feature_mm, paths, nodes, open_paths,
duplicate_segments, scale_to_legal }`, `issues [{ code, severity, message_id,
params, location { kind, … }, measured, limit, fixes [{ id, label_id, params, auto,
action { action, … } }] }]`, `notes`. On exit 2 the envelope is still
`knot.check/1` with `"ok": false, "exit": 2`.

## `knotwork convert`

Migrate or rewrite a Document; extract one embedded in an SVG or PNG; export a Grid
Design as a TikZ `celtic` picture.

```text
knotwork convert [OPTIONS] <IN> <OUT>
```

| option | values | default | meaning |
|---|---|---|---|
| `--format <FORMAT>` | `knot`, `json`, `tex` | from the output extension (`.tex` → `tex`, `.json` → `json`), else `knot` | `knot`, `json`: the Document JSON. `tex`: a `tikzpicture` with one `\CelticDrawPath{…}` for Andrew Stacey's TikZ `celtic` library (`\usetikzlibrary{celtic}`); Grid Designs only (exit 2 `not_exportable` otherwise); what it cannot carry (per-crossing Flips, Terminations, open borders, Style, …) is printed as warnings. `knotwork import --from tikz` reads it back. |
| `--pretty` | flag | on | Indented, diff-friendly layout (Document JSON only). |
| `--compact` | flag | off | Canonical single-line layout (no whitespace; Document JSON only). |

```text
knotwork convert old-0.9.knot new.knot          # migrate; notes land in _migration_notes
knotwork convert drawing.svg drawing.knot       # recover the embedded Document
knotwork convert d.knot - --compact | sha256sum # canonical bytes
knotwork convert d.knot d.tex                   # TikZ celtic picture for a LaTeX paper
```

**JSON body** (`knot.convert/1`): `input`, `from` (`knot`, `svg`, `png`, `compact`, `ckm-url`),
`output`, `format` (`knot` or `tex`), `format_version`, `layout` (`pretty`/`compact`;
`null` for `tex`), `bytes`, `losses` (strings; empty for Document JSON).

## `knotwork random`

Generate a seeded random Grid Design.

```text
knotwork random [OPTIONS] --grid <CxR>
```

| option | values | default | meaning |
|---|---|---|---|
| `--seed <U64>` | integer | drawn from OS entropy | Seed. Always echoed as `seed: N` on stderr. |
| `--grid <CxR>` | e.g. `12x8` | required | Grid size in cells. |
| `--density <D>` | 0‥1 | `0.30` | Break density (Breaks placed ≈ `density · inner Pivots / 10`, in runs of 1–3). |
| `--symmetry <SYMMETRY>` | `none`, `h` (mirror left ↔ right), `v` (mirror top ↔ bottom), `hv`, `rot2` (half-turn), `rot4` (quarter-turn, square Grids) | `none` | Symmetry applied to every Break placement. |
| `--single-strand` | flag | off | Join to a single Strand afterwards. |
| `--border <BORDER>` | `closed`, `open` | `closed` | `open`: Strands run off every side. |
| `--filter <LIST>` | comma list of `tails`, `ladders`, `donuts`, `twists`, `sinks`, or `none` | all five | Rejected configurations (Antonsen & Taalman). |
| `--print-seed` | flag | off | Print only the seed (on stdout) and exit. |
| `-o`, `--output <OUT>` | path or `-` | stdout | Output. |

```text
knotwork random --seed 42 --grid 12x8 -o r.knot            # 5 Breaks, 2 Strands, 167 Crossings
knotwork random --seed 7 --grid 10x10 --symmetry rot4 --single-strand -o s.knot
knotwork random --seed 42 --grid 12x8 -o - | knotwork render - --format png -o r.png
```

**JSON body** (`knot.random/1`): `seed`, `output`, `cols`, `rows`, `density`,
`breaks`, `strands`, `crossings` (only `seed` with `--print-seed`).

## `knotwork analyze`

Report Strands, Crossings, Regions, Validity and the gcd prediction.

```text
knotwork analyze [OPTIONS] <IN>
```

| option | meaning |
|---|---|
| `--strands` | List every Strand (always present in `--json`). |
| `--pd-code` | Print the PD code of a closed Knot instead of the report; `--json` adds `pd_code` to the body. |
| `--dialect <D>` | With `--pd-code`: `knottheory` (default, `PD[X[1,5,2,4],…]`), `snappy` (`[[1,5,2,4],…]`), `sage` (a SageMath snippet) or `raw` (the bare list, no comments). |
| `--symmetry` | Classify the symmetry (08 §4.6): a Grid's **dihedral class** (`trivial`, `mirror_h`, `mirror_v`, `mirror_hv`, `rot2`, `rot4`, `diag`, `full`) with what each fixing element does to the weave, or a Border Unit's **frieze group**. Adds `symmetry` to `--json`. |

```text
$ knotwork analyze plait-2x3.knot --pd-code
PD[X[8,1,9,2],X[14,9,1,10],X[2,7,3,8],X[6,13,7,14],X[10,5,11,6],X[12,3,13,4],X[4,11,5,12]]
$ knotwork analyze plait-2x3.knot --pd-code --dialect sage
L = Link([[8,1,9,2],…,[4,11,5,12]]); print(L.jones_polynomial()); print(L.number_of_components())
```

PD conventions (KnotTheory`, SnapPy and SageMath agree): arcs between consecutive
Crossings are numbered from 1 along each component, components in Strand order;
each Crossing starts at the incoming under arc and goes counter-clockwise as the
knot is seen on screen. A Non-alternating Knot is still exported (the code is the
actual over/under) with a comment line saying so (not in `raw`); crossing-free
components cannot be written and are omitted with a comment. Open Knots, torus
wraps and Knots without Crossings exit 2 (`pd_code_unsupported`). The `pd_code`
JSON member is `{ "dialect", "text", "crossings": [[a, b, c, d], …],
"components": [{ "strand", "first", "arcs" }], "omitted_strands": [ids], "writhe",
"linking": [{ "a", "b", "linking_number" }], "validity" }`.

```text
$ knotwork analyze r.knot --strands
design     grid 12×8, 5 breaks, 0 masks, closed border
strands    2 (0 open)
crossings  167
regions    169
validity   alternating
gcd        n/a (not a plain Plait)
parity     n/a
euler      ok
strand 1   131 crossings  closed  1290.741 mm
strand 2   132 crossings  closed  1294.812 mm
```

**JSON body** (`knot.analyze/1`):

```jsonc
{ "input": "r.knot",
  "design": { "kind": "grid", "cols": 12, "rows": 8, "breaks": 5, "masks": 0, "border": "closed" },
  // Polar: { kind: "polar", shape: "annulus"|"disc"|"rosette", sectors, rings, breaks, masks };
  // lattice: { kind: "lattice", lattice: "tri"|"hex"|"tilted"|"square"|"torus"|"cylinder-x"|"cylinder-y", extent: {kind, …, label}, breaks, masks }
  // border (1.2): { kind: "border", path: "straight"|"rectangle"|"polyline"|"closed", closed, path_length_cells,
  //   unit: { cols, rows, breaks }, corner: "plait"|"mitre"|"bend"|"unit", corners, repeats, stretch_pct,
  //   runs: [{ length_cells, repeats, stretch, spacer_cells }], cols/rows/breaks/masks: null }
  // any Design with Capsule placements adds capsules: { placements, library, reversing }
  "knot": {
    "strands": 2, "open_strands": 0, "crossings": 167, "regions": 169, "shadow_components": 1,
    "validity": "alternating",              // alternating | non_alternating | open | non_alternating_open
    "gcd": null,                            // { cols, rows, gcd, predicted_strands, matches } for a plain Plait;
                                            // { theorem: "annulus", rings, sectors, gcd, predicted_strands, matches } for an unbroken
                                            // Polar annulus or disc (a disc of r rings counts r − ½) or cylinder (F&M Thm 2);
                                            // { theorem: "triangle", side, gcd: null, predicted_strands, matches } (Mercat)
    "parity_ok": null,                      // #strands ≡ gcd + #breaks (mod 2), on Grids whose Breaks are all edge deletions
    "euler_ok": true,                       // regions = crossings + 1 + shadow components (closed Knots);
                                            // null on a torus (a Region may wrap round it)
    "strand_list": [
      { "id": 0, "crossings": 131, "passes": 166, "closed": true, "route_steps": 172,
        "length_cells": 121.622, "length_mm": 1290.741, "fingerprint": "166:5e4af902c060d0ce" } ] } }
```

`crossings` per Strand counts distinct Crossings, `passes` counts them with
multiplicity; `length_cells` is the polyline through the crossing sites
(route steps × ½√2 on a Grid), `length_mm` the Centreline in a Screen layout;
`fingerprint` is the key Strand overrides use in the Document.

A Border prints `design     rectangle border, 33 Units of 3×2 cells, 4 corners (unit),
stretch 1.0 %`; a Design with Capsules adds `capsules   2 placed from a library of 1
(a mirrored placement is turned over)`.

**Symmetry** (`--symmetry`). On a Grid every non-identity element of the
panel's dihedral group — `rot90`, `rot180`, `rot270`, `mirror_h` (left ↔ right),
`mirror_v` (top ↔ bottom), `mirror_diag`, `mirror_anti_diag`; the quarter-turns and
diagonals only on square Grids, only `mirror_h` on a half-row strip — is tested
against the Break set: it must map Masks onto Masks, open sides onto open sides and
every effective Break onto the same Break (Horizontal ↔ Vertical where the element
turns the grid; an inactive Break next to a Mask counts as none). The fixing
elements name the class (`diag` covers one or both diagonals — `ops` says which).
Each fixing element's weave is `exact` (rotations), `turned_over` (mirrors: the
paths are symmetric, every Crossing's over/under is swapped — 01 §6.9),
`broken` (the per-Crossing Flips are not invariant) or `unchecked` (Terminations
or a twill weave). A Border reports the one-sided frieze group of its Unit's Break
set on the infinite strip — `p1` (hop), `p11g` (step), `p1m1` (sidle), `p2`
(spinning hop), `p2mg` (spinning sidle), `p11m` (jump), `p2mm` (spinning jump) —
and its shortest period in cells. Other Sources print `n/a`.

```text
$ knotwork analyze --symmetry mirror-4x4.knot
…
symmetry   mirror_h: mirror_h turned over
$ knotwork analyze --symmetry packs/knotwork-default/templates/allen-6.knot
…
symmetry   mirror_hv: rot180 exact, mirror_h turned over, mirror_v turned over
$ knotwork analyze --symmetry border-straight-12u.knot
…
frieze     p2mm (spinning jump), period 2 cell(s)
```

JSON: `"symmetry": { "break_set": "mirror_h" | null, "ops": [{ "op": "mirror_h",
"weave": "turned_over" }], "frieze": { "class": "p2mm", "conway": "spinning jump",
"period_cells": 2 } | null }`.

## `knotwork fit`

Fit a Border's Units to a target length (04 §6.8): the repeat counts, the cell pitch
that realises each, and the stretch or spacer. `knotwork-core`'s `fit_border` enumerates
the counts in model units (nominal cells) and `knotwork-fab`'s `fit_to_length` converts
them to millimetres (with at least the nearest count below and above nominal when any
fit exists).

```text
knotwork fit [OPTIONS] --length <LEN> [IN]
```

| option | meaning |
|---|---|
| `IN` | A Border Document: its Unit's columns, its Corner units and the Style's cell size give the Unit. Omit it to fit a bare Unit with `--unit`. |
| `--length <LEN>` | The target length (`300mm`, `30cm`, `11.8in`). |
| `--unit <LEN>` | The nominal Unit length (required without `IN`; with `IN` it overrides `cols × cell`). |
| `--cells <N>` | Cells per Unit (without `IN`; default 1). |
| `--corners <N>`, `--corner-cells <N>` | Corner units on the path and the cells each takes along it (without `IN`; default 0). |
| `--policy stretch\|spacer\|exact` | Stretch every Unit within `--tolerance` (default); keep nominal Units and leave a spacer; or only exact fills. |
| `--tolerance <PCT>` | The largest accepted stretch in percent (default 5). |
| `--exclude <LEN>` | A length the knotwork must not cover (a buckle, holes); repeatable. |

```text
$ knotwork fit docs/spec/fixtures/1.2.0/border-straight-12u/fixture.knot --length 310mm --tolerance 10
fit        straight border, 2×2 Unit into 310 mm (310 mm usable), Unit 25 mm = 2 cells of 12.5 mm
repeats  cell mm  stretch %  spacer mm  length mm
     12     12.9        3.3          –        310
     13     11.9       -4.6          –        310
```

**JSON body** (`knot.fit/1`):

```jsonc
{ "input": "border.knot", "subject": "straight border, 2×2 Unit",
  "target_mm": 300.0, "usable_mm": 300.0,
  "unit": { "cells": 2, "nominal_mm": 25.0, "cell_mm": 12.5 },
  "corners": { "count": 0, "cells": 0.0 },
  "policy": "stretch", "tolerance_pct": 5.0,
  "candidates": [ { "repeats": 12, "stretch": 0.0, "spacer_cells": 0.0, "corner_count": 0 } ],   // knotwork-core, model units
  "fits": [ { "repeats": 12, "corner_count": 0, "cell_mm": 12.5, "resulting_mm": 300.0,             // knotwork-fab, rounded to 0.1
              "stretch_pct": 0.0, "spacer_mm": null, "closes_within_mm": 0.0 } ] }
```

IN that is not a Border Design, or a missing `--unit` without IN, is a usage error
(exit 1).

## `knotwork schema`

Print a JSON Schema.

```text
knotwork schema [OPTIONS] [NAME]
```

| argument / option | values | default | meaning |
|---|---|---|---|
| `[NAME]` | `document`, `report`, `preset`, `pack`, `lesson`, `exercise`, `corpus` | `document` | The `.knot` Document, the Validation report (`knot-report` 1.0.0, what `check --json` prints), a Preset file (Material and Profile `values` are typed), or a Pattern-pack file: `pack.json`, a lesson flow, an exercise, a corpus entry ([format reference](format.md#16-pattern-packs)). |
| `--kind <KIND>` | `style`, `material`, `profile`, `tool` | `style` | Preset kind for `preset`. |
| `-o`, `--output <OUT>` | path or `-` | stdout | Output. |
| `--list` | flag | | List the schemas and their `$id`. |

```text
$ knotwork schema --list
document                 https://knotwork.cc/schema/knot-1.json
report                   https://knotwork.cc/schema/knot-report-1.json
preset --kind style      https://knotwork.cc/schema/knot-preset-style-1.json
preset --kind material   https://knotwork.cc/schema/knot-preset-material-1.json
preset --kind profile    https://knotwork.cc/schema/knot-preset-profile-1.json
preset --kind tool       https://knotwork.cc/schema/knot-preset-tool-1.json
pack                     https://knotwork.cc/schema/knot-pack-1.json
lesson                   https://knotwork.cc/schema/knot-lesson-1.json
exercise                 https://knotwork.cc/schema/knot-exercise-1.json
corpus                   https://knotwork.cc/schema/knot-corpus-1.json
glyph                    https://knotwork.cc/schema/knot-glyph-1.json
$ knotwork schema document -o knot-1.schema.json
```

The generated schemas are committed under [`docs/reference/`](.). **JSON body**
(`knot.schema/1`): `{ name, id, output, bytes }`, or `{ schemas: [{ name, id }] }`
with `--list`.

## `knotwork compact`

Encode or decode Compact codes and share links (the code layout is in the
[format reference](format.md#11-compact-code)).

```text
knotwork compact encode [--url [--base <URL>]] <IN>
knotwork compact decode [-o <OUT>] <CODE|URL|->
```

| option | default | meaning |
|---|---|---|
| `encode --url` | off | Print a share link `<base>#k=<code>` instead of the bare code. |
| `encode --base <URL>` | `https://studio.knotwork.cc/` | Base of the share link. |
| `decode <CODE\|URL\|->` | | A code (`K1…`; case, `I`/`L`/`O` and hyphens are forgiven), a share link (`…#k=K1…`) or `-` for stdin. |
| `decode -o <OUT>` | stdout | The rebuilt `.knot` Document (Style defaults). |

Only Grid Designs with whole rows have a Compact code: encoding a Free graph or a
half-row Grid exits 2 (`not_compactable`). Lossy parts — per-Crossing Flips,
Terminations, the Style — are listed in `losses` and warned about.

```text
$ knotwork compact encode plait.knot
K10203000093
$ knotwork compact encode r.knot --url
https://studio.knotwork.cc/#k=K10C0800000000000061C000000000000000000000000000010000000000000002P
$ knotwork compact decode K10203000093 -o plait.knot
```

**JSON bodies**: `knot.compact.encode/1` `{ input, code, losses }` (plus `url` with
`--url`); `knot.compact.decode/1` `{ code, output, cols, rows, breaks }`.

## `knotwork presets`

List and show bundled and user Presets.

```text
knotwork presets list [--kind <KIND>]
knotwork presets show <ID>
```

| option | values | meaning |
|---|---|---|
| `list --kind` | `style`, `paper`, `purpose`, `material`, `profile`, `tool` | Only this kind (default: all). Style, Material, Profile, Tool: bundled and user presets (a user preset with a bundled id shadows it). Paper: bundled sizes. Purpose: every Purpose and what this build does with it. |
| `show <ID>` | e.g. `knot.classic`, `pet_190`, `lightburn`, `a4` | Print one Preset: a Style preset prints its file; a Material every graded value with its grade (V verified, S supported, C convention, U unverified) and "tested by"; a Profile its layers, colours, DXF names, forbidden constructs, bed and budget; a Tool (`swivel_knife`, `beveller_3`, `v_tool_60_6`, `gouge_8`, `gouge_6`, `pyrography_pen`) its kind, width, angle and graded minimum width, Gap and inside radius. |

```text
$ knotwork presets list --kind material
material  pet_100            Mylar/PET film 0.10 mm (4 mil)           bundled  0.1 mm (S) thick, bridge ≥ 1.5 mm (C), feature ≥ 1 mm (C)
material  pet_190            Mylar/PET film 0.19 mm (7.5 mil)         bundled  0.19 mm (S) thick, bridge ≥ 1.5 mm (C), feature ≥ 1 mm (C)
…
$ knotwork presets show pet_190
material pet_190 (Mylar/PET film 0.19 mm (7.5 mil)), bundled
  class            film
  field            value (grade)      tested by
  thickness        0.19 mm (S)        —
  min bridge       1.5 mm (C)         —
  min feature      1 mm (C)           —
  kerf             0.1 mm (U)         —
  …
$ knotwork presets list --kind purpose
purpose   screen             Screen                                   bundled  available
purpose   stencil            Cut stencil                              bundled  check, svg, dxf, preview
…
```

**JSON bodies**: `knot.presets.list/1` `{ presets: [{ kind, id, name, source, … }] }`
(`source` is `bundled` or `user`; user entries add `path`; Materials add `hidden`);
`knot.presets.show/1` — the Preset's fields (`kind`, `id`, `name`, `source`,
`version`, `description`, `tested_by`, and `preset` = the file for Style, Material
and Profile presets; for papers `w_mm`, `h_mm`, `margin_mm`; for Purposes
`available`, `status`).

## `knotwork import`

Import a Design from another tool's format.

```text
knotwork import [OPTIONS] --from <FROM> <IN|-|URL>
```

| option | values | meaning |
|---|---|---|
| `--from <FROM>` | `ckm-url` | A celtic-knot-maker link (`…?cols=…&rows=…&k=…` or `#…`). |
| | `ascii` | An rspencer-style ASCII map (`W H`, then `2H+1` lines of `x - |`). |
| | `compact` | A Knotwork Compact code or share link. |
| | `knot` | Knotwork's own format: `.knot`, or SVG/PNG with an embedded Document. |
| | `tikz` | A TikZ `celtic` specification: a `.tex` file or snippet containing `\CelticDrawPath{…}` (the first one is read), or a bare key list typed as the argument (`'size={8,8}, crossings={1,2,-}'`). Gives a Grid; see [format §14](format.md#14-importers). |
| | `font` | Font-tile text, one cell per ligature or key, rows top to bottom; the alphabet is chosen by `--keymap`. Gives a Grid. |
| | `knotter` | A Knotter `.knot` file (XML, Knotter 0.8–0.9.6). Gives a Free graph. |
| `--keymap <KEYMAP>` | `knots-zoo` (default), `clanbadge` | With `--from font`: KNOTS Zoo ligatures (`XOXO`; or the generator's Private Use cells) or the ClanBadge key block `q w e / a s d / z x c` (space = empty cell). |
| `-o`, `--output <OUT>` | path or `-` | Output (default stdout). |

What could not be carried over is printed as warnings, the importer's assumptions as
notes; both are listed in the JSON body. Knotter files share the `.knot` extension:
`knotwork convert`/`render` on one exits 3 with a hint to use `--from knotter`.

```text
knotwork import --from ckm-url 'https://…#cols=4&rows=4&k=…' -o d.knot
printf '2 1\nx-x-x\n| . |\nx-x-x\n' | knotwork import --from ascii - -o d.knot
knotwork import --from tikz paper.tex -o d.knot
knotwork import --from tikz 'size={8,8}, symmetric crossings={1,2,-; 3,4,|}' -o d.knot
printf 'OHOOOOOB\n' | knotwork import --from font - -o d.knot
knotwork import --from font --keymap clanbadge badge.txt -o d.knot
knotwork import --from knotter old-knotter.knot -o d.knot
```

**JSON body** (`knot.import/1`): `{ source, output, grid: { cols, rows, breaks } | null,
free: { vertices, edges } | null, losses, assumptions }`; `source` is the importer id
(`celtic-knot-maker`, `ascii`, `tikz-celtic`, `knots-zoo`, `clanbadge`, `knotter`,
`compact`, `knot`).

## `knotwork batch`

Render many sizes, Profiles and formats at once (B4, B5). One output per
input × size × Profile × format; the outputs are rendered in parallel through the same
code path as `knotwork render`, each is validated on its own and written as soon as it
finishes, and the summary lists them in input order.

```text
knotwork batch [OPTIONS] --out-dir <DIR> <--sizes <LIST|RANGE>|--ring <SYS:FROM-TO[:STEP]>> <IN>...
```

| option | values | default | meaning |
|---|---|---|---|
| `<IN>...` | `.knot`, SVG/PNG with an embedded Document, `compact:<CODE>` | — | One or more inputs, each loaded once (topology does not depend on size). |
| `--sizes <LIST\|RANGE>` | `76mm,89mm,102mm`; `3in,3.5in,4in`; `89x60mm`; `60-100mm:10` | — | Physical sizes, as for `render --size`. A range `FROM-TO<unit>:STEP` is inclusive (`60-100mm:10` = 60, 70, 80, 90, 100 mm) and may appear inside a list. Unitless sizes and ranges without `:STEP` exit 1. |
| `--ring <SYS:FROM-TO[:STEP]>` | `ISO:50-66:2`, `US:4-13:0.5`, `UK:J-Z`, `DE:15.9-21.0:0.3` | step 1 (US 0.5) | Ring sizes (ISO = inner circumference, US, UK letters, DE = inner diameter in mm): one Solid per size (see [Solids](#solids)). Needs a cylinder Source — each size resizes its columns and cell so the strip is the circumference, and the Strand count is re-derived per size; any other Source exits 1. Exactly one of `--sizes`/`--ring` is required. |
| `--keep <WHAT>` | `gap`, `width`, `cells`, `none` | `gap` with more than one size, else `none` | The Style length held in mm across sizes: `gap` keeps the Gap and scales the ribbon with the cell; `width` keeps the Width and scales the Gap; `cells` scales both with the cell; `none` keeps the Document's Style units as stored. The cell counts never change for flat Designs. |
| `--profiles <ID,…>` (alias `--profile`) | comma list of Profile ids or files | none | One output per Profile; each implies its Purpose as in `render`. Unknown Profiles exit 1 before anything is rendered. |
| `--formats <FMT,…>` (alias `--format`) | `svg`, `png`, `pdf`, `dxf`, `3mf`, `stl`, `obj`, `blender` | `svg` (`3mf` with `--ring`) | One output per format. The mesh formats need `--ring` or `--purpose solid` (else exit 1); `glb` exits 4; `tex` exits 1. |
| `--out-dir <DIR>` | path | — | Created if missing. |
| `--name <TEMPLATE>` | template | see below | The file name of each output. |
| `--jobs <N>` | ≥ 1 | the number of cores | Parallel renders. |
| `--purpose`, `--material`, `--style`, `--view`, `--kerf`, `--order`, `--layers`, `--engrave`, `--score`, `--pen-width`, `--tool`, `--frame-margin`, `--pencil-offset`, `--registration`, `--under-gap`, `--dpi`, `--paper`, `--margin`, `--mirror`, `--no-scale-bar`, `--no-embed`, `--section`, `--thickness`, `--weave-height`, `--base-band`, `--mesh-resolution`, `--bit`, `--stock`, `--stop`, `--inlay`, `--heightmap`, `--px-per-mm`, `--grey-bits`, `--rounded`, `--shading`, `--hatch-spacing`, `--hatch-angle`, `--hatch-inset` | | | As for [`knotwork render`](#knotwork-render), applied to every output. |
| `--force` | flag | off | Write every output despite Validation errors. |
| `--strict` | flag | off | Treat Validation warnings as errors. |

**Filename templates** (`knotwork_fab::batch::FilenameTemplate`, shared with the app):

```text
template := ( literal | "{" token [":" width] "}" )*
token    := design | profile | purpose | material | view | format | ext | size | w | h | cell
          | system | ring | seed | index | strands | date
width    := digits                       // zero-padded integers: {index:03}
```

`{design}` is the Document title, else the input file stem; `{size}` is the size as
typed (`3.5in`; range items as expanded, `70mm`); `{w}`/`{h}` the Design's resulting
extent in mm with one decimal; `{cell}` the cell pitch in mm; `{index}` the 1-based
position of the output in the run; `{strands}` the Strand count; `{date}` today as
`YYYYMMDD` (UTC; it never enters the bytes); `{seed}` is empty for Documents without a
recorded seed. `{{`/`}}` are literal braces. Widths apply to `index`, `strands` and
`seed`. Unknown tokens, a bad width or an unbalanced brace exit 1. Expanded names are
sanitised: `/ \ : * ? " < > |` and control characters become `-`. Defaults:
`{design}_{size}.{ext}`; `{design}_{profile}_{size}.{ext}` with `--profiles`;
`{design}_{system}{ring}.{ext}` with `--ring`. Two outputs with the same name exit 1
before anything is rendered (add `{index}`, `{profile}` or `{format}`).

**Exit code.** 0 when every output was written; otherwise the highest exit code of the
failed outputs — 2 when one fails validation without `--force` — while every passing
output is still written. Usage and input errors (exit 1, 3) stop the run before any
output is written.

**Progress.** One summary line per output on stderr and a final `batch: N of M outputs
written to DIR`. With `--json`, stdout is NDJSON: one event per output as it finishes,

```json
{"event":"rendered","index":2,"of":3,"input":"coaster.knot","output":"out/coaster_lightburn_3.5in.svg","size":"3.5in","profile":"lightburn","format":"svg","ok":true,"exit":0,"forced":false,"ms":41}
```

(failed outputs add `"error": { "code", "message" }`), then the `knot.batch/1` envelope
on one line. **JSON body**: `inputs`, `out_dir`, `template`, `keep`, `sizes`,
`profiles`, `formats`, `written`, `failed` and `outputs` — one entry per output in input
order: `index`, `input`, `output`, `size`, `profile`, `format`, `strands`, `ms`,
`cell_mm`, `width_mm`, `gap_mm` (resolved, per output), `resulting_mm` `[w, h]`, `ok`,
`exit`, and either `forced`, `size_mm` and `report` (when the Purpose validates) or
`error`; ring runs add `ring { system, size, inner_dia_mm }` (the size table's inner
diameter), `cols` and the render's `solid` member, and the body `ring { system, from,
to, step }`.

```text
knotwork batch coaster.knot --sizes 3in,3.5in,4in --keep gap --profile lightburn --out-dir out/   # B4
knotwork batch a.knot b.knot --sizes 60-100mm:10 --formats svg,png --out-dir out --name "{design}_{index:02}.{ext}"
knotwork batch plait.knot --purpose stencil --material pet_190 --sizes 80mm,120mm --out-dir stencils --json
```

## `knotwork nest`

Lay several Designs, and copies of them, out on a laser bed or cutter mat (04
§6.4; FR-71). Chosen over a `batch --nest` flag because a sheet is one output made of
many inputs, while `batch` makes one output per input.

```text
knotwork nest [OPTIONS] <IN>...
```

| option | values | default | meaning |
|---|---|---|---|
| `<IN>...` | `.knot`, SVG/PNG with an embedded Document, `compact:<CODE>` | — | The parts. |
| `-o`, `--output <OUT>` | path or `-` | stdout (one sheet only) | Output; with several sheets `OUT_s01.EXT`, `OUT_s02.EXT`, … (stdout then exits 1). |
| `--format <FORMAT>` | `svg`, `dxf`, `png` | from the extension, else `svg` | The sheet as a fabrication SVG (page = sheet, the Profile's layers), as DXF per the Profile, or a PNG preview at `--dpi` (150). |
| `--bed <ID\|WxH>` | `glowforge_perf`, `generic_12x20`, `cricut_12x12`, …, `600x400mm`, `24x12in` | the Profile's bed | The sheet. Bed ids: `glowforge_perf` 279 × 495, `aura` 305 × 305, `generic_12x20` 305 × 508, `cricut_12x12` 292 × 292, `cricut_12x24` 292 × 595, `cricut_joy`, `cameo_12x12`, `cameo_12x24`, `vcarve_desktop` 610 × 610 mm. A Profile without a bed (LightBurn) needs `--bed`. |
| `--copies <N>` | 1–1000 | `1` | Copies of every input. |
| `--spacing <MM>` | number | `2`, at least twice the kerf | Clear distance between parts. |
| `--margin <MM>` | number | `5` | Clear distance from the sheet edges. |
| `--strategy <STRATEGY>` | `bottom-left`, `shelf` | `bottom-left` | `bottom-left`: a skyline packer — parts by area, largest first, each where its top edge is lowest, then leftmost (the sheet's origin corner, top-left on screen, is "bottom"). `shelf`: first-fit decreasing height in rows. |
| `--no-rotate` | flag | off | Keep parts upright; otherwise a part is turned 90° (clockwise) when that places it better or only then fits. |
| `--profile`, `--material`, `--kerf`, `--engrave`, `--score`, `--shading`, `--hatch-*` | | `generic_laser` | As for [`knotwork render`](#knotwork-render). The Profile's Purpose decides the layers: laser (cut, score, engrave) or, for a cutting-plotter Profile, plotter (knife outlines). |
| `--size <L\|WxH>`, `--keep <WHAT>` | | each Document's size | Resize every input first, as for `render`. |
| `--force` | flag | off | Write the sheets despite Validation errors and parts that fit no sheet. |

Parts are packed by their bounding boxes (plus the kerf for a CAM-kerf Profile), so
`spacing` is the gap between boxes; every part is validated as for `knotwork render` (its
own bed fit aside). A part that fits no sheet, or a part with Validation errors,
exits 2 unless `--force`. The summary gives the parts, sheets and the utilisation of
each sheet (placed box area over sheet area).

```text
knotwork nest coaster.knot --copies 12 --profile glowforge --material ply_3 -o sheet.svg
knotwork nest a.knot b.knot c.knot --copies 4 --bed 600x400mm --profile lightburn --spacing 3 -o job.svg   # job_s01.svg, …
knotwork nest tag.knot --copies 20 --profile lightburn --bed generic_12x20 --format dxf -o tags.dxf
```

```text
job.svg: 12 parts on 2 sheets 600 × 400 mm (600x400mm), svg of lightburn, utilisation 61.2 %, 18.4 %
```

**JSON body** (`knot.nest/1`): `inputs`, `output`, `format`, `purpose`, `profile`,
`material`, `bed` `{ id, w_mm, h_mm }`, `strategy`, `spacing_mm`, `margin_mm`, `kerf`
`{ mode, mm }`, `sheets` `[{ output, parts, utilisation }]`, `placements` `[{ input,
copy, sheet, x_mm, y_mm, w_mm, h_mm, rotated }]` (the part's box on its sheet, mm, +y
down), `unplaced` and `failed`.

## `knotwork watch`

Re-render a Document whenever it is saved (B9).

```text
knotwork watch [RENDER OPTIONS] [--once] [--clear] <IN>
```

Takes every [`knotwork render`](#knotwork-render) option. The input must be a file; its
directory is watched (editors that save by renaming are seen) and a render runs 200 ms
after the last change. A failing render prints its error and watching continues; stop
with Ctrl-C.

| option | meaning |
|---|---|
| `--once` | Render once and exit with the render's exit code (scripts can reuse the same flags). |
| `--clear` | Clear the terminal before every run. |

With `--json` (which needs `-o <path>`), stdout carries one NDJSON event per run and no
envelope:

```json
{"event":"rendered","run":1,"input":"d.knot","output":"d.svg","ok":true,"exit":0,"forced":false,"ms":41}
```

(failed runs add `"error": { "code", "message" }`).

```text
knotwork watch d.knot --view skeleton -o d.svg
knotwork watch coaster.knot --profile lightburn --size 89mm -o coaster.svg --json
```

## `knotwork worksheet`

Print a worksheet (08 §5.5) as a true-scale PDF (`Purpose::Print`,
Profile `worksheet`): a dot grid with Bain's construction steps pre-drawn to the
level, Break marks at level 3, a header with title and Name/Class/Date lines and the
level's prompt, a footer with the level, the grid size, the alt-text caption and the
10 mm check bar, and optionally an answer-key page.

```text
knotwork worksheet [OPTIONS] <IN|--grid <CxR>>
```

| option | values | default | meaning |
|---|---|---|---|
| `IN` | `.knot`, SVG/PNG with an embedded Document, `-`, `compact:<CODE>` | — | A Grid Design (whole rows): its size is the grid; level 3 marks half of its Breaks and its answer key shows it. Masked cells lose their dots. A Free graph or a half row exits 2. |
| `--grid <CxR>` | `5x7` | — | A plait of C × R cells instead of a Design. |
| `--level <N>` | `1`, `2`, `3` | `1` | 1: dots — the pupil joins the dots and counts the strands. 2: dots and diagonals — the pupil finishes the arches, weaves and writes gcd(p, q). 3: Bain's steps 1–4 for the plait plus `round(0.5 · Breaks)` Break marks (canonical Pivot order) — the pupil adds the rest. |
| `--steps <N>` | `0`–`8` | 1, 2, 4 by level | Bain steps pre-drawn, clamped to 1 (level 1), 1–3 (level 2), 1–4 (level 3): 1 dots, 2 the diagonals between Crossings, 3 the diagonals carried to the panel edge (points), 4 the plait's band outlines (Arc-line, constant width, pointed corners), in grey. |
| `--pitch <MM>` | `5`–`25` | `10` | Dot pitch (= cell size). Never scaled: a grid that does not fit is exit 2 with the largest `cols × rows` at that pitch (`worksheet-grid-too-large`). |
| `--paper <PAPER>` | `a4`, `letter` | `a4` | Paper; margins 15 mm. `--landscape` turns it. |
| `--answer-key` | flag | off | Add the answer key: the title with "answer key", the counts (`format_counts`: grid size; Strands, Crossings, Regions; the gcd or parity line), the prompt's answer in a box, and the finished knot (white Ribbons, black outline) at the same scale with each Strand numbered once. |
| `--set` | flag | off | Levels 1, 2 and 3 in one PDF, each at its default steps: the three pupil pages first, then (with `--answer-key`) their three answer keys. Not with `--level` or `--steps`. |
| `--lang <LANG[,LANG]>` | `en`, `cy`, `de`, `es`, `fr`, `hu`, `it`, or two such as `cy,en` | `en` | Header and footer languages, primary first. The second language follows each header line in a lighter weight; in the footer the two share a line (`" / "`) when it fits. The CLI accepts [unreviewed drafts](../../apps/studio/locales/STATUS.md); the editor offers only English. |
| `--dyslexia` | flag | off | The Dyslexia preset: a face with distinct `b d p q` (not mirror images), wider letter and word spacing and a heavier stroke, cream paper (`#FAF6E6`), line spacing 1.5 instead of 1.2. Text size and left alignment are unchanged (body cap height 3.2 mm ≈ 13 pt). |
| `--title <TEXT>` | text | "Celtic knot: count the strands" | Title in every language. |
| `--no-fields` | flag | off | Leave out the Name, Class and Date lines. |
| `-o`, `--output <OUT>` | path or `-` | stdout | Output (`--force-tty` to write PDF to a terminal). |

The PDF embeds a subset of Atkinson Hyperlegible Next for selectable text.
The description (`A dot grid of 5 by 7 cells at 10 mm.`) appears in the footer.
Level 3 on a plait (no Breaks) notes `worksheet-l3-no-breaks`.

```text
knotwork worksheet --grid 5x7 -o dots.pdf                                   # level 1
knotwork worksheet --grid 5x7 --level 2 --steps 3 --answer-key -o l2.pdf
knotwork worksheet panel.knot --level 3 --answer-key --lang hu,en -o l3.pdf
knotwork worksheet --grid 4x6 --set --answer-key --pitch 15 --paper letter --dyslexia -o set.pdf   # 6 pages
```

**JSON body** (`knot.worksheet/1`): `input`, `output`, `format` (`pdf`), `purpose`
(`print`), `profile` (`worksheet`), `grid` `{ cols, rows, pitch_mm }`, `levels`,
`answer_key`, `lang`, `dyslexia`, `paper` `{ id, w_mm, h_mm }`, `pages` and `report`.

## `knotwork pack`

Make, validate, build, inspect, install and remove **Pattern packs** — Templates,
Presets, lesson flows, exercises and historical corpus entries with their Fluent
messages (05 §6.5, 08 §6; the folder layout is in the [format reference](format.md#16-pattern-packs),
the how-to in [packs.md](packs.md)). A pack is a plain folder; `build` zips it into
one `.knotpack` file to share, and `install` unpacks one into the **packs folder**,
where `render --style`, `--material`, `--profile` and `--tool` (and `presets list|show`)
find its Presets. The CLI reads folders with dot files and dot folders skipped and
hands every file to `knotwork_format::pack::read`.

```text
knotwork pack new <DIR> --id <vendor.name> [--name <NAME>] [--licence <SPDX>] [--author <NAME>]
knotwork pack validate <DIR>
knotwork pack list [<DIR>] [--packs-dir <DIR>]
knotwork pack thumbs [-o <OUT>] <DIR>
knotwork pack build <DIR> [-o <OUT>]
knotwork pack info <FILE.knotpack|DIR>
knotwork pack install <FILE.knotpack|DIR> [--packs-dir <DIR>] [--force]
knotwork pack uninstall <ID> [--packs-dir <DIR>]
```

| command | meaning |
|---|---|
| `new` | Create `DIR` (absent or empty) with `pack.json` (`version` 0.1.0, `min_app_version` this build, `licence` CC0-1.0 unless `--licence`), `README.md`, `LICENSE` (the CC0 dedication, else a pointer to the SPDX text) and empty `templates/`, `presets/`, `heads/`, `thumbs/`. The id must be `vendor.name`; `knot.*` is reserved (`reserved_id`), a bad id is `bad_id`, a bad licence `bad_licence`, a non-empty folder `dir_not_empty` (all exit 1). |
| `validate` | Read the pack and run `validate_pack`: every message id resolves in every language of `pack.json` `languages` (and every language defines the same ids); every Template, exercise and corpus Design builds and weaves; every lesson step's `design_template` (a Template id or `corpus:<id>`) resolves; every prediction's answer is computable on its Template; every corpus entry has a complete citation (author, title, year, locator), an image licence note and reconstruction notes, and `exact` only with `reviewed_by`. It also warns on a missing licence (`licence-missing`) or one that is not an SPDX expression (`licence-not-spdx`), on item ids outside the pack's `vendor.*` namespace (`id-namespace`) or in the bundled `knot.*` one (`id-reserved`), on a `version` that is not semver, on a newer pack `format_version` minor (`format-newer`) and on a `min_app_version` above this build (`app-too-old`); a malformed `min_app_version` or `content_sha256` is an error. Exit 2 (`pack_invalid`) when there are errors; warnings do not fail. |
| `list` | With `DIR`: every item with its id, kind and file (Templates add `repeat` and `unverified`, corpus entries their confidence), then the files the pack ignores (`extras`). Without: the installed packs in load order — id, version, licence, Template and Preset counts, integrity, name. |
| `thumbs` | Render a Finished-View SVG for every Template (to its manifest `thumbnail`, else `thumbs/<stem>.svg`) and every corpus Design (`thumbs/<stem>.svg`), under `DIR` or `--output`. |
| `build` | Read the folder, drop junk (dot files, `__MACOSX/`, `Thumbs.db`, `desktop.ini`), seal it — write `content_sha256` into the archived `pack.json` (the folder is not changed) — validate, and write the `.knotpack` (default `<id>-<version>.knotpack` in the current folder). Refuses errors (exit 2, `pack_invalid`) and a pack without a licence (exit 2, `licence_missing`: a shared pack needs one, ADR 0008); warnings are printed. The archive is deterministic: the same folder gives the same bytes. |
| `info` | Manifest (name, version, licence, author, homepage, description), counts, file count and bytes, the content hash with its check (`verified`, `unsealed` — a folder, or a zip made by hand — or `mismatch`), the format and `min_app_version` compatibility, and the number of validation issues. |
| `install` | Open the pack, refuse a `mismatch` (exit 2, `pack_damaged`; `--force` installs anyway) and validation errors (exit 2, `pack_invalid`, references may resolve in the installed packs), then unpack it into `<packs-dir>/<id>/` through a temporary folder, replacing an installed copy (reported as `replaced`), and make it the latest in the load order. Reports what each item **shadows** (bundled Presets — `bundled` — and earlier installed packs) and which of its Presets a loose file in `--presets-dir` shadows. |
| `uninstall` | Remove the installed pack with that id (`not_installed`, exit 1, when there is none). |

**The packs folder** is `--packs-dir`, else `<presets-dir>/packs` (`--presets-dir` or
`KNOTWORK_PRESETS`); without either, `install`, `uninstall` and `list` without `DIR` exit 1
(`no_packs_dir`). Each pack is a subfolder; `installed.json` records the install order.
A pack folder copied in by hand works too (it loads before the indexed ones). Preset
resolution (05 §6.5): loose files in `--presets-dir`, then installed packs latest
first, then the bundled Presets — the first with the id wins.

**Version policy.** When a Document names a Material or Profile (`fabrication`) and
carries its snapshot in `presets_inline`, `check` uses the
installed preset only if its `version` and values equal the snapshot's; otherwise the
snapshot, with a warning (`the Document uses material preset "acme.pet" 1.0.0,
installed is 2.0.0; the Document's copy is used`). A preset that is not installed is
replaced by the snapshot silently.

**Archives are read defensively**: absolute member paths, `..`, drive letters,
symlinks, duplicate names, bad CRC-32s, ZIP64, encryption and compression methods
other than stored/Deflate are refused, and the archive, the unpacked total (64 MiB
each), the member count (4096) and the compression ratio (100 above 1 MiB) are capped
— exit 3, `pack_unreadable`, before anything is written.

An unreadable pack — no `pack.json`, a malformed file, a listed file missing, a path
leaving the pack, a bad id or two items with one id (`duplicate id "…" in … and …`) —
exits 3 (`pack_unreadable`).

```text
$ knotwork pack validate packs/knotwork-default
knot.default 1.0.0: ok — 0 error(s), 0 warning(s)
$ knotwork pack list packs/knotwork-default
knot.default 1.0.0 — Knotwork default pack (CC0-1.0)
template  knot.plait.4x6                               templates/plait-4x6.knot
…
template  knot.allen.4                                 templates/allen-4.knot  (unverified)
…
lesson    knot.default-six-step                        lessons/default-six-step.lesson.json
exercise  knot.exercise.strings-12x9                   exercises/strings-12x9.exercise.json
…
corpus    knot.corpus.govan-stones-panel               corpus/govan-stones-panel.corpus.json
$ knotwork pack new my-corners --id acme.corners
created acme.corners (CC0-1.0) in my-corners
$ knotwork pack build packs/examples/acme-corners
built acme.corners 1.0.0 → acme.corners-1.0.0.knotpack (5 files, … bytes)
  content_sha256 …
$ knotwork --presets-dir ~/.knot pack install acme.corners-1.0.0.knotpack
installed acme.corners 1.0.0 into ~/.knot/packs/acme.corners
$ knotwork --presets-dir ~/.knot render my.knot --style acme.corners.leather -o my.svg
```

**JSON bodies**: `knot.pack.validate/1` `{ dir, ok, errors, warnings, issues: [{
severity, code, file, path, message }], pack }` (on exit 2 the same object is the
error's `details`); `knot.pack.list/1` `{ pack, items: [{ id, kind, file, … }] }`;
`knot.pack.thumbs/1` `{ dir, written: [{ file, bytes }], failed: [{ file, error }] }`;
`knot.pack.new/1` `{ dir, id, name, licence, files }`; `knot.pack.build/1` `{ file, id,
version, bytes, files, content_sha256, warnings, issues }`; `knot.pack.info/1` `{ path,
archive, id, name, version, author, licence, homepage, description, counts, files,
bytes, integrity: { status, content_sha256, expected? }, compatibility: {
format_version, format_reads, format_newer, min_app_version, app_version, app_ok },
errors, warnings, issues }`; `knot.pack.install/1` `{ id, version, dir, replaced,
integrity, shadows: [{ id, kind, shadows }], shadowed_by: [{ id, file }], issues }`;
`knot.pack.uninstall/1` `{ id, version, dir }`; `knot.pack.installed/1` `{ dir, packs:
[{ id, name, version, licence, dir, counts, integrity }] }`. `pack` is `{ id, name,
version, licence, languages, templates, presets, lessons, exercises, corpus, messages,
extras }`; `counts` is `{ templates, presets, lessons, exercises, corpus, glyphs,
messages }`.

## `knotwork glyphs`

The **Zoomorph glyphs** a Design can name in a Zoomorph Termination (02 §6.15): the
built-in schematic CC0 set and those of `--pack` folders (`heads/*.json`, the
[format reference](format.md#165-zoomorph-glyphs-headsjson)).

```text
knotwork glyphs list
knotwork glyphs show <ID> [-o <FILE.svg|FILE.json>]
```

| command | meaning |
|---|---|
| `list` | Every glyph: id, kind (`head`, `tail`, `foot`), title and where it comes from (`built-in` or `<pack id> (<file>)`), sorted by id. |
| `show` | `ID` is a glyph id or a reference (`knot.heads.hound;mirror`, `…;rotate=15`). Writes an SVG preview — the glyph fitted to a 10 mm Ribbon pointing right, the neck opening and the tangent in red — or, with `-o x.json`, the glyph file itself (a template for your own `heads/*.json`). An unknown id exits 3 (`unknown_glyph`, `details.known` lists the ids). |

```text
$ knotwork glyphs list
knot.feet.claw           foot  Three-toed claw      built-in
knot.heads.bird          head  Bird head            built-in
knot.heads.hound         head  Hound head           built-in
knot.heads.serpent       head  Serpent head         built-in
knot.tails.fish          tail  Fish tail            built-in
$ knotwork glyphs show knot.heads.bird -o heads/bird.json
heads/bird.json: knot.heads.bird (head, built-in)
```

A Zoomorph Termination's `glyph` string is `id[;mirror][;rotate=<degrees>]`; both ends
of the cut get the glyph, its neck fitted to the Ribbon's Width at the end and its
tangent, kept upright (`;mirror` turns it over; `;rotate` turns it by up to ±30°).

**JSON body** (`knot.glyphs/1`): `list` → `{ glyphs: [{ id, kind, title, from }] }`;
`show` → `{ id, kind, title, from, output, format }`.

## `knotwork fill`

Fill a closed outline with a **boundary-following** Free-graph Design
(`knotwork_core::shape_fill`, 01 §6.13 notes; brief D12): the outline is resampled at the
spacing as a ring of vertices, a square (or triangular) lattice of that pitch fills
the inside, the points are triangulated (square: merged into quadrilaterals) and every
edge crosses, so the knot is Alternating with closed Strands and its outer Strands
follow the outline.

```text
knotwork fill --outline <FILE.svg|FILE.json> [--spacing <MM>] [--lattice square|hex] [-o <OUT.knot>]
```

| option | meaning |
|---|---|
| `--outline` | An SVG file — the first `path` (its first sub-path), `polygon`, `polyline`, `rect`, `circle` or `ellipse`, curves flattened within 0.1 mm; user units are millimetres unless the root's `width` and `viewBox` say otherwise; a `transform` on the shape is refused — or a JSON list `[[x, y], …]` / `{ "points": [[x, y], …] }` in mm. |
| `--spacing` | Lattice pitch (default `10mm`); the written Style's cell is set to it, so the default Width (0.30 cell) suits the fill. |
| `--lattice` | `square` (default): quadrilaterals, the plait look; `hex`: triangles, a three-way weave. |
| `-o` | The `.knot` (default stdout). |

A self-crossing or degenerate outline exits 3 (`bad_outline`); a fill of more than
5 000 vertices exits 1 (`fill_too_large`: use a larger spacing). Deterministic: the
same outline and options give the same bytes.

```text
$ knotwork fill --outline heart.svg --spacing 8mm -o heart.knot
heart.knot: free graph of 91 vertices, 192 edges — 4 Strands, 192 Crossings, alternating
$ knotwork render heart.knot -o heart.svg
```

**JSON body** (`knot.fill/1`): `{ output, outline_points, spacing_mm, lattice,
vertices, edges, strands, crossings, validity }`.

## `knotwork licences`

Print the code licence and the full OFL notice for Atkinson Hyperlegible Next,
the bundled typeface embedded in worksheet PDFs. No input file is required.

```text
knotwork licences
knotwork licences --json
```

**JSON body** (`knot.licences/1`): `code` and `fonts`, including the typeface
name, source, SHA-256 checksum and licence text.

## Exit codes

| exit | meaning | examples (`error.code`) |
|---|---|---|
| 0 | success (warnings allowed unless `--strict`) | |
| 1 | usage | unknown flag or bad value (`usage`), unitless or bad `--size` (`bad_size`), `px` size for svg/pdf (`px_size_not_png`), bad `--paper` (`bad_paper`), bad `--filter` (`bad_filter`) or `--symmetry` (`bad_symmetry`), `--purpose`/`--format` conflict (`purpose_format_conflict`), a `--purpose` the `--profile` does not serve (`purpose_profile_conflict`), a Profile that cannot write the format (`profile_format_conflict`), unknown Profile or Material (`unknown_profile`, `unknown_material`), `render --format tex` (`format_not_renderable`), unknown Preset (`unknown_preset`), raster too large (`raster_too_large`), binary output to a terminal (`binary_to_tty`), `--json` with output to stdout (`stdout_conflict`), a bad `batch --name` template (`bad_template`), two batch outputs with one name (`duplicate_output`), `watch` without an input file (`watch_needs_file`), `--depth-annotations` or `--box-wrap` outside a print or transfer pdf (`print_only_flag`), `--box-wrap` with `--tile` (`box_wrap_tile`), `--ring` on a Source that is not a cylinder (`ring_needs_cylinder`), a ring too small for its section (`ring_too_small`), bad Solid settings (`solid_settings`), `batch --purpose chart` (`purpose_not_batchable`), `worksheet` without a source (`no_source`) or with more than two languages (`bad_lang`), `knotwork pack` refusals (`bad_id`, `reserved_id`, `bad_licence`, `dir_not_empty`, `no_packs_dir`, `not_installed`) |
| 2 | validation | export blocked by the Validation report (`validation_failed`; use `--force`), `knotwork check` with errors (or warnings and `--strict`; the envelope is `knot.check/1` with `"ok": false`), compact encode of a non-Grid Design (`not_compactable`), `convert --format tex` of a non-Grid Design (`not_exportable`), a Style that cannot be laid out (`style_invalid`), a View that does not apply (`view_not_applicable`), a worksheet that does not fit or a pitch outside 5–25 mm (`validation_failed`), a worksheet from a non-Grid or half-row Design (`unsupported_source`), a ring of open Strands (`requires_closed_strands`), a Pattern pack with errors (`pack_invalid`), a pack built without a licence (`licence_missing`) or installed with files that do not match its `content_sha256` (`pack_damaged`) |
| 3 | I/O or input | file not found (`input_not_found`), unreadable file (`read_failed`), invalid Document (`invalid_input`, `invalid_design`), Design with an unknown kind (`unbuildable_design`), no embedded Document (`no_embedded_document`), corrupt payload (`embed_corrupt`), bad Compact code (`bad_compact_code`) or link (`bad_url`), unrecognised input (`unrecognised_input`), importer failure (`import_failed`), invalid Style or Preset file (`invalid_style`, `invalid_preset`), empty stdin (`empty_input`), write failure (`write_failed`), file watcher failure (`watch_failed`), an unreadable Pattern pack or `.knotpack`, including a refused archive (`pack_unreadable`; `not_found` for a missing folder) |
| 4 | internal | a panic (`panic`; please report it), a Purpose/format/View not available in this build (`not_available`), and the internal `*_failed` codes |

`--help` and `--version` exit 0. Clap's own usage errors are mapped to exit 1.

## JSON output

With `--json`, standard output carries exactly one envelope (`batch`: NDJSON progress
events, then the envelope on one line; `watch`: one NDJSON event per run, no envelope);
human messages still go to standard error.

```jsonc
{
  "schema": "knot.analyze/1",          // knot.<command>/1, see each command above
  "tool": { "name": "knotwork", "version": "0.1.0", "core": "0.1.0", "prng": "chacha8" },
  "ok": true,
  "exit": 0,
  "forced": false,                     // true when --force wrote an Artifact with Validation errors
  "body": { … }
}
```

On failure:

```jsonc
{
  "schema": "knot.error/1",
  "tool": { … },
  "ok": false,
  "exit": 3,
  "error": { "code": "input_not_found", "message": "cannot read nope.knot: …", "details": { "path": "nope.knot" } }
}
```

`error.code` is a stable snake_case identifier (table above); `details` carries
structured context — for `validation_failed` the full Validation report:

```jsonc
"error": { "code": "validation_failed",
  "message": "export blocked by 1 validation error(s); C05 fab-c05-page-fit; nothing written (use --force to write anyway)",
  "details": { "report": { "format": "knot-report", "format_version": "1.0.0", "document": "panel.knot", "ok": false,
    "purpose": "print", "profile": "print", "material": null, "size_mm": [591.586, 391.2],
    "summary": { "errors": 1, "warnings": 0, "notes": 0, "pages": 1, "bed_fit": false, "pieces": 0, "islands": 0, … },
    "issues": [ { "code": "C05", "severity": "error", "message_id": "fab-c05-page-fit",
      "params": { "paper": "a4", "w": { "value": 591.586, "unit": "mm" }, … },
      "location": { "kind": "global" },
      "measured": { "value": 391.2, "unit": "mm" }, "limit": { "value": 180.0, "unit": "mm" },
      "fixes": [ { "id": "enable_tiling", "label_id": "fab-fix-enable-tiling", "params": {}, "auto": true,
                   "action": { "action": "enable_tiling" } } ] } ],
    "notes": [] } } }
```

The per-command envelopes are documented here, not schema-published, in 0.1.

## Determinism

`knotwork random --seed 42 --grid 12x8 --density 0.3 -o -` is byte-identical on every
platform (SHA-256 `a0cd9e319dee1490c9e099785a0e4dbbded3caf9bd7605b813afe5d2436cca19`,
asserted in `crates/cli/tests/cli.rs` and compared across the CI matrix);
renders contain no timestamps, and the same input and flags give the same bytes (3MF:
stored ZIP entries in a fixed order, dated 1980-01-01).
Without `--seed` a seed is drawn from OS entropy and echoed as `seed: N` on stderr,
so any run can be repeated.
