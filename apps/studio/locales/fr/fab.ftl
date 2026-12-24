# DRAFT — machine-assisted, awaiting native review
# Boîte Exporter (fabrication), messages fab-*, assistants, guides et mesure.

## Purposes
purpose-transfer = Feuille de transfert
purpose-cut-stencil = Pochoir découpé
purpose-laser = Laser
purpose-plotter = Traceur
purpose-cnc = CNC
purpose-solid = Solide (3D)
purpose-chart = Diagramme (textile)
export-purpose-later = { $purpose } (plus tard)

## Profile, Material, Tool
export-profile = Profil
export-material = Matériau
export-tool = Outil
export-tool-none = Aucun outil
export-gate-never-laser = jamais au laser (PVC)
export-gate-laser-only = laser uniquement
export-gate-thickness = { $t } mm d'épaisseur, la machine accepte { $max } mm
confidence-verified = Vérifié
confidence-supported = Étayé
confidence-convention = Usuel
confidence-unverified = Non vérifié
export-tested-by = testé par { $who } le { $date }
export-untested = pas testé par vous
export-min-bridge = pont minimal { $mm }
format-dxf = DXF

## Cut stencil settings
export-frame-margin = Marge du cadre
export-frame-margin-note = Au moins 10 mm ; 15 mm par défaut.
export-tracing-tool = Tracé avec
tracing-pencil05 = Crayon 0,5 mm
tracing-pencil07 = Crayon 0,7 mm
tracing-fineliner04 = Feutre fin 0,4 mm
tracing-paint = Pinceau, rouleau ou bombe
export-pencil-offset = Décalage crayon
export-calibrate = Étalonner…
export-tear-test = Test de déchirure…
export-registration = Calage
registration-crosshair = Fentes en croix
registration-tick = Trous pour repères au crayon
registration-none = Aucun
export-registration-pair = Repères sans répétition
export-repeat = Longueur de répétition
export-flip-set = Jeu retourné
export-two-layer = Jeu à deux couches (dessus et dessous)
export-mat-tiling = Répartir sur le tapis
export-stencil-edits =
    { $n ->
        [one] { $n } modification du pochoir par une correction
       *[other] { $n } modifications du pochoir par des corrections
    }
export-stencil-edits-clear = Annuler les modifications

## Laser and plotter settings
export-kerf-mode = Saignée
kerf-profile-default = Selon le profil ({ $mode })
kerf-baked = Intégrée à la géométrie
kerf-cam = Laissée au logiciel de découpe
kerf-none = Aucune
export-kerf = Largeur de saignée
export-kerf-effective = Utilisé : { $mode }, { $mm }
export-layers = Calques
export-score = Rainurer
score-centrelines = Lignes médianes
score-edges = Bords des rubans
score-none = Rien
export-score-under-gaps = Interrompre le rainurage aux croisements dessous
export-engrave-regions = Graver les régions
export-engrave-parity = Quelles régions
parity-both = Toutes
parity-a = Damier A
parity-b = Damier B
export-engrave-ribbons = Graver les rubans
export-laser-stencil = Pochoir découpé de part en part (contrôle du cadre et des îlots)
export-plotter-mode = Fonctionnement du traceur
plotter-cut = Couteau (contours des rubans)
plotter-draw = Stylo (lignes médianes)
export-order = Ordre des tracés
order-strand = Par brin
order-layer = Tel que dessiné
order-inner-first = Intérieur d'abord
export-under-gap = Écart dessous
export-under-gap-none = aucun
export-pen-width = Largeur du stylo

