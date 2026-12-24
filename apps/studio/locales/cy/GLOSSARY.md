# Knotwork Studio — Welsh glossary (`cy`) — DRAFT

**Status: draft, machine-assisted, not reviewed.** 08 §9 Q4 asks
for a human translator using Welsh Government standardised education
terminology (TermCymru / the Welsh National Curriculum maths terms) where a
term exists, and a Welsh-medium maths teacher reviewing the `fact-*` family
(`explain.ftl`) and the worksheet strings. Every choice below is a proposal for
that reviewer; terms marked **?** are the least certain. When a term changes
here, change the `.ftl` files with it (08 Q4 also proposes a `cy` column in
`CONTEXT.md` once the terms are agreed).

The Welsh UI strings use these renderings of the terms in `CONTEXT.md`, and no
others. English stays the source language.

## Core terms

| English (CONTEXT.md) | Cymraeg | Notes |
|---|---|---|
| Knot | cwlwm (ll. clymau) | |
| knotwork (Celtic interlace) | clymwaith | "Clymau Celtaidd" for the craft in prose |
| Document | dogfen (b.) | soft mutation after *un*: "1 ddogfen" |
| Design | dyluniad | not *patrwm* (reserved for pattern/Template contexts) |
| Template | templed (ll. templedi) | |
| Style | arddull (b.) | |
| View | golwg (b.) | Finished = Gorffenedig, Skeleton = Sgerbwd, Construction sheet = Taflen lunio, X-ray = Pelydr-X, Stencil preview = Rhagolwg stensil |
| Source | ffynhonnell | |
| Scaffold | sgaffald | docs only |
| Grid | grid | cell = cell (b.; "1 gell", "2 gell", "6 chell") |
| Plait | pleth (b.) | "Mae gan bleth…" (soft mutation after *gan*) |
| Polar | pegynol | Annulus = anwlws **?**, Disc = disg, Rosette = roséd **?**, ring = cylch, sector = sector |
| Lattice | dellt | Tilted Grid = grid ar ogwydd |
| Free graph | graff rhydd | vertex = fertig (ll. fertigau), edge = ymyl (ll. ymylon) |
| Border (of a Grid: open/closed) | ffin | Open = agored, Closed = caeedig |
| Border (the Source: a strip along a path) | stribed (ll. stribedi) | not *ffin*; **?** a reviewer may prefer *border* or *ymylwaith* |
| Unit | uned (b.) | Corner unit = uned gornel; repeat = ailadrodd |
| Corner style | arddull y corneli | Plait = Pleth, Mitre = Meitr, Bend = Tro |
| Capsule | capsiwl (ll. capsiwlau) | port = porth (ll. pyrth); library = llyfrgell |
| Strand | llinyn (ll. llinynnau) | never *edau/edefyn* (thread) or *rhaff* (rope); "2 linyn" |
| Pass | pasiad (ll. pasiadau) **?** | over = dros, under = dan |
| Crossing | croesiad (ll. croesiadau) | "2 groesiad", "3 chroesiad", "6 chroesiad" |
| Region | ardal (b., ll. ardaloedd) **?** | the background areas between strands; not *rhanbarth* (screen regions in a11y text) |
| Break | toriad (ll. toriadau) | Horizontal = llorweddol, Vertical = fertigol; "2 doriad", "3 thoriad" |
| Pivot | colyn (ll. colynnau) **?** | Pivot cursor = cyrchwr colyn; "2 golyn", "3 cholyn" |
| Dot | dot (ll. dotiau) | primary = cynradd, secondary = eilaidd |
| Mask | mwgwd (ll. mygydau) | masked = wedi'i chuddio |
| Edge state | cyflwr ymyl | Cross = Croesi, Flip = Gwrthdroi, Wall-along = Wal ar hyd, Wall-across = Wal ar draws |
| Flip (per Crossing) | gwrthdroad | verb *gwrthdroi* |
| Global flip | Troi'r cyfan drosodd | kept as a name with a capital |
| Validity | dilysrwydd | Alternating = eiledol, Non-alternating = aneiledol **?**, Open = agored |
| Termination | terfyniad | Point = Pwynt, Loop = Dolen, Merge = Uno, Zoomorph = Sŵomorff |
| Zoomorph | sŵomorff | glyph = glyff; head/tail/foot = pen/cynffon/troed |
| Symmetry | cymesuredd | Mirror H/V = Drych Ll/F, Rot 2/4 = Cylchdro 2/4 |
| Centreline | llinell ganol | |
| Ribbon | rhuban | |
| Width | lled | unit suffix `×ll` |
| Gap | bwlch | under-gap = bwlch dan |
| Cusp | cwsb **?** | Pointed = Pigfain, Round = Crwn, Ogee = Ogî **?**, Polygonal = Polygonaidd |
| Curve family | teulu cromliniau | Tangent Bézier = Bézier tangiad, Arc-line = Arc a llinell |
| Colouring / Palette | lliwio / palet | High contrast = Cyferbyniad uchel |
| Compact code | cod cryno | |
| Preset | rhagosodiad | |
| Seed | hedyn | |
| Underlay | is-haen **?** | the reference image under the knot |

