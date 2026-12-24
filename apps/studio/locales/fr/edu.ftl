# DRAFT — machine-assisted, awaiting native review
# Packs de motifs, leçons, exercices, corpus historique et fiches. Le
# contenu des packs (titres,
# consignes, questions, indices) vient de i18n/<langue>/*.ftl de chaque pack.
# Les textes pour les élèves tutoient.

## Pattern packs

packs-title = Packs de motifs
packs-import = Importer un pack…
packs-import-note = Choisissez un fichier .knotpack (ou .zip) : un dossier de pack de motifs compressé, avec pack.json à sa racine. Knotwork Studio le vérifie et montre son contenu avant toute installation. Il reste sur cet appareil.
packs-imported = Pack de motifs « { $name } » ajouté.
packs-import-failed = Ce pack est inutilisable : { $msg }
packs-remove = Retirer
packs-bundled = Inclus
packs-counts =
    { $templates ->
        [one] { $templates } modèle
       *[other] { $templates } modèles
    }, { $lessons ->
        [one] { $lessons } leçon
       *[other] { $lessons } leçons
    }, { $exercises ->
        [one] { $exercises } exercice
       *[other] { $exercises } exercices
    }, { $corpus ->
        [one] { $corpus } entrée de corpus
       *[other] { $corpus } entrées de corpus
    }
packs-not-kept = Trop volumineux pour être gardé après la fermeture de Knotwork Studio : importez-le à nouveau la prochaine fois.
packs-page-note = Les packs de motifs sont de simples fichiers. Vous choisissez ce que vous importez et vous exportez un pack vous-même pour le partager ; Knotwork Studio n’a pas de galerie en ligne et n’envoie rien nulle part.
packs-source-imported = Importé
packs-no-licence = aucune licence
packs-presets =
    { $n ->
        [one] { $n } préréglage
       *[other] { $n } préréglages
    }
packs-shadows =
    { $n ->
        [one] Remplace un élément chargé avant lui : { $ids }
       *[other] Remplace { $n } éléments chargés avant lui : { $ids }
    }
packs-integrity-verified = Scellé : les fichiers sont intacts.
packs-integrity-unsealed = Non scellé (compressé à la main).
packs-integrity-mismatch = Les fichiers ont changé depuis la création du pack.
packs-enabled = Utiliser ce pack
packs-export = Exporter le .knotpack…
packs-exported = Pack { $name } exporté.
packs-preview-label = Vérification du pack
packs-preview-title = Vérifier « { $name } » avant l’installation
packs-preview-meta = { $id } { $version } · Licence : { $licence }
packs-preview-replaces = Remplace la version installée { $version }.
packs-preview-ok = Aucun problème trouvé.
packs-preview-errors =
    { $n ->
        [one] Une erreur : ce pack ne peut pas être installé.
       *[other] { $n } erreurs : ce pack ne peut pas être installé.
    }
packs-preview-warnings =
    { $n ->
        [one] Un avertissement.
       *[other] { $n } avertissements.
    }
packs-preview-shadows =
    { $n ->
        [one] Il remplace un élément déjà chargé :
       *[other] Il remplace { $n } éléments déjà chargés :
    }
packs-install = Installer
packs-cancel = Annuler
packs-make-title = Enregistrer mon travail comme pack
packs-make-note = Place le dessin ouvert (avec ses capsules) comme modèle, son style comme préréglage et vos matériaux étalonnés dans un seul fichier .knotpack scellé, à garder ou à partager.
packs-make-id = Identifiant du pack (fournisseur.nom)
packs-make-name = Nom
packs-make-licence = Licence (SPDX)
packs-make-include = Contenu
packs-make-design =
    { $capsules ->
        [0] Le dessin ouvert comme modèle
        [one] Le dessin ouvert comme modèle, avec sa capsule
       *[other] Le dessin ouvert comme modèle, avec ses { $capsules } capsules
    }
packs-make-style = Son style comme préréglage
packs-make-materials =
    { $n ->
        [0] Mes matériaux étalonnés (aucun pour l’instant)
        [one] Mon matériau étalonné
       *[other] Mes { $n } matériaux étalonnés
    }
packs-make-save = Enregistrer le .knotpack…
packs-make-saved = Pack « { $name } » enregistré.
packs-make-failed = Le pack ne peut pas être créé : { $msg }
packs-make-bad-id = Donnez au pack un identifiant comme monnom.noeuds : minuscules, chiffres, _ et -, reliés par des points ; knot.* est réservé.
packs-make-bad-licence = Indiquez la licence sous forme d’identifiant SPDX, par exemple CC0-1.0 ou CC-BY-4.0.
packs-make-empty = Choisissez ce que le pack doit contenir.

