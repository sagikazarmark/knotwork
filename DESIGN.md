---
name: Knotwork
description: "The Drafting Table: a quiet workspace for detailed interlace."
colors:
  primary: "#0b5cad"
  primary-content: "#ffffff"
  accent-bg: "#e3eefa"
  focus: "#b4006e"
  canvas-bg: "#e9e9e6"
  base-100: "#ffffff"
  base-200: "#f6f6f4"
  base-300: "#ececea"
  base-content: "#1b1b1f"
  fg-muted: "#55565f"
  border: "#d4d4d8"
  control-border: "#7c7c86"
  editor-guide: "#007f99"
  editor-danger: "#b91c32"
  info: "#3a3f99"
  success: "#17663a"
  warning: "#8a5300"
  error: "#9b1c1c"
  error-content: "#ffffff"
  public-ink: "#142e49"
  public-muted: "#465e73"
  public-rule: "#c6d3de"
  public-wash: "#edf4fa"
  public-selection: "#c3e1ff"
typography:
  public-brand:
    fontSize: "1.6rem"
    fontWeight: 780
    letterSpacing: "-0.03em"
  public-display:
    fontFamily: "Atkinson, system-ui, sans-serif"
    fontSize: "clamp(3rem, 5.85vw, 4.75rem)"
    fontWeight: 770
    lineHeight: 1.04
    letterSpacing: "-0.03em"
  public-display-compact:
    fontSize: "clamp(2rem, 11vw, 2.65rem)"
    fontWeight: 770
    lineHeight: 1.04
  public-headline:
    fontSize: "clamp(2rem, 4vw, 3rem)"
    lineHeight: 1.04
    letterSpacing: "-0.03em"
  public-title:
    fontSize: "1.4rem"
    lineHeight: 1.04
    letterSpacing: "-0.015em"
  public-body:
    fontFamily: "Atkinson, system-ui, sans-serif"
    fontSize: "1.125rem"
    fontWeight: 400
    lineHeight: 1.5
  display:
    fontFamily: 'system-ui, -apple-system, "Segoe UI", sans-serif'
    fontSize: "clamp(1.7rem, 3.2vw, 2.8rem)"
    fontWeight: 650
    lineHeight: 1.2
    letterSpacing: "-0.035em"
  headline:
    fontSize: "1.2rem"
    fontWeight: 650
  title:
    fontSize: "1rem"
    fontWeight: 650
  body:
    fontFamily: 'system-ui, -apple-system, "Segoe UI", sans-serif'
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontSize: "0.875rem"
    fontWeight: 600
    lineHeight: 1.5
  status:
    fontSize: "0.875rem"
  measurement:
    fontSize: "0.94rem"
    fontWeight: 600
    lineHeight: 1.4
  hex:
    fontFamily: "ui-monospace, monospace"
rounded:
  selector: "0.3rem"
  field: "0.3rem"
  box: "0.6rem"
spacing:
  s1: "0.25rem"
  s2: "0.5rem"
  s3: "0.75rem"
  s4: "1rem"
components:
  public-view-selected:
    backgroundColor: "{colors.public-ink}"
    textColor: "{colors.base-100}"
    rounded: "{rounded.selector}"
    padding: "0.5rem 0.85rem"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-content}"
    typography: "{typography.label}"
    rounded: "{rounded.field}"
    height: "2.5rem"
    padding: "0 1rem"
  button-plain:
    backgroundColor: "{colors.base-200}"
    textColor: "{colors.base-content}"
    rounded: "{rounded.field}"
  button-outline:
    textColor: "{colors.base-content}"
    rounded: "{rounded.field}"
  button-ghost:
    textColor: "{colors.base-content}"
    rounded: "{rounded.field}"
  button-error:
    backgroundColor: "{colors.error}"
    textColor: "{colors.error-content}"
    rounded: "{rounded.field}"
    height: "2rem"
    padding: "0 0.75rem"
  input:
    backgroundColor: "{colors.base-100}"
    textColor: "{colors.base-content}"
    rounded: "{rounded.field}"
    height: "2.5rem"
    padding: "0 0.75rem"
  source-card:
    backgroundColor: "{colors.base-100}"
    rounded: "{rounded.box}"
    padding: "{spacing.s4}"
  tool-pressed:
    backgroundColor: "{colors.accent-bg}"
    textColor: "{colors.primary}"
    rounded: "{rounded.field}"
    padding: "0.35rem 0.15rem"
  destination-pressed:
    backgroundColor: "{colors.accent-bg}"
    textColor: "{colors.primary}"
    rounded: "{rounded.field}"
    padding: "0.35rem 0.15rem"
  validity-alternating:
    textColor: "{colors.success}"
    rounded: "{rounded.selector}"
    height: "1.5rem"
  output-proof:
    backgroundColor: "{colors.base-100}"
    padding: "{spacing.s3}"
    rounded: "{rounded.field}"
  blocked-output:
    backgroundColor: "{colors.base-100}"
    textColor: "{colors.error}"
    padding: "{spacing.s3}"
