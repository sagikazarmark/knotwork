# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — pannello Stile, scelta della vista, finestre Esporta e Stampa (it).
# Termini secondo locales/it/GLOSSARY.md.

## quantity input

qty-err-empty = Inserisci un valore.
qty-err-number = «{ $input }» non è un numero.
qty-err-unit-required = Aggiungi un'unità: mm o pollici.
qty-err-unknown-unit = Unità sconosciuta «{ $unit }».
qty-err-unit-not-allowed = { $unit } non è previsto qui.
qty-err-positive = Deve essere maggiore di 0.
qty-kept = Resta l'ultimo valore valido.
qty-unit-of = Unità di { $field }
unit-mm = mm
unit-cm = cm
unit-in = pollici
unit-cell = cella
unit-edge = lato
unit-width = ×larghezza
unit-stitch = punto
# Suffissi scritti dopo un numero (l'analizzatore legge quelli di tutte le lingue).
unit-sfx-mm = mm
unit-sfx-cm = cm
unit-sfx-in = poll.
unit-sfx-cell = cella
unit-sfx-width = ×l
unit-sfx-stitch = pt

## Style panel

style-width = Larghezza
style-gap = Stacco
style-cell = Dimensione cella
style-family = Famiglia di curve
family-auto = Auto (Bézier tangente)
family-tangent-bezier = Bézier tangente
family-arc-line = Arco e retta
family-biarc = Archi (biarco)
style-meta-offset = Scostamento della svolta
style-meta-offset-auto = Auto
style-meta-offset-hint = Quanto dista il punto di svolta dal centro del Muro, come frazione del lato: più piccolo entra più a fondo nella Rottura e fa lobi più grandi; più grande è più piatto. Auto: ¼ per Bézier tangente, 0,29 per Archi.
style-slide = Scorrimento degli incroci
style-slide-hint = Dove sta ogni incrocio sul lato della sua cella, come frazione del lato dal Punto d'angolo di parità pari: ½ è il Perno. Sotto ½ i fori attorno a quei Punti si restringono e i lobi crescono — la proporzione di un nodo di Salomone intagliato; sopra ½ il contrario. Pensato per motivi su Griglie piccole; in un grafo libero fa scorrere gli incroci lungo i loro lati.
style-space-between-runs = { $value } cella fra tratti paralleli
style-space-between-runs-none = I tratti paralleli si toccano.
style-cusp = Cuspide
cusp-pointed = Appuntita
cusp-round = Tonda
cusp-ogee = Inflessa
cusp-polygonal = Poligonale
style-cusp-radius = Raggio della cuspide
style-cusp-segments = Segmenti
style-colouring = Colorazione
colouring-single = Unica
colouring-per-strand = Per filo
colouring-per-braid = Per treccia
colouring-region = Regioni
colouring-custom = Personalizzata (dal file)
style-colour = Colore
style-region-colours = Colori delle regioni
style-palette = Tavolozza
palette-okabe-ito = Okabe–Ito
palette-tol-bright = Tol Bright
palette-high-contrast = Alto contrasto
palette-greys = Grigi
palette-custom = Personalizzata
style-custom-palette = Colori personalizzati
    .hint = #rrggbb separati da spazi o virgole
    .error = Non è un elenco di colori #rrggbb: { $input }
