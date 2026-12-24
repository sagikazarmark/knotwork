# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — ffeithiau Esbonio, Cymraeg. Cyfieithiad o'r templedi
# Saesneg normadol; rhaid i athro mathemateg cyfrwng Cymraeg adolygu'r teulu
# fact-*. ffcm = ffactor cyffredin mwyaf (gcd). Gwerthoedd crai yw'r
# paramedrau: cyfanrifau, hanner fel testun ("6½"), allweddi (`$break`:
# horizontal | vertical; `$state`: wall-along | wall-across; `$edge_dir`:
# horizontal | vertical; `$parity`: even | odd; booleans `true` | `false`).
# Lle nad oes dewisydd, mae "o" + lluosog ("o doriadau") yn osgoi'r treiglad.

fact-grid-size = { $cols } × { $rows } cell ({ $cols } colofn, { $rows } rhes): dotiau cynradd { $primary }, dotiau eilaidd { $secondary }, colynnau { $pivots }.
fact-strands-plait = Mae gan bleth o { $p } × { $q } cell ffcm({ $p }, { $q }) = { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-annulus = Mae gan anwlws o { $p } cylch × { $q } sector ffcm(2·{ $p }, { $q }) = ffcm({ $twop }, { $q }) = { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-frame = Mae gan ffrâm o { $p } × { $q } cell, lled { $n }, 2·ffcm(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-frame-half = Mae gan ffrâm o { $p } × { $q } cell, lled { $n }, ffcm(|{ $p } − { $q }|, 2·{ $n }) = { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-lshape = Mae gan siâp L o { $p } × { $q } cell, lled { $n }, ffcm(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-triangle = Mae gan driongl â { $p } fertig yr ochr ⌊({ $p } + 1)/2⌋ = { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-observed = Mae gan y cwlwm hwn { $value } { $value ->
        [zero] llinyn
        [one] llinyn
        [two] linyn
        [few] llinyn
        [many] llinyn
       *[other] llinyn
    }.
fact-strands-observed-plait = Heb y { $breaks } { $breaks ->
        [zero] toriad
        [one] toriad
        [two] doriad
        [few] thoriad
        [many] thoriad
       *[other] toriad
    }, byddai gan y bleth { $plait ->
        [zero] { $plait } llinyn
        [one] { $plait } llinyn
        [two] { $plait } linyn
        [few] { $plait } llinyn
        [many] { $plait } llinyn
       *[other] { $plait } llinyn
    }.
fact-crossings = Croesiadau: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Croesiadau: { $value }.
fact-regions = Ardaloedd: { $value } — { $at_centres } o amgylch canol celloedd a { $at_corners } o amgylch dotiau'r corneli. Maen nhw'n lliwio'n ddau liw fel bwrdd gwyddbwyll.
fact-parity-holds = Prawf paredd: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Mae pob toriad yma'n newid nifer y llinynnau o un yn union.
fact-parity-holds-sr = Prawf paredd: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] yn dal
       *[false] yn methu
    }. Mae pob toriad yma'n newid nifer y llinynnau o un yn union.
fact-parity-na = Nid yw'r rheol paredd yn berthnasol: mae rhai toriadau'n rhedeg ar hyd eu hymyl (Wal ar hyd), felly gall toglo adael y nifer heb newid.
fact-max-strands = Y mwyaf o linynnau y gall grid { $p } × { $q } eu cael yw { $p }·{ $q } = { $value }: un cylch ym mhob cell.
fact-monolinear-budget = I gyrraedd un llinyn o ffcm = { $k } mae angen o leiaf { $min } o doriadau, a byth mwy na { $max }.
fact-alternation-theorem = Mae pob cwlwm caeedig a wnaed o groesiadau'n unig yn eiledol: dewisir pob pasiad dros yn lleol o'r bwrdd gwyddbwyll, felly ni all dim byd byd-eang fynd o'i le.
fact-pass-over-grid = Mae'r colyn hwn mewn colofn { $parity ->
        [even] eilrif
       *[odd] odrif
    }, felly y pasiad { $diag } sydd dros.
fact-pass-over-region = Mae'r pasiad hwn dros am fod yr ardal ar ei chwith wedi'i lliwio.
fact-pass-over-global-flip = Mae Troi'r cyfan drosodd ymlaen, felly mae'r rheol dros/dan wedi'i gwrthdroi ym mhobman.
fact-pass-flipped = Mae gwrthdroad ar y croesiad hwn, felly mae ei basiad dros yn groes i'r rheol.
fact-break-mapping = Mae { $break ->
        [horizontal] toriad llorweddol
       *[vertical] toriad fertigol
    } yma'n troi'n { $state ->
        [wall-along] Wal ar hyd
       *[wall-across] Wal ar draws
    } am fod yr ymyl y mae arni'n rhedeg { $edge_dir ->
        [horizontal] yn llorweddol
       *[vertical] yn fertigol
    }.
fact-break-merge = Unodd y toriad hwn ddau linyn yn un (−1).
fact-break-split = Holltodd y toriad hwn un llinyn yn ddau (+1).
fact-break-none = Ailgyfeiriodd y toriad hwn linyn heb newid y nifer (0).
fact-break-predict = Byddai { $break ->
        [horizontal] toriad llorweddol
       *[vertical] toriad fertigol
    } yma'n { $delta ->
        [-1] uno dau linyn
        [1] hollti llinyn
       *[0] gadael y nifer heb newid
    }.
fact-validity-alternating = Eiledol: mae pob llinyn yn mynd dros, dan, dros, dan yr holl ffordd o gwmpas.
fact-validity-flip = Aneiledol: mae gwrthdroad ar { $count ->
        [zero] { $count } croesiad
        [one] { $count } croesiad
        [two] { $count } groesiad
        [few] { $count } chroesiad
        [many] { $count } chroesiad
       *[other] { $count } croesiad
    }, felly mae llinyn yn mynd dros ddwywaith (neu dan ddwywaith) yno.
fact-validity-free = Aneiledol: gosodwyd y gwehyddiad â llaw mewn { $count ->
        [zero] { $count } croesiad
        [one] { $count } croesiad
        [two] { $count } groesiad
        [few] { $count } chroesiad
        [many] { $count } chroesiad
       *[other] { $count } croesiad
    }.
fact-validity-open = Agored: mae { $count ->
        [zero] { $count } llinyn
        [one] { $count } llinyn
        [two] { $count } linyn
        [few] { $count } llinyn
        [many] { $count } llinyn
       *[other] { $count } llinyn
    } yn gorffen mewn terfyniadau yn lle cau.
fact-validity-termination-parity = Mae { $passes } o basiadau rhwng dau ben llinyn { $strand } — odrif — felly ni all eiledu. Symudwch un pen un pasiad.
fact-symmetry-reversing = Mae cymesuredd drych yn copïo'r toriadau, ond mae'r gwehyddiad yn dod allan wedi'i droi drosodd, nid wedi'i adlewyrchu. Defnyddiwch Troi'r cyfan drosodd i gael y llaw arall.
fact-symmetry-preserving = Mae cylchdroi a thrawsfudo'n copïo'r toriadau a'r gwehyddiad yn union.
fact-known-knot = Dyma { $name ->
        [solomons-knot] gwlwm Solomon
        [trefoil] y cwlwm meillion
        [borromean-rings] fodrwyau Borromeo
       *[seven-four] y cwlwm 7₄
    }.
fact-strand-detail = Llinyn { $index }: pasiadau { $passes } ({ $over } dros, { $under } dan), { $closed ->
        [true] caeedig
       *[false] agored
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher & Mellor 2004, Theorem { $theorem }
source-gross-tucker = Gross & Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = wedi'i ddeillio gan Knotwork
explain-show-maths = Dangos y mathemateg

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } cell
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n ->
        [zero] { $n } croesiad
        [one] { $n } croesiad
        [two] { $n } groesiad
        [few] { $n } chroesiad
        [many] { $n } chroesiad
       *[other] { $n } croesiad
    }
count-regions = { $n ->
        [zero] { $n } ardal
        [one] { $n } ardal
        [two] { $n } ardal
        [few] { $n } ardal
        [many] { $n } ardal
       *[other] { $n } ardal
    }
