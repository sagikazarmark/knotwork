# What Knotwork can make

First public release target: **web editor and offline web app**. This describes
the source tree, not published binaries. See [release readiness](release-readiness.md)
for measured results and acceptance work.

| Task | Implemented | Limits |
|---|---|---|
| Draw a knot | Grid, Free graph, Polar, Lattice, Wrapped and Border; masks, breaks, symmetry, repeating units, reusable capsules and strand joining | Tools depend on the construction. Grid playback and Compact codes require a Grid. Large designs can take seconds per edit. |
| Style a pattern | Strand colours, widths, gaps, cusps, Bézier, Arc-line and Biarc curves, effects and ornament | A Compact code does not carry the full style. Keep the `.knot` file. |
| Print and transfer | Finished artwork or construction sizing, PDF, scale bar, mirror, tiling, dot grids and transfer sheets | A construction sheet requires compatible geometry. Check the printed scale with a ruler. |
| Cut a stencil | Framed jobs, bridge and island checks, profile and material selection, grouped findings, correction previews, guides, measurement and calibration | Software checks do not certify a cutter, material or tool. [Hardware log](spec/hardware-log.md) |
| Prepare other outputs | SVG, PNG, DXF, layered images, GIF/APNG; the libraries and CLI also support CNC outlines and heightmaps, 3MF/STL/OBJ solids, stitch, knitting and bead charts | Output options vary by interface and purpose. CNC exports are inputs for CAM, not machine G-code. |
| Learn and teach | Lessons, exercises, checkpoints, Explain, worksheets and pattern packs in Studio | Historical corpus drawings are schematic. |
| Keep and share | Local files, browser autosave and recovery, offline cache, eligible Compact links, embedded designs in supported SVG/PNG exports | Browser storage is device- and origin-specific. Ordinary images without embedded data cannot restore a Knotwork document. |
| Automate | CLI including `check`, `batch`, `watch`, `fit` and `nest`; Rust APIs; optional self-hosted server | Build from source. Desktop packaging exists; signed desktop and native mobile distribution are unqualified. |

**Languages:** the editor and its worksheet picker offer English only.
Welsh, German, Spanish, French, Hungarian and Italian are
[unreviewed drafts](../apps/studio/locales/STATUS.md). The
[worksheet CLI](reference/cli.md#knotwork-worksheet) can print these drafts,
including bilingual pairs, for review.

[Tutorial](first-knot.md) · [CLI](reference/cli.md) · [Developer guide](../DEVELOPMENT.md) · [Historical milestone plan](archive/spec/10-milestones.md)
