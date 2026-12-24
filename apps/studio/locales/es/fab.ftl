# DRAFT — machine-assisted, awaiting native review
# Cuadro Exportar (fabricación), mensajes fab-*, asistentes, guías y medición.

## Purposes
purpose-transfer = Hoja de transferencia
purpose-cut-stencil = Esténcil cortado
purpose-laser = Láser
purpose-plotter = Plóter
purpose-cnc = CNC
purpose-solid = Sólido (3D)
purpose-chart = Gráfico (textil)
export-purpose-later = { $purpose } (más adelante)

## Profile, Material, Tool
export-profile = Perfil
export-material = Material
export-tool = Herramienta
export-tool-none = Sin herramienta
export-gate-never-laser = nunca con láser (PVC)
export-gate-laser-only = solo láser
export-gate-thickness = { $t } mm de grosor, la máquina admite { $max } mm
confidence-verified = Verificado
confidence-supported = Respaldado
confidence-convention = Habitual
confidence-unverified = Sin verificar
export-tested-by = probado por { $who } el { $date }
export-untested = no probado por ti
export-min-bridge = puente mínimo { $mm }
format-dxf = DXF

## Cut stencil settings
export-frame-margin = Margen del marco
export-frame-margin-note = Al menos 10 mm; 15 mm por defecto.
export-tracing-tool = Calcado con
tracing-pencil05 = Lápiz 0,5 mm
tracing-pencil07 = Lápiz 0,7 mm
tracing-fineliner04 = Rotulador fino 0,4 mm
tracing-paint = Pincel, rodillo o espray
export-pencil-offset = Desfase de lápiz
export-calibrate = Calibrar…
export-tear-test = Prueba de desgarro…
export-registration = Registro
registration-crosshair = Ranuras en cruz
registration-tick = Agujeros para marcas de lápiz
registration-none = Ninguno
export-registration-pair = Marcas sin repetición
export-repeat = Longitud de repetición
export-flip-set = Juego volteado
export-two-layer = Juego de dos capas (encima y debajo)
export-mat-tiling = Repartir en la base de corte
export-stencil-edits =
    { $n ->
        [one] { $n } cambio del esténcil por una corrección
       *[other] { $n } cambios del esténcil por correcciones
    }
export-stencil-edits-clear = Deshacer los cambios

## Laser and plotter settings
export-kerf-mode = Ancho de corte
kerf-profile-default = Por defecto del perfil ({ $mode })
kerf-baked = Incluido en la geometría
kerf-cam = Dejado al programa de corte
kerf-none = Ninguno
export-kerf = Ancho de corte
export-kerf-effective = En uso: { $mode }, { $mm }
export-layers = Capas
export-score = Marcar
score-centrelines = Líneas centrales
score-edges = Bordes de cinta
score-none = Nada
export-score-under-gaps = Interrumpir el marcado en los cruces por debajo
export-engrave-regions = Grabar las regiones
export-engrave-parity = Qué regiones
parity-both = Todas
parity-a = Tablero A
parity-b = Tablero B
export-engrave-ribbons = Grabar las cintas
export-laser-stencil = Esténcil cortado de lado a lado (comprobación de marco e islas)
export-plotter-mode = Funcionamiento del plóter
plotter-cut = Cuchilla (contornos de cinta)
plotter-draw = Bolígrafo (líneas centrales)
export-order = Orden de los trazados
order-strand = Por hebra
order-layer = Como se dibujó
order-inner-first = Primero el interior
export-under-gap = Hueco por debajo
export-under-gap-none = ninguno
export-pen-width = Ancho del bolígrafo