## Preview and validation
export-preview-stencil = Aperçu — vue Aperçu du pochoir
export-preview-layers = Aperçu — calques de découpe, rainurage et gravure
size-width-conflict = Un ruban de { $width } mm est trop large pour une cellule de { $cell } mm. Agrandissez la sortie ou réduisez la largeur dans Style.
hint-break-grid = Cliquez sur un point pour dévier le tracé ou utilisez les flèches et Entrée.
style-preset-manage = Gérer les préréglages et réinitialiser le style
proof-previous = Aperçu précédent. Les réglages actuels ne sont pas encore validés.
proof-failed = Sortie indisponible. Vérifiez la taille et la géométrie.
proof-reset-size = Rétablir la taille du dessin
proof-try-scale = Aperçu de la sortie · Échelle × { $factor }
proof-try-gap = Aperçu du document · Tous les écarts à { $gap }
proof-occurrences = { $n } emplacements
proof-narrow-bridges = { $n } ponts sont trop étroits
proof-all-locations = Afficher tous les emplacements
proof-hide-locations = Masquer les emplacements
proof-locate = Localiser
proof-return = Revenir au problème
proof-job-only = Seule la taille de sortie change. Le dessin conserve ses dimensions.
proof-edit-style = Tous les écarts du document changeront, y compris pour les autres sorties. Vérifiez l’épreuve avant de valider.
proof-apply-output = Appliquer la taille de sortie
proof-apply-style = Modifier le document
proof-style-changed = Style du document modifié.
proof-no-improvement = Le nombre d’erreurs ne diminuerait pas. Essayez une autre taille ou un autre matériau.
proof-trial-failed = Impossible de produire une épreuve utilisable. Essayez une taille supérieure ou un autre matériau.
export-paths =
    { $n ->
        [one] { $n } tracé
       *[other] { $n } tracés
    }
export-islands =
    { $n ->
        [one] { $n } îlot
       *[other] { $n } îlots
    }
proof-try-margin = Aperçu avec une marge de cadre de { $margin }
proof-apply-margin = Appliquer la marge du cadre
proof-margin-frame = Le plus grand côté du cadre garde sa longueur. La taille du motif s’adapte à l’intérieur du cadre.
proof-margin-art = Le motif garde sa taille. Le bord extérieur du cadre se déplace.
proof-fab-boundary = Le motif fini se mesure sur les tracés de cette utilisation, hors cadre. Les tracés de coupe et les trajectoires des outils peuvent dépasser les bords des rubans indiqués dans l’analyse.
export-narrowest-bridge = pont le plus étroit { $mm }
export-validation = Validation
export-validating-layout = Mise en place…
export-validating-checks = Vérification…
export-validating-preview = Dessin de l'aperçu…
export-no-knot = Le dessin ne peut pas être tissé.
export-errors = Erreurs
export-warnings = Avertissements
export-notes = Remarques
export-show-location = Montrer où
export-measured = mesuré { $measured }
export-measured-limit = { $measured }, limite { $limit }
export-loc-point = à { $x } × { $y } mm
export-loc-island = Îlot { $id } à { $x } × { $y } mm
export-loc-bridge = Pont au croisement { $id } ({ $x } × { $y } mm)
export-loc-crossing = Croisement { $id }
export-loc-strand = Brin { $id }
export-loc-path = { $layer } tracé { $id }
export-loc-layer = calque { $layer }
export-loc-page = page { $page }
export-blocked = { $errors ->
        [one] { $errors } erreur bloque l'export.
       *[other] { $errors } erreurs bloquent l'export.
    }
export-force = Forcer
export-force-title = Exporter malgré ces erreurs ?
export-force-note = Le fichier indique que l'export a été forcé. La machine peut produire des pièces qui tombent ou se déchirent.
export-force-confirm = Autoriser l'exportation avec ces erreurs
export-do-forced = Exporter quand même
export-saved-forced = Exporté malgré les erreurs : { $name }
history-apply-fix = Correction : { $fix }

## Words used in report messages
fab-word-window = fenêtre
fab-word-gap = Écart
fab-word-cut = Découpe
fab-word-score = Rainurage
fab-word-engrave = Gravure
fab-word-registration = Calage

