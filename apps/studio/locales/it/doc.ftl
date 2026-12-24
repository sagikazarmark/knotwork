# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — ciclo di vita del documento, modelli, condivisione, casuale e importazione (it).
# Termini secondo locales/it/GLOSSARY.md.

## lifecycle

doc-new = Nuovo
doc-new-free = Nuovo grafo libero
doc-open = Apri…
doc-open-recent = Apri recenti
doc-recent-empty = Nessun documento recente
doc-recent-missing = Questo file non c'è più
doc-clear-recent = Svuota l'elenco
doc-save = Salva
doc-download = Scarica
doc-save-as = Salva come…
doc-download-as = Scarica come…
doc-file-name = Nome del file
doc-template-note = Modello originale: { $note } Licenza: { $licence }.
doc-share = Condividi…
doc-random = Casuale…
doc-import = Importa…
doc-downloaded-copy = { $name } — copia scaricata
doc-saved = Salvato
doc-saved-at = Salvato { $time }
doc-autosaved = Salvato automaticamente { $time }
doc-autosaved-not-downloaded = Salvato automaticamente { $time } — non ancora scaricato
doc-downloaded = { $name } scaricato — guarda nella cartella Download.
doc-saved-to = { $name } salvato
doc-download-bar = Questo browser conserva il tuo lavoro solo per il recupero. Scarica il file per tenerlo.
doc-download-now = Scarica il tuo file
doc-unsaved-title = Modifiche non salvate
doc-unsaved-body = Salvare le modifiche a «{ $name }» prima di continuare?
doc-dont-save = Non salvare
doc-cancel = Annulla
doc-recover-title = Recuperare il lavoro non salvato?
doc-recover-body = Recuperare il lavoro non salvato su «{ $name }» delle { $time }?
doc-recover-privacy = La copia è stata conservata solo su questo dispositivo; non è stato inviato nulla.
doc-recover-more =
    { $n ->
        [one] Dopo questo si può recuperare ancora { $n } documento.
       *[other] Dopo questo si possono recuperare ancora { $n } documenti.
    }
doc-recover = Recupera
doc-discard = Scarta
doc-keep = Tieni per dopo
doc-recover-gone = La copia di recupero di «{ $name }» non c'è più.
doc-autosave-failed = Salvataggio automatico non riuscito: { $msg }
doc-drop = Trascina qui un file .knot, o un SVG/PNG esportato da Knotwork Studio, per aprirlo
doc-underlay = «{ $name }» non contiene un documento Knotwork — usa Importa immagine di sfondo… per ricalcarlo.
doc-rejected = Impossibile aprirlo: { $reason }
doc-opened-embedded = Il documento incorporato in «{ $name }» è stato aperto come nuovo documento.
doc-opened-code = Il codice condiviso è stato aperto come nuovo documento.
a11y-opened = { $name } aperto
a11y-opened-copy = Aperta una copia di { $name }
a11y-autosaved = Salvato automaticamente per il recupero
err-permission-denied = Permesso negato — scegli dove salvare con Salva come…
err-not-found = Non trovato: { $what }
err-unsupported = Non disponibile qui: { $what }
err-io = Impossibile leggere o scrivere il file: { $msg }
err-quota = La memoria del browser è piena — scarica subito il tuo file.
err-internal = Qualcosa è andato storto: { $msg }

## Templates

templates-all = Tutti
templates-thumb-alt = { $title }, vista Finita
templates-licence = Licenza: { $licence }
template-kind-plait = Treccia
template-kind-frame = Cornice
template-kind-cross = Croce
template-kind-window = Finestra
template-kind-rings = Anelli
template-kind-trefoil = Trifoglio
template-kind-solomon = Nodo di Salomone
template-kind-emblem = Emblema

## Share

share-title = Condividi
share-code-aria = Codice compatto
share-copy-code = Copia il codice
share-copy-link = Copia il link
share-sheet = Condividi…
share-text = Un nodo fatto con Knotwork Studio
share-code-copied = Codice copiato
share-link-copied = Link copiato
share-url-aria = Link di condivisione
share-qr-aria = Codice QR del link di condivisione
share-qr-too-long = Questo codice è troppo lungo per un codice QR; condividi invece il link o il file .knot.
share-losses = Non incluso nel codice
share-loss-style = Stile (larghezza, stacco, colori): il codice contiene solo griglia, rotture, maschere e bordo
share-loss-flips = inversioni dei singoli incroci
share-loss-stitch = parametri del punto
share-loss-terminations = terminazioni
share-loss-overrides = impostazioni per filo
share-privacy = Nulla lascia questo dispositivo, a meno che tu stesso non invii questo link. Il codice descrive solo la dimensione della griglia, le rotture e le maschere.
share-grid-only = I codici compatti esistono solo per i disegni su griglia — condividi invece il file .knot.
share-half-rows = I codici compatti contengono solo righe intere; questa griglia ha mezza riga — condividi invece il file .knot.
share-too-large = I codici compatti contengono griglie fino a { $max } × { $max } — condividi invece il file .knot.
share-paste = Incolla un codice
share-paste-button = Incolla
share-open = Apri
share-code-error-at = Carattere { $index }: { $msg }
share-code-error = Questo codice non si può leggere: { $msg }

