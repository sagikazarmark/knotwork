# Persona interview: Anne — teacher and amateur illuminator

Status: persona research artefact, written in character against `overview.md` and `features.md` (draft v0.1). Verified facts are cited; guesses are marked.

## 1. Profile

Anne, 47, teaches mathematics and art at an English-medium secondary in Carmarthenshire (some Welsh-medium groups). Runs a two-week cross-curricular knotwork unit for Years 7–11: symmetry, gcd, Euler's formula, a little topology, insular art history. Evenings: an adult calligraphy class drawing knots by hand with Meehan's dot-grid method and Bain's steps. Own work: illumination in gouache, shell gold and leaf on gesso, on paper and occasionally vellum. Comfortable with Inkscape, GeoGebra and Desmos; not a programmer.

## 2. Current workflow

**Classroom.** (1) Photocopy dot grids from a 2014 Word file. (2) Demonstrate Bain's steps on the visualiser. (3) Pupils draw a 4×6 plait, predict strand count, colour strands to check. (4) Breaklines; pupils design a panel. (5) Extension: gcd table, mirror symmetry, "make a single strand". (6) Digital lesson on a free rectangular-grid web tool; screenshot into Google Slides.

Where it goes wrong: pupils count dots or cells inconsistently so the gcd rule "fails"; the web tool has no undo and no strand count; nothing prints at a sane size; work vanishes when the tab closes; the demo has no replay; dyslexic and dyspraxic pupils struggle with the drawing and the dense UI; no Welsh anywhere.

**Studio.** (1) Pencil a dot grid at 10 or 7.5 mm pitch. (2) Lay out border units and fiddle with corners until the count fits the frame — an evening's work. (3) Ink the construction. (4) Trace onto the final sheet via lightbox or graphite transfer. (5) Paint. Pain: corners; redrawing when the panel changes by half a unit; carpet pages need whole-page planning first; printed references are too dark to trace through vellum.

## 3. Reaction to the vision

The mathematical core is exactly what teaching lacks — a tool that *knows* the strand count and can prove alternation. But the vision reads as a makers' tool; the classroom is one word in a list. Two warnings. "Can never produce a wrong knot" cuts both ways: pupils learn by making a non-alternating mess and seeing *why* it fails, so I need a sandbox where wrongness is allowed and explained. And "optional web service with accounts" is a non-starter for minors; the browser version must be complete without it. Open-source, no install, browser-first: good. WASM on a four-year-old 4 GB Chromebook worries me — a guess until I see it.

## 4. Feature review

**Must-haves (top 10)**
- **D2** — construction playback and printable dot grids/worksheets: the heart of my unit.
- **A7** — strand tracing, component count, gcd and ±1 prediction: predict-then-check *is* the maths.
- **B1** — grid mode, tap-to-cycle pivots: pupils master it in ten minutes.
- **B10** — live strand count, alternation OK, strand highlight under cursor.
- **B11** — keyboard-only editing, screen-reader labels, high-contrast, colour-blind-safe: not optional in a school.
- **B5** — unlimited undo: the feature pupils cry about most.
- **C6** — construction-sheet view (dots + breaks + bands): that *is* the Meehan method, and my tracing print.
- **E2** — true-scale print to A4/A3, poster tiling, mirror-for-transfer.
- **G2** — compact share code/QR: pupils save and hand in work with no accounts.
- **H1** — offline-capable web: Wi-Fi drops mid-lesson; the tool must keep working.

**Nice-to-haves.** B3 live symmetry; D1 symmetry classification; D3 explain panel; D4 exercises; A5 border corners and A3 polar for my own work; B9 templates incl. Allen's eight knots; B12 if Welsh is included; B13 pen/touch for adult learners; C4 per-strand colour; F1 PNG/PDF; G3 file download/upload.

**Don't-cares.** E3–E8 fabrication, A8 invariants, A11 zoomorphs, A13 image-to-knot, G4–G6 server/collaboration, H2–H4 CLI/library/scripting, C7 beyond a simple reveal.

**Objections.** G4 accounts for pupils — no. B12 lists six languages and not Welsh. The "proven" core must not forbid a deliberately broken knot in teaching mode. The gcd conventions (gcd(p,q) vs gcd(2p,q)) must be surfaced consistently in UI and worksheets or pupils will be more confused than before.

## 5. Missing features and new ideas

