# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — hechos explicados, español. Traducidos de las plantillas
# inglesas normativas; mcd = máximo común divisor. Los parámetros son valores
# en bruto: enteros, medios como texto («6½»), claves (`$break`: horizontal |
# vertical; `$state`: wall-along | wall-across; `$edge_dir`: horizontal |
# vertical; `$parity`: even | odd; booleanos `true` | `false`). Las líneas que
# van a las fichas (mcd de la trenza, paridad, recuentos) no usan ¿ ni ¡.

fact-grid-size = { $cols } × { $rows } celdas ({ $cols } columnas, { $rows } filas): puntos primarios { $primary }, puntos secundarios { $secondary }, pivotes { $pivots }.
fact-strands-plait = Una trenza de { $p } × { $q } celdas tiene mcd({ $p }, { $q }) = { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-annulus = Un anillo de { $p } coronas × { $q } sectores tiene mcd(2·{ $p }, { $q }) = mcd({ $twop }, { $q }) = { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-frame = Un marco de { $p } × { $q } celdas, de ancho { $n }, tiene 2·mcd(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-frame-half = Un marco de { $p } × { $q } celdas, de ancho { $n }, tiene mcd(|{ $p } − { $q }|, 2·{ $n }) = { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-lshape = Una forma de L de { $p } × { $q } celdas, de ancho { $n }, tiene mcd(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-triangle = Un triángulo con { $p } vértices por lado tiene ⌊({ $p } + 1)/2⌋ = { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-observed = Este nudo tiene { $value } { $value ->
        [one] hebra
       *[other] hebras
    }.
fact-strands-observed-plait = Sin { $breaks ->
        [one] esta ruptura
       *[other] estas { $breaks } rupturas
    }, la trenza tendría { $plait ->
        [one] { $plait } hebra
       *[other] { $plait } hebras
    }.
fact-crossings = Cruces: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Cruces: { $value }.
fact-regions = Regiones: { $value } — { $at_centres } alrededor de los centros de celda y { $at_corners } alrededor de los puntos de esquina. Se colorean con dos colores como un tablero de ajedrez.
fact-parity-holds = Prueba de paridad: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Aquí cada ruptura cambia el número de hebras exactamente en uno.
fact-parity-holds-sr = Prueba de paridad: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] se cumple
       *[false] no se cumple
    }. Aquí cada ruptura cambia el número de hebras exactamente en uno.
fact-parity-na = La regla de paridad no se aplica: algunas rupturas van a lo largo de su arista (muro a lo largo), así que un cambio puede dejar el número igual.
fact-max-strands = Una cuadrícula de { $p } × { $q } puede tener como mucho { $p }·{ $q } = { $value } hebras: un anillo en cada celda.
fact-monolinear-budget = Para llegar a una sola hebra desde mcd = { $k } hacen falta al menos { $min } rupturas y nunca más de { $max }.
fact-alternation-theorem = Todo nudo cerrado hecho solo de cruces es alternado: cada pasada por encima se elige localmente a partir del tablero, así que nada puede fallar globalmente.
fact-pass-over-grid = Este pivote está en una columna { $parity ->
        [even] par
       *[odd] impar
    }, así que la pasada { $diag } va por encima.
fact-pass-over-region = Esta pasada va por encima porque la región a su izquierda está sombreada.
fact-pass-over-global-flip = Invertir todo está activado, así que la regla encima/debajo está invertida en todas partes.
fact-pass-flipped = Este cruce lleva una inversión, así que su pasada por encima es la contraria de la regla.
fact-break-mapping = Una { $break ->
        [horizontal] ruptura horizontal
       *[vertical] ruptura vertical
    } se convierte aquí en { $state ->
        [wall-along] muro a lo largo
       *[wall-across] muro a través
    } porque la arista en la que está es { $edge_dir ->
        [horizontal] horizontal
       *[vertical] vertical
    }.
fact-break-merge = Esta ruptura unió dos hebras en una (−1).
fact-break-split = Esta ruptura dividió una hebra en dos (+1).
fact-break-none = Esta ruptura desvió una hebra sin cambiar el número (0).
fact-break-predict = Una { $break ->
        [horizontal] ruptura horizontal
       *[vertical] ruptura vertical
    } aquí { $delta ->
        [-1] uniría dos hebras
        [1] dividiría una hebra
       *[0] dejaría el número igual
    }.
fact-validity-alternating = Alternado: cada hebra pasa por encima, por debajo, por encima, por debajo en todo su recorrido.
fact-validity-flip = No alternado: { $count ->
        [one] { $count } cruce lleva
       *[other] { $count } cruces llevan
    } una inversión, así que allí una hebra pasa dos veces por encima (o dos veces por debajo).
fact-validity-free = No alternado: el entrelazado está fijado a mano en { $count ->
        [one] { $count } cruce
       *[other] { $count } cruces
    }.
fact-validity-open = Abierto: { $count ->
        [one] { $count } hebra termina
       *[other] { $count } hebras terminan
    } en terminaciones en lugar de cerrarse.
fact-validity-termination-parity = Los dos extremos de la hebra { $strand } están a { $passes } pasadas — un número impar —, así que no puede alternar. Mueve un extremo una pasada.
fact-symmetry-reversing = La simetría de espejo copia las rupturas, pero el entrelazado sale dado la vuelta, no reflejado. Usa Invertir todo para la otra orientación.
fact-symmetry-preserving = La rotación y la traslación copian exactamente las rupturas y el entrelazado.
fact-known-knot = Se trata { $name ->
        [solomons-knot] del nudo de Salomón
        [trefoil] del nudo de trébol
        [borromean-rings] de los anillos de Borromeo
       *[seven-four] del nudo 7₄
    }.
fact-strand-detail = Hebra { $index }: { $passes } pasadas ({ $over } por encima, { $under } por debajo), { $closed ->
        [true] cerrada
       *[false] abierta
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher & Mellor 2004, teorema { $theorem }
source-gross-tucker = Gross & Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = deducido por Knotwork
explain-show-maths = Mostrar las matemáticas

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } celdas
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n ->
        [one] { $n } cruce
       *[other] { $n } cruces
    }
count-regions = { $n ->
        [one] { $n } región
       *[other] { $n } regiones
    }
