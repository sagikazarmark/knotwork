# 07 — App (Dioxus GUI)

**Studio migration (2026-10-29):** the ordinary editor layout and menu/panel
placement in §§2 and 4.2–4.5 are superseded by
[`11-studio-shell.md`](11-studio-shell.md). Canvas, Document lifecycle, output,
learning requirements remain applicable. Studio uses one retained
inspector, a Source-aware tool rail, and in-flow compact inspectors.

Status: v1.0 of the detailed specification for `apps/studio`. Terms are from `CONTEXT.md`; requirement IDs are from `docs/archive/requirements/brief.md`; crate rules are from `00-architecture.md`; rendering decision is ADR 0005. Covers FR-30…FR-41, FR-43 (FR-36, FR-38, FR-41 sketched), FR-50–52 (UI side), TR-10…TR-15, NFR-01…NFR-08; UC-01…UC-07, UC-21. The app is the only crate that depends on `dioxus`; it contains no topology, geometry, validation or serialisation code — every arrow of the pipeline (00 §1) is a call into a crate.

## 1. Problem statement

Every persona except Priya meets Knotwork through the editor. Anne needs a 5×7 Plait on a 4 GB Chromebook in a plain browser tab with no account, Welsh strings and a keyboard-only path a screen-reader pupil can finish (FR-39, FR-40). Tamás needs the same program as a Windows desktop app with real file dialogs and a PDF that prints at exactly 100 % (UC-05). Réka needs an Export dialog that refuses an uncuttable stencil until each red issue is fixed and lets her click an issue to see where it is (UC-06). Everyone needs the Strand count to change the instant a Break is placed and a hovered Strand to light up along its whole length (UC-01).

Three pressures make this harder than a form-and-canvas app. First, the editor must be one codebase for web (WASM) and desktop (webview), and desktop Rust cannot touch `web-sys`, so the canvas must be built from the same DOM primitives on both (ADR 0005). Second, a 200×200 Grid has ≈ 80 000 Crossings; the SVG-in-DOM strategy survives only with per-Strand paths, memoised `d` strings, viewport culling and level of detail (TR-11, TR-12). Third, the UI is a *consumer* of pure functions: Design → Knot → Scene → DisplayList are all computed in crates, some incrementally through `step()`; the app's job is to schedule them so no frame freezes for more than 100 ms (NFR-06), to hold undo history as commands on the Design, and to translate platform `Capabilities` into honest buttons (Save vs Download; 06 §4.1).

Finally, privacy and accessibility are not features but constraints: no network request after load, no third-party fonts or icons, no telemetry (NFR-02); WCAG 2.2 AA intent, keyboard parity with the pointer, live-region announcements in the user's language (NFR-07, TR-14).

## 2. Solution

`knotwork-studio` is a Dioxus 0.7 application with a router of six routes — Editor, Templates, Export, Print, Settings, Help — of which only Editor is in the main WASM chunk; the rest are `#[wasm_split]` so the heavy `knotwork-fab` emitters (PDF, DXF) load on first use. The shell is a menu bar (native on desktop through a shared `MenuModel`, rendered on web), a toolbar, a left Design panel, a centre canvas with rulers, a right Style panel and a status bar; below 1280 px the side panels collapse to tabs, below 1024 px to drawers.

The canvas is an `<svg>` whose children are produced from `knotwork_render::display_list` (03 §5): one `<path>` per Strand in Finished View, grouped by Layer, with ids `strand-N` / `pivot-x-y` and `HitRegion` data used for pointer hit-testing. The Design is held in a Store; a derivation chain Design → Scaffold → `KnotBuilder::step()` → Knot → `LayoutBuilder::step()` → Scene → DisplayList runs in a cooperative scheduler that yields between frames and debounces Style edits at 50 ms. Grid editing is a small reducer (Idle / Hover / Dragging / Marquee) whose outputs are commands on the Design; one tap, one drag or one symmetric write is one undo entry.

Lifecycle goes through `knotwork_platform::Platform` only: New, Open, Save, Save As, Download, autosave every 30 s to a recovery slot, Recover on start, Recent. The Export dialog is Purpose → Profile → Material → settings → validation panel; Print is PDF-first via `Printer::print_pdf`; Share shows the Compact code, URL and QR with a privacy note. A virtual Pivot cursor, Fluent live-region messages and Okabe–Ito default colours give keyboard and screen-reader parity. Studio offers reviewed languages only (§9.5).

### Main window (≥ 1280 px)

