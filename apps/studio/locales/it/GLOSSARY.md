# Knotwork Studio — Italian glossary (`it`) — DRAFT

**Status: draft, machine-assisted, not reviewed by a native speaker.**
The Italian UI strings use these renderings of the terms in `CONTEXT.md`, and
no others. English stays the source language; when a term changes in
`CONTEXT.md`, update this table and the `.ftl` files together. Terms marked
**?** are the least certain.

| English (CONTEXT.md) | Italiano | Notes |
|---|---|---|
| Knot | nodo | |
| knotwork (Celtic interlace) | intreccio (celtico) | the weave itself is also „intreccio“ |
| Document | documento | |
| Design | disegno | not „motivo“ (pattern) |
| Template | modello | |
| Style | stile | |
| View | vista | Finished = Finita, Skeleton = Scheletro, Construction sheet = Foglio di costruzione, X-ray = Raggi X, Stencil preview = Anteprima stencil |
| Source | sorgente | |
| Grid | griglia | cell = cella; Tilted Grid = griglia inclinata |
| Lattice | reticolo | triangolare / esagonale |
| Polar | polare | Annulus = anello, Disc = disco, Rosette = rosone, ring = corona, sector = settore |
| Plait | treccia | |
| Free graph | grafo libero | vertex = vertice, edge = spigolo |
| Border (of a Grid) | bordo | aperto / chiuso |
| Border (the Source) | fregio | |
| Unit | modulo | Corner unit = modulo d'angolo; repeat = ripetizione |
| Corner style | stile degli angoli | Plait = Treccia, Mitre = Ugnatura, Bend = Curva |
| Capsule | capsula | port = porta |
| Strand | filo (pl. fili) | **?** „filo“ also means thread; it is the everyday word (cf. Hungarian „szál“) — never „corda“, „cordone“, „spago“, „fune“; a reviewer may prefer „trefolo“ |
| Pass | passaggio | over = sopra, under = sotto |
| Crossing | incrocio (pl. incroci) | |
| Region | regione | not „zona“ |
| Break | rottura | **?** not „interruzione“ (that is the Gap) or „taglio“ (the Cut tool) |
| Pivot | perno | Pivot cursor = cursore del perno |
| Dot | punto | primary = primario, secondary = secondario |
| Mask | maschera | masked = mascherata |
| Edge state | stato dello spigolo | Cross = Incrocia, Flip = Inverti, Wall-along = Muro lungo, Wall-across = Muro trasversale |
| Flip | inversione | |
| Global flip | Inverti tutto | |
| Validity | validità | Alternating = alternato, Non-alternating = non alternato, Open = aperto |
| Termination | terminazione | Point = Punta, Loop = Asola, Merge = Unione, Zoomorph = Zoomorfo |
| Zoomorph | zoomorfo | glyph = glifo |
| Symmetry | simmetria | Mirror = Specchio (O = orizzontale, V = verticale), Rot 2/4 |
| Centreline | linea mediana | |
| Ribbon | nastro | |
| Width | larghezza | unit suffix `×l` |
| Gap | stacco | **?** under-gap = stacco sotto |
| Cusp | cuspide | Pointed = Appuntita, Round = Tonda, Ogee = Inflessa **?**, Polygonal = Poligonale |
| Curve family | famiglia di curve | Tangent Bézier = Bézier tangente, Arc-line = Arco e retta |
| Painted / True (drawing) | dipinto / esatto | |
| Compact code | codice compatto | |
| Preset | preimpostazione | |
| Seed | seme | |
| Underlay | immagine di sfondo | Layers = livelli |
| Purpose | scopo | Screen = Schermo, Print = Stampa, Transfer sheet = Foglio di trasferimento, Cut stencil = Stencil tagliato, Solid = Solido, Chart = Schema (tessile) |
| Profile | profilo | |
| Material | materiale | |
| Bridge | ponte | |
| Island | isola | |
| Frame | cornice | Frame margin = margine della cornice |
| Pencil offset | scostamento matita | |
| Kerf | solco di taglio | |
| Registration mark | tacca di registro | Crop marks = segni di taglio, Scale bar = barra di scala |
| Validation report | verifica | Fix = correzione |
| Pattern pack | pacchetto di motivi | |
| gcd | MCD | `MCD(p, q)` in every formula |
| Lesson / step | lezione / passo | |
| Predict / Reveal | prevedere / rivelare | |
| Exercise | esercizio | Hint = suggerimento, Check = Verifica |
| Historical corpus | corpus storico | entry = voce; Schematic = Schematica, Close = Vicina, Exact = Esatta |
| Worksheet | scheda | level = livello, answer key = soluzioni, pitch = passo dei punti |

## Conventions

- The whole interface uses *tu* (Clicca, Seleziona), as most Italian apps do.
- Plurals: CLDR one/other; every plural selector names both.
- Numbers: decimal comma and `.` grouping (`1.234,5`); `100 %`.
- Quotation marks: «…».
- Worksheet PDFs embed Atkinson Hyperlegible Next. A test checks character
  coverage for the worksheet text in every translation.
