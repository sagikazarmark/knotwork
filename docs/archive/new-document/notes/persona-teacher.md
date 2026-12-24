# SIMULATED persona walkthrough — teacher / workshop facilitator

**Explicitly SIMULATED design evaluation, not real user research.** Date: 2026-10-30. This is a task-based thought experiment using the supplied audits and proposal. No teacher or student was observed or interviewed; no application, offline session or usability test was run. All predicted difficulties and benefits below are **hypotheses**, not empirical findings. Priorities express proposed classroom impact, not measured frequency.

## Judgment and evidence basis

**Keep the proposed separation: Home → New → Create / From Template, with app-wide Pattern packs and a distinct Learn destination. Prioritize dependable content availability and continuity over choosing a modal versus a page.** A teacher needs to distribute a recognizable starting point, get students into the same activity, and resume the right work later. A unified catalogue helps only if those tasks survive import, restart and shared-computer handover.

The scenario assumes a facilitator distributes a Pattern pack containing Templates, Presets, lessons and exercises, uses a projected demonstration, and teaches students on a mixture of personal and shared browser computers, sometimes offline. The shared/offline setting comes from the supplied persona; projected demonstration is an added scenario assumption. These are not claims about Knotwork Studio's actual users.

### Reading the evidence

- **Domain fact:** a Document contains a Design plus Style, View and Fabrication settings; a Pattern pack is a shareable collection of Templates, Presets and education content. Installation and student work are different objects. [G]
- **Audited implementation:** pack state lives at app root; Template adoption clones a complete Document. Normal Templates are not live pack references. Glyph resolution and incomplete Preset integration qualify portability claims. [P1][P3]
- **Audited implementation:** ordinary startup currently creates an active Plait; Templates and Pattern packs have separate dialogs. Home with no active Document and unified New are proposals, not existing behavior. [F1][F2]
- **Source reconciliation:** the precedents note proposes folder acquisition and copying only a Template's Design. The repository audits establish archive import in the GUI and complete-Document copying. This walkthrough follows those implementation facts and the user's proposal. It does not silently reset Template Style or promise browser folder installation. [E2][P2][P3]
- **Evidence limits:** implementation facts here are attributed to the supplied static audits, not independently reverified source or runtime observations. Product precedents demonstrate possible structures, not classroom success. [E1]

## Simulated classroom journey

Every anticipated reaction in this section is a hypothesis. Suggested labels are proposed UI text, not participant quotations.

### 1. Prepare and distribute the activity

**Task:** the teacher prepares a Pattern pack and a short instruction identifying its version, the assigned Template, and whether students should make a Document or start a lesson.

**Hypothesis:** sending an archive alongside a `.knot` Document may encourage students to try Open for both. Making Import Pattern pack secondary is appropriate for repeated use but may conceal the essential first action of a workshop.

**Revision:** retain Open Document and Import Pattern pack as distinct actions. Give Import Pattern pack a visible secondary location on Home and in From Template, with a short explanation that it adds content for reuse. If a pack reaches Open or drop, offer a clearly labelled handoff to pack import rather than a generic failure or implicit Document creation. Import preview should identify pack name, author, version and content counts; completion should link to its Templates, Presets and Learn content. Do not select or adopt its first Template automatically.

**Implementation constraint:** GUI acquisition currently accepts `.knotpack`/`.zip` archives, not arbitrary folders. The current pack-maker exports a subset—current Document, Style and chosen Materials—not a complete lesson-authoring workflow. Preparing a mixed education pack therefore needs separate authoring guidance; New must not imply that it builds such a pack. [P1][P2]

### 2. Establish that the room is ready, including offline

**Task:** before class, import on the computers students will actually use, close and reopen the browser, then rehearse the activity disconnected from the network.

**Hypothesis:** a teacher may interpret app-wide as available to every student, browser or device. A successful import message may also be read as a promise of availability next week.