```
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ File  Edit  View  Design  Help                            coaster.knot ●   [Save ▾]  │
├──────────────────────────────────────────────────────────────────────────────────────┤
│ [Break][Mask][Select][Pan] │ Symmetry [H][V][4][R2][R4] │ View: Finished ▾ │ [−] 100 % [+] [Fit] │ ↶ ↷ │ Export  Print  Share │
├────────────┬──────────────────────────────────────────────────────────┬──────────────┤
│ Design     │     0    10    20    30    40    50    60    70  mm      │ Style        │
│ Grid       │  0 ┼─────────────────────────────────────────────────    │ Width        │
│ cols [ 8]▴▾│    │   ·   ·   ·   ·   ·   ·   ·   ·   ·                 │ [0,3][cell ▾]│
│ rows [ 8]▴▾│ 10 │ ·  ╭──╮╭──╮╭──╮╭──╮╭──╮╭──╮╭──╮╭──╮ ·               │ Gap          │
│ Anchor     │    │   ·╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯·                │ [0,5][×Width▾]│
│ [⌜][⌝][⌞][⌟]│ 20 │ ·  ╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮ ·               │ Curve family │
│ Border     │    │   ·╰╮╭╯╰╮╭╯╰═══╗╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯·   ← Horizontal  │ [Arc-line  ▾]│
│ (•) Closed │ 30 │ ·  ╭╯╰╮╭╯╰╮╭╯  ║╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮ ·     Break    │ Cusp         │
│ ( ) Open   │    │   ·╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯·                │ [Pointed   ▾]│
│ Symmetry   │ 40 │ ·  ╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮ ·               │ Colouring    │
│ [ ] Mirror H│   │   ·╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯╰╮╭╯·                │ [Per Strand▾]│
│ [ ] Mirror V│ 50 │ ·  ╰──╯╰──╯╰──╯╰──╯╰──╯╰──╯╰──╯╰──╯ ·               │ Palette      │
│ [ ] 4-fold │    │   ·   ·   ·   ·   ·   ·   ·   ·   ·                 │ [Okabe–Ito ▾]│
│ [ ] Rot 2  │ 60 │                                                     │ Stroke style │
│ [ ] Rot 4  │    │                                                     │ [Ribbon    ▾]│
│ ──────────│    │                                                     │ Outline [0,2]│
│ Explain ▸  │    │                                                     │ Background ■ │
│ History ▸  │    │                                                     │ Preset [▾][+]│
├────────────┴──────────────────────────────────────────────────────────┴──────────────┤
│ ● 2 Strands │ ✓ Alternating │ 48 Crossings · 26 Regions │ Pivot row 3, col 4 │ 100 % │ mm │ Saved 10:42 │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

### Export dialog (routed modal over the Editor)

```
┌─ Export ─────────────────────────────────────────────────────────────────────────┐
│ Purpose [Cut stencil ▾]   Profile [Silhouette Cameo 4 ▾]   Material [PET 190 µm ▾]│
├────────────────────────────────────┬─────────────────────────────────────────────┤
│ Settings                           │ Preview — Stencil preview View              │
│ Size        [300,0] × [ 80,0] mm   │ ┌─────────────────────────────────────────┐ │
│ Frame margin[ 15,0] mm (min 10)    │ │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│ │
│ Bridge      [  1,5] mm (min 1,5)   │ │░ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ░│ │
│ Pencil offset [0,30] mm  [Calibrate…]│ │░ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ▓▓▓ ░│ │
│ Kerf        [0,10] mm              │ │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│ │
│   ( ) apply to geometry            │ └─────────────────────────────────────────┘ │
│   (•) leave to cutter software     │ [x] highlight Islands  [x] highlight Bridges│
│ Registration [x] crosshair slots   │                                             │
│ Format      (•) SVG  ( ) DXF R13   │                                             │
├────────────────────────────────────┴─────────────────────────────────────────────┤
│ Validation          ● 2 errors · 1 warning                        [Re-validate]  │
│ ✖ Island at 142,3 × 31,0 mm — this piece would fall out      [Add Bridge][Widen Gap]│
│ ✖ Bridge 0,9 mm < 1,5 mm at Crossing 17                [Widen Gap][Scale to ≥ 331 mm]│
│ ⚠ 5 212 paths exceed the Cricut budget of 5 000                [Simplify to 0,05 mm]│
├──────────────────────────────────────────────────────────────────────────────────┤
│ Filename [coaster_cameo4_300mm.svg]              [Cancel]  [Force export…] [Export]│
└──────────────────────────────────────────────────────────────────────────────────┘
```

`[Export]` is disabled while errors remain; `[Force export…]` opens a confirmation listing the errors and writes `forced: true` into the embedded Document (06 §6.12).

## 3. User stories

Acceptance criteria (AC) are testable by the methods in §12. Milestone tags: **M1** unless marked.

### A — Document lifecycle

- **A1 Home and New Document.** Studio starts on Home with no active Document, geometry or autosave target. Home offers New, Open, Recent and visual Template entry. Document ▸ New / Mod+N opens one modal with Create and From Template. Create offers Grid, Free graph, Polar, Lattice, Wrapped and Border with retained parameters and a preview (large previews defer to the editor). AC: Create and Cancel belong to the modal footer; only the body scrolls; adoption occurs only on confirmation, through Save / Don't save / Cancel when replacing modified work. Cancelling leaves Home or the current Document and Undo history intact. Explicit launch inputs retain their own startup behavior.
- **A2 Open.** As Tamás, I open a `.knot` from a native dialog, a drop onto the window, a Recent entry or a double-click. AC: all four arrive as `OpenHint` variants; migration runs via `knotwork-format`; the canvas fits the Design to the viewport.
- **A3 Save honestly.** As Anne on Firefox, the toolbar button reads **Download**, not Save, and the title shows `plait-5x7.knot — downloaded copy` afterwards. AC: label derives from `Capabilities.save_in_place` and the Handle; `SaveOutcome::Downloaded` updates state per 06 §6.1.
- **A4 Autosave and recovery.** As Anne, if the tab dies, Home offers recovery with **Recover / Discard / Keep for later**; the editor application menu also exposes pending recovery. Recovery does not interrupt an explicit launch or creation draft. AC: autosave at 30 s while Modified; title keeps `●`; on web a "Download your file" bar appears after the first autosave of an unsaved Document. No autosave while Home has no Document.
- **A5 Dirty state.** As any user, closing a Modified Document asks Save / Don't save / Cancel. AC: desktop intercepts window close; web uses `beforeunload`; Discard clears the recovery slot.

### B — Grid editing

- **B1 Tap cycles a Break.** As Anne, clicking a Pivot cycles None → Horizontal → Vertical → None. AC: hit radius ≥ 12 px mouse, ≥ 44 px touch; the Knot updates within 100 ms on 20×20; one undo entry.
- **B2 Shift reverses the cycle.** AC: Shift+click goes None → Vertical → Horizontal → None.
- **B3 Drag paints Breaks.** As Tamás, dragging from a Pivot paints a straight run of Breaks along the axis of greater displacement, snapping both ends to Pivot parity. AC: the orientation of every painted Break is perpendicular to the drag axis; a ghost shows the run during the drag; release commits one undo entry.
- **B4 Mask cells.** As Dave, with the Mask tool I paint cells off, erase them back, or flood-fill a Break-bounded area. AC: `set_mask`/`flood_mask` from 01 §5; masked cells draw hatched in Construction sheet View and empty in Finished.
- **B5 Rubber-band select.** As Luca, I drag a marquee with the Select tool to select Pivots, then press H, V or Delete to set them all. AC: one undo entry for the batch.
- **B6 Resize keeps Breaks.** As Tamás, changing cols/rows (steppers, typed, or dragging the canvas edge handle) keeps every Break that still fits. AC: `resize_grid` with the chosen Anchor; Breaks shift by an even number of half-cells.
- **B7 Border Open/Closed.** AC: a two-state control; switching recomputes the Knot and reports the new Strand count.

### C — Indicators

- **C1 Live counts.** As Anne, the status bar shows `2 Strands`, `48 Crossings · 26 Regions` and updates on every edit. AC: `Knot::counts`; < 100 ms after a toggle on 20×20.
- **C2 Validity badge.** AC: green `✓ Alternating`, amber `⚠ Non-alternating` or `○ Open`; never blocks editing (ADR 0002).
- **C3 Explain popover.** As Anne, clicking the badge or Strand count opens Explain: the gcd rule for this Grid, why a Pivot's over/under is forced, what the hovered Break did. AC: content from `Knot::explain`; printable to the construction sheet (08).

### D — Styling and Views

- **D1 Width and Gap with units.** As Ingrid, I type `0,3` with a decimal comma and pick `cell`, `mm`, `in` or `×Width`. AC: locale-aware parse; invalid input keeps the last value and shows the parse error inline; preview updates after 50 ms of quiet.
- **D2 Curve family and Cusp.** AC: Arc-line and Tangent Bézier; Pointed / Round / Ogee / Polygonal; the change is one undo entry.
- **D3 Colouring and palette.** As Anne, I pick Per Strand with Okabe–Ito and every Strand gets a distinct colour-blind-safe colour. AC: `Warning::LowContrast` and `PaletteExhausted` from the DisplayList appear as inline hints.
- **D4 View switcher.** AC: Finished, Skeleton, Construction sheet, X-ray, Stencil preview (M2); keys 1–5; the current View is stored in the Document's View settings.

### E — Symmetry

- **E1 Symmetric edits.** As Réka, with Mirror H on, placing a Break writes the whole orbit. AC: `apply_symmetric`; one undo entry; ghost Pivots show where the copies will land on hover.
- **E2 Global flip offer.** As Réka, after a mirrored write the status bar offers "Mirror turned the weave over — Global flip?" once per session. AC: shown only when `apply_symmetric` returns `reversing == true`; applying sets `global_flip`.
- **E3 Combined groups.** AC: 4-fold, Rot 2 and Rot 4 compose with H/V; mutually exclusive states are disabled with a tooltip.

### F — Templates

- **F1 Browse offline.** As Anne, New Document → From Template searches one catalogue of built-in and enabled Pattern pack Templates with a pack filter. `/templates` remains a direct entry to that tab. Import/Manage opens pack acquisition inside the chooser; installed content belongs to the app and survives cancelling New. Lessons, exercises and corpus move to `/learn`, reachable from Home and the editor.
- **F2 Create from Template.** AC: selection previews the Template before creating an editable `Untitled` copy preserving concrete Style and attribution. A missing, disabled or filtered-out selection cannot be adopted. Guard cancellation retains both the current Document and the creation draft.

### G — Export, print, share

- **G1 Validated stencil export.** As Réka, Export is disabled until the Validation panel is green. AC: errors list, each with location and Fix buttons; changing Material re-validates; `Force export…` requires confirmation.
- **G2 Click an issue to see it.** AC: clicking a Finding pans/zooms the preview to its location and flashes the geometry.
- **G3 Apply a fix.** AC: a Fix button applies the change to the Design or export settings, re-validates, and records one undo entry.
- **G4 Print at 100 %.** As Tamás, Print produces the PDF with the 100 mm scale bar and hands it to the OS. AC: paper, orientation, tiling preview, overlap, crop marks, mirror, transfer preset, construction grey; scale is fixed at 100 % and not editable.
- **G5 Download instead of print.** As Anne, "Download PDF" is a first-class button beside Print. AC: works on Firefox/Safari.
- **G6 Share.** As Anne, Share shows the Compact code, the URL and a QR code, with "Nothing leaves this device unless you send this link." AC: Grid Designs only; non-Grid shows why.

### H — Undo

- **H1 One gesture, one entry.** AC: a tap, a drag run, a marquee batch, a symmetric write, a Style change, a resize are each one entry.
- **H2 History panel.** As Anne, I see a list "Horizontal Break at row 3, col 4" … and click any entry to jump. AC: entries are Fluent-labelled commands; jumping replays from the nearest snapshot.
- **H3 Unlimited within memory.** AC: history is capped by bytes (default 64 MB desktop, 32 MB web — §14.10), not count; oldest entries are compacted into a snapshot.

### I — Accessibility

- **I1 Keyboard-only Break editing.** As a screen-reader pupil, arrows move a Pivot cursor; Space cycles; H/V set; Delete clears. AC: every interior Pivot reachable; focus ring visible at 3:1 contrast.
- **I2 Announcements.** AC: after each edit the live region says, e.g., "row 3, column 4: Horizontal Break; 2 Strands" in the UI language.
- **I3 Palettes and contrast.** AC: Okabe–Ito default; High contrast preset; UI text ≥ 4.5:1; focus and selection ≥ 3:1.
- **I4 Reduced motion and dyslexia preset.** AC: `prefers-reduced-motion` disables hover animation and Strand reveal; dyslexia preset applies sans-serif, off-white background, left alignment, 1.5 line spacing.
- **I5 Keyboard-only UC-05.** AC: Print dialog fully operable by keyboard; the PDF is produced without a pointer.

### J — Internationalisation

- **J1 Language switch.** AC: changes apply without reload and persist in Prefs. Only reviewed languages are offered (§9.5); unavailable stored choices fall back to English.
- **J2 Plurals.** AC: `status-strands` renders "1 Strand" / "2 Strands" and the Hungarian form without a plural suffix.
- **J3 Numbers and units.** AC: decimal separator follows the UI locale; unit suffixes are typed or chosen; mm/in conversion is exact to 0.01 mm.

### K — Pen and touch (M2/M3)

- **K1 Tablet layout.** As Dave on an iPad, panels become drawers and the toolbar moves to the bottom. AC: 44 px targets; pinch zoom; two-finger pan.
- **K2 Palm rejection.** AC: when a pen pointer is active, touch pointers are ignored for editing.

### L — Performance

- **L1 20×20 toggle.** AC: toggle → new paint < 100 ms on a 4 GB Chromebook.
- **L2 200×200 interactive.** AC: pan/zoom at ≥ 30 fps at LOD; toggles complete within 500 ms with the status bar showing progress.
- **L3 No freeze.** AC: no main-thread task > 100 ms during edits; long derivations yield via `step()`.

### M — Privacy and offline

- **M1 No network after load.** AC: Playwright asserts zero requests after the first paint during open/edit/export/share.
- **M2 Works offline.** AC: service worker precache; reload offline; "Update available — reload" on new build.

### N — Learning in Studio

- **N1 Predict.** Hide counts and what-if previews until the learner reveals the answer.
- **N2 Reveal.** AC: reveal colours Strands with the Okabe–Ito palette with an animation that respects reduced motion.

## 4. Information architecture and navigation

### 4.1 Routes

| Route | Chunk | Content | Modal? |
|---|---|---|---|
| `/` | main | Home until a Document is opened or created, then the Studio editor | — |
| `/new` | `wasm_split` | New Document chooser and Source settings | modal |
| `/learn` | `wasm_split` | Lessons, exercises and historical corpus | modal |
| `/templates` | `wasm_split` | Template browser with filters and thumbnails | modal over Editor (*2026-10-27*; was a full page) |
| `/packs` | `wasm_split` | Pattern packs: installed list, import with report, export, Save my work as a pack | modal over Editor (*2026-10-27*; was a full page) |
| `/export` | `wasm_split` | Export dialog (Purpose → Profile → Material → settings → validation) | modal over Editor |
| `/print` | `wasm_split` | Print dialog with tiling preview | modal over Editor |
| `/settings` | `wasm_split` | Preferences: language, units, palette, accessibility, autosave, recent | modal over Editor (*2026-10-27*; was a full page) |
| `/help` | `wasm_split` | First edit, shortcuts, glossary, learning and licences | full page |
| `/worksheet` | `wasm_split` | Worksheet dialog (08 §5.5) over the Editor | modal over Editor |

The routes under `EditorLayout` share one mounted shell. Opening or closing a dialog swaps the Router outlet, preserving the canvas, Document, zoom and undo history.

### 4.2 Panels

| Panel | Side | Contents | Collapse |
|---|---|---|---|
| Design | left | Source kind; Grid cols/rows/Anchor; Border Open/Closed; Symmetry toggles; Random…; Join Strands | tab at < 1280 |
| Style | right | Width, Gap, Curve family, Cusp, Colouring, Palette, Stroke style, outline, background, Preset | tab at < 1280 |
| Inspector | right (tab) | Hovered/selected element facts; Template source note | tab |
| Explain | left (tab) | `Knot::explain` content | tab |
| History | left (tab) | Undo log | tab |
| Validation | inside Export | Findings | — |

Panels are inline, resizable (drag handle, 240–420 px), and remember width in Prefs. ~~Dialogs are modal only when they gate an irreversible action (Export, Print, Save prompts, Recovery). Everything else is inline or a popover (Explain, Share, zoom menu).~~ *Superseded (2026-10-27):* **the Editor is the one page.** Everything reached from it — Templates, Packs, Export, Print, Settings, the Worksheet, Share, Random, Import, the Save and Recovery prompts — is a dialog over it, routed when it has a URL, and the editor behind keeps its Design, zoom, undo history, panel state and DOM (§4.1 note). Transient information stays inline or in a popover (Explain, View options, zoom menu). Help, for reading, is the one full page.

### 4.3 Breakpoints

| Width | Layout |
|---|---|
| ≥ 1280 | Menu bar, toolbar, both side panels open, status bar |
| 1024–1279 | Side panels become a single tabbed rail per side (one open at a time) |
| 768–1023 (tablet, M2) | Toolbar moves to the bottom; panels are drawers; menu becomes a ☰ sheet; 44 px targets. **Note:** iPad in landscape is ≥ 1024 CSS px and therefore gets the desktop layout **in M1**; M1-20 tests iPad Safari (landscape, touch, pinch-zoom) as a supported configuration. Only portrait, drawer panels, 44 px targets and pen/palm handling are M2 (persona review 2026-10-24: Luca, Dave, Siobhán). |
| < 768 | Unsupported for editing in M1: read-only canvas and a note; Share/Export still work |

Height ≥ 700 px is assumed; below that the status bar merges into the toolbar.

### 4.4 Menus and toolbar

One `MenuModel` (a tree of `MenuItem { id, label_id, shortcut, enabled, checked }`) drives the native menu bar on desktop (`dioxus-desktop` ▸ `muda`) and the rendered menu bar on web. Items dispatch `Action`s, the same enum the toolbar and shortcuts dispatch.

| Menu | Items |
|---|---|
| File | New, Open…, Open Recent ▸, Save / Download, Save As…, Export…, Print…, Share…, Close |
| Edit | Undo, Redo, History, Select All Pivots, Clear Breaks, Clear Masks, Resize Grid…, Global flip, Random…, Join Strands |
| View | Finished, Skeleton, Construction sheet, X-ray, Stencil preview; Zoom In/Out/100 %/Fit; Rulers; Snapping; Panels ▸ |
| Design | Grid, Polar (M2), Free graph (M3), Border (M2); Symmetry ▸ Mirror H, Mirror V, 4-fold, Rot 2, Rot 4; Border Open / Closed |
| Help | Shortcuts, Manual, Explain, Templates, About |

Toolbar (left to right): tool group (Break, Mask, Select, Pan), Symmetry toggles, View switcher, zoom controls, Undo/Redo, Save/Download, Export, Print, Share. Every toolbar button has a visible label at ≥ 1280 px and an icon-only form with tooltip below.

### 4.5 Status bar

Left to right: Strand count (click → Explain), Validity badge (click → Explain), Crossings · Regions, Pivot cursor position (`row r, col c`), zoom, units, save state (`Saved 10:42` / `Modified` / `Autosaved 10:43 — not yet downloaded`), and a transient progress segment during long `step()` runs. The bar is also the host of the visually hidden `aria-live` region (§8).

### 4.6 Shortcuts

Shortcuts are inactive while focus is in a text input. `Mod` is Cmd on macOS, Ctrl elsewhere.

| Key | Action |
|---|---|
| ← ↑ → ↓ | Move Pivot cursor one Pivot |
| Space / Enter | Cycle Break at cursor (None → Horizontal → Vertical) |
| Shift+Space | Cycle in reverse |
| H / V | Set Horizontal / Vertical at cursor or selection |
| Delete / Backspace / N | Clear Break at cursor or selection |
| B / M / S / P | Break / Mask / Select / Pan tool |
| Esc | Cancel drag or marquee; clear selection; return to Break tool |
| Mod+Z, Mod+Shift+Z (Mod+Y) | Undo / Redo |
| Mod+N / Mod+O / Mod+S / Mod+Shift+S | New / Open / Save or Download / Save As |
| Mod+E / Mod+P / Mod+Shift+L | Export / Print / Share |
| 1 2 3 4 5 | View: Finished / Skeleton / Construction sheet / X-ray / Stencil preview |
| Mod+= / Mod+− / Mod+0 / Mod+1 | Zoom in / out / Fit / 100 % |
| R / G | Toggle rulers / grid overlay |
| F | Global flip |
| Shift+H / Shift+V | Toggle Mirror H / Mirror V symmetry |
| F6 / Shift+F6 | Cycle focus between shell regions |
| ? | Shortcuts help |
| Space (held) + drag | Temporary Pan |

## 5. Interaction specifications

### 5.1 Canvas coordinates, zoom and pan

Three frames are in play. **List mm**: the DisplayList's frame (`list = scene − bounds.min`, +y down, 03 §4.2). **Grid doubled integers**: Pivots, Dots and cells of a Grid Source (00 §4); `Scene.construction` supplies the cell size in mm and the origin of doubled coordinate (0,0) in list mm, so `mm = origin + (x, y) · cell / 2`. **Screen CSS px**: pointer events.

The `<svg>` element has `viewBox = "vx vy vw vh"` in list mm and CSS size equal to the canvas container. Pan and zoom change *only* the `viewBox` attribute; path `d` strings are never rewritten by navigation. `Viewport { centre_mm: Vec2, zoom: f64 }` with `zoom = 1.0` meaning 1 mm = 96/25.4 CSS px (true size on a nominal 96 dpi screen; the status bar shows "100 %"). Range **10 %–800 %**; button steps 10, 25, 50, 75, 100, 150, 200, 400, 800; Mod+wheel and pinch are continuous and zoom about the pointer; `Fit` chooses the largest zoom ≤ 800 % that shows `bounds` plus a 10 mm margin. Pan by middle-drag, Space-held drag, the Pan tool, two-finger touch or scrollbars; the centre is clamped so at least a quarter of `bounds` remains visible.

*Implementation note (2026-10-27): wheel momentum across a closing dialog.* A trackpad keeps sending `wheel` events after the fingers lift; the browser latches them to the element the gesture began on until that element leaves the DOM, then hit-tests again. Scrolling a dialog and closing it while the momentum ran put the tail of the gesture on the canvas, which panned (the sole `onwheel` in the app). `ui::canvas::WHEEL_GUARD_JS`, installed once by `App`: a passive capture listener on `document` groups `wheel` events closer than 200 ms into one train, and a train that began inside `[role=dialog]`, `[role=menu]` or a popover — or while any `aria-modal` dialog was open — stops propagating once its target is outside one, so Dioxus's root listener never sees that tail; the default action is never prevented, so native scrolling is untouched. `tests/e2e/free_graph.ts` reproduces it with CDP wheel events (it fails without the guard).

Pointer → mm: `mm = vx + (px − rect.left) · vw / rect.width` (and likewise y), where `rect` comes from the canvas element's `onmounted` handle (`get_client_rect`, async on desktop) and is refreshed through a `ResizeObserver` installed by one `document::eval` at mount. The rect is cached per frame; a stale rect during a window resize produces at most one mis-hit, which the reducer tolerates because taps commit on `pointerup` with a fresh rect.

**Rulers** are two separate thin `<svg>` strips (top, left) in mm: major ticks every 10 mm with labels, minor ticks every 1 mm at ≥ 200 %, every 5 mm at ≥ 50 %, none below. In inch units the minor tick is ⅛ in and labels are inches. A pointer marker tracks the cursor; the Pivot cursor is shown as a second marker when the canvas has keyboard focus. Rulers re-render only on viewport change.

**Snapping** in M1 means Pivot/cell snapping for the Grid tools (§5.2); guides, dimensions and the measure tool are M2 (FR-33) and attach to the same mm frame.

### 5.2 Grid editing

**Hit radius.** The nearest Pivot is found arithmetically, not through the DOM: round the pointer's doubled coordinate to the nearest lattice point with `x + y` odd (two candidates; take the nearer). The hit succeeds if the distance in px is ≤ `max(12 px, 0.35 · cell_px)` for mouse, `max(44 px, 0.45 · cell_px)` for touch, `max(20 px, 0.35 · cell_px)` for pen. When `cell_px < 44` on touch, the Voronoi rule applies: every point of the canvas hits its nearest Pivot (no dead zones) so a 5×7 Plait on a phone-sized tablet is still editable. Pivots on the Grid border are not editable (the Border is a two-state control, §5.2 "Border"); Pivots whose two adjacent cells are both Masked are neither drawn nor hittable. A hit on a Pivot adjacent to exactly one Masked cell edits normally.

**Tap-to-cycle.** On `pointerdown` the reducer enters `Pressed`; a `pointerup` within the drag threshold (6 px mouse, 10 px touch/pen) and 700 ms is a tap. The Break cycles **None → Horizontal → Vertical → None**; with Shift held at `pointerup` the order reverses. The command is `SetBreaks(vec![(pivot, before, after)])`, one undo entry. Right-click (or Alt+tap) clears to None directly.

**Drag paint.** When displacement exceeds the threshold the reducer enters `Dragging` and locks the **dominant axis** (`|dx| ≥ |dy|` → X). The run is the set of Pivots on the line through the start Pivot along that axis, from the start to the end Pivot, where the end is the pointer snapped to **Pivot parity**: along X the run is `(x0 + 2k, y0)`, along Y `(x0, y0 + 2k)` — one Pivot per cell, the "snap endpoint to crossing parity" behaviour of celtic-knot-maker (impl-grid-tools §2.10). The painted value is Horizontal for an X drag and Vertical for a Y drag (the Break line runs along the drag), *unless* the start Pivot already held that orientation, in which case the drag erases (paints None) — paint-or-erase is decided by the first Pivot and fixed for the gesture. A dashed ghost shows the run and its Break marks while dragging; nothing is written to the Design until `pointerup`, which commits one `SetBreaks` with every Pivot in the run (expanded to orbits when symmetry is on). Esc during a drag cancels with no command. If the pointer returns within the threshold of the start, the axis unlocks and is re-chosen on the next excursion.

**Mask tool.** `pointerdown` on a cell sets the cell's Mask to the opposite of its current value and the drag paints that same value across every cell entered (paint-or-erase decided by the first cell). Alt+click flood-fills the connected unmasked region bounded by Breaks (`flood_mask(from, bounded_by_breaks: true)`); Shift+Alt+click floods ignoring Breaks. Masked cells draw as hatched squares in Construction sheet View and as empty background in Finished; Breaks inside a Masked area are kept in the Design (01 §5 `set_break` validates the Pivot only) and become active again when unmasked. One drag = one `SetMasks` command.

*Implementation notes (M1, 2026-10-26).* `knotwork-core` implements this rule (01 §6.1 item 6; `GridSource::is_user_pivot` = editable, `is_active_pivot` = changes the Knot): a Pivot next to a Masked cell stays hittable and editable and its Break is stored inactive, and the Explain counts and toggle prediction count only active Breaks. **Known gap:** the app's `Op::set_masks` (`core/ops.rs`) still records and **clears** the Breaks on the sides of newly masked cells (undo restores them), which predates the core change; until it is removed, masking then unmasking within one session loses those Breaks unless undone. `knotwork_core::Anchor` has all **nine** anchors (`Anchor::ALL`, 01 §5 notes), but the Design panel currently offers only three of them (top-left, centre, bottom-right) in a `<select>`; the nine-position picker of "Resize" below is still to be built.

**Rubber-band.** With the Select tool, dragging draws a marquee rectangle in list mm; on release the selection is every interior Pivot (and every cell, for Mask actions) whose centre lies inside. Shift adds, Alt subtracts. With a non-empty selection the keys H, V, Delete and Space apply to all selected Pivots as one `SetBreaks`; X toggles Mask on the selected cells as one `SetMasks`. Esc clears the selection.

**Resize.** Cols and rows are steppers and typed fields in the Design panel (range 1–200; values above 60 show a performance note), plus a drag handle on the Grid's bottom-right corner visible at ≥ 50 % zoom. An **Anchor** picker (nine positions) decides which Breaks stay put; `resize_grid(cols, rows, anchor)` keeps every Break that still fits, shifting by an even number of half-cells so parity is preserved (01 §5). Stepper clicks commit immediately; typed values commit on Enter or blur; a handle drag commits once on release. Each commit is one `ResizeGrid` entry and prunes the selection and Pivot cursor to the new bounds.

**Border.** A two-state control, **Closed** (default) or **Open**, mapped to the Grid Source's border parameter. Switching is one `SetBorder` entry; the status bar announces the new Strand count and Validity (Open borders typically report `Open`).

**Symmetry.** Toggles Mirror H, Mirror V, 4-fold, Rot 2, Rot 4 (Design panel, toolbar, Shift+H / Shift+V). They are editor settings stored in the Document's View settings, not undo entries. While any toggle is on, hovering a Pivot shows **ghost markers** — dashed rings at every other member of `orbits(source, op)` for that Pivot, each with the Break glyph that would be written. Every Break write (tap, drag, selection, keyboard) goes through `Design::apply_symmetric(op, pivot, break)` and the whole orbit is one undo entry. When `apply_symmetric` reports `reversing == true` (the op is orientation-reversing; `symmetry_preserves_weave(op) == false`), the status bar shows a non-modal offer — `symmetry-flip-offer = Mirror turned the weave over — apply Global flip?` with **Flip** and **Not now** — once per Document per op; **Flip** commits `SetGlobalFlip(true)`. Rotations never trigger the offer. Toggle combinations that cannot coexist (e.g. 4-fold with Rot 2) disable the conflicting control with a tooltip.

### 5.3 Hover highlight and what-if preview

Pointer movement is coalesced to one hit-test per animation frame. Over a Strand (the `<path id="strand-N">` receives `pointerenter`; the `HitRegion::Stroke { half_width }` tolerance is realised with `pointer-events: stroke` and a transparent wider twin path only where the ribbon is thinner than 6 px), `hover = Hover::Strand(idx)`: a halo path (the Strand's *visible* centreline — its OverSegments and Gap-trimmed under pieces, one sub-path each, so the halo does not show through the under-gaps, where it read as part of the hidden pass; 3 px wider than the ribbon, butt caps, 40 % opacity of the Strand colour; *changed 2026-10-28* from the whole centreline) is inserted beneath the Strand group, the Inspector shows its crossing count, pass count, closed/open and length in cells and mm, and the live region stays silent (hover is not announced). Over a Pivot, `hover = Hover::Pivot(p)`: a ring marker, status bar `Pivot row 3, col 4 · Horizontal Break`, and after 500 ms a tooltip `Horizontal Break — click to cycle`.

**What-if preview** (M1 behind pref `editor.what_if`, default on, open question 3): as soon as the pointer hovers a Pivot with the Break tool (no delay — *changed in M1, 2026-10-26:* the draft waited 150 ms; the implementation predicts on the hover itself) the app calls `Design::toggle_break(&knot, pivot, next)` for the next value in the cycle and shows the result in the tooltip (`→ 3 Strands`) while tinting the affected Strands with a 25 % lighter fill (*implementation:* a dashed halo along each affected Strand's visible centreline, like the hover halo, its dashes 0.6 Width long in mm so they stay put while zooming). `ToggleEffect` is ≤ 1 ms on 20×20 (01 §5). Above **3 600 Pivots** (≈ 43×43) the preview is shown only when the Knot is closed, Alternating and Flip-free *and* the prediction is `exact`; with a symmetry toggle on, the whole orbit is applied to a copy and re-woven, only on the fast path (§6.2). The preview never mutates the Design and is dropped on `pointerleave` or any input. A lesson that hides answers also suppresses the preview.

### 5.4 Selection

`Selection { pivots: BTreeSet<Pivot>, cells: BTreeSet<Cell>, strands: BTreeSet<StrandIdx> }`. The Select tool's click on a Strand selects it (M1: Inspector facts, Explain focus; M2: per-Strand Style overrides, FR-37); Shift+click toggles membership. Selected Pivots draw filled rings; selected Strands draw a dashed outline along both ribbon edges. Selection is not an undo entry; it survives undo/redo and is pruned on resize or Source change. Mod+A selects all interior Pivots when the canvas has focus.

### 5.5 Keyboard model

The canvas wrapper is `div[role="application"][tabindex="0"]`; while it has focus the shortcut table (§4.6) is active. A **Pivot cursor** — a virtual focus, drawn as a thick ring — starts at the first interior Pivot (doubled `(2,1)`) or, when the Document was opened, at the Pivot nearest the viewport centre. The ring follows the `:focus-visible` convention (*changed 2026-10-28*): it appears when the keyboard moves or edits the cursor and stays until the pointer is pressed on the canvas or focus leaves; a click into the canvas focuses it without a ring.

Pivots form a brick lattice: rows alternate between Pivots at `(odd x, even y)` and `(even x, odd y)`, so orthogonal neighbours one unit away are Dots, not Pivots. Movement rules:

- **Left/Right** move to the previous/next Pivot in the same row (`x ∓ 2`) and set the cursor's *goal column* to the new `x`.
- **Up/Down** move to row `y ∓ 1`; the two candidates `(x − 1, y ∓ 1)` and `(x + 1, y ∓ 1)` are resolved by the one nearer the goal column, ties going right. The goal column is unchanged, so repeated Down zigzags but stays in the same visual column, the way a text editor remembers its column through short lines.
- **Home/End**: first/last Pivot in the row. **PageUp/PageDown**: ±5 rows. **Mod+Home**: first interior Pivot.
- The viewport scrolls to keep the cursor visible with a 2-cell margin.

At the cursor, **Space/Enter** cycle (Shift reverses), **H/V** set, **Delete/Backspace/N** clear, **X** toggles the Mask of the cell after the Pivot (right of a vertical-edge Pivot, below a horizontal-edge one; Shift+X the cell before). Every one of these goes through the same commands as the pointer and produces the same announcement (§8). When a selection exists the keys act on the selection and the cursor is unchanged. Tab leaves the canvas to the toolbar; F6 cycles menu bar → toolbar → Design panel → canvas → Style panel → status bar.

### 5.6 Undo semantics

The history is a log of `Command` values applied to the `Document`, each carrying its inverse data:

```
SetBreaks(Vec<(Pivot, before: Break, after: Break)>)
SetMasks(Vec<(Cell, before: bool, after: bool)>)
ResizeGrid { before: (cols, rows), after: (cols, rows), anchor, dropped: Vec<(Pivot, Break)> }
SetBorder { before, after }
SetGlobalFlip { before, after }
SetStyle { field: StyleField, before: Value, after: Value }
SetFabrication { field, before, after }        // export/print settings stored in the Document
ApplyFix { finding: FindingCode, inner: Vec<Command> }
JoinStrands { edits: Vec<(Pivot, before, after)> }
Random { before: Design, after: Design, seed }
LoadDesign { before: Document }                // Template / Open; resets the log instead
```

Rules: one gesture is one entry (tap, drag run, marquee batch, symmetric orbit write, stepper click, slider release, Fix). Consecutive `SetStyle` on the same field within 1 s coalesce so a slider drag is one entry. Zoom, pan, tool, symmetry toggles, panel state, View choice and selection are not entries. The Document is dirty when `history.index != saved_index`. History is capped by **bytes (default 64 MB desktop, 32 MB web; §14.10)**, not count: when exceeded, the **oldest entries are dropped** (counted in `History.folded`, which the History panel shows as a marker; if the saved state is dropped the Document stays dirty until saved). Jumping to an entry in the History panel **replays undo/redo** one entry at a time from the current index. *Changed in M1 (2026-10-26):* the draft folded dropped entries into a snapshot `Document` and kept a snapshot every 50 entries; every command carries its inverse (§6.3), so neither is needed — a jump costs one `apply` per entry crossed. Labels come from Fluent (`history-set-break = { $kind } Break at row { $row }, column { $col }`, `history-paint-breaks = { $n } Breaks painted`, …).

### 5.7 Style panel

Fields: Width (`QuantityInput`, units cell / mm / in / stitch), Gap (×Width / mm / in / stitch), Curve family (Auto, Tangent Bézier, Arc-line, Arcs (biarc)), **Turn offset** (*2026-10-28*; the Tangent Bézier and Biarc families' `meta_offset`, 02 §6.2: an Auto tick and a slider 0.05–0.45 of the edge, shown at Auto's own value — ¼ or 0.29 — while ticked; hidden for Arc-line; a change under the Auto family materialises Tangent Bézier; `StyleEdit::MetaOffset`, one undo entry "Turn offset 0.3"), **Crossing slide** (*2026-10-28*; `Style.slide`, 02 §6.1: a slider 0.2–0.8 of the cell edge with a tick at ½ on a Grid — where each crossing sits along its cell edge from the even-parity Dot, the motif control that gives a 2×2 the carved Solomon's-knot proportion — and 0.05–0.95 along the edge on a Free graph; hidden for the other Sources; `StyleEdit::Slide`, one undo entry "Crossing slide 0.3"; the `GapOverlap` hint's limit shrinks with it), Cusp (Pointed, Round, Ogee, Polygonal), Colouring (Single, Per Strand, Per Braid, Region, Custom), Palette (Okabe–Ito, Tol Bright, High contrast, Greys, Custom), Stroke style (Ribbon / Double line / Stacked / Centreline with their sub-fields), outline width, background, and a Preset row (load, save as, reset). `QuantityInput` parses with the UI locale — `0,3`, `0.3`, `3/10`, `0,3 cell`, `2 mm`, `¼ in` — shows the parse error inline without changing the value, and accepts a unit suffix typed into the number field. Edits preview live after **50 ms** of quiet (the Scene is re-laid-out; the Knot is not retraced) and commit to history on Enter, blur or slider release. DisplayList `warnings` surface as inline hints: `PaletteExhausted` ("12 Strands, 8 colours — colours repeat"), `LowContrast { ratio }` ("Strand 3 on this background is 2.1:1 — below 3:1"), `ModeForced` ("Transparent background forces True draw mode"); of the Scene's warnings the two the Style can fix (02 §6.8; *2026-10-28*), with the numbers to aim for in cells: `GapOverlap` ("Half the Width + Gap + outline = 0.51 cell, more than 0.35 cell … reduce the Gap or the outline so the two stay within 0.13 cell together") and `WallOverlap` ("Ribbons overlap where two Strands pass a Wall (0.5 cell apart). Raise the turn offset above 0.29 or reduce the Width"). Under the Width slider a readout gives the empty space between parallel runs of a Grid, `cell/√2 − Width` (`2·min(t, 1 − t)·cell/√2 − Width` with the crossings slid to `t`) ("0.41 cell between parallel runs"; "Parallel runs touch." at or below zero) — the quantity a user adjusting the Width is usually after. The **Width and shape** fieldset (`ui::art::ArtControls`; 02 §6.15) holds the taper, swell and deformation presets and (*2026-10-28*) **Ring around** — the Ornament ring of 02 §6.15a as presets Off / Fine (half the Width) / Ribbon width / Bold (one and a half), fitted to the drawing; a loaded ring the presets do not name shows as Custom and is kept (`StyleEdit::Ring`, one undo entry "Ring around: Ribbon width"; seven languages).

### 5.8 View switcher

A segmented control in the toolbar plus keys 1–5: Finished, Skeleton, Construction sheet, X-ray, Stencil preview (M2, enabled only when the Document's Purpose is Cut stencil or Laser). A ▾ popover holds the View's options from 03 §4.2 (Skeleton under-gap and width; Construction sheet dots/breaks/bands/cell lines/grey; X-ray hidden style; Stencil preview material/paper colours and highlights). A View change recomputes only `display_list` (the Scene is unchanged), so it is synchronous and instant. The chosen View and options are saved in the Document's View settings but are not undo entries. *Status (2026-10-26):* the app offers the four M1 Views (keys 1–4); Stencil preview arrives with the M2-10 Export dialog (in progress) — `knotwork-render` and `knotwork-fab` already produce it (03 §5 note).

### 5.9 Templates

Templates are bundled `.knot` Documents listed in a JSON index (`id`, `kind`, `cols × rows` or Polar spec, `note`, `source`, `licence: CC0`) and loaded through `asset!` with no network. The `/templates` route renders a filter row (plait, frame, cross, window, rings, trefoil, Solomon's knot, emblem, Allen's elementary knots, historical) and a grid of cards whose thumbnails are produced by `knotwork_render::to_svg` in Finished View at 120 px on first visit and kept in a memory cache. Opening a Template loads it as a new `Untitled` Document (prompting Save/Discard first if the current one is modified), clears history, records `template_id` in the Document's meta and shows the source note in the Inspector. *As built (2026-10-27):* a `Large` dialog over the Editor (`ui::templates::TemplatesDialog`; §4.1 note) — its sections (pack Templates, lessons, exercises, corpus, packs) are in-dialog anchors; **Open** closes it onto the loaded Template; the Save prompt for a modified Document stacks over it; **Random…** closes it and opens the Random dialog.

**Pattern packs.** Open `/packs` from the application menu or manage packs from the New Document chooser. The manager lists the bundled pack and every imported pack with source (Bundled / Imported), name and version, id, Template/lesson/exercise/corpus and preset counts, licence ("no licence" when absent), seal (sealed / not sealed / changed since built — `pack::integrity` of the stored archive) and, for an enabled user pack, what it shadows among the packs loaded before it (`core::packs::shadows_of`, bundled Presets included). Each user pack has **Use this pack** (a switch: a disabled pack is kept and stored but loads nothing — no Templates, lessons, messages, glyphs or presets), **Export .knotpack…** (its own imported bytes; the bundled pack is built sealed by `pack::archive::build`) and **Remove**. **Import pack…** picks one file and shows the report *before* installing (`core::packs::preview_knotpack`: seal, licence, errors and warnings with code, file and pointer, what it would replace, the installed version it replaces); **Install** is enabled only with no error and no seal mismatch. **Save my work as a pack** (`core::pack_maker`) builds a sealed `.knotpack` from the open Design as a Template (its Capsules in its `capsule_library`), its Style as `<pack id>.<slug>` and the calibrated user Materials (`export.user_materials`, ids kept so Documents still find them), exported through the platform. The Style panel lists the loaded packs' Style presets after the bundled ones. Storage stays Prefs (`packs.user`, base64, `enabled: false` when off), at most 1 MiB per pack: the web Prefs are `localStorage` (≈ 5 MB per origin for the whole app), so larger packs work for the session and are not kept; an IndexedDB store in `knotwork-platform` would lift that limit and is not done. No network is involved at any step (ADR 0007). Not yet: the version policy (05 §6.5) when the app opens a Document whose Material or Profile snapshot differs from the installed one; folder import; Capsules shared by id across packs.

### 5.10 Export dialog flow

1. **Open** (Mod+E or the Export menu): route `/export` over the Editor; the previous Purpose/Profile/Material are preselected from the Document's Fabrication settings, else from Prefs.
2. **Purpose** list is filtered by compiled features (`pdf`, `dxf`, `mesh`); **Profile** list by Purpose; **Material** list by Profile compatibility gates from `knotwork-fab`; incompatible choices are shown disabled with the gate's reason.
3. **Settings** are generated from the Purpose's settings schema published by `knotwork-fab` (size as width × height or cell size; margin; Bridge; Pencil offset with **Calibrate…** wizard entry; Kerf apply/leave; registration; format), so the app has no per-Purpose form code. Each field is a `QuantityInput` or toggle bound to the Document's Fabrication settings through `SetFabrication` commands.
4. **Validation** runs `knotwork_fab::validate` incrementally after 150 ms of quiet on any change and shows a header (`● 2 errors · 1 warning` red, `✓ No issues` green), then one row per Finding: severity, message, location, Fix buttons. Clicking a row pans and zooms the preview (Stencil preview View for stencil Purposes, Finished otherwise) to the Finding's `x_mm, y_mm` and flashes the geometry three times (once with reduced motion).
5. **Fix** applies the offered change (`ApplyFix` command, one undo entry, visible later in History) and re-validates.
6. **Export** is enabled only with zero errors; it calls `knotwork_fab::emit` then `DocumentStore::export(name, mime, bytes)` with the filename from the template defaults (06 §4.2) and reports the `ExportOutcome` as a toast (`Saved to ~/Designs/coaster.svg`, `Downloaded coaster.svg`, or nothing on Cancelled). **Force export…** opens a confirmation listing every error; confirming exports with `forced: true` in the embedded Document and the report. **Copy SVG** appears when `Capabilities.clipboard_svg` (labelled "Copy SVG code" when only text is possible).

### 5.11 Print dialog

Route `/print`. Fields: paper (A4, A3, Letter, Legal, Tabloid, custom mm), orientation, **scale: "100 % (actual size)"** shown as a locked field with the note "Knotwork Studio never rescales a print; choose a paper size or tiling instead" (UC-05), tiling (auto when the Design plus margins exceeds the paper; shows a page map `2 × 3 pages` with numbered tiles and the overlap band), overlap (default 10 mm), crop marks (on), registration marks on tiles (on), scale bar (on by default, 100 mm per page), mirror for transfer, transfer preset (none / 0.25 / 0.35 / 0.5 mm lines, edges-only, centreline-only, stop-cut ticks), construction lines (off / grey K 15–25 % / non-photo blue). The preview shows the first page at true aspect with the scale bar. **Print** builds the PDF through `knotwork-fab` and calls `Printer::print_pdf`; **Download PDF** calls `DocumentStore::export`. The banner `print-at-100 = Print at 100 % / Actual size — do not "fit to page". The bar on the page must measure 100 mm.` is always visible. When `Capabilities.print_pdf_inline == false` (Safari) the PDF opens in a new tab and the dialog explains.

### 5.12 Share

A popover from the toolbar: the Compact code in monospace with **Copy**, the URL with **Copy**, a QR code (`knotwork_platform::qr_svg`), a **Share…** button when `Capabilities.share_sheet`, and the note `share-privacy = Nothing leaves this device unless you send this link yourself. The code describes only the Grid size, Breaks and Masks.` For non-Grid Designs it shows `share-grid-only = Compact codes exist for Grid Designs only — share the .knot file instead.` A **Paste a code** field accepts a code or a celtic-knot-maker URL (via `knotwork-format` importers) and opens it as a new Document.

### 5.13 Lifecycle UI

The app owns the 06 §6.1 state machine. The primary button is labelled **Save** when the current Handle `can_save_in_place()`, **Download** when `Capabilities.save_in_place == false` or the Handle cannot be written, and **Save As…** is always in the menu. Title: `{name}{" ●" if modified} — Knotwork Studio`; after a `Downloaded` outcome `{name} — downloaded copy ●`. Autosave status appears in the status bar only (`Autosaved 10:43 — not yet downloaded` on web for a never-saved Document, alongside the persistent "Download your file" bar). On start, `list_recoverable()` drives one Recovery dialog per slot (Recover / Discard / Keep for later). Recent entries fill Document ▸ Open Recent with greyed entries for missing files. Drag-over shows a full-canvas drop target; drops route to `OpenHint::Dropped` and follow 06 §6.5 acceptance. New/Open/Template/Close on a modified Document prompt Save / Don't save / Cancel. Every platform `Error` except `Cancelled` becomes a toast with a Fluent message and, where useful, an action (`PermissionDenied` → "Choose where to save…"; `Quota` → "Download your file now").

### 5.14 Settings

`/settings`: language (reviewed choices only, §9.5), units (mm / in) and decimal separator (follow language / comma / point), default palette, high-contrast theme, reduced motion (follow system / on / off), dyslexia preset, UI scale 100–200 %, autosave interval (0 disables), keep Recent list, share base URL (desktop only), default new Grid (cols, rows, Border), what-if preview, show rulers, and **Reset to defaults**. Each is a `Prefs` key written immediately; none is in the Document. *As built (2026-10-27):* a dialog over the Editor (`ui::settings::SettingsDialog` in the shared `Modal` frame; §4.1 note) — ×, Esc, **Close** or the back button return to `/`; the editor behind it shows each change at once.

### 5.15 Random dialog (M1-21; FR-06)

Opened from **Document ▸ Random…**. Fields map one-to-one to `RandomSpec` (01 §4): grid size (defaults to the current Grid), density slider 0–100 % (default 30), wall length 1–3, symmetry (None / Mirror H / Mirror V / Four-fold / Rot 2 / Rot 4 — the current symmetry toggles pre-selected), filters (tails, sinks, ladders — on by default; advanced disclosure), "Single Strand" toggle (runs `join_strands` after generation and reports if it failed), "Use current Masks" toggle, and a **seed** field (random by default; shown in full, copyable, re-enterable). "Generate" replaces the Design as one undo command whose history label includes the seed ("Random 12×8, seed 42"). A "Shuffle" button re-rolls the seed; the Enter key regenerates. The dialog never blocks: generation runs through the scheduler like any Design edit. Determinism note shown in help text: the same seed and app version reproduce the same Design (ADR 0006).

## 6. State model

### 6.1 Shape

```rust
#[derive(Clone, Copy)]
struct Ctl {                                   // provided as context at the root; every route shares it
    session: Signal<Session>,                  // ONE signal for the whole editor model (below)
    derived: Signal<Derived>,                  // Knot → Scene → lists and the scheduler stage
    job: Signal<u64>, job_target: Signal<(u64, u64, ViewChoice)>,   // the running slow-path job (newer supersedes older)
    collecting: Signal<bool>,                  // freeing superseded Scenes/lists a slice at a time
    canvas_origin: Signal<P2>, drawn_lod: CopyValue<Lod>,
}

