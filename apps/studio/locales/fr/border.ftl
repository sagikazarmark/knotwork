# DRAFT — machine-assisted, awaiting native review
# Frises et capsules : Document ▸ Nouveau ▸ Frise, la partie
# Frise du panneau Dessin, bibliothèque et placements de capsules, terminaisons.

## Document ▸ New ▸ Border
doc-new-border = Nouvelle frise…
new-border = Frise
new-border-note = Une frise est une bande d'entrelacs le long d'un chemin : un module répété, avec des modules d'angle aux coins. Les chemins en polyligne et fermés se dessinent sur la zone de dessin après Créer.
source-border = Frise { $kind }, { $repeats } modules, { $corners ->
    [one] { $corners } coin
   *[other] { $corners } coins
}

## Path
border-title = Frise
border-path = Chemin
border-path-straight = Droit
border-path-rectangle = Rectangle
border-path-polyline = Polyligne
border-path-closed = Chemin fermé
border-length = Longueur (cases)
border-rect-w = Largeur (cases)
border-rect-h = Hauteur (cases)
border-path-length = Ligne médiane { $cells } cases = { $mm } mm
border-points = { $n ->
    [one] { $n } point, dessiné sur la zone de dessin
   *[other] { $n } points, dessinés sur la zone de dessin
}
border-draw-note = Cliquez des points sur la zone de dessin après Créer ; Entrée termine.
border-draw-help = Cliquez pour ajouter un point (aimanté aux demi-cases) ; cliquez le premier point d'un chemin fermé, appuyez sur Entrée ou faites un clic droit pour terminer ; Retour arrière retire le dernier point ; Échap garde l'ancien chemin.
border-drawing = Tracé du chemin : { $n ->
    [one] { $n } point
   *[other] { $n } points
}
border-path-finish = Terminer le chemin
border-path-undo = Retirer le dernier point
border-path-cancel = Annuler
border-redraw = Redessiner le chemin sur la zone de dessin

## Unit and Corner unit
border-unit = Module
border-unit-source = Le module est
border-unit-inline = une grille modifiée ici
border-unit-capsule = Capsule « { $id } »
border-unit-cols = Longueur du module (cases)
border-unit-rows = Largeur de la frise (cases)
border-unit-editor = Module : cliquez sur un pivot pour changer sa rupture
border-corner-editor = Module d'angle : cliquez sur un pivot pour changer sa rupture
border-unit-note = L'outil Rupture modifie le module à travers n'importe quelle répétition : toutes les répétitions changent avec lui.
border-unit-clear = Effacer
border-mask-mode = Masquer des cases
border-cell-aria = ligne { $row }, colonne { $col } : { $masked ->
    [true] masquée
   *[false] active
}
border-pivot-aria = ligne { $row }, colonne { $col } : { $brk }
border-corner = Style des angles
border-corner-plait = Tresse
border-corner-mitre = Onglet
border-corner-bend = Courbe
border-corner-unit = Module d'angle
border-corners = { $n ->
    [0] Aucun module d'angle sur ce chemin.
    [one] { $n } module d'angle sur ce chemin.
   *[other] { $n } modules d'angle sur ce chemin.
}

## Fit and repeats
border-fit = Ajustement
border-fit-policy = Règle d'ajustement
border-fit-stretch = Étirer les modules
border-fit-spacer = Garder les modules, laisser un intercalaire
border-fit-exact = Remplissages exacts seulement
border-fit-tolerance = Tolérance (%)
border-fit-current = Actuellement { $n } modules, étirés de { $stretch } %.
border-fit-candidates = Ajustements possibles
border-fit-auto = Meilleur ajustement (automatique)
border-fit-row = { $repeats } modules, étirement { $stretch } % : un module de { $unit } mm sur { $length } mm
border-repeats = Répétitions
border-ends = Extrémités ouvertes
border-end-start = Début
border-end-end = Fin
border-ends-note = Sans terminaison, les brins font demi-tour à l'extrémité.

## Terminations
termination-none = Aucune (demi-tour)
termination-point = Pointe
termination-loop = Boucle
termination-merge = Fusion
termination-zoomorph = Zoomorphe
termination-glyph = Glyphe

## Errors
border-err-range = Les tailles doivent être comprises entre 1 et 24 cases pour le module et positives pour le chemin.
border-err-points = Dessinez au moins deux points (trois pour un chemin fermé).
border-err-core = Cette frise ne peut pas être construite : { $msg }

## History
history-border-path = Chemin de la frise modifié
history-border-unit-size = Module redimensionné en { $cols } × { $rows }
history-border-unit-source = Source du module modifiée
history-border-corner = Style des angles : { $corner ->
    [plait] Tresse
    [mitre] Onglet
    [bend] Courbe
   *[unit] Module d'angle
}
history-border-fit = Règle d'ajustement modifiée
history-border-repeats = { $n ->
    [0] Répétitions : meilleur ajustement
   *[other] Répétitions : { $n }
}
history-border-end = Extrémité de la frise modifiée
history-border-unit = Rupture du module modifiée
history-border-mask = Masque du module modifié
history-border-clear = Module effacé

