# Actual New Document prototype: two SIMULATED task lenses

**2026-10-31 · Agent-operated prototype review, not real user research.** No teachers, makers or learners participated. These are two separate simulations, not participant findings, preferences or consensus.

## Decision summary

- **Teacher lens:** prefer **B, the New page**, for assigned-content browsing and access to app-wide Pattern packs/Learn. **Moderate confidence as a design direction; low confidence about classroom suitability.** The fixture supports navigation and session-state evaluation, but does not validate integrating a distributed Pattern pack.
- **Maker lens:** prefer a **page-first hybrid**: B for Template comparison, physical-size/settings review and narrow layouts; potentially a compact modal for familiar, short constructor tasks from an active Document. **Moderate confidence in page-first; low confidence in the optional quick modal.** That hybrid is proposed, not implemented or tested. Neither current variant supports evaluating stencil/Laser preparation end to end.
- **First revisions:** repair focus ownership on page transitions; make pack evidence genuinely discriminating; expose physical-size and settings-origin information; shorten the narrow/keyboard route to the selected candidate. Preserve the cancellation behaviour that worked.

## Method and evidence boundary

Read the [prototype brief](../prototype.md), then exercised the live application at `http://127.0.0.1:8083/?prototype=new&variant=A` and `variant=B`, including `&new=1`. Used the repository's [Bun CDP helper](../../../../apps/studio/tests/e2e/lib.ts) and the supplied Chromium 156 executable with `--no-sandbox`, in the isolated `/tmp/opencode/review-teacher-maker` profile. Port 9345 already had another review's helper on IPv4; this browser's CDP endpoint was reached at `[::1]:9345`. No app edits or restarts were performed.

Evidence labels below:

- **Observed:** live UI text, rendered DOM/layout, focus, keyboard interaction or study-state inspection from this session.
- **Source-confirmed:** implementation inspected to explain the observed behaviour; not proof of production integration.
- **Hypothesis/recommendation:** an inferred task consequence or proposed change, not a user response.

Most navigation used the helper's visible-control activation; focused trials used CDP forward Tab traversal, Enter, Escape, Ctrl+A and text entry. This was not an entirely keyboard-only journey. Reviewed the existing `new-modal.png`, `new-page.png` and `new-mobile.png` screenshots in `/tmp/opencode` as supporting visual references, not as newly captured evidence. Live measurements covered desktop, **720 × 500** and **390 × 844 CSS-pixel viewports**. Separately, CDP page-scale 2 produced a magnified visual viewport; that is pinch-like magnification, **not browser 200% zoom or an OS magnifier test**. No accessibility conformance claim follows.

The prior [teacher](persona-teacher.md) and [maker](persona-maker.md) notes supplied scenarios, not runtime evidence. This review's observations come from the actual prototype and the primary sources linked below. No additional research deliverables were created.

## Lens 1 — SIMULATED workshop teacher distributing Pattern packs

**Scenario assumption:** a teacher distributes Workshop essentials, assigns its Trefoil, and needs learners to distinguish reusable app content, their individual Document copy, and learning activities. There was no real distribution, classroom or learner.

### Observed task outcomes

| Task | Observation | Interpretation boundary |
| --- | --- | --- |
| Import from New | In A and B, From Template → Import / manage Pattern packs → Simulate import showed “Available in this session · refresh removes it”. The surface explicitly says content is for the app and cancelling New retains the session import. Import within New replaces its content rather than stacking another app dialog. | Good explicit separation of two commitments: adding content and creating a Document. No archive was selected or checked. |
| Find assigned Trefoil | Browse this pack’s Templates produced two cards: Interlaced rings and Trefoil, both labelled “Built-in · also in Workshop”. Searching Trefoil in that filter produced one result. Selection showed its description, one Strand, CC0-1.0, preview and editable-copy explanation. | Names and pack filtering support this scripted assignment. Version/author/item identity disambiguation was not exercised. |
| Cancel New, retain import | In both variants, Cancel returned to Home with adoption count 0 and the pack still imported/enabled. Focus returned to the header New Document button. | This verifies the in-memory separation. It says nothing about next week's workshop, browser restart or another computer. |
| Reopen the choice | Header New Document reopened **Create**, even though query, pack and selected Template remained in the draft. From Template exposed the retained choice again. | Partial draft retention is real; seamless return to the last activity is not. The header explicitly sets the tab to Create. [S1] |
| Disable, enable, remove | Exercised all three in both variants. Disabling while Workshop was selected produced zero results, a blank native pack selector value, a retained preview, “Enable the Workshop pack to use this selection”, and disabled Create. Re-enabling restored availability. Removal reset the filter to All. | The explanation helps, but the selected filter disappearing from the selector weakens orientation. Disabled/missing/filter states need their own visible representation. |
| Create a copy, then remove pack | In A, created “Trefoil — copy”, adoption count 1, then removed the pack through the app header manager. The same active title and adoption count remained. | The copied starting point survives this fixture's removal. Because it is built-in, this does **not** demonstrate independence from real imported assets or Presets. |
| Discover Learn | Learn is a separate header action. Its dialog displayed the Workshop lesson listing when the simulated pack was enabled; after removal the generic Learn explanation remained. | The location and distinction from Template creation are inspectable. Lesson playback, instructions and progress are absent. |