## Random

random-title = Disegno casuale
random-density = Densità
random-wall = Lunghezza delle serie di rotture
random-wall-min = Serie più corta
random-wall-max = Serie più lunga
random-sym-none = Nessuna
random-sym-four-fold = Quadrupla
random-filters = Filtri
random-filter-tails = Niente code
random-filter-donuts = Niente regioni di una cella
random-filter-twists = Niente torsioni
random-filter-sinks = Niente pozzi
random-filter-ladders = Niente scale
random-single = Un solo filo
random-masks = Usa le maschere attuali
random-masks-none = La griglia non ha maschere
random-border-open = Bordo aperto
random-seed = Seme
random-copy-seed = Copia
random-seed-copied = Seme copiato
random-shuffle = Nuovo seme
random-seed-invalid = Il seme è un numero intero da 0 a 18446744073709551615.
random-generate = Genera
random-determinism = Lo stesso seme con le stesse impostazioni dà lo stesso disegno in questa versione di Knotwork Studio.
random-result = { $label }: { $strands }.
random-single-failed = Con queste impostazioni non è stato possibile arrivare a un solo filo.
history-random = Casuale { $cols }×{ $rows }, seme { $seed }
a11y-random = { $label }; { $strands }

## Import

import-title = Importa
import-help = Incolla un link di celtic-knot-maker, una mappa ASCII (una riga «W H», poi la mappa) o un codice Knotwork. Non viene inviato nulla.
import-kind = Tipo
import-kind-auto = Rileva
import-kind-ckm = link di celtic-knot-maker
import-kind-ascii = mappa ASCII
import-kind-compact = codice o link di Knotwork
import-detected = Rilevato: { $kind }
import-text = Testo da importare
import-preview = Griglia { $size }, { $strands }
import-losses = Non importato
import-assumptions = Ipotizzato
import-open = Apri come nuovo documento
import-opened = { $kind } importato come nuovo documento.
import-empty = Incolla qualcosa da importare.
import-error = Impossibile importare: { $msg }
new-document-title = Nuovo documento
new-home-title = Da dove vuoi iniziare?
new-home-note = Crea il tuo disegno o parti da un modello.
new-home-create = Griglia, polare, grafo libero e altro.
new-from-template = Da modello
new-create-tab = Crea
new-grid = Griglia
new-inspiration = Un po’ di ispirazione
new-builtin = Incluso
new-source-note = Configura la sorgente prima di creare. Le dimensioni contano le celle; aspetto e dimensioni fisiche si regolano nell’editor.
new-free-note = Inizia con una struttura vuota. Aggiungi il primo vertice nell’editor dopo la creazione.
new-template-copy-note = Crea una copia modificabile con stile e attribuzione del modello. L’originale rimane nel catalogo.
new-select-template = Seleziona un modello disponibile che corrisponda ai filtri.
new-search = Cerca modelli
new-no-templates = Nessun modello corrispondente. Modifica la ricerca o il filtro del pacchetto.
new-import-packs = Importa / gestisci pacchetti di motivi…
new-back = Torna al nuovo documento
new-create-copy = Crea copia modificabile
new-preview-label = Anteprima
new-preview-large = L’anteprima di questo disegno più grande sarà disponibile nell’editor dopo la creazione.
new-underlay-needs-document = Crea o apri un documento prima di importare un’immagine di riferimento.

new-home-label = Inizio
new-home-create-title = Crea un documento
new-home-template-title = Inizia da un modello
new-home-template-note = Trova un punto di partenza. Rendilo tuo.
new-choose-source = Scegli una sorgente
new-browse-templates = Esplora i modelli
new-continue = Riprendi un documento
new-choose-source-note = Scegli come costruire il tuo disegno
new-source-grid-note = Righe e colonne. Inizia con una treccia continua.
new-source-free-note = Posiziona vertici e disegna archi a mano.
new-source-polar-note = Disponi le celle in anelli e settori.
new-source-lattice-note = Disposizioni triangolari, esagonali o inclinate.
new-source-wrapped-note = Continua un reticolo intorno a un cilindro o un toro.
new-source-border-note = Ripeti un’unità lungo un tracciato diritto o rettangolare.
new-cols-cells = Colonne (celle)
new-rows-cells = Righe (celle)
new-grid-units-note = Inizia con un massimo di 120 celle per lato. In Disegno puoi aumentare a 200 celle o impostare le dimensioni fisiche.
new-default-style-note = Inizia con lo stile predefinito. Regola l’aspetto nell’editor.
new-no-document-note = Nessun documento attivo. Scegli da dove iniziare.
new-keep-current-note = Il documento attuale rimane aperto fino alla creazione.
new-cancel-home = Annulla · torna all’inizio
new-cancel-document = Annulla · torna al documento
new-create-document = Crea documento

doc-retry = Riprova
doc-recovery-copies = Copie di recupero…
doc-persistence-error-title = Impossibile salvare le modifiche
