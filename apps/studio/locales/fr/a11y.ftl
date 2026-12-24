# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — textes d'accessibilité, français. `$strands` est une
# expression `status-strands` déjà rendue (« 2 brins »).

## Canvas

canvas-aria = éditeur d'entrelacs
canvas-empty = Rien à dessiner pour l'instant
canvas-updating = Mise à jour…
a11y-canvas-summary = Grille de { $cols } sur { $rows } ; { $strands } ; { $validity }
a11y-cursor-grid = Curseur de pivot
a11y-canvas-help = Les flèches déplacent le curseur de pivot ; Espace ou Entrée change sa rupture ; H et V posent, Suppr efface ; F6 passe d'une zone à l'autre.

## Live-region messages

a11y-cursor = ligne { $row }, colonne { $col } : { $brk }
a11y-pivot = ligne { $row }, colonne { $col } : { $brk } ; { $strands }
# Description du curseur de pivot, aussi le texte de la case de grille.
a11y-pivot-announce = ligne { $r }, colonne { $c } : { $state ->
        [none] pas de rupture
        [horizontal] rupture horizontale
       *[vertical] rupture verticale
    } ; brins : { $n }
a11y-painted = Ruptures peintes : { $count } ; { $strands }
a11y-mask = Cases modifiées : { $count } ; { $strands }
a11y-symmetry = Pivots écrits par { $op } : { $count } ; { $strands }
a11y-edge = Bord de la grille
a11y-undo = Annulé : { $label } ; { $strands }
a11y-redo = Rétabli : { $label } ; { $strands }
a11y-view = Vue : { $view }
a11y-zoom = Zoom { $pct } pour cent
a11y-flip-offer = Le miroir a retourné le tissage. Appuyez sur F pour tout inverser.
a11y-resized = Grille redimensionnée en { $cols } sur { $rows } ; { $strands }
a11y-join = Joindre les brins : { $before } à { $after }
a11y-validity = Le tissage est maintenant { $validity ->
        [alternating] alterné
        [non-alternating] non alterné
        [non-alternating-open] non alterné, ouvert
       *[open] ouvert
    }
a11y-tool = Outil : { $tool }
a11y-symmetry-on = { $op } activé
a11y-symmetry-off = { $op } désactivé

## Shell regions cycled by F6

a11y-region-canvas = Zone de dessin
