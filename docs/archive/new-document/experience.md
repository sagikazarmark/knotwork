# Make starting a Document an intention

**Recommend a genuine no-Document Home, with Templates integrated into one New Document experience.** Home should offer New, Open, Recent and distinct recovery, rather than silently creating a Plait. New should separate **Create** from **From Template**, expose every existing creation family, and adopt a Document only after explicit commitment. Pattern packs should remain app-level content: importing makes content available; choosing a Template creates a copy. Prototype New as a **page**, provisionally, while retaining a large user-invoked modal as the serious alternative for repeat creation. The important work is lifecycle clarity and dependable content handling; neither durable pack installation nor fully self-contained Documents is currently guaranteed.

*Research synthesis, 30 October 2026.* Inputs are the seven supplied notes: three audits/comparisons and four explicitly simulated persona walkthroughs. Key repository claims were spot-checked, and Krita's first-party startup/New documentation was rechecked. No application, prototype or real-user testing was performed. **Implemented** below means code-backed; **specified** means documented intent; all proposed behavior is a **recommendation, not approved architecture**. Terminology follows [CONTEXT.md](../../../CONTEXT.md#L9-L23).

## The current problem is lifecycle fragmentation

**Implemented:** ordinary startup creates a **2×3 Plait**, while Document → New creates an **8×8 Grid** with default Style. `Session` requires a Document; placing a welcome overlay over it would leave actual work underneath. Launch input and recovery are processed subsequently. A true Home therefore needs an explicit no-active-Document boundary, including title, commands, derivation and autosave—not merely different startup decoration. ([Session/startup](../../../apps/studio/src/core/state.rs#L732-L760), [New](../../../apps/studio/src/ui/lifecycle.rs#L320-L326), [launch processing](../../../apps/studio/src/ui/lifecycle.rs#L641-L674))

Creation is spread across immediate Grid/Free graph commands, a Source dialog, context-dependent Shape fill, and Templates. The Templates dialog also contains lessons, exercises and corpus; its main filter covers only the original catalogue, with pack Templates rendered separately. Moving that whole dialog into New would preserve the clutter rather than clarify intent. ([Creation commands](../../../apps/studio/src/ui/lifecycle.rs#L215-L251), [Templates](https://github.com/sagikazarmark/knotwork/blob/2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af/apps/knot-app/src/ui/templates.rs#L33-L116))

Existing guarded adoption is valuable: it protects modified work and supports learning-aware replacement. However, Template selection navigates away before that decision completes, so cancellation does not explicitly restore the browser draft. Newly created, unedited Documents are normally clean; protection and recovery do not automatically follow from deliberate creation. ([Guard/adoption](../../../apps/studio/src/ui/lifecycle.rs#L303-L415), [Template handler](https://github.com/sagikazarmark/knotwork/blob/2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af/apps/knot-app/src/ui/templates.rs#L95-L104), [clean lifecycle](../../../apps/studio/src/core/lifecycle.rs#L202-L239))

**Specified:** immediate 8×8 New and a separate Templates route are existing contracts. This redesign deliberately changes them; it is not simply finishing an already-approved feature. ([A1 and F1–F2](../../spec/07-app.md#L90-L130))

## Home and New should distinguish choosing from committing

**Proposed structure:** Home is a useful resting state. A few labelled Template previews provide inspiration, linking into the single catalogue rather than creating a second browser. Open remains prominent; Recent and recovery appear when relevant. New retains the active Document while browsing and provides an explicit return destination.

```text
HOME — no active Document
  [New Document]  [Open Document…]  [Browse Templates]
  A few Template previews → New / From Template
  Recent Documents                 Recover unsaved work
  [Learn]  [Pattern packs…]

NEW DOCUMENT                         [Return to Home / Document]
  [Create]  [From Template]

  Create
    Grid | Free graph | Polar | Lattice | Wrapped | Border
    Selected choice → relevant parameters, units, validation
    Preview + concise summary             [Create Document]
    Other workflows: Shape fill; Import Design…

  From Template
    Search…  Category…  Pattern pack: All  [Clear filters]
    Unified results → selected preview, Source, Style, attribution
    [Import Pattern pack…] [Manage packs…] [Create from Template]

  Learn → lessons / exercises / corpus and references
```

**Creation inventory.** UI choices need not map one-to-one to Sources: the core has Grid, Free, Polar, Lattice and Border variants. Wrapped constructs a Lattice; Shape fill produces a Free graph. Preserve these distinctions in explanations, without making users learn the enum. ([Source model](../../../crates/core/src/design.rs#L490-L515))

| Choice | Existing capability and proposed treatment |
| --- | --- |
| Grid | Plait with configurable dimensions and border. Make parameters available before commitment; do not silently conflate startup's 2×3 with New's 8×8. |
| Free graph | First-class empty Scaffold, followed by Add vertex; empty geometry is a valid result, distinct from no Document. ([Initialization](../../../apps/studio/src/core/state.rs#L774-L790)) |
| Polar | Annulus, Disc, Rosette; expose their differing ring/sector constraints, including half rings for Annulus. |
| Lattice / Wrapped | Triangle, hexagonal region, tilted Grid; cylinder-around, cylinder-up and Torus. Wrapped remains a creation family, not a sixth Source. ([Builders](../../../apps/studio/src/core/new_source.rs#L114-L172)) |
| Border | Straight, rectangle, drawn open polyline or closed polygon; distinguish path dimensions from Unit dimensions. Label drawn creation “Create and draw path.” ([Path kinds](../../../apps/studio/src/core/borders.rs#L347-L363), [controls](../../../apps/studio/src/ui/border.rs#L99-L142)) |
| Shape fill | Existing operation requires a retained SVG underlay and copies its Style into a new Free graph. Cold-start creation needs a new SVG acquisition/placement step; moving the current button is insufficient. ([Prerequisites](../../../apps/studio/src/core/shape_fill.rs#L49-L85)) |
| Templates, Import, Random | Templates instantiate existing content; Import decodes supported descriptions. **Random currently edits the active Design**, preserving Document identity, rather than creating a Document. A future New/Random must generate a separate candidate. ([Import](../../../apps/studio/src/core/import.rs#L12-L28), [Random](../../../apps/studio/src/ui/random.rs#L16-L56)) |

Core-supported extra lattice extents and half-row Grid entry are separate form enhancements; SVG-outline Border import is not currently offered. Capsules and Zoomorphs should not become invented Source choices. ([Lattice capabilities](../../../crates/core/src/lattice.rs#L416-L433), [integer Grid controls](../../../apps/studio/src/ui/design_panel.rs#L124-L154), [Border gap](../spec/10-milestones.md#L28))

**Proposed commitment rules:** selection/configuration changes a draft, not Document identity, dirty history or recovery slots. Validate, then run one guarded adoption. Cancel New returns to Home or the unchanged active Document. Cancelling replacement, a Save/Download picker, or a failed save retains both original work and the candidate. A successful save must not discard edits made while it was pending. Back, Escape and focus restoration need equivalent, scoped behavior; one Escape must not close several interactions. After drawn-Border commitment, cancelling point collection retains the new Document with a retry action—it cannot imply that the previous Document is still active.

**Proposed opening rules:** explicit OS/open-link intent and Classroom launch take precedence over generic Home/New. Keep Classroom's lesson-aware startup distinct. Serialize competing launch requests; late recovery must not replace work or steal focus. Offer Recover, Discard and Keep for later separately from Recent; a Recent reference can require locating or granting access to a Document. Open failure/cancellation returns to the previous state, never a fallback Plait. Present matching saved/recovery versions deliberately when identity is reliable; unrelated recovery remains available without interrupting the requested open. ([Current recovery/Recent paths](../../../apps/studio/src/core/doc_io.rs#L106-L113), [recovery](../../../apps/studio/src/ui/lifecycle.rs#L523-L552), [Classroom startup](../../../apps/studio/src/ui/mod.rs#L114-L142))

## Pattern packs belong to the app; copies still have exceptions

**Implemented:** pack ownership already sits at the app root, independently of Documents. GUI import accepts `.knotpack`/`.zip` archives representing pack folders; it does not register arbitrary folders. Preview validates content and reports replacement/shadowing before installation. Enable, disable, remove and export are content-management actions. ([Controller/import](../../../apps/studio/src/ui/packs.rs#L1-L95), [preview](../../../apps/studio/src/core/packs.rs#L430-L473))

Retention is weaker than “installed” suggests. Archives are base64-encoded into preferences: browser localStorage or native `prefs.json`. **The shared cap is 1 MiB per archive**; larger packs remain session-only. Aggregate storage can still fail, and the controller ignores write errors while updating memory. Classroom reads installed content but does not persist pack changes. Therefore import success is not proof of restart survival. ([Cap](../../../apps/studio/src/core/packs.rs#L35-L40), [serialization](../../../apps/studio/src/core/packs.rs#L331-L349), [ignored writes](../../../apps/studio/src/ui/packs.rs#L48-L58), [web](../../../crates/platform/src/web.rs#L819-L846), [native](../../../crates/platform/src/native.rs#L628-L665), [Classroom](../../../apps/studio/src/ui/mod.rs#L129-L131))

**Recommended lifecycle:** import → validate/preview → explicit install with reported retention outcome → enable/catalogue → choose content → create a Document copy. Import completion offers “Browse this pack's Templates”; it never adopts one automatically. Cancelling New after installation retains the completed app-level change. Preserve search and selection through acquisition; let users explicitly switch to the imported pack. A zero-Template pack should identify its actual content destinations rather than look broken.

| Owner | Recommended responsibility |
| --- | --- |
| App/device content | Archives, identity/version, enablement, ordering and verified retention outcome; no implied device/account synchronization. |
| New UI draft | Constructor parameters, query, filters, selected candidate and return destination. |
| Document | Copied Design, concrete Style/settings, local Capsule definitions and supplied attribution; provenance is distinct from dependencies. |
| Learning | Runner and checkpoints, with explicit Studio/Classroom storage scope; installation is neither progress nor student work. |

**Copy-on-create is already implemented, but portability is qualified.** Template adoption clones the Document—including Style and existing attribution—and adds `template_id`; it does not automatically capture manifest licence, pack version or complete provenance. Adoption retains the current editor View, so copied data and effective presentation differ. Preserve Template appearance; show inherited Fabrication settings rather than silently merging the previous Document's values. Physical cell pitch, Border path dimensions and final fabrication bounds must remain distinguishable. ([Copy](https://github.com/sagikazarmark/knotwork/blob/2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af/apps/knot-app/src/ui/learn_lists.rs#L153-L190), [View retention](../../../apps/studio/src/core/lifecycle.rs#L440-L480))

Inline Capsules travel with the Document, but pack glyphs remain externally resolved; missing glyphs produce a warning. Style Presets copy concrete values, while complete snapshot/provenance handling and app consumption of pack Material/Profile/Tool Presets remain incomplete. The stronger specified snapshot guarantee must not be presented as fully integrated app behavior. ([Capsule references](../../reference/format.md#L411-L415), [glyph library](../../../apps/studio/src/core/packs.rs#L684-L700), [missing glyph](../../../crates/geom/src/layout.rs#L484-L495), [Style application](../../../apps/studio/src/ui/style_panel.rs#L772-L805), [Fabrication lookup](../../../apps/studio/src/core/fab_export.rs#L325-L346), [specified portability](../../reference/packs.md#L148-L159))

Recommend keeping pack management separate, with contextual links from New. Updates should refresh previews and require review if selected content changes; failures should preserve the prior retained version. Show known effects on active glyphs/lessons before disable/remove. Consider binary platform storage outside preferences for dependable retention, but storage migration and asset embedding require separate decisions. Neither is approved here.

Relocate lessons, exercises and corpus to **Learn**, reachable from Home and editor; preserve citations, Start/Resume behavior and learning-aware adoption. Put supported Presets in Style/Fabrication controls. Import completion should point to those destinations. This avoids losing education content when the old Templates route redirects to New → From Template. ([Existing content](https://github.com/sagikazarmark/knotwork/blob/2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af/apps/knot-app/src/ui/templates.rs#L112-L116), [learning adoption](../../../apps/studio/src/ui/lifecycle.rs#L365-L399))

## Simulated personas expose a genuine page–modal disagreement

These are **analytical hypotheses, never participant findings**. Each supplied walkthrough evaluated the proposed flow; none operated a prototype.

| Simulated perspective | Preference and central concern | Consequence for the proposal |
| --- | --- | --- |
| Beginner | Home with visual inspiration; **page, Templates first**. Technical constructor names can obscure an attractive starting point. | Direct Browse Templates, explanatory labels, inspectable previews and explicit editable-copy commitment. ([Walkthrough](notes/persona-beginner.md#L112-L127)) |
| Returning expert | Home-first; **large user-invoked modal, Create first**. Repeated creation must remain predictable and fast. | Keyboard/direct constructor entry, precise units, retained drafts; compare explicit recall against sticky defaults. ([Walkthrough](notes/persona-expert.md#L138-L172)) |
| Maker | Tentative page preference; physical size, inherited settings and portability matter more. | Preserve Style; explain effective settings and dependencies; test magnification and downstream fabrication separately. ([Walkthrough](notes/persona-maker.md#L150-L175)) |
| Teacher/facilitator | Home/page direction, but content availability and continuity outrank presentation. | Assigned pack/item identity, Learn relocation, restart checks and distinct local progress. ([Walkthrough](notes/persona-teacher.md#L130-L159)) |

**Choose a page for the first comparative prototype**, because unified browsing, previews and import return paths need space and reflow. Its costs are an extra navigation transition and less visible editor context. The expert's modal is credible for a short detour; Home-first does not imply page-only. Krita demonstrates document-free welcome plus a user-invoked New dialog containing Templates. That precedent establishes feasibility, not superiority. ([Krita startup](https://docs.krita.org/en/user_manual/getting_started/starting_krita.html), [New dialog](https://docs.krita.org/en/reference_manual/create_new_document.html))

Keep startup presentation and New's container as separate test factors. Provisionally make Browse Templates open that section and named constructor commands open Create; test the generic New default rather than declaring consensus. A page needs logical navigation/focus; a modal additionally needs inert background, contained focus, Escape and focus return. Neither is automatically accessible. ([W3C modal guidance](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/))

## First delivery should establish a trustworthy boundary

**Recommended bounded scope:** genuine Home; launch/recovery coordination; unified New with the six visible constructor families above; one built-in/pack Template catalogue; guarded commitment with retained drafts; pack import/manage return paths and honest retention status; Learn relocation and old Templates-route compatibility. Reuse existing builders and validators. Preserve context-dependent Shape fill and editor Random with explicit explanations; defer cold-start SVG acquisition and new-Document Random until their different semantics are designed. Also defer extra lattice extents, half-row controls, full pack Preset integration, asset embedding and wholesale storage migration. The first release must not advertise these deferred capabilities as delivered.

**Proposed acceptance behaviors:** cold launch and cancelled New leave no Document or autosave target; explicit open reaches the requested Document despite unrelated recovery. Cancelling replacement or failed/cancelled saving preserves original edits/history and the candidate. Each constructor reaches its appropriate tool, including genuinely empty Free graph and drawn-Border continuation. Template creation preserves Style and supplied attribution; search covers both catalogues. Import changes only app content, survives New cancellation, and reports session-only/failed retention honestly under oversized archives and injected storage failure. Learn still starts/resumes the correct runner. Keyboard, Back/Escape and magnified layouts preserve focus and state through these journeys. These are behavioral release checks, not tests performed for this report.

**Real usability study:** recruit two people per perspective for an initial eight-person formative round, including keyboard and magnification users. Compare equivalent page/modal prototypes with counterbalanced order; test Home versus automatic New separately. Tasks should cover finding an appealing start, precise Grid/Polar and empty Free graph, cancelling replacement, pack import followed by restart, and finding a lesson. Record correct completion, mistaken adoption, lost state, help, time and explanations of what persists. Use a functional build for storage/recovery checks; do not infer durability from prototype confidence. Treat small-sample preferences as directional, not population estimates.

**Open decisions requiring actual agreement:** generic New's initial section and parameter-memory policy; whether deliberately created but unedited work warrants protection/recovery; Template View/Fabrication inheritance; and the retention/dependency contract, including glyph portability and lesson-update compatibility. Matching recovery to an explicitly opened Document also needs a reliable identity rule before implementation.

## Conclusion

The durable distinction is between **available content**, **a creation draft**, and **an adopted Document**. Establishing those boundaries lets the team change page/modal presentation later without changing what cancellation, installation or copying means. Approve those behavioral contracts first; use real task evidence to settle the provisional presentation choices.