## Learning sections

templates-cat-allen = Nœuds élémentaires d'Allen
templates-cat-border = Bandes de frise
templates-cat-other = Autres modèles
corpus-date-circa = vers { $year }
corpus-date-range = { $from }–{ $to }

## Lessons

lesson-steps = Étapes de la leçon
lesson-step-of = Étape { $n } sur { $total }
lesson-step-opened = Étape { $n } : { $title }
lesson-leave = Quitter la leçon
lesson-locked-size = La taille de la grille est fixée à cette étape ; tu peux placer des ruptures.
lesson-locked-breaks = La grille et ses ruptures sont fixées à cette étape.
lesson-predict-first = Prédis d'abord : les comptes apparaissent après Révéler.
lesson-skip = Passer
lesson-reveal = Révéler
lesson-reveal-disabled = Réponds à chaque question (ou passe-la) pour révéler
lesson-facts = Ce que montre le nœud
lesson-next = Étape suivante
lesson-finish = Terminer la leçon
lesson-finished = Leçon terminée. Bravo !
lesson-design-missing = Le dessin « { $id } » de cette étape n'est dans aucun pack de motifs chargé.
prediction-correct = Tu as dit { $guess } ; c'est { $answer }. Exact !
prediction-off-by = Tu as dit { $guess } ; c'est { $answer }.
prediction-skipped = Passé ; c'est { $answer }.
prediction-not-computable = La réponse ne peut pas être calculée pour ce dessin.
edu-count-hidden = nombre caché jusqu'à la révélation
edu-validity-hidden = validité cachée jusqu'à la révélation
edu-counts-after-reveal = Les brins, les croisements et la validité apparaissent après Révéler
edu-pivot-announce = ligne { $r }, colonne { $c } : { $state ->
        [none] pas de rupture
        [horizontal] rupture horizontale
       *[vertical] rupture verticale
    }
edu-locked-size = La taille de la grille est fixée dans cette leçon.
edu-locked-breaks = Les ruptures sont fixées dans cette leçon.

## Historical corpus

corpus-citation = Référence
corpus-licence-note = Images
corpus-reconstruction = À propos de cette reconstitution
corpus-reviewed-by = Vérifié sur la source par { $name }.
corpus-region-irish = Irlandais
corpus-region-northumbrian = Northumbrien
corpus-region-welsh = Gallois
corpus-region-pictish = Picte
corpus-region-scottish = Écossais
corpus-region-other = Autre
corpus-confidence-exact = Exacte
corpus-confidence-close = Proche
corpus-confidence-schematic = Schématique
corpus-open-read-only = Ouvrir en lecture seule
corpus-open-copy = Ouvrir une copie
corpus-opened-read-only = Ouvert en lecture seule : la grille et ses ruptures sont verrouillées. Ouvrez une copie pour la modifier.
corpus-opened-copy = Ouvert comme copie modifiable.

## Lessons in Learning

lessons-title = Leçons
lessons-note = Parcours de leçons tirés des packs de motifs : chaque étape ouvre un dessin, demande une prédiction, puis révèle. La progression est gardée sur cet appareil seulement.
lessons-steps =
    { $n ->
        [one] { $n } étape
       *[other] { $n } étapes
    }
lessons-start = Commencer
lessons-resume = Reprendre à l'étape { $n }
lessons-reset = Réinitialiser la progression

## Pack Templates, exercises and the corpus

templates-repeat =
    { $n ->
        [one] répétition { $n } case
       *[other] répétition { $n } cases
    }
templates-unverified = non vérifié
    .tooltip = Les positions des ruptures sont lues sur les figures d'Allen et pas encore vérifiées sur les planches.
templates-allen-note = Les huit nœuds élémentaires de J. Romilly Allen (1904) en bandes de grille avec leur répétition, prêts à servir de modules de frise. Les nœuds marqués non vérifiés doivent encore être comparés aux planches d'Allen.
exercises-title = Exercices
exercises-note = Entraîne-toi à la méthode du graphe : prédis un nombre, ou modifie le dessin jusqu'à ce que Vérifier dise qu'il est juste. Les indices viennent un par un.
exercises-start = Commencer
exercise-panel = Exercice
exercise-leave = Quitter l'exercice
exercise-your-strands = Ta réponse : combien de brins ?
exercise-your-crossings = Ta réponse : combien de croisements ?
exercise-build-note = Modifie le dessin sur la zone de dessin, puis appuie sur Vérifier.
exercise-check = Vérifier
exercise-hint = Indice ({ $n } sur { $total })
exercise-hints = Indices
exercise-reveal = Montrer la réponse
exercise-correct = Exact — bravo !
exercise-not-yet = Pas encore. Réessaie, ou demande un indice.
exercise-no-guess = Tape d'abord ta réponse.
exercise-error = Ce dessin ne peut pas être vérifié : { $msg }
exercise-answer-strands =
    { $n ->
        [one] La réponse est { $n } brin.
       *[other] La réponse est { $n } brins.
    }
