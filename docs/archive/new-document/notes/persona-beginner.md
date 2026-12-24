# SIMULATED beginner persona walkthrough — New Document

Date: 2026-10-30. **This is an explicitly SIMULATED persona walkthrough, not real user research.** No participant was recruited, no application or prototype was exercised, and no completion times, quotations or observed reactions were collected. All persona reactions, predicted friction and preference rationales below are **hypotheses**. Recommendations are proposals to test, not validated findings.

## Summary and scope

**Design preference to test:** Home-first, with an inviting visual route into Templates; a New Document page; and **From Template selected on first use**, with Create equally visible. The proposed structure is plausible, but a text-only Home followed by construction choices could put two decisions between this beginner and anything attractive. Merely moving Templates into a second tab may not solve discovery.

**Persona assumption:** a first-time hobbyist unfamiliar with knot construction terminology, seeking attractive knotwork quickly and sometimes adapting an example. This does not represent every beginner: a person who arrives specifically wanting to construct a Grid may prefer Create first.

**Proposal under review, not current behavior:** startup has no active Document; Home offers New/Open/Recent and relevant recovery; New has Create and From Template tabs. Create offers Grid, Polar, Free graph and discoverable additional supported Sources, progressively disclosed parameters and explicit Create. From Template combines shipped and installed-pack Templates with previews, search and a pack filter. Import/Manage Pattern packs is secondary, packs are app-scoped, cancellation returns to Home or the current Document, and lessons/corpus live outside New.

### Evidence boundaries and terminology

Only the supplied notes and `CONTEXT.md` were read as substantive sources. Code claims here are **reported by those audits**, not independently reverified against code or at runtime.

