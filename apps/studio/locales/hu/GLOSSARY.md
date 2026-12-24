# Knotwork Studio — Hungarian glossary (`hu`)

The Hungarian UI strings in this folder use these renderings of the terms in
`CONTEXT.md`, and no others. English stays the source language; when a term
changes in `CONTEXT.md`, update this table and the `.ftl` files together.

| English (CONTEXT.md) | Magyar | Notes |
|---|---|---|
| Document | dokumentum | |
| Design | terv | not „minta” (pattern is reserved for Templates) |
| Template | sablon | |
| Style | stílus | |
| View | nézet | Finished = Kész, Skeleton = Váz, Construction sheet = Szerkesztési lap, X-ray = Röntgen |
| Grid | rács | |
| Plait | fonat | |
| Border (of a Grid) | szegély | Open = nyitott, Closed = zárt |
| Strand | szál | |
| Crossing | keresztezés | never „kereszteződés” |
| Pass | áthaladás | over = felül, under = alul |
| Break | törés | Horizontal = vízszintes, Vertical = függőleges; never „megszakítás” |
| Pivot | forgáspont | Pivot cursor = forgáspont-kurzor |
| Region | mező | always „mező”, never „terület” |
| Mask | maszk | |
| Dot | pont | primary = elsődleges, secondary = másodlagos |
| Cusp | csúcs | Pointed = hegyes, Round = kerek, Ogee = szamárhát, Polygonal = sokszögű |
| Ribbon | szalag | |
| Centreline | középvonal | |
| Width | szélesség | unit suffix `×sz` |
| Gap | rés | under-gap = alsó rés |
| Curve family | görbecsalád | Tangent Bézier = érintős Bézier, Arc-line = ív és egyenes |
| Colouring | színezés | |
| Palette | paletta | High contrast = Nagy kontraszt |
| Validity | érvényesség | Alternating = váltakozó, Non-alternating = nem váltakozó, Open = nyitott |
| Global flip | teljes átfordítás | Flip (per Crossing) = átfordítás |
| Symmetry | szimmetria | Mirror H/V = vízszintes/függőleges tükör, Rot 2/4 = Forgatás 2/4 |
| Wall-along / Wall-across | hosszanti fal / keresztirányú fal | |
| Termination | végződés | |
| Purpose | cél | Screen = Képernyő, Print = Nyomtatás |
| Transfer sheet | átrajzolólap | |
| Dot grid | pontrács | |
| Tiling (print) | több oldalra osztás | Tile = oldal |
| Registration mark | illesztőjel | |
| Crop marks | vágójelek | |
| Scale bar | méretléc | |
| Compact code | tömör kód | |
| Preset | előbeállítás | |
| Seed | mag | |

## Grammar conventions

- A noun after a numeral is singular („2 szál”, „3 keresztezés”), so the
  plural selectors of the English messages collapse to one form; the
  variables stay the same (a test compares them).
- Row/column positions use ordinals: „3. sor, 4. oszlop”.
- Names inserted into sentences are quoted „…” and placed so that no
  article or case suffix depends on them (no „a(z)”).
- Decimal comma and space-grouped thousands (`1234,5`, `12 345`); `100%`
  without a space.

## Fabrication and editor terms

| English (CONTEXT.md) | Magyar | Notes |
|---|---|---|
| Cut stencil | vágott stencil | „stencil”, not „sablon” (reserved for Template) |
| Profile | profil | |
| Material | anyag | confidence grades: Ellenőrzött / Alátámasztott / Szokásos / Ellenőrizetlen |
| Bridge | híd | |
| Island | sziget | |
| Frame | keret | Frame margin = keretmargó |
| Kerf | vágásrés | |
| Pencil offset | ceruzaeltolás | |
| Validation report | ellenőrzés | Fix = javítás |
| Tool (hand/machine) | szerszám | |
| Guide | segédvonal | Measure = mérés, Dimensions = méretek |

## Free graph, sandbox and playback

| English (CONTEXT.md) | Magyar | Notes |
|---|---|---|
| Free graph | szabad gráf | |
| vertex / edge (of a Free graph) | csomópont / él | not „csúcs” (reserved for Cusp) |
| Edge state | élállapot | Cross = keresztezés, Flip = átfordítás |
| Edge chain (tool) | éllánc | |
| Relax | kiegyenlítés | Pin = rögzítés |
| Sandbox | homokozó | Cut (tool) = vágás |
| Construction playback | a szerkesztés lejátszása | steps: Pontok, Átlók, Meghosszabbítás, Ívek, Pontok törlése, Szövés, Tisztázás, Törés |

## Borders, Capsules and Terminations

| English (CONTEXT.md) | Magyar | Notes |
|---|---|---|
| Border (the Source: a strip along a path) | bordűr | not „szegély” (the Grid's Border state) |
| Unit | egység | repeat = ismétlődés |
| Corner unit | sarokegység | Corner style = sarokstílus: Plait = fonat, Mitre = gér, Bend = hajlítás |
| Fit (policy) | illesztés | Stretch = nyújtás, Spacer = kitöltés, tolerance = tűrés |
| Path | útvonal | Straight = egyenes, Polyline = töröttvonal, Closed = zárt útvonal |
| Capsule | kapszula | library = kapszulatár, Place = elhelyezés, placement = elhelyezés |
| port | csatlakozó | Straight join = egyenes, Sealed = zárt (fal) |
| Termination kinds | végződés | Point = hegyes vég, Loop = hurok, Merge = összefolyás, Zoomorph = állatfej |

## Lessons, exercises and worksheets

| English (CONTEXT.md / 08) | Magyar | Notes |
|---|---|---|
| Pattern pack | mintacsomag | `.knotpack` = tömörített mintacsomag |
| Lesson (flow) | óra, óraterv | step = lépés; Checkpoint = haladás |
| Predict / Reveal | becslés, becsülj / felfedés, fedd fel | Skip = kihagyás |
| Exercise | feladat | Hint = tipp, Check = ellenőrzés |
| Historical corpus | történeti gyűjtemény | entry = tétel; Schematic = vázlatos, Close = közelítő, Exact = pontos |
| Worksheet | feladatlap | set = sorozat, level = szint, answer key = megoldókulcs, pitch = pontköz |
| gcd | lnko | as in the CLI's worksheets |

## Width, deformation, Zoomorph glyphs and shape fill

| English (CONTEXT.md / 02) | Magyar | Notes |
|---|---|---|
| Taper | elvékonyodás | Soft = lágy, Sharp = éles |
| Swell / pinch (Width at Crossings) | kiszélesedés / elvékonyodás | „a keresztezéseknél” — never „kereszteződés” |
| Deformation | torzítás | Arc = ív, Bulge = domborítás, Arch = boltív, Perspective = perspektíva, Wave = hullám |
| Zoomorph glyph | zoomorf jel | head = fej, tail = farok, foot = láb; Mirror = tükrözés |
| Shape fill | alakkitöltés | outline = körvonal |