### The demo pack does not validate pack integration

**Source-confirmed:** the catalogue always iterates the static `templates::TEMPLATES`; Workshop is a membership filter over indexes 4 and 5. Import toggles booleans, and candidate adoption still instantiates a built-in Template. There is no second pack-content catalogue being merged. [S2]

Consequently, the exercise can evaluate whether someone could follow the proposed **Import → Browse → Select → Create** structure and whether the simulated installation survives cancellation. It cannot establish that imported content is discoverable when absent from built-ins, that similarly named items are distinguishable, that identity collisions resolve correctly, or that previews/Style come from the installed version. Disabling this pack cannot remove these Designs from the built-in catalogue. The advertised Style Preset and lesson count are also fixture presentation, not an integrated mixed-content pack.

**Hypothesis:** a teacher may get apparent success with the assigned Trefoil even after skipping import entirely. This fixture therefore cannot distinguish successful pack integration from successful built-in browsing. That is a limitation of the evaluation, not evidence that teachers would misunderstand packs.

**Next useful fixture:** retain the honest memory-only implementation if necessary, but introduce a uniquely named pack-only Template with visibly distinctive Style, a same-title/different-identity comparison, version/author metadata, and genuinely separate lesson/Style listings. Verify disappearance from future choices on disable/remove while an already created self-contained Document remains usable. Then separately test actual archive validation, storage/restart, update conflicts and dependencies against the real pack controller.

### App content versus Document copy

The UI's “CONTENT FOR YOUR APP”, session-only status, explicit Browse action and “editable copy” explanation are useful observed distinctions. Import did not create a Document; creation did; removal did not replace the active copy. Keep these contracts.

**Hypotheses requiring real evaluation:** students may still interpret Cancel as undoing import, treat a Template copy as a lesson start, or expect “Import once” to mean availability on every workshop computer. No comprehension was measured here. Pack completion should offer the relevant **Templates / Style Presets / Learn** destinations directly and identify actual retention scope; current completion links only to Templates within New. In A, the visible header Learn action is inert behind the modal, so reaching it requires leaving New. B keeps the header available.

### Teacher surface recommendation

| Option | Teacher-lens assessment |
| --- | --- |
| **A — modal** | Clear temporary choice and scoped Escape; desktop preview and selection fit together. App-wide Learn is behind the modal, and the Template list has its own scroll region inside the scrolling dialog. Reasonable for a short assigned choice, less attractive for preparing/importing mixed workshop content. |
| **B — page** | Keeps app destinations available and names the return destination. Its wider catalogue removes A's capped inner Template-list scroll region. Prefer for this lens, provided transition focus is fixed. At narrow widths the long catalogue can push selected details far down; page space alone does not solve that. |
| **Hybrid — proposed** | Home/New page plus focused utility dialogs is credible; B already uses dialogs for header Pattern packs/Learn. A separate quick-New modal has no demonstrated classroom benefit and adds another instruction path. Do not introduce it solely for this lens. |

**Confidence:** moderate in choosing B as the next classroom-task prototype; low in claims about discoverability without instruction, successful distribution, retention or teaching outcomes.

## Lens 2 — SIMULATED maker preparing Cut-stencil/Laser Designs with keyboard/magnification

**Scenario assumption:** a maker has an active Document, wants a physically sized candidate or an appropriately styled Template, and uses keyboard navigation and magnification. Cut stencil and Laser are distinct Purposes. No machine, Material, archive, saved Document or fabricated Artifact was involved.

### Observed task outcomes

