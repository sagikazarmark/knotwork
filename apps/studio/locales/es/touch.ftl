# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — lápiz y tacto, imagen de fondo, capas, copiar y pegar, ajustes por
# elemento, fuentes polares y retículas,
# español. Términos según GLOSSARY.md.

## Copy and paste

ui-edit = Editar
ui-copy = Copiar
ui-cut = Cortar
ui-paste = Pegar
clip-selected = { $n ->
        [one] { $n } pivote o celda seleccionado
       *[other] { $n } pivotes y celdas seleccionados
    }
clip-help = Selecciona pivotes y celdas con la herramienta Seleccionar y luego Copiar (Mod+C); Pegar (Mod+V) los coloca en el puntero o en el cursor de pivote, en este documento o en otro.
clip-nothing = Nada que copiar: selecciona antes pivotes o celdas.
clip-empty = Nada que pegar: copia antes una parte de un diseño.
clip-family = Este fragmento viene de una retícula de otra forma y no se puede pegar aquí.
clip-outside = Ninguna parte del fragmento cae sobre el diseño en ese punto.
clip-no-pivots = Un grafo libre no tiene pivotes donde pegar rupturas.
history-clip-cut = { $n ->
        [one] { $n } elemento cortado
       *[other] { $n } elementos cortados
    }
history-paste = { $n ->
        [one] { $n } elemento pegado
       *[other] { $n } elementos pegados
    }
a11y-copied = { $count ->
        [one] { $count } elemento copiado
       *[other] { $count } elementos copiados
    }
a11y-clip-cut = { $count ->
        [one] { $count } elemento cortado
       *[other] { $count } elementos cortados
    }; { $strands }
a11y-pasted = { $count ->
        [one] { $count } elemento pegado
       *[other] { $count } elementos pegados
    }; { $strands }

## Context menu (right-click; long press)

ctx-title = Acciones aquí
ctx-strand-colour = Color de la hebra…
ctx-clear-break = Borrar esta ruptura
ctx-paste-here = Pegar aquí

## Layers

layers-title = Capas
layers-name = Capa
layers-visible = Visible
layers-locked = Bloqueada
layers-visible-of = { $layer } visible
layers-locked-of = { $layer } bloqueada
layer-underlay = Imagen de fondo
layer-knot = Nudo
layer-construction = Construcción
layer-guides = Guías
layer-locked-knot = La capa Nudo está bloqueada: desbloquéala en Capas para editar.
layer-locked-guides = La capa Guías está bloqueada: desbloquéala en Capas para mover guías.
a11y-layer-shown = { $layer } visible
a11y-layer-hidden = { $layer } oculta
a11y-layer-locked = { $layer } bloqueada
a11y-layer-unlocked = { $layer } desbloqueada

## Reference-image underlay

doc-import-underlay = Importar imagen de fondo…
underlay-import = Importar imagen de fondo…
underlay-reimport = Volver a importarla…
underlay-help = Un PNG, JPEG o SVG para calcar, colocado bajo el nudo. También puedes soltar una imagen en la ventana. Se queda en este dispositivo y nunca se exporta.
underlay-opacity = Opacidad
underlay-adjust = Ajustar
    .tooltip = Arrastra la imagen para moverla, una esquina para escalarla, el tirador redondo para girarla (Mayús: pasos de 15°)
underlay-fit = Ajustar al diseño
underlay-upright = Enderezar
underlay-remove = Quitar la imagen de fondo
underlay-stored = Guardada en el archivo .knot.
underlay-session-only = Más de 1 MB: solo se guarda para esta sesión. El archivo recuerda su nombre y posición; vuelve a importarla al reabrir.
underlay-missing = «{ $name }» era demasiado grande para guardarla en el archivo. Vuelve a importarla para verla; conserva su posición.
underlay-too-large = «{ $name }» ocupa { $mb } MB, más del 1 MB que se guarda en un archivo .knot: solo se queda para esta sesión.
underlay-unsupported = «{ $name }» no es una imagen PNG, JPEG ni SVG.
underlay-privacy = La imagen de fondo nunca sale de este dispositivo y no aparece en ninguna exportación.
a11y-underlay-added = Imagen de fondo «{ $name }» colocada bajo el nudo
a11y-underlay-removed = Imagen de fondo quitada