struct Session {                               // plain Rust, no Dioxus types: unit-testable
    doc: DocState,                             // the Document and its revision counters
    history: History,                          // command log, index, saved_index, byte cap
    editor: EditorState,                       // tool, reducer, selection, hover, cursor, symmetry, viewport, what-if, prefs
    ui: UiState,                               // panels, modal route, announcements, notice, doc requests
    seed: u64,                                 // Join's orbit search (deterministic per session)
}
// lifecycle (06 §6.1 state, Handle, slot, autosave), dialogs and toasts: a second context `DocCtl { life: Signal<Lifecycle>, ui: Signal<DocUi>, … }` owned by `DocHost`, which wraps the Router; the Platform is held there.

struct DocState { document: Document, design_rev: u64, style_rev: u64 }   // M1: View and Fabrication changes are not revisioned; the chosen View lives in EditorState

struct Derived {
    knot: Option<Rc<Knot>>,      knot_for: u64,       // design_rev it was built from
    scene: Option<Rc<Scene>>,    scene_for: (u64, u64),
    lists: Option<Rc<Lists>>, lists_for: (u64, u64, ViewChoice), // main (+ Skeleton, construction overlay), chunked (§7.1)
    slots: ColourSlots,                               // palette slot per Strand, kept by strand_identity_match
    stage: Stage, error: Option<String>, empty: bool, timings: Timings, /* + generation, trash */
}
enum Stage { Idle, Weaving { done: usize, total: usize }, LayingOut { done: usize, total: usize }, Listing { done: usize, total: usize } }

