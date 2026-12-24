# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — penna e tocco, immagine di sfondo, livelli, copia e incolla,
# impostazioni per elemento, sorgenti polari e reticoli, italiano. Termini secondo GLOSSARY.md.

## Copy and paste

ui-edit = Modifica
ui-copy = Copia
ui-cut = Taglia
ui-paste = Incolla
clip-selected = { $n ->
        [one] { $n } perno o cella selezionato
       *[other] { $n } perni e celle selezionati
    }
clip-help = Seleziona perni e celle con lo strumento Seleziona, poi Copia (Mod+C); Incolla (Mod+V) li mette al puntatore o al cursore del perno, in questo o in un altro documento.
clip-nothing = Niente da copiare: prima seleziona perni o celle.
clip-empty = Niente da incollare: prima copia una parte di un disegno.
clip-family = Questo pezzo viene da un reticolo di altra forma e non si può incollare qui.
clip-outside = Nessuna parte del pezzo cade sul disegno in quel punto.
clip-no-pivots = Un grafo libero non ha perni su cui incollare rotture.
history-clip-cut = { $n ->
        [one] { $n } elemento tagliato
       *[other] { $n } elementi tagliati
    }
history-paste = { $n ->
        [one] { $n } elemento incollato
       *[other] { $n } elementi incollati
    }
a11y-copied = { $count ->
        [one] { $count } elemento copiato
       *[other] { $count } elementi copiati
    }
a11y-clip-cut = { $count ->
        [one] { $count } elemento tagliato
       *[other] { $count } elementi tagliati
    }; { $strands }
a11y-pasted = { $count ->
        [one] { $count } elemento incollato
       *[other] { $count } elementi incollati
    }; { $strands }

## Context menu (right-click; long press)

ctx-title = Azioni qui
ctx-strand-colour = Colore del filo…
ctx-clear-break = Cancella questa rottura
ctx-paste-here = Incolla qui

## Layers

layers-title = Livelli
layers-name = Livello
layers-visible = Visibile
layers-locked = Bloccato
layers-visible-of = { $layer } visibile
layers-locked-of = { $layer } bloccato
layer-underlay = Immagine di sfondo
layer-knot = Nodo
layer-construction = Costruzione
layer-guides = Guide
layer-locked-knot = Il livello Nodo è bloccato: sbloccalo in Livelli per modificarlo.
layer-locked-guides = Il livello Guide è bloccato: sbloccalo in Livelli per spostare le guide.
a11y-layer-shown = { $layer } mostrato
a11y-layer-hidden = { $layer } nascosto
a11y-layer-locked = { $layer } bloccato
a11y-layer-unlocked = { $layer } sbloccato

## Reference-image underlay

doc-import-underlay = Importa immagine di sfondo…
underlay-import = Importa immagine di sfondo…
underlay-reimport = Importala di nuovo…
underlay-help = Un PNG, JPEG o SVG da ricalcare, posato sotto il nodo. Puoi anche trascinare un'immagine sulla finestra. Resta su questo dispositivo e non viene mai esportata.
underlay-opacity = Opacità
underlay-adjust = Regola
    .tooltip = Trascina l'immagine per spostarla, un angolo per ridimensionarla, la maniglia tonda per ruotarla (Maiusc: passi di 15°)
underlay-fit = Adatta al disegno
underlay-upright = Raddrizza
underlay-remove = Rimuovi l'immagine di sfondo
underlay-stored = Conservata nel file .knot.
underlay-session-only = Oltre 1 MB: conservata solo per questa sessione. Il file ne ricorda nome e posizione; importala di nuovo dopo aver riaperto.
underlay-missing = «{ $name }» era troppo grande per essere conservata nel file. Importala di nuovo per vederla; mantiene la sua posizione.
underlay-too-large = «{ $name }» pesa { $mb } MB, oltre l'1 MB conservato in un file .knot: resta solo per questa sessione.
underlay-unsupported = «{ $name }» non è un'immagine PNG, JPEG o SVG.
underlay-privacy = L'immagine di sfondo non lascia mai questo dispositivo e non compare in nessuna esportazione.
a11y-underlay-added = Immagine di sfondo «{ $name }» posata sotto il nodo
a11y-underlay-removed = Immagine di sfondo rimossa