## Preview and validation
export-preview-stencil = Vista previa — vista Vista previa del esténcil
export-preview-layers = Vista previa — capas de corte, marcado y grabado
size-width-conflict = Una cinta de { $width } mm es demasiado ancha para una celda de { $cell } mm. Aumenta el tamaño de salida o reduce la anchura en Estilo.
hint-break-grid = Haz clic en un punto para desviar el tejido o usa las flechas e Intro.
style-preset-manage = Gestionar ajustes predefinidos y restablecer el estilo
proof-previous = Vista previa anterior. Los ajustes actuales aún no han pasado la validación.
proof-failed = Salida no disponible. Revisa el tamaño y la geometría.
proof-reset-size = Recuperar el tamaño del diseño
proof-try-scale = Vista previa de salida · Escala × { $factor }
proof-try-gap = Vista previa del documento · Todos los huecos a { $gap }
proof-occurrences = { $n } ubicaciones
proof-narrow-bridges = { $n } puentes son demasiado estrechos
proof-all-locations = Mostrar todas las ubicaciones
proof-hide-locations = Ocultar ubicaciones
proof-locate = Localizar
proof-return = Volver al problema
proof-job-only = Solo cambia el tamaño de salida. El diseño conserva sus dimensiones.
proof-edit-style = Cambia todos los huecos del documento, también en otras salidas. Revisa la prueba antes de aplicar el cambio.
proof-apply-output = Aplicar tamaño de salida
proof-apply-style = Editar documento
proof-style-changed = Estilo del documento modificado.
proof-no-improvement = No se reducirían los errores. Prueba otro tamaño o material.
proof-trial-failed = No se puede generar una prueba válida. Prueba un tamaño mayor u otro material.
export-paths =
    { $n ->
        [one] { $n } trazado
       *[other] { $n } trazados
    }
export-islands =
    { $n ->
        [one] { $n } isla
       *[other] { $n } islas
    }
proof-try-margin = Vista previa con un margen de marco de { $margin }
proof-apply-margin = Aplicar margen del marco
proof-margin-frame = Se mantiene la longitud del lado más largo del marco. El motivo cambia de tamaño para caber en el marco.
proof-margin-art = El motivo conserva su tamaño. Se desplaza el borde exterior del marco.
proof-fab-boundary = El motivo terminado se mide por los trazados para este uso, sin el marco. Los trazados de corte y de herramienta pueden sobresalir de los bordes de cinta que aparecen en Análisis.
export-narrowest-bridge = puente más estrecho { $mm }
export-validation = Validación
export-validating-layout = Disponiendo…
export-validating-checks = Comprobando…
export-validating-preview = Dibujando la vista previa…
export-no-knot = El diseño no se puede entrelazar.
export-errors = Errores
export-warnings = Avisos
export-notes = Notas
export-show-location = Mostrar dónde está
export-measured = medido { $measured }
export-measured-limit = { $measured }, límite { $limit }
export-loc-point = en { $x } × { $y } mm
export-loc-island = Isla { $id } en { $x } × { $y } mm
export-loc-bridge = Puente en el cruce { $id } ({ $x } × { $y } mm)
export-loc-crossing = Cruce { $id }
export-loc-strand = Hebra { $id }
export-loc-path = { $layer } trazado { $id }
export-loc-layer = capa { $layer }
export-loc-page = página { $page }
export-blocked = { $errors ->
        [one] { $errors } error bloquea la exportación.
       *[other] { $errors } errores bloquean la exportación.
    }
export-force = Forzar
export-force-title = ¿Exportar a pesar de estos errores?
export-force-note = El archivo deja constancia de que se forzó. La máquina puede producir piezas que se caen o se rompen.
export-force-confirm = Permitir la exportación con estos errores
export-do-forced = Exportar de todos modos
export-saved-forced = Exportado a pesar de los errores: { $name }
history-apply-fix = Corrección: { $fix }

## Words used in report messages
fab-word-window = ventana
fab-word-gap = Hueco
fab-word-cut = Corte
fab-word-score = Marcado
fab-word-engrave = Grabado
fab-word-registration = Registro

