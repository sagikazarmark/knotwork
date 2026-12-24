# Studio editor shell

Status: implemented (2026-10-29). See [release readiness](../release-readiness.md) for the latest performance and device checks.

## Navigation revision — 2026-10-30

This revision supersedes the earlier header, inspector and status placement below:

- The right-edge Design/Style navigation remains visible when content collapses;
  Analysis/History are visually separated auxiliary destinations. Category labels
  do not wrap. Compact navigation stays attached to the sheet, never the footer.
- Inspector content is resizable by pointer and separator arrow keys, with bounds
  and double-click reset. Width and category survive collapse within the shell.
- Language lives in Settings. Top menus are Knotwork Studio, Document and Tools. Tools
  contains Sandbox and construction playback, not a generic Design navigation
  item. Export is an explicit menu with Export and Print destinations.
- `View: <current View>` beside the canvas opens one grouped popover containing
  View selection, its applicable options, and **Show on canvas** editing aids.
  No separate Overlays control or adjacent unlabeled settings arrow remains.
- The footer holds status and compact zoom; Fit and 100% live in its dropdown.
- Generic shell icons and chevrons use `dioxus-icons` 0.1 / Lucide, with accessible
  names on controls. Custom Break/Edge-state marks remain domain-specific SVGs.
- Added `studio_navigation.ts` checks actual menu/text geometry, persistent local
  reopening, consolidated display controls, and pointer/keyboard resizing.

## Goal and scope

Keep the canvas central and commands predictable. Studio starts on Home with
no active Document. Creating, opening or recovering a Document brings up the
editor with its tool rail and single inspector.

The canvas-heavy workflow (Break → Width/colour → undo → View) and the
settings-heavy workflow (Symmetry → Break → Style → Source) must both remain
complete. A wide Design must benefit from the single inspector. The deliberate
tradeoff is one inspector category at a time instead of simultaneous Design
and Style panels.

This specification supersedes the ordinary editor's two-panel/toolbar layout
in 07-app §4.3. Existing output
and Template dialogs remain real and feature-complete; a wholesale redesign
of their contents is outside this shell migration.

## 1. Stable command regions

1. **Header:** Knotwork application menu, Document menu/title, lifecycle status,
   Undo/Redo, History, Share and Export with direct Print access.
2. **Tool rail:** labelled, Source-appropriate editing tools. No Document or
   application navigation in this rail. Mask paint/flood may share an entry
   only if both remain discoverable in tool options. Pan and Measure remain
   available. Tool variants unsupported by a Source are not offered.
3. **Tool/context strip:** selected tool and useful guidance; active Symmetry,
   selection and scope; what-if information and the Global flip offer. Long
   guidance may elide, but state and actions must remain accessible. Frequent
   options may use labelled menus; no wrapping multi-row command toolbar.
4. **Canvas:** the existing Canvas component, preserving its DOM through
   modal navigation and inspector changes. Keep viewport navigation; do not
   automatically fit an already navigated canvas on category changes.
5. **Inspector:** Design and Style are permanent navigation choices. Analysis
   and History never replace/hide them. Lesson/Exercise can add a contextual
   category; during lessons retain the existing Style-access restriction.
6. **Status/View strip:** counts and Validity open Analysis; View and its
   options, overlays, zoom/fit/100%, units and lifecycle feedback. Notices and
   derivation progress remain visible. All commands remain reachable compactly.

## 2. Inspector state and behaviour

- A typed category and open state belong to Session UI state. Separate wide
  visibility preference from compact visibility; resizing must not overwrite
  either. Compact starts closed, wide starts open with Design or Style.
- Selecting a category always selects **and opens** it. Closing uses a separate
  button or Escape from inside the inspector. No opener doubles as a toggle.
- Retain Design/Style bodies mounted, using `hidden` for inactive content;
  preserve scroll, native disclosures, unfinished quantities and validation.
  Analysis/History also have one mounted instance each. No duplicate DOM IDs.
