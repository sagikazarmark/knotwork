# DRAFT — machine-assisted, awaiting native review
# Finestra Esporta (fabbricazione), messaggi fab-*, procedure guidate, guide e misura.

## Purposes
purpose-transfer = Foglio di trasferimento
purpose-cut-stencil = Stencil tagliato
purpose-laser = Laser
purpose-plotter = Plotter
purpose-cnc = CNC
purpose-solid = Solido (3D)
purpose-chart = Schema (tessile)
export-purpose-later = { $purpose } (in arrivo)

## Profile, Material, Tool
export-profile = Profilo
export-material = Materiale
export-tool = Utensile
export-tool-none = Nessun utensile
export-gate-never-laser = mai al laser (PVC)
export-gate-laser-only = solo laser
export-gate-thickness = spessore { $t } mm, la macchina accetta { $max } mm
confidence-verified = Verificato
confidence-supported = Documentato
confidence-convention = Consueto
confidence-unverified = Non verificato
export-tested-by = provato da { $who } il { $date }
export-untested = non provato da te
export-min-bridge = ponte minimo { $mm }
format-dxf = DXF

## Cut stencil settings
export-frame-margin = Margine della cornice
export-frame-margin-note = Almeno 10 mm; 15 mm è il valore predefinito.
export-tracing-tool = Ricalcato con
tracing-pencil05 = Matita 0,5 mm
tracing-pencil07 = Matita 0,7 mm
tracing-fineliner04 = Fineliner 0,4 mm
tracing-paint = Pennello, rullo o spray
export-pencil-offset = Scostamento matita
export-calibrate = Calibra…
export-tear-test = Prova di strappo…
export-registration = Registro
registration-crosshair = Fessure a croce
registration-tick = Fori per tacche a matita
registration-none = Nessuno
export-registration-pair = Tacche senza ripetizione
export-repeat = Lunghezza della ripetizione
export-flip-set = Serie capovolta
export-two-layer = Serie a due strati (sopra e sotto)
export-mat-tiling = Suddividi sul tappetino
export-stencil-edits =
    { $n ->
        [one] { $n } modifica dello stencil da una correzione
       *[other] { $n } modifiche dello stencil da correzioni
    }
export-stencil-edits-clear = Annulla le modifiche

## Laser and plotter settings
export-kerf-mode = Solco di taglio
kerf-profile-default = Predefinito del profilo ({ $mode })
kerf-baked = Incorporato nella geometria
kerf-cam = Lasciato al software di taglio
kerf-none = Nessuno
export-kerf = Larghezza del solco
export-kerf-effective = In uso: { $mode }, { $mm }
export-layers = Livelli
export-score = Incisione leggera
score-centrelines = Linee mediane
score-edges = Bordi dei nastri
score-none = Niente
export-score-under-gaps = Interrompi l'incisione leggera agli incroci sotto
export-engrave-regions = Incidi le regioni
export-engrave-parity = Quali regioni
parity-both = Tutte
parity-a = Scacchiera A
parity-b = Scacchiera B
export-engrave-ribbons = Incidi i nastri
export-laser-stencil = Stencil tagliato da parte a parte (controllo di cornice e isole)
export-plotter-mode = Funzionamento del plotter
plotter-cut = Lama (contorni dei nastri)
plotter-draw = Penna (linee mediane)
export-order = Ordine dei tracciati
order-strand = Per filo
order-layer = Come disegnato
order-inner-first = Prima l'interno
export-under-gap = Stacco sotto
export-under-gap-none = nessuno
export-pen-width = Larghezza della penna

