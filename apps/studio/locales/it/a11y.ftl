# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — testi di accessibilità, italiano. `$strands` è una frase
# `status-strands` già composta («2 fili»).

## Canvas

canvas-aria = editor del nodo
canvas-empty = Ancora niente da disegnare
canvas-updating = Aggiornamento…
a11y-canvas-summary = Griglia { $cols } per { $rows }; { $strands }; { $validity }
a11y-cursor-grid = Cursore del perno
a11y-canvas-help = Le frecce spostano il cursore del perno; Spazio o Invio cambia la sua rottura; H e V impostano, Canc cancella; F6 passa da una zona all'altra.

## Live-region messages

a11y-cursor = riga { $row }, colonna { $col }: { $brk }
a11y-pivot = riga { $row }, colonna { $col }: { $brk }; { $strands }
# Descrizione del cursore del perno, anche testo della cella della griglia.
a11y-pivot-announce = riga { $r }, colonna { $c }: { $state ->
        [none] nessuna rottura
        [horizontal] rottura orizzontale
       *[vertical] rottura verticale
    }; fili: { $n }
a11y-painted = Rotture dipinte: { $count }; { $strands }
a11y-mask = Celle cambiate: { $count }; { $strands }
a11y-symmetry = Perni scritti da { $op }: { $count }; { $strands }
a11y-edge = Bordo della griglia
a11y-undo = Annullato: { $label }; { $strands }
a11y-redo = Ripetuto: { $label }; { $strands }
a11y-view = Vista: { $view }
a11y-zoom = Zoom { $pct } per cento
a11y-flip-offer = Lo specchio ha rovesciato l'intreccio. Premi F per invertire tutto.
a11y-resized = Griglia ridimensionata a { $cols } per { $rows }; { $strands }
a11y-join = Unisci i fili: da { $before } a { $after }
a11y-validity = Ora l'intreccio è { $validity ->
        [alternating] alternato
        [non-alternating] non alternato
        [non-alternating-open] non alternato, aperto
       *[open] aperto
    }
a11y-tool = Strumento: { $tool }
a11y-symmetry-on = { $op } attivo
a11y-symmetry-off = { $op } disattivo

## Shell regions cycled by F6

a11y-region-canvas = Area di disegno
