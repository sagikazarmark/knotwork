# Knotwork Studio creation redesign — SIMULATED returning-maker walkthrough

Date: 2026-10-30. **This is an explicitly simulated persona walkthrough, not real user research.** No participants were recruited, no application interaction was observed, and no usability or accessibility testing was performed. There are no participant quotations or empirical findings here.

## Recommendation and evidence boundaries

Prefer a genuine Document-free **Home** and a navigable **New Document page**, with **Create / From Template**, progressive parameters and explicit adoption. For this task, the main risks are ambiguous physical size, hidden settings inheritance, incomplete portability, and losing navigation or creation choices during cancellation. This prioritization is a design judgment based on potential task consequences, not measured likelihood.

Evidence labels used below:

- **Audit fact:** code-backed behavior reported by the supplied static audits, with links to their evidence. Source code and runtime behavior were not independently rechecked in this walkthrough.
- **Domain:** terminology and conceptual requirements from [CONTEXT.md](../../../../CONTEXT.md).
- **Precedent:** first-party documentation or accessibility guidance summarized in [precedents.md](./precedents.md), not observed behavior or proof of superiority.
- **Simulation / hypothesis:** a plausible task sequence or failure to investigate, not something a user did.
- **Proposal:** a revision to the requested flow, not an implemented capability.

The requested baseline is retained: no Document until explicit adoption; Home has New/Open/Recent/recovery; New offers all supported constructors and From Template; Template search, previews and pack filters share one catalogue; packs are app-level with secondary Import/Manage; copied Template Style is preserved; fabrication settings are explicit; learning lives elsewhere; cancelling New returns to the current Document or Home.

### Evidence that constrains the proposal

