# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — grafo libero, sandbox, spiegazione della validità e riproduzione
# della costruzione, italiano. Termini secondo
# GLOSSARY.md. `$state` è uno stato dello spigolo: cross | flip | wall-along | wall-across.

## Free-graph tools

tool-add-vertex = Aggiungi vertice
    .touch = Tocca uno spazio vuoto per posizionare un vertice.
    .tooltip = Clicca uno spazio vuoto per mettere un vertice (V)
tool-edge-chain = Catena di spigoli
    .touch = Tocca i vertici per collegarli o uno spazio vuoto per aggiungerne uno. Per finire, tocca «Chiudi la catena di spigoli».
    .tooltip = Clicca i vertici uno dopo l'altro per tracciare spigoli; clicca uno spazio vuoto per un nuovo vertice; Esc chiude la catena (E)
tool-edge-state = Stato dello spigolo
    .touch = Tocca uno spigolo per cambiarne lo stato.
    .tooltip = Clicca uno spigolo per cambiarne lo stato: Incrocia, Muro lungo, Muro trasversale (anche Inverti nella sandbox); Maiusc inverte l'ordine (T)
tool-move = Sposta
    .touch = Trascina un vertice per spostarlo.
    .tooltip = Trascina un vertice; le frecce spostano il vertice attivo di 1 mm, con Maiusc di 10 mm (O)
tool-pin = Fissa
    .touch = Tocca un vertice per fissarlo o liberarlo. I vertici fissi restano al loro posto durante il rilassamento.
    .tooltip = Clicca un vertice per fissarlo, così Distendi lo lascia al suo posto (K)
free-panel = Grafo libero
free-counts = { $vertices ->
        [one] { $vertices } vertice
       *[other] { $vertices } vertici
    }, { $edges ->
        [one] { $edges } spigolo
       *[other] { $edges } spigoli
    }
free-relax = Distendi
    .tooltip = Distribuisci in modo uniforme i vertici non fissati senza cambiare il nodo (Maiusc+R)
