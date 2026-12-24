# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Magyarázat-tények, magyar. A paraméterek nyers értékek:
# egész számok, szövegként megadott fél értékek („6½”), felsorolási kulcsok
# (`$break`: horizontal | vertical; `$state`: wall-along | wall-across;
# `$edge_dir`: horizontal | vertical; `$parity`: even | odd; logikai
# `true` | `false`).

fact-grid-size = { $cols } × { $rows } cella ({ $cols } oszlop, { $rows } sor): { $primary } elsődleges pont, { $secondary } másodlagos pont, { $pivots } forgáspont.
fact-strands-plait = Egy { $p } × { $q } cellás fonatnak lnko({ $p }, { $q }) = { $value } szála van.
fact-strands-annulus = Egy { $p } gyűrűből és { $q } szektorból álló körgyűrűnek lnko(2·{ $p }, { $q }) = lnko({ $twop }, { $q }) = { $value } szála van.
fact-strands-frame = Egy { $p } × { $q } cellás, { $n } széles keretnek 2·lnko(|{ $p } − { $q }|, { $n }) = { $value } szála van.
fact-strands-frame-half = Egy { $p } × { $q } cellás, { $n } széles keretnek lnko(|{ $p } − { $q }|, 2·{ $n }) = { $value } szála van.
fact-strands-lshape = Egy { $p } × { $q } cellás, { $n } széles L alaknak lnko(|{ $p } − { $q }|, { $n }) = { $value } szála van.
fact-strands-triangle = Egy oldalanként { $p } csúcspontú háromszögnek ⌊({ $p } + 1)/2⌋ = { $value } szála van.
fact-strands-observed = Ennek a csomónak { $value } szála van.
fact-strands-observed-plait = Törései ({ $breaks }) nélkül a fonatnak { $plait } szála lenne.
fact-crossings = Keresztezések: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Keresztezések: { $value }.
fact-regions = Mezők: { $value } — { $at_centres } a cellaközéppontok körül és { $at_corners } a sarokpontok körül. Sakktáblaszerűen két színnel színezhetők.
fact-parity-holds = Paritásellenőrzés: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Itt minden törés pontosan eggyel változtatja a szálak számát.
fact-parity-holds-sr = Paritásellenőrzés: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] teljesül
       *[false] nem teljesül
    }. Itt minden törés pontosan eggyel változtatja a szálak számát.
fact-parity-na = A paritásszabály nem érvényes: néhány törés az éle mentén fut (hosszanti fal), így egy váltás a számot változatlanul hagyhatja.
fact-max-strands = Egy { $p } × { $q } rácsnak legfeljebb { $p }·{ $q } = { $value } szála lehet: minden cellában egy gyűrű.
fact-monolinear-budget = Ahhoz, hogy lnko = { $k } esetén egyetlen szál legyen, legalább { $min } és legfeljebb { $max } törés kell.
fact-alternation-theorem = Minden csak keresztezésekből álló zárt csomó váltakozó: a felső áthaladást helyben, a sakktábla-színezés választja ki, így globálisan semmi sem romolhat el.
fact-pass-over-grid = Ez a forgáspont { $parity ->
        [even] páros
       *[odd] páratlan
    } oszlopban van, ezért a { $diag } irányú áthaladás van felül.
fact-pass-over-region = Ez az áthaladás azért van felül, mert a tőle balra eső mező árnyékolt.
fact-pass-over-global-flip = A teljes átfordítás be van kapcsolva, ezért a fölött/alatt szabály mindenhol fordított.
fact-pass-flipped = Ezen a keresztezésen átfordítás van, ezért a felső áthaladása a szabály ellentéte.
fact-break-mapping = Itt egy { $break ->
        [horizontal] vízszintes törés
       *[vertical] függőleges törés
    } { $state ->
        [wall-along] hosszanti fallá
       *[wall-across] keresztirányú fallá
    } válik, mert az él, amelyen ül, { $edge_dir ->
        [horizontal] vízszintesen
       *[vertical] függőlegesen
    } fut.
fact-break-merge = Ez a törés két szálat eggyé kötött össze (−1).
fact-break-split = Ez a törés egy szálat kettévágott (+1).
fact-break-none = Ez a törés a szám változtatása nélkül vezette át a szálat (0).
fact-break-predict = Egy { $break ->
        [horizontal] vízszintes törés
       *[vertical] függőleges törés
    } itt { $delta ->
        [-1] két szálat kötne össze
        [1] kettévágna egy szálat
       *[0] nem változtatna a számon
    }.
fact-validity-alternating = Váltakozó: minden szál végig felül, alul, felül, alul halad.
fact-validity-flip = Nem váltakozó: { $count } keresztezésen átfordítás van, így ott egy szál kétszer halad felül (vagy kétszer alul).
fact-validity-free = Nem váltakozó: a szövés { $count } keresztezésen kézzel van beállítva.
fact-validity-open = Nyitott: { $count } szál zárulás helyett végződésben ér véget.
fact-validity-termination-parity = { $strand }. szál: a két vége { $passes } áthaladásnyira van egymástól — ez páratlan szám —, így nem lehet váltakozó. Mozgassa az egyik végét egy áthaladással.
fact-symmetry-reversing = A tükörszimmetria lemásolja a töréseket, de a szövés átfordítva jön létre, nem tükrözve. A másik irányhoz használja a teljes átfordítást.
fact-symmetry-preserving = A forgatás és az eltolás a töréseket és a szövést is pontosan lemásolja.
fact-known-knot = Ez { $name ->
        [solomons-knot] a Salamon-csomó
        [trefoil] a lóhere
        [borromean-rings] a borromeói gyűrűk
       *[seven-four] a 7₄ csomó
    }.
fact-strand-detail = { $index }. szál: { $passes } áthaladás ({ $over } felül, { $under } alul), { $closed ->
        [true] zárt
       *[false] nyitott
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher és Mellor 2004, { $theorem }. tétel
source-gross-tucker = Gross és Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = a Knotwork által levezetve
explain-show-maths = Matematikai háttér

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } cella
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n } keresztezés
count-regions = { $n } mező
