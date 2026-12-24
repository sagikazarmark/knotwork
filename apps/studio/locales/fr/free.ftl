# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — graphe libre, bac à sable, explication de la validité et lecture de
# la construction, français. Termes selon
# GLOSSARY.md. `$state` est un état d'arête : cross | flip | wall-along | wall-across.

## Free-graph tools

tool-add-vertex = Ajouter un sommet
    .touch = Touchez un espace vide pour placer un sommet.
    .tooltip = Cliquez dans un espace vide pour placer un sommet (V)
tool-edge-chain = Chaîne d'arêtes
    .touch = Touchez les sommets pour les relier ou un espace vide pour en ajouter un. Pour finir, touchez « Terminer la chaîne d'arêtes ».
    .tooltip = Cliquez des sommets l'un après l'autre pour tracer des arêtes ; cliquez dans le vide pour un nouveau sommet ; Échap termine la chaîne (E)
tool-edge-state = État d'arête
    .touch = Touchez une arête pour changer son état.
    .tooltip = Cliquez sur une arête pour changer son état : Croiser, Mur le long, Mur en travers (et Inverser dans le bac à sable) ; Maj inverse l'ordre (T)
tool-move = Déplacer
    .touch = Faites glisser un sommet pour le déplacer.
    .tooltip = Glissez un sommet ; les flèches déplacent le sommet actif de 1 mm, avec Maj de 10 mm (O)
tool-pin = Épingler
    .touch = Touchez un sommet pour l’épingler ou le détacher. Les sommets épinglés restent en place lors de la relaxation.
    .tooltip = Cliquez sur un sommet pour l'épingler afin que Détendre le laisse en place (K)
free-panel = Graphe libre
free-counts = { $vertices ->
        [one] { $vertices } sommet
       *[other] { $vertices } sommets
    }, { $edges ->
        [one] { $edges } arête
       *[other] { $edges } arêtes
    }
free-relax = Détendre
    .tooltip = Répartir régulièrement les sommets non épinglés sans changer le nœud (Maj+R)
