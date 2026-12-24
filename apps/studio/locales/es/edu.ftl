# DRAFT — machine-assisted, awaiting native review
# Paquetes de motivos, lecciones, ejercicios, corpus histórico y
# fichas. El contenido de los paquetes
# (títulos, instrucciones, preguntas, pistas) viene de i18n/<idioma>/*.ftl de
# cada paquete.

## Pattern packs

packs-title = Paquetes de motivos
packs-import = Importar paquete…
packs-import-note = Elige un archivo .knotpack (o .zip): una carpeta de paquete de motivos comprimida, con pack.json en su raíz. Knotwork Studio lo comprueba y muestra lo que contiene antes de instalar nada. Se queda en este dispositivo.
packs-imported = Paquete de motivos «{ $name }» añadido.
packs-import-failed = Este paquete no se puede usar: { $msg }
packs-remove = Quitar
packs-bundled = Incluido
packs-counts =
    { $templates ->
        [one] { $templates } plantilla
       *[other] { $templates } plantillas
    }, { $lessons ->
        [one] { $lessons } lección
       *[other] { $lessons } lecciones
    }, { $exercises ->
        [one] { $exercises } ejercicio
       *[other] { $exercises } ejercicios
    }, { $corpus ->
        [one] { $corpus } entrada del corpus
       *[other] { $corpus } entradas del corpus
    }
packs-not-kept = Demasiado grande para conservarlo al cerrar Knotwork Studio: vuelve a importarlo la próxima vez.
packs-page-note = Los paquetes de motivos son archivos normales. Tú eliges qué importar y exportas un paquete tú mismo para compartirlo; Knotwork Studio no tiene galería en línea y no envía nada a ninguna parte.
packs-source-imported = Importado
packs-no-licence = sin licencia
packs-presets =
    { $n ->
        [one] { $n } preajuste
       *[other] { $n } preajustes
    }
packs-shadows =
    { $n ->
        [one] Sustituye un elemento cargado antes: { $ids }
       *[other] Sustituye { $n } elementos cargados antes: { $ids }
    }
packs-integrity-verified = Sellado: los archivos están intactos.
packs-integrity-unsealed = Sin sellar (comprimido a mano).
packs-integrity-mismatch = Los archivos cambiaron después de crear el paquete.
packs-enabled = Usar este paquete
packs-export = Exportar .knotpack…
packs-exported = Paquete { $name } exportado.
packs-preview-label = Comprobación del paquete
packs-preview-title = Comprueba «{ $name }» antes de instalarlo
packs-preview-meta = { $id } { $version } · Licencia: { $licence }
packs-preview-replaces = Sustituye la versión instalada { $version }.
packs-preview-ok = No se encontraron problemas.
packs-preview-errors =
    { $n ->
        [one] Un error: este paquete no se puede instalar.
       *[other] { $n } errores: este paquete no se puede instalar.
    }
packs-preview-warnings =
    { $n ->
        [one] Un aviso.
       *[other] { $n } avisos.
    }
packs-preview-shadows =
    { $n ->
        [one] Sustituye un elemento ya cargado:
       *[other] Sustituye { $n } elementos ya cargados:
    }
packs-install = Instalar
packs-cancel = Cancelar
packs-make-title = Guardar mi trabajo como paquete
packs-make-note = Pone el diseño abierto (con sus cápsulas) como plantilla, su estilo como preajuste y tus materiales calibrados en un único archivo .knotpack sellado, para guardarlo o compartirlo.
packs-make-id = ID del paquete (proveedor.nombre)
packs-make-name = Nombre
packs-make-licence = Licencia (SPDX)
packs-make-include = Contenido
packs-make-design =
    { $capsules ->
        [0] El diseño abierto como plantilla
        [one] El diseño abierto como plantilla, con su cápsula
       *[other] El diseño abierto como plantilla, con sus { $capsules } cápsulas
    }
packs-make-style = Su estilo como preajuste
packs-make-materials =
    { $n ->
        [0] Mis materiales calibrados (aún ninguno)
        [one] Mi material calibrado
       *[other] Mis { $n } materiales calibrados
    }
packs-make-save = Guardar .knotpack…
packs-make-saved = Paquete «{ $name }» guardado.
packs-make-failed = No se puede crear el paquete: { $msg }
packs-make-bad-id = Da al paquete un ID como tunombre.nudos: minúsculas, cifras, _ y - unidos por puntos; knot.* está reservado.
packs-make-bad-licence = Indica la licencia como ID SPDX, por ejemplo CC0-1.0 o CC-BY-4.0.
packs-make-empty = Elige qué poner en el paquete.