## Fabrication terms

| English (CONTEXT.md) | Cymraeg | Notes |
|---|---|---|
| Purpose | diben | Screen = Sgrin, Print = Argraffu, Transfer sheet = Taflen drosglwyddo, Cut stencil = Stensil wedi'i dorri, Laser, Plotter = Plotydd, CNC, Solid = Solet, Chart = Siart |
| Profile | proffil | |
| Material | deunydd (ll. deunyddiau) | not *defnydd* (use); "Defnydd untro" = single use |
| Bridge | pont (ll. pontydd) | |
| Island | ynys (ll. ynysoedd) | |
| Frame | ffrâm | Frame margin = ymyl y ffrâm |
| Pencil offset | gwrthbwyso pensil | |
| Kerf | lled rhych **?** | *rhych* = groove; avoids *toriad* (Break) |
| Registration mark | marc cofrestru | |
| Tile (print) | teilio / tudalen | Crop marks = marciau tocio, Scale bar = bar graddfa |
| Validation report | dilysu | Fix = atgyweiriad |
| Pattern pack | pecyn patrymau | `.knotpack` |

## Education terms (08)

| English | Cymraeg | Notes |
|---|---|---|
| gcd | ffcm (ffactor cyffredin mwyaf) | in every formula: `ffcm(p, q)` |
| Parity | paredd | even = eilrif, odd = odrif |
| Lesson / step | gwers (b.) / cam | Checkpoint = cynnydd |
| Predict / Reveal | rhagfynegi / datgelu | Skip = hepgor |
| Exercise | ymarfer | Hint = awgrym, Check = gwirio |
| Historical corpus | corpws hanesyddol | entry = cofnod; Schematic = Sgematig, Close = Agos, Exact = Union |
| Worksheet | taflen waith | level = lefel, answer key = allwedd atebion, pitch = bylchiad |
| Construction playback | ail-chwarae'r llunio | steps: Dotiau, Croesliniau, Estyn, Bwâu, Dileu'r dotiau, Gwehyddu, Glanhau, Toriadau |

## Grammar conventions

- **Numerals.** A noun after a numeral is singular and mutates as the numeral
  is said: soft mutation after 2 (*dau/dwy*: "2 linyn", "2 groesiad"),
  aspirate after 3 (*tri*: "3 chroesiad") and 6 (*chwe*: "6 chroesiad", "6
  chell"), soft mutation of feminine nouns after 1 ("1 gell", "1 ddogfen");
  4, 5 and 7+ leave the noun alone. Every plural selector therefore names all
  six CLDR categories — zero (0), one (1), two (2), few (3), many (6), other —
  and a unit test enforces it. Where a count has no selector in English (a
  value inside a sentence), the strings use *o* + plural ("{ $min } o
  doriadau") or a "label: value" form, which need no mutation. **?** Whether
  digits should be mutated at all in UI text (vs. always *o* + plural) is a
  style question for the reviewer.
- **Register.** The interface addresses the user with *chi* (Cliciwch,
  Dewiswch); pupil-facing text — lesson prompts,
  worksheet prompts — uses *ti* (Cyfrifa, Una, Gwiria), like the `hu` strings.
  **?** Check against the school's practice.
- **Capitals.** Terms are lower case in running text (*toriad*, *llinyn*);
  labels and buttons start with a capital; names of Views and of Troi'r cyfan
  drosodd keep theirs.
- **Numbers.** Decimal point and comma-grouped thousands, as in English
  (`1,234.5`); `100 %` with a space; 24-hour times.
- Worksheet PDFs embed Atkinson Hyperlegible Next. A test checks character
  coverage for the worksheet text in every translation.
