# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — panel Estilo, selector de vista, cuadros Exportar e Imprimir (es).
# Términos según locales/es/GLOSSARY.md.

## quantity input

qty-err-empty = Escribe un valor.
qty-err-number = «{ $input }» no es un número.
qty-err-unit-required = Añade una unidad: mm o pulg.
qty-err-unknown-unit = Unidad desconocida «{ $unit }».
qty-err-unit-not-allowed = { $unit } no está disponible aquí.
qty-err-positive = Debe ser mayor que 0.
qty-kept = Se mantiene el último valor válido.
qty-unit-of = Unidad de { $field }
unit-mm = mm
unit-cm = cm
unit-in = pulgadas
unit-cell = celda
unit-edge = arista
unit-width = ×ancho
unit-stitch = punto
# Sufijos escritos tras un número (el analizador lee los de todos los idiomas).
unit-sfx-mm = mm
unit-sfx-cm = cm
unit-sfx-in = pulg
unit-sfx-cell = celda
unit-sfx-width = ×a
unit-sfx-stitch = pto

## Style panel

style-width = Ancho
style-gap = Hueco
style-cell = Tamaño de celda
style-family = Familia de curvas
family-auto = Auto (Bézier tangente)
family-tangent-bezier = Bézier tangente
family-arc-line = Arco y recta
family-biarc = Arcos (biarco)
style-meta-offset = Desplazamiento del giro
style-meta-offset-auto = Auto
style-meta-offset-hint = A qué distancia del centro del Muro queda el punto de giro, como fracción de la arista: menor llega más al fondo de la Rotura y hace lóbulos mayores; mayor es más plano. Auto: ¼ en Bézier tangente, 0,29 en Arcos.
style-slide = Deslizamiento de los cruces
style-slide-hint = Dónde queda cada cruce en la arista de su celda, como fracción de la arista desde el Punto de esquina de paridad par: ½ es el Pivote. Bajo ½ los huecos en torno a esos Puntos se encogen y los lóbulos crecen — la proporción de un nudo de Salomón tallado; sobre ½, lo contrario. Pensado para motivos en Rejillas pequeñas; en un grafo libre desliza los cruces a lo largo de sus aristas.
style-space-between-runs = { $value } celda entre tramos paralelos
style-space-between-runs-none = Los tramos paralelos se tocan.
style-cusp = Cúspide
cusp-pointed = Puntiaguda
cusp-round = Redonda
cusp-ogee = Conopial
cusp-polygonal = Poligonal
style-cusp-radius = Radio de la cúspide
style-cusp-segments = Segmentos
style-colouring = Coloreado
colouring-single = Un color
colouring-per-strand = Por hebra
colouring-per-braid = Por trenza
colouring-region = Regiones
colouring-custom = Personalizado (del archivo)
style-colour = Color
style-region-colours = Colores de las regiones
style-palette = Paleta
palette-okabe-ito = Okabe–Ito
palette-tol-bright = Tol Bright
palette-high-contrast = Alto contraste
palette-greys = Grises
palette-custom = Personalizada
style-custom-palette = Colores personalizados
    .hint = #rrggbb separados por espacios o comas
    .error = No es una lista de colores #rrggbb: { $input }