## Learning sections

templates-cat-allen = Nudos elementales de Allen
templates-cat-border = Tiras de cenefa
templates-cat-other = Más plantillas
corpus-date-circa = h. { $year }
corpus-date-range = { $from }–{ $to }

## Lessons

lesson-steps = Pasos de la lección
lesson-step-of = Paso { $n } de { $total }
lesson-step-opened = Paso { $n }: { $title }
lesson-leave = Salir de la lección
lesson-locked-size = El tamaño de la cuadrícula está fijo en este paso; puedes colocar rupturas.
lesson-locked-breaks = La cuadrícula y sus rupturas están fijas en este paso.
lesson-predict-first = Primero predice: los recuentos aparecen después de Revelar.
lesson-skip = Saltar
lesson-reveal = Revelar
lesson-reveal-disabled = Responde a cada pregunta (o sáltala) para revelar
lesson-facts = Lo que muestra el nudo
lesson-next = Paso siguiente
lesson-finish = Terminar la lección
lesson-finished = Lección completada. ¡Muy bien!
lesson-design-missing = El diseño «{ $id }» de este paso no está en ningún paquete de motivos cargado.
prediction-correct = Dijiste { $guess }; es { $answer }. ¡Correcto!
prediction-off-by = Dijiste { $guess }; es { $answer }.
prediction-skipped = Saltado; es { $answer }.
prediction-not-computable = La respuesta no se puede calcular para este diseño.
edu-count-hidden = número oculto hasta revelar
edu-validity-hidden = validez oculta hasta revelar
edu-counts-after-reveal = Las hebras, los cruces y la validez aparecen después de Revelar
edu-pivot-announce = fila { $r }, columna { $c }: { $state ->
        [none] sin ruptura
        [horizontal] ruptura horizontal
       *[vertical] ruptura vertical
    }
edu-locked-size = El tamaño de la cuadrícula está fijo en esta lección.
edu-locked-breaks = Las rupturas están fijas en esta lección.

## Historical corpus

corpus-citation = Cita
corpus-licence-note = Imágenes
corpus-reconstruction = Sobre esta reconstrucción
corpus-reviewed-by = Comprobado con la fuente por { $name }.
corpus-region-irish = Irlandés
corpus-region-northumbrian = Northumbrio
corpus-region-welsh = Galés
corpus-region-pictish = Picto
corpus-region-scottish = Escocés
corpus-region-other = Otro
corpus-confidence-exact = Exacta
corpus-confidence-close = Aproximada
corpus-confidence-schematic = Esquemática
corpus-open-read-only = Abrir en solo lectura
corpus-open-copy = Abrir una copia
corpus-opened-read-only = Abierto en solo lectura: la cuadrícula y sus rupturas están bloqueadas. Abre una copia para editarlo.
corpus-opened-copy = Abierto como copia editable.

## Lessons in Learning

lessons-title = Lecciones
lessons-note = Recorridos de lecciones de los paquetes de motivos: cada paso abre un diseño, te pide una predicción y luego revela. El progreso se guarda solo en este dispositivo.
lessons-steps =
    { $n ->
        [one] { $n } paso
       *[other] { $n } pasos
    }
lessons-start = Empezar
lessons-resume = Seguir en el paso { $n }
lessons-reset = Reiniciar el progreso

## Pack Templates, exercises and the corpus

templates-repeat =
    { $n ->
        [one] repetición { $n } celda
       *[other] repetición { $n } celdas
    }
templates-unverified = sin verificar
    .tooltip = Las posiciones de las rupturas se leyeron de las figuras de Allen y aún no se han comprobado con las láminas.
templates-allen-note = Los ocho nudos elementales de J. Romilly Allen (1904) como tiras de cuadrícula con su repetición, listos para usar como módulos de cenefa. Los nudos marcados sin verificar aún deben compararse con las láminas de Allen.
exercises-title = Ejercicios
exercises-note = Practica el método del grafo: predice un número o cambia el diseño hasta que Comprobar diga que está bien. Las pistas llegan de una en una.
exercises-start = Empezar
exercise-panel = Ejercicio
exercise-leave = Salir del ejercicio
exercise-your-strands = Tu respuesta: ¿cuántas hebras?
exercise-your-crossings = Tu respuesta: ¿cuántos cruces?
exercise-build-note = Edita el diseño en el lienzo y luego pulsa Comprobar.
exercise-check = Comprobar
exercise-hint = Pista ({ $n } de { $total })
exercise-hints = Pistas
exercise-reveal = Mostrar la respuesta
exercise-correct = Correcto — ¡muy bien!
exercise-not-yet = Todavía no. Inténtalo otra vez o pide una pista.
exercise-no-guess = Escribe primero tu respuesta.
exercise-error = Este diseño no se puede comprobar: { $msg }
exercise-answer-strands =
    { $n ->
        [one] La respuesta es { $n } hebra.
       *[other] La respuesta es { $n } hebras.
    }
