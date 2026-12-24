# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — fatti spiegati, italiano. Tradotti dai modelli inglesi
# normativi; MCD = massimo comun divisore. I parametri sono valori grezzi:
# interi, metà come testo («6½»), chiavi (`$break`: horizontal | vertical;
# `$state`: wall-along | wall-across; `$edge_dir`: horizontal | vertical;
# `$parity`: even | odd; booleani `true` | `false`).

fact-grid-size = { $cols } × { $rows } celle ({ $cols } colonne, { $rows } righe): punti primari { $primary }, punti secondari { $secondary }, perni { $pivots }.
fact-strands-plait = Una treccia di { $p } × { $q } celle ha MCD({ $p }, { $q }) = { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-annulus = Un anello di { $p } corone × { $q } settori ha MCD(2·{ $p }, { $q }) = MCD({ $twop }, { $q }) = { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-frame = Una cornice di { $p } × { $q } celle, larga { $n }, ha 2·MCD(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-frame-half = Una cornice di { $p } × { $q } celle, larga { $n }, ha MCD(|{ $p } − { $q }|, 2·{ $n }) = { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-lshape = Una forma a L di { $p } × { $q } celle, larga { $n }, ha MCD(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-triangle = Un triangolo con { $p } vertici per lato ha ⌊({ $p } + 1)/2⌋ = { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-observed = Questo nodo ha { $value } { $value ->
        [one] filo
       *[other] fili
    }.
fact-strands-observed-plait = Senza { $breaks ->
        [one] questa rottura
       *[other] queste { $breaks } rotture
    } la treccia avrebbe { $plait ->
        [one] { $plait } filo
       *[other] { $plait } fili
    }.
fact-crossings = Incroci: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Incroci: { $value }.
fact-regions = Regioni: { $value } — { $at_centres } attorno ai centri delle celle e { $at_corners } attorno ai punti d'angolo. Si colorano con due colori come una scacchiera.
fact-parity-holds = Prova di parità: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Qui ogni rottura cambia il numero di fili esattamente di uno.
fact-parity-holds-sr = Prova di parità: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] vale
       *[false] non vale
    }. Qui ogni rottura cambia il numero di fili esattamente di uno.
fact-parity-na = La regola di parità non vale: alcune rotture corrono lungo il loro spigolo (muro lungo), quindi un cambio può lasciare il numero invariato.
fact-max-strands = Una griglia { $p } × { $q } può avere al massimo { $p }·{ $q } = { $value } fili: un anello in ogni cella.
fact-monolinear-budget = Per arrivare a un solo filo partendo da MCD = { $k } servono almeno { $min } rotture e mai più di { $max }.
fact-alternation-theorem = Ogni nodo chiuso fatto solo di incroci è alternato: ogni passaggio sopra è scelto localmente dalla scacchiera, quindi niente può andare storto a livello globale.
fact-pass-over-grid = Questo perno è in una colonna { $parity ->
        [even] pari
       *[odd] dispari
    }, quindi il passaggio { $diag } sta sopra.
fact-pass-over-region = Questo passaggio sta sopra perché la regione alla sua sinistra è ombreggiata.
fact-pass-over-global-flip = Inverti tutto è attivo, quindi la regola sopra/sotto è invertita ovunque.
fact-pass-flipped = Questo incrocio ha un'inversione, quindi il suo passaggio sopra è l'opposto della regola.
fact-break-mapping = Una { $break ->
        [horizontal] rottura orizzontale
       *[vertical] rottura verticale
    } qui diventa { $state ->
        [wall-along] muro lungo
       *[wall-across] muro trasversale
    } perché lo spigolo su cui si trova è { $edge_dir ->
        [horizontal] orizzontale
       *[vertical] verticale
    }.
fact-break-merge = Questa rottura ha unito due fili in uno (−1).
fact-break-split = Questa rottura ha diviso un filo in due (+1).
fact-break-none = Questa rottura ha deviato un filo senza cambiarne il numero (0).
fact-break-predict = Una { $break ->
        [horizontal] rottura orizzontale
       *[vertical] rottura verticale
    } qui { $delta ->
        [-1] unirebbe due fili
        [1] dividerebbe un filo
       *[0] lascerebbe il numero invariato
    }.
fact-validity-alternating = Alternato: ogni filo passa sopra, sotto, sopra, sotto lungo tutto il giro.
fact-validity-flip = Non alternato: { $count ->
        [one] { $count } incrocio porta
       *[other] { $count } incroci portano
    } un'inversione, quindi lì un filo passa sopra due volte (o sotto due volte).
fact-validity-free = Non alternato: l'intreccio è fissato a mano in { $count ->
        [one] { $count } incrocio
       *[other] { $count } incroci
    }.
fact-validity-open = Aperto: { $count ->
        [one] { $count } filo finisce
       *[other] { $count } fili finiscono
    } in terminazioni invece di chiudersi.
fact-validity-termination-parity = Le due estremità del filo { $strand } distano { $passes } passaggi — un numero dispari — quindi non può alternare. Sposta un'estremità di un passaggio.
fact-symmetry-reversing = La simmetria a specchio copia le rotture, ma l'intreccio risulta rovesciato, non specchiato. Usa Inverti tutto per l'altro verso.
fact-symmetry-preserving = Rotazione e traslazione copiano esattamente sia le rotture sia l'intreccio.
fact-known-knot = Si tratta { $name ->
        [solomons-knot] del nodo di Salomone
        [trefoil] del nodo a trifoglio
        [borromean-rings] degli anelli borromei
       *[seven-four] del nodo 7₄
    }.
fact-strand-detail = Filo { $index }: { $passes } passaggi ({ $over } sopra, { $under } sotto), { $closed ->
        [true] chiuso
       *[false] aperto
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher & Mellor 2004, teorema { $theorem }
source-gross-tucker = Gross & Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = ricavato da Knotwork
explain-show-maths = Mostra la matematica

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } celle
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n ->
        [one] { $n } incrocio
       *[other] { $n } incroci
    }
count-regions = { $n ->
        [one] { $n } regione
       *[other] { $n } regioni
    }