## knotwork-fab report messages
fab-c01-island = Une pièce de { $area } tomberait (un îlot).
fab-c01-not-computed = Les îlots n'ont pas été calculés pour cette mise en page.
fab-c02-bridge = Le pont { $width } est plus étroit que { $required }.
fab-bridge-below = Avant arrondi, la largeur du pont est juste en dessous du minimum de { $required }.
fab-feature-below = Avant arrondi, la mesure de « { $feature } » est juste en dessous du minimum de { $min }.
fab-c02-not-measured = Les ponts n'ont pas été mesurés pour cette mise en page.
fab-c03-feature = Le détail { $feature } mesure { $width }, sous le minimum de { $min }.
fab-c04-small-part = Une pièce libre est plus petite que { $min }.
fab-c05-bed-fit = Le dessin ({ $w } × { $h }) ne tient pas sur { $bed } ({ $bed_w } × { $bed_h }).
fab-c05-job-size = Le travail ({ $w } × { $h }) est plus grand que { $bed } ({ $bed_w } × { $bed_h }).
fab-c06-open =
    { $count ->
        [one] { $count } tracé de découpe est ouvert.
       *[other] { $count } tracés de découpe sont ouverts.
    }
fab-c07-duplicate = Deux segments de découpe se superposent (une double découpe).
fab-c08-forbidden = Le fichier contient un élément que ce profil refuse ({ $construct }).
fab-c08-stroke-as-geometry = Des traits seraient découpés comme des contours ({ $construct }).
fab-c09-paths = { $count } tracés dépassent le budget de { $max } de ce profil.
fab-c09-nodes = { $count } nœuds dépassent le budget de { $max } de ce profil.
fab-c10-empty = Il n'y a rien à découper.
fab-c10-format-not-accepted = Ce profil n'accepte pas les fichiers { $format }.
fab-c10-implausible-size = Une taille de { $size } semble invraisemblable ; vérifiez les unités.
fab-c10-unit-decl = Le fichier { $format } ne peut pas déclarer ses unités pour ce profil.
fab-c11-colour-clash = Deux calques partagent la couleur du calque { $layer }.
fab-c11-layer-missing = Le profil n'a pas de couleur pour le calque { $layer }.
fab-c12-negative = Le décalage crayon est négatif.
fab-c12-offset-refused = Un décalage crayon de { $offset } fermerait une fenêtre ; au plus { $max } fonctionne.
fab-c12-offset-too-large = Un décalage crayon de { $offset } dépasse la moitié du plus petit écart ({ $gap }).
fab-c12-offset-with-paint = Un décalage crayon de { $offset } est réglé pour de la peinture ; la peinture n'en a pas besoin.
fab-s03-bridge-length = Un pont long de { $length } dépasse { $max }.
fab-s05-small-piece =
    { $count ->
        [one] { $count } chute est plus petite que { $min } (lame de couteau).
       *[other] { $count } chutes sont plus petites que { $min } (lame de couteau).
    }
fab-s06-never-laser = { $material } ne doit jamais passer au laser ({ $profile }).
fab-s06-laser-only = { $material } se découpe uniquement au laser, pas avec { $profile }.
fab-s06-thickness = { $material } est plus épais que ce que { $profile } peut découper.
fab-s06-clearance = { $material } est plus épais que le passage des rouleaux de { $profile }.
fab-s06-blade-exposure = { $material } est plus épais que la sortie de lame de { $profile }.
fab-s06-width = Le pochoir est plus large que ce que { $profile } accepte pour { $material }.
fab-s06-untested-material = { $material } n'a pas encore subi de test de déchirure.
fab-s07-no-frame = Le pochoir n'a pas de cadre.
fab-s07-margin = La marge du cadre est inférieure à 10 mm.
fab-s07-margin-setting = Le réglage de marge du cadre est inférieur à 10 mm.
fab-s07-marks =
    { $count ->
        [one] { $count } repère de calage n'est pas dans la marge du cadre.
       *[other] { $count } repères de calage ne sont pas dans la marge du cadre.
    }