struct EditorState {
    tool: Tool,                                  // Break | Mask | Select | Pan
    grid_tool: GridTool,                         // reducer state (6.4)
    selection: Selection, hover: Hover, cursor: PivotCursor { pivot: Pivot, goal_x: i32 },
    symmetry: BTreeSet<SymmetryOp>, flip_offered: BTreeSet<SymmetryOp>,
    view: ViewChoice, viewport: Viewport, dragging: bool, what_if: Option<WhatIf>, prefs: Prefs, /* + ghosts, marquee, resize_anchor, … */
}
```

*Changed in M1 (2026-10-26):* the draft had three `Store`s (`DocState`, `EditorState`, `UiState`) and separate `History`/`Lifecycle` signals. The implementation keeps **one `Signal<Session>`** whose methods (`Session::act`, `pointer`, `key`) are the whole command surface and depend on nothing in Dioxus, so the reducer, undo and announcements are tested without a `VirtualDom`. Components subscribe through **`use_memo` selectors** (`use_memo(move || ctl.session.read().editor.viewport)`), which re-render only when the selected value changes — the per-field reactivity the Stores were for, without a `Store` derive on any type. The Document is still opaque behind revision counters (Dioxus Stores cannot lens through `knotwork-core` types, research §1); panels that need a field read it through a memo keyed on the relevant revision.

### 6.2 Derivation graph

```
design_rev ─▶ scaffold() ─▶ KnotBuilder::step()* ─▶ Knot ─▶ strand_identity_match ─┐
style_rev ───────────────────────────────────────────────▶ LayoutBuilder::step()* ◀─┘ ─▶ Scene ─▶ pin_bounds ─┐
view (EditorState) ────────────────────────────────────────────────────────▶ DisplayListBuilder::step()* ◀────┘ ─▶ Lists ─▶ chunks ─▶ RSX
```

Scheduling rules:

- An edit bumps the narrowest revision. Design edits restart from `scaffold()`; Style edits from `LayoutBuilder`; View edits rebuild only the lists (`Lists`: the chosen View, the Skeleton list for halos and the Skeleton LOD, and the construction overlay of §7.4), synchronously on the fast path — except across the True-geometry line (*changed 2026-10-28*): the X-ray and the Construction sheet force True geometry (03 §6.1), and the editor lays out a **True Scene** for them (`LayoutOptions::mode = Some(True)`; `DeriveJob::scene_mode`) rather than drawing a Painted Scene in True mode, whose under pieces would be butt-capped strokes of the centreline and whose hidden passes strokes too. The Scene's key is `(design_rev, style_rev, forces_true)`; a View change that crosses it restarts from `LayoutBuilder` with the Knot reused (the slow path on big Grids), one that stays on its side re-lists.
- **Fast path**: if the Grid has ≤ **900 Pivots** (`FAST_PATH_PIVOTS`; 20×20 has 760, 21×21 840) the whole chain runs synchronously inside the event handler, so the status bar and canvas update in the same frame — this is how the 20×20 < 100 ms budget is met. *Changed in M1 (2026-10-26):* the draft said "≤ 900 cells (30×30, ≈ 1 740 Pivots)"; the implementation counts Pivots (`2·c·r − c − r`), so the synchronous threshold is ≈ 21×21 (open question 9).
- **Slow path**: otherwise the chain runs in a `spawn`ed task that calls `step(budget)` on `KnotBuilder`, `LayoutBuilder` and `DisplayListBuilder` until ~8 ms (`SLICE_MS`) have elapsed, then **yields to the event loop**: on the web through a `MessageChannel` message (one channel per session; each yield posts a message and resumes when it arrives), on desktop one executor turn. *Changed in M1:* the draft yielded with `TimeoutFuture(0)`, which browsers clamp to ≥ 4 ms once nested — about 50 idle gaps per 200×200 toggle. Progress is written to `Stage` for the status bar. A newer revision cancels the task at its next yield. The previous lists stay visible with an "updating" tint. Superseded Scenes and lists are freed by a separate task in 4 ms slices (`TRASH_SLICE_MS`), never inside an event handler.
- **Skeleton first**: when the canvas is drawing the Skeleton LOD (§7.2, e.g. a 200×200 Grid at the fit zoom), the slow path builds the Skeleton and construction-overlay lists **first** and publishes them at once — status bar, announcement and canvas included — then builds the full-detail list in the background; the canvas stays at the Skeleton LOD until it arrives (`Lists::complete == false` meanwhile). The final DOM is identical to building everything first (`tests/canvas_incremental.rs`).
- **Debounce**: Style edits wait 50 ms of quiet; export settings 150 ms. Hover what-if is **not** debounced (§5.3). Design edits are never debounced.
- **Memoisation**: lists are split into content-keyed, memoised chunks (§7.1); an unchanged chunk keeps its `Rc` and is not re-rendered, so a toggle re-renders only the chunks whose items changed. The editor's Scene bounds are **pinned** to the Grid's cell rectangle (`derive::pin_bounds`) so an edit near the border does not shift the list origin and with it every `d` string.
- During a drag, the LOD is forced one level down (§7) and restored on release.

### 6.3 Undo log

```rust
struct History { entries: Vec<Entry>, index: usize, saved_index: Option<usize>, bytes: usize, cap: usize, folded: usize }
struct Entry { op: Op, label: Msg /* Fluent id + args */, coalesce: Option<&'static str>, at_ms: f64 }
impl Op { fn apply(&self, doc: &mut DocState) -> Result<(), CoreError>; fn invert(&self) -> Op; fn approx_bytes(&self) -> usize }
```

`dispatch(op)`: apply → push (truncating redo tail) → bump revision(s) → maybe coalesce (same `coalesce` key within `COALESCE_MS` = 1 000 ms) → enforce cap by dropping the oldest entries (`folded += n`). `undo`: apply `log[index-1].invert()`, `index -= 1`; `redo` re-applies `log[index]`. `jump(i)`: undo or redo one entry at a time until `index == i`. All mutations of the Document go through `dispatch`; nothing else holds `&mut Document`. *M1 command set (`core/ops.rs`):* `SetBreaks(Vec<BreakEdit>)`, `SetMasks { cells, breaks }`, `Resize { anchor, before: GridSource, after: GridSource }` (whole Grids, so dropped Breaks and Masks return exactly on undo), `SetBorder`, `SetGlobalFlip`, `SetStyle { before: Style, after: Style }`, `ReplaceDesign { before, after }` (Random); Join is a `SetBreaks`; Templates and Open start a fresh `Session` (empty log) instead of pushing `LoadDesign`; `SetFabrication` and `ApplyFix` arrive with M2-10.

### 6.4 Grid tool reducer

```
state GridTool =
  | Idle
  | Hover    { pivot }
  | Pressed  { pivot, down_px, t0, pointer }                     // tap candidate
  | Dragging { axis: X|Y, start: Pivot, end: Pivot, value: Break, painted: Vec<Pivot> }
  | Marquee  { from_mm, to_mm, add: bool, subtract: bool }

input = Move(px, mods) | Down(px, button, mods, pointer) | Up(px, mods) | Leave | Cancel | Key(k, mods)
effect = SetHover(Option<Pivot>) | Ghost(Vec<(Pivot, Break)>) | MarqueeRect(Option<Rect>)
       | Commit(Command) | Announce(FluentId, Args) | WhatIf(Option<Pivot>)

reduce(state, input, ctx) -> (state, [effect]):
  (Idle | Hover, Move(px))            → p = hit_pivot(px, ctx); (if p: Hover{p} else Idle, [SetHover(p), WhatIf(p)])
  (Hover{p}, Down(px, Primary, mods)) → (Pressed{p, px, now, pointer}, [WhatIf(None)])
  (Hover{p}, Down(_, Secondary, _))   → (Hover{p}, [Commit(set_breaks(ctx, [p], None))])
  (Pressed{p,..}, Up(_, mods))        → next = cycle(ctx.break_at(p), reverse: mods.shift)
                                        (Hover{p}, [Commit(set_breaks(ctx, [p], next)), Announce(a11y_pivot(p, next, ctx))])
  (Pressed{p, down,..}, Move(px))     → if dist(px, down) > threshold(pointer):
                                          axis = if |dx| ≥ |dy| then X else Y
                                          value = if ctx.break_at(p) == orient(axis) then None else orient(axis)
                                          (Dragging{axis, p, p, value, [p]}, [Ghost(run(p, p, value))])
                                        else unchanged
  (Dragging{..}, Move(px))            → end = snap_parity(hit_lattice(px), axis, start)
                                        if dist(px, down) ≤ threshold: back to Pressed (axis unlocks)
                                        painted = pivots_between(start, end, axis)
                                        (Dragging{.. end, painted}, [Ghost(painted × value)])
  (Dragging{painted, value,..}, Up)   → (Hover{end}, [Ghost([]), Commit(set_breaks(ctx, painted, value)),
                                                     Announce(a11y_painted(painted.len(), value, ctx))])
  (Idle|Hover, Down(px, Primary, _)) when ctx.tool == Select
                                      → (Marquee{px→mm, px→mm, mods.shift, mods.alt}, [MarqueeRect(..)])
  (Marquee{..}, Move(px))             → (Marquee{.. to_mm}, [MarqueeRect(rect)])
  (Marquee{..}, Up)                   → (Idle, [MarqueeRect(None), SelectPivots(rect, add, subtract)])
  (any, Cancel | Leave)               → (Idle, [Ghost([]), MarqueeRect(None), SetHover(None), WhatIf(None)])

set_breaks(ctx, pivots, value) = if ctx.symmetry.is_empty() then SetBreaks(pivots × value)
                                 else SetBreaks(⋃ orbit(p) for p in pivots × value)   // via apply_symmetric; reversing → offer flag
```

The Mask tool reuses `Pressed`/`Dragging` with cells instead of Pivots and no axis lock. The keyboard cursor is a separate tiny reducer (`Move(dir) | Act(key)`) that emits the same `Commit` and `Announce` effects, so pointer and keyboard are provably the same commands.

### 6.5 Error states

| Source | Handling |
|---|---|
| `Design::scaffold` returns `Err` (e.g. Capsule port mismatch, M3) | `Derived.error` set; canvas keeps the last good DisplayList dimmed; banner with the message and an **Undo** action |
| `knotwork_render::Error::EmptyScene` | Empty canvas with `canvas-empty = Nothing to draw yet` |
| `knotwork_render::Error::MissingRole` / `ViewNotApplicable` | View switcher falls back to Finished and shows a hint |
| Platform `Error::Cancelled` | silent |
| Platform `PermissionDenied`, `NotFound`, `Io`, `Quota`, `Unsupported` | toast with Fluent message; `Unsupported` also hides the feature for the session |
| Scheduler cancellation | not an error; the next revision supersedes |
| Panic in a crate call | `console_error_panic_hook` on web / logged on desktop; the app offers Recover from the last autosave slot on next start |

## 7. Rendering strategy

ADR 0005 fixes SVG in the DOM; this section fixes how the `DisplayList` (03 §4.2) becomes RSX and how the budgets are met.

### 7.1 DisplayList → RSX

```
<svg viewBox="vx vy vw vh" role="img" aria-labelledby="canvas-summary">
  <rect class="bg"/>                                  // DisplayList.background, if any
  <g data-layer="regions" pointer-events="none">…</g> // one <g> per LayerInfo, in list order, hidden when !visible
  <g data-layer="strands">
    <g id="strand-0" data-strand="0" class="strand">   // items sharing `group` are wrapped once
      <path key="strand-0/body" d=… fill=… />          // items in DisplayList order; the app never re-sorts
      <path key="strand-0/over/17" d=… />
      …
    </g>
    …
  </g>
  <g data-layer="construction" pointer-events="none">…</g>
  <g data-layer="marks" pointer-events="none">…</g>
  <g data-layer="overlay">…</g>                        // app-owned: hover halo, ghosts, Pivot cursor, selection, marquee
</svg>
```

The `DisplayList.items` vector is already sorted by `(layer order, z, id)`, and that order encodes the painted under-gap draw order of 03 §6.1 (ribbon bodies, then background-coloured gap strokes, then over segments). The app emits in list order and never reorders or merges items. `ResolvedPaint` maps 1:1 to `fill`, `fill-rule`, `stroke`, `stroke-width`, `stroke-linecap`, `stroke-linejoin`, `stroke-dasharray`, `opacity`. Colours and widths are attributes, not CSS classes, so Inkscape-style copy of the DOM yields the same picture; the only CSS-driven state is `.is-hover`, `.is-selected`, `.is-ghost`, `.is-dimmed`.

**Stable keys.** *Changed in M1 (2026-10-26; measured in [device measurements](../archive/verification/device-matrix.md#4-historical-performance)):* RSX nodes are keyed by **what they draw**, not by `DisplayItem.id` or `"{group}/{role}/{z}"`. Every item's key is a 64-bit hash of its `d` string and paint; runs of Strand groups (`<g data-layer data-strand>`) are keyed by their content and pass groups by name. Keys by `z` shift on every insertion, and `crossing-N` ids renumber after a removed Crossing, so either would make Dioxus replace every node after the edit; with content keys an item whose `id` was renumbered keeps its node and gets the new `id` patched in place. Strand ids `strand-N` still use the stable Strand order from 02, and `strand_identity_match` (01 §5) remaps the previous Knot's colours onto the new one, so a toggle that splits one Strand into two keeps the surviving Strand's colour and inserts one new group.

**Memoised chunks** (`core/chunks.rs`). Each run of items is split into **chunks of about 8 items** (`CHUNK_TARGET = 8`, at most `CHUNK_MAX = 64`) with **content-defined boundaries** — a chunk ends after an item whose key is ≡ 0 mod 8 — so an edit moves boundaries only around the items it changed. Each chunk is one memoised component whose props are an `Rc<ChunkData>` (owned `id`, `d` and paint of its items), shared between successive lists through a `ChunkCache`: an unchanged chunk gets the same `Rc` and does not re-render. Cache hits are verified item by item, so a hash collision can cost time but never draws stale content; keys only steer Dioxus's diff, and the DOM always equals the list drawn. Chunk sizes 4, 8 and 16 measured the same within noise. Paint attributes come from `knotwork_render::paint_attrs`, the function the SVG writer uses (03 §5 note). For this to pay off the list's origin must not move: the editor pins its Scene's bounds to the Grid's cell rectangle (`derive::pin_bounds`, §6.2; exports lay out their own Scenes), otherwise a Break near the border moves a Cusp, the bounds, the origin shift and every `d`. A 20×20 toggle now touches 150–350 of 2 320 `<path>`s plus ~660 in-place `id` updates.

### 7.2 Culling and level of detail

A bbox index `Vec<Rect>` is computed per item when its `d` is first seen (a scan of the absolute coordinates, ~1 µs per item) and cached beside the string (open question 7 asks 03 to carry `bbox` on `DisplayItem`). On every viewport change the app emits only items whose bbox intersects the viewport padded by 10 %; Strand groups with no visible item are omitted entirely. Rulers, overlay and status bar are untouched by culling.

| LOD | Trigger | What is requested from `display_list` | Hit regions |
|---|---|---|---|
| 0 | zoom ≥ 25 % and ≤ 6 000 visible items | the chosen View unchanged | all |
| 1 | zoom < 25 %, or > 6 000 visible items at LOD 0, or during a drag | the chosen View with outline/edge items dropped (`RibbonEdge`, outline Kerbs, `Cusp`), construction dots off | Strands and Pivots only |
| 2 | zoom < 10 %, or > 6 000 visible items at LOD 1, or during a drag that started below 25 % | Skeleton View, one `<path>` per Strand, no gaps | Strands only |

LOD changes do not touch the Scene; they change the View passed to `display_list` and a filter on roles, so switching is as cheap as a View change. During a Break drag the current LOD drops by one and is restored 100 ms after release, so ghost feedback stays at 60 fps even on 200×200.

*Implementation notes (M1, 2026-10-26).* The bbox index is `DisplayItem.bbox` (03 §4.2), no `d` parsing. Thresholds are as tabled (`LOD_ITEM_BUDGET = 6000`, zoom ≤ 10 % → Skeleton, < 25 % → LOD 1). The Skeleton list is always built alongside the chosen View (it also draws hover halos), which makes **Skeleton-first** derivation possible on the slow path (§6.2): at LOD 2 the Skeleton result is published before the full-detail list exists, and the canvas is held at LOD 2 until `Lists::complete`.

### 7.3 Hit-testing

Pivots, Dots and cells are hit arithmetically from the pointer's mm position (§5.2) — no DOM involvement, and it works identically at every LOD. Strands, Crossings, Regions and Islands are hit through the browser: the `<g id="strand-N">` carries `onpointerenter`/`onpointerleave`/`onpointerdown`; `pointer-events="visiblePainted"` on Strand items; where a `HitRegion::Stroke { half_width }` is wider than the painted stroke (thin Centreline Stroke style) the app adds a transparent twin path with that width and `pointer-events="stroke"`. `knotwork_render::hit_test(list, at, tol_mm)` (03 §5) is used for the keyboard "What is here?" query (Mod+I), for the Export dialog's click-to-locate, and in tests as the oracle for the pointer path.

### 7.4 Rulers and overlays

Rulers are separate `<svg>` strips (§5.1). The construction overlay (G) draws the Construction sheet View's cell lines and Pivot glyphs over any View by requesting a second `display_list` with `View::Construction { dots: false, breaks: true, bands: false, cell_lines: true, grey_k: style.construction.grey_k }` and emitting only its Construction layer; it is memoised on `(design_rev, lod)`. The app-owned overlay group holds the hover halo, drag ghosts, symmetry ghost rings, Pivot cursor ring, selection rings and the marquee; it is tiny and re-renders every frame without cost.

### 7.5 Budgets and measurement

| Case | Budget | Expected DOM |
|---|---|---|
| 20×20 Grid, toggle → status bar + paint | < 100 ms on a 4 GB Chromebook (UC-01) | ≈ 1 700 items (760 Crossings × 2 + bodies) |
| 60×60 Grid, toggle | < 250 ms, fast path | ≈ 14 000 items culled to viewport |
| 200×200 Grid, pan/zoom | ≥ 30 fps at LOD 1–2 | ≤ 6 000 items after culling |
| 200×200 Grid, toggle | < 500 ms with progress in the status bar | slow path, `step()` with yields |
| Style slider drag | preview ≤ 50 ms after quiet | Scene re-laid-out, Knot untouched |
| Initial load (web, cold, school Wi-Fi) | < 5 s to editable on a 4 GB Chromebook | main chunk ≲ 3 MB brotli; routes split |

Measurement: a `perf` feature records stage timings (`scaffold`, `weave`, `lay_out`, `display_list`, `rsx`, `commit`) with `web_sys::Performance` on web and `Instant` on desktop, prints them in the status bar's developer tooltip and emits `performance.mark` entries for DevTools. A Playwright perf test (§12) runs on Chromium with 4× CPU throttling as the Chromebook proxy and fails on budget overrun. ADR 0005's fallback — a canvas renderer behind the same `Scene` — is triggered only if this test cannot be made to pass on real Chromebook hardware in M1.

*Measured (M1, 2026-10-26; [device measurements](../archive/verification/device-matrix.md#4-historical-performance), headless Chromium 137 on an Apple M4 Max, "×4" = 4× CPU throttling as the Chromebook stand-in):* 20×20 toggle → paint median **67–70 ms at ×4** (18 ms at ×1) — pass; longest task < 50 ms after the first toggle. 200×200 toggle → paint median **≈ 1.6 s at ×4 — fails the 500 ms budget**; **334–340 ms at ×1** — passes; Scaffold, weave and layout alone take ≈ 1.1 s at ×4 (an incremental re-layout of the changed Strands is the next lever); the slow path keeps every task < 50 ms and shows progress. Cold load to an editable Knot 1.26 s at ×4 and 10 Mbit/s — pass. Whether ×4 over- or under-states the reference Chromebook is unknown until the W1 row of the device matrix is run on real hardware; the ADR 0005 decision waits for that.

## 8. Accessibility specification

### 8.1 Roles and labels

| Region | Role / attributes |
|---|---|
| Menu bar (web) | `role="menubar"`, items `role="menuitem"`, submenus `aria-haspopup`, `aria-expanded`; arrow-key navigation per WAI-ARIA APG |
| Toolbar | `role="toolbar"` with `aria-label="Tools"`; roving tabindex; tool buttons `aria-pressed` |
| Design / Style panels | `<aside aria-labelledby>`; each control a native `<input>`/`<select>`/`<button>` or a Dioxus Primitives component with its ARIA |
| Canvas wrapper | `div[role="application"][tabindex="0"][aria-roledescription="knot editor"][aria-describedby="canvas-summary"][aria-activedescendant="pivot-cursor"]` |
| `<svg>` | `role="img"` with `aria-labelledby="canvas-summary"`; Strand groups carry `<title>` (`Strand 3 of 5, 24 Crossings`) but are `aria-hidden` for the tree — the application role owns interaction |
| `#canvas-summary` | visually hidden text: `a11y-canvas-summary = { $cols } by { $rows } Grid; { status-strands }; { validity }` → "8 by 8 Grid; 2 Strands; Alternating" |
| `#pivot-cursor` | visually hidden `div[role="gridcell"]` whose text is the current cursor description (`a11y-cursor`); updated on every move so `aria-activedescendant` readers speak it |
| Status bar | `role="status"` (implicit polite live region) for save state; counts are plain text |
| Announcer | `div[aria-live="polite"][aria-atomic="true"]` for edit results; a second `aria-live="assertive"` for errors; both visually hidden, both inside the shell so they survive route changes |
| Dialogs | `role="dialog"`, `aria-modal`, focus trapped, Esc closes, focus returns to the opener |
| Validity badge | icon + text, never colour only; `aria-label` = full sentence |

### 8.2 Virtual Pivot cursor

The cursor (§5.5) is the keyboard's pointer. It is drawn as a double ring (2 px white under 2 px `--focus`, ≥ 3:1 against both the canvas background and every palette colour) and announced through `#pivot-cursor`. It is independent of the pointer hover so a sighted keyboard user and a mouse user can work at once. Moving past the edge announces `a11y-edge = Edge of the Grid` and does not move.

### 8.3 Live-region messages

All announcements are Fluent messages under the `a11y-` prefix; the English examples are the exact strings the test plan listens for.

| Id | English |
|---|---|
| `a11y-pivot` | `row { $row }, column { $col }: { $break -> [none] no Break [horizontal] Horizontal Break *[vertical] Vertical Break }; { status-strands }` → "row 3, column 4: Horizontal Break; 2 Strands" |
| `a11y-cursor` | `row { $row }, column { $col }: { … }` → "row 3, column 6: no Break" (on move; no count) |
| `a11y-painted` | `{ $n } { $kind } Breaks painted; { status-strands }` → "5 Horizontal Breaks painted; 3 Strands" |
| `a11y-cleared` | `{ $n -> [one] Break cleared *[other] { $n } Breaks cleared }; { status-strands }` |
| `a11y-mask` | `cell row { $row }, column { $col } { $on -> [true] masked *[false] unmasked }; { status-strands }` |
| `a11y-validity` | `Weave is now { $validity -> [alternating] Alternating [non-alternating] Non-alternating *[open] Open }` (only when Validity changes) |
| `a11y-resized` | `Grid resized to { $cols } by { $rows }; { $kept } Breaks kept, { $dropped } dropped; { status-strands }` |
| `a11y-symmetry` | `{ $n } Pivots written by { $op }; { status-strands }` → "4 Pivots written by Mirror H; 1 Strand" |
| `a11y-flip-offer` | `Mirror turned the weave over. Press F to apply Global flip.` |
| `a11y-undo` / `a11y-redo` | `Undone: { $label }; { status-strands }` → "Undone: Horizontal Break at row 3, column 4; 1 Strand" |
| `a11y-saved` / `a11y-downloaded` | `Saved { $name }` / `Downloaded { $name }` |
| `a11y-autosaved` | `Autosaved; not yet downloaded` (web, first time only) |
| `a11y-validation` | `{ $errors -> [0] No errors *[other] { $errors } errors }, { $warnings } warnings` |
| `a11y-view` | `View: { $view }` → "View: Construction sheet" |
| `a11y-zoom` | `Zoom { $pct } percent` |
| `a11y-error` (assertive) | the toast text |

Announcements are coalesced: at most one polite message per 300 ms, the latest wins; `a11y-validity` is appended to the same message rather than queued.

### 8.4 Contrast and palettes

UI text ≥ 4.5:1, large text and icons ≥ 3:1, focus and selection indicators ≥ 3:1 against adjacent colours, in both the default and high-contrast themes (`--fg`, `--bg`, `--focus`, `--accent` CSS variables). Default Strand palette is **Okabe–Ito** (8 colours, colour-vision-deficiency safe); **High contrast** uses black, white, yellow and blue with a 0.3 mm outline Kerb and pure-white background; **Greys** for print. `knotwork_render::check_contrast` runs on every Colouring change and the Style panel shows `LowContrast` warnings; the Validity badge, Finding severities and tool states all pair colour with an icon and text.

### 8.5 Reduced motion and dyslexia preset

`prefers-reduced-motion: reduce` (or the Settings override) disables the hover-halo fade, the zoom animation, the flash on click-to-locate (one static highlight instead of three flashes) and the lesson reveal animation (instant colouring). The dyslexia preset is a root class: bundled OFL sans-serif (Atkinson Hyperlegible) with `system-ui` fallback, off-white `#FAF8F1` background, left-aligned text everywhere, line-height 1.5, letter-spacing 0.02 em, no italics, no justified text, paragraph width ≤ 70 ch. UI scale 100–200 % is a root `font-size`; every layout unit is `rem`.

### 8.6 Keyboard-only completion of UC-01 and UC-05

**UC-01**: Mod+N → F6 to the canvas → arrows to row 3, column 4 → Space ("row 3, column 4: Horizontal Break; 2 Strands") → Space again ("… Vertical Break; 3 Strands") → Shift+V toggles Mirror V → arrows → H ("4 Pivots written by Mirror V; 1 Strand") → F6 to the status bar → Enter on the Strand count opens Explain → Esc. Every step is a focus-visible control or the Pivot cursor.

**UC-05**: Mod+P → Tab through paper (A4), orientation, tiling (announced `2 by 2 pages`), overlap, crop marks, scale bar (on), mirror → Tab to **Download PDF** → Enter → `a11y-downloaded = Downloaded coaster.pdf`. The locked scale field is reachable and reads "100 percent, actual size, not editable".

### 8.7 Screen-reader test plan

| Platform | Reader | Browser | Script |
|---|---|---|---|
| Windows 11 | NVDA (current) | Firefox, Chrome | UC-01 and UC-05 scripts above; verify every table row in §8.3 is spoken verbatim; menu bar navigation; dialog focus trap and return |
| macOS | VoiceOver | Safari | same scripts; verify `aria-activedescendant` announces the Pivot cursor; rotor lists landmarks |
| iPadOS (landscape M1; portrait/pen M2) | VoiceOver | Safari | touch-explore the toolbar; double-tap a Pivot; M1: landscape desktop layout works, pinch-zoom and two-finger pan; M2: verify 44 px targets and portrait drawers |
| ChromeOS | ChromeVox | Chrome | UC-01 script on a 4 GB device |

Automated: axe-core via Playwright on Editor, Templates, Export, Print, Settings with zero serious/critical violations; a unit test asserts every `a11y-*` id exists in every shipped locale.

## 9. Internationalisation

### 9.1 Setup

Strings live in `apps/studio/locales/<lang>/*.ftl`, grouped by area. Studio embeds them with `include_str!` and resolves them through `fluent-bundle`. See `apps/studio/src/i18n.rs` and the [translation status](../../apps/studio/locales/STATUS.md).

### 9.2 Id conventions

- Prefixes by area: `ui-` (labels, buttons), `menu-`, `tool-`, `status-`, `a11y-`, `history-`, `dlg-export-`, `dlg-print-`, `share-`, `tpl-`, `settings-`, `err-`, `explain-`.
- Domain terms are Fluent **terms** so every message uses the same word: `-strand = Strand`, `-break = Break`, `-pivot = Pivot`, `-mask = Mask`, `-region = Region`, `-crossing = Crossing`; `ui-break-horizontal = Horizontal { -break }`, `ui-break-vertical = Vertical { -break }`, `ui-break-none = No { -break }`, `ui-view-finished = Finished`, `ui-view-skeleton = Skeleton`, `ui-view-construction-sheet = Construction sheet`, `ui-view-xray = X-ray`, `ui-view-stencil-preview = Stencil preview`, `ui-border-open = Open`, `ui-border-closed = Closed`.
- Attributes carry tooltips and ARIA: `tool-break = Break\n    .tooltip = Click a Pivot to cycle its Break (B)\n    .aria = Break tool`.
- Use the terminology in `CONTEXT.md` and the per-language glossaries.

### 9.3 Plurals and examples

```ftl
# English example
status-strands = { $n ->
    [one] { $n } Strand
   *[other] { $n } Strands
}
status-crossings-regions = { $c } Crossings · { $r } Regions
history-set-break = { $kind } Break at row { $row }, column { $col }
history-paint-breaks = { $n ->
    [one] { $n } Break painted
   *[other] { $n } Breaks painted
}

# Hungarian draft example  (Hungarian has no plural after a numeral)
status-strands = { $n } szál
status-crossings-regions = { $c } kereszteződés · { $r } mező
history-set-break = { $kind ->
    [horizontal] Vízszintes
   *[vertical] Függőleges
} megszakítás: { $row }. sor, { $col }. oszlop
```

### 9.4 Numbers and units

`QuantityInput` and all displayed quantities use a small per-locale table shipped in the app (`decimal`, `group`, `unit_space`): `en` `.`/`,`, `hu` `,`/space, `de` `,`/`.`, `fr` `,`/narrow-space, `cy` `.`/`,`. Parsing accepts both `.` and `,` as decimal when unambiguous and otherwise follows the locale; `3/10` and `¼` are accepted. Display precision: mm 2 decimals, in 3, cell ratio 2, percent 0, stitches 0. Unit labels are messages (`unit-mm = mm`, `unit-in = in`, `unit-cell = cell`, `unit-width = × Width`, `unit-stitch = st`). Times in the status bar use the locale's clock convention via the same table (24 h for hu, de, fr, it, es, cy).

### 9.5 Reviewed languages

**Current policy (2026-12-20).** The editor, automatic language selection
and worksheet picker use `i18n::REVIEWED`, currently English only. The six
other [translation sets](../../apps/studio/locales/STATUS.md) are drafts.
The [worksheet CLI](../reference/cli.md#knotwork-worksheet) accepts them for
review. Tests check the message ids, attributes and variables across all seven translation sets.

## 10. Platform integration

### 10.1 Context providers

The root component calls `Platform::detect()` once and provides it with `use_context_provider`; tests provide `Platform::memory()`. The only `cfg(target_arch = "wasm32")` in `knotwork-studio` is the launch function (`dioxus::launch` with `dioxus_desktop::Config` vs the web config) and the service-worker registration snippet in `index.html`. Everything else reads `platform.caps` and calls trait methods.

### 10.2 Capability-driven UI

| Capability | Effect in the UI |
|---|---|
| `save_in_place` | primary button **Save**; otherwise **Download** |
| `save_as_dialog` | **Save As…** shows a picker; otherwise it is a "Download as…" name prompt |
| `autosave` | autosave status and Recovery dialog; otherwise a stronger "Download often" hint |
| `recent_handles` | Recent entries reopen directly; otherwise they are names only and prompt Open |
| `clipboard_svg` | **Copy SVG** vs **Copy SVG code** |
| `clipboard_read` | **Paste a code** button in Share and Document ▸ Open |
| `print_pdf_inline` | **Print** shows the browser/OS dialog; otherwise the PDF opens in a new tab with instructions |
| `print_page` | web-only "Print construction sheet (browser)" using CSS `@page` mm units with a visible 100 mm bar (TR-13) |
| `share_sheet` | **Share…** button; otherwise **Copy link** |
| `offline` | "Offline ready" indicator in Settings and Help |
| `file_association`, `drag_drop` | hints in Help; the drop target is only rendered when `drag_drop` |

### 10.3 Print, clipboard, drag-drop

Print follows 06 §6.7 exactly: `knotwork-fab` makes the PDF; the app calls `Printer::print_pdf(pdf, title)` and shows the "Print at 100 %" banner. Clipboard actions live in Edit ▸ Copy SVG / Copy PNG and in Share; PNG is produced by `knotwork_render::to_png` in the `/export` chunk (raster is not in the main chunk). Drag-drop: on web the root element handles `dragover`/`drop` with `prevent_default` and passes the `File` to `OpenHint::Dropped`; on desktop `use_wry_event_handler` receives the file-drop event with a path. Both show a full-canvas drop target while dragging.

### 10.4 PWA and offline

`public/manifest.webmanifest` (name, short name, bundled icons, `display: standalone`, `start_url: /`, `file_handlers: [{ action: "/", accept: { "application/vnd.knot+json": [".knot"] } }]`) and `public/sw.js` per 06 §6.9 (precache hashed assets; network-first for `index.html`; no runtime caching; no cross-origin requests). The app listens for the waiting worker and shows `ui-update-available = Update available — reload` with a button that posts `skipWaiting`. `launchQueue` files arrive as `OpenHint::Launch`. Everything works in a plain tab without installation (Anne's Chromebooks).

*Implementation notes (M1-19, 2026-10-26; `docs/web-release.md`).* The app uses a **custom `apps/studio/index.html`** (dx's default page loaded Inter from Google Fonts and an inline script) carrying the CSP of §10.7. dx minifies `public/*.js`, so `public/sw.js` is a template: `cargo run -p knotwork-studio --example pwa_precache -- <public dir> --prune` writes the built `sw.js` with the **precache list** (every `bundled_path` of dx's `.manifest.json` — main wasm, split modules, JS glue, CSS — plus the copied `public/` files, never `sw.js` or `*.br`) and a build id (FNV-1a over that list, the unhashed files and the worker's code), and prunes stale hashed assets. Navigations are network-first with the precached `index.html` as fallback; precached `assets/*` are cache-first; nothing else is cached. The update bar posts `{type: "SKIP_WAITING"}` only on click and reloads on `controllerchange`; the app also calls `registration.update()` hourly. Debug builds and `dx serve` register no worker. Offline verification: 14 checks in `tests/e2e/offline.ts`, 0 requests to other origins of 218.

### 10.5 Desktop

Native menus are built from the `MenuModel` through `dioxus-desktop`'s `muda` integration, with `use_muda_event_handler` dispatching the same `Action`s as the web menu bar. `Dioxus.toml` declares the `.knot` file association (MIME `application/vnd.knot+json`); the first-launch path arrives in `argv` and later ones as a tao event (single instance). Window title is set through `use_window().set_title`; minimum window size 1024×700; size and position are remembered in Prefs. Close is intercepted to show the Save prompt when modified.

### 10.6 Window title and fragment URLs

Title format is §5.13's. On web the title is set via `document::eval("document.title = …")` once per lifecycle change. A `#k=<compact>` fragment on any route opens the decoded Grid Design (06 §6.8) and the fragment is removed from the URL so a reload does not reopen it over edits; desktop has no URL handler and uses **Paste a code** instead.

### 10.7 No network after load

The web `index.html` carries `<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; style-src-elem 'self'; style-src-attr 'unsafe-inline'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; worker-src 'self'; manifest-src 'self'; frame-src 'self' blob:; object-src 'self' blob:; base-uri 'none'; form-action 'self'">` — no directive names a remote origin. `connect-src 'self'` is needed only for the service worker's own precache fetches at install. *Changed in M1-19 (2026-10-26):* the draft policy had no `script-src` (so `default-src 'self'` would block the wasm). `'wasm-unsafe-eval'` compiles the WebAssembly; **`'unsafe-eval'` is required because Dioxus 0.7's `document::eval` builds a `Function` from the script text** (the app uses it for `document.title`, the a11y focus script, prefs, the time zone, `#k=` links, `beforeunload` and the service-worker registration; without it the app panics at start-up); `style-src-attr 'unsafe-inline'` because Dioxus applies `style:` attributes; `frame-src`/`object-src blob:` for `Printer::print_pdf`'s hidden iframe. `'unsafe-eval'` can be dropped only once every `document::eval` (ours and Dioxus's `set_title`) is replaced by `wasm-bindgen` snippets — **an owner decision** (accept it, or budget that work), see 10 §Status. Fonts (Atkinson Hyperlegible, OFL) and icons (a bundled CC0 set, §11) ship through `asset!`. CI greps the built `dist/` for any `https?://` origin other than the configured base and fails on a match (the allowed identifier strings — XML namespaces, the share base, the celtic-knot-maker URL the importer recognises, krilla's producer string — are listed in `docs/web-release.md`); Playwright asserts zero requests after first paint through open, edit, export and share (§12). *Status (2026-10-26):* neither runs in CI yet — the origin check and the request audit are the hand-run `apps/studio/tests/e2e/offline.ts` (headless Chromium over CDP via `bun`), and CI builds the wasm release only for clippy.

## 11. Implementation decisions

1. **Dioxus 0.7.x pinned** (`dioxus = "0.7"`, features `web`, `desktop`, `router`); all Dioxus code lives in `apps/studio`; a migration sprint to 0.8 is budgeted after M2 (TR-10; research §1).
2. **Router with `#[wasm_split]`** on `/templates`, `/export`, `/print`, `/settings`, `/help`, `/new`, `/packs`, `/learn`, `/worksheet`. The main chunk contains the Editor plus `knotwork-core`, `knotwork-geom`, `knotwork-render` (no `raster`), `knotwork-format` and `knotwork-platform`; `knotwork-fab` emitters (`pdf`, `dxf`) and `knotwork-render`'s `raster` feature load with their routes. Release profile: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `[web.wasm_opt] level = "z"`, `pre_compress = true`. *Changed in M1-19 (2026-10-26; `docs/web-release.md`):* the profile is `[profile.wasm-release]` with **`opt-level = "s"`** (LTO, 1 CGU, `panic = "abort"`, no `debug`) — "z" is 14 % smaller on the first load (1.00 vs 1.14 MB gzip) but 10–20 % slower to recompute (×4: 20×20 toggle 133 vs 120 ms, 200×200 toggle 3.3 vs 2.6 s), and only the speed budgets are tight; `[web.wasm_opt] level = "z"` and `pre_compress` stay. Splitting uses dx 0.7.10's experimental `--wasm-split` with the `dioxus/wasm-split` feature, which wraps **every** route in a lazily loaded module (no per-route opt-in): main wasm 2.30 MB raw / **0.94 MB gzip** / 0.71 MB brotli, Editor module 0.48 MB, Print 1.76 MB (krilla + knotwork-fab), Export 1.42 MB (resvg); code shared by two routes is duplicated (all wasm 2.49 MB gzip). The build is `just build-web`, which runs `dx bundle --locked --platform web --release --fullstack false --debug-symbols false --wasm-split --features wasm-split --out-dir dist` — **`--debug-symbols false` is required**, dx 0.7.10 defaults it to true for release web builds (main wasm 3.07 instead of 2.30 MB) — then the precache generator (§10.4) and the size gate. Desktop and `dx serve` are not split.
3. **One signal, memo selectors** (*changed in M1*, §6.1): `Signal<Session>` for the Document, history, editor and UI state; `Signal<Derived>` for derivations; a separate `DocCtl` context with `Signal<Lifecycle>` and `Signal<DocUi>`; components read through `use_memo` selectors. The `Document` is opaque inside `DocState` with revision counters; no `Store` derive is added to any crate (00 §2).
4. **Components** (one module each): `App`, `Shell`, `MenuBar`, `Toolbar`, `ToolGroup`, `SymmetryToggles`, `ViewSwitcher`, `ZoomControls`, `DesignPanel`, `GridControls`, `StylePanel`, `QuantityInput`, `PaletteSwatches`, `InspectorPanel`, `ExplainPanel`, `HistoryPanel`, `Canvas`, `CanvasSvg`, `LayerGroup`, `StrandGroup`, `OverlayLayer`, `Rulers`, `StatusBar`, `ValidityBadge`, `Announcer`, `PivotCursorA11y`, `TemplatesPage`, `TemplateCard`, `ExportDialog`, `PurposeProfileMaterial`, `SettingsForm`, `ValidationPanel`, `FindingRow`, `PreviewPane`, `PrintDialog`, `PageMap`, `SharePopover`, `QrCode`, `SettingsPage`, `HelpPage`, `ShortcutsTable`, `RecoveryDialog`, `SavePrompt`, `Toasts`, `DropTarget`, `UpdateBar`.
5. **DisplayList contract.** The app consumes only `DisplayList`, `DisplayItem`, `LayerInfo`, `StrandLabel`, `HitRegion`, `Warning` and `hit_test` from `knotwork-render`, and `Scene.construction` for Grid coordinates. It never inspects `Scene.items` directly, so a canvas fallback (ADR 0005) would replace one component.
6. **Scheduler.** `spawn` + a `yield_now()` helper (web: a `MessageChannel` message, *changed in M1* from `gloo_timers::future::TimeoutFuture(0)`, which nested-timer clamping turns into ≥ 4 ms gaps; desktop: one executor turn) around `KnotBuilder::step` / `LayoutBuilder::step` / `DisplayListBuilder::step`; ~8 ms per slice; cancellation by job generation; superseded results freed in 4 ms slices by a separate task. No threads in the app; the `parallel` feature is off in app builds.
7. **Fluent** resources embedded in Studio, with reviewed languages offered in Settings (§9).
8. **Dioxus Primitives** for menu bar, menus, dialog, select, tooltip, toast, tabs and toggle group (ARIA included), unstyled; native `<input>` for text and numbers. *As built (M1–M6):* never adopted; every widget is native elements with hand-written ARIA and `ui/a11y.rs` owns the modal trap, F6 and the toolbar's roving tabindex. *Decided (ADR 0009, 2026-10-27):* stays that way; the primitives-backed daisyUI registry was spiked and not adopted (desktop `inert` ordering, no toolbar roving, menubar ARIA).
9. **CSS** is hand-written with variables (`--fg`, `--bg`, `--panel`, `--accent`, `--focus`, `--ruler`, `--canvas-bg`, spacing scale `--s1…--s6`, `--radius`); themes are variable sets (`light`, `high-contrast`, `dyslexia`, later `dark`); logical properties; `rem` units. No Tailwind in M1 (open question 4). *Superseded (ADR 0009, 2026-10-27):* Tailwind CSS 4 + daisyUI 5 are the styling system; the three hand-written stylesheets are imported into `tailwind.css` as `@layer knot-legacy` beneath daisyUI and emptied control by control; tokens are renamed `--knot-*` and mapped onto daisyUI theme variables; the themes become `data-theme="knot-light" | "knot-hc"` (+ `knot-dark`), with `dyslexia` and `motion-*` as orthogonal classes; custom CSS stays for the shell grid, canvas, rulers, SVG overlays, coarse targets and the a11y theme rules, in `@layer knot`.
10. **Icons** are inline SVG assets: domain glyphs (Break orientations, Pivot, Dot, Views, Cusps, symmetry ops) drawn in-house and released CC0; generic UI icons from a CC0 set; every bundled asset is listed in `cargo-about`'s manifest (TR-31).
11. **Fonts**: `system-ui` is the default UI face. The worksheet PDF uses embedded Atkinson Hyperlegible Next (ADR 0011). The dyslexia preset uses local font fallbacks; it makes no font request.
12. **No `dioxus` in crates** is enforced by a CI step running `cargo tree -p <crate> -e normal` for every crate under `crates/` and failing if `dioxus` appears.
13. **Errors** map to Fluent ids through a single `UiError` enum; `tracing` logs to the console via `dioxus-logger`; nothing is sent anywhere.
14. **Menu model shared** between native (`muda`) and web (`MenuBar`) so shortcuts, enablement and labels cannot diverge.

## 12. Testing decisions

The app is tested through S1–S4 (00 §3) plus a thin interaction layer; no pixel tests of the DOM.

| Layer | What | How |
|---|---|---|
| Reducer unit tests | §6.4 transitions: tap cycles and Shift reverses; threshold and axis lock; parity snapping of the run end; erase-by-first-Pivot; orbit expansion; marquee add/subtract; Esc cancels; Mask paint/erase/flood | table-driven tests on `reduce` with a fake `ctx`; `proptest` that any drag yields Pivots with identical `y` (X axis) or `x` (Y axis), all of Pivot parity |
| Keyboard cursor | goal-column rule; every interior Pivot reachable from `(2,1)`; edge announcement | `proptest` over Grid sizes 1–60 |
| Undo | one gesture one entry; coalescing window; byte cap folds into a snapshot; `jump(i)` equals direct application; dirty flag tracks `saved_index` | property tests over random command sequences |
| Scheduler | fast-path threshold; cancellation on new revision; memo reuse count equals number of unchanged Strands | fake `yield_frame` and clock |
| Component tests | `StatusBar`, `ValidityBadge`, `ValidationPanel`, `ShortcutsTable`, `QuantityInput` (parsing per locale, error display) | `dioxus-ssr::render_element` snapshots; `VirtualDom`-driven hook tests |
| Interaction e2e (headless) | UC-01 pointer path; **UC-01 keyboard-only** reading the live-region text verbatim against §8.3; **UC-05 keyboard-only** producing a PDF download; export flow on a fixture with an Island (`stencil-plait-4x4-pet190` at Gap 0 with no outline, 04 §8) → Fix → Export enabled → file written; Share popover; drag-drop open; recovery prompt after a simulated crash; `#k=` fragment open | Playwright against `dx serve` on Chromium, Firefox, WebKit |
| Accessibility | zero serious/critical axe-core violations on every route in all themes; every `a11y-*` id present in every shipped locale; contrast of theme variables ≥ thresholds | Playwright + axe-core; unit test over the `.ftl` files |
| Performance | 20×20 toggle → paint < 100 ms; 200×200 pan at ≥ 30 fps and toggle < 500 ms at LOD; initial load < 5 s | Playwright with 4× CPU throttling reading `performance.measure` entries; fails on overrun; monthly run on a real 4 GB Chromebook |
| Offline / privacy | reload offline, open, export PDF (06 §6.9); zero network requests after first paint during open/edit/export/share; `dist/` contains no foreign origins | Playwright `context.setOffline` and request listener; CI grep |
| i18n | Fluent syntax, message and variable parity, missing and unused ids, reviewed language selection | Rust unit tests |
| Platform shims | Studio browser checks and tests using `Platform::memory()` | — |

**Device matrix** (manual pass before each release; automated engines in CI): Chromebook 4 GB (ChromeOS stable, ChromeVox); iPad Safari landscape (M1: editing, autosave to IndexedDB, download, print-to-PDF via share sheet; VoiceOver); iPad portrait/pen (M2); Windows 11 (Chrome, Firefox, Edge; desktop build on WebView2; NVDA); macOS (Safari, Chrome; desktop build on WKWebView; VoiceOver); Ubuntu LTS (Firefox; desktop build on WebKitGTK, with printing checked explicitly because WebKitGTK is the weakest there).

*Implementation notes (M1, 2026-10-26).* The Rust layers of the table are in place: reducer, cursor, undo and scheduler tests in `apps/studio/src/core/*` and `tests/session.rs`; SSR component snapshots (`tests/ssr*.rs`); `tests/canvas_incremental.rs` (chunked lists equal a full redraw); the Fluent tests in `src/i18n/tests.rs` (both languages, same variables, ids used ↔ ids defined, *Avoid*-list terms absent). The browser layers are **Bun scripts over the Chrome DevTools Protocol** in `tests/e2e/` (`offline.ts`, `perf.ts`, `sizes.ts`, later `free_graph.ts`, `touch.ts` and `border.ts`; headless Chromium only, no Playwright, no Firefox/WebKit), run by hand against the release build and **not in CI**; the axe-core pass reported for M1-17 has no script in the repository. The [device matrix](../device-matrix.md) has [archived results](../archive/verification/device-matrix.md#3-historical-results) (and `hardware-log.md`): only the automated headless-Chromium row and a macOS desktop launch are filled; every real-device row (W1 Chromebook … D3) is pending a person and hardware.

### 12.x Sketches for later milestones (not M1)

- **Copy/paste, layers, per-element Style overrides, Capsule placement (M3-11; FR-37).** Selection grows to include Strands and Regions; copying a Grid sub-rectangle copies its Breaks and Masks as a Compact fragment on the clipboard and pastes at the Pivot cursor with parity-preserving offset; per-Strand overrides edit `Design.strand_overrides` keyed by fingerprint (01 §6.14) through the Style panel's "Selected Strand" tab; Capsules are made and placed in the editor as described below.
- **Reference-image underlay (M3-12; FR-38).** "Import underlay…" uses the platform `import_file` (06 §4) for PNG/JPEG/SVG; the image is drawn beneath the construction layer with opacity, scale (mm per px, or fit to Grid) and offset controls; it is stored in the Document as a reference only (path or embedded bytes per a privacy toggle), never exported.

*Implemented (M3-11 without Capsules, M3-12, 2026-10-26; `core/clipboard.rs`, `core/overrides.rs`, `core/layers.rs`, `core/underlay.rs`, `core/edit_session.rs`, `ui/layers.rs`).*

- **Copy, cut, paste.** The Select tool's marquee selects Pivots and cells (on every Source with Pivots); **Edit ▸ Copy / Cut / Paste** (Design panel, Mod+C / Mod+X / Mod+V on the canvas, context menu) copy the selection's Breaks (`None` included) and Masks relative to the selection's *even-aligned* corner as a small JSON fragment (`{"format":"knot-fragment","version":1,"lattice":"square"|"triangular","breaks":[[x,y,"h"|"v"|"n"]…],"masks":[[col,row,0|1]…]}`) — not a Compact code, which cannot carry a sub-rectangle or Polar/lattice coordinates. It goes to the internal clipboard (kept when another Document is opened) and to the platform clipboard as text; Paste reads the platform clipboard when `Capabilities.clipboard_read` and it holds a fragment, else the internal one. The paste corner is the pointer (when over the canvas), the Pivot cursor, or the context menu's point, rounded **down to even doubled coordinates**, so every Pivot keeps its parity; Pivots and cells that fall off the Design are skipped. Fragments paste across Grid, Polar, tilted and wrapped Sources (one *square* family of doubled coordinates) and between triangular/honeycomb lattices, never between the two families. Paste and Cut are one undo entry each (`Op::Batch` of `SetMasks` and `SetBreaks`).
- **Per-Strand colour.** The Select tool's click on a Strand (or the context menu's **Strand colour…**) selects it; the Style panel's **Selected Strand** section sets its colour (`<input type=color>`) or resets it to the palette. Colours are stored in `Design::strand_overrides` (`design.overrides.strands`, keyed by fingerprint; `Op::StrandColours`, one undo entry, re-colours without re-weaving). *Decision (REVIEW-interfaces B2.6):* the editor writes the Design's map; a Style's `Colouring::PerStrand { overrides }` from a file is still honoured, and `overrides::with_strand_overrides` folds the Design's map into the Style used for the canvas, SVG/PNG exports and prints (Design wins). They show under Per Strand and Custom colouring only (the inspector says so otherwise). **Identity across edits:** after every new Knot of the same Document, an override whose fingerprint matches no Strand is re-keyed to the Strand that `strand_identity_match` pairs with the old one (not an undo entry; undo re-keys back the same way). Overrides matching nothing are **orphaned**: kept (05 §4), counted in the inspector with **Drop** (one undo entry).
- **Per-vertex Cusp (Free graphs).** The focused vertex's **Cusp here** writes `design.overrides.vertices[] = { "at": "v<n>", "cusp": … }` (`Op::SetVertexOverrides`, verbatim, as the Knotter importer does). **knotwork-geom does not draw per-vertex Cusps yet**: the entry is stored and survives save/load; the panel says the drawing uses the Style's Cusp.
- **Layers.** "Layers" are the editor's four stacked drawing layers, bottom to top: **Underlay**, **Knot** (the DisplayList), **Construction** (cell lines, Break bars, Pivot dots, Edge-state glyphs) and **Guides**, each with *visible* and *locked* (Construction cannot be edited, so it has no lock). Locking the Knotwork refuses every editing tool with a notice (pan, zoom, select and measure still work); locking the Underlay removes its handles; locking Guides stops dragging them. They are editor settings stored in the Document's `editor.layers` (only non-default entries), not undo entries, and never affect the Knot or an export. They are not Views.
- **Underlay.** **Document ▸ Import underlay…** (`DocAction::ImportUnderlay`, `import_file(&UNDERLAY_FILTER)`) and dropping an image on the window both go through `knotwork_platform::classify`: an image without an embedded Document becomes the underlay; a `.knot` or an image carrying a Document opens as usual. The image is fitted to the drawing and drawn as an SVG `<image href="data:…;base64,…">` beneath the Strands (CSP `img-src 'self' blob: data:` already allowed it; `index.html` is unchanged) with opacity (slider), **Adjust** (move by the body, scale about the centre by a corner, rotate by the round handle, Shift snaps 15°), Fit, Upright, lock, hide and remove. *Storage decision (ADR 0007):* the underlay lives in the Document's `editor.underlay` block (name, MIME, natural px size, centre in Scene mm, mm per px, rotation, opacity, locked, hidden) and **the image bytes are stored (base64) only up to 1 MiB**; a larger image is kept for the session only — the file keeps its name and placement, the panel and a notice warn, and re-importing a file of the same name restores it in place. Nothing is sent anywhere; underlay changes are not undo entries (like guides). Every export strips `editor.underlay` from the embedded Document and no Scene, SVG, PNG, PDF or fabrication output draws it. **Not built:** a path reference for desktop files ("Include underlay" for SVG Screen exports: below).
- **Capsules (M3-11, 2026-10-26; `core/capsules.rs`, `ui/capsule.rs`).** *Extends the sketch above:* Capsules are made and placed in the editor from a selection. **Make Capsule from selection** (Design panel; the Select tool's cells): the bounding rectangle of the selected cells becomes a library Capsule `capsule-N` (`Op::SetCapsuleLibrary`) with the host's Breaks and Flips inside it (its own Global flip off — the host's applies to the whole Knot), the unselected cells of the rectangle masked, and an Open border on every side that faces more of the host or lies on an Open side of the host's Border; each live cell on such a side is a **port** `N1…`, `E1…`, `S1…`, `W1…`. The **library** lists each Capsule with a thumbnail (its Design drawn with the default Style, cached by content), its name (rename: placements and a Border's Unit/Corner references follow; empty or taken names are refused), size and port count, **Place** and **Delete** (also deletes its placements; refused while a Border uses it as its Unit). **Place** (Grid hosts, as knotwork-core): the Capsule's outline follows the pointer centred on it, its anchor snapped to a primary dot (even, even) so every Pivot keeps its parity; R turns it a quarter clockwise, M mirrors it, Esc or right-click stops, Enter drops it at the Pivot cursor; a click drops it as one `Op::SetPlacements`. **Port mapping by adjacency:** every port whose placed Pivot is a free stub — the host's Open-border stubs and the unjoined ports of earlier placements, minus stubs already joined — is joined to it, straight; each joined port's join can be switched to *Sealed* (Wall-along) in the placement's port list. A port that touches no stub runs off. A placement the core refuses (overlapping the host or another placement, non-planar ports) is not made and the notice gives the reason. The **placements** list shows each one's Capsule, cell, turn and mirror, with Turn 90°, Mirror, move by one cell (←↑↓→; ports re-joined by adjacency, later placements too) and Remove. **Mirror** — a mirrored placement turns its Capsule over (01 §6.9): the editor says so ("This placement is mirrored, so its weave is the turned-over image") and raises the existing Global flip offer. The canvas outlines placed Capsules (dashed, named) with their ports (filled: straight, dark: sealed, hollow: runs off) and the one being placed. Breaks inside a placed Capsule are edited in the Capsule (not on the host canvas) — **not built:** a Capsule editor and moving a placement by dragging; Pack-provided Capsules, Free-graph Capsules and hosts (knotwork-core: Grid only).
- **Include underlay (2026-10-26).** The Export dialog (Screen) offers *Include the underlay* when the Document has one with its image bytes: the SVG gets a `<g id="underlay">` with the image at its placement (scaled with the export's cell size) above the background and beneath the Strands; the embedded Document still carries no underlay. PNG exports do not include it (the bundled resvg is built without raster image decoders); the checkbox is disabled there with a note.
- **Context menu from the keyboard (2026-10-26).** The canvas context menu takes the keyboard focus when it opens (first item), ↑/↓ wrap between items, Home/End jump, Enter chooses, Esc closes; closing or choosing gives the focus back to the canvas, and keys inside the menu never reach the canvas. Shift+F10 or the Menu key opens it at the Pivot cursor.


## 13. Out of scope

Sketched here for later milestones, specified in their own tickets:

- **Free graph tools (M3, FR-36).** A `Free graph` Source: place vertices (click), drag to move with snapping, draw edges vertex-to-vertex, click an edge midpoint to cycle its Edge state (Cross → Flip → Wall-along → Wall-across), drag around a vertex to reorder its rotation system, delete with Delete; the same reducer pattern, commands `AddVertex`, `MoveVertex`, `AddEdge`, `SetEdgeState`, `Rotate`; the canvas shows Edge states as glyphs at midpoints.

  *Implemented (M3-01, M3-06, 2026-10-26; `core/free.rs`, `core/free_tool.rs`, `core/free_session.rs`, `ui/free.rs`).* **Document ▸ New ▸ Free graph** opens an empty Free graph on a 200 × 140 mm artboard (the editor pins the Scene's bounds to it, so the first vertices do not move the origin; when the drawing outgrows it the list offset moves and the viewport follows, so nothing jumps; *changed 2026-10-28:* a Free graph whose vertices lie outside that box — a Template, an import or a fill laid out around the origin — gets an artboard fitted to them instead, 20 mm around the vertices on a 10 mm lattice, `core::free::artboard`, so the drawing is framed where it is rather than hanging off the default box's corner). Positions are Scene mm (knotwork-geom embeds Free graphs at scale 1). Tools, shown instead of the Grid tools: **Add vertex** (V; click empty space), **Edge chain** (E; click vertices one after another, empty space adds a vertex joined to the chain, clicking the chain's end or Esc or right-click ends it), **Edge state** (T; Cross → Wall-along → Wall-across, with **Flip** inserted after Cross only while the sandbox is on; Shift reverses), **Move** (O; drag, 5 mm snapping toggled in the panel; arrows move the focused vertex 1 mm, Shift 10 mm), **Pin** (K), plus Pan and Measure; right-click deletes, **Relax** (button, Shift+R). Commands: `Op::FreeVertices(Vec<VertexEdit>)` and `Op::FreeEdges(Vec<EdgeEdit>)` with `before`/`after` per element (add, move, pin, remove, state), deletes as a `Batch` that also removes the Flips and Terminations on the deleted edges. A drag writes the Document live *without* the log and commits one `MoveVertex` on release (Esc or leaving the canvas restores); Relax is one command, shown first as a 12-frame eased motion unless reduced motion is on. **Planarity guard:** an edge that would cross or overlap an edge, pass through a vertex, join a vertex to itself, or be a fourth parallel edge is refused with a notice that is also announced; a dragged vertex travels in ≤ 0.5 mm steps and stops before the first non-planar position; Relax (Fruchterman–Reingold, ideal length = median edge length, 60 → 1 rounds, deterministic, pinned vertices fixed, centroid kept without pins) is accepted only when the result is planar with the same rotation system. Parallel edges get `bend` 0, +1, −1 automatically. Hit radii: vertices as Pivots (12/44/20 px), edges 8/24/12 px. Keyboard: `]`/`[` move the focus through vertices then edges (announced: "Vertex 2, 3 edges", "Edge 1 from vertex 1 to vertex 2: Cross"), Enter or Space applies the tool to the focus, A adds a vertex at the view centre, C joins the focused vertex to the chain, Delete deletes. The overlay draws the artboard, the edges dashed with their state glyphs (× Cross, red ringed × Flip, a bar along/across for the Walls), vertices (pinned: squares), hover, focus and the chain's rubber band. Status bar, canvas summary ("Free graph, 3 vertices, 3 edges; 1 Strand; Alternating") and Explain work as for Grids; Share shows `share-grid-only`; Export and Print work. **Not built:** reordering a rotation system by dragging around a vertex (the order follows the drawing), loops (knotwork-geom cannot embed them), snapping to other vertices' axes.
- **Polar and lattice Sources in the editor (M3-02, M3-03, M3-13; 2026-10-26; `core/sites.rs`, `core/new_source.rs`, `ui/sources.rs`).** **Document ▸ New** offers three more Sources — *Polar* (Annulus with half rings, Disc, Rosette with `k` corners dividing the sectors; sectors ≥ 3), *Lattice* (triangle of `side` points, honeycomb hexagon of `radius`, tilted Grid `cols × rows`), *Wrapped* (cylinder joining left/right or top/bottom, torus) — sizes 1–120, validated by knotwork-core, with a preview for small Designs before **Create**. Templates add *Trefoil on an annulus* (1 ring × 3 sectors) and *Borromean rings* (a Disc of 3 sectors × 2 rings, the wheel K4). Hit-testing uses **sites**: every editable Pivot's position in list mm computed from the Sources' public geometry exactly as knotwork-geom embeds it (Polar Crossings from `knotwork_geom::embed`'s `edge_site` — Polar edges are bent through the arc point, so the Crossing sits slightly inside it — and the arc point `PolarSource::point` for Pivots without an edge; triangular-lattice edges at `[x + y/2, √3·(top − y/2)]`, honeycomb at √3 times that, tilted Grids rotated 45° about the panel centre, wrapped Grids unrolled with a seam Pivot on both edges), indexed in a bucket grid; a test checks every Scaffold edge's embedded midpoint against them. The same radii and Voronoi rule as the Grid apply (cell = one ring / lattice edge). The **Break** tool taps (Shift reverses), right-click/long press clears, a drag paints the first site's next value onto every site it passes; the **Mask** tool paints cells (sectors/rings, lattice points, hexagons; Polar hub runs cannot be masked; Flood is Grid-only and hidden); **Select** marquees sites and cells. Break bars are drawn by the app's site overlay along the ring (Horizontal = tangential) or the radius on Polar Sources and along/across the edge on triangular and honeycomb lattices. Keys: arrows follow the Grid's goal-column rule in doubled coordinates on square-family Sources, with wrap-around sectors and glued borders, and the nearest site within ±60° on triangular/honeycomb lattices; Space/Enter/H/V/Delete/X as on a Grid. **Symmetry:** Polar offers `PolarRot(k)` for every divisor `k ≥ 2` of the sectors and the radial Mirror; tilted and wrapped lattices Mirror H/V, Rot 2 and Rot 4 when square; triangular/honeycomb none (knotwork-core has no images there). Explain shows knotwork-core's facts (annulus and triangle theorems). **Share** is not offered (Compact codes are Grid-only) and **construction playback** is disabled, each with the reason in the panel. *Resize (2026-10-26, M3 leftovers):* the panel edits the size after creation — sectors × rings (half rings on an annulus; a rosette keeps its `k`, which must divide the sectors), triangle side, hexagon radius, tilted/wrapped `cols × rows` — as one `Op::SetSource`; Breaks and Masks that still have a place are kept, the others dropped (undo restores them). **Not built:** Polar/lattice construction-sheet overlays from knotwork-render (the app draws its own Break bars), Explain's "what the hovered Break did" on these Sources beyond knotwork-core's facts.
- **Sandbox (M3-07; 08 §5.3).** A toolbar/Design-panel switch (not an undo entry) that adds the **Flip** tool (click a Crossing: `Op::SetFlips`) and the **Cut** tool (click a strand piece between Crossings: a Point `Termination` at that Scaffold corner, `Op::SetTerminations`; clicking the cut again removes it; Open-border stubs are not editable); keys I (Flip at the Pivot cursor or the focused Free edge), U on Grids / X on Free graphs (Cut). The sites are published after each derivation while the sandbox is on (`sandbox::sandbox_hits`: Crossings at the Scene's crossing points, strand pieces at a point inside each corner). The **Validity** tab (also at the top of the Explain popover) shows the badge, the reason Facts in 08 §5.3 order, one chip per violating Crossing and per open Strand (activating a chip selects it, rings or halos it on the canvas, scrolls it into view and puts its facts first in Explain), the fixes *Remove Flip* (per chip and all), *Move Termination by one Pass* (per odd-parity Strand; candidates one Pass forward or back at either end are re-woven and the first that removes an odd-parity Strand wins) and *Make weave Plain*, each one undo entry, and the "Why not Global flip?" disclosure. *Terminations library (M3-05 UI, 2026-10-26; `core/sandbox.rs`, `core/free_session.rs`, `ui/free.rs`):* with the sandbox on, the Sandbox fieldset picks what **Cut** makes — **Point**, **Loop**, **Merge** (the first click picks one end, ringed on the canvas, the second click on another strand piece makes `Termination { at: first, kind: Merge { with: second } }`; clicking the first again cancels) or **Zoomorph** (a glyph id field; the id is stored, the drawing is M5). Cutting a cut corner — either end of a Merge — removes that Termination. A cut the core refuses (a corner merges once only) is not recorded and a notice says why. *Move Termination by one Pass* now calls knotwork-core's canonical `fix_termination_parity` (01 §6.13) instead of the app's copy.
- **Construction playback (M3-08; 08 §5.4).** A floating, non-modal panel from the toolbar (Grid Designs only): Bain's eight steps as layer sets (`core/playback.rs`, `GRID_STEPS`), steps 1–7 drawn from `Design::without_breaks()` and step 8 from the Design; dots, Break marks and the weave come from knotwork-render's Construction and Finished Views, the arches are the plait's centrelines at Ribbon Width in translucent grey, and the diagonals (each cell's inscribed diamond) and their extensions past the edge are computed in the app from `Scene.construction`. Controls: previous / play–pause / next, a 1–8 scrubber, speed 0.5×/1×/2×, loop, "show the maths" (the step's Fact); keys ←/→, Home/End, Space or K, Esc; each step change is announced ("Step 3 of 8: Extend"). With reduced motion Play is disabled and steps change on demand only. **Not built:** *Print at this step*; geom's `construction_steps(kind)`/`layout_at_step` (the step list lives in the app until knotwork-geom provides it).
- **Border and fit wizards (M2, FR-34).** Two dialogs over `knotwork_core::fit_border` and the field-fit helper in `knotwork-fab`: field width × height, margin, Width → candidate cell counts with exact mm size; path length, Unit length, Corner unit → integer repeat candidates within a stretch tolerance or with a spacer; choosing a candidate dispatches one `LoadDesign`/`ResizeGrid` command.
  *Implemented for Borders (M3-04 UI, 2026-10-26; `core/borders.rs`, `ui/border.rs`, `core/sites.rs`).* **Document ▸ New ▸ Border**: path kind — *Straight* (length in cells), *Rectangle* (`w × h`, centre line), *Polyline* and *Closed* (drawn on the canvas after **Create**) — Unit length × Border width (1–24 cells) and Corner style; the Unit starts as an unbroken plait. A drawn kind starts from a placeholder path (an L, a triangle) and the canvas takes points at once: a click adds a point snapped to half cells (the pointer's list mm minus the list offset, over the Style's cell), clicking a closed path's first point, Enter or right-click finishes, Backspace removes the last point, Esc keeps the old path; the points and a rubber band are drawn over the knot, and the finished path is **one** `Op::SetSource` (the repeat count goes back to the best fit). **Redraw the path on the canvas** does the same on an existing Border. The Design panel's **Border** section (small components: one large `rsx!` template made the route-split release build panic at start-up, `docs/web-release.md`): path sizes (Straight length, Rectangle `w × h`, typed and committed on change/Enter), the **Unit** — an inline Grid edited here or a library Capsule (select), its size (inline only; a dedicated Corner unit follows the width), a small **Unit editor** (an SVG of the Unit: each Pivot is a focusable button cycling its Break, Shift reverses; in *Mask cells* mode each cell toggles its Mask; Clear), *Save the Unit as a Capsule* — the **Corner style** (Plait, Mitre, Bend, Corner unit with its own editor; how many corners the path has), the **Fit** (policy Stretch with its tolerance, Spacer, Exact; "Now n Units, stretched s %"; the candidates of `BorderSource::fit_candidates()` as radio buttons — *Best fit (automatic)* = `repeats: None` — each with millimetres from `knotwork_fab::fit_to_length` at the Style's cell: per-Unit stretch, one Unit's length, the path's length, a spacer; a typed repeat count; **Fit to length…**) and, on an open path, the **ends** (None/turn back, Point, Loop, Zoomorph with its glyph id; Merge is refused by the core). Every setting is one `Op::SetSource` validated by weaving first (a refusal leaves the Document unchanged and says why). **Canvas editing — decision:** a Border's Breaks and Masks live in its Unit, so the canvas shows the strip as a view of it: `borders::strip_map` lists every strip Pivot that edits something — a Unit Pivot in each repeat (`strip = local + (2·x₀, 0)`), a Corner-unit Pivot (mirrored top to bottom at a left turn) — and the Break tool (tap, drag paint, right-click/long press clear, keys at the cursor, the context menu) writes through it with `Op::UnitBreaks { part, edits }` at the **local** Pivots, so a Break placed through any repeat appears in every repeat (and in the library Capsule when the Unit is one). Joints between blocks, turned-back ends and Plait/Mitre corners are not editable; symmetry and the what-if preview do not apply on a Border (the repeats are its symmetry); the Mask tools are hidden (Masks are edited in the Unit editor, `Op::UnitMasks`). The strip Pivots are **sites** (as on Polar Sources): each at its Scaffold edge's embedded midpoint (`vertex_pos` × cell/2 plus the list offset, tested against `knotwork_geom::embed`), else on the strip mapped along the path, with a Break glyph along the path (Horizontal) or across it. **Fit to length — changed:** the wizard now fits a **Border** (it used to resize a Grid strip): target and excluded length and stretch → `fit_border` over the Border's Unit and mean Corner length at the Style's cell → `fit_to_length` mm rows; applying scales the path to the usable length in cells (Units keep the Style's cell; the core stretches them by the fit) and fixes the repeat count (a spacer fit switches the policy to Spacer), one undo entry.

- **Pen and touch (M2/M3, FR-41).** 44 px targets, bottom toolbar and drawer panels at the tablet breakpoint; pinch and two-finger pan; palm rejection by ignoring `touch` pointers while a `pen` pointer is active; pressure is not used.

  *Implemented (M3-09, 2026-10-26; `core/pointer.rs`, `core/edit_session.rs`, `ui/canvas.rs`, `assets/main.css`).* Every canvas `pointerdown/move/up/cancel/leave` goes with its `pointerId` and `pointerType` through a pure recogniser (`Gestures`): **mouse** events reach the tools; a **pen** hovers (its 20 px radius applies to the hover ring and what-if) and draws, pressure is never read; while a pen is down **or was seen in the last 600 ms** every touch is a palm and is ignored, and a pen landing while a finger edits cancels the finger's gesture (K2). One **finger** edits with the 44 px radius (Voronoi below 44 px cells) and the 10 px drag threshold; a **second finger** cancels the first finger's gesture and starts a pinch — zoom by the ratio of finger distances about their midpoint, pan by the midpoint's motion (two-finger pan); a third finger is ignored and the finger left after a pinch stays inert. A finger or pen held still for **500 ms** is a **long press** = the secondary action: with the Break tool on a Pivot that has a Break it clears it (one undo entry), anywhere else it opens the **context menu** (Strand colour…, Clear this Break, Copy, Cut, Paste here), which a mouse right-click opens too; on Free graphs it deletes like a right-click. `touch-action: none` stays on the canvas. **Layout:** at ≥ 1024 px both side panels stay (narrower at 1024–1279, where the Style panel used to be hidden) and are collapsible from the toolbar (☰ Design, Style ◨; `aria-expanded`); below 1024 px (the shell's width, measured with `onresize`) the toolbar moves to the bottom and scrolls, the Design panel is a drawer from the start edge and the Style panel a bottom sheet, both closed at first and one open at a time. After the first touch or pen event (`ui.coarse`) and on `any-pointer: coarse`, buttons, selects, fields and toolbar links are ≥ 44 × 44 px and checkboxes grow. E2E: `tests/e2e/touch.ts` (CDP `Input.dispatchTouchEvent` at 1180 × 820 with 5 touch points; pen via `Input.dispatchMouseEvent` `pointerType: "pen"`). **Not built:** the ☰ menu sheet (the menu bar stays; its route links hide below 1024 px); per-pointer hover for touch (fingers have none).

Not planned in this spec: a canvas or WebGL renderer (ADR 0005 fallback only); Dioxus Native; phones below 768 px for editing; the optional server, accounts, collaboration or any public sharing site (FR-94, FR-96, ADR 0007); telemetry of any kind; a plugin or scripting surface in the GUI (the CLI and crates are the API, UC-20); right-to-left layouts; printing the Finished View through the browser's own print dialog (PDF-first, TR-13); per-element Style overrides, Capsules, layers and copy/paste of Design fragments (FR-37, M2+); reference-image underlay UI (FR-38, M2); worksheet generation and construction playback UI (08). *Tailwind was on this list until ADR 0009 (2026-10-27).*

## 14. Open questions

| # | Question | Proposed default |
|---|---|---|
| 1 | Default Style for a new Document | **Decided (review 2026-10-24):** the app carries no numbers of its own and uses 02 §4.2's default Style verbatim (Tangent Bézier for Screen/Print, Width 0.3 cell, Gap 0.5 × Width, Pointed Cusp, Per Strand Okabe–Ito, Ribbon stroke with 0.15 w kerb) |
| 2 | Default new Grid | **8×8, Border Closed**; Anne's 5×7 Plait is a Template |
| 3 | What-if preview in M1 | **Decided (persona review 2026-10-24):** yes, behind `editor.what_if` (default on), no hover delay (*M1 as built, 2026-10-26*; the draft said 150 ms), above 3 600 Pivots only for closed, Alternating, Flip-free Knots with an `exact` prediction (§5.3); hidden while a lesson conceals answers |
| 4 | Tailwind | ~~**No** — hand-written CSS with variables; revisit if the component count passes ~60~~ **Decided (ADR 0009, 2026-10-27):** yes — the count passed ~150; Tailwind CSS 4 + daisyUI 5, legacy CSS layered beneath and retired control by control; the primitives-backed registry not adopted |
| 5 | Dark mode | **M2** as a variable theme; M1 ships light, high contrast and dyslexia. *Under ADR 0009:* one more daisyUI theme, `knot-dark`, after `knot-light` and `knot-hc` exist |
| 6 | Tablet layout in M1 | **Decided (persona review 2026-10-24):** the dedicated tablet layout (768–1023 px drawers, 44 px targets, pen/palm) is M2; **iPad Safari in landscape is a supported M1 configuration** through the ≥ 1024 px layout and is in the M1-20 device matrix. Read-only below 768 in M1. |
| 7 | `bbox` on `DisplayItem` | **Decided:** 03 §4.2 now carries `bbox: Rect` on `DisplayItem` (review edit 2026-10-24) |
| 8 | Keyboard cursor model | **Goal-column brick lattice** (§5.5) rather than cell-plus-edge; validate with a screen-reader user during M1 and switch if the zigzag confuses |
| 9 | Fast-path threshold | **≤ 900 Pivots** (≈ 21×21; *M1 as built* — the draft said 900 cells, 30×30) synchronous; measure on the Chromebook and adjust. 20×20 passes at ×4 throttling (§7.5) |
| 10 | History byte cap | **64 MB** desktop, **32 MB** web (`DEFAULT_CAP`); the oldest entries are dropped beyond it (§5.6); measure on 4 GB devices |
| 11 | Where symmetry toggles persist | In the **Document's View settings** (so a shared `.knot` reopens with the same tools), not Prefs |
| 12 | Fluent integration | **Decided by implementation (M1-18):** `fluent-bundle` directly (§9.1 notes); the ADR is still to be written |
| 13 | Is a View change undoable | **No**; View is navigation, like zoom |
| 14 | Desktop `knot://` URL scheme for share links | **No** in M1; Paste a code covers it |
| 15 | Resize limit per axis | **200**, with a performance note above 60 and LOD forcing above 100 |
| 16 | Hover halo cost at 200×200 | Halo is one extra path; if `pointerenter` on 160k items proves costly, restrict Strand hover to LOD 0 |
