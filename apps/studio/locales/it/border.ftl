# DRAFT — machine-assisted, awaiting native review
# Fregi e capsule: Documento ▸ Nuovo ▸ Fregio, la parte Fregio
# del pannello Disegno, libreria e posizionamenti delle capsule, terminazioni.

## Document ▸ New ▸ Border
doc-new-border = Nuovo fregio…
new-border = Fregio
new-border-note = Un fregio è una striscia di intreccio lungo un percorso: un modulo ripetuto, con moduli d'angolo agli angoli. I percorsi a spezzata e chiusi si disegnano sull'area di disegno dopo Crea.
source-border = Fregio { $kind }, { $repeats } moduli, { $corners ->
    [one] { $corners } angolo
   *[other] { $corners } angoli
}

## Path
border-title = Fregio
border-path = Percorso
border-path-straight = Diritto
border-path-rectangle = Rettangolo
border-path-polyline = Spezzata
border-path-closed = Percorso chiuso
border-length = Lunghezza (celle)
border-rect-w = Larghezza (celle)
border-rect-h = Altezza (celle)
border-path-length = Linea mediana { $cells } celle = { $mm } mm
border-points = { $n ->
    [one] { $n } punto, disegnato sull'area di disegno
   *[other] { $n } punti, disegnati sull'area di disegno
}
border-draw-note = Clicca dei punti sull'area di disegno dopo Crea; Invio termina.
border-draw-help = Clicca per aggiungere un punto (agganciato a mezze celle); clicca il primo punto di un percorso chiuso, premi Invio o fai clic destro per terminare; Backspace toglie l'ultimo punto; Esc mantiene il vecchio percorso.
border-drawing = Disegno del percorso: { $n ->
    [one] { $n } punto
   *[other] { $n } punti
}
border-path-finish = Termina il percorso
border-path-undo = Togli l'ultimo punto
border-path-cancel = Annulla
border-redraw = Ridisegna il percorso sull'area di disegno

## Unit and Corner unit
border-unit = Modulo
border-unit-source = Il modulo è
border-unit-inline = una griglia modificata qui
border-unit-capsule = Capsula «{ $id }»
border-unit-cols = Lunghezza del modulo (celle)
border-unit-rows = Larghezza del fregio (celle)
border-unit-editor = Modulo: clicca un perno per cambiarne la rottura
border-corner-editor = Modulo d'angolo: clicca un perno per cambiarne la rottura
border-unit-note = Lo strumento Rottura modifica il modulo attraverso qualunque ripetizione: ogni ripetizione cambia con esso.
border-unit-clear = Cancella
border-mask-mode = Maschera celle
border-cell-aria = riga { $row }, colonna { $col }: { $masked ->
    [true] mascherata
   *[false] attiva
}
border-pivot-aria = riga { $row }, colonna { $col }: { $brk }
border-corner = Stile degli angoli
border-corner-plait = Treccia
border-corner-mitre = Ugnatura
border-corner-bend = Curva
border-corner-unit = Modulo d'angolo
border-corners = { $n ->
    [0] Nessun modulo d'angolo su questo percorso.
    [one] { $n } modulo d'angolo su questo percorso.
   *[other] { $n } moduli d'angolo su questo percorso.
}

## Fit and repeats
border-fit = Adattamento
border-fit-policy = Regola di adattamento
border-fit-stretch = Allunga i moduli
border-fit-spacer = Mantieni i moduli, lascia un distanziale
border-fit-exact = Solo riempimenti esatti
border-fit-tolerance = Tolleranza (%)
border-fit-current = Ora { $n } moduli, allungati del { $stretch } %.
border-fit-candidates = Adattamenti possibili
border-fit-auto = Adattamento migliore (automatico)
border-fit-row = { $repeats } moduli, allungamento { $stretch } %: un modulo di { $unit } mm su { $length } mm
border-repeats = Ripetizioni
border-ends = Estremità aperte
border-end-start = Inizio
border-end-end = Fine
border-ends-note = Senza terminazione i fili tornano indietro all'estremità.

## Terminations
termination-none = Nessuna (torna indietro)
termination-point = Punta
termination-loop = Asola
termination-merge = Unione
termination-zoomorph = Zoomorfo
termination-glyph = Glifo

## Errors
border-err-range = Le dimensioni devono stare tra 1 e 24 celle per il modulo ed essere positive per il percorso.
border-err-points = Disegna almeno due punti (tre per un percorso chiuso).
border-err-core = Questo fregio non si può costruire: { $msg }

## History
history-border-path = Percorso del fregio modificato
history-border-unit-size = Modulo ridimensionato a { $cols } × { $rows }
history-border-unit-source = Sorgente del modulo modificata
history-border-corner = Stile degli angoli: { $corner ->
    [plait] Treccia
    [mitre] Ugnatura
    [bend] Curva
   *[unit] Modulo d'angolo
}
history-border-fit = Regola di adattamento modificata
history-border-repeats = { $n ->
    [0] Ripetizioni: adattamento migliore
   *[other] Ripetizioni: { $n }
}
history-border-end = Estremità del fregio modificata
history-border-unit = Rottura del modulo modificata
history-border-mask = Maschera del modulo modificata
history-border-clear = Modulo cancellato