## knotwork-fab report messages
fab-c01-island = Una pieza de { $area } se caería (una isla).
fab-c01-not-computed = No se calcularon las islas para esta disposición.
fab-c02-bridge = El puente { $width } es más estrecho que { $required }.
fab-bridge-below = Antes del redondeo, el ancho del puente está justo por debajo del mínimo de { $required }.
fab-feature-below = Antes del redondeo, la medida de «{ $feature }» está justo por debajo del mínimo de { $min }.
fab-c02-not-measured = No se midieron los puentes para esta disposición.
fab-c03-feature = { $feature } mide { $width }, por debajo del mínimo de { $min }.
fab-c04-small-part = Una pieza suelta es menor que { $min }.
fab-c05-bed-fit = El diseño ({ $w } × { $h }) no cabe en { $bed } ({ $bed_w } × { $bed_h }).
fab-c05-job-size = El trabajo ({ $w } × { $h }) es mayor que { $bed } ({ $bed_w } × { $bed_h }).
fab-c06-open =
    { $count ->
        [one] { $count } trazado de corte está abierto.
       *[other] { $count } trazados de corte están abiertos.
    }
fab-c07-duplicate = Dos segmentos de corte están superpuestos (un corte doble).
fab-c08-forbidden = El archivo contiene un elemento que este perfil rechaza ({ $construct }).
fab-c08-stroke-as-geometry = Los trazos se cortarían como contornos ({ $construct }).
fab-c09-paths = { $count } trazados superan el límite de { $max } de este perfil.
fab-c09-nodes = { $count } nodos superan el límite de { $max } de este perfil.
fab-c10-empty = No hay nada que cortar.
fab-c10-format-not-accepted = Este perfil no admite archivos { $format }.
fab-c10-implausible-size = Un tamaño de { $size } parece poco probable; revisa las unidades.
fab-c10-unit-decl = El archivo { $format } no puede declarar sus unidades para este perfil.
fab-c11-colour-clash = Dos capas comparten el color de la capa { $layer }.
fab-c11-layer-missing = El perfil no tiene color para la capa { $layer }.
fab-c12-negative = El desfase de lápiz es negativo.
fab-c12-offset-refused = Un desfase de lápiz de { $offset } cerraría una ventana; como mucho funciona { $max }.
fab-c12-offset-too-large = Un desfase de lápiz de { $offset } supera la mitad del hueco más pequeño ({ $gap }).
fab-c12-offset-with-paint = Hay un desfase de lápiz de { $offset } para pintura; la pintura no lo necesita.
fab-s03-bridge-length = Un puente de { $length } de largo supera { $max }.
fab-s05-small-piece =
    { $count ->
        [one] { $count } recorte es menor que { $min } (hoja de cuchilla).
       *[other] { $count } recortes son menores que { $min } (hoja de cuchilla).
    }
fab-s06-never-laser = { $material } nunca debe cortarse con láser ({ $profile }).
fab-s06-laser-only = { $material } solo se corta con láser, no con { $profile }.
fab-s06-thickness = { $material } es más grueso de lo que { $profile } puede cortar.
fab-s06-clearance = { $material } es más grueso que el paso de rodillos de { $profile }.
fab-s06-blade-exposure = { $material } es más grueso que la salida de cuchilla de { $profile }.
fab-s06-width = El esténcil es más ancho de lo que { $profile } admite para { $material }.
fab-s06-untested-material = { $material } aún no tiene prueba de desgarro.
fab-s07-no-frame = El esténcil no tiene marco.
fab-s07-margin = El margen del marco es menor de 10 mm.
fab-s07-margin-setting = El ajuste del margen del marco es menor de 10 mm.
fab-s07-marks =
    { $count ->
        [one] { $count } marca de registro no está dentro del margen del marco.
       *[other] { $count } marcas de registro no están dentro del margen del marco.
    }