style-stroke = Tipo di tratto
stroke-ribbon = Nastro con contorno
stroke-double-line = Doppia linea
stroke-stacked = Sovrapposto
stroke-centreline = Linea mediana
style-outline = Contorno
style-outline-width = Spessore del contorno
style-outline-colour = Colore del contorno
style-line-width = Spessore della linea (mm)
style-background = Sfondo
style-transparent = Trasparente
style-preset = Preimpostazione
style-preset-load = Carica
style-preset-save = Salva come…
style-preset-open = Apri file…
style-preset-reset = Ripristina
style-preset-name = Nome
style-preset-saved = Preimpostazione salvata come { $name }
style-preset-bad = Non è una preimpostazione di stile: { $msg }
style-preset-choose = Scegli una preimpostazione…
hint-low-contrast = Il colore di un filo su questo sfondo ha contrasto { $ratio }:1 — sotto 3:1.
hint-mode-forced = Disegno esatto: { $reason }
hint-no-region-geometry = La colorazione per regioni richiede la geometria delle regioni; i fili sono disegnati semplici.
hint-orphan-override = Un colore personalizzato non corrisponde ad alcun filo.
hint-transparent-true = Uno sfondo trasparente impone il disegno esatto.
hint-gap-overlap = Mezza larghezza + stacco + contorno = { $sum } cella, più di { $limit } cella (metà della distanza fra incroci): gli stacchi dei passaggi sotto tagliano le svolte dell'incrocio successivo. Riduci lo stacco o il contorno perché insieme restino entro { $room } cella.
hint-wall-overlap = I nastri si sovrappongono dove due trefoli passano un muro ({ $spacing } cella di distanza). Alza lo scostamento della svolta sopra { $offset } o riduci la larghezza.
history-style-width = Larghezza { $value }
history-style-gap = Stacco { $value }
history-style-cell = Dimensione cella { $value }
history-style-family = Famiglia di curve { $value }
history-style-meta-offset = Scostamento della svolta { $value }
history-style-slide = Scorrimento degli incroci { $value }
history-style-cusp = Cuspide { $value }
history-style-cusp-radius = Raggio della cuspide { $value }
history-style-cusp-segments = Segmenti della cuspide { $value }
history-style-colouring = Colorazione { $value }
history-style-colours = Colori
history-style-palette = Tavolozza { $value }
history-style-custom-palette =
    { $n ->
        [one] Tavolozza personalizzata ({ $n } colore)
       *[other] Tavolozza personalizzata ({ $n } colori)
    }
history-style-stroke = Tipo di tratto { $value }
history-style-outline = Contorno
history-style-outline-width = Spessore del contorno { $value }
history-style-line-width = Spessore della linea { $value }
history-style-background = Sfondo
history-style-construction = Impostazioni del foglio di costruzione
history-style-preset = Preimpostazione di stile { $name }
history-style-reset = Stile ripristinato

## View switcher

view-options = Opzioni della vista
view-forces-true = Sempre disegnata esatta: gli stacchi sotto gli incroci sono vera geometria.
view-true-badge = Esatto
view-mode-painted = Disegno: dipinto
view-mode-true = Disegno: esatto
view-keys = Quando la tela ha il focus, i tasti 1–4 cambiano vista.
skeleton-break = Interrompi agli stacchi
skeleton-width = Spessore della linea (mm)
xray-hidden = Passaggi nascosti
xray-dashed = Tratteggiati
xray-translucent = Traslucidi
xray-opacity = Opacità (%)
construction-dots = Punti
construction-breaks = Segni di rottura
construction-bands = Nastri
construction-cell-lines = Linee delle celle
construction-grey = Grigio (%K)
construction-note = Le impostazioni di costruzione fanno parte dello stile (si possono annullare).

## Export dialog

