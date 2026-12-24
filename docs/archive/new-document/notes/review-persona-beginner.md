# Current New Document prototype: simulated beginner critique

**Date:** 2026-10-31. **Method:** independent interface inspection and browser walkthrough through a **simulated first-time hobbyist persona**. This is not real user research: no participants, participant quotations, success rates, or measured human task times.

## Recommendation

**Use a Home-first, A-led hybrid for the next iteration:** keep Home's visual invitation and Template shortcuts, A's compact desktop chooser, and B's explicit destination-labelled cancellation. On narrow screens, make that same chooser a full-width, reliably scrollable surface with the selected candidate and primary action readily reachable. Do not automatically open the six-Source chooser for a first visit.

If choosing the **actual current** A or B today, choose **A for further walkthroughs**, not as a validated production decision. B has an observed scrolling blocker on mobile and short desktop viewports. A supports completing the mobile Template journey after scrolling. B's larger preview is attractive, but does not justify unreachable actions.

**Confidence:** high in the observed clipping, creation, selection, and cancellation behavior; moderate in the Home-first/A-led recommendation; low in predictions of beginner preference or comprehension until tested with people. Fixing B's scrolling could materially improve its standing.

## Scope and evidence

- Read `docs/archive/new-document/prototype.md`, inspected the current prototype implementation/styles to explain behavior, and inspected all five supplied screenshots: `new-home.png`, `new-modal.png`, `new-page.png`, `new-mobile.png`, and `new-templates.png` under `/tmp/opencode`.
- Walked through the live `http://127.0.0.1:8083/?prototype=new&variant=A` and `variant=B`, including fresh `&new=1` starts, with the repository's Bun `Cdp` helper and the specified Chromium executable. Used port 9343 and profile `/tmp/opencode/review-beginner`.
- Inspected fresh screenshots and rendered text/control state at **1440 × 900**, **1440 × 768**, and **390 × 844 CSS pixels**. Dimensions below describe interface geometry, not participant data.
- Most controls were activated through CDP/DOM automation. Used real CDP mouse input for the Free graph canvas, wheel input and dispatched touch start/move/end input to check scrolling. DOM activation can bypass off-screen reachability; creation success is therefore reported separately from discoverability. Mobile testing was emulation, without a physical phone or onscreen keyboard.
- No production changes or application server restarts. Temporary review automation/screenshots are under `/tmp/opencode`; this note is the only repository addition from this review. Open, Recent, Save, and pack persistence are prototype simulations; they were not treated as persistence evidence. No browser exceptions were recorded during this walkthrough.

**Persona assumptions:** a hobbyist attracted by Celtic knotwork, comfortable browsing pictures and entering dimensions, but unfamiliar with graph terminology, mathematical constructors, or Knotwork Studio's vocabulary. Their goal is an appealing editable starting point, with enough confidence to experiment and cancel. These assumptions are an analytical lens, not discovered characteristics of actual users.

## Observed interface facts and walkthrough outcomes

### 1. Finding an appealing Template and creating a copy

- Home offers two large choices and three actual knot thumbnails: Plait 5×7, Interlaced rings, and Trefoil. Clicking Home's Trefoil opens New with Trefoil selected and a large preview. It does not immediately create a Document.
- The catalogue initially contains **14 Templates**. Searching `trefoil` returns **3**: Trefoil, Trefoil on an annulus, and Triquetra in a ring. Pictures let someone choose without knowing those names.
- Selecting Trefoil and activating **Create from Template** produced **Trefoil — copy** in the scratch editor in both desktop variants. A also completed this journey at 390 × 844 after scrolling its modal.
- The detail explicitly says it creates an editable copy with the Template's Style and attribution and that the original stays in the catalogue. The resulting title reinforces this. Understanding that promise was not measured with a person.
- The Trefoil description leads with “A Free graph triangle” and crossing/Strand counts. The editor then says “Add vertex is active. Click the canvas to begin,” even though this Template already has three vertices and three edges. This is functional scratch-editor guidance, but not a particularly helpful explanation of how a novice might modify an existing Trefoil.

### 2. Precise Grid creation

- Both variants have labelled **Columns (cells)** and **Rows (cells)** fields, defaulting to 8 and 8, and a live preview. Their help says **“cell counts, not millimetres.”**
- Entering **12** and **6**, then creating, produced **Untitled Grid 12 × 6** in both desktop variants. The canvas description confirmed **12 by 6 Grid; 6 Strands; Alternating**.
- In B, cancelling the 12 × 6 candidate returned Home without adopting it; reopening New retained both values. This is useful recovery from hesitation.
- Entering zero columns in A displayed **“Use 1–40 for this interactive study”** and disabled Create. The interactive limit is a prototype constraint.
- A precise **cell-count** task is supported. Choosing a finished physical size in mm/in is not supported by New. The resulting default 12 × 6 editor displayed 120 mm and 60 mm guides, but this does not establish a chosen finished ribbon/fabrication bound. The prototype notes explicitly exclude physical fabrication bounds and complete Style/Fabrication controls.

### 3. Home versus an empty Free graph

