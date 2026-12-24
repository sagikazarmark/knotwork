# DRAFT — machine-assisted, awaiting native review
# Cenefas y cápsulas: Documento ▸ Nuevo ▸ Cenefa, la parte
# Cenefa del panel Diseño, biblioteca y colocaciones de cápsulas, terminaciones.

## Document ▸ New ▸ Border
doc-new-border = Nueva cenefa…
new-border = Cenefa
new-border-note = Una cenefa es una tira de entrelazado a lo largo de un recorrido: un módulo repetido, con módulos de esquina en las esquinas. Los recorridos de polilínea y cerrados se dibujan en el lienzo después de Crear.
source-border = Cenefa { $kind }, { $repeats } módulos, { $corners ->
    [one] { $corners } esquina
   *[other] { $corners } esquinas
}

## Path
border-title = Cenefa
border-path = Recorrido
border-path-straight = Recto
border-path-rectangle = Rectángulo
border-path-polyline = Polilínea
border-path-closed = Recorrido cerrado
border-length = Longitud (celdas)
border-rect-w = Ancho (celdas)
border-rect-h = Alto (celdas)
border-path-length = Línea central { $cells } celdas = { $mm } mm
border-points = { $n ->
    [one] { $n } punto, dibujado en el lienzo
   *[other] { $n } puntos, dibujados en el lienzo
}
border-draw-note = Haz clic en puntos del lienzo después de Crear; Intro termina.
border-draw-help = Haz clic para añadir un punto (ajustado a medias celdas); haz clic en el primer punto de un recorrido cerrado, pulsa Intro o haz clic derecho para terminar; Retroceso quita el último punto; Esc conserva el recorrido anterior.
border-drawing = Dibujando el recorrido: { $n ->
    [one] { $n } punto
   *[other] { $n } puntos
}
border-path-finish = Terminar el recorrido
border-path-undo = Quitar el último punto
border-path-cancel = Cancelar
border-redraw = Volver a dibujar el recorrido en el lienzo

## Unit and Corner unit
border-unit = Módulo
border-unit-source = El módulo es
border-unit-inline = una cuadrícula editada aquí
border-unit-capsule = Cápsula «{ $id }»
border-unit-cols = Longitud del módulo (celdas)
border-unit-rows = Ancho de la cenefa (celdas)
border-unit-editor = Módulo: haz clic en un pivote para cambiar su ruptura
border-corner-editor = Módulo de esquina: haz clic en un pivote para cambiar su ruptura
border-unit-note = La herramienta Ruptura del lienzo edita el módulo a través de cualquier repetición: todas las repeticiones cambian con él.
border-unit-clear = Borrar
border-mask-mode = Enmascarar celdas
border-cell-aria = fila { $row }, columna { $col }: { $masked ->
    [true] enmascarada
   *[false] activa
}
border-pivot-aria = fila { $row }, columna { $col }: { $brk }
border-corner = Estilo de las esquinas
border-corner-plait = Trenza
border-corner-mitre = Inglete
border-corner-bend = Curva
border-corner-unit = Módulo de esquina
border-corners = { $n ->
    [0] No hay módulos de esquina en este recorrido.
    [one] { $n } módulo de esquina en este recorrido.
   *[other] { $n } módulos de esquina en este recorrido.
}

## Fit and repeats
border-fit = Ajuste
border-fit-policy = Regla de ajuste
border-fit-stretch = Estirar los módulos
border-fit-spacer = Mantener los módulos y dejar un separador
border-fit-exact = Solo rellenos exactos
border-fit-tolerance = Tolerancia (%)
border-fit-current = Ahora { $n } módulos, estirados un { $stretch } %.
border-fit-candidates = Ajustes posibles
border-fit-auto = Mejor ajuste (automático)
border-fit-row = { $repeats } módulos, estiramiento { $stretch } %: un módulo de { $unit } mm sobre { $length } mm
border-repeats = Repeticiones
border-ends = Extremos abiertos
border-end-start = Inicio
border-end-end = Final
border-ends-note = Sin terminación, las hebras dan la vuelta en el extremo.

## Terminations
termination-none = Ninguna (dar la vuelta)
termination-point = Punta
termination-loop = Lazo
termination-merge = Fusión
termination-zoomorph = Zoomorfo
termination-glyph = Glifo

## Errors
border-err-range = Los tamaños deben estar entre 1 y 24 celdas para el módulo y ser positivos para el recorrido.
border-err-points = Dibuja al menos dos puntos (tres para un recorrido cerrado).
border-err-core = Esta cenefa no se puede construir: { $msg }

## History
history-border-path = Recorrido de la cenefa cambiado
history-border-unit-size = Módulo redimensionado a { $cols } × { $rows }
history-border-unit-source = Fuente del módulo cambiada
history-border-corner = Estilo de las esquinas: { $corner ->
    [plait] Trenza
    [mitre] Inglete
    [bend] Curva
   *[unit] Módulo de esquina
}
history-border-fit = Regla de ajuste cambiada
history-border-repeats = { $n ->
    [0] Repeticiones: mejor ajuste
   *[other] Repeticiones: { $n }
}
history-border-end = Extremo de la cenefa cambiado
history-border-unit = Ruptura del módulo cambiada
history-border-mask = Máscara del módulo cambiada
history-border-clear = Módulo borrado