- **Classroom mode**: teacher fixes grid size, hides advanced panels, large hit targets, "predict strand count" prompt before reveal, optional breakline lock; launched from a URL I can pin in Google Classroom.
- **Worksheet generator**: dot grid at chosen mm pitch; partial construction (steps 1–n drawn, pupil completes); answer key; three differentiation levels; A4 PDF; Welsh/English headers.
- **Lesson flows**: plait → gcd → breaks → symmetry → single strand → history, with checkpoints, mapped to Curriculum for Wales numeracy and digital-competence strands.
- **Error sandbox and counting overlay**: allow a non-alternating weave and explain via D3 why it fails; show dot count, cell count and the gcd formula in the worksheet's convention.
- **Accessibility specifics**: arrow keys move the pivot cursor, Space cycles state; screen reader announces "row 3, column 4: horizontal break; strands: 2"; reduced-motion switch; dyslexia preset (sans-serif, off-white background, left-aligned, 1.5 spacing — BDA style-guide values from memory; page has moved).
- **Historical corpus with sources**: Kells, Durrow, Lindisfarne, Lichfield/Llandeilo Gospels, Welsh stone crosses (Nevern, Carew, Penmon, Margam), each a reconstructed grid file with citation and image-licence note.
- **Construction-line printing and tracing aids**: construction layer in settable light grey (15–25% K) or non-photo blue, finals black, widths in mm; mirror for graphite transfer; registration crosses for stepping a border along a frame; "lightbox mode" (high contrast, thick centreline, no fills).
- **Border fitter and carpet-page layout**: enter frame and unit size in mm, get unit counts and corner solutions; page template with panel regions, margins and central cross, each panel its own grid.
- **Welsh UI** (cy) alongside en.

## 6. Physical/technical constraints

- School filtering applies to all school-managed devices, including those taken home; users must not be able to install extra browsers or unauthorised plugins; schools must run DPIAs on third-party providers ([DfE filtering and monitoring standards](https://www.gov.uk/guidance/meeting-digital-and-technology-standards-in-schools-and-colleges/filtering-and-monitoring-standards-for-schools-and-colleges)). So: one allow-listed domain, no third-party CDNs, fonts or analytics, and a privacy statement I can hand to IT.
- Online services likely to be accessed by under-18s must conform to the ICO's 15-standard Children's code: high-privacy defaults, data minimisation, geolocation off, no nudge techniques ([ICO Children's code](https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/childrens-information/childrens-code-guidance-and-resources/age-appropriate-design-a-code-of-practice-for-online-services/)). Simplest compliance: collect nothing.
- The Curriculum and Assessment (Wales) Act 2021 makes cross-curricular skills (literacy, numeracy, digital competence) and Welsh mandatory curriculum elements ([Hwb summary of legislation](https://hwb.gov.wales/curriculum-for-wales/summary-of-legislation/)). A tool that maps to those strands gets adopted.
- Around 10% of people are dyslexic; the BDA lists screen readers among baseline assistive adjustments ([BDA](https://www.bdadyslexia.org.uk/advice/employers/creating-a-dyslexia-friendly-workplace)).
- Guesses: our Chromebooks are 4 GB, Chrome-managed; pupils cannot print directly, so "download PDF, teacher prints" is the real path; a WASM bundle over ~10 MB will feel slow on school Wi-Fi.

## 7. Platform preferences

Web first — nothing else reaches pupils. Offline matters; PWA install is probably blocked by policy, so caching must work in a plain tab. Desktop for my studio work (file dialogs, printing). Pen tablet is attractive for the adult class. No pupil accounts; no personal data at all. Collaboration not needed; a share code is enough. Pricing: schools pay nothing — free and open-source is the only route in; I'd pay £20–30 once for a desktop build. Language: English and Welsh, in UI and on worksheets.

## 8. User stories

1. *As a teacher*, I open a classroom-mode URL on a Chromebook with no login, set a 5×7 plait, and pupils predict the strand count before reveal. **Accept:** loads in <5 s on a 4 GB Chromebook; prediction shown on-screen; reveal colours each strand with a colour-blind-safe palette; no network calls after load.
2. *As a teacher*, I generate a differentiated worksheet set. **Accept:** A4 PDF; dot pitch in mm; three levels; answer key on a separate page; Welsh/English headers; true scale with a 10 mm check bar printed.
3. *As a pupil using a screen reader*, I build a knot by keyboard. **Accept:** every pivot reachable by arrow keys; state change announced; strand count announced on change; no mouse-only control.
4. *As an illuminator*, I fit a border to a 180×260 mm frame. **Accept:** I enter frame and unit size; tool proposes unit counts and corner solutions; PDF with construction lines at 20% grey, centrelines black, mirrored on request.
5. *As an adult learner*, I replay a historical panel's construction. **Accept:** citation shown; Bain/Meehan step order; pause and step back; printable at each step.

## 9. Questions back to the team

- Will the browser build be complete with zero server, third-party assets or telemetry?
- How does a 20×20 grid feel on a 4 GB Chromebook in WASM? Will you test on one?
- Can the "proven" core relax into a teaching sandbox that permits and explains invalid weaves?
- Which gcd convention will the UI show, and will worksheets match it?
- Is Welsh localisation on the table? Community translations accepted?
- Who sources and licenses the historical examples?
- Is PDF export true vector at true scale, with settable grey for construction lines?

## 10. Five-line summary

A mathematically honest, browser-only, account-free knot tool would transform my unit; the current vision aims at makers and treats teaching as an afterthought.
Must-haves: D2, A7, B1, B10, B11, B5, C6, E2, G2, H1.
Biggest gaps: classroom mode with worksheets and lesson flows; a Welsh-inclusive historical corpus with sources; construction-line and tracing print controls.
Blockers: pupil accounts, third-party assets behind school filtering, no Welsh.
Adoption follows if it runs on a cheap Chromebook from one allow-listed URL and prints a worksheet in two clicks.