## Preview and validation
export-preview-stencil = Anteprima — vista Anteprima stencil
export-preview-layers = Anteprima — livelli di taglio, incisione leggera e incisione
size-width-conflict = Un nastro di { $width } mm è troppo largo per una cella di { $cell } mm. Aumenta le dimensioni di uscita o riduci la larghezza in Stile.
hint-break-grid = Fai clic su un punto per deviare l’intreccio o usa le frecce e Invio.
style-preset-manage = Gestisci preimpostazioni e ripristina lo stile
proof-previous = Anteprima precedente. Le impostazioni attuali non sono ancora convalidate.
proof-failed = Uscita non disponibile. Controlla dimensioni e geometria.
proof-reset-size = Ripristina le dimensioni del disegno
proof-try-scale = Anteprima di uscita · Scala × { $factor }
proof-try-gap = Anteprima del documento · Tutti gli spazi a { $gap }
proof-occurrences = { $n } posizioni
proof-narrow-bridges = { $n } ponti sono troppo stretti
proof-all-locations = Mostra tutte le posizioni
proof-hide-locations = Nascondi posizioni
proof-locate = Individua
proof-return = Torna al problema
proof-job-only = Cambiano solo le dimensioni di uscita. Il disegno conserva le sue dimensioni.
proof-edit-style = Cambia tutti gli spazi del documento, anche per le altre uscite. Controlla la prova prima di applicare.
proof-apply-output = Applica dimensioni di uscita
proof-apply-style = Modifica documento
proof-style-changed = Stile del documento modificato.
proof-no-improvement = Il numero di errori non diminuirebbe. Prova altre dimensioni o un altro materiale.
proof-trial-failed = Impossibile generare una prova valida. Prova dimensioni maggiori o un altro materiale.
export-paths =
    { $n ->
        [one] { $n } tracciato
       *[other] { $n } tracciati
    }
export-islands =
    { $n ->
        [one] { $n } isola
       *[other] { $n } isole
    }
proof-try-margin = Anteprima con margine della cornice di { $margin }
proof-apply-margin = Applica margine della cornice
proof-margin-frame = Il lato più lungo della cornice resta invariato. Il motivo si ridimensiona per adattarsi alla cornice.
proof-margin-art = Il motivo conserva le sue dimensioni. Il bordo esterno della cornice si sposta.
proof-fab-boundary = Il motivo finito si misura sui tracciati per questo uso, senza la cornice. I tracciati di taglio e i percorsi degli utensili possono superare i bordi dei nastri indicati in Analisi.
export-narrowest-bridge = ponte più stretto { $mm }
export-validation = Verifica
export-validating-layout = Disposizione…
export-validating-checks = Verifica in corso…
export-validating-preview = Disegno dell'anteprima…
export-no-knot = Il disegno non si può intrecciare.
export-errors = Errori
export-warnings = Avvisi
export-notes = Note
export-show-location = Mostra dove si trova
export-measured = misurato { $measured }
export-measured-limit = { $measured }, limite { $limit }
export-loc-point = a { $x } × { $y } mm
export-loc-island = Isola { $id } a { $x } × { $y } mm
export-loc-bridge = Ponte all'incrocio { $id } ({ $x } × { $y } mm)
export-loc-crossing = Incrocio { $id }
export-loc-strand = Filo { $id }
export-loc-path = { $layer } tracciato { $id }
export-loc-layer = livello { $layer }
export-loc-page = pagina { $page }
export-blocked = { $errors ->
        [one] { $errors } errore blocca l'esportazione.
       *[other] { $errors } errori bloccano l'esportazione.
    }
export-force = Forza
export-force-title = Esportare nonostante questi errori?
export-force-note = Il file registra che l'esportazione è stata forzata. La macchina potrebbe produrre pezzi che cadono o si strappano.
export-force-confirm = Consenti l'esportazione con questi errori
export-do-forced = Esporta comunque
export-saved-forced = Esportato nonostante gli errori: { $name }
history-apply-fix = Correzione: { $fix }

## Words used in report messages
fab-word-window = finestra
fab-word-gap = Stacco
fab-word-cut = Taglio
fab-word-score = Incisione leggera
fab-word-engrave = Incisione
fab-word-registration = Registro

