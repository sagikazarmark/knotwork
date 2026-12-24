# New Document: simulated returning-expert critique

**Date:** 2026-10-31

**Status:** independent simulated-persona evaluation, not empirical user research. No participants, participant quotes, preference counts or measured human task times.

## Recommendation

**Prefer A (modal) for a returning, keyboard-heavy designer making precise Documents repeatedly.** Improve its focus and parameter-entry path before treating it as an expert workflow. B's larger preview is useful for visual inspection, but the current full page adds no shortcut to known dimensions and removes the editor from view. I would not select B universally on this evidence.

A possible later **hybrid is modal-first with an explicit expansion into a browsing page**, preserving the same candidate and cancellation contract. This is a hypothesis, not a tested third variant. Its cost is maintaining two presentations, their focus transitions, history and return behavior. Start with the smaller A improvements; add expansion only if real browsing tasks justify it.

Confidence is **moderate for this persona-specific recommendation**, high for the particular interactions reproduced below, and low for generalizing preference to real experts or other audiences. Repair B's step-focus failure before a preference study: it is an implementation disadvantage, not an inherent property of full pages.

## Method and scope

Inspected the actual live prototype at `http://127.0.0.1:8083/?prototype=new&variant=A`, then switched between A and B in-session, including their `&new=1` states. Used Bun and the repository's `apps/knotwork-app/tests/e2e/lib.ts` CDP helper, the supplied Chromium executable with `--no-sandbox`, port 9344 and profile `/tmp/opencode/review-expert`. The measured content viewport was **1440 × 857**, despite requesting a taller browser window. This was a desktop walkthrough, not mobile or assistive-technology testing.

Read `docs/archive/new-document/prototype.md` and the implementation for state/focus interpretation. Did **not** read the prior research report or persona notes before forming this critique. Browser inspection used rendered text, active-element/state inspection, fresh screenshots, native keyboard events and a real canvas click. Some navigation controls were activated through DOM clicks; explicitly counted keyboard paths used Tab and native text entry. This was not an uninterrupted keyboard-only trial.

Temporary evidence includes `/tmp/opencode/expert-a.png`, `expert-b.png`, `expert-a-edited.png`, `expert-free-preview.png`, `expert-template-b.png`, and `expert-polar-selected.png`. No application edits or restarts were made.

## Browser observations

### 1. Repeated precise Grid creation

- A opened with focus on **Close (×)**. Ten Tabs reached Columns: Create, From Template, six Source choices, Other ways to begin, then Columns. B opened on **Create** and took nine Tabs to Columns. Both present visible focus indicators.
- Entered **12 × 6** in A with native keyboard input. Enter in Rows did not create. Tab to Cancel, Tab to Create Document, then Enter did create; the editor reported **12 by 6 Grid; 6 Strands; Alternating**.
- Reopened New: **12 × 6 remained**. Switched to B: the same candidate remained, but focus moved to Create rather than staying in the parameter workflow. Changed to **13 × 6** and created via keyboard; the editor reported **1 Strand; Alternating**. Enter in Rows also did not submit in B.
- Selecting the already-selected Grid card reset **12 × 6 to 8 × 8**. Later, returning to Grid after exploring other Sources also showed **8 × 8**. This is distinct from cancellation and variant switching, which retained the draft.
- Grid labels clearly say cells; the helper text specifies closed border, no Breaks and not millimetres. Trying **6.5 rows** produced “Enter a whole number for the second dimension.” Thus this prototype cannot evaluate an expert's half-row Grid workflow.

### 2. Free graph and the first vertex

- Free graph was directly available alongside Grid. Its description says there are no vertices or edges, and Add vertex will be selected in the editor.
- The preview says **“Your first vertex goes here”**, but activating that preview did not add anything or enter the editor. Create Document is still required.
- Created an empty Free graph in B, then clicked the real canvas. Its summary changed from **0 vertices, 0 edges** to **1 vertex, 0 edges**, and the Document became modified. Repeated creation and first-vertex placement in A successfully.
- After creation, focus was on New Document, not the canvas. The canvas's generic keyboard help still described moving a Pivot cursor and changing Breaks, even in the Free graph state. I did not demonstrate keyboard-only vertex placement.

