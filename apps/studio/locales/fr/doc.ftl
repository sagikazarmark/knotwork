# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — cycle de vie du document, modèles, partage, aléatoire et import (fr).
# Termes selon locales/fr/GLOSSARY.md.

## lifecycle

doc-new = Nouveau
doc-new-free = Nouveau graphe libre
doc-open = Ouvrir…
doc-open-recent = Ouvrir un fichier récent
doc-recent-empty = Aucun document récent
doc-recent-missing = Ce fichier n'existe plus
doc-clear-recent = Effacer la liste
doc-save = Enregistrer
doc-download = Télécharger
doc-save-as = Enregistrer sous…
doc-download-as = Télécharger sous…
doc-file-name = Nom du fichier
doc-template-note = Modèle d’origine : { $note } Licence : { $licence }.
doc-share = Partager…
doc-random = Aléatoire…
doc-import = Importer…
doc-downloaded-copy = { $name } — copie téléchargée
doc-saved = Enregistré
doc-saved-at = Enregistré { $time }
doc-autosaved = Enregistré automatiquement { $time }
doc-autosaved-not-downloaded = Enregistré automatiquement { $time } — pas encore téléchargé
doc-downloaded = { $name } téléchargé — regardez dans votre dossier Téléchargements.
doc-saved-to = { $name } enregistré
doc-download-bar = Ce navigateur ne garde votre travail que pour la récupération. Téléchargez votre fichier pour le conserver.
doc-download-now = Télécharger votre fichier
doc-unsaved-title = Modifications non enregistrées
doc-unsaved-body = Enregistrer les modifications de « { $name } » avant de continuer ?
doc-dont-save = Ne pas enregistrer
doc-cancel = Annuler
doc-recover-title = Récupérer le travail non enregistré ?
doc-recover-body = Récupérer le travail non enregistré sur « { $name } » de { $time } ?
doc-recover-privacy = La copie n'a été gardée que sur cet appareil ; rien n'a été envoyé nulle part.
doc-recover-more =
    { $n ->
        [one] { $n } autre document pourra être récupéré après celui-ci.
       *[other] { $n } autres documents pourront être récupérés après celui-ci.
    }
doc-recover = Récupérer
doc-discard = Abandonner
doc-keep = Garder pour plus tard
doc-recover-gone = La copie de récupération de « { $name } » n'existe plus.
doc-autosave-failed = Échec de l'enregistrement automatique : { $msg }
doc-drop = Déposez un fichier .knot, ou un SVG/PNG exporté par Knotwork Studio, pour l'ouvrir
doc-underlay = « { $name } » ne contient aucun document Knotwork — utilisez Importer un calque de fond… pour le décalquer.
doc-rejected = Impossible d'ouvrir ceci : { $reason }
doc-opened-embedded = Le document intégré à « { $name } » a été ouvert comme nouveau document.
doc-opened-code = Le code partagé a été ouvert comme nouveau document.
a11y-opened = { $name } ouvert
a11y-opened-copy = Copie de { $name } ouverte
a11y-autosaved = Enregistré automatiquement pour récupération
err-permission-denied = Autorisation refusée — choisissez où enregistrer avec Enregistrer sous…
err-not-found = Introuvable : { $what }
err-unsupported = Indisponible ici : { $what }
err-io = Impossible de lire ou d'écrire le fichier : { $msg }
err-quota = Le stockage du navigateur est plein — téléchargez votre fichier maintenant.
err-internal = Une erreur s'est produite : { $msg }

## Templates

templates-all = Tous
templates-thumb-alt = { $title }, vue Fini
templates-licence = Licence : { $licence }
template-kind-plait = Tresse
template-kind-frame = Cadre
template-kind-cross = Croix
template-kind-window = Fenêtre
template-kind-rings = Anneaux
template-kind-trefoil = Trèfle
template-kind-solomon = Nœud de Salomon
template-kind-emblem = Emblème

## Share

share-title = Partager
share-code-aria = Code compact
share-copy-code = Copier le code
share-copy-link = Copier le lien
share-sheet = Partager…
share-text = Un entrelacs fait avec Knotwork Studio
share-code-copied = Code copié
share-link-copied = Lien copié
share-url-aria = Lien de partage
share-qr-aria = Code QR du lien de partage
share-qr-too-long = Ce code est trop long pour un code QR ; partagez plutôt le lien ou le fichier .knot.
share-losses = Non inclus dans le code
share-loss-style = Style (largeur, écart, couleurs) : le code ne contient que la grille, les ruptures, les masques et le bord
share-loss-flips = inversions de croisements
share-loss-stitch = paramètres de point
share-loss-terminations = terminaisons
share-loss-overrides = réglages par brin
share-privacy = Rien ne quitte cet appareil, sauf si vous envoyez ce lien vous-même. Le code ne décrit que la taille de la grille, les ruptures et les masques.
share-grid-only = Les codes compacts n'existent que pour les dessins sur grille — partagez plutôt le fichier .knot.
share-half-rows = Les codes compacts ne portent que des lignes entières ; cette grille a une demi-ligne — partagez plutôt le fichier .knot.
share-too-large = Les codes compacts portent des grilles jusqu'à { $max } × { $max } — partagez plutôt le fichier .knot.
share-paste = Coller un code
share-paste-button = Coller
share-open = Ouvrir
share-code-error-at = Caractère { $index } : { $msg }
share-code-error = Ce code est illisible : { $msg }