---

# Design System: Knotwork

## Overview

**Creative North Star: "The Drafting Table"**

The interlace carries the ornament. A quiet grey board surrounds the work, rulers meet at its corner, and labelled tools stay close to the hand. A maker should be able to follow a Strand across the canvas without mistaking a guide for part of the weave.

Home gives each starting choice room for an example. Studio trades that space for familiar desktop controls, a steady canvas and measurements that stay aligned as they change. Keep faux parchment, decorative Celtic borders and textured controls out of the interface. Dashboard tiles and marketing flourishes have no place in Studio.

**Key Characteristics:**

- Flat work areas with raised menus and dialogs.
- Blue for selection, a separate ring for keyboard focus.
- Compact labels, aligned values and visible units.
- Artwork colours independent of the interface theme.

## Colors

The frontmatter records `knot-light` and the separate `public-` tokens. Use the theme variables in [tailwind.css](apps/studio/tailwind.css) for all three Studio appearances. For instance, a filled primary button pairs `--color-primary` with `--color-primary-content`, which changes from white to dark ink in `knot-dark`.

| Role | Light | Dark | High contrast |
|---|---|---|---|
| Drafting Blue · actions and selection | `#0b5cad` | `#8ac4ff` | `#0033cc` |
| Selected surface | `#e3eefa` | `#233f5c` | `#ffff00` |
| Marker Magenta · focus and ruler position | `#b4006e` | `#ff92cf` | `#0000c8` |
| Drawing Board · canvas surround | `#e9e9e6` | `#12151a` | `#ffffff` |
| Panels / page | `#ffffff` / `#f6f6f4` | `#22252b` / `#191c21` | white / white |
| Text / muted text | `#1b1b1f` / `#55565f` | `#f0f1f4` / `#b6bdc9` | black / black |
| Divider / control edge | `#d4d4d8` / `#7c7c86` | `#505762` / `#858e9e` | black / black |

On the [public page](site/studio.css), use navy ink (`#142e49`) for headings, measurements and the selected view. Muted blue (`#465e73`) carries paragraphs, secondary text and the preview switch border. It measures 6.75:1 on white and 6.09:1 on the pale wash (`#edf4fa`) behind Patterns and Downloads. Reserve the pale rule (`#c6d3de`) for dividers. Links, primary actions and keyboard focus use Drafting Blue.

**The Unchanged Proof Rule.** Switch themes with a Design open. The board, rulers, guides and controls should change; the Document background, Ribbons and preview colours must stay the same. Show transparency on the export preview’s 16px checkerboard.

Use `--knot-editor-guide` for construction aids and `--knot-editor-danger` for problem geometry. Keep these separate from interface messages. Pair success, info, warning and error colours with words.

**The Second Mark Rule.** Tab to a selected tool. Its selected fill should remain visible beneath a separate 3px focus outline with a 2px offset. Inset the canvas ring by 3px to avoid clipping. High contrast uses a 4px blue outline with a 6px yellow halo and black-on-yellow pressed controls.

## Typography

The editor’s system sans stack follows the device. Settings scales the 14px root from 100% to 200% in 25-point steps. Use rem for controls and text. The hierarchy follows the task rather than a fixed ratio.

The public page uses the bundled Atkinson Hyperlegible Next variable face, with an 18px default body and tabular figures. The main heading uses weight 770 and balanced lines. Its compact range uses 11vw on narrow phones and 5vw in short landscape windows. Keep explanations within 57ch and use 0.94rem for pattern dimensions. Selected text retains navy ink on light blue (`#c3e1ff`).