style-stroke = Tipo de trazo
stroke-ribbon = Cinta con contorno
stroke-double-line = Línea doble
stroke-stacked = Superpuesto
stroke-centreline = Línea central
style-outline = Contorno
style-outline-width = Grosor del contorno
style-outline-colour = Color del contorno
style-line-width = Grosor de línea (mm)
style-background = Fondo
style-transparent = Transparente
style-preset = Preajuste
style-preset-load = Cargar
style-preset-save = Guardar como…
style-preset-open = Abrir archivo…
style-preset-reset = Restablecer
style-preset-name = Nombre
style-preset-saved = Preajuste guardado como { $name }
style-preset-bad = No es un preajuste de estilo: { $msg }
style-preset-choose = Elige un preajuste…
hint-low-contrast = El color de una hebra sobre este fondo tiene un contraste de { $ratio }:1 — menos de 3:1.
hint-mode-forced = Dibujo exacto: { $reason }
hint-no-region-geometry = El coloreado por regiones necesita la geometría de las regiones; las hebras se dibujan lisas.
hint-orphan-override = Un color personalizado no corresponde a ninguna hebra.
hint-transparent-true = Un fondo transparente obliga al dibujo exacto.
hint-gap-overlap = Medio ancho + hueco + contorno = { $sum } celda, más que { $limit } celda (la mitad de la distancia entre cruces): los huecos de paso inferior cortan los giros del cruce siguiente. Reduzca el hueco o el contorno para que ambos juntos queden dentro de { $room } celda.
hint-wall-overlap = Las cintas se solapan donde dos hebras pasan un muro ({ $spacing } celda de separación). Suba el desplazamiento del giro por encima de { $offset } o reduzca el ancho.
history-style-width = Ancho { $value }
history-style-gap = Hueco { $value }
history-style-cell = Tamaño de celda { $value }
history-style-family = Familia de curvas { $value }
history-style-meta-offset = Desplazamiento del giro { $value }
history-style-slide = Deslizamiento de los cruces { $value }
history-style-cusp = Cúspide { $value }
history-style-cusp-radius = Radio de la cúspide { $value }
history-style-cusp-segments = Segmentos de la cúspide { $value }
history-style-colouring = Coloreado { $value }
history-style-colours = Colores
history-style-palette = Paleta { $value }
history-style-custom-palette =
    { $n ->
        [one] Paleta personalizada ({ $n } color)
       *[other] Paleta personalizada ({ $n } colores)
    }
history-style-stroke = Tipo de trazo { $value }
history-style-outline = Contorno
history-style-outline-width = Grosor del contorno { $value }
history-style-line-width = Grosor de línea { $value }
history-style-background = Fondo
history-style-construction = Ajustes de la hoja de construcción
history-style-preset = Preajuste de estilo { $name }
history-style-reset = Estilo restablecido

## View switcher

view-options = Opciones de la vista
view-forces-true = Siempre en dibujo exacto: los huecos bajo los cruces son geometría real.
view-true-badge = Exacto
view-mode-painted = Dibujo: pintado
view-mode-true = Dibujo: exacto
view-keys = Con el foco en el lienzo, las teclas 1–4 cambian de vista.
skeleton-break = Cortar en los huecos
skeleton-width = Grosor de línea (mm)
xray-hidden = Pasadas ocultas
xray-dashed = Discontinuas
xray-translucent = Translúcidas
xray-opacity = Opacidad (%)
construction-dots = Puntos
construction-breaks = Marcas de ruptura
construction-bands = Cintas
construction-cell-lines = Líneas de celda
construction-grey = Gris (%K)
construction-note = Los ajustes de construcción forman parte del estilo (se pueden deshacer).

## Export dialog