fab-s09-scale-to-legal = Agrandir le dessin de × { $s } rend chaque pont et chaque détail conformes.
fab-n01-depth = Une fraise en V de { $bit }° creuse à { $depth } pour un ruban de { $width }.
fab-n01-depth-stock = La profondeur de coupe de { $depth } laisse moins de 1 mm de la planche de { $stock }.
fab-n01-inlay = Marqueterie : poche de { $pocket } de profondeur, profondeur de départ de la pièce { $start }, jeu de colle { $gap } (ruban de la pièce { $plug_width }) ; reportez ces valeurs dans le parcours de marqueterie en V.
fab-n01-pocket-stock = La poche de marqueterie de { $depth } de profondeur laisse moins de 1 mm de la planche de { $stock }.
fab-n01-layers = Impossible de créer les calques CNC : { $error }
fab-k01-width = La largeur de ruban { $width } est plus étroite que ce que permet { $tool } ({ $min }).
fab-k01-gap = L'écart { $gap } est plus étroit que ce dont { $tool } a besoin ({ $min }).
fab-k01-radius = Une courbe intérieure de rayon { $radius } est plus serrée que ce que suit { $tool } ({ $min }).
fab-c13-build = Impossible de construire le solide : { $error }
fab-c13-manifold = Le maillage n'est pas un solide fermé : arêtes ouvertes { $edges }, retournées { $inconsistent }, sommets pincés { $vertices }, triangles dégénérés { $degenerate }.
fab-c13-shells = Le solide se divise en { $shells } morceaux.
fab-c13-ring-id = Le diamètre intérieur n'est pas celui de la taille de bague ({ $id }).
fab-c13-ring-stretch = Le dessin est étiré de { $pct } % pour faire le tour de la bague ({ $design } pour { $circumference }) ; dimensionnez-le avec la bague.
fab-c13-seam = La source n'est pas enroulée : ses bords se rencontrent à la jointure de la bague.
fab-c13-wall = La section est plus fine que la paroi minimale du matériau ({ $min }).
fab-c13-wire = Le brin est plus fin que l'épaisseur minimale d'une tige dans ce matériau ({ $min }).
fab-c13-mesh = Triangles : { $triangles }, { $volume }, section { $section } { $width } × { $thickness }, hauteur de tissage { $weave_height }.
fab-c13-weight = Environ { $grams } dans ce matériau.
fab-c13-overhang = { $pct } % de la surface est en surplomb de plus de 45° dans cette position ; des supports sont nécessaires.
fab-c03-clearance = Une ouverture entre les brins est plus étroite que le jeu du matériau ({ $min }).
fab-c03-detail = La hauteur de tissage est inférieure au plus petit détail du matériau ({ $min }).
fab-m01-triangles = Le maillage compte plus de { $max } triangles.

## Fixes
fab-fix-scale-to-legal = Mettre à l'échelle × { $s } en { $w } × { $h }
fab-fix-widen-gap = Élargir l'écart à { $gap }
fab-fix-widen-gap-all = Élargir chaque écart à { $gap }
fab-fix-add-bridge = Ajouter un pont ({ $width })
fab-fix-merge-island = Supprimer l'îlot
fab-fix-simplify = Simplifier à { $tol }
fab-fix-split-pages = Répartir sur le tapis
fab-fix-auto-close = Fermer les tracés à { $tol } près
fab-fix-remove-construct = Le supprimer
fab-fix-remove-duplicate = Supprimer la double découpe
fab-fix-switch-profile = Utiliser { $profile }
fab-fix-switch-material = Utiliser { $material }
fab-fix-set-pencil-offset = Régler le décalage crayon à { $offset }
fab-fix-set-frame-margin = Régler la marge du cadre à { $margin }
fab-fix-reduce-depth = Utiliser une fraise en V de { $bit }°
fab-fix-thicken-strand = Épaissir le brin à { $to }
fab-fix-island-gone = Cet îlot n'existe plus ; nouvelle validation.
fab-fix-needs-caller = Cette correction demande un choix de votre part (profil, matériau ou position).
fab-fix-not-applicable = Cette correction ne s'applique pas ici.

