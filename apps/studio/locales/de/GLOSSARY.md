# Knotwork Studio — German glossary (`de`) — DRAFT

**Status: draft, machine-assisted, not reviewed by a native speaker.**
The German UI strings use these renderings of the terms in `CONTEXT.md`, and no
others. English stays the source language; when a term changes in
`CONTEXT.md`, update this table and the `.ftl` files together. Terms marked
**?** are the least certain.

| English (CONTEXT.md) | Deutsch | Notes |
|---|---|---|
| Knot | Knoten | |
| knotwork (Celtic interlace) | Flechtwerk, Flechtband (art history) | "Knotenmuster" in prose |
| Document | Dokument | |
| Design | Entwurf | not „Muster“ (pattern) |
| Template | Vorlage | not „Schablone“ (reserved for stencil) |
| Style | Stil | |
| View | Ansicht | Finished = Fertig, Skeleton = Skelett, Construction sheet = Konstruktionsblatt, X-ray = Röntgen, Stencil preview = Schablonenvorschau |
| Source | Quelle | |
| Grid | Raster | cell = Zelle; Tilted Grid = gekipptes Raster |
| Lattice | Gitter | triangular/hexagonal = Dreiecks-/Sechseckgitter |
| Polar | polar | Annulus = Kreisring, Disc = Scheibe, Rosette = Rosette, ring = Ring, sector = Sektor |
| Plait | Geflecht | **?** „Zopfgeflecht“ is also used |
| Free graph | freier Graph | vertex = Ecke, edge = Kante — never „Knoten“ for a vertex (that is the Knot) |
| Border (of a Grid) | Rand | offen / geschlossen |
| Border (the Source) | Bordüre | |
| Unit | Rapport (textile repeat unit) | Corner unit = Eckrapport; repeat (count) = Wiederholung; not „Einheit“ (units of measure) |
| Corner style | Eckstil | Plait = Geflecht, Mitre = Gehrung, Bend = Biegung |
| Capsule | Kapsel | port = Anschluss |
| Strand | Strang (Pl. Stränge) | never „Faden“ (thread), „Schnur“, „Kordel“, „Seil“ |
| Pass | Durchgang | over = oben/über, under = unten/unter |
| Crossing | Kreuzung | |
| Region | Feld | not „Bereich“ (screen regions) |
| Break | Bruch (Pl. Brüche) | Horizontal = horizontal, Vertical = vertikal; **?** not „Unterbrechung“ (that is the Gap) |
| Pivot | Drehpunkt | Pivot cursor = Drehpunkt-Cursor |
| Dot | Punkt | primary = primär, secondary = sekundär |
| Mask | Maske | masked = maskiert |
| Edge state | Kantenzustand | Cross = Kreuzen, Flip = Umkehren, Wall-along = Wand längs, Wall-across = Wand quer |
| Flip | Umkehrung | |
| Global flip | Alles umkehren | |
| Validity | Gültigkeit | Alternating = alternierend, Non-alternating = nicht alternierend, Open = offen |
| Termination | Abschluss | Point = Spitzes Ende, Loop = Schlaufe, Merge = Zusammenführung, Zoomorph = Zoomorph |
| Zoomorph | Zoomorph | glyph = Glyph |
| Symmetry | Symmetrie | Mirror = Spiegel, Rot 2/4 = Drehung 2/4 |
| Centreline | Mittellinie | |
| Ribbon | Band | |
| Width | Breite | unit suffix `×B` |
| Gap | Lücke | under-gap = untere Lücke |
| Cusp | Spitze | Pointed = Spitz, Round = Rund, Ogee = Kielbogen, Polygonal = Polygonal |
| Curve family | Kurvenfamilie | Tangent Bézier = Tangenten-Bézier, Arc-line = Bogen und Gerade |
| Painted / True (drawing) | Gemalt / Echt | |
| Compact code | Kurzcode | |
| Preset | Voreinstellung | |
| Seed | Startwert | |
| Underlay | Unterlage | |
| Purpose | Zweck | Screen = Bildschirm, Print = Druck, Transfer sheet = Transferbogen, Cut stencil = Schneideschablone, Solid = Volumenkörper, Chart = Zählmuster |
| Profile | Profil | |
| Material | Material | |
| Bridge | Steg | |
| Island | Insel | |
| Frame | Rahmen | Frame margin = Rahmenbreite |
| Pencil offset | Stiftversatz | |
| Kerf | Schnittfuge | |
| Registration mark | Passermarke | Crop marks = Schnittmarken, Scale bar = Maßstabsleiste |
| Validation report | Prüfung | Fix = Korrektur |
| Pattern pack | Musterpaket | |
| gcd | ggT | `ggT(p, q)` in every formula |
| Lesson / step | Lektion / Schritt | |
| Predict / Reveal | vorhersagen / aufdecken | |
| Exercise | Übung | Hint = Tipp, Check = Prüfen |
| Historical corpus | historisches Korpus | entry = Eintrag; Schematic = Schematisch, Close = Nah, Exact = Exakt |
| Worksheet | Arbeitsblatt | level = Stufe, answer key = Lösungen, pitch = Punktabstand |

## Conventions

- The interface uses *Sie*; texts for pupils (lessons,
  exercises, worksheet prompts and Bain's construction captions) use *du*.
- Plurals: CLDR one/other; every plural selector names both.
- Numbers: decimal comma and `.` grouping (`1.234,5`); `100 %` with a space.
- Worksheet PDFs embed Atkinson Hyperlegible Next. A test checks character
  coverage for the worksheet text in every translation.
