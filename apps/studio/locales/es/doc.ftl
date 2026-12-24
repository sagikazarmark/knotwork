# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — ciclo de vida del documento, plantillas, compartir, aleatorio e importación (es).
# Términos según locales/es/GLOSSARY.md.

## lifecycle

doc-new = Nuevo
doc-new-free = Nuevo grafo libre
doc-open = Abrir…
doc-open-recent = Abrir recientes
doc-recent-empty = No hay documentos recientes
doc-recent-missing = Este archivo ya no está
doc-clear-recent = Borrar la lista
doc-save = Guardar
doc-download = Descargar
doc-save-as = Guardar como…
doc-download-as = Descargar como…
doc-file-name = Nombre del archivo
doc-template-note = Plantilla original: { $note } Licencia: { $licence }.
doc-share = Compartir…
doc-random = Aleatorio…
doc-import = Importar…
doc-downloaded-copy = { $name } — copia descargada
doc-saved = Guardado
doc-saved-at = Guardado { $time }
doc-autosaved = Guardado automáticamente { $time }
doc-autosaved-not-downloaded = Guardado automáticamente { $time } — aún no descargado
doc-downloaded = { $name } descargado — míralo en tu carpeta Descargas.
doc-saved-to = { $name } guardado
doc-download-bar = Este navegador solo guarda tu trabajo para recuperarlo. Descarga tu archivo para conservarlo.
doc-download-now = Descargar tu archivo
doc-unsaved-title = Cambios sin guardar
doc-unsaved-body = ¿Guardar los cambios en «{ $name }» antes de continuar?
doc-dont-save = No guardar
doc-cancel = Cancelar
doc-recover-title = ¿Recuperar el trabajo sin guardar?
doc-recover-body = ¿Recuperar el trabajo sin guardar de «{ $name }» del { $time }?
doc-recover-privacy = La copia se guardó solo en este dispositivo; no se ha enviado nada a ninguna parte.
doc-recover-more =
    { $n ->
        [one] Después de este se puede recuperar { $n } documento más.
       *[other] Después de este se pueden recuperar { $n } documentos más.
    }
doc-recover = Recuperar
doc-discard = Descartar
doc-keep = Guardar para más tarde
doc-recover-gone = La copia de recuperación de «{ $name }» ya no está.
doc-autosave-failed = Falló el guardado automático: { $msg }
doc-drop = Suelta un archivo .knot, o un SVG/PNG exportado por Knotwork Studio, para abrirlo
doc-underlay = «{ $name }» no contiene ningún documento de Knotwork — usa Importar imagen de fondo… para calcarlo.
doc-rejected = No se puede abrir: { $reason }
doc-opened-embedded = El documento incrustado en «{ $name }» se abrió como documento nuevo.
doc-opened-code = El código compartido se abrió como documento nuevo.
a11y-opened = { $name } abierto
a11y-opened-copy = Se ha abierto una copia de { $name }
a11y-autosaved = Guardado automáticamente para recuperarlo
err-permission-denied = Permiso denegado — elige dónde guardar con Guardar como…
err-not-found = No encontrado: { $what }
err-unsupported = No disponible aquí: { $what }
err-io = No se pudo leer o escribir el archivo: { $msg }
err-quota = El almacenamiento del navegador está lleno — descarga tu archivo ahora.
err-internal = Algo salió mal: { $msg }

## Templates

templates-all = Todas
templates-thumb-alt = { $title }, vista Terminada
templates-licence = Licencia: { $licence }
template-kind-plait = Trenza
template-kind-frame = Marco
template-kind-cross = Cruz
template-kind-window = Ventana
template-kind-rings = Anillos
template-kind-trefoil = Trébol
template-kind-solomon = Nudo de Salomón
template-kind-emblem = Emblema

## Share

share-title = Compartir
share-code-aria = Código compacto
share-copy-code = Copiar el código
share-copy-link = Copiar el enlace
share-sheet = Compartir…
share-text = Un nudo hecho con Knotwork Studio
share-code-copied = Código copiado
share-link-copied = Enlace copiado
share-url-aria = Enlace para compartir
share-qr-aria = Código QR del enlace
share-qr-too-long = Este código es demasiado largo para un código QR; comparte el enlace o el archivo .knot.
share-losses = No incluido en el código
share-loss-style = Estilo (ancho, hueco, colores): el código solo lleva la cuadrícula, las rupturas, las máscaras y el borde
share-loss-flips = inversiones de cruces sueltos
share-loss-stitch = parámetros de punto
share-loss-terminations = terminaciones
share-loss-overrides = ajustes por hebra
share-privacy = Nada sale de este dispositivo salvo que envíes tú este enlace. El código describe solo el tamaño de la cuadrícula, las rupturas y las máscaras.
share-grid-only = Los códigos compactos solo existen para diseños en cuadrícula — comparte el archivo .knot.
share-half-rows = Los códigos compactos solo llevan filas enteras; esta cuadrícula tiene media fila — comparte el archivo .knot.
share-too-large = Los códigos compactos llevan cuadrículas de hasta { $max } × { $max } — comparte el archivo .knot.
share-paste = Pegar un código
share-paste-button = Pegar
share-open = Abrir
share-code-error-at = Carácter { $index }: { $msg }
share-code-error = No se puede leer este código: { $msg }