- Document replacement retains category/visibility as it retains other UI
  preferences. Route dialogs preserve the shell. Restart persistence is not
  required (these are session UI choices, not Document data).
- Context-menu Strand colour opens Style, showing the existing selected-Strand
  controls. Clearly distinguish selected-Strand overrides from global Style.
- Explicit open moves focus to the selected inspector navigation/control;
  close restores a connected visible opener, otherwise the canvas. Category
  changes should not reset scroll. Hidden content is excluded from Tab/F6.
- Analysis is non-modal: locate a Crossing/Strand and continue editing. History
  contains both Design and Style edits and is reachable beside Undo/Redo.

## 3. Complete control placement map

| Existing functionality | Production home |
| --- | --- |
| New Grid/Free graph/Polar/lattice/wrapped/Border/Shape fill, Open/Recent, Save/Download, Save As, Import, underlay import, Random | Document menu; existing guarded lifecycle actions and platform labels |
| Templates | Home or Document → New → From Template |
| Learning, Pattern packs, Settings, Help | Application menu; language is in Settings |
| Document title/dirty/downloaded-copy/attribution, recovery/toasts | Existing lifecycle components; title test hook retained |
| Share, Compact-code constraints/losses/QR/paste | Real Share dialog, accessible from header/menu |
| Export and Print, Purpose/Profile/Material/Validation/format settings | Existing routed dialogs, Mod+E/Mod+P, real Artifact generation |
| Undo/Redo and jump-to-history-entry | Header and History inspector |
| Grid Break/Mask paint/flood/Select, Free graph Add vertex/Edge chain/Edge state/Move/Pin, Pan/Measure, sandbox Flip/Cut | Tool rail with Source capability filtering and contextual options |
| Grid columns/rows/Anchor/Resize/Fit field, open/closed sides | Design → Source; retain production limits and quantity rules |
| Polar/lattice dimensions, wrapping and supported Symmetry | Design → Source; retain Source-specific explanations and restrictions |
| Grid Symmetry; Join and its policy; Clear Breaks/Masks; Global flip | Design sections; active Symmetry/flip offer also visible in context |
| Free graph counts, Relax, snap, focused pin/delete/End chain, vertex Cusp | Design → Free graph and tool options; retain all operations |
| Sandbox and Cut Point/Loop/Merge/Zoomorph glyph/mirror | Design/tool options; unfinished Merge remains actionable |
| Border path drawing/finish/cancel, Unit and Corner unit, Capsule reference, fit policies/candidates/manual repeats, Terminations | Design → Border; reuse complete BorderPanel, keep drawing controls reachable |
| Capsule creation/library/placements/rotate/mirror/ports/draft cancel | Design → Capsules; retain placement interaction |
| Copy/Cut/Paste and selection count/help | Design/Edit and contextual controls; keep keyboard/context-menu paths |
| Guides, ruler-drag and keyboard add, snap, dimensions, Measure result/clear | Design → Guides; overlays/View for visibility, Measure context |
| Layers visibility/locking and underlay import/reimport/opacity/adjust/fit/upright/remove | Design → Layers & Underlay |
| Selected Strand colour/reset/fingerprint/orphan cleanup | Style → Selection with explicit scope |
| Width/Gap/cell size with units, geometry hints | Style → Ribbon/Scale; reuse QuantityField and undo coalescing |
| Curve family/turn offset/slide/Cusp/radius/segments | Style → Curves; preserve conditional controls |
| Colouring/single/Region/custom palette | Style → Colour |
| Stroke/outline/background, Art/effects/Ornament, Tool compatibility/fixes | Style sections, all existing controls retained |
| Pack and user Style presets/load/open/save/reset | Style → Presets with real platform persistence |
| Finished/Skeleton/Construction sheet/X-ray, True badge and all View options | Status → compact View selector/options; retain undo semantics |
| Rulers, construction overlay, dimensions | View/overlays; reachable at all supported widths |
| Explain/maths/corpus, Validity locate/reasons/fixes | Analysis inspector, one non-modal surface |
| Construction playback steps/play/speed/loop/scrub/maths | Analysis opener and existing playback surface; single player |
| Lessons/exercises/reveal/questions/locks/hints/check/leave | Contextual inspector category; existing learning controllers |
| Hover facts/what-if/progress/fallback/errors/zoom/units/save status | Context/status, preserving announcements |