- Home has a welcome heading, entry choices, and inspiration, with **Home** in the header; it has no editable canvas.
- Selecting Free graph says **“Start with no vertices or edges. Add vertex is selected when you enter the editor.”** Its preview says **“Your first vertex goes here”** and **“An empty Scaffold, ready for you to edit.”**
- After confirmation in B, the header became **Untitled Free graph**, the real canvas appeared, and the canvas description reported **0 vertices, 0 edges; 0 Strands**. A CDP mouse click added a real vertex and marked the Document modified.
- Starting New, cancelling back, then using Undo removed that vertex. The actual edit history survived this detour.
- The Free graph preview is not the editing surface; creation is still required. “Your first vertex goes here” sits in a non-editable preview, which is a possible misleading invitation rather than an observed failed user attempt.

### 4. Search and cancellation recovery

- **The older search screenshot is superseded.** Searching `trefoil` while Plait is selected retains the Plait preview, but the current UI explains that the selection is outside the search and **disables Create from Template**. Choosing a matching card enables creation.
- Searching `zzz` shows **0 Templates**, **No matching Templates**, and **Clear filters**. Clear filters restored all 14 Templates and enabled the retained selection. This is a working recovery route.
- A subtler retained-state issue remains: search `zzz` → Cancel → click **Trefoil on Home**. New selects Trefoil but retains `zzz`, so it still shows zero results and disables creation. Clear filters recovers it. An explicit fresh choice on Home does not clear the conflicting search.
- Escape dismissed A back to Home. B's top action states **Cancel · return Home** or **Cancel · return to Document**, which makes its destination clearer than A's plain Cancel/close icon.
- With B's labelled **Simulate unsaved changes** control, Create showed the replacement prompt. **Cancel replacement → Cancel** kept the original 12 × 6 Grid and its modified flag; reopening New retained the Free graph candidate. This checks the prompt with a simulated dirty flag, separately from the real vertex/Undo check above.
- Browser Back from New in B returned to the existing Trefoil copy. Refresh deliberately resets this memory-only study; no recovery across refresh is claimed.

### 5. Mobile scrolling and primary-action reachability

**Hard blocker in current B:** the full page grows beyond the viewport, but its `#main` ancestor is viewport-height with `overflow: hidden`; the outer body/HTML also have hidden overflow. B has no corresponding scrollable content container.

- At **390 × 844**, Grid's Create Document button began around **y=1321**. The default unfiltered Template detail's Create button began around **y=2282**, after the entire two-column catalogue.
- Wheel input and a dispatched touch drag did not move B's content; `#main.scrollTop` remained zero. Thus these actions cannot be reached by ordinary pointer/touch scrolling in the tested state. This is more than “a long page.” Keyboard focus/programmatic scrolling was not exhaustively evaluated as a workaround.
- At **1440 × 768**, B's Grid Create button remained around **y=800**, also below the clipped viewport. At 1440 × 900 it was visible. The blocker is not limited to phone width.
- Home shares that clipped outer structure. At 390 × 844 its two main entry choices were visible, but the inspiration area was at the bottom edge and lower content was clipped; the study toolbar obscured parts of the thumbnails.

**A is scrollable, but still has a discoverability problem:**

- At 390 × 844 the initial six Source cards occupy almost the whole modal. Grid parameters and Create start below view; Create began around **y=1241**.
- A's modal has its own `overflow-y: auto` container. Wheel scrolling and a dispatched touch drag moved it; the latter moved it about **548 px**, bringing Create to about **y=693**. A's Template creation also completed after scrolling.
- Selecting a matching Template highlights the card but does not automatically reveal the detail beneath the results. After selecting Trefoil among three results, Create was still around **y=1209**. The editable-copy explanation is down there too.
- A's default catalogue adds a separately scrollable results region inside the scrollable modal. The floating prototype toolbar overlaps content in several views. Both are extra friction during this study; the toolbar is study apparatus rather than a requirement of either design.

Fresh visual evidence includes `/tmp/opencode/beginner-A-trefoil.png`, `beginner-B-filtered.png`, `beginner-mobile-A-top.png`, `beginner-mobile-A-bottom.png`, `beginner-mobile-A-select.png`, `beginner-mobile-home.png`, and `beginner-B-short-desktop.png`.

## Hypothetical beginner reactions — not observations of people

- **Inspiration before construction:** pictures on Home could reassure someone that the app makes the kind of knot they want. Automatic startup instead confronts them with six constructor names before they have explored examples. The preselected colourful Grid gives a result immediately, but may suggest that constructing from scratch is the expected route.
- **Copy confidence:** the explicit editable-copy sentence and “— copy” title should reduce concern about spoiling a Template. That reassurance is much weaker if the explanation is below the mobile viewport. “Create editable copy” could communicate the promise sooner than the current action label.
- **Terminology load:** Source, Plait, Free graph, Scaffold, Wrapped, and torus arrive early. The short descriptions help, but a first-time hobbyist may spend effort deciding between technical categories rather than choosing an appealing result. Free graph could be mistaken for the general “blank start” without its explanatory text.
- **State surprise:** preserving a cancelled candidate can feel considerate; retaining an incompatible search after a new Home thumbnail choice can feel like a failed click. The explicit disabled-state explanation prevents an accidental mismatch, but does not eliminate the need to reconcile the old preview and new results.
- **Dimensions:** someone following a 12-column/6-row instruction likely has enough information. Someone thinking of a 12 cm ornament may not understand how cell count relates to the later mm guides. This is a scope/mental-model gap, not evidence that the 12 × 6 constructor is wrong.

