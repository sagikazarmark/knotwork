# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — cornice dell'app, barra degli strumenti, pannello Disegno, barra di
# stato e cronologia (it). Termini secondo locales/it/GLOSSARY.md. Si dà del
# tu all'utente, come nelle app comuni.

## Shell

app-name = Knotwork Studio
route-loading = Caricamento…
ui-untitled = Senza titolo
ui-modified = Modificato
ui-unmodified = Nessuna modifica
route-templates = Modelli
route-packs = Pacchetti
route-export = Esporta
route-print = Stampa
route-settings = Impostazioni
route-help = Aiuto
ui-back-to-editor = Torna all'editor
ui-close = Chiudi
ui-language = Lingua
ui-language-draft = { $name } (bozza)

## Studio shell

studio-analysis = Analisi
studio-inspector = Ispettore
studio-close-inspector = Chiudi ispettore
studio-open-inspector = Apri ispettore
studio-symmetry-off = Simmetria: Disattiva
studio-style-scope = Stile completo · tutti i fili
inspector-expand = Espandi ispettore
inspector-restore = Mostra tela accanto all’ispettore
resize-pending = Griglia: { $current } · In sospeso: { $draft }
resize-review = Applicare il ridimensionamento della griglia?
resize-discard = Scarta ridimensionamento
resize-apply = Ridimensiona disegno
dimensions-proof = Controlla dimensioni di esportazione
hint-break-help = Come funzionano le rotture
hint-select-touch = Tocca un nastro per selezionare un filo. Trascina un riquadro attorno ai punti per selezionare i perni.
fit-usable = Spazio tra i margini
fit-grid-only = Solo griglia
fit-overrun = Eccedenza del disegno (larghezza × altezza)
fit-within = I bordi del nastro rientrano nei margini.
fit-unlock-cell = Disattiva «Mantieni la dimensione della cella» per adattare il disegno.
size-cut = Tracciati di taglio
size-tool = Percorsi utensile
job-review = Verifica
job-recheck = Disegno o impostazioni modificati. Verifica di nuovo l’uscita.
strand-identifier = Identificatore del filo
zoom-to-edit = Ingrandisci per modificare
last-break = Ultima rottura
break-consequence = Una rottura può unire due fili o dividerne uno. Controlla il numero di fili in Analisi.
hint-flood-touch = Tocca un’area per riempire o rimuovere la maschera.
flood-ignore = Ignora rotture
selection-horizontal = Orizzontale
selection-vertical = Verticale
selection-clear = Cancella rotture
selection-pivots = Perni: { $n }
selection-cells = Celle: { $n }
selection-strands = Fili: { $n }
studio-style-locked = Lo stile è gestito dalla lezione o dall'esercizio attivo.
studio-learn = Apprendimento
studio-tools-menu = Strumenti
studio-show-on-canvas = Mostra sulla tela
studio-resize-inspector = Ridimensiona ispettore (frecce; doppio clic per ripristinare)
studio-application-menu = Menu dell'applicazione
studio-document-menu = Documento
studio-no-weave = Nessun intreccio visibile
studio-masked = La maschera copre la griglia. Scegli «Cancella le maschere» in Analisi o annulla l’ultima modifica.
studio-zoom = Zoom: adatta o 100%
fab-empty-recovery = Nessun disegno da tagliare. Torna al disegno e scopri le celle, aggiungi un motivo o annulla l’ultima modifica.
fab-stencil-open = L’intreccio è { $validity }. Lo stencil segue le estremità aperte. Verifica la loro posizione nell’anteprima di taglio.
fab-stencil-validity = L’intreccio è { $validity }. Verifica gli spazi negli incroci nell’anteprima di taglio.
studio-tool-options = Opzioni dello strumento

## Offline and updates