export-purpose = Scopo
purpose-screen = Schermo
purpose-print = Stampa
export-format = Formato
format-svg = SVG
format-png = PNG
format-pdf = PDF tramite Stampa…
pdf-size-title = Scegli le dimensioni del motivo da stampare
pdf-screen = Motivo attuale: { $size }
pdf-saved = Dimensioni di stampa salvate: { $size }
pdf-use-screen = Usa le dimensioni attuali del motivo
pdf-use-print = Mantieni le dimensioni di stampa
output-analysis = Apri Analisi
export-size = Dimensione
size-as-designed = Come disegnato
size-longest = Lato più lungo
size-by = Misura per
size-grid = Griglia di costruzione
size-artwork = Motivo finito
size-ribbon = Motivo finito · bordi dei nastri
size-frame = Cornice inclusa
size-grid-longest = Griglia · lato più lungo
size-artwork-longest = Motivo · lato più lungo
size-unreachable = Il motivo non entra. Aumenta la lunghezza o riduci il margine.
proof-last-valid = Anteprima precedente. Correggi i campi evidenziati per verificare le nuove dimensioni.
proof-invalid = Controlla le impostazioni evidenziate
proof-retained = Il documento conserva le impostazioni di stampa alla chiusura della finestra.
hint-break-touch = Tocca un punto di perno per cambiare la rottura. Trascina per dipingere.
size-cell = Dimensione cella
export-size-value = Lunghezza
export-size-note = Le dimensioni fisiche richiedono un'unità: 89 mm, 3,5 pollici.
export-dimensions = { $w } × { $h } { $unit }
export-dpi = Risoluzione (DPI)
export-dpi-error = Inserisci una risoluzione da 36 a 1200 DPI.
export-px = { $w } × { $h } px
export-background = Sfondo
bg-style = Dallo stile
bg-transparent = Trasparente
bg-colour = Colore
export-view = Vista
export-embed = Incorpora il documento (il file si riapre in Knotwork Studio)
export-underlay = Includi l'immagine di sfondo (l'immagine di riferimento sotto il nodo)
export-underlay-svg-only = L'immagine di sfondo si può includere solo nelle esportazioni SVG.
export-filename = Nome del file
export-copy-svg = Copia SVG
export-copy-svg-text = Copia il codice SVG
export-copy-png = Copia PNG
export-do = Esporta
export-cancel = Annulla
export-open-print = Apri Stampa…
export-busy = Esportazione…
art-out = Altri formati
art-out-do = Salva questo formato
art-out-psd = PSD a livelli (Procreate, Photoshop)
art-out-layers-zip = Livelli PNG (zip)
art-out-wall = Anteprima: muro dipinto
art-out-stitched = Anteprima: punto croce
art-out-engraved-wood = Anteprima: legno intagliato
art-out-engraved-metal = Anteprima: metallo inciso
art-out-gif = Animazione: GIF (incrocio per incrocio)
art-out-apng = Animazione: APNG (filo per filo)
art-out-thermal-300 = Stencil termico, 300 dpi (specchiato)
art-out-thermal-203 = Stencil termico, 203 dpi (specchiato)
export-saved = Salvato in { $name }
export-downloaded = { $name } scaricato
export-copied = Copiato negli appunti
export-failed = Esportazione non riuscita: { $msg }
export-preview = Anteprima

## Print dialog

print-sheet = Foglio
sheet-design = Disegno
sheet-transfer = Foglio di trasferimento
sheet-dot-grid = Griglia di punti
print-paper = Carta
paper-a5 = A5
paper-a4 = A4
paper-a3 = A3
paper-letter = Letter
paper-legal = Legal
paper-tabloid = Tabloid
paper-custom = Personalizzata
print-custom-size = Formato personalizzato
print-custom-w = Larghezza della carta
print-custom-h = Altezza della carta
print-transfer-preset = Preimpostazione foglio di trasferimento
    .tooltip = Bordi del nastro a 0,35 mm con tacche di arresto, per ricalcare o trasferire con il ferro
print-dot-grid-note = Punti primari agli angoli delle celle, punti secondari al centro delle celle e una barra di 10 mm per controllare la stampa.
print-unsupported = la stampa non è disponibile qui; usa Scarica PDF
print-orientation = Orientamento
orientation-portrait = Verticale
orientation-landscape = Orizzontale
print-margin = Margine
print-mm-min = Inserisci una lunghezza di almeno { $min } mm.
print-invalid-fields = Correggi i campi di Stampa evidenziati prima di continuare.
print-scale = Scala
print-scale-locked = 100 % (dimensione reale)
print-scale-note = Knotwork Studio non ridimensiona mai una stampa; scegli invece un formato di carta o la suddivisione in pagine.
print-tiling = Suddividi su più pagine
print-overlap = Sovrapposizione
print-crop-marks = Segni di taglio
print-registration = Tacche di registro
print-scale-bar = Barra di scala ({ $length } mm)
print-mirror = Specchia (trasferimento a caldo)
print-view = Vista
print-construction = Linee di costruzione
construction-grey-15 = Grigio K 15 %
construction-grey-25 = Grigio K 25 %
construction-npb = Blu non fotografico
print-transfer-lines = Linee
transfer-edges = Solo bordi
transfer-centreline = Solo linea mediana
transfer-both = Bordi e linea mediana
print-line-weight = Spessore della linea
print-ticks = Tacche di arresto
print-caption = Didascalia dei conteggi
print-pitch = Passo dei punti
print-grid-size = Griglia { $cols } × { $rows } celle
print-pages =
    { $n ->
        [one] { $n } pagina
       *[other] { $n } pagine
    }