## What the A/B comparison does and does not isolate

| Dimension | Current observation | Interpretation and cost |
| --- | --- | --- |
| Home-first vs automatic startup | Both support either URL; automatic startup selects Create/Grid. Home has direct visual Template shortcuts. | Prefer Home-first for this persona. It adds a decision/click for a known Grid task, but makes inspiration a first-class start. Startup choice is independent of A/B. |
| Modal vs full page | A keeps Home/editor visible behind a dimmed layer and uses less vertical space. B has more space and explicit return wording. | A currently offers a more contained desktop task. B can accommodate browsing well once scrolling is fixed, at the cost of leaving the editor visually and more vertical travel. |
| Source cards vs list | A has a desktop 2 × 3 card arrangement; B has a single-column list. Both become two-column cards on mobile. | B's list is easier to scan linearly; A exposes six choices compactly. The mobile issue cannot be attributed to a list that is no longer present there. Neither treatment includes visual Source examples. |
| Template browsing and preview | Both use image cards. A has two columns and a height-limited result scroller; B has three desktop columns, unrestricted results, and a larger preview. | There is no Template cards-versus-list experiment here. B offers more simultaneous thumbnails; A holds the desktop action nearer the preview. These change alongside the outer container. |

The comparison also changes padding, title height, preview size, cancellation placement, and scroll containment. The current functional defect further biases it. **Do not interpret an A preference here as evidence that beginners intrinsically prefer modals.** A fair follow-up holds content and card treatment constant while changing the container, then tests entry policy separately.

## Top three friction points and minimal next iteration

1. **P0 — Restore reachable content and actions.** Give Home/B a real viewport-constrained scroll container, verify touch/wheel scrolling at 390 × 844 and 1440 × 768, and move/collapse the study toolbar away from content. Keep the selected name and primary action visible in a compact narrow-screen footer, with content padding to avoid overlap. **Cost:** small-to-medium layout work plus scrolling/focus checks. **Confidence:** high; current B is blocked in these viewports.
2. **P1 — Keep selection, explanation, and confirmation together.** On narrow screens, selecting a card should expose its detail directly or provide an unmistakable “Preview Trefoil” continuation; do not require discovering a detail after every result. Clear conflicting search/pack filters when a Home inspiration thumbnail explicitly chooses a new Template. Keep the current disabled-selection safeguard, with a direct clear-search action beside its explanation. Label Template confirmation **Create editable copy**. **Cost:** small-to-medium responsive/state work; preserving deliberate drafts needs care. **Confidence:** high in the mismatch/distance facts, moderate in the proposed presentation.
3. **P1 — Reduce the first decision's technical burden.** Keep Home-first; place a visible knot thumbnail within or beside Start from a Template on mobile. In Create, put Grid and Free graph first and disclose less-common Sources under More Sources, so the selected fields are reached sooner. Describe the preview as “Empty Free graph — add your first vertex after creating” and retain the cell-unit explanation, adding that physical size is adjusted later. **Cost:** small content/hierarchy change; advanced constructors become one step farther away. **Confidence:** moderate; real users must establish whether the extra disclosure helps.

This minimal hybrid retains existing constructors, previews, draft retention, and replacement semantics. It costs some responsive behavior and action-footer work, rather than requiring a second creation system. Its tradeoffs are an extra Home step, less immediate access to advanced Sources, and the need to ensure a persistent action always names the correct candidate. Do not add a tutorial or a complete physical-sizing workflow merely to evaluate these fixes.

## Two real-user test tasks for the next iteration

1. **Visual choice, copy confidence, search recovery:** “Starting here, find a knot you would enjoy decorating a card with and make it your own. Before creating it, tell us what you expect to happen to the original. Try a search that gives no results, then get back to your choice.” Observe the route, use of pictures versus names, selected-preview recognition, recovery without hints, and discovery of confirmation on mobile. Ask about the original again after creation. Do not coach the participant toward From Template or Clear filters.
2. **Exact Grid, cancellation, and empty-start distinction:** “Make a Grid with exactly 12 columns and 6 rows. Make one change. Begin a different Document, then change your mind and return to your work. Finally, start with no vertices or edges and place the first vertex. Explain how that differs from the screen you first arrived at.” Observe units understood, retained work, cancellation expectations, the route to Free graph, and ability to reach the action. Ask separately how they would achieve a specified physical size; do not score an omitted fabrication workflow as a usability failure.

Run these with actual first-time hobbyists after fixing the clipping; counterbalance presentation and hold entry policy/card treatment constant when comparing containers. This review supplies hypotheses and reproducible interface findings, not their validation.