## Per-element Style overrides

inspector-title = Hebra seleccionada
inspector-hint = Selecciona una hebra (herramienta Seleccionar, o clic derecho o pulsación larga) para darle su propio color.
inspector-strand = Hebra { $n }, { $crossings ->
        [one] { $crossings } cruce
       *[other] { $crossings } cruces
    }
inspector-fingerprint =
    .tooltip = La huella de la hebra: el color se guarda con ella y sigue a la hebra a través de los cambios
inspector-orphans = { $n ->
        [one] { $n } color personalizado no corresponde a ninguna hebra
       *[other] { $n } colores personalizados no corresponden a ninguna hebra
    }
inspector-drop = Descartar
override-needs-per-strand = Los colores de hebra se ven con el coloreado Por hebra o Personalizado.
history-strand-colour = Color de la hebra { $n }
history-strand-colour-reset = Color de paleta para la hebra { $n }
history-drop-orphans = Colores personalizados sin hebra descartados
history-vertex-cusp = Cúspide del vértice { $n }
vertex-cusp = Cúspide aquí
vertex-cusp-default = Como el estilo
vertex-cusp-note = Las cúspides por vértice aún no están disponibles. La escena usa la cúspide del estilo; cualquier valor almacenado se conserva en el documento.

## Polar and lattice Sources

doc-new-source = Nuevo polar o retícula…
new-polar = Polar
new-lattice = Retícula
new-wrapped = Envuelto
new-annulus = Anillo
new-disc = Disco
new-rosette = Roseta
new-sectors = Sectores
new-rings = Coronas
new-k = Esquinas
new-triangle = Triángulo
new-hexagon = Hexágono
new-tilted = Cuadrícula inclinada
new-side = Puntos por lado
new-radius = Radio
new-cylinder-around = Cilindro (izquierda y derecha unidas)
new-cylinder-up = Cilindro (arriba y abajo unidos)
new-torus = Toro
new-create = Crear
new-err-range = Los tamaños van de 1 a 120 (al menos 3 sectores).
new-err-whole-rings = Un disco o una roseta necesita un número entero de coronas.
new-err-rosette-k = Una roseta necesita 3 esquinas o más que dividan los sectores.
new-err-core = Este diseño no se puede construir.
source-title = Fuente
source-annulus = Anillo
source-disc = Disco
source-rosette = Roseta ({ $k } esquinas)
source-polar-size = { $kind }, { $sectors } sectores × { $rings } coronas
source-triangle = Retícula triangular, { $size } puntos por lado
source-hexagon = Retícula hexagonal, radio { $size }
source-tilted = Cuadrícula inclinada { $size }
source-lattice = Retícula { $size }
source-cylinder = Cilindro { $size }
source-torus = Toro { $size }
source-other = Otra fuente
source-polar-breaks = Una ruptura horizontal va a lo largo de la corona, una vertical a lo largo del radio.
source-relative-breaks = Una ruptura horizontal va a lo largo de su arista, una vertical la atraviesa.
source-wrapped-note = Dibujado desenrollado: los pivotes de un borde unido aparecen a ambos lados.
source-clear = Borrar
source-share-na = Los códigos compactos solo existen para diseños en cuadrícula — comparte el archivo .knot.
source-show-pivots = Mostrar pivotes y rupturas
sym-polar-rot-label = Rotación
sym-polar-rot = Rotación de orden { $k }
sym-polar-rot-off = Sin rotación
sym-polar-mirror = Espejo a lo largo de un radio
sym-none-here = Aún no hay herramientas de simetría en esta retícula.
a11y-canvas-summary-source = { $source }; { $strands }; { $validity }