Retain complete production components first rather than replacing them with
reduced mock controls. Use named sections/disclosures to manage density.
Section moves must not quietly remove commands.

## 4. Capability and education rules

- Grid: all Grid tools; rotate 90° requires square Grid; playback supported.
- Polar/lattice/wrapped: no Mask flood; only supported Symmetry operations.
- Border: canvas Break edits the shared Unit; Masks live in Unit/Corner editors;
  no canvas Mask tools or what-if. Ends appear only for open paths.
- Free graph: graph tools instead of Grid tools, no Grid playback; Relax gating
  and pin/vertex/edge controls remain. Sandbox adds Flip/Cut where applicable.
- Preserve production guards, not just disabled presentation, including locks.
- While lesson counts are hidden, **all Analysis content**, count/Validity
  labels and what-if remain hidden. Merely hiding Explain is insufficient.
  Do not expose selected-Strand facts by restoring Style during a lesson.
- Lesson/Exercise starts open the contextual category. Their runners stay
  mounted while switching categories so answers and progress are preserved.
- Learning runs inside Studio with ordinary
  Document guards and device-local checkpoints, without a second shell.

## 5. Document and navigation integration

Keep App providers → DocHost → Router → EditorLayout → shell + Outlet.
All replacement commands use `DocCtl` guards and adoption.
Title derives from Lifecycle and dirty history, including
downloaded-copy honesty. Preserve `data-testid=doc-title` around title text for
the existing browser-title synchronisation.

Save/Download and Save As follow platform capabilities. Keep autosave/recovery,
Recent, file drops, before-unload/desktop-close checks and toasts. Share uses
the real Compact-code flow; Export/Print use typed Route destinations and
existing OutputCtl. No new Document-format fields are needed.

## 6. Menus, keyboard, accessibility and responsive behaviour

- Dropdowns close on Escape, outside pointer and selecting a command. Opening
  another closes the first. Checkbox/quantity option forms remain open while
  editing. Escape dismisses the top overlay before reaching inspector/canvas.
- Dismissal updates the true state owner (native details or Dioxus signal).
  Restore focus for Escape; outside pointer retains its chosen destination.
  Mark popovers for the existing wheel guard. Modals keep shared focus trapping,
  Escape/backdrop dismissal and opener restoration.
- One orientation-aware roving toolbar implementation: Up/Down in vertical
  rail, Left/Right horizontally; Home/End; skip disabled/hidden controls.
  Native inputs, selects, contenteditable and composition keep their keys.
- Shell shortcuts must not take text undo/redo from editable controls; preserve
  their own Enter/Escape handlers. F6 follows header/tools/canvas/inspector/status.
- Visible selected/focus states, accurate names/pressed/expanded/controls
  relationships; touch targets at least 44×44 px on touch-capable devices.
- Wide: labelled vertical rail + docked inspector. Compact (<1024 px): inspector
  starts closed; opening reserves canvas space when practical. Small (<640 px):
  labelled horizontal tools and an inspector sheet **in layout**, not covering
  the canvas. Tool overflow may scroll locally for long Free-graph/localised
  labels; header/Document/output/inspector commands must not be stranded there.
- Preserve wide and compact visibility independently. No entire application
  horizontal overflow at 390, 900, 1280 and 1440 widths; controls also usable
  on short landscape screens and at 200% UI scale. Under 768 is best-effort
  editing for this migration; no claim of validated phone/pen support.