fab-s09-scale-to-legal = Ampliar el diseño × { $s } hace válidos todos los puentes y detalles.
fab-n01-depth = Una fresa en V de { $bit }° corta { $depth } de profundidad para una cinta de { $width }.
fab-n01-depth-stock = La profundidad de corte de { $depth } deja menos de 1 mm del material { $stock }.
fab-n01-inlay = Taracea: cajeado de { $pocket } de profundidad, profundidad inicial de la pieza { $start }, holgura para cola { $gap } (cinta de la pieza { $plug_width }); configura estos valores en la trayectoria de taracea en V.
fab-n01-pocket-stock = El cajeado de taracea de { $depth } de profundidad deja menos de 1 mm del material { $stock }.
fab-n01-layers = No se pudieron crear las capas CNC: { $error }
fab-k01-width = El ancho de cinta { $width } es más estrecho de lo que trabaja { $tool } ({ $min }).
fab-k01-gap = El hueco { $gap } es más estrecho de lo que necesita { $tool } ({ $min }).
fab-k01-radius = Una curva interior de radio { $radius } es más cerrada de lo que sigue { $tool } ({ $min }).
fab-c13-build = No se pudo construir el sólido: { $error }
fab-c13-manifold = La malla no es un sólido cerrado: aristas abiertas { $edges }, invertidas { $inconsistent }, vértices pellizcados { $vertices }, triángulos degenerados { $degenerate }.
fab-c13-shells = El sólido se divide en { $shells } piezas.
fab-c13-ring-id = El diámetro interior no es el de la talla del anillo ({ $id }).
fab-c13-ring-stretch = El diseño se estira un { $pct } % para rodear el anillo ({ $design } para { $circumference }); dimensiónalo con el anillo.
fab-c13-seam = La fuente no está envuelta: sus bordes se encuentran en la junta del anillo.
fab-c13-wall = La sección es más fina que la pared mínima del material ({ $min }).
fab-c13-wire = La hebra es más fina que el alambre mínimo del material ({ $min }).
fab-c13-mesh = Triángulos: { $triangles }, { $volume }, sección { $section } { $width } × { $thickness }, altura del entrelazado { $weave_height }.
fab-c13-weight = Unos { $grams } en este material.
fab-c13-overhang = El { $pct } % de la superficie sobresale más de 45° en esta posición; necesita soportes.
fab-c03-clearance = Una abertura entre hebras es más estrecha que la holgura del material ({ $min }).
fab-c03-detail = La altura del entrelazado está por debajo del detalle más pequeño del material ({ $min }).
fab-m01-triangles = La malla tiene más de { $max } triángulos.

## Fixes
fab-fix-scale-to-legal = Escalar × { $s } a { $w } × { $h }
fab-fix-widen-gap = Ensanchar el hueco a { $gap }
fab-fix-widen-gap-all = Ensanchar todos los huecos a { $gap }
fab-fix-add-bridge = Añadir un puente ({ $width })
fab-fix-merge-island = Eliminar la isla
fab-fix-simplify = Simplificar a { $tol }
fab-fix-split-pages = Repartir en la base de corte
fab-fix-auto-close = Cerrar trazados a menos de { $tol }
fab-fix-remove-construct = Quitarlo
fab-fix-remove-duplicate = Quitar el corte doble
fab-fix-switch-profile = Usar { $profile }
fab-fix-switch-material = Usar { $material }
fab-fix-set-pencil-offset = Poner el desfase de lápiz en { $offset }
fab-fix-set-frame-margin = Poner el margen del marco en { $margin }
fab-fix-reduce-depth = Usar una fresa en V de { $bit }°
fab-fix-thicken-strand = Engrosar la hebra a { $to }
fab-fix-island-gone = Esa isla ya no existe; se vuelve a validar.
fab-fix-needs-caller = Esta corrección necesita que elijas algo (perfil, material o posición).
fab-fix-not-applicable = Esta corrección no se aplica aquí.

