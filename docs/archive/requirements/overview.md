# Knotwork — project overview (v0.2)

Status: v0.1 was shown to nine personas and two research agents; v0.2 incorporates their input. The normative document is `brief.md`; this file is the short vision statement.

## One-paragraph vision

**Knotwork** is an open-source, Rust-native toolkit and application for designing, rendering, analysing and *fabricating* Celtic knotwork and related interlace. It is built as a set of reusable libraries (model, geometry, rendering, fabrication, file formats) with three front ends on top: a Dioxus GUI that runs identically in the browser and as a desktop app, a command-line tool for batch rendering and conversion, and an optional web service for saving, sharing and rendering designs. Its distinguishing goals are (1) a mathematically sound core — every design is a planar graph whose knot is provably a valid alternating weave, so the tool can never produce a "wrong" knot — and (2) first-class output for the physical world: print at true scale, stencils, laser/plotter cutting, CNC, 3D printing and textile charts, with the material rules for each built in.

## Why this project

Our survey of ~60 existing tools (see `docs/archive/research/README.md`) found that: the only rich desktop editor (Knotter) has been dormant since 2013; the live web tools are rectangular-grid-only; no tool combines grid editing with free graph editing; no tool offers an interactive circular/annular editor; live symmetric editing died with a 2008 Java applet; free fabrication-ready export (true over/under geometry, cut/score layers, mm units) exists only behind a $49 paywall or in a niche CLI; mobile is empty; zoomorphs, encapsulation and twill weaves each exist in at most one tool. The mathematics to do all of this correctly is settled and verified (`docs/archive/research/literature-supplement.md`).

## Who it is for (validated against nine personas — see `personas.md`)

Hobby and professional makers who put knotwork onto things: wood carvers and pyrographers, stencil makers and painters, leatherworkers, jewellers and 3D-print designers, laser/CNC hobbyists, cross-stitch and knitting designers, tattoo and graphic designers, calligraphers/illuminators, teachers of mathematics and art, and developers/generative artists who want a library or CLI. What they share: real-world units, clean true-geometry export, true-scale print, a live strand count, and offline, private, local-first operation. What divides them is the fabrication target — stencil, laser/CNC, 3D, textile, transfer sheet — and whether they think in grids or in shapes.

## Scope (dream-big version; milestones come later)

- **Design**: rectangular grids, free planar graphs, polar/annular, triangular/hex lattices, borders with corners, capsules (reusable sub-knots), zoomorphic terminals; live symmetry; random generation with constraints; single-strand tools.
- **Render**: multiple curve families and cusp styles, ribbon/outline/double-line/fill styles, per-strand and per-braid colouring, themes, construction-sheet and skeleton views, 3D-look shading, animation.
- **Analyse**: strand/crossing/region counts, alternation proof, symmetry classification, knot invariants, educational step-through.
- **Fabricate**: real-world units; print at scale with poster tiling; stencil mode (bridges, islands, pencil offset, registration marks, material presets); laser/plotter layers and DXF; CNC centrelines and relief heightmaps; 3D extrusion and ring wrap; cross-stitch/bead/knitting charts.
- **Exchange**: SVG (with embedded source), PNG, PDF, DXF, STL/3MF, GIF; compact shareable text code; import from existing tools' formats; TikZ export.
- **Persist/share**: versioned human-readable document format; local files (desktop) and browser storage/download (web); optional server with gallery, share links and a render API.
- **Platforms**: Dioxus web + desktop (+ mobile later), CLI, library crates on crates.io.

## Product principles (from the brief)

Correct by construction but honest about exceptions (validity is reported, not enforced); the grid is a view and the graph is the model; real-world units are the floor; fabrication output is true geometry; local-first and private by default; libraries first, the GUI is a client; ship the maker's loop (edit → count → print at scale → cut/carve) before galleries and bindings.

## Non-goals (for now)

General vector illustration (use Inkscape/Affinity for that; we export clean SVG), knot theory research software (KnotPlot exists; we export PD codes), AI image generation.

## Technical constraints already fixed by the owner

- Rust throughout; every algorithmic component is a library crate reusable outside the GUI.
- GUI in Dioxus, running in the browser (WASM) and as a desktop app from one codebase.
- Save/load of complete work; export SVG/PNG at minimum; a CLI that renders a file to SVG.
- Possibility of a web-app deployment with database persistence.
- Printing and stencil production are concrete target use cases, with the material rules captured in `docs/archive/requirements/research-fabrication-export.md` (bridges ≥ 1.5–2 mm in film; pencil offset ≈ 0.25 mm; registration marks for repeats; Mylar/PP/plywood/acrylic; plotter, laser, hot knife, scalpel).
