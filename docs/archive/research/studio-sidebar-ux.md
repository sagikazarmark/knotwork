# Studio sidebar and inspector navigation — research note

Research date: 2026-10-30. Official documentation fetched directly for **VS Code, Penpot, Sketch and Blender**. Follows this directory’s dated, per-claim citation convention and the [Knotwork glossary](../../../CONTEXT.md). **Source facts** below describe documented behaviour; **recommendations/inferences** are proposed adaptations, not vendor guidance or measured usability results.

Problem supplied for this research: Studio’s Design / Style / Analysis / History buttons wrap across multiple lines, and closing the sidebar requires reopening it from the footer. This is treated as the reported starting point, not an independently tested application observation.

## Seven findings

### 1. Keep navigation available when its content closes

**Source facts:** VS Code documents an outer-edge Activity Bar for switching sidebar content, separately configurable Activity Bar visibility, and title-bar controls for toggling sidebars and the Panel. Blender explicitly leaves a small arrow when a region is hidden; clicking it restores that region. [S1, S5]

**Recommendation:** Collapse Studio’s content to a persistent edge rail, with a visible expand/collapse control and direct access to destinations. Clicking a destination while collapsed should open that destination immediately; reopening should restore its previous width and scroll position. A footer shortcut can supplement this.

**Tradeoff:** A rail occupies some canvas width and icons require learning. Use clear accessible names, hover/focus labels and visible active/expanded states. The full persistent rail is an inference combining these precedents; Blender documents a small reopen arrow, not that exact rail.

### 2. Separate inspector scope from editing category

**Source facts:** Sketch’s Inspector changes controls according to the selection or active tool; its document-wide settings live in a separate Document Settings window. Blender’s Properties editor distinguishes scene-related and active-object tabs and shows a data-context path. [S3, S4, S6]

**Recommendation:** Make **Document** versus **Selection** explicit scopes. Document contains Design and Style sections; Selection names the selected Pivot, Edge or Strand and exposes only supported operations/overrides. Design and Style answer “what am I editing?”; Document and Selection answer “what does this affect?” They should not become four peer tabs.

**Tradeoff:** Scope switching costs a click but keeps whole-Document settings reachable without deselecting. These sources support scope separation and contextual inspection, **not a universal Document / Selection tab convention**. In Knotwork Studio, frequent Source and Style work warrants in-workspace access rather than copying Sketch’s separate window literally.

### 3. Contextual inspection needs a stable anchor

**Source facts:** Sketch shows/hides inspector controls with context. Blender can pin the Properties editor to its current data-block so selection changes do not change the inspected target. [S3, S6]

**Recommendation:** Keep scope navigation fixed. Within Selection, update the named target and relevant controls; with nothing selected, show a short empty state. Keep Document scope available while something is selected. Initially preserve the user’s chosen scope rather than automatically stealing focus or reopening a collapsed inspector on every selection.

**Tradeoff:** Explicit scope is more predictable but less automatic. Pinning is a useful precedent if comparison workflows emerge; it also adds another state users must understand.

### 4. History and Analysis are auxiliary work, not property categories

**Source facts:** Penpot opens its history panel from a navbar history icon; inside it, History holds versions and Actions holds item changes. VS Code puts Problems, Terminal and Output in a separate Panel, normally below the editor, and supports a secondary sidebar for simultaneous content. [S2, S1]

**Recommendation:** Give History and Analysis persistent launchers, visually separated from Document/Selection. Use on-demand auxiliary content. History should describe the actual supported history semantics rather than imply Penpot-style durable versions. Analysis should present Knot counts and Validity, with any Purpose-specific Validation report clearly identified. Keep a compact Validity summary available when details are closed.

**Tradeoff:** Sharing one side-content host conserves canvas space but prevents seeing an inspector and detailed Analysis together. A resizable bottom Analysis drawer is preferable if repeated “edit → inspect result” work demonstrates that need. The analogy is to diagnostics; VS Code does not prescribe Knotwork Studio’s Analysis placement.

### 5. Resizing and collapsing solve different problems

**Source facts:** Blender documents dragging region boundaries to resize and shrinking a region to hide it. VS Code documents Panel maximize/restore, moving content between containers, and resetting content locations. [S5, S1]

**Recommendation:** Provide a visible draggable separator, keyboard-operable resizing, sensible width limits, remembered width and a reset action. Keep collapse an explicit action. At narrow widths, switch to a drawer with a persistent opener rather than compressing fields or wrapping navigation.

**Tradeoff:** Wider controls compete with the canvas; free-form docking adds considerable interaction complexity. Resizing alone cannot fix an overloaded navigation hierarchy. Exact dimensions, breakpoints and persistence rules remain proposals to validate, not numbers established by these docs.

### 6. Put View and overlay controls beside the canvas

**Source facts:** Blender locates viewport shading in the header, using mutually exclusive choices plus an options popover. Its separate Overlays header control toggles overlays and opens detailed settings. Penpot places global guide visibility in its main menu while selected-board guide configuration lives in the Design sidebar; its guides do not appear in exports. [S7, S8, S2]

**Recommendation:** Use a canvas-header **View** selector for Finished, Skeleton, Construction sheet, X-ray and Stencil preview. Put independent editing-aid visibility under a nearby **Overlays** control (or a distinct group in the same popover). Analysis owns diagnostic explanations; Overlays owns whether their canvas highlights are visible.