- **Display and headline:** Reserve the fluid, tightly spaced display for the Home question. Home and creation section headings use the smaller headline. Studio’s brand is 1.2rem at weight 700.
- **Title and body:** Inspector headings use the title role. Home and creation paragraphs use 1.65 line height; inspector copy runs at 0.875rem with 1.55 line height for paragraphs and lists.
- **Labels and readouts:** Standard buttons use the label role. Rail labels tighten to 1.3 line height. Use tabular figures for zoom and slider values, monospace for palette hex codes and 9px labels on rulers.
- **Measurements and actions:** Use 0.94rem for field values, proof measurements and corrective actions, including compact buttons. Align numbers with tabular figures. Let the control grow when its label wraps.
- **Dyslexia preset:** Honour the local OpenDyslexic, Atkinson Hyperlegible and Verdana fallbacks, 0.05em letter spacing, 0.12em word spacing, upright text and 70ch paragraph limit.

## Layout

The public page centres a 90% wrapper capped at 65rem. At 43rem and below, stack the introduction, preview and launch in reading order. At heights up to 46rem, tighten these gaps and cap the stacked drawing at 28svh. Short landscape windows at least 34rem wide and at most 30rem tall use two columns and a 49svh drawing cap. Keep both the switch and primary link in the opening view at 320 × 568 and 844 × 390.

Home scrolls within the viewport. Its centred 70rem column fits two equal choices with a 1.2rem gap when each can take at least 21rem. New Document gives choices and detail a 1.25:1 split with a 2rem gap. Stack them below 38rem of container width. Keep actions accessible while the catalogue and detail scroll independently on wide screens.

Studio fills 100dvh. A wrapping header and status bar frame a workspace with a 5rem tool rail, flexible stage, 6px separator, resizable inspector and 6rem destination rail. The inspector starts at 288px and ranges from 260px to 40% of shell width, capped at 480px. Collapsing it leaves the destinations available. Keep the 24px rulers and at least 184px of canvas height when space is tight.

| At or below | Adaptation |
|---|---|
| 1100px wide | Tighten the header and hide inline Document actions. |
| 1023px wide | Move the open inspector below the stage at `clamp(184px, 38%, 15rem)` of the work area. |
| 800px wide | Stack creation choices above detail and stack Home’s lower sections. |
| 639px wide | Use horizontal tools and destinations, a two-row header and a `clamp(184px, 33%, 15rem)` inspector row. Below 22rem of container width, move destinations above the drawing when the inspector opens. |
| 480px wide | Stack Home’s two starting choices. |
| 600px high | Trim bar padding. At 800–1023px wide, keep the inspector beside the stage at `min(32vw, 20rem)`. |

Use `--knot-s1` through `--knot-s4` for quarter-rem increments. Inside the inspector, field grids use 0.75rem row gaps and 1rem column gaps. Stack palette actions at a 19rem container width and choice actions at 16rem.

## Elevation & Depth

**The Temporary Layer Rule.** Separate permanent work areas with tone and borders. Use a cast shadow when a menu or dialog covers the workspace, or when a fabrication preview needs a visible sheet edge.

| Shadow | CSS `box-shadow` |
|---|---|
| Fabrication sheet | `0 1px 4px rgb(0 0 0 / 0.25)` |
| Popover (`shadow-lg`) | `0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)` |
| Modal box | `0 25px 50px -12px oklch(0% 0 0 / 0.25)` |

Controls have zero theme depth and noise. The Strand reveal fades in over 400ms ease-out. Locating a fabrication finding pulses its ring three times at 450ms ease-in-out. Reduced motion removes animations and transitions.

## Shapes

Keep the stage, rulers and panel junctions square. Use the field radius on buttons and inputs, selector radius on badges and box radius on cards, menus and dialogs. Normal controls have 1px borders; high-contrast controls use 2px. Use 1.25rem Lucide icons for common commands and the custom SVG marks for Breaks and Sources.

## Components

### Public patterns

Lead with one working drawing beside the editor link. Finished and Centrelines share the same footprint and a labelled radio group. Keep the measurements and launch stationary when switching views. Name Studio’s **View → Skeleton** alongside the construction drawing. Increase contrast only on this fine-line preview. If a view fails, keep the available drawing, mark the unavailable choice and offer Retry.