## Announcements
a11y-path-started = Tracé d'un chemin de frise : cliquez des points sur la zone de dessin, Entrée termine.
a11y-path-point = { $n ->
    [one] { $n } point
   *[other] { $n } points
}
a11y-path-cancelled = Tracé du chemin annulé ; la frise garde son chemin.
border-unit-to-capsule = Enregistrer le module comme capsule

## Capsules
capsule-title = Capsules
capsule-make = Créer une capsule à partir de la sélection
    .tooltip = Les cases sélectionnées, avec leurs ruptures, deviennent une capsule ; ses ports sont les côtés tournés vers le reste de la grille ou vers un bord ouvert
capsule-make-help = Sélectionnez des cases avec l'outil Sélection pour en faire une capsule.
capsule-library = Bibliothèque de capsules
capsule-library-empty = Pas encore de capsules dans ce document.
capsule-thumb-alt = Capsule « { $id } »
capsule-rename = Nom de la capsule « { $id } »
capsule-size = { $cols } × { $rows } cases, { $ports ->
    [one] { $ports } port
   *[other] { $ports } ports
}
capsule-place = Placer
capsule-delete = Supprimer
capsule-placing = Placement de « { $id } »
capsule-placing-help = Survolez la zone de dessin et cliquez pour la placer ; ses ports se raccordent aux amorces du bord ouvert de la grille (ou d'une autre capsule) qu'ils touchent. R tourne, M met en miroir, Échap ou clic droit arrête.
capsule-turn = Tourner de 90°
capsule-mirror = Miroir
capsule-placements = Capsules placées
capsule-placement = « { $id } » ligne { $row }, colonne { $col }, { $deg }°{ $mirror ->
    [true] , en miroir
   *[false] {""}
}
capsule-move-left = Déplacer d'une case à gauche
capsule-move-up = Déplacer d'une case vers le haut
capsule-move-down = Déplacer d'une case vers le bas
capsule-move-right = Déplacer d'une case à droite
capsule-remove = Retirer
capsule-ports = Ports : { $joined } sur { $ports } raccordés
capsule-port-join = Raccordement du port { $port }
capsule-join-straight = Droit (les brins passent)
capsule-join-sealed = Fermé (un mur)
capsule-port-open = non raccordé : sort de la grille
capsule-turned-over = Ce placement est en miroir, donc son tissage est l'image retournée.
capsule-err-grid = Les capsules se créent à partir de dessins sur grille et s'y placent.
capsule-err-empty = Sélectionnez d'abord des cases.
capsule-err-id = Ce nom est vide ou déjà utilisé.
capsule-err-in-use = La frise utilise cette capsule comme module.
capsule-err-unknown = Capsule introuvable.
capsule-err-core = La capsule ne peut pas aller là : { $msg }

## History (Capsules)
history-capsule-make = Capsule « { $id } » créée
history-capsule-rename = Capsule renommée « { $id } »
history-capsule-delete = Capsule « { $id } » supprimée
history-capsule-place = Capsule « { $id } » placée
history-capsule-turn = Capsule placée tournée
history-capsule-mirror = Capsule placée mise en miroir
history-capsule-move = Capsule placée déplacée
history-capsule-remove = Capsule placée retirée
history-capsule-join = Raccordement de port modifié

## Announcements (Capsules)
a11y-capsule-placing = Placement d'une capsule : cliquez sur la zone de dessin, R tourne, M met en miroir, Échap arrête.

## The Cut tool's Terminations (sandbox)
cut-kind = L'outil Couper crée
cut-zoomorph-note = Les deux extrémités de la coupure reçoivent le glyphe, ajusté à la largeur du ruban et maintenu droit ; Miroir le retourne. Les packs de motifs ajoutent leurs propres têtes (heads/*.json).
cut-merge-first = Fusion : cliquez la première extrémité.
cut-merge-second = Fusion : cliquez maintenant la seconde extrémité (cliquez de nouveau la première pour annuler).
cut-refused = Cette terminaison est refusée : { $msg }
history-termination = { $kind ->
    [loop] Terminaison en boucle ajoutée
    [merge] Terminaison par fusion ajoutée
    [zoomorph] Terminaison zoomorphe ajoutée
   *[other] Terminaison ajoutée
}
a11y-termination = { $kind ->
    [loop] Terminaison en boucle ajoutée
    [merge] Extrémités fusionnées
    [zoomorph] Terminaison zoomorphe ajoutée
   *[other] Terminaison ajoutée
} ; { $strands }
a11y-merge-first = Première extrémité choisie ; cliquez la seconde pour les fusionner.
a11y-merge-cancelled = Fusion annulée.

## Polar and lattice resize
history-resize-source = Redimensionné en { $a } × { $b }
