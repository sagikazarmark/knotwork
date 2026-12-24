# Knotwork Studio — Spanish glossary (`es`) — DRAFT

**Status: draft, machine-assisted, not reviewed by a native speaker.**
The Spanish UI strings use these renderings of the terms in `CONTEXT.md`, and
no others. English stays the source language; when a term changes in
`CONTEXT.md`, update this table and the `.ftl` files together. Terms marked
**?** are the least certain. The variant is neutral European Spanish (`es`);
Latin American usage (e.g. „grilla“, „carta“ paper) may need an `es-419` file.

| English (CONTEXT.md) | Español | Notes |
|---|---|---|
| Knot | nudo | |
| knotwork (Celtic interlace) | entrelazado (celta) | the weave itself is also „entrelazado“ |
| Document | documento | |
| Design | diseño | |
| Template | plantilla | not for the stencil („esténcil“) |
| Style | estilo | |
| View | vista | Finished = Terminada, Skeleton = Esqueleto, Construction sheet = Hoja de construcción, X-ray = Rayos X, Stencil preview = Vista previa del esténcil |
| Source | fuente | |
| Grid | cuadrícula | cell = celda; Tilted Grid = cuadrícula inclinada |
| Lattice | retícula | triangular / hexagonal |
| Polar | polar | Annulus = anillo, Disc = disco, Rosette = roseta, ring = corona, sector = sector |
| Plait | trenza | |
| Free graph | grafo libre | vertex = vértice, edge = arista |
| Border (of a Grid) | borde | abierto / cerrado |
| Border (the Source) | cenefa | |
| Unit | módulo | Corner unit = módulo de esquina; repeat = repetición |
| Corner style | estilo de las esquinas | Plait = Trenza, Mitre = Inglete, Bend = Curva |
| Capsule | cápsula | port = puerto |
| Strand | hebra | never „hilo“ (thread), „cuerda“, „cordón“, „cordel“, „soga“ |
| Pass | pasada | over = por encima, under = por debajo |
| Crossing | cruce | |
| Region | región | not „zona“ |
| Break | ruptura | **?** not „corte“ (the Cut tool is „Cortar“) |
| Pivot | pivote | Pivot cursor = cursor de pivote |
| Dot | punto | primary = primario, secondary = secundario |
| Mask | máscara | masked = enmascarada |
| Edge state | estado de arista | Cross = Cruzar, Flip = Invertir, Wall-along = Muro a lo largo, Wall-across = Muro a través |
| Flip | inversión | |
| Global flip | Invertir todo | |
| Validity | validez | Alternating = alternado, Non-alternating = no alternado, Open = abierto |
| Termination | terminación | Point = Punta, Loop = Lazo, Merge = Fusión, Zoomorph = Zoomorfo |
| Zoomorph | zoomorfo | glyph = glifo |
| Symmetry | simetría | Mirror = Espejo, Rot 2/4 |
| Centreline | línea central | |
| Ribbon | cinta | |
| Width | ancho | unit suffix `×a` |
| Gap | hueco | under-gap = hueco por debajo |
| Cusp | cúspide | Pointed = Puntiaguda, Round = Redonda, Ogee = Conopial, Polygonal = Poligonal |
| Curve family | familia de curvas | Tangent Bézier = Bézier tangente, Arc-line = Arco y recta |
| Painted / True (drawing) | pintado / exacto | |
| Compact code | código compacto | |
| Preset | preajuste | |
| Seed | semilla | |
| Underlay | imagen de fondo | Layers = capas |
| Purpose | finalidad | Screen = Pantalla, Print = Impresión, Transfer sheet = Hoja de transferencia, Cut stencil = Esténcil cortado, Plotter = Plóter, Solid = Sólido, Chart = Gráfico (textil) |
| Profile | perfil | |
| Material | material | |
| Bridge | puente | |
| Island | isla | |
| Frame | marco | Frame margin = margen del marco |
| Pencil offset | desfase de lápiz | |
| Kerf | ancho de corte | **?** |
| Registration mark | marca de registro | Crop marks = marcas de corte, Scale bar = barra de escala |
| Validation report | validación | Fix = corrección |
| Pattern pack | paquete de motivos | |
| gcd | mcd | `mcd(p, q)` in every formula |
| Lesson / step | lección / paso | |
| Predict / Reveal | predecir / revelar | |
| Exercise | ejercicio | Hint = pista, Check = Comprobar |
| Historical corpus | corpus histórico | entry = entrada; Schematic = Esquemática, Close = Aproximada, Exact = Exacta |
| Worksheet | ficha | level = nivel, answer key = solucionario, pitch = separación de los puntos |

## Conventions

- The interface uses *tú* (Haz clic, Elige).
- Plurals: CLDR one/other; every plural selector names both.
- Numbers: decimal comma and `.` grouping from five digits (CLDR
  `minimumGroupingDigits` 2: `1234`, `12.345,5`); `100 %`.
- Questions and exclamations use ¿…? and ¡…!.
- Worksheet PDFs embed Atkinson Hyperlegible Next. A test checks character
  coverage for the worksheet text in every translation.