- Styles use the existing generated Tailwind/daisyUI stylesheet and cascade;
  accessibility rules remain authoritative. Localise every production string
  through Fluent with matching keys/variables in all seven locales.

## 7. Implementation boundaries and acceptance

Implement in independently owned areas: shell composition/layout; typed core
inspector state; full Design/Style contents; lifecycle menus/View/accessibility.
Keep production IDs for existing controls where possible. Update navigation
helpers/tests when the former two-panel model no longer applies. Geometry tests
must scope SVG paths to the canvas now that UI icons add paths.

Required checks:

1. Rust formatting/checks; focused UI/state tests while changing seams; complete
   knotwork-studio test suite at integration. Locale parity/usage tests pass.
2. Source-specific control coverage in SSR and live Grid/Free graph/Border flows.
3. Real Document actions and output routes; one canvas DOM node through dialogs;
   inspector state retained across Document replacement.
4. Native menu Escape/outside/selection, modal Escape/backdrop/focus, rail arrow
   navigation, editable undo, F6 and hidden inspector exclusion.
5. Inspector select/close/reopen, retained scroll/disclosure/unfinished input,
   Analysis never hides Design/Style; non-modal locate then edit; selected-Strand
   context-menu entry; no pre-Reveal education leaks.
6. Width/colour/edit/undo/View and Symmetry/Style/Source cycles; wide Design and
   compact inspector layout; high contrast and translated/scaled presentation.
7. Release web build and relevant existing browser scripts, including offline
   and learning. Record unavailable environment/device checks honestly.

## Review log

Two independent reviews (UX/accessibility and production parity) requested the
following clarifications. These amendments are normative and take precedence
over the general statements above:

1. **Draft lifetime:** category changes/closure preserve local drafts, subject
   to existing commit-on-blur rules. Successful Document adoption invalidates
   Document-bound drafts, errors and pending commits using the Session load
   generation; cancelled adoption changes none. Undo/history/preset changes
   reconcile fields with the model and invalidate superseded pending previews.
   Keep category/visibility choices across adoption, but not stale field text.
2. **Learning transaction:** activate Lesson/Exercise and select its category
   only after guarded adoption succeeds. Cancellation/failure preserves the
   previous runner and Document. Ordinary replacement ends the previous runner.
   Leaving a selected learning category falls back to Design. Style navigation
   remains present but unavailable during both lessons and exercises, matching
   the existing restriction. Programmatic/context-menu Style requests follow
   that rule. Counts-hidden suppresses Analysis, playback maths/counts, status
   facts and accessible announcements; exercise count policy is otherwise
   unchanged. A started runner opens once, not every time it changes an answer.
3. **Compact layout:** at 640–1023 px keep the vertical rail and put an open
   inspector in a reserved in-flow row beneath the canvas; below 640 use the
   horizontal rail and same sheet. Navigation/Close stay outside the scrolling
   inspector body. Target at least 160 CSS px canvas height; on exceptionally
   short viewports the workspace scrolls rather than clipping controls. Check
   390×844, 900×600, 900×820, 1280×800 and 1440×900, plus 200% UI scale. Under
   768 shell navigation/accessibility is mandatory; only actual editing-device
   validation is best-effort. This supersedes conflicting 07-app §§2, 4.2–4.5
   layout/height assumptions for the ordinary editor.
4. **Menu semantics:** command menu buttons use Enter/Space to open and focus
   the first enabled item; Up/Down/Home/End navigate; Escape returns to trigger;
   Tab closes and proceeds out. Option forms use normal Tab navigation, not
   menu roles. Native summary controls participate in focus discovery. Inspector
   categories are a labelled group of native pressed buttons, not partial ARIA
   tabs. Native field Escape/composition precedes overlay Escape. One Escape
   dismisses one surface only. Modal restoration from a dismissed menu uses its
   visible trigger; all restoration candidates must be visible and enabled.