exercise-answer-crossings =
    { $n ->
        [one] La respuesta es { $n } cruce.
       *[other] La respuesta es { $n } cruces.
    }
exercise-answer-design = La respuesta, dibujada junto a tu diseño:
exercise-open-answer = Abrir la respuesta como copia
exercise-answer-fingerprints = Se acepta cualquier diseño cuyas hebras coincidan: { $n ->
        [one] { $n } hebra
       *[other] { $n } hebras
    } con { $passes } pasadas.
exercise-source = Según: { $source }
corpus-title = Corpus histórico
corpus-note = Reconstrucciones de entrelazados de manuscritos y piedras talladas, dibujadas como diseños — nunca fotografías. Cada una indica su fuente y dónde se puede ver una imagen con licencia.
corpus-filter = Filtrar por región

## Worksheets: the printed text, then the dialog

worksheet-title = Nudo celta: cuenta las hebras
worksheet-answer-key = solucionario
worksheet-name = Nombre
worksheet-class = Clase
worksheet-date = Fecha
worksheet-prompt-l1 = Une los puntos con diagonales y completa la trenza. Escribe cuántas hebras tiene.
worksheet-prompt-l2 = Completa los arcos y entrelaza por encima y por debajo. Cuenta las hebras y escribe mcd(p, q).
worksheet-prompt-l3 =
    { $target ->
        [one] La mitad de las rupturas están marcadas. Añade las demás para que el nudo tenga { $target } hebra. Comprueba: hebras ≡ mcd + rupturas (mod 2).
       *[other] La mitad de las rupturas están marcadas. Añade las demás para que el nudo tenga { $target } hebras. Comprueba: hebras ≡ mcd + rupturas (mod 2).
    }
worksheet-level = Nivel { $n }
worksheet-grid-size = { $cols } × { $rows } celdas
worksheet-check-bar = 10 mm - mide para comprobar que la impresión es a tamaño real
worksheet-alt-grid = Una cuadrícula de puntos de { $cols } por { $rows } celdas con { $pitch } mm de separación.
worksheet-answer = Respuesta: { $strands }.
worksheet-answer-gcd = Respuesta: { $strands }; mcd({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Respuesta: { $strands }; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer =
    { $n ->
        [one] El nudo terminado tiene { $n } hebra, numerada en el dibujo.
       *[other] El nudo terminado tiene { $n } hebras, numeradas en el dibujo.
    }
worksheet-dialog-title = Ficha
worksheet-open = Ficha…
worksheet-level-label = Nivel
worksheet-level-1 = Nivel 1: puntos
worksheet-level-2 = Nivel 2: puntos y diagonales
worksheet-level-3 = Nivel 3: construcción y la mitad de las rupturas
worksheet-set = Una serie con los tres niveles
worksheet-steps = Pasos de Bain dibujados
worksheet-pitch = Separación de los puntos
worksheet-paper = Papel
worksheet-paper-a4 = A4
worksheet-paper-letter = Carta
worksheet-langs = Idiomas
worksheet-answer-key-label = Solucionario en una página aparte
worksheet-dyslexia = Adaptada a la dislexia (papel crema, letras claras, espaciado más amplio)
worksheet-design = Las rupturas del nivel 3 salen del diseño actual ({ $cols } × { $rows } celdas).
worksheet-plait = El diseño actual no es una cuadrícula: se dibuja una trenza del tamaño indicado abajo.
worksheet-cols = Columnas
worksheet-rows = Filas
worksheet-download = Descargar PDF
worksheet-print = Imprimir
worksheet-pages =
    { $n ->
        [one] { $n } página
       *[other] { $n } páginas
    }
worksheet-true-size = Imprime al 100 % («tamaño real»); la barra de 10 mm lo comprueba.
worksheet-pitch-range = La separación debe estar entre 5 y 25 mm.
worksheet-unsupported = Las fichas necesitan una cuadrícula con filas enteras.
worksheet-saved = Ficha guardada.