ui-update-available = Aggiornamento disponibile — ricarica
ui-update-message = È pronta una nuova versione di Knotwork Studio. Salva il tuo lavoro, poi ricarica per usarla.
ui-update-aria = Aggiornamento dell'app
settings-section-offline = Offline
settings-offline-ready = Pronto offline: Knotwork Studio funziona senza connessione di rete su questo dispositivo.
settings-offline-pending = Preparazione all'uso offline…
settings-offline-unavailable = L'uso offline non è disponibile in questo browser; tieni aperta questa scheda o scarica spesso il tuo lavoro.

## Settings

settings-intro = Le impostazioni restano su questo dispositivo e non fanno parte di alcun documento.
settings-section-language = Lingua e numeri
settings-section-display = Visualizzazione
settings-language-draft-note = Questa traduzione è una bozza fatta con l'aiuto di una macchina e attende la revisione di un madrelingua. Fa fede l'inglese; le correzioni sono benvenute.
settings-decimal = Separatore decimale
settings-decimal-follow = Come la lingua
settings-decimal-point = Punto (1,234.5)
settings-decimal-comma = Virgola (1 234,5)
settings-units = Unità di lunghezza
settings-units-mm = Millimetri (mm)
settings-units-in = Pollici (in)
settings-high-contrast = Tema ad alto contrasto
    .note = Nero su bianco con contorni marcati; la tavolozza Alto contrasto dello stile è un'altra cosa.
settings-reduced-motion = Riduci il movimento
settings-motion-follow = Come il sistema
settings-motion-on = Attivo
settings-motion-off = Disattivo
settings-dyslexia = Testo adatto alla dislessia
    .note = Lettere senza grazie semplici, spaziatura più ampia, sfondo color crema e testo allineato a sinistra.
settings-ui-scale = Dimensione del testo
settings-reset = Ripristina i valori predefiniti
settings-example = Esempio: { $sample }

## toolbar

toolbar-aria = Strumenti
tool-break = Rottura
    .tooltip = Clicca un perno per cambiarne la rottura; trascina per dipingere (B)
tool-mask = Maschera
    .tooltip = Spegni o riaccendi celle; Alt+clic riempie (M)
tool-flood = Riempi
    .tooltip = Riempi la maschera di un'area delimitata da rotture; Maiusc ignora le rotture
tool-select = Seleziona
    .tooltip = Fai clic su un nastro per selezionare un filo. Trascina un riquadro attorno ai perni, poi premi H, V o Canc (S)
tool-pan = Sposta vista
    .touch = Trascina per spostare la vista.
    .tooltip = Trascina per spostare la vista (P, o tieni premuto Spazio)
ui-symmetry = Simmetria
sym-mirror-h = Specchio O
    .tooltip = Specchia sinistra ↔ destra (Maiusc+H)
sym-mirror-v = Specchio V
    .tooltip = Specchia alto ↔ basso (Maiusc+V)
sym-rot2 = Rot 2
    .tooltip = Mezzo giro attorno al centro
sym-rot4 = Rot 4
    .tooltip = Quarto di giro attorno al centro
    .disabled = Rot 4 richiede una griglia quadrata
ui-view = Vista
ui-view-finished = Finita
ui-view-skeleton = Scheletro
ui-view-construction-sheet = Foglio di costruzione
ui-view-xray = Raggi X
ui-zoom-in = Ingrandisci
ui-zoom-out = Riduci
ui-zoom-fit = Adatta
ui-zoom-100 = 100 %
ui-undo = Annulla
ui-redo = Ripeti
ui-global-flip = Inverti tutto
    .tooltip = Inverti sopra/sotto a ogni incrocio (F)
ui-rulers = Righelli
ui-what-if = Anteprima «e se»

## design panel

panel-design = Disegno
ui-grid = Griglia
ui-cols = Colonne
ui-rows = Righe
ui-anchor = Ancoraggio
anchor-top-left = In alto a sinistra
anchor-top = In alto
anchor-top-right = In alto a destra
anchor-left = A sinistra
anchor-centre = Centro
anchor-right = A destra
anchor-bottom-left = In basso a sinistra
anchor-bottom = In basso
anchor-bottom-right = In basso a destra
ui-resize = Ridimensiona
ui-resize-note = Le griglie con più di 60 celle per lato sono più lente da modificare.
ui-border = Bordo
ui-border-closed = Chiuso
ui-border-open = Aperto
side-n = Alto
side-e = Destra
side-s = Basso
side-w = Sinistra
ui-join = Unisci i fili
    .tooltip = Aggiungi rotture finché i fili sono uniti nel minor numero possibile