## Export notes
fab-note-72dpi = Silhouette Studio ne conserve la taille qu'à 72 dpi ; vérifiez la taille après l'import.
fab-note-bureau-test-cut = Les ateliers facturent les découpes ratées ; commandez d'abord un petit essai.
fab-note-dxf-size = Silhouette Studio ignore les unités DXF ; vérifiez après l'import qu'une unité = 1 mm.
fab-note-easel-dxf = Easel exige des tracés DXF joints ; ils sont joints.
fab-note-glowforge-score = Glowforge découpe chaque trait ; réglez le calque bleu sur Score.
fab-note-missing-glyph = Le glyphe zoomorphe { $glyph } n'est pas installé ; ses extrémités sont dessinées en pointe.
fab-note-kerf-baked = La saignée est intégrée aux contours.
fab-note-kerf-cam = Réglez le décalage de saignée à { $kerf } dans le logiciel de découpe.
fab-note-knife-tape = Scotchez les quatre côtés sur le tapis ; 11 pouces de large au plus.
fab-note-mat-tiled =
    { $sections ->
        [one] { $sections } section de tapis, alignée par les repères de calage.
       *[other] { $sections } sections de tapis, alignées par les repères de calage.
    }
fab-note-one-sheet = Découpez une seule feuille de film à la fois.
fab-note-tabs = Knotwork Studio n'ajoute pas d'attaches ; les ponts tiennent les pièces.
fab-note-tool-case-leather = Humidifiez le cuir avant de l'outiller.
fab-note-tool-oak-gap = Dans le chêne, gardez un écart d'au moins 3,5 mm.
fab-note-two-layer = Deux pochoirs : dessus et dessous partagent les repères de calage.
fab-note-weed-negatives = Écheniller les fenêtres découpées avant de soulever le pochoir.
fab-note-xtool-unverified = xTool utilise la palette de LightBurn ; pas encore testé sur machine.
fab-note-casting-shrink = Le métal coulé rétrécit d'environ 3 % après polissage ; la fonderie respecte la taille de bague.
fab-note-stl-units = Le STL n'a pas d'unités : les nombres sont des millimètres.
fab-note-obj-units = L'OBJ n'a pas d'unités : les nombres sont des millimètres (importer à l'échelle 1 dans une scène en millimètres).
fab-note-document-embedded = Le document Knotwork est inclus dans le 3MF.
fab-note-inlay = La pièce (INLAY_M) est en miroir et placée à droite de la poche (INLAY_F).
fab-note-heightmap = Le blanc est le sommet d'un passage dessus, le noir le fond ; l'échelle figure dans le texte PNG "knot:heightmap".

## Material notes
fab-material-note-pet-100 = Le plus facile à découper, le moins durable ; assez léger pour s'envoler au vent.
fab-material-note-pet-190 = Le choix par défaut des traceurs ; un peu moins durable que le 10 mil.
fab-material-note-pet-250 = Le film le plus utilisé en intérieur ; les détails fins passent bien.
fab-material-note-pet-360 = Rouleaux sur surfaces planes uniquement ; pas pour le décor fin.
fab-material-note-petg-laser = Plaque laser d'atelier ; un cadre est obligatoire.
fab-material-note-pp-sheet = Pas de données fabricant ; faites un test de déchirure avant de vous y fier.
fab-material-note-ldpe = Pochoirs de lettres découpés au laser ; pour la bombe.
fab-material-note-lldpe = Matière pour pistolet ; rouleaux et pinceaux déconseillés.
fab-material-note-board = Laser uniquement ; laissez 1 mm de marge.
fab-material-note-vinyl = Usage unique ; jamais au laser (PVC).
fab-material-note-card-diode = Carton pour laser à diode.
fab-material-note-cast-shrink = Le métal coulé rétrécit d'environ 3 % après polissage.