5. **Targeted opening:** ordinary inspector navigation retains scroll; Strand
   colour opens Style and reveals/focuses the selection colour control. Symmetry
   entry reveals its Design section. Analysis Locate keeps Analysis mounted.
6. **Capability normalization:** rail filtering, SetTool validation and Source
   adoption share capability rules. Preserve a supported tool, otherwise choose
   Break for Grid/site Sources or Add vertex for Free graph; clear incompatible
   transient state. In particular Grid Flood → Polar and Grid Mask → Border
   must never leave an invisible active tool. Preserve supported Source Symmetry
   rules and validate direct actions. Wrapping remains a creation choice.
7. **Additional parity journeys:** Worksheet via Print; learning start/resume/
   reset/checkpoints and completion; corpus read-only versus
   editable copy, citations and locks. View choice/options remain non-undoable;
   Construction settings remain undoable Style edits.
8. **Implementation seams:** one inspector-owned landmark, stable bodies and
   Source-specific children with stable hook ordering. Navigation does not edit
   Document revisions/history. Avoid expensive Analysis recomputation when
   hidden. Test actual pointer hit testing after layout/scroll/scale changes.
9. **Release gate:** execute `just build-web` (split/CSS/precache checks)
   and size reporting; run browser prefs/offline/packs/free_graph/
   border/touch/effects and measure performance against existing results where
   feasible. Tests must navigate to visible controls rather than click hidden
   retained DOM. Keep Canvas incremental equivalence coverage. Report desktop,
   hardware, screen-reader or environment-dependent checks not performed.

The reviews approved the Studio direction, conditional on these contracts.
Implementation proceeds against this revised specification.

## Implementation and verification record — 2026-10-29

- Production entry now uses `ui/studio.rs`, complete `DesignContents` and
  `StyleContents`, real lifecycle/output controllers, and typed Session inspector
  state. All seven locales include Studio messages.
- Two independent implementation reviews covered standards and specification.
  Resolved findings: hidden Analysis work, pre-Reveal Join/Undo/Redo count leaks,
  learning focus entry, 44 px layer controls and Escape precedence. Full-shell
  browser tests additionally found and fixed an opener-selector collision and
  a 3 px View-control overflow.
- A local `SuspenseBoundary` around the routed dialog outlet prevents the first
  split-Wasm Export load from remounting Canvas or discarding inspector drafts.
- Release build, split-symbol integrity, stylesheet/precache and size gates pass.
  The eight existing release browser suites passed (103 checks total). New
  Studio integration passed 33 checks; accessibility fixture passed 16; retained
  Analysis/Style/playback suite passed 5. Rust application tests and strict
  Clippy passed, including desktop-feature quantity event tests.
- Layout checks cover 390×844, 900×600, 900×820, 1280×800, 1440×900 and 200% UI
  scale. Browser automation verifies actual visible hit targets, not hidden
  retained controls. Screen-reader and physical tablet/pen tests remain manual.

### Performance follow-up

Do not interpret the functional migration as passing the existing strict edit
latency budgets. A same-machine, isolated release comparison (five small-grid
samples, three large-grid samples; CPU×4) measured:

| Build | 20×20 toggle median | 200×200 toggle median |
| --- | ---: | ---: |
| Unmodified HEAD | 388 ms | 13.67 s |
| HEAD with closed-playback work removed | 230 ms | 4.59 s |
| Studio with playback gating and Style-warning isolation | 212 ms | 4.31 s |

Closed playback previously built additional geometry on every Design edit.
Studio mounts it only while open, preserving its Session preferences. Style
warning derivation now lives in a visibility-gated leaf so progress updates do
not rerender every retained quantity control. Profiles confirm reduced work,
but remaining geometry derivation and browser style recalculation still exceed
the strict budgets. Earlier historical device-matrix timings are not a current
HEAD baseline; further geometry/style profiling is a separate follow-up.
