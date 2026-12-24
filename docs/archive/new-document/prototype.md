# New Document prototype — throwaway

**Question:** does a unified Create / From Template experience work better as a
modal over Home/the editor, or as a dedicated page?

From the repository root, run:

```sh
npm --prefix apps/knotwork-app run prototype:new
```

Open either starting point:

- [A — modal](http://localhost:8083/?prototype=new&variant=A)
- [B — full page](http://localhost:8083/?prototype=new&variant=B)
- [Automatic New on startup](http://localhost:8083/?prototype=new&variant=A&new=1)

The floating arrows switch A/B without discarding the current Document or New
draft. Left/right keys do the same outside native fields and the canvas.
**Walkthrough & state** contains five tasks and the live study state.
Refresh starts over. Browser Back/Forward navigates between Home/editor and New.

## Try these journeys

1. Start from a Template; search for a Trefoil and inspect its preview before
   creating an editable copy.
2. Create a Grid with 12 columns and 6 rows. Compare the parameter forms in A/B.
3. Create an empty Free graph and click the real canvas to place a vertex.
4. From New → From Template, use Import / manage Pattern packs → Simulate import
   → Browse this pack’s Templates. Find the pack-only Workshop Plait 9×3.
   Cancel New and check that the imported pack
   remains available in this session.
5. Change a Break in the scratch editor (or use Simulate unsaved changes).
   Start New, configure a candidate, then cancel. Also try Create → Cancel
   replacement → Cancel: the original edits and candidate draft should survive.

## What is real and what is simulated

Real: built-in Template Documents and SVG previews, existing Grid/Polar/Lattice/
Wrapped/Border builders, an empty Free graph, and the scratch Canvas including
editing and Undo. Dimensions are counts/cells, not physical fabrication bounds.
The prototype limits interactive dimensions to keep previews small.

Simulated: Open/Recent use a built-in demo Document; Save is an in-memory
confirmation. The Workshop pack is a labelled fixture containing an original
CC0 Plait 9×3 that is absent from the built-in catalogue. Its Style Preset and
lesson entries are illustrative. Import, installation, enable/disable and removal are memory-only;
no archive is read and no persistence is validated. Learn illustrates content
placement, not lesson playback. Shape fill, imported descriptions, drawn Border
paths, complete Style/Fabrication controls and recovery are outside this study.

The host runs before Platform/DocHost startup. There is no active Document or
scratch Session until creation/open is confirmed. It does not mount autosave or
touch application preferences. Code and stylesheet are reachable only in debug
builds with `prototype=new`; the existing shell study keeps its own URLs.
The launch command disables bulky WASM debug symbols to keep bundling practical
in a small development environment, while retaining debug assertions and the
development-only host.

## Sources and disposition

### Refinement after independent review

A/B now share Source cards, Template columns, preview size, command availability,
parameter forms and explicit return labels. Both use full-width content on
narrow screens. Following hands-on feedback, the preferred modal has its own
integrated footer: header, tabs and actions remain within the dialog while the
choice/preview body scrolls. The page retains its page-level action bar.

- Home/page have real scroll containers; modal confirmation stays inside the
  dialog, above the separate comparison controls. Selecting a Source reveals its parameters;
  selecting a Template reveals its preview.
- New focuses the first dimension or Template search. Enter in dimensions
  creates; Escape backs out one substep at a time, then returns to the opener.
- Same-Source reselection keeps parameters, integer spinners stay integral,
  and hidden dimensions are ignored by builders.
- Explicit Home Template choices clear conflicting filters. Generic New keeps
  the previous candidate; unavailable or filtered-out selections cannot create.
- Guarded Open retains its own confirmation/cancel destination instead of
  entering New. Pack removal leaves already-created copies intact.

These changes address the [prototype review](prototype-review.md).
They refine the study; a presentation verdict still needs hands-on user review.

Refinement checks passed in Chromium for both variants: integer spinner and
Enter submission, preserved dimensions on reselection, hidden-field validation,
replacement/import focus and sequential Escape, guarded Open cancellation,
pack-only discovery/copy/removal, Home filter reset and opener restoration.
Actual wheel scrolling and hit-tested confirmation controls were checked at
1440 × 768 and 390 × 844, including scrolling the modal without moving its
confirmation footer. No browser exceptions were observed.

Verification: WASM `cargo check`, the debug web bundle, formatting and whitespace
checks passed. Headless Chromium walkthroughs covered both variants, 12 × 6 Grid
creation, all additional constructor previews, a real Free graph vertex and
Undo across variant switching/cancellation, Template search/copy, simulated
pack import surviving cancellation, modal focus/Escape, and 390 px layouts.
No browser exceptions or local/session-storage writes were observed. This is
functional smoke verification, not a usability study.

- [Research report](experience.md)
- Code: [new_document_prototype.rs](../../../apps/studio/src/ui/new_document_prototype.rs); styles: [new-document-prototype.css](../../../apps/studio/assets/new-document-prototype.css).
- **Direction selected in hands-on feedback: modal.** Its actions belong inside
  the dialog rather than floating over the page. Broader user validation is
  still pending; this code remains a disposable interaction study.

When a direction is selected, record the decision and archive the prototype on
a throwaway branch with an implementation-issue pointer. No commit or branch
has been created as part of this prototype task.