| Task | Observation | Interpretation boundary |
| --- | --- | --- |
| Enter dimensions and inspect preview | Grid labels say Columns/Rows **(cells)** and explicitly “cell counts, not millimetres”. In a focused keyboard trial, entered **12 × 6**; SVG preview updated to `viewBox="0 0 118.9 58.9"` while focus remained on Rows. Switching variants retained the entered values. | Real candidate generation and structural sizing work. The internal SVG viewBox is not a user-facing measurement or verified fabrication envelope. |
| Specify a Border | Rectangle exposed Path width/height **(cells)**, defaults 16 × 10, and “Unit: 2 × 2 cells · path dimensions follow its Centreline”. | Clearer than unqualified width/height, but a 180 × 100 mm material-fit task cannot be completed: no physical size/units, Frame extent or derived fabrication bounds are presented. |
| Inspect Template appearance/inheritance | Trefoil details give title, topology description, Strand count, licence and a real preview; the UI promises the Template's Style and attribution in the editable copy. Created its scratch Document in the teacher trial. | No Width/Gap values, effective View, Purpose, Material, Profile, settings-origin summary or reuse-current-settings choice is exposed. Visual plausibility cannot resolve inherited fabrication values. |
| Cancel from an active Document | Created a scratch Grid, used **Simulate unsaved changes**, opened New, prepared a Border in B and a 12 × 6 Grid in A, entered the replacement prompt, then cancelled replacement and New. | Both kept adoption count 1, the active title and modified flag. The original canvas DOM node and its geometry markup compared equal before/after; candidate fields survived. The dirty flag was simulated, so this does not verify genuine edit history, Save failures, recovery or persistence. |
| Keyboard movement | From the focused Create starting-point button, Columns was **nine forward Tabs** away: From Template, six Source buttons, Other ways to begin, then Columns. Inputs and final actions were reachable; numeric entry did not move focus. In A the inspected traversal remained inside the dialog. | Functional reachability, not an efficient workflow verdict or full focus-trap audit. The trial did not cover keyboard editing of the resulting Scaffold. |
| Narrow/reflow | At 720 × 500 and 390 × 844, both variants had no document-level horizontal overflow. Both stacked all six Source choices before parameters. At 390 px the detail card was about **300.5 px wide in A versus 362 px in B**. At initial positions, its top was approximately **758 px in A / 802 px in B**. | B makes more useful width available; neither puts the chosen parameters immediately in view. A still has a constrained dialog scrollport. Keyboard traversal scrolled fields and Create/Cancel into view in the sampled narrow run. |
| Magnification | At page-scale 2, focus movement panned the visual viewport to Columns in A and B. A's sampled viewport started almost exactly at the input's top edge, leaving its label above the visible area; B's sampled position kept more context above the input. | One emulated magnification sequence suggests a label/context risk. It cannot predict OS magnifier tracking or browser zoom behaviour, and is not evidence of a disabled person's experience. |

### Reproduced focus failure: B's pack transition loses the Escape path

In fresh A and B runs, focused **Import / manage Pattern packs** and activated it with Enter:

- **A:** the manager appeared and focus moved to the dialog container. Escape returned to New's catalogue, keeping New open.
- **B:** the manager appeared but focus became **BODY**. Escape did nothing; the pack step remained open. B's Escape handler is attached to `.nd-page`, so a key event targeted at BODY does not reach it. [S1]

This is an observed transition/focus problem, not a hypothetical objection to pages. The visible Back control remains an escape route, but keyboard users must recover navigation. Return transitions also did not consistently restore the import invoker. Fix focus entry/return for pack and replacement steps before comparing perceived ease. A's containment is helpful here; it does not establish that all of A's transitions are correct.

The prototype's floating comparison controls also competed with content during narrow traversal: one sampled pass failed a centre-point hit test on the focused Other ways to begin disclosure in each variant. Another scrolled B pass did not reproduce that obstruction. Treat this as **study-chrome/scroll-position interference**, not a proven production-control defect. Reserve space for or relocate the study tools before further visual/focus comparisons.

### What the preview and copy can establish

**Source-confirmed:** candidate construction uses real builders or Template instantiation. Preview generation derives a Scene with **Purpose::Screen** and renders **Finished View**. It is not a stencil or Laser preview. [S3]

**Hypotheses:** a maker may need confidence about total occupied size and inherited settings before committing; a visually suitable Template may carry unsuitable Fabrication settings. These needs were not measured, and the prototype has no contrasting Fabrication fixtures to probe them. The omitted controls are legitimate study limits, but they prevent choosing a final New surface on fabrication-task success.

