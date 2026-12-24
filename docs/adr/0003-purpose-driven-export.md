---
status: accepted
---
# Every export declares a Purpose, which selects one pipeline's settings rather than a separate exporter

Screen rendering may fake under-gaps with a background-coloured stroke; a laser or plotter would cut that stroke. Instead of separate exporters per machine (which existing tools have, and which drift), the Scene is always produced for a declared Purpose (Screen, Print, Transfer sheet, Cut stencil, Laser, Plotter, CNC, Solid, Chart) and a Profile within it. The Purpose decides painted-vs-true geometry, layer structure and colours, units, which validation checks run and which settings the UI offers (pencil offset only for stencils, kerf only for cutters, line weight only for transfer sheets). Purposes and Profiles are data (presets), not code paths; adding a machine is adding a Profile file.

## Consequences

- There is exactly one geometry engine; "true geometry" is a Purpose flag, not a second renderer.
- A Validation report is part of every Artifact, and the CLI exits non-zero on errors unless forced.
- The owner's stencil rules become Material presets with a "tested by" field rather than constants in code.