export-purpose = Finalidad
purpose-screen = Pantalla
purpose-print = Impresión
export-format = Formato
format-svg = SVG
format-png = PNG
format-pdf = PDF mediante Imprimir…
pdf-size-title = Elige el tamaño del motivo para imprimir
pdf-screen = Motivo actual: { $size }
pdf-saved = Tamaño de impresión guardado: { $size }
pdf-use-screen = Usar el tamaño del motivo actual
pdf-use-print = Conservar el tamaño de impresión
output-analysis = Abrir Análisis
export-size = Tamaño
size-as-designed = Como se diseñó
size-longest = Lado más largo
size-by = Medir por
size-grid = Cuadrícula de construcción
size-artwork = Motivo terminado
size-ribbon = Motivo terminado · bordes de cinta
size-frame = Marco incluido
size-grid-longest = Cuadrícula · lado más largo
size-artwork-longest = Motivo · lado más largo
size-unreachable = El motivo no cabe. Aumenta la longitud o reduce el margen.
proof-last-valid = Vista previa anterior. Corrige los campos marcados para comprobar el nuevo tamaño.
proof-invalid = Revisa los ajustes marcados
proof-retained = El documento conserva los ajustes de impresión al cerrar esta ventana.
hint-break-touch = Toca un punto de pivote para cambiar la ruptura. Arrastra para pintar.
size-cell = Tamaño de celda
export-size-value = Longitud
export-size-note = Los tamaños físicos necesitan una unidad: 89 mm, 3,5 pulg.
export-dimensions = { $w } × { $h } { $unit }
export-dpi = Resolución (PPP)
export-dpi-error = Introduce una resolución de 36 a 1200 PPP.
export-px = { $w } × { $h } px
export-background = Fondo
bg-style = Del estilo
bg-transparent = Transparente
bg-colour = Color
export-view = Vista
export-embed = Incrustar el documento (el archivo se vuelve a abrir en Knotwork Studio)
export-underlay = Incluir la imagen de fondo (la imagen de referencia bajo el nudo)
export-underlay-svg-only = La imagen de fondo solo se puede incluir en exportaciones SVG.
export-filename = Nombre del archivo
export-copy-svg = Copiar SVG
export-copy-svg-text = Copiar el código SVG
export-copy-png = Copiar PNG
export-do = Exportar
export-cancel = Cancelar
export-open-print = Abrir Imprimir…
export-busy = Exportando…
art-out = Más salidas
art-out-do = Guardar esta salida
art-out-psd = PSD por capas (Procreate, Photoshop)
art-out-layers-zip = Capas en PNG (zip)
art-out-wall = Vista previa: pared pintada
art-out-stitched = Vista previa: punto de cruz
art-out-engraved-wood = Vista previa: madera tallada
art-out-engraved-metal = Vista previa: metal grabado
art-out-gif = Animación: GIF (cruce a cruce)
art-out-apng = Animación: APNG (hebra a hebra)
art-out-thermal-300 = Esténcil térmico, 300 ppp (en espejo)
art-out-thermal-203 = Esténcil térmico, 203 ppp (en espejo)
export-saved = Guardado en { $name }
export-downloaded = { $name } descargado
export-copied = Copiado al portapapeles
export-failed = La exportación falló: { $msg }
export-preview = Vista previa

## Print dialog

print-sheet = Hoja
sheet-design = Diseño
sheet-transfer = Hoja de transferencia
sheet-dot-grid = Cuadrícula de puntos
print-paper = Papel
paper-a5 = A5
paper-a4 = A4
paper-a3 = A3
paper-letter = Carta
paper-legal = Legal
paper-tabloid = Tabloide
paper-custom = Personalizado
print-custom-size = Tamaño personalizado
print-custom-w = Ancho del papel
print-custom-h = Alto del papel
print-transfer-preset = Preajuste de hoja de transferencia
    .tooltip = Bordes de cinta de 0,35 mm con marcas de parada, para calcar o transferir con plancha
print-dot-grid-note = Puntos primarios en las esquinas de las celdas, puntos secundarios en sus centros y una barra de 10 mm para comprobar la impresión.
print-unsupported = la impresión no está disponible aquí; usa Descargar PDF
print-orientation = Orientación
orientation-portrait = Vertical
orientation-landscape = Horizontal
print-margin = Margen
print-mm-min = Introduce una longitud de al menos { $min } mm.
print-invalid-fields = Corrige los campos de Impresión resaltados antes de continuar.
print-scale = Escala
print-scale-locked = 100 % (tamaño real)
print-scale-note = Knotwork Studio nunca cambia la escala de una impresión; elige un tamaño de papel o el reparto en páginas.
print-tiling = Repartir en varias páginas
print-overlap = Solapamiento
print-crop-marks = Marcas de corte
print-registration = Marcas de registro
print-scale-bar = Barra de escala ({ $length } mm)
print-mirror = Espejo (transferencia con plancha)
print-view = Vista
print-construction = Líneas de construcción
construction-grey-15 = Gris K 15 %
construction-grey-25 = Gris K 25 %
construction-npb = Azul no fotográfico
print-transfer-lines = Líneas
transfer-edges = Solo bordes
transfer-centreline = Solo línea central
transfer-both = Bordes y línea central
print-line-weight = Grosor de línea
print-ticks = Marcas de parada
print-caption = Pie con recuentos
print-pitch = Separación de los puntos
print-grid-size = Cuadrícula de { $cols } × { $rows } celdas
print-pages =
    { $n ->
        [one] { $n } página
       *[other] { $n } páginas
    }
