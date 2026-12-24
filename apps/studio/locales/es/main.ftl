# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — marco de la aplicación, barra de herramientas, panel Diseño, barra de
# estado e historial (es). Términos según locales/es/GLOSSARY.md. Se tutea al
# usuario, como en la mayoría de las aplicaciones.

## Shell

app-name = Knotwork Studio
route-loading = Cargando…
ui-untitled = Sin título
ui-modified = Modificado
ui-unmodified = Sin cambios
route-templates = Plantillas
route-packs = Paquetes
route-export = Exportar
route-print = Imprimir
route-settings = Ajustes
route-help = Ayuda
ui-back-to-editor = Volver al editor
ui-close = Cerrar
ui-language = Idioma
ui-language-draft = { $name } (borrador)

## Studio shell

studio-analysis = Análisis
studio-inspector = Inspector
studio-close-inspector = Cerrar inspector
studio-open-inspector = Abrir inspector
studio-symmetry-off = Simetría: Desactivada
studio-style-scope = Estilo completo · todas las hebras
inspector-expand = Ampliar inspector
inspector-restore = Mostrar el lienzo junto al inspector
resize-pending = Cuadrícula: { $current } · Pendiente: { $draft }
resize-review = ¿Aplicar el cambio de tamaño de la cuadrícula?
resize-discard = Descartar cambio
resize-apply = Redimensionar diseño
dimensions-proof = Comprobar tamaño de exportación
hint-break-help = Cómo funcionan las rupturas
hint-select-touch = Toca una cinta para seleccionar una hebra. Rodea los puntos para seleccionar los pivotes.
fit-usable = Espacio entre márgenes
fit-grid-only = Solo cuadrícula
fit-overrun = Exceso del diseño (ancho × alto)
fit-within = Los bordes de la cinta caben entre los márgenes.
fit-unlock-cell = Desactiva «Mantener el tamaño de celda» para ajustar el diseño.
size-cut = Trazados de corte
size-tool = Trayectorias de herramienta
job-review = Revisar
job-recheck = Cambió el diseño o la configuración. Vuelve a comprobar la salida.
strand-identifier = Identificador de hebra
zoom-to-edit = Ampliar para editar
last-break = Última ruptura
break-consequence = Una ruptura puede unir dos hebras o dividir una. Comprueba el número de hebras en Análisis.
hint-flood-touch = Toca una zona para rellenar o quitar su máscara.
flood-ignore = Ignorar rupturas
selection-horizontal = Horizontal
selection-vertical = Vertical
selection-clear = Borrar rupturas
selection-pivots = Pivotes: { $n }
selection-cells = Celdas: { $n }
selection-strands = Hebras: { $n }
studio-style-locked = El estilo lo gestiona la lección o el ejercicio activo.
studio-learn = Aprendizaje
studio-tools-menu = Herramientas
studio-show-on-canvas = Mostrar en el lienzo
studio-resize-inspector = Cambiar tamaño del inspector (flechas; doble clic para restablecer)
studio-application-menu = Menú de la aplicación
studio-document-menu = Documento
studio-no-weave = No hay tejido visible
studio-masked = La máscara cubre la cuadrícula. Elige «Borrar máscaras» en Análisis o deshaz el último cambio.
studio-zoom = Zoom: ajustar o 100 %
fab-empty-recovery = No hay dibujo que cortar. Vuelve a Diseño y descubre celdas, añade un dibujo o deshaz el último cambio.
fab-stencil-open = El tejido está { $validity }. La plantilla sigue los extremos abiertos. Comprueba su posición en la vista previa del corte.
fab-stencil-validity = El tejido está { $validity }. Comprueba los huecos en los cruces en la vista previa del corte.
studio-tool-options = Opciones de herramienta

## Offline and updates

ui-update-available = Actualización disponible — recargar
ui-update-message = Hay una nueva versión de Knotwork Studio lista. Guarda tu trabajo y recarga para usarla.
ui-update-aria = Actualización de la aplicación
settings-section-offline = Sin conexión
settings-offline-ready = Listo sin conexión: Knotwork Studio funciona sin red en este dispositivo.
settings-offline-pending = Preparando el uso sin conexión…
settings-offline-unavailable = El uso sin conexión no está disponible en este navegador; mantén esta pestaña abierta o descarga tu trabajo a menudo.