print-tiles = { $cols } × { $rows } pagine
print-page-map = più una mappa delle pagine
print-page-map-heading = Mappa delle pagine
print-fits = Sta in una pagina
print-drawn = Disegno { $w } × { $h } { $unit }
print-at-100 = Stampa al 100 % / dimensione reale — non «adatta alla pagina». La barra sulla pagina deve misurare { $length } mm.
    .pdf = Stampa al 100 % / dimensione reale - non adattare alla pagina
print-do = Stampa
print-download = Scarica PDF
print-busy = Creazione del PDF…
print-sent = Inviato alla finestra di stampa.
print-opened-viewer = Il PDF si è aperto in un visualizzatore; stampalo da lì al 100 %.
print-inline-note = Questo browser apre il PDF in una nuova scheda; stampa da lì al 100 %.
print-issues = Problemi
print-no-issues = ✓ Nessun problema
print-summary-errors = ● { $errors ->
        [one] { $errors } errore
       *[other] { $errors } errori
    } · { $warnings ->
        [one] { $warnings } avviso
       *[other] { $warnings } avvisi
    }
print-failed = Impossibile creare il PDF: { $msg }
print-preview = Prima pagina
fab-c05-page-fit = Il disegno ({ $w } × { $h }) non sta nella pagina ({ $avail_w } × { $avail_h }).
fab-c05-paper-too-small = La carta è troppo piccola per riquadri con questa sovrapposizione.
fab-c05-too-many-pages = Si stamperebbero più di 1000 pagine.
fab-c05-many-pages = Si stampano oltre 100 pagine; è consigliabile una carta più grande.
fab-s12-validity = Il nodo è { $validity }; viene stampato come disegnato.
fab-t01-fill = { $count } tracciati pieni su un foglio di trasferimento.
fab-t01-line-weight = Uno spessore di linea non è 0,25, 0,35 o 0,5 mm.
fab-fix-enable-tiling = Attiva la suddivisione
fab-fix-choose-paper = Scegli una carta più grande ({ $paper })
fab-fix-rotate-to-fit = Ruota
fab-note-mirrored = Specchiato per il trasferimento a caldo.
fab-note-tiled = Suddiviso su più pagine con sovrapposizione.
fab-note-forced = Esportato nonostante gli errori.
fab-c05-thermal-width = Il disegno misura { $w } trasversalmente all'avanzamento; la larghezza stampabile di { $media } è { $avail_w }.
fab-t01-thermal-thin = Linee di { $line } potrebbero non trasferirsi dalla carta termica a { $dpi } dpi (almeno { $min }).
fab-note-thermal-rotated = Ruotato di 90° per seguire l'avanzamento.
fab-note-thermal-split = Diviso in pezzi sovrapposti; allinea le tacche di registro.
fab-note-thermal-dpi = Stampa al 100 % sulla stampante termica alla risoluzione del PNG.
worksheet-grid-too-large = La griglia non sta a questo passo: al massimo { $max_cols } × { $max_rows } celle.
dotgrid-name = Nome
dotgrid-date = Data
dotgrid-check-bar = 10 mm - misura per controllare che la stampa sia a grandezza reale
label-scale-bar = {"{"}n{"}"} mm
