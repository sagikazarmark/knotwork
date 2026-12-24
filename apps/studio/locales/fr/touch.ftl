# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — stylet et tactile, calque de fond, calques, copier-coller, réglages
# par élément, sources polaires et réseaux,
# français. Termes selon GLOSSARY.md.

## Copy and paste

ui-edit = Édition
ui-copy = Copier
ui-cut = Couper
ui-paste = Coller
clip-selected = { $n ->
        [one] { $n } pivot ou case sélectionné
       *[other] { $n } pivots et cases sélectionnés
    }
clip-help = Sélectionnez des pivots et des cases avec l'outil Sélection, puis Copier (Mod+C) ; Coller (Mod+V) les place au pointeur ou au curseur de pivot, dans ce document ou dans un autre.
clip-nothing = Rien à copier : sélectionnez d'abord des pivots ou des cases.
clip-empty = Rien à coller : copiez d'abord une partie d'un dessin.
clip-family = Ce morceau vient d'un réseau d'une autre forme et ne peut pas être collé ici.
clip-outside = Aucune partie du morceau ne tombe sur le dessin à cet endroit.
clip-no-pivots = Un graphe libre n'a pas de pivots où coller des ruptures.
history-clip-cut = { $n ->
        [one] { $n } élément coupé
       *[other] { $n } éléments coupés
    }
history-paste = { $n ->
        [one] { $n } élément collé
       *[other] { $n } éléments collés
    }
a11y-copied = { $count ->
        [one] { $count } élément copié
       *[other] { $count } éléments copiés
    }
a11y-clip-cut = { $count ->
        [one] { $count } élément coupé
       *[other] { $count } éléments coupés
    } ; { $strands }
a11y-pasted = { $count ->
        [one] { $count } élément collé
       *[other] { $count } éléments collés
    } ; { $strands }

## Context menu (right-click; long press)

ctx-title = Actions ici
ctx-strand-colour = Couleur du brin…
ctx-clear-break = Effacer cette rupture
ctx-paste-here = Coller ici

## Layers

layers-title = Calques
layers-name = Calque
layers-visible = Visible
layers-locked = Verrouillé
layers-visible-of = { $layer } visible
layers-locked-of = { $layer } verrouillé
layer-underlay = Calque de fond
layer-knot = Nœud
layer-construction = Construction
layer-guides = Guides
layer-locked-knot = Le calque Nœud est verrouillé : déverrouillez-le dans Calques pour le modifier.
layer-locked-guides = Le calque Guides est verrouillé : déverrouillez-le dans Calques pour déplacer les guides.
a11y-layer-shown = { $layer } affiché
a11y-layer-hidden = { $layer } masqué
a11y-layer-locked = { $layer } verrouillé
a11y-layer-unlocked = { $layer } déverrouillé

## Reference-image underlay

doc-import-underlay = Importer un calque de fond…
underlay-import = Importer un calque de fond…
underlay-reimport = L'importer à nouveau…
underlay-help = Un PNG, JPEG ou SVG à décalquer, placé sous le nœud. Vous pouvez aussi déposer une image sur la fenêtre. Il reste sur cet appareil et n'est jamais exporté.
underlay-opacity = Opacité
underlay-adjust = Ajuster
    .tooltip = Glissez l'image pour la déplacer, un coin pour la redimensionner, la poignée ronde pour la faire pivoter (Maj : pas de 15°)
underlay-fit = Ajuster au dessin
underlay-upright = Redresser
underlay-remove = Retirer le calque de fond
underlay-stored = Conservé dans le fichier .knot.
underlay-session-only = Plus de 1 Mo : conservé pour cette session seulement. Le fichier retient son nom et sa position ; importez-le à nouveau après réouverture.
underlay-missing = « { $name } » était trop grand pour être gardé dans le fichier. Importez-le à nouveau pour le voir ; il garde sa position.
underlay-too-large = « { $name } » fait { $mb } Mo, au-delà du 1 Mo conservé dans un fichier .knot : il reste pour cette session seulement.
underlay-unsupported = « { $name } » n'est pas une image PNG, JPEG ou SVG.
underlay-privacy = Le calque de fond ne quitte jamais cet appareil et ne figure dans aucun export.
a11y-underlay-added = Calque de fond « { $name } » placé sous le nœud
a11y-underlay-removed = Calque de fond retiré

