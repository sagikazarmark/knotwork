# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — grafo libre, zona de pruebas, explicación de la validez y
# reproducción de la construcción, español. Términos
# según GLOSSARY.md. `$state` es un estado de arista: cross | flip | wall-along | wall-across.

## Free-graph tools

tool-add-vertex = Añadir vértice
    .touch = Toca un espacio vacío para colocar un vértice.
    .tooltip = Haz clic en un espacio vacío para colocar un vértice (V)
tool-edge-chain = Cadena de aristas
    .touch = Toca los vértices para conectarlos o un espacio vacío para crear otro. Al acabar, toca «Terminar la cadena de aristas».
    .tooltip = Haz clic en los vértices uno tras otro para trazar aristas; haz clic en un espacio vacío para un vértice nuevo; Esc termina la cadena (E)
tool-edge-state = Estado de arista
    .touch = Toca una arista para cambiar su estado.
    .tooltip = Haz clic en una arista para cambiar su estado: Cruzar, Muro a lo largo, Muro a través (también Invertir en la zona de pruebas); Mayús invierte el orden (T)
tool-move = Mover
    .touch = Arrastra un vértice para moverlo.
    .tooltip = Arrastra un vértice; las flechas mueven el vértice activo 1 mm, con Mayús 10 mm (O)
tool-pin = Fijar
    .touch = Toca un vértice para fijarlo o soltarlo. Los vértices fijos no se mueven al relajar el grafo.
    .tooltip = Haz clic en un vértice para fijarlo y que Relajar lo deje en su sitio (K)
free-panel = Grafo libre
free-counts = { $vertices ->
        [one] { $vertices } vértice
       *[other] { $vertices } vértices
    }, { $edges ->
        [one] { $edges } arista
       *[other] { $edges } aristas
    }
free-relax = Relajar
    .tooltip = Repartir de forma uniforme los vértices no fijados sin cambiar el nudo (Mayús+R)
