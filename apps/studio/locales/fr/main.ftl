# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — cadre, barre d'outils, panneau Dessin, barre d'état et historique
# (fr). Termes selon locales/fr/GLOSSARY.md. L'interface vouvoie ; les textes
# destinés aux élèves (classe, fiches) tutoient.

## Shell

app-name = Knotwork Studio
route-loading = Chargement…
ui-untitled = Sans titre
ui-modified = Modifié
ui-unmodified = Aucune modification
route-templates = Modèles
route-packs = Packs
route-export = Exporter
route-print = Imprimer
route-settings = Réglages
route-help = Aide
ui-back-to-editor = Retour à l'éditeur
ui-close = Fermer
ui-language = Langue
ui-language-draft = { $name } (ébauche)

## Studio shell

studio-analysis = Analyse
studio-inspector = Inspecteur
studio-close-inspector = Fermer l'inspecteur
studio-open-inspector = Ouvrir l'inspecteur
studio-symmetry-off = Symétrie : Désactivée
studio-style-scope = Style entier · tous les brins
inspector-expand = Agrandir l’inspecteur
inspector-restore = Afficher le canevas à côté de l’inspecteur
resize-pending = Grille : { $current } · En attente : { $draft }
resize-review = Appliquer le changement de taille de la grille ?
resize-discard = Annuler le redimensionnement
resize-apply = Redimensionner le dessin
dimensions-proof = Vérifier la taille à l’exportation
hint-break-help = Fonctionnement des ruptures
hint-select-touch = Touchez un ruban pour sélectionner un brin. Encadrez les points pour sélectionner les pivots.
fit-usable = Espace entre les marges
fit-grid-only = Grille seule
fit-overrun = Dépassement du motif (largeur × hauteur)
fit-within = Les bords du ruban respectent les marges.
fit-unlock-cell = Désactivez « Garder la taille de case » pour ajuster le motif.
size-cut = Tracés de découpe
size-tool = Trajectoires de l’outil
job-review = Vérifier
job-recheck = Motif ou réglages modifiés. Vérifiez à nouveau la sortie.
strand-identifier = Identifiant du brin
zoom-to-edit = Agrandir pour modifier
last-break = Dernière rupture
break-consequence = Une rupture peut joindre deux brins ou en diviser un. Vérifiez le nombre de brins dans Analyse.
hint-flood-touch = Touchez une zone pour remplir ou supprimer son masque.
flood-ignore = Ignorer les ruptures
selection-horizontal = Horizontale
selection-vertical = Verticale
selection-clear = Effacer les ruptures
selection-pivots = Pivots : { $n }
selection-cells = Cases : { $n }
selection-strands = Brins : { $n }
studio-style-locked = Le style est géré par la leçon ou l'exercice en cours.
studio-learn = Apprentissage
studio-tools-menu = Outils
studio-show-on-canvas = Afficher sur le canevas
studio-resize-inspector = Redimensionner l’inspecteur (touches fléchées ; double-clic pour réinitialiser)
studio-application-menu = Menu de l'application
studio-document-menu = Document
studio-no-weave = Aucun entrelacs visible
studio-masked = Le masque couvre la grille. Choisissez « Effacer les masques » dans Analyse ou annulez la dernière modification.
studio-zoom = Zoom : ajuster ou 100 %
fab-empty-recovery = Aucun motif à découper. Revenez au dessin et démasquez des cellules, ajoutez un motif ou annulez la dernière modification.
fab-stencil-open = L’entrelacs est { $validity }. Le pochoir suit les extrémités ouvertes. Vérifiez leur position dans l’aperçu de découpe.
fab-stencil-validity = L’entrelacs est { $validity }. Vérifiez les espaces aux croisements dans l’aperçu de découpe.
studio-tool-options = Options de l'outil

## Offline and updates