free-snap = Aggancia a 5 mm
free-show-graph = Mostra il grafo
free-pin = Fissa il vertice
free-unpin = Sblocca il vertice
free-delete = Elimina
free-end-chain = Chiudi la catena di spigoli
free-focus-none = Niente in evidenza — premi ] per il primo vertice.
free-focus-vertex = Attivo: vertice { $n }
free-focus-edge = Attivo: spigolo { $n }
free-keys = Tasti
free-keys-help = ] e [ spostano il focus tra vertici e spigoli; Invio applica lo strumento; A aggiunge un vertice al centro; C collega il vertice attivo alla catena di spigoli; le frecce spostano un vertice; Canc elimina; Maiusc+R distende; il clic destro elimina.
free-refuse-crosses = Non tracciato: lo spigolo incrocerebbe un altro spigolo. Knotwork Studio richiede un disegno planare.
free-refuse-through-vertex = Non tracciato: uno spigolo passerebbe per un vertice.
free-refuse-too-close = Non posizionato: troppo vicino a un altro vertice.
free-refuse-loop = Non tracciato: uno spigolo richiede due vertici diversi.
free-refuse-parallel = Non tracciato: questi due vertici hanno già tre spigoli.
free-refuse-missing = Quel vertice o spigolo non esiste più.
free-refuse-relax = Distendere farebbe incrociare spigoli o cambierebbe il nodo; non si è mosso nulla. Prima fissa o sposta un vertice.
status-free-vertex = Vertice { $n }{ $pinned ->
        [true] {" "}(fissato)
       *[false] {""}
    }
status-free-edge = Spigolo { $n } · { $state ->
        [cross] Incrocia
        [flip] Inverti
        [wall-along] Muro lungo
       *[wall-across] Muro trasversale
    }

## History labels

history-free-add-vertex = Vertice { $n } aggiunto
history-free-add-edge = Spigolo dal vertice { $a } al vertice { $b }
history-free-state = Spigolo { $n }: { $state ->
        [cross] Incrocia
        [flip] Inverti
        [wall-along] Muro lungo
       *[wall-across] Muro trasversale
    }
history-free-move = Vertice { $n } spostato
history-free-pin = Vertice { $n } { $pinned ->
        [true] fissato
       *[false] sbloccato
    }
history-free-delete-vertex = Vertice { $n } eliminato
history-free-delete-edge = Spigolo { $n } eliminato
history-free-relax = { $n ->
        [one] { $n } vertice disteso
       *[other] { $n } vertici distesi
    }
history-flip = { $on ->
        [true] Inversione
       *[false] Inversione tolta
    } all'incrocio { $n }
history-cut = { $on ->
        [true] Filo tagliato
       *[false] Taglio tolto
    }
history-fix-remove-flip = Togli l'inversione all'incrocio { $n }
history-fix-remove-all-flips = Togli tutte le inversioni
history-fix-move-termination = Sposta la terminazione di un passaggio (filo { $n })
history-fix-make-plain = Rendi l'intreccio semplice

## Announcements

a11y-free-vertex = Vertice { $n } aggiunto; { $strands }
a11y-free-edge = Spigolo dal vertice { $a } al vertice { $b }; { $strands }
a11y-free-state = Spigolo { $n }: { $state ->
        [cross] Incrocia
        [flip] Inverti
        [wall-along] Muro lungo
       *[wall-across] Muro trasversale
    }; { $strands }
a11y-free-moved = Vertice { $n } spostato; { $strands }
a11y-free-pin = Vertice { $n } { $pinned ->
        [true] fissato
       *[false] sbloccato
    }
a11y-free-deleted-vertex = Vertice { $n } eliminato; { $strands }
a11y-free-deleted-edge = Spigolo { $n } eliminato; { $strands }
a11y-free-chain-start = Catena di spigoli dal vertice { $n }; scegli il vertice successivo
a11y-free-chain-end = Catena di spigoli chiusa
a11y-free-focus-vertex = Vertice { $n }, { $degree ->
        [one] { $degree } spigolo
       *[other] { $degree } spigoli
    }{ $pinned ->
        [true] , fissato
       *[false] {""}
    }
a11y-free-focus-edge = Spigolo { $n } dal vertice { $a } al vertice { $b }: { $state ->
        [cross] Incrocia
        [flip] Inverti
        [wall-along] Muro lungo
       *[wall-across] Muro trasversale
    }
a11y-free-no-focus = Grafo libero: niente in evidenza
a11y-free-relaxed = { $n ->
        [one] { $n } vertice disteso
       *[other] { $n } vertici distesi
    }; { $strands }
a11y-free-relax-none = Distendi: niente da spostare
a11y-canvas-summary-free = Grafo libero, { $vertices ->
        [one] { $vertices } vertice
       *[other] { $vertices } vertici
    }, { $edges ->
        [one] { $edges } spigolo
       *[other] { $edges } spigoli
    }; { $strands }; { $validity }
a11y-sandbox = Sandbox { $on ->
        [true] attiva: strumenti Inverti e Taglia disponibili
       *[false] disattiva
    }
a11y-flip = Incrocio { $n } { $on ->
        [true] invertito
       *[false] non più invertito
    }; { $strands }
a11y-cut = { $on ->
        [true] Filo tagliato
       *[false] Taglio tolto
    }; { $strands }
a11y-located-crossing = Incrocio { $n } selezionato
a11y-located-strand = Filo { $n } selezionato
a11y-playback-step = Passo { $n } di 8: { $title }

## Sandbox

sandbox = Sandbox
sandbox-toggle = Sandbox: Inverti e Taglia
    .tooltip = Sblocca le inversioni dei singoli incroci e le terminazioni; il pannello Validità spiega cosa fanno
sandbox-help = Inverti capovolge un incrocio; Taglia termina un filo con una terminazione. Entrambi vengono segnalati, mai vietati.
sandbox-keys = Tasti: I inverte l'incrocio sotto il cursore, U taglia lì (grafo libero: I e X sullo spigolo attivo).
tool-flip = Inverti
    .touch = Tocca un incrocio per cambiare il filo che passa sopra.
    .tooltip = Clicca un incrocio per invertirne sopra/sotto (sandbox)
tool-cut = Taglia
    .touch = Tocca un filo tra due incroci per tagliarlo. Tocca di nuovo il taglio per rimuoverlo.
    .tooltip = Clicca un filo tra due incroci per terminarlo con una terminazione; clicca di nuovo il taglio per toglierlo (sandbox)

## Validity explanation

panel-validity = Validità
validity-heading = Validità
validity-aria-label = Validità: { $validity }
validity-crossings = Incroci che rompono l'alternanza
validity-strands = Fili aperti
validity-chip-crossing = Incrocio { $n }
validity-chip-strand = Filo { $n }
validity-chip-odd = A { $passes } passaggi di distanza
validity-fixes = Correzioni
fix-remove-flip = Togli l'inversione
fix-remove-all-flips = Togli tutte le inversioni ({ $n })
fix-move-termination = Sposta la terminazione di un passaggio
fix-make-plain = Rendi l'intreccio semplice
validity-why-not-global-flip = Inverti tutto inverte tutti gli incroci insieme, quindi gli incroci che non alternano continuano a non alternare: non può ripristinare l'alternanza. Togli le inversioni o rendi l'intreccio semplice.
    .summary = Perché non Inverti tutto?
explain-break-removal = Togliere questa rottura { $delta ->
        [-1] unirebbe due fili
        [1] dividerebbe un filo
       *[0] lascerebbe il numero invariato
    }.

## Construction playback

playback-open = Riproduzione
    .tooltip = Riproduzione della costruzione: gli otto passi di Bain, dai punti al nodo finito
playback-title = Riproduzione della costruzione
playback-grid-only = La riproduzione della costruzione richiede un disegno su griglia.
playback-stage-aria = passo di costruzione
playback-step-of = Passo { $n } di 8: { $title }
playback-controls = Controlli di riproduzione
playback-play = Riproduci
playback-pause = Pausa
playback-prev = Passo precedente
playback-next = Passo successivo
playback-scrub = Passo
playback-speed = Velocità
playback-loop = Ripeti
playback-reduced = Il movimento ridotto è attivo: usa Passo successivo e Passo precedente.
construction-step-1 = Punti
construction-step-1-caption = Metti un punto primario in ogni angolo di cella e un punto secondario al centro di ogni cella.
construction-step-2 = Diagonali
construction-step-2-caption = Unisci i punti medi dei lati di ogni cella con diagonali a 45°: un rombo in ogni cella.
construction-step-3 = Prolunga
construction-step-3-caption = Prolunga le diagonali oltre il bordo del pannello finché si incontrano in punte.
construction-step-4 = Cuspidi
construction-step-4-caption = Unisci le punte con nastri di larghezza costante, formando cuspidi; le cuspidi verso gli angoli sono appuntite.
construction-step-5 = Cancella i punti
construction-step-5-caption = Cancella i punti: restano solo i nastri.
construction-step-6 = Intreccia
construction-step-6-caption = A ogni incrocio interrompi un nastro, alternando sopra e sotto man mano.
construction-step-7 = Ripulisci
construction-step-7-caption = Togli tutte le linee guida: ecco la treccia.
construction-step-8 = Rotture
construction-step-8-caption = Rompi la treccia nei perni scelti: ogni filo torna indietro invece di incrociare.