## Settings

settings-intro = Los ajustes se guardan en este dispositivo y no forman parte de ningún documento.
settings-section-language = Idioma y números
settings-section-display = Pantalla
settings-language-draft-note = Esta traducción es un borrador hecho con ayuda de una máquina, pendiente de revisión por un hablante nativo. El inglés es la referencia; las correcciones son bienvenidas.
settings-decimal = Separador decimal
settings-decimal-follow = Según el idioma
settings-decimal-point = Punto (1,234.5)
settings-decimal-comma = Coma (1 234,5)
settings-units = Unidades de longitud
settings-units-mm = Milímetros (mm)
settings-units-in = Pulgadas (in)
settings-high-contrast = Tema de alto contraste
    .note = Negro sobre blanco con contornos marcados; la paleta Alto contraste del estilo es otra cosa.
settings-reduced-motion = Reducir el movimiento
settings-motion-follow = Según el sistema
settings-motion-on = Activado
settings-motion-off = Desactivado
settings-dyslexia = Texto adaptado a la dislexia
    .note = Letras sin serifa sencillas, espaciado más amplio, fondo crema y texto alineado a la izquierda.
settings-ui-scale = Tamaño del texto
settings-reset = Restablecer valores predeterminados
settings-example = Ejemplo: { $sample }

## toolbar

toolbar-aria = Herramientas
tool-break = Ruptura
    .tooltip = Haz clic en un pivote para cambiar su ruptura; arrastra para pintar (B)
tool-mask = Máscara
    .tooltip = Apaga o vuelve a encender celdas; Alt+clic rellena (M)
tool-flood = Rellenar
    .tooltip = Rellenar la máscara de una zona delimitada por rupturas; Mayús ignora las rupturas
tool-select = Seleccionar
    .tooltip = Haz clic en una cinta para seleccionar una hebra. Rodea los pivotes y pulsa H, V o Supr (S)
tool-pan = Desplazar vista
    .touch = Arrastra para desplazar la vista.
    .tooltip = Arrastra para mover la vista (P, o mantén pulsado Espacio)
ui-symmetry = Simetría
sym-mirror-h = Espejo H
    .tooltip = Espejo izquierda ↔ derecha (Mayús+H)
sym-mirror-v = Espejo V
    .tooltip = Espejo arriba ↔ abajo (Mayús+V)
sym-rot2 = Rot 2
    .tooltip = Media vuelta alrededor del centro
sym-rot4 = Rot 4
    .tooltip = Cuarto de vuelta alrededor del centro
    .disabled = Rot 4 necesita una cuadrícula cuadrada
ui-view = Vista
ui-view-finished = Terminada
ui-view-skeleton = Esqueleto
ui-view-construction-sheet = Hoja de construcción
ui-view-xray = Rayos X
ui-zoom-in = Acercar
ui-zoom-out = Alejar
ui-zoom-fit = Ajustar
ui-zoom-100 = 100 %
ui-undo = Deshacer
ui-redo = Rehacer
ui-global-flip = Invertir todo
    .tooltip = Invertir encima/debajo en cada cruce (F)
ui-rulers = Reglas
ui-what-if = Vista previa «y si…»

## design panel

panel-design = Diseño
ui-grid = Cuadrícula
ui-cols = Columnas
ui-rows = Filas
ui-anchor = Anclaje
anchor-top-left = Arriba a la izquierda
anchor-top = Arriba
anchor-top-right = Arriba a la derecha
anchor-left = Izquierda
anchor-centre = Centro
anchor-right = Derecha
anchor-bottom-left = Abajo a la izquierda
anchor-bottom = Abajo
anchor-bottom-right = Abajo a la derecha
ui-resize = Cambiar tamaño
ui-resize-note = Las cuadrículas de más de 60 celdas por lado son más lentas de editar.
ui-border = Borde
ui-border-closed = Cerrado
ui-border-open = Abierto
side-n = Arriba
side-e = Derecha
side-s = Abajo
side-w = Izquierda
ui-join = Unir hebras
    .tooltip = Añadir rupturas hasta unir las hebras en el menor número posible