### 3. Polar and Border discovery

- Both were visible, named Source choices in both layouts, without opening Other ways to begin. A used a two-column card arrangement; B a vertical list.
- Polar exposed **Annulus / Disc / Rosette**, Sectors and Rings. Selected Disc with the native select keyboard interaction and saw the candidate update. Native select interaction did not switch A/B.
- Border exposed **Rectangle / Straight**, a real rectangular preview, and **Path width / Path height (cells)**. Selecting Straight in B changed this to **Length (cells)**. The helper text identifies a fixed **2 × 2-cell Unit** and Centreline-based path dimensions.
- A's Border view acquired an internal scrollbar at this viewport. B offered more preview space but also used more vertical space; it did not reduce the number of parameter or confirmation steps.

### 4. New while edited, replacement, Cancel, Back/Forward

- From the genuinely edited Free graph, configured a **14 × 7 Grid** candidate. Create entered **Keep your current work?** rather than replacing immediately. The study state still reported the original Free graph, modified, with a pending replacement.
- Cancel replacement returned to the same candidate. Cancelling New returned to the original **one-vertex** Free graph. A/B switching also retained the candidate and active Document.
- In both variants, browser Back after cancelling New reopened the retained candidate; Forward returned to the editor. This reflects the prototype adding a history entry on cancellation, rather than treating Cancel as browser Back.
- Also tried browser Back directly from B's replacement step: the edited Free graph remained. Forward reopened the pending replacement step. The substep itself is not a separate browser-history destination.
- After the cancellation, history and variant-switching sequence, **Undo still removed the real vertex** and returned the Free graph to zero vertices. This verifies continuity beyond the modified indicator alone.

### 5. Focus and escaping import/replacement

- A made the header/background inert. Shift+Tab from Close reached the final comparison control; Tab returned to Close, demonstrating wrap within the modal. Escape from replacement returned to the candidate; a second Escape closed New and focused New Document. The same two-stage escape worked from the in-New Pattern packs step.
- **B lost focus to BODY when entering replacement**, including when Create Document was activated by keyboard. Immediate Escape did nothing. Tab reached Cancel replacement; Escape then returned to the candidate. This is consistent with Escape being handled on `.nd-page`, while step changes remove the focused element without setting a new focus target.
- Reproduced the equivalent problem entering **Import / manage Pattern packs** in B, including keyboard activation: focus became BODY and immediate Escape did not leave the pack step. The explicit Back to New Document control worked.
- Simulate import → Browse this pack's Templates → Cancel New → reopen From Template retained the installed/enabled Workshop pack. The fixture labels clearly disclose session-only import. Cancelling New did not undo that separate operation.
- B's top-level Pattern packs utility modal closed with Escape. Thus the failure is specific to the in-page substep/focus path, not every Escape interaction in B.
- Searched for trefoil in B: three results appeared, while the previous Plait preview remained with a clear out-of-search explanation and disabled creation. Selecting Trefoil worked. This avoids accidentally creating an unmatched selection, though it requires an explicit result selection.

## Top three frictions: persona hypotheses grounded in those observations

1. **The known-dimensions path spends attention on choosing again.** Nine or ten Tabs before Columns, followed by a non-submitting Enter, is likely to feel slow on repeated creation. A's modal shape alone does not make it fast. **Smallest improvement:** on repeat Create entry, focus/select the first parameter of the retained Source; provide a documented keyboard submit action. Keep Source choices reachable and retain replacement confirmation when the active Document is modified. Production shortcut discoverability was not tested in this isolated host.