**Revision:** express scope in user-facing terms: available in this browser profile for this Knotwork Studio site, with a separate retained / session-only / failed outcome. Explain that another device or profile needs its own import. Keep the distributable archive available to the teacher. Distinguish readiness of the app itself from retention of pack content; the supplied evidence does not establish that a fresh browser can launch Knotwork Studio offline. Rehearsal must cover app startup, previews, lesson instructions and required Presets, not merely the presence of a pack row.

**Implementation constraint:** browser pack storage uses localStorage, with memory fallback; archives over 1 MiB are not retained, and storage-write errors are ignored. Classroom reads installed packs but makes pack changes memory-only. These are concrete limits on a durable-install promise, not evidence about how often workshops fail. [P2]

### 3. Get every student to the assigned Template

**Task:** from Home, find the teacher's assigned Template among shipped content and installed packs, then create an individual Document.

**Hypothesis:** search by title alone is insufficient when similar titles or multiple workshop packs exist. Thumbnails can help recognition, but a student following spoken instructions needs readable names and pack context. A pack filter left over from an earlier activity could make the right Template appear missing.

**Revision:** provide one catalogue of usable shipped and installed Templates, with visible title, preview and pack/source label. Show active filters, result count and Clear filters. Search should include title, tags and pack name; details should expose stable item identity and pack version so a teacher can specify an unambiguous assignment. Retain the source label for built-ins outside packs. A no-results state should distinguish filtering from a missing or disabled pack and offer the appropriate action.

After import, offer **Show this pack's Templates** explicitly. If a pack has no Templates, say so and link to its relevant controls or Learn content. Do not present an empty Template list as failed installation. Preview a selected Template; commit through **Create Document**. Make the independent-copy behavior clear in details.

**Implementation constraint:** current static and pack Template lists are separate; the current kind filter covers only the static list. Latest-loaded content can shadow matching item ids, so a unified search must not imply that every same-id item remains independently selectable. Pack import already reports shadowing; surface it before a teacher distributes conflicting content. [F2][P2]

### 4. Import while already choosing, or while protecting existing work

**Task:** a student has selected a Template, discovers that the teacher supplied a missing pack, imports it, then returns to the choice. Another student cancels import or cancels replacing an edited Document.

**Hypothesis:** losing the query, selected card or preview would interrupt verbal classroom instructions and encourage restarting the flow. Automatically switching the pack filter after import could be equally disorienting.

**Revision:** retain New's tab, query, filters, scroll position, selected item identity and preview through Import/Manage and validation errors. Return focus to the initiating control. Keep the prior selection by default; the explicit Show this pack action may change the filter. If replacement removes or changes the selected item, explain the change and require selection review rather than silently adopting different content. Cancelled or failed import leaves the creation draft intact.

Within New, Create Document enters the existing modified-Document guard; browsing and pack import do not. Learning actions that adopt a Document must also retain their guarded path. Cancelling the guard or a Save/Download operation should return to the same New draft with the active Document intact. Import itself changes available app content and must not replace student work. Cancelling New does not roll back an explicitly completed pack installation; explain that outcome in import completion.

**Implementation constraint:** current adoption is guarded, but some creation/browser surfaces close before the unsaved-work decision resolves. Draft retention therefore needs explicit ownership, not just a redesigned dialog. [F1][F3]

### 5. Start the intended lesson and preserve progress

**Task:** students use the assigned Template for free exploration, or start a lesson/exercise that supplies instructions and learning state; later they continue the activity.

**Hypothesis:** after the Templates page disappears, students may create the right visual Document but miss the lesson runner. Teachers may also mistake saved student Documents for resumable lesson progress.

**Revision:** keep Learn visible from Home and the editor. Template details should link to associated learning content when that relationship is known; do not infer a lesson association from matching titles. Import completion and pack details should link directly to the pack's Learn listing. Label **Create Document**, **Start lesson**, **Start exercise** and **Resume lesson** distinctly. Retain corpus/reference browsing and its citations in Learn rather than dropping it during the migration.