free-snap = Ajustar a 5 mm
free-show-graph = Mostrar el grafo
free-pin = Fijar el vértice
free-unpin = Soltar el vértice
free-delete = Eliminar
free-end-chain = Terminar la cadena de aristas
free-focus-none = Nada activo — pulsa ] para el primer vértice.
free-focus-vertex = Activo: vértice { $n }
free-focus-edge = Activa: arista { $n }
free-keys = Teclas
free-keys-help = ] y [ mueven el foco entre vértices y aristas; Intro aplica la herramienta; A añade un vértice en el centro; C une el vértice activo a la cadena de aristas; las flechas mueven un vértice; Supr elimina; Mayús+R relaja; el clic derecho elimina.
free-refuse-crosses = No trazada: la arista cruzaría otra arista. Knotwork Studio necesita un dibujo plano.
free-refuse-through-vertex = No trazada: una arista pasaría por un vértice.
free-refuse-too-close = No colocado: demasiado cerca de otro vértice.
free-refuse-loop = No trazada: una arista necesita dos vértices distintos.
free-refuse-parallel = No trazada: estos dos vértices ya tienen tres aristas.
free-refuse-missing = Ese vértice o esa arista ya no existe.
free-refuse-relax = Relajar haría que las aristas se cruzaran o cambiaría el nudo; no se ha movido nada. Fija o mueve antes un vértice.
status-free-vertex = Vértice { $n }{ $pinned ->
        [true] {" "}(fijado)
       *[false] {""}
    }
status-free-edge = Arista { $n } · { $state ->
        [cross] Cruzar
        [flip] Invertir
        [wall-along] Muro a lo largo
       *[wall-across] Muro a través
    }

## History labels

history-free-add-vertex = Vértice { $n } añadido
history-free-add-edge = Arista del vértice { $a } al vértice { $b }
history-free-state = Arista { $n }: { $state ->
        [cross] Cruzar
        [flip] Invertir
        [wall-along] Muro a lo largo
       *[wall-across] Muro a través
    }
history-free-move = Vértice { $n } movido
history-free-pin = Vértice { $n } { $pinned ->
        [true] fijado
       *[false] soltado
    }
history-free-delete-vertex = Vértice { $n } eliminado
history-free-delete-edge = Arista { $n } eliminada
history-free-relax = { $n ->
        [one] { $n } vértice relajado
       *[other] { $n } vértices relajados
    }
history-flip = { $on ->
        [true] Inversión
       *[false] Inversión quitada
    } en el cruce { $n }
history-cut = { $on ->
        [true] Hebra cortada
       *[false] Corte quitado
    }
history-fix-remove-flip = Quitar la inversión del cruce { $n }
history-fix-remove-all-flips = Quitar todas las inversiones
history-fix-move-termination = Mover la terminación una pasada (hebra { $n })
history-fix-make-plain = Hacer el entrelazado simple

## Announcements

a11y-free-vertex = Vértice { $n } añadido; { $strands }
a11y-free-edge = Arista del vértice { $a } al vértice { $b }; { $strands }
a11y-free-state = Arista { $n }: { $state ->
        [cross] Cruzar
        [flip] Invertir
        [wall-along] Muro a lo largo
       *[wall-across] Muro a través
    }; { $strands }
a11y-free-moved = Vértice { $n } movido; { $strands }
a11y-free-pin = Vértice { $n } { $pinned ->
        [true] fijado
       *[false] soltado
    }
a11y-free-deleted-vertex = Vértice { $n } eliminado; { $strands }
a11y-free-deleted-edge = Arista { $n } eliminada; { $strands }
a11y-free-chain-start = Cadena de aristas desde el vértice { $n }; elige el siguiente vértice
a11y-free-chain-end = Cadena de aristas terminada
a11y-free-focus-vertex = Vértice { $n }, { $degree ->
        [one] { $degree } arista
       *[other] { $degree } aristas
    }{ $pinned ->
        [true] , fijado
       *[false] {""}
    }
a11y-free-focus-edge = Arista { $n } del vértice { $a } al vértice { $b }: { $state ->
        [cross] Cruzar
        [flip] Invertir
        [wall-along] Muro a lo largo
       *[wall-across] Muro a través
    }
a11y-free-no-focus = Grafo libre: nada activo
a11y-free-relaxed = { $n ->
        [one] { $n } vértice relajado
       *[other] { $n } vértices relajados
    }; { $strands }
a11y-free-relax-none = Relajar: nada que mover
a11y-canvas-summary-free = Grafo libre, { $vertices ->
        [one] { $vertices } vértice
       *[other] { $vertices } vértices
    }, { $edges ->
        [one] { $edges } arista
       *[other] { $edges } aristas
    }; { $strands }; { $validity }
a11y-sandbox = Zona de pruebas { $on ->
        [true] activada: herramientas Invertir y Cortar disponibles
       *[false] desactivada
    }
a11y-flip = Cruce { $n } { $on ->
        [true] invertido
       *[false] ya no invertido
    }; { $strands }
a11y-cut = { $on ->
        [true] Hebra cortada
       *[false] Corte quitado
    }; { $strands }
a11y-located-crossing = Cruce { $n } seleccionado
a11y-located-strand = Hebra { $n } seleccionada
a11y-playback-step = Paso { $n } de 8: { $title }

## Sandbox

sandbox = Zona de pruebas
sandbox-toggle = Zona de pruebas: Invertir y Cortar
    .tooltip = Desbloquea las inversiones de cruces sueltos y las terminaciones; el panel Validez explica lo que hacen
sandbox-help = Invertir da la vuelta a un cruce; Cortar termina una hebra con una terminación. Las dos cosas se señalan, nunca se prohíben.
sandbox-keys = Teclas: I invierte el cruce bajo el cursor, U corta ahí (grafo libre: I y X sobre la arista activa).
tool-flip = Invertir
    .touch = Toca un cruce para cambiar qué hebra pasa por encima.
    .tooltip = Haz clic en un cruce para invertir su encima/debajo (zona de pruebas)
tool-cut = Cortar
    .touch = Toca una hebra entre dos cruces para cortarla. Vuelve a tocar el corte para quitarlo.
    .tooltip = Haz clic en una hebra entre dos cruces para terminarla con una terminación; haz clic otra vez en el corte para quitarlo (zona de pruebas)

## Validity explanation

panel-validity = Validez
validity-heading = Validez
validity-aria-label = Validez: { $validity }
validity-crossings = Cruces que rompen la alternancia
validity-strands = Hebras abiertas
validity-chip-crossing = Cruce { $n }
validity-chip-strand = Hebra { $n }
validity-chip-odd = A { $passes } pasadas
validity-fixes = Correcciones
fix-remove-flip = Quitar la inversión
fix-remove-all-flips = Quitar todas las inversiones ({ $n })
fix-move-termination = Mover la terminación una pasada
fix-make-plain = Hacer el entrelazado simple
validity-why-not-global-flip = Invertir todo invierte todos los cruces a la vez, así que los cruces que no alternan siguen sin alternar: no puede restablecer la alternancia. Quita las inversiones o haz el entrelazado simple.
    .summary = ¿Por qué no Invertir todo?
explain-break-removal = Quitar esta ruptura { $delta ->
        [-1] uniría dos hebras
        [1] dividiría una hebra
       *[0] dejaría el número igual
    }.

## Construction playback

playback-open = Reproducción
    .tooltip = Reproducción de la construcción: los ocho pasos de Bain, de los puntos al nudo terminado
playback-title = Reproducción de la construcción
playback-grid-only = La reproducción de la construcción necesita un diseño en cuadrícula.
playback-stage-aria = paso de construcción
playback-step-of = Paso { $n } de 8: { $title }
playback-controls = Controles de reproducción
playback-play = Reproducir
playback-pause = Pausa
playback-prev = Paso anterior
playback-next = Paso siguiente
playback-scrub = Paso
playback-speed = Velocidad
playback-loop = Repetir
playback-reduced = El movimiento reducido está activado: usa Paso siguiente y Paso anterior.
construction-step-1 = Puntos
construction-step-1-caption = Pon un punto primario en cada esquina de celda y un punto secundario en el centro de cada celda.
construction-step-2 = Diagonales
construction-step-2-caption = Une los puntos medios de los lados de cada celda con diagonales a 45°: un rombo en cada celda.
construction-step-3 = Prolongar
construction-step-3-caption = Prolonga las diagonales más allá del borde del panel hasta que se junten en puntas.
construction-step-4 = Cúspides
construction-step-4-caption = Une las puntas con cintas de ancho constante, formando cúspides; las cúspides hacia las esquinas son puntiagudas.
construction-step-5 = Borrar los puntos
construction-step-5-caption = Borra los puntos: solo quedan las cintas.
construction-step-6 = Entrelazar
construction-step-6-caption = En cada cruce interrumpe una cinta, alternando por encima y por debajo.
construction-step-7 = Limpiar
construction-step-7-caption = Quita todas las líneas guía: esta es la trenza.
construction-step-8 = Rupturas
construction-step-8-caption = Rompe la trenza en los pivotes elegidos: cada hebra da la vuelta en lugar de cruzar.