## Calibration wizards
cal-pencil-title = Étalonner le décalage crayon
cal-tear-title = Enregistrer un test de déchirure
cal-base = Étalonnage de { $material } ; le résultat est enregistré comme votre propre matériau.
cal-pencil-step1 = Découpez le carré de test de 20 mm.
cal-download-square = Télécharger le carré de test (SVG)
cal-pencil-step2 = Tracez trois fois la fenêtre avec votre crayon.
cal-pencil-step3 = Mesurez le bord extérieur du graphite et saisissez les mesures en mm.
cal-readings = Mesures (mm)
cal-pencil-result = Décalage crayon { $mm } mm
cal-err-too-few = Saisissez au moins trois mesures.
cal-err-unreadable = Une mesure n'est pas un nombre.
cal-err-spread = Les mesures diffèrent de plus de 0,2 mm ; mesurez à nouveau.
cal-err-no-survivor = Aucun pont n'a tenu ; essayez un matériau plus épais.
cal-tear-help = Découpez l'éprouvette, puis tracez 20 fois, roulez 20 fois et essuyez 5 fois. Décochez chaque pont qui s'est déchiré.
cal-tear-width = Largeur du pont
cal-tear-cell = Le pont de { $w } mm × { $l } mm a tenu
cal-tear-result = Pont minimal { $min }, pont le plus long { $len }
cal-who = Testé par
cal-tool = Outil
cal-save = Enregistrer dans mes matériaux
cal-saved = { $material } enregistré
cal-save-failed = Impossible d'enregistrer les réglages de fabrication : { $msg }
cal-download-preset = Télécharger le fichier du matériau

## Fit wizards
fit-field-open = Ajuster à une zone…
fit-length-open = Ajuster à une longueur…
fit-field-title = Ajuster à une zone
fit-length-title = Ajuster à une longueur
fit-field-width = Largeur de la zone
fit-field-height = Hauteur de la zone
fit-margin = Marge
fit-keep-cell = Garder la taille de case
fit-field-row = { $cols } × { $rows } cases de { $cell } : { $w } × { $h } mm, jeu { $slack }
fit-length-strip = { $border } : le chemin est mis à l'échelle de la longueur utile à la taille de case du style et le nombre de répétitions est fixé.
fit-length-target = Longueur
fit-length-excluded = Exclu (boucle, trous)
fit-length-stretch = Étirement (%)
fit-length-row = { $repeats } répétitions ({ $cells } cases) de { $cell }, étirement { $stretch } % : { $length }
fit-length-spacer = et un intercalaire de { $mm }
fit-intent = Redimensionner la grille peut modifier l’entrelacs et supprimer les ruptures hors grille. Pour changer uniquement la taille, utilisez Imprimer ou Exporter.
fit-positive = { $field } doit dépasser 0 mm.
fit-nonnegative = { $field } doit être d’au moins 0 mm.
fit-invalid-stretch = Saisissez un pourcentage d’étirement en chiffres.
fit-current = Actuel
fit-proposed = Proposition
fit-breaks = Ruptures : { $n }
fit-cell = Case : { $cell }
fit-slack = Jeu : { $slack }
fit-show-all = Afficher les { $count } tailles
fit-none = Rien ne convient ; essayez une zone plus grande ou une marge plus petite.
fit-apply = Appliquer
history-fit-field = Ajusté à une zone : { $cols } × { $rows }
history-fit-length = Ajusté à une longueur : { $repeats } répétitions

## Tool-aware warnings (Style panel)
tool-ok = Le dessin convient à cet outil.

## Guides, dimensions and measure
tool-measure = Mesurer
    .tooltip = Glissez pour mesurer une distance et un angle en mm
guides-title = Guides
guides-dimensions = Cotes
guides-snap = Aimanter aux pivots et aux points
guides-help = Tirez un guide depuis une règle ; ramenez-le sur la règle ou double-cliquez dessus pour le supprimer.
guide-x = Guide vertical à { $pos }
guide-y = Guide horizontal à { $pos }
guide-tooltip = Guide à { $pos } : glissez pour le déplacer, double-cliquez pour le supprimer
guide-remove = Supprimer le guide
guide-axis = Direction du guide
guide-axis-x = Vertical
guide-axis-y = Horizontal
guide-position = Position du guide (mm)
guide-add = Ajouter un guide
guides-clear = Effacer les guides
snap-primary-dot = point primaire
snap-secondary-dot = point secondaire
snap-pivot = pivot
measure-label = { $length } · { $angle }°
measure-readout = Mesure : { $m }
measure-clear = Effacer
a11y-guide-added = Guide ajouté à { $pos }
a11y-guide-removed = Guide supprimé