## Per-element Style overrides

inspector-title = Filo selezionato
inspector-hint = Seleziona un filo (strumento Seleziona, oppure clic destro o pressione lunga) per dargli un colore proprio.
inspector-strand = Filo { $n }, { $crossings ->
        [one] { $crossings } incrocio
       *[other] { $crossings } incroci
    }
inspector-fingerprint =
    .tooltip = L'impronta del filo: il colore è registrato su di essa e segue il filo attraverso le modifiche
inspector-orphans = { $n ->
        [one] { $n } colore personalizzato non corrisponde ad alcun filo
       *[other] { $n } colori personalizzati non corrispondono ad alcun filo
    }
inspector-drop = Scarta
override-needs-per-strand = I colori dei fili si vedono con la colorazione Per filo o Personalizzata.
history-strand-colour = Colore del filo { $n }
history-strand-colour-reset = Colore della tavolozza per il filo { $n }
history-drop-orphans = Colori personalizzati orfani scartati
history-vertex-cusp = Cuspide del vertice { $n }
vertex-cusp = Cuspide qui
vertex-cusp-default = Come lo stile
vertex-cusp-note = Le cuspidi per vertice non sono ancora disponibili. La scena usa la cuspide dello stile; qualsiasi valore memorizzato viene conservato nel documento.

## Polar and lattice Sources

doc-new-source = Nuovo polare o reticolo…
new-polar = Polare
new-lattice = Reticolo
new-wrapped = Avvolto
new-annulus = Anello
new-disc = Disco
new-rosette = Rosone
new-sectors = Settori
new-rings = Corone
new-k = Angoli
new-triangle = Triangolo
new-hexagon = Esagono
new-tilted = Griglia inclinata
new-side = Punti per lato
new-radius = Raggio
new-cylinder-around = Cilindro (sinistra e destra unite)
new-cylinder-up = Cilindro (alto e basso uniti)
new-torus = Toro
new-create = Crea
new-err-range = Le dimensioni vanno da 1 a 120 (almeno 3 settori).
new-err-whole-rings = Un disco o un rosone richiede un numero intero di corone.
new-err-rosette-k = Un rosone richiede almeno 3 angoli che dividano i settori.
new-err-core = Questo disegno non si può costruire.
source-title = Sorgente
source-annulus = Anello
source-disc = Disco
source-rosette = Rosone ({ $k } angoli)
source-polar-size = { $kind }, { $sectors } settori × { $rings } corone
source-triangle = Reticolo triangolare, { $size } punti per lato
source-hexagon = Reticolo esagonale, raggio { $size }
source-tilted = Griglia inclinata { $size }
source-lattice = Reticolo { $size }
source-cylinder = Cilindro { $size }
source-torus = Toro { $size }
source-other = Altra sorgente
source-polar-breaks = Una rottura orizzontale corre lungo la corona, una verticale lungo il raggio.
source-relative-breaks = Una rottura orizzontale corre lungo il suo spigolo, una verticale lo attraversa.
source-wrapped-note = Disegnato srotolato: i perni su un bordo unito compaiono su entrambi i lati.
source-clear = Cancella
source-share-na = I codici compatti esistono solo per i disegni su griglia — condividi invece il file .knot.
source-show-pivots = Mostra perni e rotture
sym-polar-rot-label = Rotazione
sym-polar-rot = Rotazione di ordine { $k }
sym-polar-rot-off = Nessuna rotazione
sym-polar-mirror = Specchio lungo un raggio
sym-none-here = Ancora nessuno strumento di simmetria su questo reticolo.
a11y-canvas-summary-source = { $source }; { $strands }; { $validity }