join-minimal = Menos rupturas
join-symmetric = Mantener la simetría
ui-clear-breaks = Borrar rupturas
ui-clear-masks = Borrar máscaras
panel-history = Historial
panel-explain = Explicación
panel-style = Estilo
history-start = Documento abierto

## Break names

brk-none = sin ruptura
brk-horizontal = Ruptura horizontal
brk-vertical = Ruptura vertical

## status bar

status-aria = Estado
status-strands =
    { $n ->
        [one] { $n } hebra
       *[other] { $n } hebras
    }
status-crossings-regions = { $c } { $c ->
        [one] cruce
       *[other] cruces
    } · { $r } { $r ->
        [one] región
       *[other] regiones
    }
status-pivot = Pivote fila { $row }, col. { $col }
status-pivot-break = Pivote fila { $row }, col. { $col } · { $brk }
status-cell = Celda fila { $row }, col. { $col }
status-whatif = Siguiente cambio: { $strands }
status-progress = { $stage } { $pct } %
stage-weaving = Entrelazando
stage-laying-out = Disponiendo
stage-listing = Dibujando
validity-alternating = Alternado
validity-non-alternating = No alternado
validity-open = Abierto
validity-non-alternating-open = No alternado, abierto
validity-aria = Validez: { $validity }. Actívalo para ver una explicación.
symmetry-flip-offer = El espejo ha dado la vuelta al entrelazado — ¿aplicar Invertir todo?
ui-flip = Invertir
ui-not-now = Ahora no
err-derive = No se pudo construir el nudo: { $msg }
hint-view-fallback = { $view } no está disponible para este diseño; se muestra Terminada.
hint-palette-exhausted = Hebras: { $strands }, colores: { $colours } — los colores se repiten

## history labels

history-set-break = { $break ->
        [none] Sin ruptura
        [horizontal] Ruptura horizontal
       *[vertical] Ruptura vertical
    } en la fila { $row }, columna { $col }
history-paint-breaks =
    { $n ->
        [one] { $n } ruptura pintada
       *[other] { $n } rupturas pintadas
    }
history-symmetric =
    { $n ->
        [one] { $n } pivote escrito por { $op }
       *[other] { $n } pivotes escritos por { $op }
    }
history-set-breaks =
    { $n ->
        [one] { $n } ruptura colocada
       *[other] { $n } rupturas colocadas
    }
history-mask =
    { $n ->
        [one] { $n } celda enmascarada
       *[other] { $n } celdas enmascaradas
    }
history-unmask =
    { $n ->
        [one] { $n } celda desenmascarada
       *[other] { $n } celdas desenmascaradas
    }
history-flood = Relleno: { $count } celdas { $masked ->
        [true] enmascaradas
       *[false] desenmascaradas
    }
history-resize = Cuadrícula redimensionada a { $cols } × { $rows }
history-border = Borde { $border }
history-global-flip-on = Invertir todo activado
history-global-flip-off = Invertir todo desactivado
history-join = Unir hebras: { $before } → { $after }
history-clear-breaks = Borrar rupturas
history-clear-masks = Borrar máscaras

about-title = Acerca de
about-version = Knotwork Studio { $version }.
about-code-licence = El código es software libre bajo la licencia MIT o la licencia Apache 2.0, a tu elección. Las plantillas y lecciones incluidas son CC0; tus dibujos, plantillas de corte y hojas de trabajo son tuyos.
about-typeface-title = Tipografía incluida
about-typeface = Los PDF de hojas de trabajo componen su texto en { $family }, incrustada en ellos bajo la SIL Open Font License 1.1. Los documentos hechos con ella no tienen restricciones.
about-typeface-source = Origen { $source }; SHA-256 { $sha256 }.
about-typeface-licence = Mostrar la licencia de la fuente