For continuation, distinguish **Open/Recent Document**, **Recover unsaved work** and **Resume lesson**. Resume should identify the activity, step and storage scope. On a shared profile, label available progress as local progress rather than asserting it belongs to the current student; provide a deliberate Start fresh choice that does not silently overwrite another activity. Pack retention and learner progress should have separate controls and explanations.

**Implementation constraint:** learning adoption initializes a runner in addition to a Document. Classroom resumes checkpoints under specific flow/step/Template matching rules; its preferences/checkpoints use sessionStorage while its pack changes remain memory-only. Checkpoint migration for same-id lesson updates is unresolved. A saved Document alone is not an established cross-device progress-transfer mechanism. [F1][F2][P2][P4]

### 6. Return after restart, change computer, or hand over a shared profile

**Task:** the student continues next session, possibly on a different computer; another student takes over the original workstation.

**Hypothesis:** all three may be described casually as returning to work, despite requiring different retrieval actions.

| Situation | Proposed user contract and classroom consequence |
| --- | --- |
| Same browser profile and site after restart | Show verified pack retention separately from Recent, recovery and lesson progress. Do not infer that retained Templates mean student work is saved. |
| Different device or browser profile | Reimport the pack for future activities; open the student's transferred Document for existing work. Do not imply account synchronization. Normal Template copies should not require reinstalling their origin pack. |
| Shared profile | Installed content is shared at that storage scope, not assigned to a named student. Offer an explicit fresh learning start and selective local-work cleanup; avoid one reset action that also removes the teacher's packs. Do not treat all Recent/recovery/progress entries as the current student's. |
| Storage cleared or unavailable | Explain missing content and support reimport. A session-only import must remain visibly session-only; do not use reassuring retained language. |

These are proposed contracts based on local pack storage, distinct Recent/recovery storage, local-first scope and independent Template copying. They are not verified persistence outcomes on managed classroom machines. Normal copies carry concrete Design/Style and inline Capsules; external glyphs and incomplete Preset workflows need specific diagnostics before promising identical appearance and Fabrication elsewhere. [P1][P2][P3][F1]

### 7. Reimport, update or remove classroom content

**Task:** the teacher distributes a correction; a student imports the same archive again; later the teacher removes obsolete content.

**Hypothesis:** duplicate import could look like a second installation, while same-id replacement could unexpectedly change the available lesson or preview. Removal may be mistaken for deleting student Documents or, conversely, assumed harmless to every active lesson.

**Revision:** distinguish an identical already-imported archive, an intentional replacement, a downgrade, and a different pack with colliding item ids. Use stable ids and content identity, not display names alone. Show installed and incoming versions and retain existing enablement unless the user deliberately changes it. Offer identical import as a no-op, not an update that alters precedence. Refresh previews and selected-content details after replacement.

Before update/disable/remove, show concrete effects: future Templates and Presets affected, active lessons or cross-pack references affected, and known external glyph dependencies. Normal created Documents remain copies; do not describe them as linked Templates. Preserve old installation state if replacement cannot be retained. Do not silently resume an updated lesson at an old checkpoint without a compatibility decision. Disabling content, removing an archive and clearing learner progress must be separate actions.

**Implementation constraint:** current same-id import replaces and enables the entry at the end of load order, without highest-version selection. Removal does not check reverse education dependencies; thumbnail caching uses item ids; pack replacement does not request Document re-derivation. These are substantive integration gaps, not just wording issues. [P2][P3][P4]

### 8. Credit sources after leaving the catalogue

**Task:** a student or teacher later identifies the source and licence of an adopted Template or historical reconstruction.

**Hypothesis:** removing the Templates page could remove the most discoverable attribution location, particularly after the origin pack is removed.