## Export notes
fab-note-72dpi = Silhouette Studio solo conserva el tamaño a 72 ppp; comprueba el tamaño tras importar.
fab-note-bureau-test-cut = Los talleres cobran los cortes fallidos; encarga primero una prueba pequeña.
fab-note-dxf-size = Silhouette Studio ignora las unidades DXF; comprueba tras importar que 1 unidad = 1 mm.
fab-note-easel-dxf = Easel necesita trazados DXF unidos; ya están unidos.
fab-note-glowforge-score = Glowforge corta cada trazo; pon la capa azul en Score.
fab-note-missing-glyph = El glifo zoomorfo { $glyph } no está instalado; sus extremos se dibujan en punta.
fab-note-kerf-baked = El ancho de corte está incluido en los contornos.
fab-note-kerf-cam = Pon el desfase de corte en { $kerf } en el programa de corte.
fab-note-knife-tape = Pega con cinta los cuatro lados a la base; 11 pulgadas de ancho como máximo.
fab-note-mat-tiled =
    { $sections ->
        [one] { $sections } sección de base, alineada con las marcas de registro.
       *[other] { $sections } secciones de base, alineadas con las marcas de registro.
    }
fab-note-one-sheet = Corta una sola lámina de película cada vez.
fab-note-tabs = Knotwork Studio no añade pestañas de sujeción; los puentes sujetan las piezas.
fab-note-tool-case-leather = Humedece el cuero antes de trabajarlo.
fab-note-tool-oak-gap = En roble, deja el hueco en 3,5 mm como mínimo.
fab-note-two-layer = Dos esténciles: encima y debajo comparten las marcas de registro.
fab-note-weed-negatives = Pela las ventanas cortadas antes de levantar el esténcil.
fab-note-xtool-unverified = xTool usa la paleta de LightBurn; aún no probado en la máquina.
fab-note-casting-shrink = El metal fundido encoge un 3 % aprox. tras el pulido; la fundición respeta la talla del anillo.
fab-note-stl-units = STL no tiene unidades: los números son milímetros.
fab-note-obj-units = OBJ no tiene unidades: los números son milímetros (importa a escala 1 en una escena en milímetros).
fab-note-document-embedded = El documento de Knotwork va dentro del 3MF.
fab-note-inlay = La pieza (INLAY_M) está en espejo y a la derecha del cajeado (INLAY_F).
fab-note-heightmap = El blanco es la parte superior de una pasada por encima y el negro el fondo; la escala está en el texto PNG "knot:heightmap".

## Material notes
fab-material-note-pet-100 = El más fácil de cortar y el menos duradero; tan ligero que el viento lo levanta.
fab-material-note-pet-190 = El predeterminado del plóter; algo menos duradero que el de 10 mil.
fab-material-note-pet-250 = La película más usada en interiores; los detalles finos salen bien.
fab-material-note-pet-360 = Rodillos solo sobre superficies planas; no para decoración fina.
fab-material-note-petg-laser = Material láser de taller; hace falta un marco.
fab-material-note-pp-sheet = Sin datos del fabricante; registra una prueba de desgarro antes de confiar en él.
fab-material-note-ldpe = Esténciles de letras cortados con láser; para espray.
fab-material-note-lldpe = Material para pistola de pintura; no se recomiendan rodillos ni pinceles.
fab-material-note-board = Solo láser; deja 1 mm de margen.
fab-material-note-vinyl = De un solo uso; nunca con láser (PVC).
fab-material-note-card-diode = Cartulina para láser de diodo.
fab-material-note-cast-shrink = El metal fundido encoge un 3 % aprox. tras el pulido.