## Random

random-title = Dessin aléatoire
random-density = Densité
random-wall = Longueur des suites de ruptures
random-wall-min = Suite la plus courte
random-wall-max = Suite la plus longue
random-sym-none = Aucune
random-sym-four-fold = D'ordre quatre
random-filters = Filtres
random-filter-tails = Pas de queues
random-filter-donuts = Pas de régions d'une case
random-filter-twists = Pas de torsions
random-filter-sinks = Pas de puits
random-filter-ladders = Pas d'échelles
random-single = Un seul brin
random-masks = Utiliser les masques actuels
random-masks-none = La grille n'a pas de masques
random-border-open = Bord ouvert
random-seed = Graine
random-copy-seed = Copier
random-seed-copied = Graine copiée
random-shuffle = Nouvelle graine
random-seed-invalid = La graine est un nombre entier de 0 à 18446744073709551615.
random-generate = Générer
random-determinism = La même graine et les mêmes réglages donnent le même dessin dans cette version de Knotwork Studio.
random-result = { $label } : { $strands }.
random-single-failed = Impossible d'obtenir un seul brin avec ces réglages.
history-random = Aléatoire { $cols }×{ $rows }, graine { $seed }
a11y-random = { $label } ; { $strands }

## Import

import-title = Importer
import-help = Collez un lien celtic-knot-maker, une carte ASCII (une ligne « W H », puis la carte) ou un code Knotwork. Rien n'est envoyé nulle part.
import-kind = Type
import-kind-auto = Détecter
import-kind-ckm = lien celtic-knot-maker
import-kind-ascii = carte ASCII
import-kind-compact = code ou lien Knotwork
import-detected = Détecté : { $kind }
import-text = Texte à importer
import-preview = Grille { $size }, { $strands }
import-losses = Non importé
import-assumptions = Supposé
import-open = Ouvrir comme nouveau document
import-opened = { $kind } importé comme nouveau document.
import-empty = Collez quelque chose à importer.
import-error = Import impossible : { $msg }
new-document-title = Nouveau document
new-home-title = Par où souhaitez-vous commencer ?
new-home-note = Créez votre propre dessin ou partez d’un modèle.
new-home-create = Grille, polaire, graphe libre et plus encore.
new-from-template = Depuis un modèle
new-create-tab = Créer
new-grid = Grille
new-inspiration = Un peu d’inspiration
new-builtin = Fourni
new-source-note = Configurez la source avant de créer. Les dimensions sont en cellules ; l’apparence et la taille physique se règlent dans l’éditeur.
new-free-note = Commencez avec une structure vide. Ajoutez votre premier sommet dans l’éditeur après la création.
new-template-copy-note = Crée une copie modifiable avec le style et l’attribution du modèle. L’original reste dans le catalogue.
new-select-template = Sélectionnez un modèle disponible correspondant à vos filtres.
new-search = Rechercher des modèles
new-no-templates = Aucun modèle correspondant. Modifiez la recherche ou le filtre de paquet.
new-import-packs = Importer / gérer les paquets de motifs…
new-back = Retour au nouveau document
new-create-copy = Créer une copie modifiable
new-preview-label = Aperçu
new-preview-large = L’aperçu de ce grand dessin sera disponible dans l’éditeur après sa création.
new-underlay-needs-document = Créez ou ouvrez un document avant d’importer un fond de référence.

new-home-label = Accueil
new-home-create-title = Créer un document
new-home-template-title = Partir d’un modèle
new-home-template-note = Trouvez un point de départ. Faites-en votre création.
new-choose-source = Choisir une source
new-browse-templates = Parcourir les modèles
new-continue = Reprendre un document
new-choose-source-note = Choisissez comment construire votre dessin
new-source-grid-note = Lignes et colonnes. Commencez par une tresse continue.
new-source-free-note = Placez les sommets et tracez les arêtes à la main.
new-source-polar-note = Disposez les cellules en anneaux et secteurs.
new-source-lattice-note = Dispositions triangulaires, hexagonales ou inclinées.
new-source-wrapped-note = Prolongez un réseau autour d’un cylindre ou d’un tore.
new-source-border-note = Répétez un module sur un tracé droit ou rectangulaire.
new-cols-cells = Colonnes (cellules)
new-rows-cells = Lignes (cellules)
new-grid-units-note = Commencez avec 120 cellules par côté au maximum. Dans Dessin, passez à 200 cellules ou ajustez la taille physique.
new-default-style-note = Commence avec le style par défaut. Ajustez l’apparence dans l’éditeur.
new-no-document-note = Aucun document actif. Choisissez un point de départ.
new-keep-current-note = Votre document actuel reste ouvert jusqu’à la création.
new-cancel-home = Annuler · retour à l’accueil
new-cancel-document = Annuler · retour au document
new-create-document = Créer le document

doc-retry = Réessayer
doc-recovery-copies = Copies de récupération…
doc-persistence-error-title = Impossible d’enregistrer les modifications