**Revision:** show attribution in Template details and a persistent Document information surface, reachable without reopening New or reinstalling the pack. Preserve supplied author/source/licence and useful origin pack/item/version metadata as provenance, not live dependencies. Keep licence and source citation visible for lessons, exercises and corpus entries in Learn. Missing attribution should be represented as missing, not filled from assumptions.

**Implementation constraint:** Template adoption retains existing Document metadata but adds only Template identity; it does not automatically copy manifest licence or record a complete pack/version provenance record. Current attribution is also exposed through the title tooltip/accessibility text. The redesign must preserve this information and improve its durable discoverability. [P3][F2]

## Prioritized revisions

Priority reflects the hypothesized consequence for completing a workshop task. Items are recommendations, not new requirements already accepted by the project.

| Priority | Revision | Proposed acceptance boundary |
| --- | --- | --- |
| **P0 — activity availability** | Report actual retention and storage scope; distinguish Classroom session-only import. | A teacher can determine whether content will survive the intended restart. Failed writes never yield a retained-success claim. App offline readiness is tested separately. |
| **P0 — correct activity** | Unify Template browsing; expose pack identity/filter and a persistent Learn route. | Students can find the assigned version/content and distinguish a Template copy from lesson/exercise start. Disabled, filtered-out and missing content have different explanations. |
| **P0 — continuity** | Preserve New drafts through import and guarded adoption; separate progress, Documents and packs. | Cancel/error does not lose selection or replace work. Shared-profile continuation never silently assumes learner identity. |
| **P1 — acquisition clarity** | Make Import Pattern pack reachable from Home/New; route mistaken Open attempts to import. | Installing adds catalogue content, with an explicit next action; it never creates a Document implicitly. |
| **P1 — controlled maintenance** | Define identical import, replacement/downgrade, collisions, removal effects and checkpoint compatibility. | Teacher corrections cannot silently substitute a selected Template or restart/resume a changed lesson under misleading status. |
| **P1 — portability and attribution** | Preserve Template values/provenance; make glyph and Preset limitations precise. | A normal copied Document opens independently; exceptional dependencies are identified. Attribution remains accessible after pack removal. |
| **P2 — presentation refinement** | Compare page/modal density, compact widths and repeat-use shortcuts. | Choose using the classroom tasks below, with keyboard/focus behavior checked in both variants. |

## Page, modal and startup options

**Recommendation: a genuine Home resting state and navigable New page.** This is a classroom-task hypothesis: a stable destination may make projected instructions, large catalogues and returning from pack management easier to follow. Preserve the active Document while browsing New from the editor, with Back / Return to Document; absence of a Document is a real state at cold start.

| Option | Classroom hypothesis / tradeoff |
| --- | --- |
| Home with New, Open, Recent and separate recovery | Supports both starting an assigned activity and continuing work. Add secondary Learn and Pattern packs access so mixed education content is not hidden behind creation. |
| Automatically open New over empty Home | May shorten a first activity, but puts a dismissal between returning students and continuation. If offered, cancelling must reveal useful Home, not create a default Document. |
| Default Plait behind a splash or New | May make demonstration appear immediately editable, but risks students editing incidental content instead of the assigned Template. It also fails the proposed no-active-Document contract. |
| New as a large modal | May suit a quick choice while preserving editor context. Import/Manage and unsaved confirmation need deliberate transition and focus restoration; avoid competing modal stacks. |
| New as a page | Provides room for previews, attribution and pack filtering. Navigation costs and draft retention still need testing; a page does not itself solve selection loss. |

Resolve explicit Document launches and Classroom/lesson intent before generic Home/New. Present recovery deliberately without automatically adopting local work on a shared workstation. Keep ordinary Studio and Classroom startup contracts distinct. The current lifecycle's asynchronous launches and recovery, mandatory initial Document and modal focus rules make this a state-ownership decision as well as a visual one. [F1][F3]

