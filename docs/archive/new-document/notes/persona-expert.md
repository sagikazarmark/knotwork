# New Document UX — SIMULATED returning-expert walkthrough

Date: 2026-10-30. **This is an explicitly simulated persona walkthrough, not real user research.** No participant was recruited, no application/prototype was operated, and no completion times, preferences or accessibility outcomes were measured. First-person reactions below are invented analytical prompts, not participant quotations.

## Judgment and evidence boundary

**Hypothesis:** the proposed flow is a useful discovery surface but risks turning every repeat creation into catalogue navigation. Prefer **Home-first startup and a user-invoked large New Document modal for this expert persona**, provided deterministic keyboard entry, visible constructor choices and recoverable creation drafts make it quick. A New page remains a credible comparison condition; neither preference is established by evidence.

The critical revisions are to define shortcut and remembering semantics, treat replacement as a single guarded commitment, and let direct-open intent bypass startup choices. “Progressive parameters” alone does not solve precision or repeat speed.

### Inputs and labels

- **[G] Domain evidence:** [CONTEXT.md](../../../../CONTEXT.md). Document includes Design, Style, View and Fabrication; Source describes construction; Free graph permits direct Scaffold editing. [G, lines 9–23](../../../../CONTEXT.md#L9-L23), [100–105](../../../../CONTEXT.md#L100-L105).
- **[C] Reported implementation evidence:** [current-flows.md](current-flows.md), a static audit dated 2026-10-30 with links to code/specs. Its implementation claims are reported here, not independently rerun or verified.
- **[P] Reported pack evidence:** [pattern-packs.md](pattern-packs.md), also a static audit with explicit implementation/specification distinctions.
- **[R] Documentation precedents:** [precedents.md](precedents.md), first-party documentation research, not observed usability results. Its recommendations are not evidence of user preference.
- **Proposal under review:** the user's supplied Home/New/Open/Recent/recovery flow; Create and From Template tabs; discoverable supported constructors; progressive parameters; explicit Create; searchable/filterable previews including installed packs; secondary Import/Manage; app-scoped packs; cancellation to Home/current Document; learning outside New. These are assumed design intentions, not shipped behavior.
- **Simulation / hypothesis / recommendation:** all predictions, preferences, suggested interactions and priorities in this document. Citations ground constraints, not the imagined reaction.

Two disagreements in the inputs matter. C recommends automatically opening New over an empty workspace, whereas R recommends Home-first. R proposes selecting Template Design/settings, whereas C and P report that current Template instantiation copies a complete Document, including Style. For this walkthrough, keep the supplied Home-first proposal and preserve Template Style by default; explicitly settle View/Fabrication inheritance rather than silently introducing a different copy contract. [C:131–137](current-flows.md#L131-L137), [R:19–25](precedents.md#L19-L25), [P:95–104](pattern-packs.md#L95-L104).

## Simulated persona and success criteria

**Assumed persona:** a returning expert designer who knows the intended construction before opening New, uses the keyboard heavily, alternates precise Grid, Polar, Free graph and Border Designs, reopens existing Documents, and occasionally acquires a Template from a Pattern pack. Expertise in knotwork does not imply knowledge of a redesigned menu or shortcut.

**Hypothesized priorities:** predictable invocation; exact numeric entry with units; low overhead across repetitions; immediate access to an empty Free graph; visible advanced choices; no accidental replacement; clear distinction between saved Documents and recovery candidates. This persona is deliberately mixed-constructor, not merely a fast Grid user.

Success means reaching the intended editable Design with correct parameters and state. A shorter sequence that silently reuses the wrong dimensions is a failure, even if it reaches the canvas sooner.

## Walkthroughs

All numbered journeys below are **simulated against the proposal**. The described desired behaviors are recommendations, not observations.

### 1. Quick Grid, then repeat creation

**Task:** from Home create a closed 12 × 8 Grid at a 10 mm cell pitch; later create another with 12 × 10 cells.

1. Invoke New by keyboard, without first focusing a Home tile.
2. Select Grid; enter columns, rows, border closure and cell pitch in a stable order. Cell pitch should be clearly identified as a physical-scale setting associated with Style, not confused with cell count.
3. Check a compact summary: `Grid · 12 × 8 cells · closed · 10 mm cell`. Commit Create; focus moves to an appropriate editing location.
4. On the next invocation, explicitly recall the last created Grid settings, change rows and commit. Avoid traversing Template results or rereading introductory content.

**Simulated reaction:** “I know the numbers. Let me enter them without stepping through a wizard, and show me exactly what will be created.”

**Challenge:** explicit Create adds a commitment step compared with the reported immediate Mod+N creation of an 8 × 8 Grid, but a parameter form may avoid later resizing. The net speed effect is unknown. A fast default Grid is not necessarily a fast precise Grid. [C:64–68](current-flows.md#L64-L68).

**Revision:** keep basic precision controls together; progressively disclose secondary options rather than columns/rows/closure behind successive screens. Provide an accessible result summary even when a preview is pending. Do not steal focus or reset typed values when validation updates. Invalid values should identify the field and constraint without replacing the draft.

**Boundary:** half-integer Grid rows belong to the domain, but the audit reports integer-only creation controls. Decide whether this redesign adds half-row entry; do not imply it is already exposed. [G:89–94](../../../../CONTEXT.md#L89-L94), [C:85–87](current-flows.md#L85-L87).

### 2. Empty Free graph, with no compulsory setup

**Task:** start constructing a Scaffold by hand, with no sample vertices or edges.

1. Invoke New, choose **Free graph**, see “Start with an empty Scaffold.”
2. Leave optional editing-area and snapping settings alone; Create remains available with zero vertices.
3. Commit Create and reach an empty editable canvas with Add vertex ready and a concise indication of how to start. Keyboard focus must leave the creation controls predictably.

**Simulated reaction:** “Empty is the intended result. Don't ask me to select a sample knot to prove I have created something.”

**Challenge:** a blank preview can look like failed loading; a generic validation rule requiring visible geometry could block a legitimate choice. Home with no Document and an empty Free graph Document must have distinct titles/actions. The reported implementation already offers empty Free graph creation, a 200 × 140 mm editing area, 5 mm snapping and Add vertex as its initial tool; unification must not accidentally turn this into a parameter-heavy workflow. [C:68](current-flows.md#L68).

**Revision:** make Free graph visible beside Grid and Polar, with an explicit empty-state preview. Retain a named direct **New Free graph…** entry that opens this selected state, then requires Create. This sacrifices the current immediate creation step for consistency; test the cost rather than assuming it is negligible.

### 3. Discover Polar and Border without knowing the menu taxonomy

**Task A:** create an annulus with 24 sectors and 3.5 rings; later discover the rosette option.

1. Scan Create and find **Polar** without opening Advanced or Templates.
2. Choose Annulus, type sectors/rings and inspect the summary/preview.
3. Switch to Rosette. If retained values are incompatible, explain the constraint and require a deliberate correction rather than silently rounding or resetting them.

**Simulated reaction:** “I know the geometry, but I may not know which heading you put it under.”

**Evidence constraint:** the audit reports Annulus/Disc/Rosette, half rings for Annulus only, and rosette constraints involving sector count. Parameter disclosure should express these differences rather than suggesting every Polar combination is interchangeable. [C:69](current-flows.md#L69).

**Task B:** create a rectangular Border with 16 × 10 cell path dimensions, a 2 × 2 Unit and an explicit Corner unit choice; then find how to draw an open Border path.

1. Find **Border** at the same choice level as Grid/Polar/Free graph.
2. Choose rectangle; enter path dimensions and Unit dimensions in separately labelled groups, with units visible.
3. For a drawn path, show a commitment label such as **Create and draw path**, explaining that canvas point collection follows creation. Do not imply the complete Border already exists in the preview.

**Simulated reaction:** “A rectangle's dimensions and its repeating Unit are different decisions. I need both, not a generic size field.”

**Challenge:** the reported drawn-path flow adopts a placeholder before point collection. Define Escape during that subsequent tool separately from Cancel in New: recommended behavior is to cancel point collection while retaining the newly created Document with a clear retry action. It must not pretend the previous Document is still active. Imported-outline Border construction is not exposed in the audited form; avoid an enabled affordance implying it works. [C:72](current-flows.md#L72), [C:87](current-flows.md#L87).

**Advanced discovery revision:** the visible choice inventory must also cover the reported Lattice and Wrapped creation families, not just the four named in this persona. Use explanatory labels for those existing families, not new Source terminology. Shape fill needs its SVG-underlay prerequisite communicated; it is a Free graph construction operation, not a sixth Source variant. Unsupported combinations should not appear as working choices. [C:60–78](current-flows.md#L60-L78), [C:83–94](current-flows.md#L83-L94). Progressive disclosure should hide detail, not whole capabilities.

### 4. Open an existing Document, with recovery also available

**Task:** resume a named Document; in a separate run, recover its unsaved changes.

1. Ordinary launch rests on Home. Open, Recent and Recover unsaved work are independently reachable by keyboard.
2. An explicit operating-system open or supported direct link goes to the requested Document, without requiring cancellation of New or choosing the same item again.
3. Unrelated recovery remains visibly available without a second modal interrupting that open. For recovery matching the requested Document, show a targeted choice between the saved Document and recoverable work before adopting either; do not silently substitute one for the other.
4. A recovery candidate identifies its Document/origin when known and recovery timestamp. Recover is distinct from permanently discarding recovery data; Keep for later leaves it available during the session.
5. If opening fails, report the failure and retain Home or the current Document. Do not produce a default Grid as a fallback.

**Simulated reaction:** “Opening this Document was my choice. Don't redirect me into starting something new, but do tell me if newer unsaved work belongs to it.”

**Evidence constraints:** startup currently creates a default Document before later launch/recovery processing. Recovery is offered, not automatic. Recent entries without usable handles can require a picker rather than directly reopening bytes. These are reported lifecycle facts, not proof of observed race failures. [C:19–21](current-flows.md#L19-L21), [C:35–39](current-flows.md#L35-L39).

**Revision:** define launch-intent arbitration before designing Home animations or focus. Prioritize a specific open intent over generic startup presentation; serialize competing requests and preserve later ones. Keep Home actions available while recovery loads, but late discovery must not steal focus or replace work. Label Recent entries that need relocation/permission honestly. Matching saved and recovery versions needs a defined identity rule; name equality alone should not be assumed sufficient.

### 5. Cancel New while the current Document is modified

**Task:** investigate a different Source, then return to editing the existing Design.

1. With unsaved edits, open New and configure Polar. The existing Document remains intact; browsing does not prompt to discard it.
2. Cancel New (or its top-level Escape) returns to the current Document with edits, undo history, View and useful focus intact. From Home, the same cancellation returns to Home with no Document created.
3. Repeat, then commit Create. Only now resolve the current Document through Save/Don't save/Cancel, with capability-aware Download wording where applicable.
4. Cancel that replacement decision: return to the still-populated New draft, with the original Document retained behind it. Cancel New then returns to editing. Distinguish these two cancellation scopes visibly.
5. Cancel the save picker or encounter a save failure: retain both the current Document and the creation draft; never continue adoption. On successful Save or deliberate Don't save, adopt exactly once.

**Simulated reaction:** “Cancel the replacement means stop replacing. It shouldn't erase the values I spent time configuring.”

**Evidence constraint:** current guard timing differs across creation routes, and dismissed creation surfaces are not explicitly restored after cancelling replacement. Adoption starts fresh history, so users cannot rely on Undo to recover the previous Document. [C:26–30](current-flows.md#L26-L30).

**Revision:** make draft lifetime explicit, including a resumable draft after leaving New and a visible Reset. Escape first closes an open popover, then a confirmation, then New; one key event must not cascade through all three. Back/route navigation must obey the same retained-Document rule. During asynchronous saving, block edits or recheck the revision before replacement so later changes cannot be lost. The audit flags this as a regression concern, not a measured failure. [C:28](current-flows.md#L28).

**Unedited creation policy to decide:** the audit reports clean newly created Documents can be replaced without protection or autosave until edited. Recommended hypothesis: protect a deliberately committed, configured Design or Template copy as unsaved work, even before its first edit; allow a genuinely untouched empty Free graph to remain disposable. Cost: more prompts and recovery entries. Test this boundary explicitly instead of equating “not edited” with “not valuable.” [C:30](current-flows.md#L30), [C:38](current-flows.md#L38).

### 6. Occasional Template acquisition without making pack management mandatory

**Task:** find a known Template in an installed pack; import a new pack when the item is absent.

1. Choose From Template, search and filter across built-in and enabled installed-pack Templates. Keep the pack filter visible, including a clear way to remove it.
2. Select a result to inspect its actual Style, Source, source pack and attribution; only Create from Template commits.
3. Import pack opens a secondary acquisition flow. Installation returns to the catalogue, optionally filtered to that pack, while preserving the previous search/draft for return. Installation does not create a Document.
4. Cancel New. A successfully installed pack remains app-scoped; the current Document remains active. Cancelling an import before installation has no such effect.

**Simulated reaction:** “I installed it for future work too. Cancelling this creation shouldn't uninstall it, and importing it shouldn't replace my Design.”

**Evidence constraints:** packs are already app-scoped; the current Template filters do not span both catalogues. Retention has size/storage-error limitations, and externally resolved glyphs prevent an unconditional promise that removal cannot change a Document's appearance. [P:9–16](pattern-packs.md#L9-L16), [C:79–80](current-flows.md#L79-L80), [P:74–77](pattern-packs.md#L74-L77), [P:101–108](pattern-packs.md#L101-L108).

**Revision:** show accurate retained/session-only status after import and use copy-on-create language without promising complete asset independence. Preserve Template Style; don't apply remembered Grid appearance settings to it. Keep learning outside New as proposed, with a separate Learn destination; no lesson chooser should interrupt this task.

## Shortcut and remembering contract to prototype

These are **proposed semantics**, not claims about existing bindings or universal platform conventions. C reports Mod+N currently creates immediately; changing it requires visible menu/help updates. [C:66](current-flows.md#L66).

| Action/state | Proposed deterministic behavior | Cost or surprise to test |
| --- | --- | --- |
| Mod+N | Open/focus New on Create, never immediately adopt. If New is already open, focus it without resetting its draft. | Existing immediate-New muscle memory now requires commitment. |
| Named New Grid / New Polar / New Free graph / New Border entries | Enter New with that constructor selected. Keep entries discoverable in the Document menu; optional accelerators must be platform-checked. | More menu entries, but no dependence on the previously used tab. |
| Mod+O | Invoke Open from Home/editor. From New, suspend the draft and preserve it if Open is cancelled or fails; successful adoption closes New. | Another state transition to implement and explain. |
| Enter | Activate the focused control normally; selection/search must not accidentally create. | One more navigation step than global Enter submission. |
| Explicit Create accelerator | Offer a labelled, platform-checked chord such as Mod+Enter when New is active and valid. This is explicit commitment, just like the button. | Must test browser/OS interception, numeric fields and input-method composition. |
| Escape / Cancel | Leave the innermost active interaction, then New, with focus restored to its invoking context. | Needs consistent handling across page/modal, pack management and save prompts. |
| Repeated creation | A visible **Use last created settings** action recalls a constructor and its parameters for review, then Create. It never clones current edits or silently adopts. | More deliberate than sticky defaults; may still be too slow for repetition. |

**Remembering hypothesis:** distinguish a resumable unfinished draft, last successfully created settings, and explicit default settings. A cancelled experiment must not become the next default. Fresh generic New starts predictably on Create/Grid with visible defaults; show a separate Resume draft action when applicable. Retain per-constructor values within a draft when switching choices. Across sessions, reuse creation values only through an explicit recall/default choice. Do not silently restore a prior Template selection or restrictive search filter into a generic New invocation. Display active filters and provide Reset.

This favors predictability over minimum keystrokes. Test an alternative that automatically restores the last successful constructor/parameters with a prominent summary: it may be better for sustained Polar/Border work. Do not infer the winner from this persona's invented preference.

## Presentation alternatives: preferences and costs are hypotheses

### Automatic startup New modal versus Home-first

**Prefer Home-first for this persona's mixed workload.** It could remove a dismissal step when reopening or recovering work and makes no-active-Document an intelligible resting state. Cost: ordinary new creation requires invoking New before choosing parameters. A keyboard shortcut available immediately could reduce that cost, but focus readiness must be tested.

An automatic startup modal could be faster when nearly every launch starts a new Design. It must still yield to direct-open intent and cancellation must leave useful Home actions. Its costs may include unnecessary interruption, confusion over recovery precedence and a feeling that creation is mandatory. Do not make it the default merely because the surface already exists.

Krita's documented document-free welcome and user-invoked New dialog demonstrate that Home-first and a modal are compatible. Blender's splash dismisses into default work, so it is not evidence for Knotwork Studio's no-Document cancellation contract. Neither precedent measures expert speed. [R:13–17](precedents.md#L13-L17).

### Large modal versus New page

**Tentatively prefer a user-invoked large modal for this expert**, independently of R's page recommendation. Hypothesis: the visible editor context and a bounded Escape interaction make a short creation detour easier to understand. Use the same New surface from Home and editor; avoid changing semantics solely because a Document exists.

Costs: focus containment, limited space for precise Border parameters and Template browsing, nested acquisition/confirmation complexity, and possible clipping at smaller windows. The background must genuinely be inert; remembering the old Design behind it does not permit editing during replacement. Modal requirements and return-focus behavior are documented in WAI-ARIA guidance, not evidence that this proposed modal will be accessible. [R:74–76](precedents.md#L74-L76).

A page offers more room, normal navigation and fewer overlay interactions; it may win for large Template collections and constrained viewports. Its possible costs are losing visible editor context, browser Back ambiguity and a longer-feeling interruption during rapid creation. Preserve the active Document and draft equally in both variants. **Choose a page if comparative tasks show fewer errors or better keyboard navigation; do not defend the modal on preference alone.** Keep startup choice and surface choice as separate test factors.

## Prioritized revisions

Priorities are analyst judgments about likely consequence, not measured severity or frequency.

| Priority | Revision | Acceptance question |
| --- | --- | --- |
| **P0** | Specify guarded commitment and draft retention across New, Open, Templates, recovery, save cancellation/failure and asynchronous saving. | Can every cancelled/failed replacement retain the existing Document and recover the creation choices, without duplicate adoption? |
| **P0** | Resolve direct-open and recovery intents before generic startup UI; define same-Document recovery matching. | Does a requested Document open without detouring through New or being overwritten by late startup work? |
| **P1** | Establish deterministic keyboard semantics and direct constructor entry; keep explicit commitment. | Can a keyboard-heavy user predict whether each shortcut navigates, selects or creates? |
| **P1** | Define draft/default/last-created memory separately, expose summaries and Reset. | Can alternating Grid/Polar/Border work avoid both repetitive re-entry and stale-value surprises? |
| **P1** | Preserve empty Free graph and expose all supported construction families; disclose details rather than capabilities. | Can users reach empty Free graph, Polar, Border, Lattice and Wrapped without guessing an Advanced category? |
| **P1** | Specify precise values, units, validation and the post-Create drawn-Border step; decide clean-created protection. | Can users explain what exists at each step and what cancellation preserves? |
| **P1** | Unify Template results, preserve Style, and make pack installation/retention independent of creation. | Can users import once, cancel New and later find the Template without confusing installation with adoption? |
| **P2** | Compare large modal/page and optional startup shortcut policies with real users. | Do measured task outcomes support the chosen presentation across repetition, discovery and continuation? |

## Real usability test tasks — future research, not completed findings

Recruit actual returning, keyboard-heavy designers who use more than Grid; include both frequent creators and frequent reopeners. Record their prior Knotwork Studio/creative-tool shortcut habits before introducing the redesign. Use an interactive prototype for focus/navigation and an implementation-capable build for recovery/save failure. Obtain consent for recordings; collect task outcomes and interview responses directly rather than treating this simulation as participant data.

Give participants goals, not button-by-button instructions. Do not show the simulated reactions beforehand. For each task record completion, correctness, time to usable editing, navigation/keystroke burden, accidental commitments, lost state, help requests and confidence in what happened. Time alone must not override errors or work loss.

| Task prompt and setup | Observe / hypothesis challenged |
| --- | --- |
| **1. Quick precise Grid:** “Create a closed 12 × 8 Grid with a 10 mm cell pitch. Then create one with 12 × 10 cells.” Start at Home; later repeat from a clean active Document. | Time to correct Design and first edit; numeric/units errors; repeated navigation. Compare against the current immediate-New-plus-resize workflow. Does the parameter surface actually save work? |
| **2. Empty Free graph:** “Start a Design with no vertices or edges, ready to construct by hand.” | Can participants find Free graph, interpret the blank preview and start editing without looking for a Template? Does explicit Create cause meaningful delay? |
| **3. Polar discovery/validation:** “Make an annulus with 24 sectors and 3.5 rings. Now explore a rosette using 24 sectors.” | Discovery without a menu hint; response to incompatible retained values; no silent conversion. Include keyboard-only execution. |
| **4. Border precision and drawing:** “Create a rectangular Border with 16 × 10 cell path dimensions and a 2 × 2 Unit. Then start a Border along a path you draw, and abandon point collection.” | Unit/path confusion; discovery; understanding of the post-Create state and Escape. Probe imported-outline expectations without suggesting it is implemented. |
| **5. Mixed-constructor memory:** Complete Grid, Polar and Border creations, inspect and cancel a very different Grid configuration, then ask for another Grid. Repeat after restarting. | Which values/tab do participants expect? Compare explicit recall with automatic last-successful recall; log wrong-parameter creation, re-entry cost and recognition of Reset. |
| **6. Direct-open and Recent:** Launch by opening a named Document with unrelated recovery present. Separately select a Recent entry that requires locating the Document. | Does New interfere? Is delayed recovery discoverable without stealing focus? Can participants distinguish a Recent reference from a retained copy? |
| **7. Recovery choice:** Provide saved and recoverable versions with different visible edits, plus an unrelated recovery candidate. “Continue the latest unsaved work on this Design; keep the other candidate for later.” | Correct version selection, timestamp/origin comprehension, accidental discard and ability to revisit deferred recovery. |
| **8. Modified-Document cancellation:** Modify a Design, configure a new Polar Design, then decide to keep editing the original. Repeat through Create → cancel replacement, cancelled save picker and injected save failure. | Existing edits/history survive; draft values survive; focus returns logically; no accidental adoption. Also test a change made during an asynchronous save if the UI permits it. |
| **9. Template and pack boundary:** Find a named Template from an enabled pack; install another pack, cancel New, restart, and create from its Template. Include a clearly indicated session-only storage condition separately. | Search/filter coverage, actual preview/Style agreement, recognition that install differs from Create, retention expectations and response to missing content. |
| **10. Clean-but-deliberate work:** Configure and create a complex Border, make no further edits, then attempt New or exit. Contrast with an untouched empty Free graph. | Does the participant expect protection/recovery? Do prompts feel necessary or obstructive? Use this to decide the clean-created policy. |

**Comparative protocol:** counterbalance Home-first versus automatic startup New independently from large modal versus page; keep controls/defaults constant. Include both new-creation and reopening tasks so a creation-only test cannot predetermine the startup winner. Evaluate ordinary and constrained viewport sizes, keyboard focus/order, Escape, browser Back and platform shortcut interception. Test screen-reader use with participants who use it rather than inferring accessibility from keyboard success.

**Decision rule:** predefine correctness/state-preservation requirements and acceptable task-time/error differences before comparing variants. Prefer the variant that preserves work and produces correct Designs, then assess repeat speed and stated preference. Report individual task failures and participant context, not a universal “experts prefer” conclusion. This simulation supplies candidate failure cases and hypotheses only.
