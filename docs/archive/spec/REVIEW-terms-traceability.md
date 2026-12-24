# Review — terminology, traceability, decision drift, cross-spec requests

Status: complete (A, E, F, G, H). Scope: `CONTEXT.md`, `brief.md` §4 and §7, ADR 0001–0008, `10-milestones.md` in full; `01`–`08` by Grep plus §1–3 and the Open-questions section of each. Line numbers are those of the files on 2026-10-24.

## A. Terminology audit

Method: Grep over `docs/spec/*.md` for each avoid-word in the brief's list, then classification by hand against the glossary's own carve-outs (Wall as the collective of the two Wall states, "bands" on the Construction sheet, graph-theory loops, connected components in algorithm text, OS threads, 3D-print "wall", ring "band", UI tabs, build targets). Everything in a research citation, a quotation of another tool's vocabulary, or a Rust `String` type was excluded.

Severity: **MAJOR** = avoid-word in a type, function, component or Fluent-id name; **MINOR** = avoid-word in normative prose or a code comment.

### A.1 Violations

| # | Sev | File:line | Sentence (abridged) | Use instead |
|---|---|---|---|---|
| T1 | **MAJOR** | 08-analysis-education.md:73, 209, 385 | Fluent id `fact-pass-over-face` — "This Pass is over because the Region on its left is shaded." | The id names a Region reason, not Scaffold-face algorithm text: `fact-pass-over-region`. (Keep "face 2-colouring" in 01 §6.4 prose — that is algorithm text and allowed.) |
| T2 | **MAJOR** | 08-analysis-education.md:354 | Component `CorpusGallery` in the crate table | `CorpusBrowser` (or `CorpusPage`). Conflicts with 07 §9 (line 636) whose CI grep bans "gallery" in locale strings, and with the ADR 0007 connotation. Note: `CONTEXT.md` line 123 itself says Templates are "offered in the gallery" — the glossary must choose; recommend "offered on the Templates page". |
| T3 | MINOR | 08-analysis-education.md:106, 278, 294, 311 | "a Template id in the shipped gallery"; "the entry says so in the gallery"; "Each entry's gallery card"; "The gallery shows the computed strand count" | "Templates page" / "Templates route" (07 §2 names the route **Templates**). |
| T4 | MINOR | 01-core.md:77 | `pub stitch: Option<StitchParams>, // chart mode: cell_stitches…` | "Chart Purpose" — Chart is a Purpose; "mode" is on the Purpose avoid list. |
| T5 | MINOR | 01-core.md:102 | `pub unit: UnitRef, // a GridSource (rows = band width in cells)` | "Border width in cells" (Border: avoid *band*). |
| T6 | MINOR | 01-core.md:351 | "A `BorderSource` is a Grid strip (the Unit, `rows` = band width)" | "`rows` = Border width in cells". |
| T7 | MINOR | 01-core.md:343 | "so an odd number of strings cross each radial line" | "an odd number of Strand segments (Passes) cross each radial line". *string* is on the Strand avoid list; 08 §4 reserves "strings" for the Cromwell quantity under "show the maths" only. |
| T8 | MINOR | 01-core.md:295 | "both smoothings of an inter-component crossing join the components" | "an inter-Strand Crossing join the two Strands". Algorithm text, but "Strand" is the exact term and no graph component is meant. |
| T9 | MINOR | 01-core.md:31 | "so that CI and share codes are reproducible" | "Compact codes" (Compact code: avoid *share code*). ADR 0006 uses the same phrase; ADRs are docs-only and may keep it. |
| T10 | MINOR | 02-geom.md:34 | "so that bands can taper and follow a limb (later)" | "so that Ribbons can taper". |
| T11 | MINOR | 10-milestones.md:86, 126 | "UC-18 (band without taper)"; "tapered bands; variable width" | "Ribbon without taper"; "tapered Ribbons". Inherited from brief FR-14 "tapered band solver" — the brief predates the glossary; the spec should not. |
| T12 | MINOR | 05-format.md:21 | "paste a `\CelticDrawPath` snippet … and get its grid, walls and carved regions" | "its Grid, Breaks and Masks". This is our user story, not a quotation of TikZ. |
| T13 | MINOR | 05-format.md:368 | "`-` horizontal wall at a Pivot, `|` vertical wall … Walls on the outer boundary are redundant" | "`-` Horizontal Break at a Pivot, `|` Vertical Break … Breaks on the outer boundary". The grammar is reconstructed in our voice; only rspencer's glyphs are foreign. |
| T14 | MINOR | 05-format.md:370 | "each key → the set of walled sides … a wall being the Break along that side" | "the set of Break-bearing sides … each a Break along that side". Low priority: the sentence already defines the mapping. |
| T15 | MINOR | 08-analysis-education.md:274 | "a 'tailor the count' item (place Walls to reach `n` strands)" | "place Breaks" — the item is a Grid/triangle Plait, so the user operation is a Break. (Mercat's mantra "Follow the wall…" two clauses later is a quotation and is fine.) |
| T16 | MINOR | 08-analysis-education.md:66 | `fact-regions` variables `{ $vertex }` / `{ $face }` ("around cell centres … around corner dots") | Variables are not ids, but they leak algorithm names into the i18n surface: `$at_centres` / `$at_corners`. |
| T17 | MINOR | 09-testing-quality.md:20; 04-fab.md:598 | "5 enclosed faces — see 04 §8"; "the central diamond (Euler: 6 faces, derived)" | "5 enclosed Regions"; "Euler: 6 Regions incl. outer". Test prose about Islands, which are computed from Regions, not Scaffold faces. |

Totals: **17 violations — 2 MAJOR, 15 MINOR.**

### A.2 Hits examined and accepted

- **`wall`** as the collective for the two Wall states (01:239, 294; 02:11, 85, 106, 116, 175, 183, 201; 10:19) — `CONTEXT.md`'s Cusp entry uses "at a Wall" itself. 3D-print "min wall" (04), "painted wall" (03:392), Knotter `wall → wall_along` (05:372) and Bain's "perimeter breaklines" (01:203) are citations.
- **`cord` / `string`** — 08 §4 line 188 and Open Q1 define *cords* (Allen) and *strings* (Cromwell) as derived transverse counts shown only under "show the maths", with a test that they never reach the header (08:364). A deliberate, documented exception; record it under Strand in `CONTEXT.md`.
- **`band`** — Construction-sheet bands are sanctioned by the View entry; ring "band"/"base band" (01, 04, 09) is the physical ring; Glassner, A&T and celtic-knot-maker uses are citations; "rubber-band" and "header band" are unrelated.
- **`thread`, `rope`, `loop`, `component`, `intersection`, `target`, `tab`** — every hit is an OS thread or embroidery thread, a Knotter quotation, the `Loop` Termination or a graph/offset loop, a connected component or Dioxus component, a polygon boolean, a build/hit/size target, or a UI tab. "Numbered tabs" in mat tiling (04:66, 195, 444; 10:78) are section labels from FR-64, and 04:482 explicitly says LightBurn tabs are *not* Bridges.
- **`face`** — Scaffold faces in 01 §4/§6, 00 §4, 02:241, 03:339 and 09 are algorithm text; 08:288 is a stone's face, 07:731 a typeface.
- **`mode`** — all compound names (`GeometryMode`, `DrawMode`, `WeaveMode`, `PlotterMode`, kerf mode, "fabrication mode" as an `SvgOptions` flag, classroom/stitch-grid/knitting/bead/chip-carving/dark mode). "Sandbox mode" (10:96) is brief FR-07 wording; 08 §5.3's "Validity explanations" is the better ticket title.
- **`library` / `bundle`** — "Terminations library", "glyph library", "tile library" are internal sets, not Pattern packs; "bundle" is always the app bundle.
- **Absent:** `letters format`, `URL code`, `export mode`, `graph mode`, `grid mode`, `stencil mode`, `preset` for Template. `share code` appears once (T9).

### A.3 Glossary gaps the audit exposed

1. `CONTEXT.md` Template: "offered in the gallery" vs 07's ban on "gallery" and the route name Templates (T2/T3).
2. `CONTEXT.md` Strand: add the cord/string carve-out (above).
3. `CONTEXT.md` has no entry for **Sandbox** (brief FR-07) — either adopt or state that Validity's Non-alternating/Open states *are* the sandbox.

## E. Traceability — FR → spec → ticket

Method: every `FR-nn` citation in `00`–`09` was collected (ranges such as "FR-01…FR-16" expanded); where a spec does not cite the id, the section was found by feature keyword. Tickets are from `10-milestones.md`. "Pri" is the brief's letter; for split priorities the M/S part is traced separately. **GAP** = priority M or S with no spec section or no ticket; **partial** = ticketed and specified, but a named sub-feature of the FR is missing.

| FR | Pri | Spec section(s) | Ticket(s) | Status |
|---|---|---|---|---|
| FR-01 | M | 01 §4, §6.1–6.3 | M0-02, M0-03, M0-04 | ok |
| FR-02 | M | 01 §6.1 (Break→Wall, Open/Closed, Masks, odd sizes); 00 §4 | M0-03 | ok |
| FR-03 | M | 01 §6.3–6.7, §6.14 | M0-04, M0-05, M0-06, M0-08, M0-12 | ok |
| FR-04 | M | 01 §6.8; 01 §5 `split_strand` (M3) | M0-10, M1-07 | ok (`split_strand` has no M3 ticket — minor) |
| FR-05 | M | 01 §6.9; 07 §5.2 E1–E3 | M0-09, M1-08 | ok |
| FR-06 | M | 01 §6.10; 07 §4.2/§4.4 list "Random…" but §5 has no Random dialog | M0-11 | **GAP (ticket, UI)** — core is ticketed; the app's Random dialog has neither a §5 subsection nor an M1 ticket |
| FR-07 | M | 01 §6.4; 08 §5.3; 07 C2 | M0-06, M1-06, M3-07 | ok |
| FR-08 | S | 01 §6.11 (Polar, lattice, cylinder/torus) | M3-02, M3-03 | partial — triangular/hexagonal/tilted lattices named in 01 §6.11 and `Lattice` trait but no ticket |
| FR-09 | S | 01 §6.2; 07 §13 sketch | M3-01, M3-06 | ok |
| FR-10 | S | 01 §6.12, §6.13 | M3-04, M3-05 | ok |
| FR-11 | C | 01 §6.4 (`WeaveMode::Twill` parsed, rejected), Open Q2 | — | ok (C) |
| FR-12 | C | 01 §5 `PdCode`; 05 §6.7; 08 §5.11 | M4-09 | ok |
| FR-13 | C | 01 §6.13; 02 §6.15 | M5-06 | ok |
| FR-14 | C | 02 §6.15 hooks | M5-07 | ok |
| FR-15 | C | 05 §9 / 08 §8 (future importer) | — | ok (C) |
| FR-16 | W | 01 §9 | — | ok |
| FR-20 | M (two) / S (rest) | 02 §6.3, §6.4; §6.5 (Glassner, Hobby later) | M0-13 | ok; S families unticketed (acceptable — "pluggable" is the requirement) |
| FR-21 | M | 02 §4.2, §6.2 (crossing slide), §6.6 (Cusps, sharpening) | M0-13, M0-14, M1-11 | ok |
| FR-22 | M | 02 §6.7–6.8, §6.11 | M0-14 | ok |
| FR-23 | M basic / S | 03 §6.3, §6.7 (strokes, kerbs, stacked, colourings, palettes) | M0-16, M1-11 | M ok; **GAP (S)** — pattern fills, bevel, 3D-look are "out of scope" in 03 §9 with no spec and no ticket |
| FR-24 | M first three / S rest | 03 §6.4 Views (Finished, Skeleton, Construction, X-ray, Stencil preview) | M0-16, M1-12, M2-10 (preview pane) | M ok; **GAP (S)** — mock previews (painted wall, stitched, engraved) out of scope in 03 §9, no spec, no ticket |
| FR-25 | S | 05 §6.5 (preset files, packs); 07 §5.7 "Preset row (load, save as, reset)" | — | **GAP (ticket)** — M1-11 lists the Style panel without presets; M2-04 covers Material/Profile presets only |
| FR-26 | C | 03 §6.8 | M6-04 | ok |
| FR-30 | M | 07 §5.2, §6.4 | M1-04, M1-07 | ok |
| FR-31 | M | 07 §5.3, C1–C3; 01 §6.7 | M1-03, M1-06, M0-08 | ok |
| FR-32 | M | 07 §5.6, §6.3 | M1-15 | ok |
| FR-33 | M | 07 §5.1 (rulers, Pivot snapping); §5.7 `QuantityInput` locale parsing | M1-03, M1-11 | **GAP (ticket) + priority drift** — 07 §5.1 line 271 defers guides, dimensions and the measure tool to "M2 (FR-33)"; no M2 ticket exists and FR-33 is M |
| FR-34 | S | 04 §6.8; 07 §13 | M2-11 | ok |
| FR-35 | M basic / S corpus | 07 §5.9; 08 §5.8, §5.9 | M1-14, M5-04 | ok |
| FR-36 | S | 07 §13 (Free graph tools) | M3-06 | ok |
| FR-37 | S | 07 §5.4 (Pivot selection only); §13 declares per-element overrides, Capsules, layers, copy/paste "FR-37, M2+" | M3-05 (core Capsules only) | **GAP (spec + ticket)** — no spec section and no ticket for copy/paste, layers, per-element Style overrides or Capsule placement UI |
| FR-38 | S | 06 A10, §6.5 (underlay bytes); 07 §13 "reference-image underlay UI (FR-38, M2)" | — | **GAP (ticket)** — platform side specified, app side deferred without a ticket |
| FR-39 | M | 07 §8 | M1-17 | ok |
| FR-40 | M en / S others | 07 §9 | M1-18, M5-05 | ok |
| FR-41 | S | 07 K1–K2, §13 | M3-09 | ok |
| FR-42 | C | 07 §13 N1–N2; 08 §5.10 | M5-01 | ok |
| FR-43 | S | 04 §6.3 S09 scale-to-legal, §6.9 | M2-03 | ok |
| FR-50 | M | 08 §5.1; 01 §6.6 | M1-06, M0-06 | ok |
| FR-51 | S | 08 §5.4, §5.5; 02 §6.13 | M3-08, M5-02 | partial — 08 Open Q2 proposes M1 printable dot grids; no M1 ticket |
| FR-52 | S | 08 §5.2, §5.3 | M1-06, M3-08 | ok |
| FR-53 | C | 08 §5.5–5.7 | M5-02, M5-03 | ok |
| FR-54 | C | 08 §4.6 | M5-09 | ok |
| FR-60 | M | 04 §6.2, §4 Paper | M1-13 | ok |
| FR-61 | M core / S presets, annotations | 04 §6.2 | M1-13, M3-10 | ok |
| FR-62 | M | 04 §6.3, §4 Materials; 02 §6.8–6.10 | M2-01…M2-04, M2-11 | ok |
| FR-63 | S | 04 §6.3 two-layer | M2-08 | ok |
| FR-64 | M four / S rest | 04 §6.4, §6.3 mat tiling | M2-06, M2-07, M2-08 | ok |
| FR-65 | M | 04 §6.9; 05 §6.8; 06 §6.12 | M2-05, M2-10 | ok |
| FR-66 | M | 04 §6.4 kerf Baked/Cam; 02 §6.10 | M2-02, M2-06 | ok |
| FR-67 | S | 04 §6.3 cutter gates (blade, hot-knife, laser) | M2-11 "tool-aware warnings" | partial — carving-tool and swivel-knife-bevel presets are not specified in 04 §4 |
| FR-68 | S | 04 §6.5 | M4-04, M4-05 | ok |
| FR-69 | S / C | 04 §6.6 | M4-01, M4-02, M4-03 | ok |
| FR-70 | S / C | 04 §6.7 | M4-06, M4-07 | ok |
| FR-71 | C | 04 §9 (out of scope); 01 §6.12 outline Border | M3-04, M3-10, M4-08, M5-08 | ok (chip-carving mode unticketed, C) |
| FR-80 | M | 03 §6.5; 05 §6.4 | M0-16, M0-17 | ok |
| FR-80a | M | 04 §2 table, §6.1; 02 §5 `mode_for` | M1-10, M2-01, M2-10 | ok |
| FR-81 | M | 03 §6.6; 04 §6.2 | M0-16, M1-13 | ok |
| FR-82 | M | 04 §6.4 DXF | M2-07 | ok |
| FR-83 | S / C | 05 §6.3, §6.7; 04 §6.6; 06 B11, B12 | M0-15, M0-18, M4-01, M4-09 | ok (TikZ, tileable PNG, glTF unticketed — C) |
| FR-84 | C | 04 §9 | M5-08 | ok |
| FR-85 | S own, compact, URL / C rest | 05 §6.6; 06 B15, §5.1 `knotwork import` | M0-15 (own), M1-16 (compact) | **GAP (ticket)** — importers (celtic-knot-maker URL and the rest of 05 §6.6) have no ticket; M0-18's CLI list omits `import` and `presets` |
| FR-90 | M | 05 §4, §6.1, §6.2 | M0-15 | ok |
| FR-91 | M | 05 §6.3; 06 §6.8; 07 §5.12 | M0-15, M1-16 | ok |
| FR-92 | M | 06 §6.1–6.5 | M1-02, M1-09 | ok |
| FR-93 | M | 06 §6.9; 07 §10, M1–M2 | M1-19 | ok |
| FR-94 | C | 06 §9, 07 §13 (excluded) | M6-01 | ok |
| FR-95 | S | 05 §6.5 | M5-03, M6-05 | ok (M6 matches brief §8) |
| FR-96 | W | 05 §9, 07 §13 | — | ok |
| FR-100 | M / S | 06 §5, §6.10–6.14 | M0-18, M2-09 | ok |
| FR-101 | M | 00 §2; 01 §5 `Lattice`; 02 §5 `CurveFamily`, `Offsetter`; 09 §4 | M0-19, M0-20 | ok, but the `Renderer` trait named in FR-101 does not exist in 03 (free functions `display_list`/`to_svg`) — amend FR-101 or add the trait |
| FR-102 | M | 01 §6.10; 06 §6.11; 09 §5 | M0-11 | ok |
| FR-103 | C | 06 §9 | M6-02 | ok |

**Gaps: 8 (FR-06 UI, FR-23 S, FR-24 S, FR-25, FR-33, FR-37, FR-38, FR-85) plus 3 partials (FR-08, FR-51, FR-67).** Two are M-priority (FR-06 UI, FR-33).

### E.1 Tickets in 10 that cite no FR

`10-milestones.md` traces tickets to spec sections, not to FRs; the only direct FR citation is M6-02 (FR-103). Tickets that cannot be mapped to any FR even through their spec section:

- **M0-01** workspace/licences/CI — TR and ADR 0008, no FR.
- **M0-07** `KnotBuilder::step` + 1000×1000 bench — TR-12/NFR-06 performance, no FR.
- **M1-05** derivation graph with yielding — NFR-06, no FR.
- **M1-20** device matrix smoke — NFR, no FR.
- **M2-12**, **M4-10** hardware log rounds — 09 §7 process tickets, no FR.
- **M6-03** mobile builds — brief §8 M6 says "mobile" but no FR exists (FR-41's iPad PWA is the nearest).

Recommend adding an `FR` column to the ticket tables so the mapping above can be imported into the tracker.

## F. Decision drift

Each item quotes the spec and classifies it: **Contradiction** (spec says the opposite of an accepted decision), **Scope creep** (spec extends a decision without amending it), **Milestone** (spec and `10` or brief §8/D15 disagree on when), **Priority** (spec defers an M requirement), **Wording** (reads as drift but is reconcilable by a sentence), **Re-opens** (an open question proposes an alternative that an accepted decision already closed).

| # | Where | Quote | Against | Class |
|---|---|---|---|---|
| F1 | 05 §6.3 line 282, 294 | "`CompactModel { cols, rows, breaks, mask, bo[rder] … }`"; header flags "bit0 `global_flip`; bit1 mask section present; bit2 border section present" | ADR 0004 "carries only Grid size and Breaks"; `CONTEXT.md` Compact code "(size and Breaks only)"; 01 story 33 "size and Breaks only" | **Scope creep.** The derived/lossy/never-canonical principle is intact, so amend ADR 0004's consequence and the glossary rather than trim 05 — Masks are needed for the L-shape and frame Templates the classroom hands in. |
| F2 | 04 §2 line 15 | "`export(...)` dispatches on the Purpose to one of seven emitters" | ADR 0003 / FR-80a "Purposes are presets over one pipeline, not separate code paths" | **Wording.** Nine Purposes, seven emitters: dispatch is really on the Profile's *format* (SVG/PDF/DXF/mesh/chart). Say so. |
| F3 | 04 §6.1 line 390 | "Solid and Chart refuse `Validity::Open` Knots when the surface is closed (`Error::RequiresClosedStrands`)" | ADR 0002 "only when the declared Purpose physically requires closure" | **Wording.** A cross-stitch Chart of an open Strand is physically drawable; restrict the refusal to Solid on a closed surface. |
| F4 | 08 §5.7 line 274 | "Mercat's texts and drawings are GNU FDL with attribution … `licence_note` records the attribution" | ADR 0008 "bundled design assets are CC0 … must never owe an attribution line" | **Contradiction** unless the re-encoded graphs are genuinely own work (then the citation is courtesy, not licence). Decide and record in ADR 0008. |
| F5 | 03 §5 line 194 | "**M1** = PNG and remaining colourings; **M2** = fabrication mode, Stencil preview, X-ray, print helpers" | 10 M0-16 (PNG via resvg in M0; brief §8 M0 "SVG/PNG/PDF"), M1-12 (X-ray in M1), M1-13 (print pipeline needs 03 §5 print helpers in M1) | **Milestone contradiction.** 03's tags must move: PNG → M0, X-ray and print helpers → M1. |
| F6 | 07 §13 line 762; Open Q6 | "Pen and touch (M2/M3, FR-41)"; "Tablet layout in M1: No — M2 with pen/touch" | 10 M3-09 "Pen/touch support; tablet layout" | **Milestone.** Pick M3 (10) or add an M2 ticket. |
| F7 | 07 §5.1 line 271 | "guides, dimensions and the measure tool are M2 (FR-33)" | brief FR-33 priority **M** (= M1); no ticket in 10 | **Priority.** Either an M1/M2 ticket or an owner-approved split of FR-33 into M (rulers, snapping, locale input) and S (guides, dimensions, measure). |
| F8 | 10 M0 exit criteria | "`knotwork render … -o plait.svg`" — no PDF; PDF first appears in M1-13 | brief §8 M0 "SVG/PNG/PDF" | **Milestone.** Defensible (PDF needs 04's print pipeline); record the deviation in 10 §0. |
| F9 | 10 M3-05 | "Capsules with ports; Terminations library (Point, Loop, Merge)" | brief §8 M2 "… fit-to-field/length wizards; terminations" | **Milestone.** Terminations as strand ends are M0-04; the library moves to M3. Record it. |
| F10 | 10 "Dependencies" | "M0 → M1 → M2 → {M3, M4} → M5 → M6 … M3 and M4 can proceed in parallel" | D15 linear "M3 layouts → M4 3D/CNC/textile" | **Milestone (refinement).** Acceptable; state that it refines D15. |
| F11 | 05 §5 line 250; 08 §6 line 352 | `pd_code(...)` "M3"; "Invariant text … M4" | 10 M4-09 | **Milestone.** Make 05 say M4. |
| F12 | 08 Open Q2 | "M1 ships printable **dot grids** … `WorksheetSpec` is fixed now" | 10 has no M1 worksheet/dot-grid ticket | **Milestone / gap** (FR-51 partial above). |
| F13 | 02 Open Q6 | "Colours in Style. Proposed yes; alternative: a separate `Appearance` type owned by 03" | `CONTEXT.md` Style = "… colours, palette, construction-line settings" | **Re-opens** the glossary. Close as proposed; delete the alternative. |
| F14 | 10 M1-10 | "Export dialog (Screen/Print Purposes): SVG/PNG with embedding" — spec column cites 07, 03, 05 but not 04 | ADR 0003 "A Validation report is part of every Artifact"; 04 §2 table runs C10/C15 for Screen | **Risk.** If M1's Screen export calls `knotwork_render::to_svg` directly, M1 Artifacts carry no report. Cite 04 §2 / §6.1 in M1-10. |
| F15 | 06 §6.7 line 322 | "`print_current_page` exists for the construction-sheet CSS print route on web only" | 07 §13 "printing … through the browser's own print dialog" not planned (PDF-first, TR-13) | **Wording / minor contradiction.** Remove from 06 or admit it in 07. |

Checked and found consistent: JSON vs RON (05 §9 closes D1; no TOML/RON anywhere); no public gallery/local-first (every "server" mention is M6 add-on or "never"); SVG-in-DOM (07 §7, canvas only as ADR 0005 fallback gated by the M1 perf test); `no_std` core and ChaCha8 (01 §2, 00 §2 deps, 06 B6); validity never blocks editing (07 C2; 01 Open Q4 reports torus seams rather than rejecting); 01 Open Q1 open-border stubs do not add perimeter Walls (ADR 0001 consequence 3).

**Drifts: 15** — 2 contradictions (F4 licence, F5 milestone), 1 scope creep (F1), 6 further milestone disagreements (F6, F8–F12), 1 priority (F7), 3 wording (F2, F3, F15), 1 re-opens (F13), 1 risk (F14).

## G. Cross-spec change requests

| # | From → To | Request | Recommendation |
|---|---|---|---|
| G1 | 08 Q5 → 01 | `GridSource.rows: Half` for Allen's 3-cord strips, "realised by staggered perimeter stubs" | **Defer, don't change `GridSource`.** A half-row Grid breaks the Compact code, the parity theorems in 01 §6.6 and the 05 schema for two Templates. Put the half-row option on the Border **Unit** (`BorderSource` already models strips) in M3-04/M5-04; ship `allen-1`/`allen-2` as Free-graph Templates meanwhile, as 08 proposes. |
| G2 | 07 Q7 → 03 | `bbox: Rect` on `DisplayItem` | **Accept in M0-16.** The builder already walks every coordinate to format `d`; a bbox is free there, removes the app's re-parse (07 §7.2) and serves `hit_test`. Add an S3 property: bbox encloses every point of `d`. |
| G3 | 03 §4.1 → 02 | "02 owns field layout and, where it differs, 03 follows 02" | **Already reconciled for `Role` and `Layer` (identical lists).** 03's `Scene` copy lacks `mode`, `bridges`, `islands`, `lift`, `SceneItem.z` and `Provenance.origin`. Replace the copy with a reference to 02 §4.1, and make the 03 §6.1 forcing rule test `scene.mode == True` rather than only `scene.purpose`. |
| G4 | 04 Q12 / §6.1 → 02 | Who owns `frame_rect` when geom computes Islands via `with_islands(frame)` | **Keep fab as owner** (04's proposal); 02 §6.8 states it never computes a Frame; 09 adds the conformance test 04 asks for. |
| G5 | 05 Q8 → 01 | "Polar/border field names are provisional until 01-core lands" | **01 has landed; reconcile now.** Differences: 05 `centre: hole\|disc` vs 01 `PolarKind::{Annulus{inner}, Disc, Rosette}`; 05 Polar breaks `[sector2, ring2, "t"\|"r"]` vs 01 `PolarPivot{ring_edge, sector, along}`; 05 Border `path.kind: rect` in mm vs 01 `BorderPath` in units, 05 `thickness_cells`/`repeats`/`corner_unit` vs 01 `unit`/`corner`/`terminations`; 05 has no DTO for 01's `LatticeSource` (reserved) or `GridSource.stitch`. Owner: 01 for meaning, 05 for envelope; add the 09 conformance test "every 01 Source field has a DTO field". |
| G6 | 08 Q7 → 04 | Tagged-PDF spike for worksheet alt text | **Schedule the spike under M5-02**, not earlier; krilla's tagging support is the thing to test. Keep 08's caption-line fallback as the M5 default. |
| G7 | 02 Q6 → 03 | Colours in `Style` or a separate `Appearance` | **Close: single `Style`** (glossary; F13). |
| G8 | 07 Q1 → 02 | "confirm against 02's defaults so the CLI and GUI agree" | **Conflict found.** 07 proposes Arc-line and Gap 0.5 × Width; 02 §2/04 §2 make Tangent Bézier the Screen/Print default and 03 §6.1 uses `g = 0.4·w`. One owner: 02 §4.2 ships the default `Style`; 07 and 03 cite it and drop their numbers. |
| G9 | 03 Q1 → 02 | Default kerb width `0.15·w` clamped to 0.2–0.6 mm as the shipped preset value | **Accept into 02 §4.2's default Style.** |
| G10 | 03 Q4 → 05 | `tEXt` vs `iTXt` | **Closed by 05 §6.4 (`tEXt`, keyword `knot:document`).** Delete 03 Q4. |
| G11 | 08 §4.1 line 54 → 01 | "01's sketch (`StrandCountTheorem, …`) is a subset" of 08's `FactKind` | **01 owns the type, 08 owns the catalogue.** 01 §4 should declare `FactKind` "variants per 08 §4.1 (normative)". |
| G12 | 08 Q4 → `CONTEXT.md` | Add a `cy` column for Welsh terms | **Decline.** Keep the glossary English; Welsh terms live in `i18n/cy/*.ftl` with a translator's glossary beside them. |
| G13 | 05 §5 line 254; 04 Q12 → 09 | Conformance tests: every fab setting has a DTO field; fab and geom agree on the frame | **Accept both** into 09 §3 (S3/S4). |
| G14 | 04 §2 → 03 | `SvgOptions { layer_colours: Some(profile.layer_map) }` | **Type mismatch.** 04's `LayerMap` carries `dxf_layer`/`aci`; 03 wants `LayerColourMap { BTreeMap<Layer, LayerPaint> }`. 04 adds `impl From<&LayerMap> for LayerColourMap` and says so in §5. |
| G15 | 06 §6.7 → 07 | `print_current_page` CSS print route | **Remove from 06** (F15) unless 07 adopts it for the Construction sheet only. |
| G16 | 03 Q8 → 02 | Halo-reach check: trust 02's Style constraint or warn | **Add `Warning::HaloOverlap` in 03 in M1** (03's own leaning); 02 keeps the constraint. |

**Change requests: 16** (accept 8, close/decline 4, reconcile-now 3, defer 1).

## H. Recommended edits

Minimal edits resolving the two MAJOR terms, the eight GAPs and the two contradictions; milestone drifts are folded in where one edit fixes several.

1. **08 §4.1, §5.2, Q6** — rename Fluent id `fact-pass-over-face` → `fact-pass-over-region`; rename variables `$vertex`/`$face` in `fact-regions` → `$at_centres`/`$at_corners` (T1, T16).
2. **08 §6 and prose; `CONTEXT.md` Template** — `CorpusGallery` → `CorpusBrowser`; "gallery" → "Templates page" at 08:106, 278, 294, 311; glossary reads "offered on the Templates page" (T2, T3).
3. **07 §5 + 10 M1** — add §5.15 "Random dialog" (RandomSpec fields, seed echo, single-strand toggle) and ticket **M1-21** citing 01 §6.10 (FR-06 GAP).
4. **07 §5.1 + 10** — add ticket **M2-13 "Guides, dimensions, measure tool"** citing 07 §5.1; ask the owner to split FR-33 into M (rulers, snapping, locale input) and S (the rest) so spec and brief agree (FR-33 GAP, F7).
5. **10 M0-18 / new ticket** — add `import` and `presets` to M0-18's CLI list; add **M1-22 "Importers: celtic-knot-maker URL, TikZ, ASCII, font-tile, Knotter; `ImportReport`"** citing 05 §6.6, 06 B15 (FR-85 GAP).
6. **10 M1-11** — extend to "Style panel … **Style presets load/save/reset (05 §6.5)**" (FR-25 GAP).
7. **07 §13 + 10 M3** — add a sketch paragraph for copy/paste, layers, per-element Style overrides and Capsule placement, and ticket **M3-11** citing it and 01 §6.13 (FR-37 GAP); add **M3-12 "Reference underlay UI"** citing 06 A10, 07 §13 (FR-38 GAP).
8. **03 §9 + 10 M5** — add **M5-10 "Mock previews (painted wall, stitched, engraved); pattern fills, bevel, 3D-look"** citing 03 §6.4/§6.7, or have the owner downgrade the S halves of FR-23/FR-24 to C (two GAPs).
9. **03 §5 line 194** — milestone tags: "M0 = … and PNG; M1 = remaining colourings, X-ray, print helpers; M2 = fabrication mode, Stencil preview" (F5).
10. **ADR 0004 + `CONTEXT.md` Compact code + 01 story 33** — "carries Grid size and Breaks, optionally Masks, Border and Global flip; never Style" (F1), or strip the three flags from 05 §6.3 — owner's call, but the three documents must agree.
11. **ADR 0008 + 08 §5.7** — decide whether Mercat-derived exercises are own-work CC0 (citation as courtesy) or FDL (then they ship in a separately licensed Pattern pack, not bundled) (F4).
12. **02 §4.2** — publish the default `Style` (Tangent Bézier for Screen/Print, Width 0.3 cell, Gap 0.4 w, kerb 0.15 w clamped 0.2–0.6 mm, Pointed, Okabe–Ito); 07 Q1 and 03 Q1/§6.1 cite it and drop their own numbers (G8, G9).
13. **03 §4.1 and §6.1** — replace the Scene copy with a reference to 02 §4.1; force True drawing on `scene.mode == True` (G3).
14. **05 §4** — reconcile Polar/Border/Lattice/StitchParams DTOs with 01 §4 and delete "provisional" in Q8; add the 09 conformance tests of G5 and G13.
15. **04 §2 line 15 and §6.1 line 390** — "dispatches on the Profile's format to one of five emitters; the Purpose selects settings" and "Solid refuses `Validity::Open` when the surface is closed" (F2, F3).
16. **10** — add an `FR` column to every ticket table; add tickets for FR-08 triangular/hexagonal lattices (M3), FR-51 M1 printable dot grids (M1), FR-67 carving/swivel-knife presets (M2-11 scope note); cite 04 §2 in M1-10 (F14); record the M0-PDF, Terminations and M3‖M4 deviations from brief §8/D15 in §0 (F8–F10).
17. **01, 02, 05, 08, 09, 10 — MINOR terms** — apply T4–T15, T17 as listed in A.1 (single-word substitutions).

---

**Summary:** 17 terminology violations (2 MAJOR) · 8 traceability GAPs + 3 partials · 15 decision drifts (2 contradictions) · 16 cross-spec change requests · 17 recommended edits.

## M0-00 editorial pass (2026-10-25)

T1–T3 and T16 had been applied with the MAJOR items; T16 is now also applied (08 `fact-regions` variables `$at_centres`/`$at_corners`). T4–T15 and T17 applied verbatim as listed in A.1: 01:31, 77, 102, 206 (same "strings" wording as T7), 296, 344, 352; 02:34; 05:21, 368, 370; 08:274; 09:20; 04:602; 10:99, 143. ADR 0006 keeps "share codes" (docs-only, per T9).

## Traceability after M1/M2 (2026-10-26)

Gaps of §E closed by implementation (tickets in 10 §Status): **FR-06 UI** — Random dialog (M1-21); **FR-25** — Style presets load/save/reset in the Style panel (M1-11); **FR-51 (M part)** — printable dot grids and the counts caption (M1-23); **FR-67** — Tool presets and check K01 (M2-14, 04 §4 and §6.9); **FR-85** — celtic-knot-maker, ASCII, TikZ `celtic`, font-tile and Knotter importers with `ImportReport` and `knotwork import --from` (M1-22, 05 §6.6); **FR-33 (M part)** — rulers, Pivot snapping and locale-aware `QuantityInput` (M1-03, M1-11), with guides/dimensions/measure in progress (M2-13). Still gaps or partials: FR-08 (lattices, M3-13), FR-23 S and FR-24 S (M5-10), FR-37 (M3-11), FR-38 (M3-12). Of the glossary gaps of §A.3, the Template "gallery" wording is fixed in `CONTEXT.md` ("offered on the Templates page"); the Strand cord/string carve-out and a **Sandbox** entry are still missing from `CONTEXT.md`.