## Random

random-title = Diseño aleatorio
random-density = Densidad
random-wall = Longitud de las series de rupturas
random-wall-min = Serie más corta
random-wall-max = Serie más larga
random-sym-none = Ninguna
random-sym-four-fold = Cuádruple
random-filters = Filtros
random-filter-tails = Sin colas
random-filter-donuts = Sin regiones de una celda
random-filter-twists = Sin torsiones
random-filter-sinks = Sin sumideros
random-filter-ladders = Sin escaleras
random-single = Una sola hebra
random-masks = Usar las máscaras actuales
random-masks-none = La cuadrícula no tiene máscaras
random-border-open = Borde abierto
random-seed = Semilla
random-copy-seed = Copiar
random-seed-copied = Semilla copiada
random-shuffle = Nueva semilla
random-seed-invalid = La semilla es un número entero de 0 a 18446744073709551615.
random-generate = Generar
random-determinism = La misma semilla y los mismos ajustes dan el mismo diseño en esta versión de Knotwork Studio.
random-result = { $label }: { $strands }.
random-single-failed = Con estos ajustes no fue posible llegar a una sola hebra.
history-random = Aleatorio { $cols }×{ $rows }, semilla { $seed }
a11y-random = { $label }; { $strands }

## Import

import-title = Importar
import-help = Pega un enlace de celtic-knot-maker, un mapa ASCII (una línea «W H» y luego el mapa) o un código de Knotwork. No se envía nada a ninguna parte.
import-kind = Tipo
import-kind-auto = Detectar
import-kind-ckm = enlace de celtic-knot-maker
import-kind-ascii = mapa ASCII
import-kind-compact = código o enlace de Knotwork
import-detected = Detectado: { $kind }
import-text = Texto para importar
import-preview = Cuadrícula { $size }, { $strands }
import-losses = No importado
import-assumptions = Supuesto
import-open = Abrir como documento nuevo
import-opened = { $kind } importado como documento nuevo.
import-empty = Pega algo para importar.
import-error = No se puede importar: { $msg }
new-document-title = Nuevo documento
new-home-title = ¿Por dónde quieres empezar?
new-home-note = Crea tu propio diseño o empieza con una plantilla.
new-home-create = Cuadrícula, polar, grafo libre y más.
new-from-template = Desde plantilla
new-create-tab = Crear
new-grid = Cuadrícula
new-inspiration = Un poco de inspiración
new-builtin = Incluido
new-source-note = Configura la fuente antes de crear. Las dimensiones cuentan celdas; la apariencia y el tamaño físico se ajustan en el editor.
new-free-note = Empieza con una estructura vacía. Añade el primer vértice en el editor después de crear.
new-template-copy-note = Crea una copia editable con el estilo y la atribución de la plantilla. El original permanece en el catálogo.
new-select-template = Selecciona una plantilla disponible que coincida con los filtros.
new-search = Buscar plantillas
new-no-templates = No hay plantillas coincidentes. Cambia la búsqueda o el filtro de paquete.
new-import-packs = Importar / gestionar paquetes de patrones…
new-back = Volver al nuevo documento
new-create-copy = Crear copia editable
new-preview-label = Vista previa
new-preview-large = La vista previa de este diseño grande estará disponible en el editor después de crearlo.
new-underlay-needs-document = Crea o abre un documento antes de importar una imagen de referencia.

new-home-label = Inicio
new-home-create-title = Crear un documento
new-home-template-title = Empezar con una plantilla
new-home-template-note = Encuentra un punto de partida. Hazlo tuyo.
new-choose-source = Elegir una fuente
new-browse-templates = Explorar plantillas
new-continue = Continuar un documento
new-choose-source-note = Elige cómo construir tu diseño
new-source-grid-note = Filas y columnas. Empieza con una trenza continua.
new-source-free-note = Coloca vértices y dibuja aristas a mano.
new-source-polar-note = Distribuye las celdas en anillos y sectores.
new-source-lattice-note = Disposiciones triangulares, hexagonales o inclinadas.
new-source-wrapped-note = Continúa una retícula alrededor de un cilindro o un toro.
new-source-border-note = Repite una unidad en un trazado recto o rectangular.
new-cols-cells = Columnas (celdas)
new-rows-cells = Filas (celdas)
new-grid-units-note = Empieza con hasta 120 celdas por lado. En Diseño puedes ampliar a 200 o ajustar el tamaño físico.
new-default-style-note = Empieza con el estilo predeterminado. Ajusta la apariencia en el editor.
new-no-document-note = No hay un documento activo. Elige dónde empezar.
new-keep-current-note = El documento actual permanece abierto hasta que crees el nuevo.
new-cancel-home = Cancelar · volver al inicio
new-cancel-document = Cancelar · volver al documento
new-create-document = Crear documento

doc-retry = Reintentar
doc-recovery-copies = Copias de recuperación…
doc-persistence-error-title = No se pudieron guardar los cambios
