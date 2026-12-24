# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — testunau hygyrchedd, Cymraeg. Ymadrodd `status-strands`
# parod yw `$strands` ("2 linyn").

## Canvas

canvas-aria = golygydd y cwlwm
canvas-empty = Dim i'w luniadu eto
canvas-updating = Wrthi'n diweddaru…
a11y-canvas-summary = Grid { $cols } wrth { $rows }; { $strands }; { $validity }
a11y-cursor-grid = Cyrchwr colyn
a11y-canvas-help = Mae'r bysellau saeth yn symud y cyrchwr colyn; mae Space neu Enter yn newid ei doriad; mae H a V yn gosod, Delete yn clirio; mae F6 yn symud rhwng rhanbarthau'r sgrin.

## Live-region messages

a11y-cursor = rhes { $row }, colofn { $col }: { $brk }
a11y-pivot = rhes { $row }, colofn { $col }: { $brk }; { $strands }
# Disgrifiad y cyrchwr colyn, hefyd testun y gell grid.
a11y-pivot-announce = rhes { $r }, colofn { $c }: { $state ->
        [none] dim toriad
        [horizontal] Toriad llorweddol
       *[vertical] Toriad fertigol
    }; llinynnau: { $n }
a11y-painted = Toriadau wedi'u paentio: { $count }; { $strands }
a11y-mask = Celloedd wedi newid: { $count }; { $strands }
a11y-symmetry = Colynnau a ysgrifennwyd gan { $op }: { $count }; { $strands }
a11y-edge = Ymyl y grid
a11y-undo = Dadwnaed: { $label }; { $strands }
a11y-redo = Ailwnaed: { $label }; { $strands }
a11y-view = Golwg: { $view }
a11y-zoom = Chwyddo { $pct } y cant
a11y-flip-offer = Trodd y drych y gwehyddiad drosodd. Pwyswch F i droi'r cyfan drosodd.
a11y-resized = Newidiwyd maint y grid i { $cols } wrth { $rows }; { $strands }
a11y-join = Uno llinynnau: { $before } i { $after }
a11y-validity = Mae'r gwehyddiad bellach yn { $validity ->
        [alternating] Eiledol
        [non-alternating] Aneiledol
        [non-alternating-open] Aneiledol, agored
       *[open] Agored
    }
a11y-tool = Offeryn: { $tool }
a11y-symmetry-on = { $op } ymlaen
a11y-symmetry-off = { $op } i ffwrdd

## Shell regions cycled by F6

a11y-region-canvas = Cynfas
