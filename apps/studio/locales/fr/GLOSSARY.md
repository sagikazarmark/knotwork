# Knotwork Studio — French glossary (`fr`) — DRAFT

**Status: draft, machine-assisted, not reviewed by a native speaker.**
The French UI strings use these renderings of the terms in `CONTEXT.md`, and no
others. English stays the source language; when a term changes in
`CONTEXT.md`, update this table and the `.ftl` files together. Terms marked
**?** are the least certain. Christian Mercat's French entrelacs tutorial
(entrelacs.net) is the natural reference for a reviewer.

| English (CONTEXT.md) | Français | Notes |
|---|---|---|
| Knot | nœud | "entrelacs" for the craft and for the pupil-facing knot (worksheets avoid `œ`) |
| knotwork (Celtic interlace) | entrelacs (celtique) | |
| Document | document | |
| Design | dessin | **?** not „motif“ (pattern) |
| Template | modèle | |
| Style | style | |
| View | vue | Finished = Fini, Skeleton = Squelette, Construction sheet = Feuille de construction, X-ray = Rayons X, Stencil preview = Aperçu du pochoir |
| Source | source | |
| Grid | grille | cell = case; Tilted Grid = grille inclinée |
| Lattice | réseau | triangulaire / hexagonal |
| Polar | polaire | Annulus = anneau, Disc = disque, Rosette = rosace, ring = couronne, sector = secteur |
| Plait | tresse | |
| Free graph | graphe libre | vertex = sommet, edge = arête |
| Border (of a Grid) | bord | ouvert / fermé |
| Border (the Source) | frise | |
| Unit | module | Corner unit = module d'angle; repeat = répétition; not „unité“ (units of measure) |
| Corner style | style des angles | Plait = Tresse, Mitre = Onglet, Bend = Courbe |
| Capsule | capsule | port = port |
| Strand | brin | never „fil“ (thread), „corde“, „cordon“, „ficelle“ |
| Pass | passage | over = dessus, under = dessous |
| Crossing | croisement | |
| Region | région | not „zone“ |
| Break | rupture | Horizontal = horizontale, Vertical = verticale; **?** not „coupure“ (the Cut tool is „Couper“) |
| Pivot | pivot | Pivot cursor = curseur de pivot |
| Dot | point | primary = primaire, secondary = secondaire |
| Mask | masque | masked = masquée |
| Edge state | état d'arête | Cross = Croiser, Flip = Inverser, Wall-along = Mur le long, Wall-across = Mur en travers |
| Flip | inversion | |
| Global flip | Tout inverser | |
| Validity | validité | Alternating = alterné, Non-alternating = non alterné, Open = ouvert |
| Termination | terminaison | Point = Pointe, Loop = Boucle, Merge = Fusion, Zoomorph = Zoomorphe |
| Zoomorph | zoomorphe | glyph = glyphe |
| Symmetry | symétrie | Mirror = Miroir, Rot 2/4 |
| Centreline | ligne médiane | |
| Ribbon | ruban | |
| Width | largeur | unit suffix `×l` |
| Gap | écart | **?** under-gap = écart dessous |
| Cusp | rebroussement | **?** Pointed = Pointu, Round = Arrondi, Ogee = Accolade, Polygonal = Polygonal |
| Curve family | famille de courbes | Tangent Bézier = Bézier tangent, Arc-line = Arc et droite |
| Painted / True (drawing) | peint / exact | |
| Compact code | code compact | |
| Preset | préréglage | |
| Seed | graine | |
| Underlay | calque de fond | Layers = calques |
| Purpose | usage | Screen = Écran, Print = Impression, Transfer sheet = Feuille de transfert, Cut stencil = Pochoir découpé, Plotter = Traceur, Solid = Solide, Chart = Diagramme (textile) |
| Profile | profil | |
| Material | matériau | |
| Bridge | pont | |
| Island | îlot | |
| Frame | cadre | Frame margin = marge du cadre |
| Pencil offset | décalage crayon | |
| Kerf | saignée | |
| Registration mark | repère de calage | Crop marks = traits de coupe, Scale bar = barre d'échelle |
| Validation report | validation | Fix = correction |
| Pattern pack | pack de motifs | |
| gcd | pgcd | `pgcd(p, q)` in every formula |
| Lesson / step | leçon / étape | |
| Predict / Reveal | prédire / révéler | |
| Exercise | exercice | Hint = indice, Check = Vérifier |
| Historical corpus | corpus historique | entry = entrée; Schematic = Schématique, Close = Proche, Exact = Exacte |
| Worksheet | fiche d'exercices | level = niveau, answer key = corrigé, pitch = pas |

## Conventions

- The interface uses *vous*; texts for pupils (lessons, exercises,
  worksheets, Bain's construction captions) use *tu*.
- Plurals: CLDR one/other; `one` covers 0 and 1 (« 0 brin », « 1 brin »,
  « 2 brins »), which `intl_pluralrules` applies.
- Typography: a no-break space (U+00A0) before `:`, `;`, `!`, `?` and inside
  « guillemets ». Numbers: decimal comma and narrow no-break space (U+202F)
  grouping (`12 345,5`); `100 %`.
- Worksheet PDFs embed Atkinson Hyperlegible Next. A test checks character
  coverage for the worksheet text in every translation.