Show square motifs side by side and give long borders a full row with less vertical padding than horizontal. Render illustrations from their downloadable `.knot` files. For print instructions, pair the settings with the measured boundaries and page-fit verdict from the same Studio capture.

### Editor

- **Buttons — direct commands.** Fill Create and Export with the primary colour. Use a plain surface for routine actions, an outline for Cancel, ghost for quiet navigation and error for destructive confirmation. Small buttons are 2rem high with 0.75rem horizontal padding. Hover darkens the applicable fill by mixing in 7% black in OKLab. A momentary press moves down 0.5px. Disabled buttons lose the strong fill and ignore pointer input.
- **Fields — a label beside its value.** Use the control edge at rest, ink on focus and the shared keyboard ring. Keep 2.5rem clear at the end of selects for the caret. Pair each palette swatch with a hex field and put errors below the pair.
- **Source cards — choose by construction.** Show a 1.5rem diagram, title and short explanation. Hover turns the border blue. A pressed card adds a 1px primary outline and selected fill. On narrow screens the explanation moves to the detail area.
- **Studio rails — tools on the left, destinations on the right.** Stack icon over label on desktop. Pressed tools use a primary edge; both rails use primary text on the selected surface. Keep Design and Style available when the inspector collapses. Separate Analysis and History from editing destinations.
- **Validity badge — a report that opens Analysis.** Use an outlined text button: success for Alternating, info for Open and warning for Non-alternating. Keep the name visible alongside the counts.
- **Appearance — one preference across Studio.** Place the theme menu beside Settings on Home and at the right of the editor status bar. Show the current choice on the trigger and mark it with a check in the menu. Switching themes never changes the artwork.
- **Menus and dialogs — temporary work areas.** Anchor menus to their triggers, constrain them to the viewport and scroll their contents. Keep the editor mounted under dialogs. Hold the header and actions steady only when there is room for the form.

### Output proof and recovery

**The Maker’s Proof Rule.** Before committing, show what the maker will produce, what the entered length measures, whether the result fits and how to correct it.

- Start **As designed**. Name the measured boundary: Construction Grid for dot spacing, finished artwork for the outer Ribbon edges, including Frame for an outside cut. Keep the choice per Purpose. An existing `longest` setting or CLI `--size` still means construction extent. Never resize the editable Design to fit an output.
- Show width × height and units in the proof. Mark the selected row with a strong edge and a heavier boundary diagram. A 70 × 70 mm motif with 15 mm on each side makes a 100 × 100 mm stencil. Changing the Frame margin holds the selected measurement fixed. Report paper fit and page count separately from artwork size.
- **Checking:** replace the old verdict while geometry changes. **Ready:** enable the action after the current check. **Invalid input:** mark the field, label the last preview and suspend the verdict. **Blocked:** link the action row to the report. Explain each cause once, retaining the underlying measurements. Force requires explicit confirmation of the reviewed settings; focus the confirmation, return to its trigger on dismissal and revoke approval after a change.
- Close retains valid Document settings. Reserve Cancel for abandoning a pending action. Only mention a scale bar that will be printed, using the planned length.
- For repeated failures, group the diagnosis and its remedy but keep every location available. Preview a proposed correction first. Label changes to the Document separately from changes to the output, and offer Undo for both.

### Reflow checks

Test at 390 × 844, 800 × 800 and 1440 × 900, at 100% and 200% UI scale. Tab from the field to a correction and back; check Escape and visible focus. Keep every action reachable without horizontal scrolling. Below 40rem of body width, stack proof and settings. Below 23rem of dialog space width or 34rem of height, scroll the whole dialog. Keep labels with values, and reserve room for dimensions when the inspector opens.

## Do's and Don'ts

### Do:

- **Do** give touch and pen controls at least 44px in each direction, including the clickable label where applicable.
- **Do** keep units next to measurements and right-align slider values in their 6.25rem column.
- **Do** put custom layout in the `knot` layer and focus, contrast and touch overrides in `knot-a11y`.

### Don't:

- **Don't** recolour the Design when the user changes the interface theme.
- **Don't** use a faint divider as a field boundary or colour alone to report Validity.
- **Don't** shrink labels or touch targets to fit a short window. Trim padding and let the controls scroll.
