# New Document prototype — spec/behavior review

Reviewed 31 October 2026. **Do not select a page/modal winner from this comparison yet:** the core retained-Document boundary works in the exercised journeys, but cancellation/focus defects and additional A/B differences confound the result.

## Scope and evidence

HEAD verified as `2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af`. Reviewed `git diff HEAD -- apps/knotwork-app/package.json apps/knotwork-app/src/ui/mod.rs` plus the untracked prototype Rust, Markdown and CSS. No application changes, commits or server restarts.

References below:

- **P**: [bounded prototype promises](../prototype.md).
- **R**: [research proposal](../experience.md), explicitly recommendations, not approved architecture (line 5).
- **C**: [prototype code](../../../../apps/studio/src/ui/new_document_prototype.rs).
- **S**: [prototype stylesheet](../../../../apps/studio/assets/new-document-prototype.css).

The agreed scope is Home → New modal/page, Create / From Template, first-class Free graph, contextual pack import, and preservation of existing work. P43–48 explicitly permits simulated Open/Recent/Save/import and omits persistence, recovery and continuation workflows; these are not defects. Research-only expectations below are identified as such.

**Observed** means exercised against `http://127.0.0.1:8083/?prototype=new&variant=A` or `B`, using the repository Bun CDP helper and supplied Chromium, `--no-sandbox`, port 9342, profile `/tmp/opencode/review-spec`. Drivers remained under `/tmp/opencode`. Controls were activated through DOM clicks/input events; keyboard and canvas actions used CDP input. Desktop viewport: 1400 × 1000. No runtime exceptions were collected in completed runs. Static conclusions are labelled separately.

## Missing / partial

### 1. Scoped keyboard cancellation and focus continuity are partial

**Observed, B:** create a Document → Simulate unsaved changes → New → Create Document → focus Cancel replacement → Escape. The candidate form returns, but focus becomes `body`; a second Escape does nothing. Browser Back from replacement returns to the editor with work/pending candidate retained; Forward restores replacement but leaves focus on the global New button. Escape there also does nothing. **Observed, A/B:** focus Home's Start from a Template → activate → Escape; focus returns to global New, not the invoking Template action.

**Requirement:** R59, “Back, Escape and focus restoration need equivalent, scoped behavior”; R99, “A page needs logical navigation/focus” and modal “focus return.” These are research usability expectations, not an approved production accessibility contract. P21 explicitly promises Back/Forward navigation, which does work at the Home/editor ↔ New level.

**Cause:** C269–275 changes step without moving focus; C278–294 only reacts to route/variant and targets `.nd-tabs button`, absent during replacement; C353 handles Escape only inside the page; C287 always targets `#nd-new` on return. This disproportionately penalizes B in keyboard tasks.

## Unrequested

No material unrequested product capability found within the agreed throwaway scope. Study controls and labelled simulations are appropriate. The presentation/command differences below are experimental confounds, not production scope-creep findings.

## Wrong behavior

### 2. Hidden invalid values block a valid constructor

**Observed, A/B:** New → Lattice → Tilted → clear Rows → Triangle. Only valid Side = 5 remains visible, yet Create is disabled with “Enter a whole number for the second dimension.”

**Requirement:** P38–41 promises real builders and bounded dimensions; R33 describes “relevant parameters, units, validation.” **Code:** C110–113 validates `b` before dispatching to the constructor; C501–503 and C519 hide it for Triangle, Hexagon and Straight Border. The same trap for Hexagon/Straight is **static inference**, not separately exercised. It requires switching back or resetting the constructor to recover.

### 3. Re-selecting the current Source destroys its draft

**Observed, A/B:** configure Grid 12 × 6, then click the already-selected Grid card: values become 8 × 8. No reset action was requested or labelled.

**Requirement:** P27's precise Grid comparison and P32–34's surviving candidate draft; R59 says configuration changes a draft and R93 calls for retained drafts. Cross-constructor memory policy remains explicitly open (R109); the narrower finding is destructive reactivation of the *same* Source. **Code:** C68–79 resets unconditionally; C429–430 calls it even for the selected card. This can erase the precise task candidate while exploring the UI.

### 4. Cancelling guarded Open lands in unrelated New

**Observed, A/B:** from a modified editor, Open… → Open demo: Weekend frame → Cancel replacement. Instead of returning to the editor/Open context, the UI displays the previous New constructor draft; the pending Weekend frame candidate is cleared. Existing edits survive, but the opening intention does not. Confirmation buttons also say “create.”

**Requirement:** P43 permits a demo Document, not different cancellation semantics; R61 proposes “Open failure/cancellation returns to the previous state,” and R59 retains the candidate on replacement cancellation. This is a mismatch with the research opening/commitment model. **Code:** C611–615 routes dirty Open into New; C407 clears pending and step; C415–479 then displays the unrelated New draft. No operation kind/return destination is retained.

### 5. Home inspiration can disagree with the retained pack filter

**Observed, A:** import Workshop → Browse this pack’s Templates → Cancel New → click Home's Plait 5×7 inspiration. Pattern pack remains Workshop; results are only Interlaced rings/Trefoil, but the preview and enabled Create action adopt Plait 5×7, outside that pack.

**Requirement:** R19 links inspiration into “the single catalogue”; R38–40 describes filtered results → selected preview → creation. This undermines the agreed contextual pack-browsing study. **Code:** C329 changes only selection; C391–392 checks search exclusion but not pack membership; C543 filters results by pack; C477 therefore allows the inconsistent selection. Shared code suggests B also behaves this way (**static inference**).

## Impact on recommendation

R107 asks to “Compare equivalent page/modal prototypes”; P3–4 asks which container works better. **Static confounds:** S35–36 versus S61–66 changes two-column Source cards into a vertical list, constructor/detail proportions, preview height (13rem → 17rem), Template columns (two → three), and bounded catalogue scrolling into page scrolling. C284 makes global commands inert only in A; B retains Open, New, Pattern packs and Learn while browsing. C353–359 adds a labelled return action only in B. Consequently task times/preferences measure a bundle of layout and command-access choices, compounded by finding 1. These differences may be studied deliberately, but cannot isolate container preference.

**Observed positives:** both variants created 12 × 6 Grids; rejected zero/fractional Grid dimensions; accepted Annulus half rings and rejected Disc half rings; searched/created Trefoil copies; retained real Free graph edits and Undo through cancellation. A → B switching preserved the edited Free graph canvas DOM and Undo. Cancel replacement retained the New draft. Import → Back retained query/selection, and installed content survived New cancellation. Disabled Workshop blocked creation. Ordinary Back/Forward retained the draft; replacement Back/Forward retained pending work. Floating and keyboard A/B switching worked.

Recommendation: retain the unified Home/New and independent content/Document model as promising; resolve the behavioral mismatches and either equalize or explicitly separate the extra experimental factors before recommending A or B. No conclusion about durable storage/recovery or real-user preference follows from this review.