| Audit fact / domain | Consequence for this walkthrough |
| --- | --- |
| Startup currently creates a 2×3 Plait Document; ordinary New immediately creates an 8×8 Closed Grid. No Document-free owner state currently exists. [Current flows §1–2](./current-flows.md#1-what-initializes-at-startup-and-how-do-opening-replacement-recovery-and-modals-behave) | Home is a lifecycle redesign, not an overlay that conceals the default Document. |
| Template adoption copies a complete Document, including Style and Fabrication; adoption retains current session View behavior and some UI state. [Current flows, adoption and Template findings](./current-flows.md); [pack copy evidence](./pattern-packs.md#does-a-template-produce-a-copy-and-what-survives-a-missing-or-updated-pack) | Distinguish copied data from what is actually presented. Do not silently reset Template Style or assume all Template settings become effective unchanged. |
| Constructors are fragmented; existing forms include Polar, Lattice, Wrapped and Border, while Grid/Free graph have separate commands. Some core lattice extents and half-row Grid capabilities lack creation controls. Shape fill needs an SVG underlay; drawn Borders begin point collection after adoption. [Current flows §2](./current-flows.md#2-which-sources-and-templates-can-users-create-now-and-which-options-are-unsupported-or-inaccessible) | A unified surface must expose capabilities and their prerequisites, not only merge today's four Source tabs. |
| Packs are app-level. Archives above 1 MiB are session-only under the shared retention filter; storage-write errors are ignored. Installed content is therefore not always durably retained. [Pack storage evidence](./pattern-packs.md#how-are-packs-discovered-indexed-persisted-enabled-removed-and-versioned) | Distinguish available now from retained for the next launch. |
| Concrete Template Style and local Capsules are copied; external glyphs are not embedded. Full Preset provenance/snapshot maintenance and pack Material/Profile consumption are incomplete in app paths. [Pack portability evidence](./pattern-packs.md#does-a-template-produce-a-copy-and-what-survives-a-missing-or-updated-pack) | A copied Document is not automatically independent of every pack. Do not promise identical fabrication results after removal. |
| Document includes Design, Style, View and Fabrication. Width/Gap carry units; Scene geometry is in millimetres. Cut stencil and Laser are distinct Purposes; validation is Purpose/Profile/Material-specific. [Domain](../../../../CONTEXT.md) | A thumbnail or Alternating Validity cannot establish physical fit or stencil suitability. |

Two precedent recommendations need adjustment against the audits: the four-route example is not an exhaustive constructor inventory, and Design-only Template instantiation would lose existing copied Style/settings. Likewise, folder-based managed installation and wholly self-contained Documents in the precedent note are proposals; current GUI import uses archives and has portability exceptions. The simulated flow follows the code-backed distinctions above.

## Persona and task assumptions

**Simulation:** a returning maker prepares repeatable Designs for a reusable Cut stencil and a separate Laser job. They know the editor, have an unfinished Document, and sometimes start from a workshop Pattern pack. They navigate by keyboard and use magnification. This describes the scenario, not a diagnosis or a claim about a population.

Task fixtures, chosen for evaluation rather than inferred from users:

- A rectangular Border intended to fit within a 180 × 100 mm material area, with a Frame whose occupied size must be distinguished from the Design's dimensions.
- A pack Template with recognizable Style, fabrication settings from another workshop, and a known external glyph dependency; a self-contained Template serves as a comparison.
- A calibrated local Material and a machine-specific Profile whose names could be confused with similarly named pack Presets.
- A second computer with Knotwork Studio available offline but without the workshop pack.

The maker may value compact keyboard shortcuts for familiar work and spacious detail for unfamiliar settings. Magnification does not imply a preference for a page, a modal, a text-only catalogue, or a particular focus target. Those alternatives require testing. Do not assume screen-reader use from keyboard use; visible labels and semantic controls still matter.

## Simulated walkthrough

Each step states a hypothetical interaction, the task risk it exposes, and a proposed response. None is an observation.

### 1. Return to work before deciding to create

**Simulation:** Home contains a Recent Document and a recovery candidate with a similar name. The maker wants to inspect the recovery candidate before starting the stencil.

**Hypothesis:** under magnification, spatial separation alone may not explain which contains unsaved work. A name-only Recent entry that invokes a picker may look like failed reopening.

**Proposal:** give Recent and recovery separate headings and text descriptions, useful timestamps where available, and explicit actions. Identify missing/permission-dependent Recent entries. Keep recovery reachable without forcing a modal ahead of every New action. Resolve an explicit launch/Open intent before ordinary Home interaction; do not let an asynchronously arriving recovery prompt take focus from New. Recover/Open explicitly adopt a Document; browsing Home does not.

**Audit basis:** Recent can require a picker, recovery is offered separately, and startup currently processes asynchronous intents after creating a default Document. [Current flows §1](./current-flows.md#1-what-initializes-at-startup-and-how-do-opening-replacement-recovery-and-modals-behave)

### 2. Start a physically sized Border

**Simulation:** from the unfinished Document, the maker invokes New, selects Create → Border → Rectangle, and enters dimensions. They need a repeatable physical result, not simply a chosen number of cells.

**Hypothesis:** a value such as “16” could mean cells, millimetres, or the number of repeated Units; a rectangle's path dimensions could be mistaken for its outer Ribbon bounds. A 180 × 100 mm Design can also exceed a 180 × 100 mm material area once the Frame and margins are included.

**Proposal:** label every quantity with its meaning and unit. Distinguish cell counts, cell pitch, Border path dimensions, Unit repeat length, derived Ribbon bounds, and total fabrication bounds including the Frame. Show physical size alongside structural parameters before Create. Do not call cell count × pitch a verified final fabrication size. If the drawn path is not yet known, state that bounds are pending rather than displaying a misleading final number.

Switching mm/in should convert the same physical quantity without silently scaling it. Changes to scale must explain whether Width, Gap, and absolute fabrication quantities also change. Preserve numeric precision internally; test localized entry and round trips. For a fit-to-area control, specify what is fitted and recompute the Scene/Validation report rather than assuming proportional scaling preserves minimum Bridge width.

**Audit/domain basis:** current Border inputs use cells, Template Style is copied, Width and Gap have their own units, and a Frame is distinct from a Border. The supplied audits do not establish end-to-end creation-time unit conversion or fit-to-material behavior; these are proposed contracts. [Constructor table](./current-flows.md#2-which-sources-and-templates-can-users-create-now-and-which-options-are-unsupported-or-inaccessible), [Domain](../../../../CONTEXT.md)

### 3. Compare a Template without adopting it

**Simulation:** the maker switches to From Template, searches for a Border, filters to the workshop pack, and selects two alternatives before returning to the first.

**Hypothesis:** preserving a remembered pack filter can hide a useful built-in Template; a thumbnail may conceal the physical size and Purpose of the candidate. A long row of cards can make keyboard navigation costly even if every card is technically reachable.

**Proposal:** merge built-in and enabled-pack Templates in search/filter results. Show the active query/filters, result count and Clear filters action, including a useful no-results state. Preserve each Create/From Template draft when switching sections. Selection updates a preview and details only; explicit Create adopts the selected candidate. Keep Template name, Source, physical bounds where derivable, copied Style, pack identity and dependency status available as text, not hover-only information. Provide an enlarged preview without making visual interpretation the sole selection method. Keep learning in its separate destination.

**Audit basis:** current kind filters apply only to the static collection; pack Templates are separately listed. Same-id pack updates can leave thumbnail caches stale, so preview freshness is a functional requirement as well as a visual one. [Current flows §2](./current-flows.md#2-which-sources-and-templates-can-users-create-now-and-which-options-are-unsupported-or-inaccessible), [pack update limitations](./pattern-packs.md#does-a-template-produce-a-copy-and-what-survives-a-missing-or-updated-pack)

### 4. Import content and return to the same decision

**Simulation:** the needed Template is missing. The maker uses the secondary Import pack action, cancels the system picker once, then selects an archive, reviews replacement information and installs it. They later cancel New.

**Hypothesis:** stacked New, manager, import preview and system dialogs can lose the initiating focus or cause one Escape to cancel multiple surfaces. “Cancel New” may be misread as undoing an already completed app-level installation.

**Proposal:** treat pack installation and Document creation as separate explicit commitments. Explain in context that an installed pack remains available after cancelling New. Cancelled import must leave the catalogue and creation draft unchanged; successful installation returns to the preserved browser with a clear action to show the imported Templates. Do not silently adopt a Template or silently change an existing selection. Preserve the previous filters when leaving that temporary imported-pack view.

Prefer one app dialog at a time: New page → import dialog → system picker, with a single import dialog switching between selection, preview and result. Manage can be a navigable subpage with a return destination. If nested app dialogs are retained, only the topmost owns focus and Escape; lower surfaces stay inert. Native picker cancellation returns to Import, Import cancellation returns to its New invoker, and New cancellation returns to the original Document/Home. No Escape event should propagate through all three.

**Audit basis:** packs already install independently; shared modal handling traps focus in the last visible modal, but independently rendered dialogs need coordination. These notes establish a risk, not a demonstrated focus failure. [Pack ownership](./pattern-packs.md#do-packs-belong-in-new-document-or-are-they-imported-and-retained-by-the-app), [modal audit](./current-flows.md#1-what-initializes-at-startup-and-how-do-opening-replacement-recovery-and-modals-behave)

### 5. Confirm the settings that will travel

**Simulation:** the chosen Template looks right but contains another workshop's Fabrication settings. The current Document uses the maker's calibrated Material and a different Purpose.

**Hypothesis:** preserving every Template field without explanation can use inappropriate settings; silently inheriting the current Document can also alter appearance or fabrication intent. Merely showing a Preset name does not distinguish copied values from a currently installed version.

**Proposal:** put a concise settings-origin summary beside the final Create action, with expandable detail. Preserve Template Style by default. Allow an explicit reuse choice for current-Document settings, named by Document, rather than a hidden “last used” merge. Relevant Fabrication settings are visible for review but do not require completing a machine setup just to begin editing.

| Setting | Proposed default and explicit override | Provenance to expose |
| --- | --- | --- |
| Source and scale | Constructor draft, or copied Template Source/scale. Never reinterpret numeric values when the display unit changes. | Constructor defaults, Template identity, or explicit user change; structural and physical dimensions. |
| Style, including Width/Gap | Preserve Template concrete Style. Constructor creation uses labelled app defaults; reuse current Style is opt-in. Show physical consequences of relative Width/Gap. | Origin of concrete values; Preset name/id/version if known; edited state. Do not invent missing attribution. |
| View and editor presentation | Preserve accessibility/display preferences at app level. Propose retaining the returning maker's View, with a visible View label; the Template preview uses a labelled Finished View. Do not let a Template hide essential controls through copied editor state. | Distinguish the preview View, effective editor View and Template-stored settings. This policy deliberately resolves today's mixed copy/retention behavior. |
| Purpose and fabrication values | Show copied Template values as inherited, including an explicit unset state where applicable. Offer keep, replace with chosen values, or explicitly reuse current Document settings. Keep Cut stencil and Laser distinct. | “From Template”, “From current Document”, “App default” or “Chosen here” per relevant group. Changing Purpose reveals incompatible/unused settings. |
| Material/Profile and Preset values | Use reviewed concrete values and, where available, snapshots; flag unresolved references. Do not silently substitute by display name or select the latest pack version. | Id, version, pack/source, installed-versus-snapshot source, and local calibration/edit status where recorded. Unknown provenance is shown as unknown. |

For Cut stencil, expose Frame extent/margin, minimum Bridge requirement, Pencil offset and Registration marks where relevant. For Laser, expose the chosen Profile, Material thickness/limits and Kerf handling. A Template's name or preview is not a Validation report. Creation can allow an editable Document with unresolved fabrication choices, clearly identified; export must use the actual Purpose/Profile/Material validation contract.

**Audit basis:** Template copying preserves fields, but app Material/Profile lookup does not consume all pack Presets and Style selection does not maintain complete snapshot provenance. The table is a proposed inheritance policy, not a statement that these selectors already exist. [Pack copy and Preset evidence](./pattern-packs.md#does-a-template-produce-a-copy-and-what-survives-a-missing-or-updated-pack)

### 6. Adopt, reconsider, and preserve unfinished work

**Simulation:** Create reaches the unsaved-work guard for the current Document. The maker cancels that guard, revises the candidate, then cancels New altogether.

**Proposal:** cancellation is scoped to the current decision. Cancelling the replacement guard returns to the intact New draft; cancelling New returns to the unchanged current Document and its initiating focus. At Home, cancelling New returns to Home's New control. Cancelled/failed Save or Download must not adopt the candidate or erase it. Do not create Document ids, dirty history or autosave slots while only browsing/configuring.

After successful adoption, announce the new Document and move to a predictable editor heading/tool location. Protect a meaningful explicitly adopted but unedited candidate with recovery/replacement semantics that are decided explicitly; current clean-new behavior may otherwise discard substantial configured work without a prompt. This is a recommended policy change, not existing protection.

**Audit basis:** existing flows differ in guard timing and may dismiss the creation surface before a cancelled guard. New unedited Documents are clean, and autosave depends on modification. [Current lifecycle findings](./current-flows.md#1-what-initializes-at-startup-and-how-do-opening-replacement-recovery-and-modals-behave)

### 7. Reuse offline and remove the pack

**Simulation:** the maker saves the adopted Document, exports the pack for later reuse, and opens the Document on the offline second computer. Back on the first computer, they disable/remove or replace the pack.

**Hypothesis:** “copy” and “installed” may be understood as stronger guarantees than the present implementation supplies. The Design and Style can travel while an external glyph or fabrication Preset resolution changes the effective result. A cached preview could conceal that discrepancy until later derivation.

**Proposal:** distinguish three promises: (1) a saved Document contains its concrete data, (2) a pack is durably retained for future Template choices, and (3) the Document has all dependencies for matching offline Scene/fabrication results. Show each status separately. Prefer self-contained used assets and concrete Preset snapshots for reusable maker Documents; until supported, list unresolved/external dependencies and offer the relevant pack export/import path without claiming it is sufficient for every app/CLI consumer.

Before disable/remove/replacement, show known impacts on the current Document and installed dependent content; do not claim to have checked every saved Document on disk. A pack's absence should not silently select a different item with the same id. Revalidate dependencies and refresh previews/derivation after changes. Keep pack/item identity, version/hash where available, licence and source attribution as provenance, separate from runtime dependency resolution. “Export pack” and saving a Document are distinct actions; today's pack authoring subset is not a complete dependency collector.

**Audit basis:** external glyphs, absent reverse-dependency checks, id-based replacement, incomplete app Preset reconciliation, retention limits, and incomplete provenance are documented limitations. The reports do not establish a reliable fully portable fabrication round trip. [Pattern-pack audit](./pattern-packs.md)

## Prioritized task risks and revisions

Priority reflects potential impact on reusable work, not observed frequency. **P0** means settle before describing the flow as dependable for fabrication; **P1** means core creation usability; **P2** means optimization after the contract is clear.

| Priority | Hypothesized task risk | Proposed revision / evaluation target |
| --- | --- | --- |
| P0 | A plausible preview is created at the wrong physical size, or the Frame exceeds the material area. | Separate structural, Ribbon and fabrication bounds; explicit units; conversion versus scaling; check derived size and Purpose-specific limits. |
| P0 | Template/current/app settings silently mix; a similarly named Material or Profile resolves differently. | Per-group inheritance summary, preserved Template Style, deliberate current-Document reuse, concrete values and provenance; unresolved fabrication status stays visible. |
| P0 | Work changes or disappears after pack removal, restart or offline transfer. | Honest retention status, dependency inspection, snapshot/asset portability policy, version-aware replacement and fresh previews. Verify end-to-end rather than promising portability from copy semantics alone. |
| P0 | Cancel, asynchronous saving or stacked dialogs replace the current Document or destroy a prepared candidate unexpectedly. | Transactional explicit adoption; scoped cancellation; preserve draft through guard/picker failures; define recovery of explicitly adopted clean work. |
| P1 | Keyboard focus escapes, disappears or lands under an overlay/footer at magnification. | Single focus owner, tested return targets, reflow, stable ordering, visible focus and no auto-focus on every preview update. |
| P1 | A constructor is absent, or its next step unexpectedly requires pointer input/current Document data. | Expose all supported constructors and prerequisites; provide keyboard-operable path/vertex entry or clearly account for that downstream limitation. Test drawn Border/Free graph beyond the Create button. |
| P1 | The maker cannot find a Template or mistakes an import for creation. | Unified search/filter catalogue, visible filter state, text details, separate Install and Create commitments, preserved navigation. |
| P2 | Frequent work takes too many navigation steps or tabs. | Remember browsing state and optional explicit parameter defaults; keep the New shortcut and a short path to Create. Compare list/card and page/modal variants with real tasks before optimizing. |

## Surface choice and interaction contract

### Home versus startup modal

**Recommend Home.** It is a useful resting state with no Document, can expose recovery without trapping the user, and gives New/Open/Recent equal conceptual clarity. Costs: another navigation step before creation, possible loss of editor context, and careful handling of explicit launch intents and focus restoration.

A startup modal can concentrate a small set of choices and make keyboard movement short. It can also compete with recovery/import prompts and consume scarce magnified space. With no Document behind it, dismissal still needs a meaningful Home-like fallback; it must not reveal a synthetic editable Plait. Krita documents a Document-free welcome; Blender's dismissible splash reveals default work and therefore models a different lifecycle. Neither establishes this persona's preference. [Precedents §1](./precedents.md#1-what-should-launch-new-open-and-recovery-expose)

### Large modal versus page for New

**Recommend a page as the default.** The combination of constructors, search, preview, settings origins and app-level import links benefits from reflow and a clear return path. Costs: document context is less visible, navigation/history need deliberate draft retention, and familiar dialog Escape behavior cannot simply be assumed.

A large modal can preserve the sense of editing context and offer conventional Escape/Cancel behavior with a contained tab sequence. Costs: nested modal ownership, constrained height, potentially competing scroll areas and less usable background context under magnification. It can be accessible if correctly implemented; “modal” is not itself a failure. Both variants should preserve the current Document and creation draft identically. The current Large modal limit of 76 rem/92 vh and desktop minimum window of 1024×700 are audit facts, not evidence that content works at increased text size or magnification. [Modal/window evidence](./current-flows.md), [APG guidance summarized in precedents](./precedents.md#3-what-accessibility-and-progressive-disclosure-rules-should-shape-the-experience)

### Proposed keyboard, focus and small-viewport rules

- Home/New pages have ordinary page semantics and no focus trap. On navigation, focus a visible heading; provide a short keyboard path to the principal controls. Test whether a returning-maker shortcut should focus search instead, rather than assuming one target suits everyone.
- Order controls by task: Create/From Template choice → constructor or search/filters → parameters/results → selected preview/details → settings summary → Create/Cancel. Use semantic buttons/radios/lists. If using actual tabs, implement their arrow-key pattern; Tab then enters the selected panel. Do not give a decorative tab treatment inconsistent keyboard behavior.
- Selecting a constructor, typing a number or filtering results does not steal focus or submit creation. Disclosures use buttons and expose expanded state. Keep Source capabilities visible; disclose their parameters. Enter activates the focused choice, not an unrelated default Create action.
- For result lists, avoid a second tab stop for every image and label. Keep each selection clearly named, focused and selected; offer a direct route to selected details. Search-result announcements should be restrained and should not move focus. Do not jump the magnified viewport on every preview refresh.
- At small effective viewports, reflow to one column and one primary vertical scroll region. Keep labels, units, errors and their controls adjacent; wrap long pack/Preset names. Let preview zoom be optional. Avoid mandatory horizontal panning between settings and Create, or sticky controls that obscure focused content. Browser zoom/reflow and OS magnifier panning need separate trials.
- Explicit Cancel/Return controls remain reachable. On the New page, propose Escape as Cancel New only when no picker, menu, disclosure-like popup or modal is consuming it, and outside text composition. Document this shortcut and test accidental cancellation. It returns to the original Document/Home; preserve the draft in session for reopening. Browser Back should have an equally defined destination and draft policy.
- On an app modal, focus enters meaningful visible content; Tab/Shift+Tab stay inside; Escape closes only that modal; background interaction is inert. Restore focus to the actual invoker or a logical surviving control if catalogue changes removed it. A large structured dialog may need initial heading focus, not a distant primary button.
- Validation errors need text, associated fields and a reachable summary, not color alone. Do not leave an unexplained disabled Create button. A local input error should not reset the Source, filter or other entered parameters.

**Constructor coverage proposal:** show Grid, Free graph, Polar, Lattice, Wrapped and Border as visible creation choices, recognizing that UI choices do not each imply a distinct Source enum variant. Include supported lattice extents and half-row Grid entry where core support permits, with capability validation. Shape fill needs explicit SVG acquisition/placement in the draft; imported Border outlines are not currently implemented and must not be presented as available. Drawn Border and empty Free graph may explicitly adopt an editable starting state, but describe the next action and its keyboard path. Random, if included, must generate a candidate, not mutate the retained current Document. [Capability evidence](./current-flows.md#2-which-sources-and-templates-can-users-create-now-and-which-options-are-unsupported-or-inaccessible)

## Future real usability-test tasks — not completed research

Recruit returning makers with varied keyboard and magnification practices; do not treat one participant as representative of a disability. Let participants use their usual assistive setup, record effective viewport/zoom and platform, and offer breaks. Include native and browser behavior where picker, storage and shortcut contracts differ. Compare Home/startup-modal and page/large-modal prototypes with equivalent content and counterbalanced order. Explain honestly which storage/portability operations are simulated by a prototype.

Use neutral task goals rather than teaching the proposed control names. Record completion, incorrect adoption, help needed, focus loss, tab/pan effort, recovered mistakes and participants' explanations of what was inherited. Timing alone is not evidence of suitability. The checks below are future success criteria, not results.

| Task prompt for a real session | What to observe / check |
| --- | --- |
| 1. “Continue the unsaved work from your last session, then return to your saved Document.” Provide similarly named Recent and recovery entries. | Can the participant distinguish their contents and consequences? Include a Recent entry requiring a picker and cancellation. No automatic creation or destructive recovery dismissal. |
| 2. “Prepare a rectangular Border stencil that fits within this 180 × 100 mm material area, including its Frame. Check the dimensions in inches without changing its size.” | Interpretation of path/Design/fabrication dimensions; whether unit conversion preserves physical size; whether Width/Gap and Frame fit remain understandable. Verify numeric/geometry results independently of confidence. |
| 3. “Start from this workshop Template, keep its appearance, and prepare it for your Material and Laser Profile. Tell us which settings will be used.” | Preserved Style, correct Purpose, origin comprehension, handling of same-name Presets and absent pack Profile support. Does the participant know what remains unresolved before export? |
| 4. “Find a suitable Template. The workshop pack is supplied separately. Change your mind during import once, then complete the import.” | Keyboard/picker focus return, scoped Escape, preserved search/selection, retention status and distinct Install/Create actions. Then cancel New and ask what remains installed. |
| 5. “With unfinished work open, prepare another Design, then decide to keep working on the original.” Exercise Cancel at the replacement guard, cancelled Save picker and failed Save before a successful adoption trial. | Original Document unchanged until success; draft retained; understandable return location and visible focus. Verify state as well as participant interpretation. |
| 6. “Prepare the same candidate using your normal magnification and keyboard setup in the smaller window.” Include a long pack name, validation error and a sizeable result list. | Reflow versus OS magnifier panning, visible focus, tab burden, no hidden action under a footer, no hover-only information. Compare page/modal without telling participants which is expected to win. |
| 7. “Begin a Polar Design, then a Free graph, then a Border whose path you specify.” | Discovery of non-Grid choices, parameter meaning, keyboard path beyond adoption, and recovery from selecting an unsuitable Source. Record downstream editor blockers separately from New navigation. |
| 8. “Take this Document to the offline computer and prepare the same Artifact. Then remove or replace the originating pack on the first computer.” Use self-contained and external-glyph cases. | Understanding of Document/pack distinction; visible dependency diagnostics; concrete values and geometry across reopen/derivation; retention after restart; whether participants can resolve missing content. Do not require a physical machine run. |

Pair these sessions with technical verification of no-Document state, lifecycle cancellation, unit conversion, persistence failures, preview invalidation and offline dependencies. A simulated walkthrough cannot establish those properties, and a successful usability task alone cannot prove numerical fabrication equivalence.

**Decision to carry forward:** use Home plus a New page as the initial design hypothesis; preserve Template Style; make physical size, inheritance and dependency status explicit before adoption; keep packs app-level; and evaluate complete return/cancel/offline task sequences with real makers before claiming the redesign is usable or accessible.