- **Terminology:** a Document contains Design, Style, View and Fabrication settings; Source describes construction; a Template is a ready-made Design; a Pattern pack distributes Templates, Presets and other content. Keep those names, adding short explanations rather than making beginners learn the whole pipeline. [CONTEXT.md, lines 9–22, 122–124, 213–218](../../../../CONTEXT.md#L9-L22)
- **Current startup differs:** the audit reports an active 2×3 Plait Document at ordinary startup, not Home or an automatic New modal. Both startup alternatives evaluated below are redesigns. [current-flows.md, lines 13–21](current-flows.md#L13-L21)
- **Current creation differs:** the audit reports immediate Grid/Free graph creation, a separate Source dialog and a separate Templates browser. The Source dialog has a Strand-count/error line rather than a graphical preview. [current-flows.md, lines 64–80](current-flows.md#L64-L80)
- **Template fidelity:** the audits report full Document copying, including Style, when adopting a Template. The precedent note's Design-only treatment is a recommendation, not the current copy contract. For this walkthrough, preserving the selected Template's appearance is a proposed requirement; inherited View/Fabrication behavior still needs a decision. [current-flows.md, lines 79–80](current-flows.md#L79-L80); [pattern-packs.md, lines 97–104](pattern-packs.md#L97-L104); [precedents.md, line 23](precedents.md#L23)
- **Pack scope versus durability:** the audit reports app-level pack ownership and archive import, with retention limitations and ignored persistence errors. App-scoped does not establish reliable retention across restarts. The precedent's managed-folder import is a proposal, not current GUI behavior. [pattern-packs.md, lines 9–16, 66–77](pattern-packs.md#L66-L77); [precedents.md, lines 50–55](precedents.md#L50-L55)
- **Precedents are not usability evidence:** the comparison documents Krita's document-free welcome and user-invoked New dialog, Blender's splash over default work, and Penpot's dashboard separation. These support considering alternatives, not claiming that beginners prefer Home or pages. [precedents.md, lines 13–29](precedents.md#L13-L29)

## Simulated walkthrough

Each numbered scenario is a hypothetical path, not a record of a session. The Template and Grid scenarios are alternative starting paths.

### 1. First launch: looking for something worth making

**Hypothesized reaction:** Home with only New, Open and empty Recent could feel like an administrative waiting room. Open and Recent have little immediate value to this persona. An empty editor behind an automatic modal could instead suggest that something should already be there.

**Hypothesized next action:** choose New because it is the only obviously relevant action, without knowing whether it leads to a blank canvas, configuration or examples. If Create is selected and the first visible terms are Grid, Polar and Free graph, the persona may assume construction knowledge is required before exploring Templates.

**Suggested revision:** make Home visibly useful without adopting a Document: a small set of actual shipped Template previews, a prominent New Document action and a clearly labelled **Browse Templates** shortcut into the same New surface's From Template tab. Label previews as Templates, not active work. Keep Open available; show Recent and recovery when relevant rather than reserving dominant empty sections. Put a short explanation next to New: “Choose a starting Design, then make it yours.”

**Tradeoff hypothesis:** previews could turn Home into a second catalogue or bias selection toward featured examples. Keep it a small entry point into the single catalogue, not a separate search/filter experience. Recovery should remain a distinct, readable offer when present, not be displaced by promotional imagery.

### 2. Choosing a Template, then changing it

**Hypothesized reaction:** an image-led From Template tab may connect directly to the goal. However, the word Template alone may suggest a fixed result or something that cannot be changed. Search may be less useful than browsing if the persona cannot name the shape they like.

**Hypothesized next action:** scan previews, choose an attractive example, look for a larger preview and an indication that it is editable. A card that immediately creates a Document may feel like a commitment made while merely inspecting it; a selected card with no clear next action may feel unresponsive.

**Suggested revision:**

- Add “Start with a ready-made Design and change it” beneath From Template. Start with **All Templates**, spanning shipped and enabled installed-pack content; make pack membership an optional filter, not an initial decision.
- Show readable thumbnails immediately, with visible names and short visual descriptions. Search those names/descriptions as well as curated descriptive tags; do not require specialist knot names. Show active filters and **Clear filters** with empty search results.
- Let selection show a larger Finished preview and a persistent **Create from Template** action. Include “Creates your own editable Document.” Preserve the Template's Style on creation so selection has a meaningful visual promise.
- Keep pack attribution and licence accessible in details without filling every card with metadata. Show an honest, compact indication of available editing where it matters; do not imply every Template has Grid controls.
- After creation, offer a small contextual next step such as **Change colours**, with Source-appropriate guidance for changing the Design. Avoid requiring a lesson before editing.

**Hypothesized failure to challenge:** an attractive thumbnail could sell a result that opens differently, or a Free graph Template could be mistaken for a resizable Grid. Current full-copy semantics and Source-dependent tools make these concrete design questions, although no mismatch was observed here. [current-flows.md, lines 80, 89](current-flows.md#L80-L89)

**Tradeoff hypothesis:** explicit selection followed by Create adds an action compared with immediate adoption. For this exploratory persona, inspectability may be worth that cost; actual testing should determine whether the distinction is understood.

### 3. Choosing Grid: making a simple rectangular Design

**Hypothesized reaction:** Create may sound like the only “real” creation route, even though a Template also creates a Document. Grid may suggest empty graph paper; Polar and Free graph may be opaque. A form of columns, rows, border states and physical dimensions could feel like a test rather than a quick start.

**Hypothesized next action:** select Grid, accept defaults if the preview looks appealing, and try changing columns or rows to see what happens. Without a graphical preview, the persona may not understand what they have configured or why one size looks more intricate.

**Suggested revision:** keep the required tab labels but add **Create — choose how to construct your Design** and the Template explanation above. Use canonical Source names with plain descriptions and illustrative previews:

| Source label | Proposed helper text | Hypothesis being addressed |
| --- | --- | --- |
| Grid | “Start with knotwork arranged in rows and columns.” | Grid might otherwise imply a blank sheet. |
| Polar | “Arrange knotwork in rings and sectors.” | A visual example may explain unfamiliar geometry better than the name alone. |
| Free graph | “Start empty; place vertices and connect edges yourself.” | “Free” might be mistaken for the easiest automatic option. |

Keep these choices visible and provide a named, visible **More Sources** entry with representative previews and a description mentioning Border and other supported choices. Do not equate Free graph with beginner simplicity, or hide useful capabilities behind an unexplained Advanced label. The audit identifies Border and Lattice creation, plus Wrapped choices; Wrapped is a creation option, not a sixth core Source variant. [current-flows.md, lines 60–73](current-flows.md#L60-L73)

For Grid, initially show columns, rows, a modest attractive default and an updating Finished preview. Explain that these values count cells, not millimetres. Disclose optional settings on request, preserving entered values when exploring another Source or tab. Avoid asking for Style, Fabrication and knot-theory choices before an initial result. Keep **Create Document** visible, and explain invalid input beside the responsible control rather than only disabling the action.

**Preview hypothesis:** the relevant reassurance is “this is what these settings produce,” not merely a Strand count. If a preview is illustrative rather than the configured result, label it accordingly. Free graph should honestly preview an empty start and its next action, not imply that a decorative example will appear automatically.

**Tradeoff hypothesis:** progressive disclosure reduces initial density but can hide useful controls. Keeping the parameter summary and optional-settings label explicit may help; live preview responsiveness and clarity remain untested.

### 4. Importing a suggested Pattern pack

**Scenario assumption:** a friend has supplied a local `.knotpack` containing Templates. There is no assumed online gallery or automatic download; the audit describes explicit local archive import. [pattern-packs.md, lines 16, 66–71](pattern-packs.md#L66-L71)

**Hypothesized reaction:** the persona may search Templates for the suggested pack's name and conclude it is missing, or try Open Document because importing sounds like opening the friend's Design. “Manage Pattern packs” alone may look like maintenance for experienced users.

**Hypothesized next action:** find a secondary **Import Pattern pack…** action near the pack filter, choose the supplied archive, inspect the import summary and install it. The persona may expect either an immediate Document or an obvious appearance of the new Templates.

**Suggested revision:** put Import Pattern pack and Manage Pattern packs in a visible secondary position, with “Add Templates and other content to Knotwork Studio.” On successful installation, show the pack name and Template count, then offer **Browse this pack's Templates**. On return, display an explicit pack-filter chip and retain a way back to All Templates. Clear an old search only through an understandable action rather than leaving imported content invisibly filtered out. Import itself must not create or replace a Document.

**Hypothesized edge-case confusion:** a pack with no Templates may look like a failed import. Show “This Pattern pack contains no Templates” and identify where its actual content is used, including the separate Learn/reference destinations where appropriate. Pattern packs can contain non-Template content according to the audit. [pattern-packs.md, lines 31–45](pattern-packs.md#L31-L45)

**Suggested scope explanation:** “Available in Knotwork Studio when you start other Documents.” Show retained versus session-only status when applicable; do not promise permanent installation merely because import succeeded. This qualification follows documented storage limitations, not a predicted failure rate. [pattern-packs.md, lines 74–77](pattern-packs.md#L74-L77)

**Tradeoff hypothesis:** returning through management can interrupt browsing; embedding its entire interface in New can overwhelm creation. Prefer a focused import subflow with a reliable return to the same catalogue, and a separate management destination for broader operations.

### 5. Cancelling without losing the place or existing work

**Hypothesized reaction:** Cancel may be ambiguous after browsing a Template, changing parameters or installing a pack: does it cancel the candidate, undo installation, or abandon the current Document?

**Suggested cancellation contract to test:**

| Starting situation | Proposed result | Hypothesized reassurance needed |
| --- | --- | --- |
| New opened from Home; no Create yet | Return to Home with no active Document. | A useful resting surface, not a blank editor or surprise starter Document. |
| New opened while editing | Return to the same Document and editing context. | Browsing did not replace work. |
| Archive picker/import preview cancelled before installation | Return to From Template with its search/filter/selection intact; no installation. | Cancelling acquisition does not end the entire creation flow. |
| Pack installed, then New cancelled | Return to the origin; keep the installed pack available app-wide. | Installation was a separate completed action; cancelling New only abandons Document creation. |
| Create triggers an unsaved-work prompt; that prompt is cancelled | Preserve the current Document and return to the configured creation candidate. | No lost work and no need to reconstruct the candidate. A further Cancel returns to the Document. |

For a page, provide an explicit **Cancel — return to Home** or **Cancel — return to Document**, and predictable Back behavior. For a modal, provide visible Cancel/close and Escape with a defined return target. If an import subflow is open, its cancellation should act on that subflow first. Retain the browsing draft during the app session; revisiting New must not silently commit it.

**Evidence boundary:** retaining the candidate after cancelling an unsaved-work prompt is a proposed improvement. The current audit describes differing guard timings and creation surfaces that are not explicitly restored after cancellation. [current-flows.md, lines 26–29, 135](current-flows.md#L26-L29)

## Independent comparison of the main choices

These are **design preferences and predicted tradeoffs, not observed participant preferences**.

| Decision | Hypothesized advantage | Hypothesized downside | Preference to test |
| --- | --- | --- | --- |
| Automatic New modal on first launch | Immediately presents something actionable; a Template-first preview gallery could deliver inspiration without an intermediate click. | Imposes a decision before orientation; cancellation may reveal an unexplained empty state; Open/recovery can feel secondary or obstructed. | Do not make this the default initially. It remains a credible challenger if Home is merely a redundant menu. |
| Home-first | Provides an understandable resting state and distinct New/Open/Recent/recovery routes; gives cancellation somewhere meaningful to go. | Adds a step; a text-only first-run Home could feel emptier and slower than automatic New. | **Prefer Home-first**, conditional on useful imagery and direct access to From Template. |
| Large New modal | Makes temporary exploration and return to an existing Document visually apparent; offers a bounded task. | Gallery, search, preview, parameters and pack import may compete for space or create nested scrolling. With no Document, the dimmed background provides little context. | Plausible for compact creation tasks, but not the preferred default for this full catalogue. |
| New page | Gives browsing and larger previews space, and can accommodate the import return path without stacked dialogs. | May feel like leaving the current Document; Back/Cancel and preserved state must make the return clear. A sparse page may waste space. | **Prefer a page**, consistently from Home and an existing Document, with an explicit return control. |
| Create selected initially | Direct route for someone who already knows the desired Source; communicates construction capabilities. | The beginner may stop at jargon or never notice that examples exist. | Keep prominent, but not the first-use default for this persona. |
| From Template selected initially | Offers visible outcomes before construction decisions and supports adapting examples. | Could imply Knotwork Studio is primarily an example browser and make a deliberate Grid start slower to discover. | **Prefer From Template on first use**; keep Create equally visible. In-session return restores the current draft; a Home Browse Templates shortcut always targets Templates. |

**Counter-hypothesis worth preserving:** good visual Source cards could make Create as welcoming as Templates, while a weak Template catalogue could cause choice overload or disappointment. The default-tab recommendation depends on preview quality and the available selection; it is not justified by the persona description alone.

The precedent notes do not prove a page superior: Krita explicitly uses a New dialog, and the accessibility guidance allows well-implemented modals. Page preference here follows the proposed browsing workload. Either form needs text alternatives to previews, visible keyboard focus and a coherent focus order; a modal additionally needs appropriate focus containment and return behavior. [precedents.md, lines 15, 70–85](precedents.md#L70-L85)

## Prioritized friction and revisions

Priority reflects **hypothesized impact on reaching an attractive editable result**, not measured incidence. P1 items should be resolved in the first prototype; P2 items should be included before testing the full pack/cancellation journey.

| Priority | Hypothesized friction | Suggested revision | What would challenge the hypothesis? |
| --- | --- | --- | --- |
| P1 — 1 | Empty Home plus Create-first makes the app look like technical setup; Templates go undiscovered. | Show a few shipped Template previews on Home, a direct Browse Templates entry and first-use From Template selection. | Beginners quickly find and prefer construction from a plain Home/Create-first variant. |
| P1 — 2 | Labels communicate construction methods without communicating likely results. | Keep canonical terms, add plain descriptions and Source previews; disclose parameters after selection. | Beginners accurately predict the results and next steps from names alone. |
| P1 — 3 | Small/static previews or unclear commitment leave selection uncertain; the created appearance may violate expectations. | Larger selected preview, configured Grid preview, separate explicit Create, Template Style fidelity and an editable-copy explanation. | Users do not need inspection and consistently understand immediate card adoption. |
| P1 — 4 | Cancellation, replacement and installation have unclear boundaries. | Specify the cancellation matrix; preserve candidates and existing work; distinguish installed content from uncreated Documents. | Participants correctly predict every boundary without added explanations or return labels. |
| P2 — 5 | Browsing requires vocabulary or pack knowledge the beginner lacks. | Unified All Templates, descriptive search, optional pack filter, obvious filter reset and a sensible initial selection of examples. | Search/category routes are understood but visual browsing or unification impedes selection. |
| P2 — 6 | Pack import disappears into management or appears to create a Document. | Visible secondary Import Pattern pack, content counts/status and a return to the imported Templates; explain zero-Template packs. | Beginners find and complete import and correctly explain its scope unaided. |
| P2 — 7 | A large modal or dense page overwhelms; additional supported Sources are either noisy or invisible. | Page with one clear choice/preview/action hierarchy; visible More Sources; advanced parameters secondary. Keep lessons/corpus outside New with clear destinations elsewhere. | A large modal yields clearer orientation and faster confident completion at comparable content density. |

## Future actual usability testing: three concrete tasks

Recruit actual first-time hobbyists with little construction vocabulary. Use working prototypes with identical content across compared variants. Record behavior and ask expectation questions before revealing outcomes. Do not present the simulated reactions above as participant evidence.

1. **Find an attractive start and make it your own.** From a clean launch: “Make knotwork you would like to put on a greeting card, then change its colours.” Do not mention Templates. Compare Home-first versus automatic New using the same New contents, then compare default tabs separately to avoid confounding both changes. Observe first actions, Template discovery, requests for help, time to an editable result and preview/result expectations. Counterbalance variants across participants; first-exposure behavior is more informative than a preference reported after learning both routes.

2. **Construct and safely reconsider.** With an edited Document already open: “Start a separate rectangular Design with six columns and four rows. Inspect it, then decide to keep working on your original instead.” Observe discovery of Create/Grid, understanding of cell counts and preview, and return to the original. In a separate continuation, ask them to attempt creation and cancel at the unsaved-work prompt. Compare large-modal and page prototypes with equivalent controls and content; include keyboard-only navigation. Ask what they expect Cancel/Back to preserve before they act. Verify actual preservation and candidate retention; do not infer them from confidence alone.

3. **Use a friend's pack across creation attempts.** Supply a valid local pack with several Templates: “Your friend recommends this pack. Add it, inspect one of its examples, then cancel starting a Document. Start again and use that example.” Observe whether they try Open, find import, distinguish installation from creation, recover the imported Templates and understand app scope. Include a relaunch to check retention expectations against behavior. Follow with a supplied pack containing only Presets to test whether a zero-Template result is understood without calling it a failed import.

These tasks can disconfirm the preferences in this note. They should produce the first actual evidence about beginner comprehension and task success; this simulation supplies questions and design candidates only.