**Domain boundary:** Knotwork Studio’s construction-line appearance belongs to Style, and Construction sheet is a View. Do not reclassify them as disposable overlays. Penpot’s “never exported” guide rule is a source fact about Penpot, not a rule for Knotwork Studio’s Construction sheet or Artifacts. Control placement does not determine persistence: Knotwork Studio’s Document includes View settings. [Knotwork glossary](../../../CONTEXT.md)

### 7. Another permanent View tab would preserve the underlying mismatch

**Source facts:** The precedents provide contextual property controls, separately launched History/diagnostics, and header/menu display controls. Blender also permits hiding irrelevant Properties tabs. [S1–S3, S6–S8]

**Inference:** Adding View beside Design / Style / Analysis / History would mix editing categories, reports, chronology and display choices in the already constrained row. It would also require leaving an inspector to change how the Scene is shown. A header selector keeps the current View visible while editing.

**Tradeoff:** A popover hides detailed settings between uses. A dedicated display inspector could become justified by sustained, complex display configuration; these docs provide no universal maximum tab count and no proof that a fifth tab is inherently wrong.

## Recommended structure to evaluate

All details in this section are **recommendations**, not an implementation specification.

```text
Canvas header:  View [Finished ▾]   Overlays [▾]   Zoom
Canvas edge:   persistent vertical rail
                 Document
                 Selection
                 ─────────
                 Analysis
                 History
                 Collapse / Expand
Adjacent:      one resizable content host, hidden when collapsed
```

- **Document:** labelled, collapsible Design and Style sections; Source controls belong under Design. This avoids recreating the original four-way row inside another tab hierarchy.
- **Selection:** explicit target/type/count, contextual supported edits and overrides; stable empty state. A compact Document / Selection scope switch inside a single Inspector is an alternative if two rail destinations prove excessive, at the cost of less direct collapsed access.
- **Analysis / History:** rail launchers remain when their content closes; preserve inspector state when returning. Start with the shared host. Consider simultaneous bottom Analysis only if observed workflows justify the canvas-height cost.
- **Collapse:** hide content, retain rail; restore locally in one action. Preserve scope, width and section state. On small screens retain an edge opener and use a drawer.

Validate the proposal with four tasks: reopen after collapse; change whole-Document Style while a Strand is selected; adjust Design while consulting Analysis; change View/overlays without losing inspector context. Include narrow widths, long translated labels and keyboard navigation. These are research follow-ups, not completed usability tests.

## Official sources

- **S1 — VS Code, Custom Layout:** https://code.visualstudio.com/docs/configure/custom-layout — Activity Bar, visibility controls, secondary sidebar, Panel placement/maximizing and reset.
- **S2 — Penpot, Workspace basics:** https://help.penpot.app/user-guide/designing/workspace-basics/ — “File history versions,” “Guides,” “Guides visibility,” and menu controls.
- **S3 — Sketch, The Inspector:** https://www.sketch.com/docs/interface-and-settings/the-mac-app-interface/the-inspector/ — contextual selection/tool properties; official Markdown edition fetched.
- **S4 — Sketch, Document settings:** https://www.sketch.com/docs/interface-and-settings/document-settings/ — separate document-specific settings window; official Markdown edition fetched.
- **S5 — Blender, Regions:** https://docs.blender.org/manual/en/latest/interface/window_system/regions.html — “Sidebar” and “Changing the Size and Hiding Regions.”
- **S6 — Blender, Properties Editor:** https://docs.blender.org/manual/en/latest/editors/properties_editor.html — navigation, context path, visible tabs and pinning.
- **S7 — Blender, Viewport Shading:** https://docs.blender.org/manual/en/latest/editors/3dview/display/shading.html — header choices and options popover.
- **S8 — Blender, Viewport Overlays:** https://docs.blender.org/manual/en/latest/editors/3dview/display/overlays.html — header toggle, settings and statistics overlays.

Evidence limit: these are documented product precedents, not comparative user studies. Blender’s fetched `latest` pages identify themselves as the 5.2 LTS manual; live URLs can change. No recommendation depends on an unfetched Figma source.

## Icon implementation check

The first-party `dioxus-icons` README describes one Dioxus component per Lucide
icon, shared size/stroke properties, inherited `currentColor`, and compatibility
with Dioxus 0.7.x starting at 0.7.7. The published 0.1.0 crate therefore targets
the same Dioxus line used by Knotwork Studio (0.7.10). This is documentation-level
compatibility, not a completed integration/build-size test.

- https://github.com/DioxusLabs/dioxus-icons
- https://docs.rs/dioxus-icons/0.1.0/dioxus_icons/

Recommendation: use this consistent Lucide family for chevrons, panel controls,
undo/redo, settings, help and other generic UI actions. Keep labelled custom
SVGs where Knotwork Studio-specific concepts have no clear general-purpose icon. Icon-only
controls still need accessible names and keyboard/touch affordances.

## Synthesis for the current Knotwork Studio iteration

The Document/Selection proposal above is a research option, not a requirement.
For the next iteration, preserve the already learned **Design / Style**
distinction. Use a persistent right-edge navigation strip with these primary
destinations and visually separated Analysis/History launchers. Collapse only
the content, never its navigation. Scope belongs inside the inspector rather
than introducing more peer tabs now.

Consolidate display choices and editing-aid visibility into a grouped **View**
menu; keep one labelled `View: Finished` entry beside the canvas and compact
zoom at the lower-right. This removes the current ambiguous pair of adjacent
dropdown arrows and the unexplained separate Overlays control. Display-control
placement does not change which options are stored as View or Style settings.
