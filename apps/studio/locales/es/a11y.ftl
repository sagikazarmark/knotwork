# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — textos de accesibilidad, español. `$strands` es una frase
# `status-strands` ya compuesta («2 hebras»).

## Canvas

canvas-aria = editor del nudo
canvas-empty = Aún no hay nada que dibujar
canvas-updating = Actualizando…
a11y-canvas-summary = Cuadrícula de { $cols } por { $rows }; { $strands }; { $validity }
a11y-cursor-grid = Cursor de pivote
a11y-canvas-help = Las flechas mueven el cursor de pivote; Espacio o Intro cambia su ruptura; H y V la colocan, Supr la borra; F6 pasa de una zona a otra.

## Live-region messages

a11y-cursor = fila { $row }, columna { $col }: { $brk }
a11y-pivot = fila { $row }, columna { $col }: { $brk }; { $strands }
# Descripción del cursor de pivote, también texto de la celda de la cuadrícula.
a11y-pivot-announce = fila { $r }, columna { $c }: { $state ->
        [none] sin ruptura
        [horizontal] ruptura horizontal
       *[vertical] ruptura vertical
    }; hebras: { $n }
a11y-painted = Rupturas pintadas: { $count }; { $strands }
a11y-mask = Celdas cambiadas: { $count }; { $strands }
a11y-symmetry = Pivotes escritos por { $op }: { $count }; { $strands }
a11y-edge = Borde de la cuadrícula
a11y-undo = Deshecho: { $label }; { $strands }
a11y-redo = Rehecho: { $label }; { $strands }
a11y-view = Vista: { $view }
a11y-zoom = Zoom { $pct } por ciento
a11y-flip-offer = El espejo ha dado la vuelta al entrelazado. Pulsa F para invertir todo.
a11y-resized = Cuadrícula redimensionada a { $cols } por { $rows }; { $strands }
a11y-join = Unir hebras: de { $before } a { $after }
a11y-validity = Ahora el entrelazado es { $validity ->
        [alternating] alternado
        [non-alternating] no alternado
        [non-alternating-open] no alternado, abierto
       *[open] abierto
    }
a11y-tool = Herramienta: { $tool }
a11y-symmetry-on = { $op } activado
a11y-symmetry-off = { $op } desactivado

## Shell regions cycled by F6

a11y-region-canvas = Lienzo
