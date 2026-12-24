# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — panneau Style, choix de la vue, boîtes Exporter et Imprimer (fr).
# Termes selon locales/fr/GLOSSARY.md.

## quantity input

qty-err-empty = Saisissez une valeur.
qty-err-number = « { $input } » n'est pas un nombre.
qty-err-unit-required = Ajoutez une unité : mm ou po.
qty-err-unknown-unit = Unité inconnue « { $unit } ».
qty-err-unit-not-allowed = { $unit } n'est pas proposé ici.
qty-err-positive = Doit être supérieur à 0.
qty-kept = La dernière valeur valide est conservée.
qty-unit-of = Unité de { $field }
unit-mm = mm
unit-cm = cm
unit-in = po
unit-cell = case
unit-edge = arête
unit-width = ×largeur
unit-stitch = point
# Suffixes écrits après un nombre (l'analyseur lit ceux de toutes les langues).
unit-sfx-mm = mm
unit-sfx-cm = cm
unit-sfx-in = po
unit-sfx-cell = case
unit-sfx-width = ×l
unit-sfx-stitch = pt

## Style panel

style-width = Largeur
style-gap = Écart
style-cell = Taille de case
style-family = Famille de courbes
family-auto = Auto (Bézier tangent)
family-tangent-bezier = Bézier tangent
family-arc-line = Arc et droite
family-biarc = Arcs (biarc)
style-meta-offset = Décalage du retour
style-meta-offset-auto = Auto
style-meta-offset-hint = Distance du point de retour au centre du Mur, en fraction de l'arête : plus petit, le retour pénètre plus loin dans la Rupture et les lobes grandissent ; plus grand, il est plus plat. Auto : ¼ en Bézier tangent, 0,29 en Arcs.
style-slide = Glissement des croisements
style-slide-hint = Où chaque croisement se place sur l'arête de sa case, en fraction de l'arête depuis le Point d'angle de parité paire : ½ est le Pivot. Sous ½ les trous autour de ces Points rétrécissent et les lobes grandissent — la proportion d'un nœud de Salomon sculpté ; au-dessus de ½, l'inverse. Prévu pour les motifs sur petites Grilles ; sur un graphe libre, il glisse les croisements le long de leurs arêtes.
style-space-between-runs = { $value } case entre tronçons parallèles
style-space-between-runs-none = Les tronçons parallèles se touchent.
style-cusp = Rebroussement
cusp-pointed = Pointu
cusp-round = Arrondi
cusp-ogee = Accolade
cusp-polygonal = Polygonal
style-cusp-radius = Rayon du rebroussement
style-cusp-segments = Segments
style-colouring = Coloration
colouring-single = Unie
colouring-per-strand = Par brin
colouring-per-braid = Par tresse
colouring-region = Régions
colouring-custom = Personnalisée (du fichier)
style-colour = Couleur
style-region-colours = Couleurs des régions
style-palette = Palette
palette-okabe-ito = Okabe–Ito
palette-tol-bright = Tol Bright
palette-high-contrast = Contraste élevé
palette-greys = Gris
palette-custom = Personnalisée
style-custom-palette = Couleurs personnalisées
    .hint = #rrggbb séparées par des espaces ou des virgules
    .error = Pas une liste de couleurs #rrggbb : { $input }