exercise-answer-crossings =
    { $n ->
        [one] La réponse est { $n } croisement.
       *[other] La réponse est { $n } croisements.
    }
exercise-answer-design = La réponse, dessinée à côté de ton dessin :
exercise-open-answer = Ouvrir la réponse comme copie
exercise-answer-fingerprints = Tout dessin dont les brins correspondent est accepté : { $n ->
        [one] { $n } brin
       *[other] { $n } brins
    } avec { $passes } passages.
exercise-source = D'après : { $source }
corpus-title = Corpus historique
corpus-note = Reconstitutions d'entrelacs de manuscrits et de pierres sculptées, dessinées comme des dessins — jamais des photographies. Chacune indique sa source et où voir une image sous licence.
corpus-filter = Filtrer par région

## Worksheets: the printed text, then the dialog

worksheet-title = Entrelacs celtique : compte les brins
worksheet-answer-key = corrigé
worksheet-name = Nom
worksheet-class = Classe
worksheet-date = Date
worksheet-prompt-l1 = Relie les points par des diagonales et termine la tresse. Combien de brins ?
worksheet-prompt-l2 = Termine les arcs et tisse dessus-dessous. Compte les brins et écris pgcd(p, q).
worksheet-prompt-l3 =
    { $target ->
        [one] La moitié des ruptures est marquée. Ajoute les autres pour que l'entrelacs ait { $target } brin. Vérifie : brins ≡ pgcd + ruptures (mod 2).
       *[other] La moitié des ruptures est marquée. Ajoute les autres pour que l'entrelacs ait { $target } brins. Vérifie : brins ≡ pgcd + ruptures (mod 2).
    }
worksheet-level = Niveau { $n }
worksheet-grid-size = { $cols } × { $rows } cases
worksheet-check-bar = 10 mm - mesure pour vérifier que l'impression est en taille réelle
worksheet-alt-grid = Une grille de points de { $cols } sur { $rows } cases, au pas de { $pitch } mm.
worksheet-answer = Réponse : { $strands }.
worksheet-answer-gcd = Réponse : { $strands } ; pgcd({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Réponse : { $strands } ; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer =
    { $n ->
        [one] L'entrelacs fini a { $n } brin, numéroté sur le dessin.
       *[other] L'entrelacs fini a { $n } brins, numérotés sur le dessin.
    }
worksheet-dialog-title = Fiche d'exercices
worksheet-open = Fiche d'exercices…
worksheet-level-label = Niveau
worksheet-level-1 = Niveau 1 : points
worksheet-level-2 = Niveau 2 : points et diagonales
worksheet-level-3 = Niveau 3 : construction et la moitié des ruptures
worksheet-set = Une série des trois niveaux
worksheet-steps = Étapes de Bain dessinées
worksheet-pitch = Pas des points
worksheet-paper = Papier
worksheet-paper-a4 = A4
worksheet-paper-letter = Letter
worksheet-langs = Langues
worksheet-answer-key-label = Corrigé sur une page à part
worksheet-dyslexia = Adapté à la dyslexie (papier crème, lettres claires, espacement plus large)
worksheet-design = Les ruptures du niveau 3 viennent du dessin actuel ({ $cols } × { $rows } cases).
worksheet-plait = Le dessin actuel n'est pas une grille : une tresse de la taille ci-dessous est dessinée.
worksheet-cols = Colonnes
worksheet-rows = Lignes
worksheet-download = Télécharger le PDF
worksheet-print = Imprimer
worksheet-pages =
    { $n ->
        [one] { $n } page
       *[other] { $n } pages
    }
worksheet-true-size = Imprimez à 100 % (« taille réelle ») ; la barre de 10 mm le vérifie.
worksheet-pitch-range = Le pas doit être compris entre 5 et 25 mm.
worksheet-unsupported = Les fiches demandent une grille à lignes entières.
worksheet-saved = Fiche enregistrée.
