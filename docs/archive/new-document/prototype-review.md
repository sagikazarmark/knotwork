# New Document prototype review

Reviewed 31 October 2026 against working-tree changes based on
`2bc20b33b6b1cd0cb7ee0d9c65ebd11f99f325af`. Five independent agents reviewed
implementation standards, flow fidelity, and four simulated persona lenses.
Agents exercised the running prototype in Chromium. Persona preferences are
analytical hypotheses, not findings from recruited users.

## Recommendation

**Keep Home-first startup and the unified New Document model. Use a corrected
modal as the next desktop baseline, with a full-screen, scrollable presentation
on narrow screens.** This is a provisional direction, not evidence that modals
are intrinsically better or a validated production decision.

Home should have no active Document, with prominent New, Open and visual
Template entry. New should retain Create / From Template, discoverable Source
choices, preview-before-commit and safe cancellation. Pattern packs remain
app-level content, with contextual import and pack filtering in New, and
management/Learn destinations outside it.

Why modal-first: it fits repeated creation as a bounded detour from editing,
keeps the current Document visible, and offers a more compact desktop layout.
The beginner and expert reviews favor that direction. The teacher and maker
reviews favor the page's browsing space and context. Preserve their concerns
through generous previews, explicit return wording and reachable actions—not
by immediately building two permanent creation workflows.

**Repair comparison-breaking defects before making the final container
decision.** The present page has scrolling and focus defects; comparing it to
the modal now would reward implementation differences. A/B also changes Source
cards versus list, preview size, Template columns, scrolling and global command
availability. Hold these constant in the next container comparison.

## Standards

The standards reviewer reported two concrete implementation-quality findings,
both heuristic correctness/accessibility judgments rather than claimed hard
documented-standard violations:

1. **Grid Rows spinner generates rejected half-integers.** A `min=0.5` step base
   makes ArrowUp from 8 become 8.5 even when `step=1`; the builder rejects it.
2. **Page replacement confirmation loses focus.** Focus falls to BODY when the
   step replaces its initiating control; immediate Escape does nothing.

Positive findings: debug-only isolation, real builders/Modal/Canvas reuse and
scoped theme-based CSS are appropriate for a disposable prototype. Real edits
and Undo survived cancellation. No mandatory architectural refactor is implied.

[Detailed standards review](notes/review-standards.md)

## Spec and flow fidelity

The spec reviewer reported five findings against the bounded prototype promises
and the research's proposed behavior; research proposals remain unapproved:

1. **Focus/cancellation continuity is partial.** Page substeps lose focus;
   returning from New does not reliably restore the actual invoking action.
2. **Invisible fields can invalidate a constructor.** Clear Tilted Rows, then
   choose Triangle: the hidden Rows value still blocks Create.
3. **Reselecting the active Source resets parameters.** Clicking Grid again
   resets 12 × 6 to 8 × 8 without an explicit reset action.
4. **Cancelling guarded Open enters unrelated New.** The existing work survives,
   but the Open candidate/context is discarded and confirmation says “create.”
5. **Home inspiration can conflict with the retained pack filter.** Choose
   Workshop, cancel, then choose Home's Plait: Workshop results exclude Plait,
   while the selected preview and enabled action still create it.

No material unrequested capability was found. Explicitly simulated storage,
Open and Save are acceptable study boundaries. Retained Documents, normal
validation, Template copying, imports surviving New cancellation and ordinary
Back/Forward worked in exercised journeys.

[Detailed spec review](notes/review-spec.md)

**Axis summary:** Standards: 2 findings, with page focus loss undermining
keyboard evaluation. Spec: 5 findings, with cancellation/return-context behavior
the principal lifecycle concern. Counts overlap across axes and are not unique
bug totals.

## Persona review

| Simulated lens | Preferred direction | Main concern |
| --- | --- | --- |
| Beginner | Home-first, modal-led responsive experience | Visual starting points, copy confidence, and reaching preview/confirmation. |
| Returning expert | Modal-first desktop | Repeat-creation speed, predictable parameters, keyboard submission and cancellation. |
| Teacher | Page | Finding assigned pack content, preserving imports, and discovering Learn. |
| Maker | Page-first responsive experience | Physical dimensions, settings origins, and readable previews with magnification. |

The beginner found a concrete **scrolling blocker**: Home/page content inherits
a viewport-constrained, overflow-hidden app ancestor without its own scrolling
container. At 1440 × 768, Create begins around y=800 and wheel scrolling does not
reveal it. The coordinator independently reproduced this. Mobile page content
is also affected. Earlier checks established horizontal reflow, not vertical
action reachability; those checks were insufficient.

The expert counted 9–10 Tab presses to Columns and found that Enter in Rows
does not create. This supports better parameter focus and form submission,
not a conclusion that a particular container necessarily needs fewer keys.

The teacher/maker review identified an important experiment limit: Workshop
only relabels built-in Templates. It tests the import handoff, not whether users
can discover genuinely new content. Physical sizing and inherited Fabrication
settings were not represented enough to evaluate maker needs.

Persona notes: [beginner](notes/review-persona-beginner.md),
[expert](notes/review-persona-expert.md),
[teacher and maker](notes/review-persona-teacher-maker.md).

## Smallest useful next iteration

1. Restore Home/page scrolling and keep confirmation reachable on small/short
   viewports; prevent the study toolbar covering task controls.
2. Repair substep focus/Escape, return destinations, native dimension constraints,
   hidden-field validation and destructive same-Source reselection.
3. Explicit Home Template choices should reveal that item, clearing conflicting
   search/pack filters. Retain drafts for a generic return to New.
4. Add one genuinely pack-only Template to the fixture, with an obvious content
   origin and a real destination in the catalogue. Persistence can remain
   explicitly simulated for this study.
5. Compare equivalent modal/page contents through actual task walkthroughs:
   Template copy, precise Grid, Free graph, import/discovery and cancellation.
   Include a keyboard user and a narrow/short viewport. Test startup policy
   separately from container preference.

No production code was changed during this review. The recommendation is to
refine this prototype, then choose the final presentation from real task
evidence before writing the implementation spec.