## Announcements
a11y-path-started = Disegno di un percorso del fregio: clicca dei punti sull'area di disegno, Invio termina.
a11y-path-point = { $n ->
    [one] { $n } punto
   *[other] { $n } punti
}
a11y-path-cancelled = Disegno del percorso annullato; il fregio mantiene il suo percorso.
border-unit-to-capsule = Salva il modulo come capsula

## Capsules
capsule-title = Capsule
capsule-make = Crea una capsula dalla selezione
    .tooltip = Le celle selezionate, con le loro rotture, diventano una capsula; le sue porte sono i lati rivolti verso il resto della griglia o verso un bordo aperto
capsule-make-help = Seleziona delle celle con lo strumento Seleziona per farne una capsula.
capsule-library = Libreria di capsule
capsule-library-empty = Ancora nessuna capsula in questo documento.
capsule-thumb-alt = Capsula «{ $id }»
capsule-rename = Nome della capsula «{ $id }»
capsule-size = { $cols } × { $rows } celle, { $ports ->
    [one] { $ports } porta
   *[other] { $ports } porte
}
capsule-place = Posiziona
capsule-delete = Elimina
capsule-placing = Posizionamento di «{ $id }»
capsule-placing-help = Muoviti sull'area di disegno e clicca per posizionarla; le sue porte si collegano ai monconi del bordo aperto della griglia (o di un'altra capsula) che toccano. R ruota, M specchia, Esc o clic destro smette.
capsule-turn = Ruota di 90°
capsule-mirror = Specchia
capsule-placements = Capsule posizionate
capsule-placement = «{ $id }» in riga { $row }, colonna { $col }, { $deg }°{ $mirror ->
    [true] , specchiata
   *[false] {""}
}
capsule-move-left = Sposta di una cella a sinistra
capsule-move-up = Sposta di una cella in alto
capsule-move-down = Sposta di una cella in basso
capsule-move-right = Sposta di una cella a destra
capsule-remove = Rimuovi
capsule-ports = Porte: { $joined } di { $ports } collegate
capsule-port-join = Come è collegata la porta { $port }
capsule-join-straight = Diritta (i fili passano)
capsule-join-sealed = Chiusa (un muro)
capsule-port-open = non collegata: esce
capsule-turned-over = Questo posizionamento è specchiato, quindi il suo intreccio è l'immagine rovesciata.
capsule-err-grid = Le capsule si creano da disegni su griglia e vi si posizionano.
capsule-err-empty = Prima seleziona delle celle.
capsule-err-id = Quel nome è vuoto o già usato.
capsule-err-in-use = Il fregio usa questa capsula come modulo.
capsule-err-unknown = Capsula inesistente.
capsule-err-core = La capsula non può andare lì: { $msg }

## History (Capsules)
history-capsule-make = Capsula «{ $id }» creata
history-capsule-rename = Capsula rinominata «{ $id }»
history-capsule-delete = Capsula «{ $id }» eliminata
history-capsule-place = Capsula «{ $id }» posizionata
history-capsule-turn = Capsula posizionata ruotata
history-capsule-mirror = Capsula posizionata specchiata
history-capsule-move = Capsula posizionata spostata
history-capsule-remove = Capsula posizionata rimossa
history-capsule-join = Collegamento della porta modificato

## Announcements (Capsules)
a11y-capsule-placing = Posizionamento di una capsula: clicca sull'area di disegno, R ruota, M specchia, Esc smette.

## The Cut tool's Terminations (sandbox)
cut-kind = Lo strumento Taglia crea
cut-zoomorph-note = Entrambe le estremità del taglio ricevono il glifo, adattato alla larghezza del nastro e tenuto diritto; Specchia lo capovolge. I pacchetti di motivi aggiungono le proprie teste (heads/*.json).
cut-merge-first = Unione: clicca la prima estremità.
cut-merge-second = Unione: ora clicca la seconda estremità (clicca di nuovo la prima per annullare).
cut-refused = Quella terminazione è rifiutata: { $msg }
history-termination = { $kind ->
    [loop] Terminazione ad asola aggiunta
    [merge] Terminazione di unione aggiunta
    [zoomorph] Terminazione zoomorfa aggiunta
   *[other] Terminazione aggiunta
}
a11y-termination = { $kind ->
    [loop] Terminazione ad asola aggiunta
    [merge] Estremità unite
    [zoomorph] Terminazione zoomorfa aggiunta
   *[other] Terminazione aggiunta
}; { $strands }
a11y-merge-first = Prima estremità scelta; clicca la seconda per unirle.
a11y-merge-cancelled = Unione annullata.

## Polar and lattice resize
history-resize-source = Ridimensionato a { $a } × { $b }