join-minimal = Meno rotture possibili
join-symmetric = Mantieni la simmetria
ui-clear-breaks = Cancella le rotture
ui-clear-masks = Cancella le maschere
panel-history = Cronologia
panel-explain = Spiegazione
panel-style = Stile
history-start = Documento aperto

## Break names

brk-none = nessuna rottura
brk-horizontal = Rottura orizzontale
brk-vertical = Rottura verticale

## status bar

status-aria = Stato
status-strands =
    { $n ->
        [one] { $n } filo
       *[other] { $n } fili
    }
status-crossings-regions = { $c } { $c ->
        [one] incrocio
       *[other] incroci
    } · { $r } { $r ->
        [one] regione
       *[other] regioni
    }
status-pivot = Perno riga { $row }, col. { $col }
status-pivot-break = Perno riga { $row }, col. { $col } · { $brk }
status-cell = Cella riga { $row }, col. { $col }
status-whatif = Prossima modifica: { $strands }
status-progress = { $stage } { $pct } %
stage-weaving = Intreccio
stage-laying-out = Disposizione
stage-listing = Disegno
validity-alternating = Alternato
validity-non-alternating = Non alternato
validity-open = Aperto
validity-non-alternating-open = Non alternato, aperto
validity-aria = Validità: { $validity }. Attiva per una spiegazione.
symmetry-flip-offer = Lo specchio ha rovesciato l'intreccio — applicare Inverti tutto?
ui-flip = Inverti
ui-not-now = Non ora
err-derive = Impossibile costruire il nodo: { $msg }
hint-view-fallback = { $view } non è disponibile per questo disegno; viene mostrata la vista Finita.
hint-palette-exhausted = Fili: { $strands }, colori: { $colours } — i colori si ripetono

## history labels

history-set-break = { $break ->
        [none] Nessuna rottura
        [horizontal] Rottura orizzontale
       *[vertical] Rottura verticale
    } in riga { $row }, colonna { $col }
history-paint-breaks =
    { $n ->
        [one] { $n } rottura dipinta
       *[other] { $n } rotture dipinte
    }
history-symmetric =
    { $n ->
        [one] { $n } perno scritto da { $op }
       *[other] { $n } perni scritti da { $op }
    }
history-set-breaks =
    { $n ->
        [one] { $n } rottura impostata
       *[other] { $n } rotture impostate
    }
history-mask =
    { $n ->
        [one] { $n } cella mascherata
       *[other] { $n } celle mascherate
    }
history-unmask =
    { $n ->
        [one] { $n } cella smascherata
       *[other] { $n } celle smascherate
    }
history-flood = Riempimento: { $count } celle { $masked ->
        [true] mascherate
       *[false] smascherate
    }
history-resize = Griglia ridimensionata a { $cols } × { $rows }
history-border = Bordo { $border }
history-global-flip-on = Inverti tutto attivo
history-global-flip-off = Inverti tutto disattivo
history-join = Unisci i fili: { $before } → { $after }
history-clear-breaks = Cancella le rotture
history-clear-masks = Cancella le maschere

about-title = Informazioni
about-version = Knotwork Studio { $version }.
about-code-licence = Il codice è software libero con licenza MIT o licenza Apache 2.0, a scelta. I modelli e le lezioni inclusi sono CC0; i tuoi disegni, stencil e schede sono tuoi.
about-typeface-title = Carattere incluso
about-typeface = I PDF delle schede compongono il testo in { $family }, incorporato con la SIL Open Font License 1.1. I documenti creati con esso sono liberi.
about-typeface-source = Origine { $source }; SHA-256 { $sha256 }.
about-typeface-licence = Mostra la licenza del carattere
