# Knotwork — detailed specification

For implemented capabilities and release evidence, see [feature status](../feature-status.md)
and [release readiness](../release-readiness.md). The gallery on the public
site consists of bundled CC0 examples. The editor has no public upload gallery.

Version 1.0 (2026-10-24). The specification builds on the archived
[requirements brief](../archive/requirements/brief.md) and [research](../archive/research/README.md).
See the [glossary](../../CONTEXT.md) for shared terms and the
[architecture decisions](../adr/) for design choices.

## Reading order

| # | Document | What it fixes |
|---|---|---|
| 00 | [`00-architecture.md`](./00-architecture.md) | The pipeline `Source → Scaffold → Knot → Scene → Artifact`, the eleven workspace packages and their dependency rules, the four test seams, shared conventions (coordinates, units, over/under rule, determinism, naming) |
| 01 | [`01-core.md`](./01-core.md) | `knotwork-core`: Sources (Grid, Polar, Lattice, Free, Border), Scaffold, medial traversal under all four Edge states, face-colouring over/under, Regions, Validity, counts and theorems, toggle prediction, join/repair, symmetry with Global flip, seeded generation with filters, Capsules and Terminations, stable Strand identity |
| 02 | [`02-geom.md`](./02-geom.md) | `knotwork-geom`: Embedding, crossing frames, Curve families (Tangent Bézier, Arc-line, later Glassner/CelticGraph/Hobby), Cusps, Ribbons, Painted vs True under-gaps with provenance, Bridges, pencil offset/kerf, lift, construction-sheet and Region geometry; the normative `Scene` and default `Style` |
| 03 | [`03-render.md`](./03-render.md) | `knotwork-render`: Scene → SVG and DisplayList, Views, painted draw order, stroke styles, colouring and palettes, Inkscape layers and ids, raster PNG, fabrication mode |
| 04 | [`04-fab.md`](./04-fab.md) | `knotwork-fab`: Purposes, Profiles, Materials; Print (true scale, tiling, transfer sheets), Cut stencil (frame, windows, bridges, islands, offsets, registration, two-layer, budgets, cutter gates), Laser/Plotter (layers, kerf, DXF), CNC, Solid (rings, size runs, printability, manifold meshes), Chart; the Validation engine and report; batch and calibration |
| 05 | [`05-format.md`](./05-format.md) | `knotwork-format`: the canonical `.knot` JSON Document and schema, canonical form, migrations, Compact code, embedding in SVG/PNG, presets and Pattern packs, importers/exporters, report serialisation |
| 06 | [`06-platform-cli.md`](./06-platform-cli.md) | `knotwork-platform` traits with web and native implementations (files, autosave, clipboard, print, share, prefs) and the `knotwork` CLI grammar, exit codes and JSON output |
| 07 | [`07-app.md`](./07-app.md) | `knotwork-studio` (Dioxus, web + desktop): shell, canvas, Grid tools as a reducer, indicators, Style/View panels, Templates, Export/Print/Share dialogs, undo, keyboard and screen-reader model, i18n, platform integration, performance strategy |
| 08 | [`08-analysis-education.md`](./08-analysis-education.md) | Cross-cutting: Fact catalogue and Explain panel, gcd convention, construction playback, worksheets and lesson flows, exercises, historical corpus, Allen's elementary knots |
| 09 | [`09-testing-quality.md`](./09-testing-quality.md) | Testing strategy at the four seams, the shared fixture corpus, CI matrix and quality bars per milestone, hardware log |
| 10 | [Milestones (archived)](../archive/spec/10-milestones.md) | Original M0–M6 exit criteria, tickets and deviations from the brief |
| 11 | [`11-studio-shell.md`](./11-studio-shell.md) | Production Studio shell migration: command ownership, complete control placement, inspector state, learning/lifecycle safety, responsive and accessibility contracts, review resolutions and verification |
| — | [`REVIEW-interfaces.md`](../archive/spec/REVIEW-interfaces.md), [`REVIEW-terms-traceability.md`](../archive/spec/REVIEW-terms-traceability.md) | Consistency reviews run after drafting; all BLOCKER/MAJOR findings are applied in the specs above; the MINOR items were applied by ticket M0-00 on 2026-10-25 (status and leftovers at the end of each review) |

## How the documents relate

- **Terms** come from `/CONTEXT.md`; a spec that needs a new term adds it there first.
- **Ownership**: `Purpose`, `Scene`, `Role`, `Layer`, `Provenance` and the default `Style` are owned by 02; the Validation report shape by 04 and serialised by 05; platform traits by 06; the DisplayList contract by 03 and consumed by 07. Other specs reference, never redefine.
- **Priorities**: milestone tags (M0…M6) refer to the original schedule in 10.
- **Numbers**: constants (K&C's magnitude heuristic, Glassner's tables, pointed-return mitre, bridge minimums, LightBurn palette, ring-size formulas) are cited to the [research](../archive/research/README.md) or [requirements studies](../archive/requirements/README.md); derivations are marked "(derived)".
- **Open questions** are listed at the end of each module spec with a proposed default; decided ones are marked as such with the date.
- **Implementation errata** are dated in place: "Implementation notes (M0, 2026-10-25)" and "Implementation notes (M1, M2 or M1/M2, 2026-10-26)" record where the code refines a section; where the implementation deliberately and correctly deviated, the normative text was changed and marked "*Changed in M1/M2 (2026-10-26)*" or "*Corrected*". The archived [ticket log](../archive/spec/10-milestones.md) records decisions from those milestones.

## Status of decisions carried in

JSON Document with derived Compact code (ADR 0004); planar-graph Scaffold with grids as constructors (0001); Validity reported not enforced (0002); Purpose-driven export (0003); SVG-in-DOM editor (0005); `no_std` core with ChaCha8 (0006); no public gallery, local-first (0007); MIT OR Apache-2.0 code, CC0 bundled assets incl. educational content (0008); Tailwind CSS + daisyUI styling with the legacy CSS layered beneath (0009). Owner decisions D1–D18 from the brief are honoured; the stencil Material values come from the [stencil rules review](../archive/requirements/stencil-rules-review.md).