Krita provides a documented no-Document welcome and New dialog; Blender's dismissible splash exposes default work; Penpot separates dashboard/content management from editing. None establishes a superior classroom choice. W3C modal guidance requires appropriate focus containment, Escape and return focus; page navigation instead needs coherent focus movement. Compare both using the same assigned-content and interrupted-import tasks. [E1][E3]

## Integration boundaries

These are proposed ownership and handoff rules, not implementation work performed here.

| Boundary | Responsibility / contract |
| --- | --- |
| App startup and Document lifecycle | Own no-active-Document, explicit launch precedence, Home, recovery, guarded adoption and Document identity. Pack import never adopts a Document. Reuse learning-aware adoption rather than turning lesson cards into ordinary Templates. [F3] |
| New UI draft and catalogue | Own tab/query/filter/scroll/selection and a version-aware selected candidate. Consume both static and enabled pack Templates. React to catalogue changes with refreshed previews and explicit invalidation, not silent substitution. [F2][P3] |
| Pack controller and platform storage | Own archive validation, identity/conflicts, retained/session-only outcomes, enablement and atomic replacement/removal. Storage migration and write-result handling belong here, not in New. Browser/native and Classroom policies must be explicit. [P2] |
| Learn and progress storage | Own flow/exercise adoption, checkpoint identity, fresh/resume choices, update compatibility and shared-profile cleanup. Pack installation is not lesson completion; Document transfer is not automatically progress transfer. [P4][F1] |
| Style and Fabrication consumers | Expose supported pack Presets at the point of use. Imported Style Presets currently participate, while Material/Profile/Tool app consumption and snapshot behavior are incomplete; New cannot solve these gaps by listing content counts. [P3] |
| Document format and derivation | Preserve full-copy semantics, inline Capsules and concrete settings. Define durable provenance and address external glyph/snapshot exceptions separately. Optional provenance must not become a mandatory pack reference for normal Templates. [P3] |
| Routes and accessibility | Redirect the former Templates entry to From Template; retain a separate Learn destination and pack-filtered learning links. Define Back/Escape/focus return and cold-entry behavior. Preserve corpus and attribution access. [F2][F3][E3] |
| Teacher authoring/distribution | Document archive preparation, stable identities, version labels and offline rehearsal. Full lesson authoring, learner accounts/sync and device administration are separate scope decisions, not implied by New or app-wide packs. [P1][P2] |

## Real usability test tasks — proposed, not conducted

Use consenting teachers/facilitators and learners in a future study; do not use this simulation as a substitute. Prepare clearly fictional test packs, expendable student Documents and controlled browser profiles. Use representative personal/shared computers and actual supported browsers. Observe first choices, wrong-content adoption, requests for help, recovery from errors, and explanations of what will persist. Record task completion and elapsed time if useful; set acceptance criteria before running the study. Do not manufacture results from this walkthrough.

Task prompts should describe goals without naming the intended UI path. Follow with neutral questions about expectations, then compare them with actual restart/transfer outcomes.