2. **B's Escape contract breaks at the moment retreat matters.** Losing focus when replacement/import opens is likely to make an expert question whether cancellation is available, despite the state being preserved. **Smallest improvement:** move focus deliberately into each new step, restore it when leaving, and ensure Escape works throughout the active New experience. Re-test with native keyboard activation. Do not interpret the present defect as evidence that a page can never work.

3. **Exploration can erase carefully entered parameters.** Retention on Cancel and A/B switching establishes an expectation that selecting Grid will not reset it. The observed reset conflicts with that expectation. **Smallest improvement:** make selecting the current Source a no-op. Next, retain each Source's parameter draft while exploring alternatives, with an explicit reset if needed. This adds a little draft-state complexity but avoids re-entry.

Additional small improvements: replace the Free graph preview's “goes here” wording with “Create, then place your first vertex on the canvas”; focus the canvas after Free graph creation; use Free-graph-specific keyboard help. A compact “12 × 6 cells · 6 Strands” candidate summary would support precision checking without requiring visual counting, but its benefit remains a hypothesis.

## A versus B versus hybrid: rationale and costs

| Direction | Benefit supported by inspection | Cost / limit | Simulated-expert judgment |
|---|---|---|---|
| **A: modal** | Parameters, preview and creation action fit together for Grid; editor/title remain partly visible; modal focus containment and staged Escape worked. | Large modal obscures most of the editor, so it supplies context rather than a useful side-by-side comparison. Border can scroll internally. Current initial focus is inefficient. | Preferred for frequent known-Source creation after the small fixes. |
| **B: full page** | Larger candidate preview, more room for Template result inspection, explicit Cancel · return to Document. | Hides the editor; spends substantial space on page heading and preview; same long field-entry path. Current substep focus needs repair. | Useful for deliberate browsing; no demonstrated repeat-creation advantage. |
| **Modal-first, expandable browsing** | Could preserve the expert's short interruption while offering room when visual choice warrants it. | Untested; additional transition, focus/history behavior and presentation maintenance. Must retain one candidate rather than create divergent drafts. | Conditional follow-up, not a reason to build two experiences immediately. |

The preference against a universal full page is intentional. Even with B's focus issue repaired, these two-field creation tasks do not establish a need to leave the editor context. Conversely, A's context is mostly peripheral; the screenshots do not establish a measurable cognitive or speed advantage.

## Do the stubs prevent learning the UX question?

**No for the basic container question:** real Grid creation, Source previews, first-vertex editing, cancellation and Undo are sufficient to compare task placement and continuity. Explicitly simulated import and replacement actions are adequate to evaluate where those steps appear and how users retreat.

**Yes for narrower claims:** session-only import cannot establish archive handling, trust or persistence; simulated Save cannot establish recovery confidence; the fixed Border Unit and omitted continuation steps cannot establish a complete expert Border workflow. Whole-row-only Grid creation limits precision coverage. The scratch editor does not establish the final app's keyboard efficiency. The comparison arrows are study controls, not a production navigation recommendation: switching preserved values but reset focus.

Treat missing production scope separately from interaction defects. In particular, B's step-focus defect materially confounds a keyboard-heavy A/B preference comparison and should be repaired before that comparison. No restart/recovery guarantees were tested.

## Two tasks for real-user validation

1. **Repeat creation, counterbalanced A/B:** ask returning designers to create 12 × 6, then 13 × 6, then reopen New and explore Polar/Border before returning to their intended Grid. Let them use their normal keyboard/mouse mix without teaching a shortcut. Record field-entry path, unintended resets, completion time, corrections and preferred presentation with reasons. Repair B focus first; distinguish preview value from habitual modal preference.

2. **Retreat without losing work, counterbalanced A/B:** create a Free graph and place a vertex, start a different candidate, reach replacement and cancel; then explore/import the labelled demo pack and return using Escape and browser Back/Forward. Ask what they expect to remain before acting, then have them verify the original vertex, candidate and imported pack, and use Undo. Record wrong turns, focus recovery, state expectations and whether full-page navigation helps or hinders confidence. Do not infer real persistence confidence from the fixture.