## Announcements
a11y-path-started = Dibujando un recorrido de cenefa: haz clic en puntos del lienzo, Intro termina.
a11y-path-point = { $n ->
    [one] { $n } punto
   *[other] { $n } puntos
}
a11y-path-cancelled = Dibujo del recorrido cancelado; la cenefa conserva su recorrido.
border-unit-to-capsule = Guardar el módulo como cápsula

## Capsules
capsule-title = Cápsulas
capsule-make = Crear una cápsula a partir de la selección
    .tooltip = Las celdas seleccionadas, con sus rupturas, se convierten en una cápsula; sus puertos son los lados que dan a más cuadrícula o a un borde abierto
capsule-make-help = Selecciona celdas con la herramienta Seleccionar para hacer una cápsula con ellas.
capsule-library = Biblioteca de cápsulas
capsule-library-empty = Aún no hay cápsulas en este documento.
capsule-thumb-alt = Cápsula «{ $id }»
capsule-rename = Nombre de la cápsula «{ $id }»
capsule-size = { $cols } × { $rows } celdas, { $ports ->
    [one] { $ports } puerto
   *[other] { $ports } puertos
}
capsule-place = Colocar
capsule-delete = Eliminar
capsule-placing = Colocando «{ $id }»
capsule-placing-help = Muévete por el lienzo y haz clic para colocarla; sus puertos se conectan a los cabos del borde abierto de la cuadrícula (o de otra cápsula) que tocan. R gira, M refleja, Esc o clic derecho termina.
capsule-turn = Girar 90°
capsule-mirror = Espejo
capsule-placements = Cápsulas colocadas
capsule-placement = «{ $id }» en la fila { $row }, columna { $col }, { $deg }°{ $mirror ->
    [true] , reflejada
   *[false] {""}
}
capsule-move-left = Mover una celda a la izquierda
capsule-move-up = Mover una celda arriba
capsule-move-down = Mover una celda abajo
capsule-move-right = Mover una celda a la derecha
capsule-remove = Quitar
capsule-ports = Puertos: { $joined } de { $ports } conectados
capsule-port-join = Cómo se conecta el puerto { $port }
capsule-join-straight = Recto (las hebras pasan)
capsule-join-sealed = Cerrado (un muro)
capsule-port-open = sin conectar: sale
capsule-turned-over = Esta colocación está reflejada, así que su entrelazado es la imagen dada la vuelta.
capsule-err-grid = Las cápsulas se crean a partir de diseños en cuadrícula y se colocan en ellos.
capsule-err-empty = Selecciona antes algunas celdas.
capsule-err-id = Ese nombre está vacío o ya se usa.
capsule-err-in-use = La cenefa usa esta cápsula como módulo.
capsule-err-unknown = No existe esa cápsula.
capsule-err-core = La cápsula no puede ir ahí: { $msg }

## History (Capsules)
history-capsule-make = Cápsula «{ $id }» creada
history-capsule-rename = Cápsula renombrada «{ $id }»
history-capsule-delete = Cápsula «{ $id }» eliminada
history-capsule-place = Cápsula «{ $id }» colocada
history-capsule-turn = Cápsula colocada girada
history-capsule-mirror = Cápsula colocada reflejada
history-capsule-move = Cápsula colocada movida
history-capsule-remove = Cápsula colocada quitada
history-capsule-join = Conexión de puerto cambiada

## Announcements (Capsules)
a11y-capsule-placing = Colocando una cápsula: haz clic en el lienzo, R gira, M refleja, Esc termina.

## The Cut tool's Terminations (sandbox)
cut-kind = La herramienta Cortar crea
cut-zoomorph-note = Los dos extremos del corte reciben el glifo, ajustado al ancho de la cinta y mantenido derecho; Espejo le da la vuelta. Los paquetes de motivos añaden sus propias cabezas (heads/*.json).
cut-merge-first = Fusión: haz clic en el primer extremo.
cut-merge-second = Fusión: ahora haz clic en el segundo extremo (vuelve a hacer clic en el primero para cancelar).
cut-refused = Esa terminación se rechaza: { $msg }
history-termination = { $kind ->
    [loop] Terminación en lazo añadida
    [merge] Terminación de fusión añadida
    [zoomorph] Terminación zoomorfa añadida
   *[other] Terminación añadida
}
a11y-termination = { $kind ->
    [loop] Terminación en lazo añadida
    [merge] Extremos fusionados
    [zoomorph] Terminación zoomorfa añadida
   *[other] Terminación añadida
}; { $strands }
a11y-merge-first = Primer extremo elegido; haz clic en el segundo para fusionarlos.
a11y-merge-cancelled = Fusión cancelada.

## Polar and lattice resize
history-resize-source = Redimensionado a { $a } × { $b }