print-tiles = { $cols } × { $rows } páginas
print-page-map = más un mapa de páginas
print-page-map-heading = Mapa de páginas
print-fits = Cabe en una página
print-drawn = Diseño { $w } × { $h } { $unit }
print-at-100 = Imprime al 100 % / tamaño real — no «ajustar a la página». La barra de la página debe medir { $length } mm.
    .pdf = Imprimir al 100 % / tamaño real - no ajustar a la página
print-do = Imprimir
print-download = Descargar PDF
print-busy = Creando el PDF…
print-sent = Enviado al cuadro de impresión.
print-opened-viewer = El PDF se abrió en un visor; imprímelo desde allí al 100 %.
print-inline-note = Este navegador abre el PDF en una pestaña nueva; imprime desde allí al 100 %.
print-issues = Problemas
print-no-issues = ✓ Sin problemas
print-summary-errors = ● { $errors ->
        [one] { $errors } error
       *[other] { $errors } errores
    } · { $warnings ->
        [one] { $warnings } aviso
       *[other] { $warnings } avisos
    }
print-failed = No se pudo crear el PDF: { $msg }
print-preview = Primera página
fab-c05-page-fit = El diseño ({ $w } × { $h }) no cabe en la página ({ $avail_w } × { $avail_h }).
fab-c05-paper-too-small = El papel es demasiado pequeño para mosaicos con este solapamiento.
fab-c05-too-many-pages = Esto imprimiría más de 1000 páginas.
fab-c05-many-pages = Esto imprime más de 100 páginas; conviene un papel más grande.
fab-s12-validity = El nudo es { $validity }; se imprime tal como está dibujado.
fab-t01-fill = { $count } trazados rellenos en una hoja de transferencia.
fab-t01-line-weight = Un grosor de línea no es 0,25, 0,35 ni 0,5 mm.
fab-fix-enable-tiling = Activar el reparto en páginas
fab-fix-choose-paper = Elegir un papel más grande ({ $paper })
fab-fix-rotate-to-fit = Girar
fab-note-mirrored = En espejo para transferir con plancha.
fab-note-tiled = Repartido en varias páginas con solapamiento.
fab-note-forced = Exportado a pesar de los errores.
fab-c05-thermal-width = El diseño mide { $w } a lo ancho del avance; el ancho imprimible de { $media } es { $avail_w }.
fab-t01-thermal-thin = Las líneas de { $line } puede que no se transfieran desde papel térmico a { $dpi } ppp (al menos { $min }).
fab-note-thermal-rotated = Girado 90° para seguir el avance del papel.
fab-note-thermal-split = Dividido en piezas que se solapan; alinea las marcas de registro.
fab-note-thermal-dpi = Imprime al 100 % en la impresora térmica a la resolución del PNG.
worksheet-grid-too-large = La cuadrícula no cabe con esta separación: como mucho { $max_cols } × { $max_rows } celdas.
dotgrid-name = Nombre
dotgrid-date = Fecha
dotgrid-check-bar = 10 mm - mide para comprobar que la impresión es a tamaño real
label-scale-bar = {"{"}n{"}"} mm