**Recommendation:** show structural counts separately from physical dimensions; distinguish Border Centreline, Ribbon bounds and fabrication bounds including a Cut-stencil Frame. Provide an explicit unit/conversion contract. Near Create, summarize Style/View/Fabrication origins and meaningful values, including unset states. Preserve Template Style by default and identify current-Document reuse explicitly if offered. Let creation proceed as an editable Document without pretending that a Finished preview is a Validation report.

### Maker surface recommendation

| Option | Maker-lens assessment |
| --- | --- |
| **A — modal** | Useful containment and familiar cancellation for a short, known constructor task. Actual desktop dimensions/preview fit; narrow content sacrifices width and requires scrolling within the dialog. Its current six-choice structure is not a compact quick-create experience. |
| **B — page** | Better starting point for parameters, settings origins, sizeable previews and narrow reflow. Explicit return-to-Document action preserves orientation when the canvas is hidden. Needs focus repair and a direct route to selected parameters/details; it is not inherently accessible by being a page. |
| **Page-first hybrid — proposed** | Prefer B for Template/physical-size decisions. Only investigate an optional compact modal if repeated-task trials show value; carry the same candidate and active Document into an explicit “More options” page without resetting them. Do not equate A/B study arrows with a validated hybrid interaction. |

**Confidence:** moderate that B is the better foundation for this information-heavy scenario; low that a quick-modal branch is worthwhile, and low on fabrication readiness or assistive-technology suitability.

## Top-priority revisions and next evidence

Priority expresses likely task impact under these scenarios, not measured frequency or an accepted implementation backlog.

1. **P0 — keyboard continuity (maker; also teacher):** focus a surviving heading/control on every page-step transition, restore the actual invoker on return, and define scoped Escape independent of accidental BODY focus. Repeat pack and replacement journeys with keyboard-only input, then real browser zoom and usual assistive setups. Keep the successful active-Document/candidate cancellation contract.
2. **P0 — discriminating pack fixture (teacher):** add genuinely pack-only content and identity/version contrasts. Represent a disabled active filter instead of removing its selected option. Demonstrate app-content versus independent-copy effects with content that actually depends on installation. Archive/storage/update/dependency checks are a separate subsequent integration gate.
3. **P0 before claiming maker-task support — physical size and inheritance (maker):** expose the quantities and settings origins needed to explain what will be created. Evaluate separate Cut-stencil and Laser scenarios with deliberately contrasting Template/current settings. Actual derived bounds and Validation reports must support any fabrication claim.
4. **P1 — reduce navigation cost:** provide a direct route to selected parameters/preview; avoid forcing narrow users past the whole Source/catalogue list after every choice. Retain the last New section on generic reopening or make the reset intentional and evident. Test a larger catalogue; do not infer scalability from two workshop cards.
5. **P1 — teaching handoff:** link import completion to relevant Learn/Style content as well as Templates. Test whether people distinguish installing content, creating their Document and starting a lesson, then independently verify retention/offline behaviour in the intended browser profile.

**Overall:** carry B forward as the shared foundation, for different reasons in each lens. The teacher case favours stable access to app content and learning; the maker case favours room for explicit physical/settings decisions and reflow. This is an evaluator's recommendation, **not agreement between fictional participants**. Resolve the demonstrated focus regression and improve the fixtures before treating either layout preference as validated.

## Primary-source pointers

- **[S1]** [Prototype host, entry/focus/navigation and step transitions](../../../../apps/studio/src/ui/new_document_prototype.rs#L260-L365); [replacement and pack steps](../../../../apps/studio/src/ui/new_document_prototype.rs#L382-L419).
- **[S2]** [Static Template filtering and simulated pack management](../../../../apps/studio/src/ui/new_document_prototype.rs#L534-L589); [Learn fixture](../../../../apps/studio/src/ui/new_document_prototype.rs#L592-L620).
- **[S3]** [Candidate construction](../../../../apps/studio/src/ui/new_document_prototype.rs#L82-L149), [details/parameters](../../../../apps/studio/src/ui/new_document_prototype.rs#L455-L529), [Template instantiation and Screen/Finished preview](../../../../apps/studio/src/core/templates.rs#L387-L415).
- [Layout rules](../../../../apps/studio/assets/new-document-prototype.css#L30-L104): modal/list scroll constraints, page catalogue, responsive stacking and study tools.
- [Declared real/simulated boundaries](../prototype.md#L36-L53); [scratch editor and modified-flag simulation](../../../../apps/studio/src/ui/new_document_prototype.rs#L624-L649).