ui-update-available = Mise à jour disponible — recharger
ui-update-message = Une nouvelle version de Knotwork Studio est prête. Enregistrez votre travail, puis rechargez pour l'utiliser.
ui-update-aria = Mise à jour de l'application
settings-section-offline = Hors ligne
settings-offline-ready = Prêt hors ligne : Knotwork Studio fonctionne sans connexion réseau sur cet appareil.
settings-offline-pending = Préparation de l'usage hors ligne…
settings-offline-unavailable = L'usage hors ligne n'est pas disponible dans ce navigateur ; gardez cet onglet ouvert ou téléchargez souvent votre travail.

## Settings

settings-intro = Les réglages sont conservés sur cet appareil et ne font partie d'aucun document.
settings-section-language = Langue et nombres
settings-section-display = Affichage
settings-language-draft-note = Cette traduction est une ébauche réalisée avec l'aide d'une machine, en attente de relecture par un locuteur natif. L'anglais fait foi ; les corrections sont bienvenues.
settings-decimal = Séparateur décimal
settings-decimal-follow = Selon la langue
settings-decimal-point = Point (1,234.5)
settings-decimal-comma = Virgule (1 234,5)
settings-units = Unités de longueur
settings-units-mm = Millimètres (mm)
settings-units-in = Pouces (po)
settings-high-contrast = Thème à contraste élevé
    .note = Noir sur blanc avec des contours marqués ; la palette Contraste élevé du style est distincte.
settings-reduced-motion = Réduire les animations
settings-motion-follow = Selon le système
settings-motion-on = Activé
settings-motion-off = Désactivé
settings-dyslexia = Texte adapté à la dyslexie
    .note = Lettres sans empattement simples, espacement plus large, fond crème et texte aligné à gauche.
settings-ui-scale = Taille du texte
settings-reset = Rétablir les valeurs par défaut
settings-example = Exemple : { $sample }

## toolbar

toolbar-aria = Outils
tool-break = Rupture
    .tooltip = Cliquez sur un pivot pour changer sa rupture ; glissez pour peindre (B)
tool-mask = Masque
    .tooltip = Désactivez ou réactivez des cases ; Alt+clic remplit (M)
tool-flood = Remplir
    .tooltip = Remplir le masque d'une zone bordée de ruptures ; Maj ignore les ruptures
tool-select = Sélection
    .tooltip = Cliquez sur un ruban pour sélectionner un brin. Encadrez les pivots, puis appuyez sur H, V ou Suppr (S)
tool-pan = Déplacer la vue
    .touch = Faites glisser le doigt pour déplacer la vue.
    .tooltip = Glissez pour déplacer la vue (P, ou maintenez Espace)
ui-symmetry = Symétrie
sym-mirror-h = Miroir H
    .tooltip = Miroir gauche ↔ droite (Maj+H)
sym-mirror-v = Miroir V
    .tooltip = Miroir haut ↔ bas (Maj+V)
sym-rot2 = Rot 2
    .tooltip = Demi-tour autour du centre
sym-rot4 = Rot 4
    .tooltip = Quart de tour autour du centre
    .disabled = Rot 4 nécessite une grille carrée
ui-view = Vue
ui-view-finished = Fini
ui-view-skeleton = Squelette
ui-view-construction-sheet = Feuille de construction
ui-view-xray = Rayons X
ui-zoom-in = Zoom avant
ui-zoom-out = Zoom arrière
ui-zoom-fit = Ajuster
ui-zoom-100 = 100 %
ui-undo = Annuler
ui-redo = Rétablir
ui-global-flip = Tout inverser
    .tooltip = Inverser dessus/dessous à chaque croisement (F)
ui-rulers = Règles
ui-what-if = Aperçu « et si »

## design panel

panel-design = Dessin
ui-grid = Grille
ui-cols = Colonnes
ui-rows = Lignes
ui-anchor = Ancrage
anchor-top-left = En haut à gauche
anchor-top = En haut
anchor-top-right = En haut à droite
anchor-left = À gauche
anchor-centre = Centre
anchor-right = À droite
anchor-bottom-left = En bas à gauche
anchor-bottom = En bas
anchor-bottom-right = En bas à droite
ui-resize = Redimensionner
ui-resize-note = Les grilles de plus de 60 cases de côté sont plus lentes à modifier.
ui-border = Bord
ui-border-closed = Fermé
ui-border-open = Ouvert
side-n = Haut
side-e = Droite
side-s = Bas
side-w = Gauche
ui-join = Joindre les brins
    .tooltip = Ajouter des ruptures jusqu'à réunir les brins en aussi peu que possible
