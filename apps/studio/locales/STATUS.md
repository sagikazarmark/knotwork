# Translation status

Every shipped UI language and how far its strings can be trusted. English is
the source and the reference. A language is **draft** until a native speaker
has reviewed every message against its `GLOSSARY.md`. Drafts are hidden from
the UI and worksheet language pickers and excluded from automatic language
selection, including stored preferences. When a review is done, set the row's
status to `reviewed`, fill in the reviewer and date, and add the language to `REVIEWED` in
`apps/studio/src/i18n.rs` — a unit test
(`drafts_are_marked_and_match_the_status_table`) keeps this table and the code
in step, and requires the `# DRAFT …` header on every `.ftl` of a draft.

08 §9 Q4 sets the bar for Welsh: a human translator working from `en/*.ftl`
with Welsh Government standardised education terminology where terms exist,
and a Welsh-medium maths teacher reviewing the `fact-*` family (`explain.ftl`)
and the worksheet strings (`worksheet-*` in `edu.ftl`).

Worksheet PDFs use Atkinson Hyperlegible Next. Tests check the bundled
typeface and the fallback stroke font, which has a smaller character set.
Check both when changing worksheet text or the counts on the answer key.

Coverage counts message ids (and attributes) of `apps/studio/locales/<lang>/`
against `en`; the bundled pack's `packs/knotwork-default/i18n/<lang>/` is listed
separately. Parity is enforced by the tests, so a shipped language is always
complete — coverage says nothing about quality.

| Language | Tag | Status | Translator | Reviewer | Date | Coverage | Pack | Notes |
|---|---|---|---|---|---|---|---|---|
| English | `en` | reviewed | source | — | 2026-10-27 | 100 % | 100 % | the reference |
| Cymraeg | `cy` | draft | machine-assisted | — | 2026-10-27 | 100 % | 100 % | needs a human translator and a Welsh-medium maths teacher for `fact-*` and `worksheet-*` (08 §9 Q4); mutations after numerals and the six plural categories need checking; knotwork terms (`cwlwm`, `clymwaith`, `llinyn`, `toriad`, `colyn`) are proposals, see `cy/GLOSSARY.md` |
| Deutsch | `de` | draft | machine-assisted | — | 2026-10-27 | 100 % | 100 % | needs a native reviewer; `Bruch` for Break, `Rapport` for Unit and `Geflecht` for Plait are proposals, see `de/GLOSSARY.md` |
| Español | `es` | draft | machine-assisted | — | 2026-10-27 | 100 % | 100 % | needs a native reviewer (European Spanish); `ruptura` for Break and `cenefa` for Border are proposals, see `es/GLOSSARY.md` |
| Français | `fr` | draft | machine-assisted | — | 2026-10-27 | 100 % | 100 % | needs a native reviewer; `rupture` for Break, `rebroussement` for Cusp and `module` for Unit are proposals, see `fr/GLOSSARY.md` |
| Italiano | `it` | draft | machine-assisted | — | 2026-10-27 | 100 % | 100 % | needs a native reviewer; `filo` for Strand (also "thread") and `rottura` for Break are proposals, see `it/GLOSSARY.md` |
| Magyar | `hu` | draft | machine-assisted | — | 2026-10-26 | 100 % | 100 % | never reviewed by a native speaker |