free-snap = Aimanter à 5 mm
free-show-graph = Afficher le graphe
free-pin = Épingler le sommet
free-unpin = Désépingler le sommet
free-delete = Supprimer
free-end-chain = Terminer la chaîne d'arêtes
free-focus-none = Rien n'est actif — appuyez sur ] pour le premier sommet.
free-focus-vertex = Actif : sommet { $n }
free-focus-edge = Active : arête { $n }
free-keys = Touches
free-keys-help = ] et [ déplacent le focus entre sommets et arêtes ; Entrée applique l'outil ; A ajoute un sommet au centre ; C relie le sommet actif à la chaîne d'arêtes ; les flèches déplacent un sommet ; Suppr supprime ; Maj+R détend ; le clic droit supprime.
free-refuse-crosses = Non tracée : l'arête croiserait une autre arête. Knotwork Studio exige un dessin planaire.
free-refuse-through-vertex = Non tracée : une arête passerait par un sommet.
free-refuse-too-close = Non placé : trop près d'un autre sommet.
free-refuse-loop = Non tracée : une arête relie deux sommets différents.
free-refuse-parallel = Non tracée : ces deux sommets ont déjà trois arêtes.
free-refuse-missing = Ce sommet ou cette arête n'existe plus.
free-refuse-relax = Détendre ferait se croiser des arêtes ou changerait le nœud ; rien n'a bougé. Épinglez ou déplacez d'abord un sommet.
status-free-vertex = Sommet { $n }{ $pinned ->
        [true] {" "}(épinglé)
       *[false] {""}
    }
status-free-edge = Arête { $n } · { $state ->
        [cross] Croiser
        [flip] Inverser
        [wall-along] Mur le long
       *[wall-across] Mur en travers
    }

## History labels

history-free-add-vertex = Sommet { $n } ajouté
history-free-add-edge = Arête du sommet { $a } au sommet { $b }
history-free-state = Arête { $n } : { $state ->
        [cross] Croiser
        [flip] Inverser
        [wall-along] Mur le long
       *[wall-across] Mur en travers
    }
history-free-move = Sommet { $n } déplacé
history-free-pin = Sommet { $n } { $pinned ->
        [true] épinglé
       *[false] désépinglé
    }
history-free-delete-vertex = Sommet { $n } supprimé
history-free-delete-edge = Arête { $n } supprimée
history-free-relax = { $n ->
        [one] { $n } sommet détendu
       *[other] { $n } sommets détendus
    }
history-flip = { $on ->
        [true] Inversion
       *[false] Inversion retirée
    } au croisement { $n }
history-cut = { $on ->
        [true] Brin coupé
       *[false] Coupure retirée
    }
history-fix-remove-flip = Retirer l'inversion au croisement { $n }
history-fix-remove-all-flips = Retirer toutes les inversions
history-fix-move-termination = Déplacer la terminaison d'un passage (brin { $n })
history-fix-make-plain = Rendre le tissage simple

## Announcements

a11y-free-vertex = Sommet { $n } ajouté ; { $strands }
a11y-free-edge = Arête du sommet { $a } au sommet { $b } ; { $strands }
a11y-free-state = Arête { $n } : { $state ->
        [cross] Croiser
        [flip] Inverser
        [wall-along] Mur le long
       *[wall-across] Mur en travers
    } ; { $strands }
a11y-free-moved = Sommet { $n } déplacé ; { $strands }
a11y-free-pin = Sommet { $n } { $pinned ->
        [true] épinglé
       *[false] désépinglé
    }
a11y-free-deleted-vertex = Sommet { $n } supprimé ; { $strands }
a11y-free-deleted-edge = Arête { $n } supprimée ; { $strands }
a11y-free-chain-start = Chaîne d'arêtes depuis le sommet { $n } ; choisissez le sommet suivant
a11y-free-chain-end = Chaîne d'arêtes terminée
a11y-free-focus-vertex = Sommet { $n }, { $degree ->
        [one] { $degree } arête
       *[other] { $degree } arêtes
    }{ $pinned ->
        [true] , épinglé
       *[false] {""}
    }
a11y-free-focus-edge = Arête { $n } du sommet { $a } au sommet { $b } : { $state ->
        [cross] Croiser
        [flip] Inverser
        [wall-along] Mur le long
       *[wall-across] Mur en travers
    }
a11y-free-no-focus = Graphe libre : rien n'est actif
a11y-free-relaxed = { $n ->
        [one] { $n } sommet détendu
       *[other] { $n } sommets détendus
    } ; { $strands }
a11y-free-relax-none = Détendre : rien à déplacer
a11y-canvas-summary-free = Graphe libre, { $vertices ->
        [one] { $vertices } sommet
       *[other] { $vertices } sommets
    }, { $edges ->
        [one] { $edges } arête
       *[other] { $edges } arêtes
    } ; { $strands } ; { $validity }
a11y-sandbox = Bac à sable { $on ->
        [true] activé : outils Inverser et Couper disponibles
       *[false] désactivé
    }
a11y-flip = Croisement { $n } { $on ->
        [true] inversé
       *[false] plus inversé
    } ; { $strands }
a11y-cut = { $on ->
        [true] Brin coupé
       *[false] Coupure retirée
    } ; { $strands }
a11y-located-crossing = Croisement { $n } sélectionné
a11y-located-strand = Brin { $n } sélectionné
a11y-playback-step = Étape { $n } sur 8 : { $title }

## Sandbox

sandbox = Bac à sable
sandbox-toggle = Bac à sable : Inverser et Couper
    .tooltip = Débloquer les inversions de croisements et les terminaisons ; le panneau Validité explique leur effet
sandbox-help = Inverser retourne un croisement ; Couper termine un brin par une terminaison. Les deux sont signalés, jamais interdits.
sandbox-keys = Touches : I inverse le croisement sous le curseur, U y coupe (graphe libre : I et X sur l'arête active).
tool-flip = Inverser
    .touch = Touchez un croisement pour changer le brin qui passe au-dessus.
    .tooltip = Cliquez sur un croisement pour inverser son dessus/dessous (bac à sable)
tool-cut = Couper
    .touch = Touchez un brin entre deux croisements pour le couper. Touchez à nouveau la coupure pour la retirer.
    .tooltip = Cliquez sur un brin entre deux croisements pour le terminer par une terminaison ; cliquez à nouveau la coupure pour la retirer (bac à sable)

## Validity explanation

panel-validity = Validité
validity-heading = Validité
validity-aria-label = Validité : { $validity }
validity-crossings = Croisements qui rompent l'alternance
validity-strands = Brins ouverts
validity-chip-crossing = Croisement { $n }
validity-chip-strand = Brin { $n }
validity-chip-odd = À { $passes } passages
validity-fixes = Corrections
fix-remove-flip = Retirer l'inversion
fix-remove-all-flips = Retirer toutes les inversions ({ $n })
fix-move-termination = Déplacer la terminaison d'un passage
fix-make-plain = Rendre le tissage simple
validity-why-not-global-flip = Tout inverser inverse tous les croisements à la fois, donc les croisements qui n'alternent pas n'alternent toujours pas : cela ne peut pas rétablir l'alternance. Retirez les inversions ou rendez le tissage simple.
    .summary = Pourquoi pas Tout inverser ?
explain-break-removal = Retirer cette rupture { $delta ->
        [-1] réunirait deux brins
        [1] séparerait un brin
       *[0] laisserait le nombre inchangé
    }.

## Construction playback

playback-open = Lecture
    .tooltip = Lecture de la construction : les huit étapes de Bain, des points à l'entrelacs fini
playback-title = Lecture de la construction
playback-grid-only = La lecture de la construction demande un dessin sur grille.
playback-stage-aria = étape de construction
playback-step-of = Étape { $n } sur 8 : { $title }
playback-controls = Commandes de lecture
playback-play = Lire
playback-pause = Pause
playback-prev = Étape précédente
playback-next = Étape suivante
playback-scrub = Étape
playback-speed = Vitesse
playback-loop = En boucle
playback-reduced = Les animations réduites sont activées : utilisez Étape suivante et Étape précédente.
construction-step-1 = Points
construction-step-1-caption = Place un point primaire à chaque coin de case et un point secondaire au centre de chaque case.
construction-step-2 = Diagonales
construction-step-2-caption = Relie les milieux des côtés de chaque case par des diagonales à 45° : un losange dans chaque case.
construction-step-3 = Prolonger
construction-step-3-caption = Prolonge les diagonales au-delà du bord du panneau jusqu'à ce qu'elles se rejoignent en pointes.
construction-step-4 = Rebroussements
construction-step-4-caption = Relie les pointes par des rubans de largeur constante, en formant des rebroussements ; les rebroussements vers les coins sont pointus.
construction-step-5 = Gommer les points
construction-step-5-caption = Gomme les points : seuls les rubans restent.
construction-step-6 = Tisser
construction-step-6-caption = À chaque croisement, interromps un ruban, en alternant dessus et dessous.
construction-step-7 = Nettoyer
construction-step-7-caption = Efface toutes les lignes de construction : voici la tresse.
construction-step-8 = Ruptures
construction-step-8-caption = Romps la tresse aux pivots choisis : chaque brin fait demi-tour au lieu de croiser.