## Calibration wizards
cal-pencil-title = Calibrar el desfase de lápiz
cal-tear-title = Registrar una prueba de desgarro
cal-base = Calibrando { $material }; el resultado se guarda como material tuyo.
cal-pencil-step1 = Corta el cuadrado de prueba de 20 mm.
cal-download-square = Descargar el cuadrado de prueba (SVG)
cal-pencil-step2 = Calca la ventana tres veces con tu lápiz.
cal-pencil-step3 = Mide el borde exterior del grafito y escribe las lecturas en mm.
cal-readings = Lecturas (mm)
cal-pencil-result = Desfase de lápiz { $mm } mm
cal-err-too-few = Escribe al menos tres lecturas.
cal-err-unreadable = Una lectura no es un número.
cal-err-spread = Las lecturas difieren en más de 0,2 mm; vuelve a medir.
cal-err-no-survivor = No resistió ningún puente; prueba un material más grueso.
cal-tear-help = Corta la probeta y luego calca 20 veces, pasa el rodillo 20 veces y limpia 5 veces. Desmarca cada puente que se haya roto.
cal-tear-width = Ancho del puente
cal-tear-cell = El puente de { $w } mm × { $l } mm resistió
cal-tear-result = Puente mínimo { $min }, puente más largo { $len }
cal-who = Probado por
cal-tool = Herramienta
cal-save = Guardar en mis materiales
cal-saved = { $material } guardado
cal-save-failed = No se han podido guardar los ajustes de fabricación: { $msg }
cal-download-preset = Descargar el archivo del material

## Fit wizards
fit-field-open = Ajustar a un campo…
fit-length-open = Ajustar a una longitud…
fit-field-title = Ajustar a un campo
fit-length-title = Ajustar a una longitud
fit-field-width = Ancho del campo
fit-field-height = Alto del campo
fit-margin = Margen
fit-keep-cell = Mantener el tamaño de celda
fit-field-row = { $cols } × { $rows } celdas de { $cell }: { $w } × { $h } mm, holgura { $slack }
fit-length-strip = { $border }: el recorrido se escala a la longitud útil con el tamaño de celda del estilo y el número de repeticiones queda fijo.
fit-length-target = Longitud
fit-length-excluded = Excluido (hebilla, agujeros)
fit-length-stretch = Estiramiento (%)
fit-length-row = { $repeats } repeticiones ({ $cells } celdas) de { $cell }, estiramiento { $stretch } %: { $length }
fit-length-spacer = y un separador de { $mm }
fit-intent = Cambiar la cuadrícula puede modificar el entrelazado y eliminar las rupturas que queden fuera. Para cambiar solo el tamaño, usa Imprimir o Exportar.
fit-positive = { $field } debe ser mayor que 0 mm.
fit-nonnegative = { $field } debe ser de al menos 0 mm.
fit-invalid-stretch = Escribe el porcentaje de estiramiento en cifras.
fit-current = Actual
fit-proposed = Propuesta
fit-breaks = Rupturas: { $n }
fit-cell = Celda: { $cell }
fit-slack = Holgura: { $slack }
fit-show-all = Mostrar los { $count } tamaños
fit-none = Nada encaja; prueba un campo más grande o un margen más pequeño.
fit-apply = Aplicar
history-fit-field = Ajustado a un campo: { $cols } × { $rows }
history-fit-length = Ajustado a una longitud: { $repeats } repeticiones

## Tool-aware warnings (Style panel)
tool-ok = El diseño es adecuado para esta herramienta.

## Guides, dimensions and measure
tool-measure = Medir
    .tooltip = Arrastra para medir una distancia y un ángulo en mm
guides-title = Guías
guides-dimensions = Cotas
guides-snap = Ajustar a pivotes y puntos
guides-help = Arrastra una guía desde una regla; devuélvela a la regla o haz doble clic en ella para quitarla.
guide-x = Guía vertical en { $pos }
guide-y = Guía horizontal en { $pos }
guide-tooltip = Guía en { $pos }: arrastra para moverla, doble clic para quitarla
guide-remove = Quitar la guía
guide-axis = Dirección de la guía
guide-axis-x = Vertical
guide-axis-y = Horizontal
guide-position = Posición de la guía (mm)
guide-add = Añadir guía
guides-clear = Borrar las guías
snap-primary-dot = punto primario
snap-secondary-dot = punto secundario
snap-pivot = pivote
measure-label = { $length } · { $angle }°
measure-readout = Medido: { $m }
measure-clear = Borrar
a11y-guide-added = Guía añadida en { $pos }
a11y-guide-removed = Guía quitada