join-minimal = Le moins de ruptures
join-symmetric = Garder la symétrie
ui-clear-breaks = Effacer les ruptures
ui-clear-masks = Effacer les masques
panel-history = Historique
panel-explain = Explications
panel-style = Style
history-start = Document ouvert

## Break names

brk-none = pas de rupture
brk-horizontal = Rupture horizontale
brk-vertical = Rupture verticale

## status bar

status-aria = État
status-strands =
    { $n ->
        [one] { $n } brin
       *[other] { $n } brins
    }
status-crossings-regions = { $c } { $c ->
        [one] croisement
       *[other] croisements
    } · { $r } { $r ->
        [one] région
       *[other] régions
    }
status-pivot = Pivot ligne { $row }, col. { $col }
status-pivot-break = Pivot ligne { $row }, col. { $col } · { $brk }
status-cell = Case ligne { $row }, col. { $col }
status-whatif = Prochaine modification : { $strands }
status-progress = { $stage } { $pct } %
stage-weaving = Tissage
stage-laying-out = Mise en place
stage-listing = Dessin
validity-alternating = Alterné
validity-non-alternating = Non alterné
validity-open = Ouvert
validity-non-alternating-open = Non alterné, ouvert
validity-aria = Validité : { $validity }. Activez pour une explication.
symmetry-flip-offer = Le miroir a retourné le tissage — appliquer Tout inverser ?
ui-flip = Inverser
ui-not-now = Pas maintenant
err-derive = Impossible de construire le nœud : { $msg }
hint-view-fallback = { $view } n'est pas disponible pour ce dessin ; affichage de Fini.
hint-palette-exhausted = Brins : { $strands }, couleurs : { $colours } — les couleurs se répètent

## history labels

history-set-break = { $break ->
        [none] Pas de rupture
        [horizontal] Rupture horizontale
       *[vertical] Rupture verticale
    } ligne { $row }, colonne { $col }
history-paint-breaks =
    { $n ->
        [one] { $n } rupture peinte
       *[other] { $n } ruptures peintes
    }
history-symmetric =
    { $n ->
        [one] { $n } pivot écrit par { $op }
       *[other] { $n } pivots écrits par { $op }
    }
history-set-breaks =
    { $n ->
        [one] { $n } rupture posée
       *[other] { $n } ruptures posées
    }
history-mask =
    { $n ->
        [one] { $n } case masquée
       *[other] { $n } cases masquées
    }
history-unmask =
    { $n ->
        [one] { $n } case démasquée
       *[other] { $n } cases démasquées
    }
history-flood = Remplissage : { $count } cases { $masked ->
        [true] masquées
       *[false] démasquées
    }
history-resize = Grille redimensionnée en { $cols } × { $rows }
history-border = Bord { $border }
history-global-flip-on = Tout inverser activé
history-global-flip-off = Tout inverser désactivé
history-join = Joindre les brins : { $before } → { $after }
history-clear-breaks = Effacer les ruptures
history-clear-masks = Effacer les masques

about-title = À propos
about-version = Knotwork Studio { $version }.
about-code-licence = Le code est un logiciel libre sous licence MIT ou licence Apache 2.0, au choix. Les modèles et leçons fournis sont CC0 ; vos dessins, pochoirs et fiches vous appartiennent.
about-typeface-title = Police fournie
about-typeface = Les PDF de fiches composent leur texte en { $family }, incorporée sous la SIL Open Font License 1.1. Les documents produits avec elle sont libres.
about-typeface-source = Source { $source } ; SHA-256 { $sha256 }.
about-typeface-licence = Afficher la licence de la police