## Per-element Style overrides

inspector-title = Brin sélectionné
inspector-hint = Sélectionnez un brin (outil Sélection, clic droit ou appui long) pour lui donner sa propre couleur.
inspector-strand = Brin { $n }, { $crossings ->
        [one] { $crossings } croisement
       *[other] { $crossings } croisements
    }
inspector-fingerprint =
    .tooltip = L'empreinte du brin : la couleur y est rattachée et suit le brin lors des modifications
inspector-orphans = { $n ->
        [one] { $n } couleur personnalisée ne correspond à aucun brin
       *[other] { $n } couleurs personnalisées ne correspondent à aucun brin
    }
inspector-drop = Abandonner
override-needs-per-strand = Les couleurs de brin s'affichent avec la coloration Par brin ou Personnalisée.
history-strand-colour = Couleur du brin { $n }
history-strand-colour-reset = Couleur de palette pour le brin { $n }
history-drop-orphans = Couleurs personnalisées orphelines abandonnées
history-vertex-cusp = Rebroussement du sommet { $n }
vertex-cusp = Rebroussement ici
vertex-cusp-default = Comme le style
vertex-cusp-note = Les rebroussements par sommet ne sont pas encore disponibles. La scène utilise le rebroussement du style ; toute valeur enregistrée est conservée dans le document.

## Polar and lattice Sources

doc-new-source = Nouveau polaire ou réseau…
new-polar = Polaire
new-lattice = Réseau
new-wrapped = Enroulé
new-annulus = Anneau
new-disc = Disque
new-rosette = Rosace
new-sectors = Secteurs
new-rings = Couronnes
new-k = Coins
new-triangle = Triangle
new-hexagon = Hexagone
new-tilted = Grille inclinée
new-side = Points par côté
new-radius = Rayon
new-cylinder-around = Cylindre (gauche et droite joints)
new-cylinder-up = Cylindre (haut et bas joints)
new-torus = Tore
new-create = Créer
new-err-range = Les tailles vont de 1 à 120 (au moins 3 secteurs).
new-err-whole-rings = Un disque ou une rosace demande un nombre entier de couronnes.
new-err-rosette-k = Une rosace demande au moins 3 coins qui divisent les secteurs.
new-err-core = Ce dessin ne peut pas être construit.
source-title = Source
source-annulus = Anneau
source-disc = Disque
source-rosette = Rosace ({ $k } coins)
source-polar-size = { $kind }, { $sectors } secteurs × { $rings } couronnes
source-triangle = Réseau triangulaire, { $size } points par côté
source-hexagon = Réseau hexagonal, rayon { $size }
source-tilted = Grille inclinée { $size }
source-lattice = Réseau { $size }
source-cylinder = Cylindre { $size }
source-torus = Tore { $size }
source-other = Autre source
source-polar-breaks = Une rupture horizontale longe la couronne, une verticale suit le rayon.
source-relative-breaks = Une rupture horizontale longe son arête, une verticale la traverse.
source-wrapped-note = Dessiné déroulé : les pivots d'un bord joint apparaissent des deux côtés.
source-clear = Effacer
source-share-na = Les codes compacts n'existent que pour les dessins sur grille — partagez plutôt le fichier .knot.
source-show-pivots = Afficher les pivots et les ruptures
sym-polar-rot-label = Rotation
sym-polar-rot = Rotation d'ordre { $k }
sym-polar-rot-off = Pas de rotation
sym-polar-mirror = Miroir selon un rayon
sym-none-here = Pas encore d'outils de symétrie sur ce réseau.
a11y-canvas-summary-source = { $source } ; { $strands } ; { $validity }