style-stroke = Type de trait
stroke-ribbon = Ruban avec contour
stroke-double-line = Double trait
stroke-stacked = Superposé
stroke-centreline = Ligne médiane
style-outline = Contour
style-outline-width = Épaisseur du contour
style-outline-colour = Couleur du contour
style-line-width = Épaisseur du trait (mm)
style-background = Fond
style-transparent = Transparent
style-preset = Préréglage
style-preset-load = Charger
style-preset-save = Enregistrer sous…
style-preset-open = Ouvrir un fichier…
style-preset-reset = Réinitialiser
style-preset-name = Nom
style-preset-saved = Préréglage enregistré sous { $name }
style-preset-bad = Pas un préréglage de style : { $msg }
style-preset-choose = Choisir un préréglage…
hint-low-contrast = Une couleur de brin a un contraste de { $ratio }:1 sur ce fond — moins de 3:1.
hint-mode-forced = Dessin exact : { $reason }
hint-no-region-geometry = La coloration par régions demande la géométrie des régions ; les brins sont dessinés unis.
hint-orphan-override = Une couleur personnalisée ne correspond à aucun brin.
hint-transparent-true = Un fond transparent impose le dessin exact.
hint-gap-overlap = Demi-largeur + écart + contour = { $sum } case, plus que { $limit } case (la moitié de la distance entre croisements) : les écarts de passage dessous coupent les retours du croisement suivant. Réduisez l'écart ou le contour pour que les deux restent ensemble sous { $room } case.
hint-wall-overlap = Les rubans se chevauchent là où deux brins passent un mur ({ $spacing } case d'écart). Montez le décalage du retour au-dessus de { $offset } ou réduisez la largeur.
history-style-width = Largeur { $value }
history-style-gap = Écart { $value }
history-style-cell = Taille de case { $value }
history-style-family = Famille de courbes { $value }
history-style-meta-offset = Décalage du retour { $value }
history-style-slide = Glissement des croisements { $value }
history-style-cusp = Rebroussement { $value }
history-style-cusp-radius = Rayon du rebroussement { $value }
history-style-cusp-segments = Segments du rebroussement { $value }
history-style-colouring = Coloration { $value }
history-style-colours = Couleurs
history-style-palette = Palette { $value }
history-style-custom-palette =
    { $n ->
        [one] Palette personnalisée ({ $n } couleur)
       *[other] Palette personnalisée ({ $n } couleurs)
    }
history-style-stroke = Type de trait { $value }
history-style-outline = Contour
history-style-outline-width = Épaisseur du contour { $value }
history-style-line-width = Épaisseur du trait { $value }
history-style-background = Fond
history-style-construction = Réglages de la feuille de construction
history-style-preset = Préréglage de style { $name }
history-style-reset = Style réinitialisé

## View switcher

view-options = Options de la vue
view-forces-true = Toujours en dessin exact : les écarts sous les croisements sont une vraie géométrie.
view-true-badge = Exact
view-mode-painted = Dessin : peint
view-mode-true = Dessin : exact
view-keys = Lorsque le canevas a le focus, les touches 1 à 4 changent de vue.
skeleton-break = Interrompre aux écarts
skeleton-width = Épaisseur du trait (mm)
xray-hidden = Passages cachés
xray-dashed = Tirets
xray-translucent = Translucide
xray-opacity = Opacité (%)
construction-dots = Points
construction-breaks = Marques de rupture
construction-bands = Rubans
construction-cell-lines = Lignes des cases
construction-grey = Gris (%K)
construction-note = Les réglages de construction font partie du style (annulables).

## Export dialog

export-purpose = Usage
purpose-screen = Écran
purpose-print = Impression
export-format = Format
format-svg = SVG
format-png = PNG
format-pdf = PDF via Imprimer…
pdf-size-title = Choisir la taille du motif à imprimer
pdf-screen = Motif actuel : { $size }
pdf-saved = Taille d’impression enregistrée : { $size }
pdf-use-screen = Utiliser la taille actuelle du motif
pdf-use-print = Conserver la taille d’impression
output-analysis = Ouvrir l’analyse
export-size = Taille
size-as-designed = Telle que dessinée
size-longest = Plus grand côté
size-by = Mesurer selon
size-grid = Grille de construction
size-artwork = Motif fini
size-ribbon = Motif fini · bords des rubans
size-frame = Cadre compris
size-grid-longest = Grille · plus grand côté
size-artwork-longest = Motif · plus grand côté
size-unreachable = Le motif ne tient pas. Augmentez la longueur ou réduisez la marge.
proof-last-valid = Aperçu précédent. Corrigez les champs signalés pour vérifier les nouvelles dimensions.
proof-invalid = Vérifiez les réglages signalés
proof-retained = Le document conserve les réglages d’impression à la fermeture de cette fenêtre.
hint-break-touch = Touchez un point pivot pour changer la rupture. Faites glisser pour peindre.
size-cell = Taille de case
export-size-value = Longueur
export-size-note = Les tailles physiques demandent une unité : 89 mm, 3,5 po.
export-dimensions = { $w } × { $h } { $unit }
export-dpi = Résolution (PPP)
export-dpi-error = Saisissez une résolution de 36 à 1200 PPP.
export-px = { $w } × { $h } px
export-background = Fond
bg-style = Selon le style
bg-transparent = Transparent
bg-colour = Couleur
export-view = Vue
export-embed = Intégrer le document (le fichier se rouvre dans Knotwork Studio)
export-underlay = Inclure le calque de fond (l'image de référence sous le nœud)
export-underlay-svg-only = Le calque de fond ne peut être inclus que dans les exports SVG.
export-filename = Nom du fichier
export-copy-svg = Copier le SVG
export-copy-svg-text = Copier le code SVG
export-copy-png = Copier le PNG
export-do = Exporter
export-cancel = Annuler
export-open-print = Ouvrir Imprimer…
export-busy = Export en cours…
art-out = Autres sorties
art-out-do = Enregistrer cette sortie
art-out-psd = PSD en calques (Procreate, Photoshop)
art-out-layers-zip = Calques en PNG (zip)
art-out-wall = Aperçu : mur peint
art-out-stitched = Aperçu : point de croix
art-out-engraved-wood = Aperçu : bois sculpté
art-out-engraved-metal = Aperçu : métal gravé
art-out-gif = Animation : GIF (croisement par croisement)
art-out-apng = Animation : APNG (brin par brin)
art-out-thermal-300 = Pochoir thermique, 300 dpi (en miroir)
art-out-thermal-203 = Pochoir thermique, 203 dpi (en miroir)
export-saved = Enregistré dans { $name }
export-downloaded = { $name } téléchargé
export-copied = Copié dans le presse-papiers
export-failed = Échec de l'export : { $msg }
export-preview = Aperçu

## Print dialog

print-sheet = Feuille
sheet-design = Dessin
sheet-transfer = Feuille de transfert
sheet-dot-grid = Grille de points
print-paper = Papier
paper-a5 = A5
paper-a4 = A4
paper-a3 = A3
paper-letter = Letter
paper-legal = Legal
paper-tabloid = Tabloïd
paper-custom = Personnalisé
print-custom-size = Format personnalisé
print-custom-w = Largeur du papier
print-custom-h = Hauteur du papier
print-transfer-preset = Préréglage feuille de transfert
    .tooltip = Bords de ruban à 0,35 mm avec repères d'arrêt, pour décalquer ou transférer au fer
print-dot-grid-note = Points primaires aux coins des cases, points secondaires au centre des cases, et une barre de 10 mm pour contrôler l'impression.
print-unsupported = impression indisponible ici ; utilisez Télécharger le PDF
print-orientation = Orientation
orientation-portrait = Portrait
orientation-landscape = Paysage
print-margin = Marge
print-mm-min = Saisissez une longueur d'au moins { $min } mm.
print-invalid-fields = Corrigez les champs d'Impression mis en évidence avant de continuer.
print-scale = Échelle
print-scale-locked = 100 % (taille réelle)
print-scale-note = Knotwork Studio ne redimensionne jamais une impression ; choisissez plutôt un format de papier ou la mosaïque.
print-tiling = Répartir sur plusieurs pages
print-overlap = Recouvrement
print-crop-marks = Traits de coupe
print-registration = Repères de calage
print-scale-bar = Barre d'échelle ({ $length } mm)
print-mirror = Miroir (transfert au fer)
print-view = Vue
print-construction = Lignes de construction
construction-grey-15 = Gris K 15 %
construction-grey-25 = Gris K 25 %
construction-npb = Bleu non photographique
print-transfer-lines = Lignes
transfer-edges = Bords seulement
transfer-centreline = Ligne médiane seulement
transfer-both = Bords et ligne médiane
print-line-weight = Épaisseur de trait
print-ticks = Repères d'arrêt
print-caption = Légende des comptes
print-pitch = Pas des points
print-grid-size = Grille de { $cols } × { $rows } cases
print-pages =
    { $n ->
        [one] { $n } page
       *[other] { $n } pages
    }
print-tiles = { $cols } × { $rows } pages
print-page-map = plus un plan des pages
print-page-map-heading = Plan des pages
print-fits = Tient sur une page
print-drawn = Dessin { $w } × { $h } { $unit }
print-at-100 = Imprimez à 100 % / taille réelle — pas « ajuster à la page ». La barre sur la page doit mesurer { $length } mm.
    .pdf = Imprimer à 100 % / taille réelle - pas ajuster à la page
print-do = Imprimer
print-download = Télécharger le PDF
print-busy = Création du PDF…
print-sent = Envoyé à la boîte d'impression.
print-opened-viewer = Le PDF s'est ouvert dans une visionneuse ; imprimez-le depuis celle-ci à 100 %.
print-inline-note = Ce navigateur ouvre le PDF dans un nouvel onglet ; imprimez-le depuis celui-ci à 100 %.
print-issues = Problèmes
print-no-issues = ✓ Aucun problème
print-summary-errors = ● { $errors ->
        [one] { $errors } erreur
       *[other] { $errors } erreurs
    } · { $warnings ->
        [one] { $warnings } avertissement
       *[other] { $warnings } avertissements
    }
print-failed = Impossible de créer le PDF : { $msg }
print-preview = Première page
fab-c05-page-fit = Le dessin ({ $w } × { $h }) ne tient pas sur la page ({ $avail_w } × { $avail_h }).
fab-c05-paper-too-small = Le papier est trop petit pour des tuiles avec ce recouvrement.
fab-c05-too-many-pages = Cela imprimerait plus de 1000 pages.
fab-c05-many-pages = Cela imprime plus de 100 pages ; un papier plus grand est conseillé.
fab-s12-validity = Le nœud est { $validity } ; il s'imprime tel que dessiné.
fab-t01-fill = { $count } tracés pleins sur une feuille de transfert.
fab-t01-line-weight = Une épaisseur de trait n'est pas 0,25, 0,35 ou 0,5 mm.
fab-fix-enable-tiling = Activer la mosaïque
fab-fix-choose-paper = Choisir un papier plus grand ({ $paper })
fab-fix-rotate-to-fit = Pivoter
fab-note-mirrored = En miroir pour un transfert au fer.
fab-note-tiled = Réparti sur plusieurs pages avec recouvrement.
fab-note-forced = Exporté malgré les erreurs.
fab-c05-thermal-width = Le dessin mesure { $w } en travers du papier ; la largeur imprimable de { $media } est { $avail_w }.
fab-t01-thermal-thin = Des traits de { $line } risquent de ne pas se transférer depuis le papier thermique à { $dpi } dpi (au moins { $min }).
fab-note-thermal-rotated = Tourné de 90° pour suivre le sens du papier.
fab-note-thermal-split = Découpé en morceaux qui se recouvrent ; alignez les repères de calage.
fab-note-thermal-dpi = Imprimez à 100 % sur l'imprimante thermique, à la résolution du PNG.
worksheet-grid-too-large = La grille ne tient pas à ce pas : au plus { $max_cols } × { $max_rows } cases.
dotgrid-name = Nom
dotgrid-date = Date
dotgrid-check-bar = 10 mm - mesurez pour vérifier que l'impression est en taille réelle
label-scale-bar = {"{"}n{"}"} mm