| Task prompt / setup | What to observe or verify |
| --- | --- |
| **Prepare tomorrow's workshop.** Give the facilitator a mixed-content archive and an existing student `.knot` Document; ask them to make the activity available and reopen the student's work. | Import versus Open confusion; understanding of installation versus Document adoption; ability to identify pack version and available content. |
| **Begin the assigned starting Design.** Supply an assignment naming a Template and pack; include similar titles and an initially restrictive filter. | Correct pack/item selection, filter recovery, usefulness of preview/text labels, accidental creation from the wrong content. Repeat with keyboard-only navigation. |
| **Add missing material without losing your choice.** Start with a selected Template and query; ask for another pack, then cancel one import and complete another. Include a replacement that changes the selected item. | Query/selection/focus retention, clarity of installation outcome, optional filter switch and explicit handling of changed selection. |
| **Keep current work and reconsider the next activity.** Begin with an edited Document, select a new Template, then cancel the replacement or Save/Download step. | Existing work preserved; return to the same candidate; no pack installation mistaken for Document replacement. |
| **Use the workshop instructions and prescribed appearance.** Ask for a lesson, an exercise and the supplied Style Preset, without mentioning Learn or Style controls. | Discoverability after removal of Templates page; distinction between Template copy and runner; understanding of unsupported Preset kinds if included. |
| **Continue next session.** Pause mid-lesson, retain a Document, restart in the same profile, then move to a fresh profile/device. Run Studio and Classroom as separate conditions. | Correct distinction among Recent, recovery, lesson Resume and reimport; expectation mismatch around session-only progress and independent Document copies. |
| **Hand over this workstation.** Seed local progress/Recent/recovery from a fictional previous learner; ask the next learner to begin fresh and the facilitator to prepare for the following class. | Whether previous progress is mistaken for current ownership; ability to clear relevant local work while retaining classroom packs. |
| **Teach offline after setup.** Disconnect a prepared browser, relaunch and start the activity. Separately test a fresh browser, an oversized archive and simulated storage-write failure. | Actual app availability, retention, previews and instructions; whether status predicts restart behavior. Distinguish technical failure from misunderstanding. |
| **Apply the teacher's correction.** Import an identical archive, then a newer same-id pack, a downgrade and an item-id collision; later disable/remove a pack used by a lesson. | Duplicate/update distinctions, version choice, preview refresh, dependency explanations, checkpoint handling and retained old state after failed replacement. |
| **Submit and credit your work elsewhere.** Transfer a normal Template-derived Document to a profile without the pack; locate attribution. Separately use a known external-glyph or Preset-limited example. | Independence of ordinary copies, preserved Style and attribution; specific exception diagnostics rather than a blanket portability promise. |
| **Compare entry surfaces on the same classroom goals.** Use page and modal prototypes for finding an assigned Template, importing mid-choice and cancelling. Compare Home-first and automatic-New startup for first-time and returning tasks. | Navigation mistakes, focus continuity, discoverability, interruptions and preference with reasons. Vary order to reduce familiarity effects; do not infer superiority from visual preference alone. |

**Decision gate:** proceed with the proposed structure as a design direction, but validate retention, correct-activity selection and continuity before claiming classroom readiness. Choose the page/modal treatment from task evidence; keep the installation, copy and progress contracts stable across variants.

## Sources

All repository facts above cite the supplied notes and their embedded primary-source references. No new external-source verification was performed.

- **[G]** [CONTEXT.md: Document/Design](../../../../CONTEXT.md#L9-L19), [Template](../../../../CONTEXT.md#L122-L124), [Preset/Pattern pack](../../../../CONTEXT.md#L213-L218).
- **[F1]** [current-flows.md, §1: startup, guards, Recent, recovery, Classroom and dialogs](current-flows.md#L9-L54).
- **[F2]** [current-flows.md, §2: creation catalogue, full-Document Templates and learning content](current-flows.md#L56-L99).
- **[F3]** [current-flows.md, §3: integration dependencies and proposed lifecycle](current-flows.md#L119-L142).
- **[P1]** [pattern-packs.md: ownership, content, acquisition and authoring subset](pattern-packs.md#L5-L60).
- **[P2]** [pattern-packs.md: import, storage, Classroom, versions and failure handling](pattern-packs.md#L62-L91).
- **[P3]** [pattern-packs.md: copying, attribution, Presets, glyphs and dependencies](pattern-packs.md#L93-L119).
- **[P4]** [pattern-packs.md: proposed ownership/lifecycle and unresolved contracts](pattern-packs.md#L121-L160); [checkpoint migration gap](pattern-packs.md#L116-L119).
- **[E1]** [precedents.md, §1: Krita, Blender, Penpot and evidence limits](precedents.md#L3-L32).
- **[E2]** [precedents.md, §2: acquisition/use recommendations and platform uncertainty](precedents.md#L34-L64).
- **[E3]** [precedents.md, §3: cited W3C modal/focus guidance and proposed page behavior](precedents.md#L66-L90).