## knotwork-fab report messages
fab-c01-island = Un pezzo di { $area } cadrebbe (un'isola).
fab-c01-not-computed = Le isole non sono state calcolate per questa disposizione.
fab-c02-bridge = Il ponte { $width } è più stretto di { $required }.
fab-bridge-below = Prima dell’arrotondamento, la larghezza del ponte è appena sotto il minimo di { $required }.
fab-feature-below = Prima dell’arrotondamento, la misura di «{ $feature }» è appena sotto il minimo di { $min }.
fab-c02-not-measured = I ponti non sono stati misurati per questa disposizione.
fab-c03-feature = { $feature } misura { $width }, sotto il minimo di { $min }.
fab-c04-small-part = Un pezzo libero è più piccolo di { $min }.
fab-c05-bed-fit = Il disegno ({ $w } × { $h }) non sta in { $bed } ({ $bed_w } × { $bed_h }).
fab-c05-job-size = Il lavoro ({ $w } × { $h }) è più grande di { $bed } ({ $bed_w } × { $bed_h }).
fab-c06-open =
    { $count ->
        [one] { $count } tracciato di taglio è aperto.
       *[other] { $count } tracciati di taglio sono aperti.
    }
fab-c07-duplicate = Due segmenti di taglio si sovrappongono (un taglio doppio).
fab-c08-forbidden = Il file contiene un elemento che questo profilo rifiuta ({ $construct }).
fab-c08-stroke-as-geometry = I tratti verrebbero tagliati come contorni ({ $construct }).
fab-c09-paths = { $count } tracciati superano il limite di { $max } di questo profilo.
fab-c09-nodes = { $count } nodi superano il limite di { $max } di questo profilo.
fab-c10-empty = Non c'è niente da tagliare.
fab-c10-format-not-accepted = Questo profilo non accetta file { $format }.
fab-c10-implausible-size = Una dimensione di { $size } sembra poco plausibile; controlla le unità.
fab-c10-unit-decl = Il file { $format } non può dichiarare le sue unità per questo profilo.
fab-c11-colour-clash = Due livelli hanno lo stesso colore del livello { $layer }.
fab-c11-layer-missing = Il profilo non ha un colore per il livello { $layer }.
fab-c12-negative = Lo scostamento matita è negativo.
fab-c12-offset-refused = Uno scostamento matita di { $offset } chiuderebbe una finestra; funziona al massimo { $max }.
fab-c12-offset-too-large = Uno scostamento matita di { $offset } supera la metà dello stacco più piccolo ({ $gap }).
fab-c12-offset-with-paint = Uno scostamento matita di { $offset } è impostato per la vernice; la vernice non ne ha bisogno.
fab-s03-bridge-length = Un ponte lungo { $length } supera { $max }.
fab-s05-small-piece =
    { $count ->
        [one] { $count } sfrido è più piccolo di { $min } (lama del cutter).
       *[other] { $count } sfridi sono più piccoli di { $min } (lama del cutter).
    }
fab-s06-never-laser = { $material } non va mai tagliato al laser ({ $profile }).
fab-s06-laser-only = { $material } si taglia solo al laser, non con { $profile }.
fab-s06-thickness = { $material } è più spesso di quanto { $profile } possa tagliare.
fab-s06-clearance = { $material } è più spesso della luce dei rulli di { $profile }.
fab-s06-blade-exposure = { $material } è più spesso della sporgenza della lama di { $profile }.
fab-s06-width = Lo stencil è più largo di quanto { $profile } accetti per { $material }.
fab-s06-untested-material = { $material } non ha ancora una prova di strappo.
fab-s07-no-frame = Lo stencil non ha cornice.
fab-s07-margin = Il margine della cornice è sotto i 10 mm.
fab-s07-margin-setting = L'impostazione del margine della cornice è sotto i 10 mm.
fab-s07-marks =
    { $count ->
        [one] { $count } tacca di registro non è dentro il margine della cornice.
       *[other] { $count } tacche di registro non sono dentro il margine della cornice.
    }
fab-s09-scale-to-legal = Ingrandire il disegno di × { $s } rende validi ogni ponte e ogni dettaglio.
fab-n01-depth = Una fresa a V da { $bit }° scava a { $depth } per un nastro di { $width }.
fab-n01-depth-stock = La profondità di taglio di { $depth } lascia meno di 1 mm del materiale { $stock }.
fab-n01-inlay = Intarsio: tasca profonda { $pocket }, profondità iniziale del tassello { $start }, spazio per la colla { $gap } (nastro del tassello { $plug_width }); imposta questi valori nel percorso utensile di intarsio a V.
fab-n01-pocket-stock = La tasca dell'intarsio profonda { $depth } lascia meno di 1 mm del materiale { $stock }.
fab-n01-layers = Impossibile creare i livelli CNC: { $error }
fab-k01-width = La larghezza del nastro { $width } è più stretta di quanto lavori { $tool } ({ $min }).
fab-k01-gap = Lo stacco { $gap } è più stretto di quanto richieda { $tool } ({ $min }).
fab-k01-radius = Una curva interna di raggio { $radius } è più stretta di quanto segua { $tool } ({ $min }).
fab-c13-build = Impossibile costruire il solido: { $error }
fab-c13-manifold = La mesh non è un solido chiuso: spigoli aperti { $edges }, capovolti { $inconsistent }, vertici pizzicati { $vertices }, triangoli degeneri { $degenerate }.
fab-c13-shells = Il solido si divide in { $shells } pezzi.
fab-c13-ring-id = Il diametro interno non è quello della misura dell'anello ({ $id }).
fab-c13-ring-stretch = Il disegno è allungato del { $pct } % per girare attorno all'anello ({ $design } per { $circumference }); dimensionalo con l'anello.
fab-c13-seam = La sorgente non è avvolta: i suoi bordi si incontrano sulla giunzione dell'anello.
fab-c13-wall = La sezione è più sottile della parete minima del materiale ({ $min }).
fab-c13-wire = Il filo è più sottile del diametro minimo del materiale ({ $min }).
fab-c13-mesh = Triangoli: { $triangles }, { $volume }, sezione { $section } { $width } × { $thickness }, altezza dell'intreccio { $weave_height }.
fab-c13-weight = Circa { $grams } in questo materiale.
fab-c13-overhang = Il { $pct } % della superficie sporge di oltre 45° in questa posizione; servono supporti.
fab-c03-clearance = Un'apertura tra i fili è più stretta della luce minima del materiale ({ $min }).
fab-c03-detail = L'altezza dell'intreccio è sotto il dettaglio più piccolo del materiale ({ $min }).
fab-m01-triangles = La mesh ha più di { $max } triangoli.

## Fixes
fab-fix-scale-to-legal = Scala × { $s } a { $w } × { $h }
fab-fix-widen-gap = Allarga lo stacco a { $gap }
fab-fix-widen-gap-all = Allarga ogni stacco a { $gap }
fab-fix-add-bridge = Aggiungi un ponte ({ $width })
fab-fix-merge-island = Elimina l'isola
fab-fix-simplify = Semplifica a { $tol }
fab-fix-split-pages = Suddividi sul tappetino
fab-fix-auto-close = Chiudi i tracciati entro { $tol }
fab-fix-remove-construct = Rimuovilo
fab-fix-remove-duplicate = Rimuovi il taglio doppio
fab-fix-switch-profile = Usa { $profile }
fab-fix-switch-material = Usa { $material }
fab-fix-set-pencil-offset = Imposta lo scostamento matita a { $offset }
fab-fix-set-frame-margin = Imposta il margine della cornice a { $margin }
fab-fix-reduce-depth = Usa una fresa a V da { $bit }°
fab-fix-thicken-strand = Ispessisci il filo a { $to }
fab-fix-island-gone = Quell'isola non c'è più; nuova verifica.
fab-fix-needs-caller = Questa correzione richiede una tua scelta (profilo, materiale o posizione).
fab-fix-not-applicable = Questa correzione non si applica qui.

## Export notes
fab-note-72dpi = Silhouette Studio mantiene la dimensione solo a 72 dpi; controlla la dimensione dopo l'importazione.
fab-note-bureau-test-cut = I service fanno pagare i tagli falliti; ordina prima una piccola prova.
fab-note-dxf-size = Silhouette Studio ignora le unità DXF; controlla dopo l'importazione che 1 unità = 1 mm.
fab-note-easel-dxf = Easel richiede tracciati DXF uniti; sono uniti.
fab-note-glowforge-score = Glowforge taglia ogni tratto; imposta il livello blu su Score.
fab-note-missing-glyph = Il glifo zoomorfo { $glyph } non è installato; le sue estremità sono disegnate a punta.
fab-note-kerf-baked = Il solco di taglio è incorporato nei contorni.
fab-note-kerf-cam = Imposta nel software di taglio uno scostamento del solco di { $kerf }.
fab-note-knife-tape = Fissa con nastro i quattro lati al tappetino; larghezza massima 11 pollici.
fab-note-mat-tiled =
    { $sections ->
        [one] { $sections } sezione del tappetino, allineata con le tacche di registro.
       *[other] { $sections } sezioni del tappetino, allineate con le tacche di registro.
    }
fab-note-one-sheet = Taglia un foglio di pellicola alla volta.
fab-note-tabs = Knotwork Studio non aggiunge linguette di tenuta; sono i ponti a tenere i pezzi.
fab-note-tool-case-leather = Inumidisci il cuoio prima di lavorarlo.
fab-note-tool-oak-gap = Nella quercia tieni lo stacco ad almeno 3,5 mm.
fab-note-two-layer = Due stencil: sopra e sotto condividono le tacche di registro.
fab-note-weed-negatives = Spella le finestre tagliate prima di sollevare lo stencil.
fab-note-xtool-unverified = xTool usa la tavolozza di LightBurn; non ancora provato sull'hardware.
fab-note-casting-shrink = Il metallo fuso si ritira di circa il 3 % dopo la lucidatura; la fonderia mantiene la misura dell'anello.
fab-note-stl-units = STL non ha unità: i numeri sono millimetri.
fab-note-obj-units = OBJ non ha unità: i numeri sono millimetri (importa in scala 1 in una scena in millimetri).
fab-note-document-embedded = Il documento Knotwork è dentro il 3MF.
fab-note-inlay = Il tassello (INLAY_M) è specchiato e si trova a destra della tasca (INLAY_F).
fab-note-heightmap = Il bianco è la sommità di un passaggio sopra, il nero lo sfondo; la scala è nel testo del PNG "knot:heightmap".

## Material notes
fab-material-note-pet-100 = Il più facile da tagliare, il meno resistente; abbastanza leggero da volare col vento.
fab-material-note-pet-190 = Il predefinito per plotter; un po' meno resistente del 10 mil.
fab-material-note-pet-250 = La pellicola più usata al chiuso; i dettagli fini vengono bene.
fab-material-note-pet-360 = Rulli solo su superfici piane; non per decorazioni fini.
fab-material-note-petg-laser = Materiale laser dei service; serve una cornice.
fab-material-note-pp-sheet = Nessun dato del produttore; registra una prova di strappo prima di fidarti.
fab-material-note-ldpe = Stencil di lettere tagliati al laser; per spray.
fab-material-note-lldpe = Materiale per aerografo; rulli e pennelli sconsigliati.
fab-material-note-board = Solo laser; lascia 1 mm di respiro.
fab-material-note-vinyl = Monouso; mai al laser (PVC).
fab-material-note-card-diode = Cartoncino per laser a diodo.
fab-material-note-cast-shrink = Il metallo fuso si ritira di circa il 3 % dopo la lucidatura.

## Calibration wizards
cal-pencil-title = Calibra lo scostamento matita
cal-tear-title = Registra una prova di strappo
cal-base = Calibrazione di { $material }; il risultato viene salvato come tuo materiale.
cal-pencil-step1 = Taglia il quadrato di prova da 20 mm.
cal-download-square = Scarica il quadrato di prova (SVG)
cal-pencil-step2 = Ricalca tre volte la finestra con la tua matita.
cal-pencil-step3 = Misura il bordo esterno della grafite e inserisci le letture in mm.
cal-readings = Letture (mm)
cal-pencil-result = Scostamento matita { $mm } mm
cal-err-too-few = Inserisci almeno tre letture.
cal-err-unreadable = Una lettura non è un numero.
cal-err-spread = Le letture differiscono di più di 0,2 mm; misura di nuovo.
cal-err-no-survivor = Nessun ponte ha resistito; prova un materiale più spesso.
cal-tear-help = Taglia il campione, poi ricalca 20 volte, passa il rullo 20 volte e pulisci 5 volte. Togli la spunta a ogni ponte che si è strappato.
cal-tear-width = Larghezza del ponte
cal-tear-cell = Il ponte { $w } mm × { $l } mm ha resistito
cal-tear-result = Ponte minimo { $min }, ponte più lungo { $len }
cal-who = Provato da
cal-tool = Utensile
cal-save = Salva nei miei materiali
cal-saved = { $material } salvato
cal-save-failed = Impossibile salvare le impostazioni di fabbricazione: { $msg }
cal-download-preset = Scarica il file del materiale

## Fit wizards
fit-field-open = Adatta a un campo…
fit-length-open = Adatta a una lunghezza…
fit-field-title = Adatta a un campo
fit-length-title = Adatta a una lunghezza
fit-field-width = Larghezza del campo
fit-field-height = Altezza del campo
fit-margin = Margine
fit-keep-cell = Mantieni la dimensione della cella
fit-field-row = { $cols } × { $rows } celle da { $cell }: { $w } × { $h } mm, gioco { $slack }
fit-length-strip = { $border }: il percorso è scalato alla lunghezza utile con la dimensione di cella dello stile e il numero di ripetizioni è fisso.
fit-length-target = Lunghezza
fit-length-excluded = Escluso (fibbia, fori)
fit-length-stretch = Allungamento (%)
fit-length-row = { $repeats } ripetizioni ({ $cells } celle) da { $cell }, allungamento { $stretch } %: { $length }
fit-length-spacer = e un distanziale di { $mm }
fit-intent = Ridimensionare la griglia può modificare l’intreccio e rimuovere le rotture esterne. Per cambiare solo le dimensioni, usa Stampa o Esporta.
fit-positive = { $field } deve essere maggiore di 0 mm.
fit-nonnegative = { $field } deve essere di almeno 0 mm.
fit-invalid-stretch = Inserisci una percentuale numerica di allungamento.
fit-current = Attuale
fit-proposed = Proposta
fit-breaks = Rotture: { $n }
fit-cell = Cella: { $cell }
fit-slack = Gioco: { $slack }
fit-show-all = Mostra tutte le { $count } dimensioni
fit-none = Non c'è nulla che vada bene; prova un campo più grande o un margine più piccolo.
fit-apply = Applica
history-fit-field = Adattato a un campo: { $cols } × { $rows }
history-fit-length = Adattato a una lunghezza: { $repeats } ripetizioni

## Tool-aware warnings (Style panel)
tool-ok = Il disegno è adatto a questo utensile.

## Guides, dimensions and measure
tool-measure = Misura
    .tooltip = Trascina per misurare una distanza e un angolo in mm
guides-title = Guide
guides-dimensions = Quote
guides-snap = Aggancia a perni e punti
guides-help = Trascina una guida fuori da un righello; riportala sul righello o fai doppio clic per rimuoverla.
guide-x = Guida verticale a { $pos }
guide-y = Guida orizzontale a { $pos }
guide-tooltip = Guida a { $pos }: trascina per spostarla, doppio clic per rimuoverla
guide-remove = Rimuovi la guida
guide-axis = Direzione della guida
guide-axis-x = Verticale
guide-axis-y = Orizzontale
guide-position = Posizione della guida (mm)
guide-add = Aggiungi una guida
guides-clear = Cancella le guide
snap-primary-dot = punto primario
snap-secondary-dot = punto secondario
snap-pivot = perno
measure-label = { $length } · { $angle }°
measure-readout = Misura: { $m }
measure-clear = Cancella
a11y-guide-added = Guida aggiunta a { $pos }
a11y-guide-removed = Guida rimossa
