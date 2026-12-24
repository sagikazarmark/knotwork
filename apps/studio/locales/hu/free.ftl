# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — szabad gráf, homokozó, érvényességi magyarázat és a szerkesztés
# lejátszása, magyarul. Szójegyzék: GLOSSARY.md.
# `$state`: cross | flip | wall-along | wall-across.

## Szabad gráf eszközei

tool-add-vertex = Csomópont
    .touch = Új csomópont elhelyezéséhez koppintson egy üres helyre.
    .tooltip = Kattintson üres helyre egy csomópont elhelyezéséhez (V)
tool-edge-chain = Éllánc
    .touch = Koppintson a csomópontokra az összekötésükhöz, üres helyre új csomóponthoz. A végén válassza az Éllánc befejezése gombot.
    .tooltip = Kattintson egymás után csomópontokra az élek rajzolásához; üres helyre kattintva új csomópont jön létre; az Esc befejezi a láncot (E)
tool-edge-state = Élállapot
    .touch = Az állapot váltásához koppintson az élre.
    .tooltip = Kattintson egy élre az élállapot váltásához: keresztezés, hosszanti fal, keresztirányú fal (a homokozóban átfordítás is); a Shift visszafelé lép (T)
tool-move = Mozgatás
    .touch = Húzza a csomópontot az új helyére.
    .tooltip = Húzzon el egy csomópontot; a nyilak 1 mm-rel, Shifttel 10 mm-rel mozgatják a kijelöltet (O)
tool-pin = Rögzítés
    .touch = Koppintson a csomópontra a rögzítéshez vagy a feloldáshoz. A kiegyenlítés a rögzített csomópontokat a helyükön hagyja.
    .tooltip = Kattintson egy csomópontra, hogy a kiegyenlítés a helyén hagyja (K)
free-panel = Szabad gráf
free-counts = { $vertices } csomópont, { $edges } él
free-relax = Kiegyenlítés
    .tooltip = A nem rögzített csomópontok egyenletes elrendezése a csomó megváltoztatása nélkül (Shift+R)
free-snap = Illesztés 5 mm-es rácsra
free-show-graph = A gráf mutatása
free-pin = Csomópont rögzítése
free-unpin = Rögzítés feloldása
free-delete = Törlés
free-end-chain = Éllánc befejezése
free-focus-none = Nincs kijelölt elem — a ] az első csomópontra lép.
free-focus-vertex = Kijelölve: { $n }. csomópont
free-focus-edge = Kijelölve: { $n }. él
free-keys = Billentyűk
free-keys-help = A ] és [ a csomópontok és élek között lép; az Enter alkalmazza az eszközt; az A csomópontot tesz a középre; a C a kijelölt csomópontot az éllánchoz köti; a nyilak mozgatják a csomópontot; a Delete töröl; a Shift+R kiegyenlít; a jobb kattintás töröl.
free-refuse-crosses = Nem rajzolható: az él keresztezne egy másik élt. A Knotwork Studio síkbeli rajzot igényel.
free-refuse-through-vertex = Nem rajzolható: egy él áthaladna egy csomóponton.
free-refuse-too-close = Nem helyezhető el: túl közel van egy másik csomóponthoz.
free-refuse-loop = Nem rajzolható: egy élhez két különböző csomópont kell.
free-refuse-parallel = Nem rajzolható: ezt a két csomópontot már három él köti össze.
free-refuse-missing = Ez a csomópont vagy él már nem létezik.
free-refuse-relax = A kiegyenlítés keresztező éleket hozna létre vagy megváltoztatná a csomót; semmi sem mozdult. Előbb rögzítsen vagy mozgasson egy csomópontot.
status-free-vertex = { $n }. csomópont{ $pinned ->
        [true] {" "}(rögzítve)
       *[false] {""}
    }
status-free-edge = { $n }. él · { $state ->
        [cross] keresztezés
        [flip] átfordítás
        [wall-along] hosszanti fal
       *[wall-across] keresztirányú fal
    }

## Előzmények

history-free-add-vertex = { $n }. csomópont hozzáadva
history-free-add-edge = Él: { $a }. csomóponttól { $b }. csomópontig
history-free-state = { $n }. él: { $state ->
        [cross] keresztezés
        [flip] átfordítás
        [wall-along] hosszanti fal
       *[wall-across] keresztirányú fal
    }
history-free-move = { $n }. csomópont mozgatva
history-free-pin = { $n }. csomópont { $pinned ->
        [true] rögzítve
       *[false] rögzítése feloldva
    }
history-free-delete-vertex = { $n }. csomópont törölve
history-free-delete-edge = { $n }. él törölve
history-free-relax = Kiegyenlítés: { $n } csomópont
history-flip = { $on ->
        [true] Átfordítás
       *[false] Átfordítás megszüntetve
    }: { $n }. keresztezés
history-cut = { $on ->
        [true] Szál elvágva
       *[false] Vágás megszüntetve
    }
history-fix-remove-flip = Átfordítás megszüntetése: { $n }. keresztezés
history-fix-remove-all-flips = Minden átfordítás megszüntetése
history-fix-move-termination = Végződés áthelyezése egy áthaladással ({ $n }. szál)
history-fix-make-plain = Egyszerű szövés

## Bejelentések

a11y-free-vertex = { $n }. csomópont hozzáadva; { $strands }
a11y-free-edge = Él: { $a }. csomóponttól { $b }. csomópontig; { $strands }
a11y-free-state = { $n }. él: { $state ->
        [cross] keresztezés
        [flip] átfordítás
        [wall-along] hosszanti fal
       *[wall-across] keresztirányú fal
    }; { $strands }
a11y-free-moved = { $n }. csomópont mozgatva; { $strands }
a11y-free-pin = { $n }. csomópont { $pinned ->
        [true] rögzítve
       *[false] rögzítése feloldva
    }
a11y-free-deleted-vertex = { $n }. csomópont törölve; { $strands }
a11y-free-deleted-edge = { $n }. él törölve; { $strands }
a11y-free-chain-start = Éllánc indul: { $n }. csomópont; válassza ki a következő csomópontot
a11y-free-chain-end = Az éllánc véget ért
a11y-free-focus-vertex = { $n }. csomópont, { $degree } él{ $pinned ->
        [true] , rögzítve
       *[false] {""}
    }
a11y-free-focus-edge = { $n }. él, { $a }. csomóponttól { $b }. csomópontig: { $state ->
        [cross] keresztezés
        [flip] átfordítás
        [wall-along] hosszanti fal
       *[wall-across] keresztirányú fal
    }
a11y-free-no-focus = Szabad gráf: nincs kijelölt elem
a11y-free-relaxed = Kiegyenlítés: { $n } csomópont; { $strands }
a11y-free-relax-none = Kiegyenlítés: nincs mit mozgatni
a11y-canvas-summary-free = Szabad gráf, { $vertices } csomópont, { $edges } él; { $strands }; { $validity }
a11y-sandbox = Homokozó { $on ->
        [true] bekapcsolva: az átfordítás és a vágás eszköze elérhető
       *[false] kikapcsolva
    }
a11y-flip = { $n }. keresztezés { $on ->
        [true] átfordítva
       *[false] már nincs átfordítva
    }; { $strands }
a11y-cut = { $on ->
        [true] Szál elvágva
       *[false] Vágás megszüntetve
    }; { $strands }
a11y-located-crossing = { $n }. keresztezés kijelölve
a11y-located-strand = { $n }. szál kijelölve
a11y-playback-step = { $n }. lépés a 8-ból: { $title }

## Homokozó

sandbox = Homokozó
sandbox-toggle = Homokozó: átfordítás és vágás
    .tooltip = Keresztezésenkénti átfordítás és végződések; az érvényesség panel elmagyarázza a hatásukat
sandbox-help = Az átfordítás egy keresztezést fordít meg; a vágás végződéssel zár le egy szálat. Mindkettőt jelezzük, egyiket sem tiltjuk.
sandbox-keys = Billentyűk: az I átfordítja a kurzornál lévő keresztezést, az U ott vág (szabad gráfban az I és az X a kijelölt élen).
tool-flip = Átfordítás
    .touch = Érintsen meg egy keresztezést a felül haladó szál felcseréléséhez.
    .tooltip = Kattintson egy keresztezésre a felül/alul megfordításához (homokozó)
tool-cut = Vágás
    .touch = Érintse meg a szálat két keresztezés között a vágáshoz. A vágás eltávolításához érintse meg újra.
    .tooltip = Kattintson egy szálra két keresztezés között, hogy végződéssel zárja le; a vágásra újra kattintva megszűnik (homokozó)

## Érvényességi magyarázat

panel-validity = Érvényesség
validity-heading = Érvényesség
validity-aria-label = Érvényesség: { $validity }
validity-crossings = A váltakozást megtörő keresztezések
validity-strands = Nyitott szálak
validity-chip-crossing = { $n }. keresztezés
validity-chip-strand = { $n }. szál
validity-chip-odd = { $passes } áthaladás távolság
validity-fixes = Javítások
fix-remove-flip = Átfordítás megszüntetése
fix-remove-all-flips = Minden átfordítás megszüntetése ({ $n })
fix-move-termination = Végződés áthelyezése egy áthaladással
fix-make-plain = Egyszerű szövés
validity-why-not-global-flip = A teljes átfordítás minden keresztezést egyszerre fordít meg, így a nem váltakozó keresztezések továbbra sem váltakoznak: a váltakozást nem állítja helyre. Szüntesse meg az átfordításokat, vagy válassza az egyszerű szövést.
    .summary = Miért nem a teljes átfordítás?
explain-break-removal = E törés eltávolítása { $delta ->
        [-1] két szálat kötne össze
        [1] egy szálat kettévágna
       *[0] nem változtatna a szálak számán
    }.

## A szerkesztés lejátszása

playback-open = Lejátszás
    .tooltip = A szerkesztés lejátszása: Bain nyolc lépése a pontoktól a kész csomóig
playback-title = A szerkesztés lejátszása
playback-grid-only = A szerkesztés lejátszásához rácsos terv kell.
playback-stage-aria = szerkesztési lépés
playback-step-of = { $n }. lépés a 8-ból: { $title }
playback-controls = Lejátszás vezérlése
playback-play = Lejátszás
playback-pause = Szünet
playback-prev = Előző lépés
playback-next = Következő lépés
playback-scrub = Lépés
playback-speed = Sebesség
playback-loop = Ismétlés
playback-reduced = Csökkentett mozgás van bekapcsolva: használja a Következő és az Előző lépést.
construction-step-1 = Pontok
construction-step-1-caption = Tegyen elsődleges pontot minden cella sarkára és másodlagos pontot minden cella közepére.
construction-step-2 = Átlók
construction-step-2-caption = Kösse össze minden cella oldalainak felezőpontjait 45°-os átlókkal: minden cellában egy rombusz.
construction-step-3 = Meghosszabbítás
construction-step-3-caption = Hosszabbítsa meg az átlókat a rács szélén túl, amíg kiszögellésekben találkoznak.
construction-step-4 = Csúcsok
construction-step-4-caption = Kösse össze a kiszögelléseket állandó szélességű szalagokkal, csúcsokat formálva; a sarkokba futó csúcsok hegyesek.
construction-step-5 = Pontok törlése
construction-step-5-caption = Radírozza ki a pontokat: csak a szalagok maradnak.
construction-step-6 = Szövés
construction-step-6-caption = Minden keresztezésnél szakítsa meg az egyik szalagot, felváltva felül és alul.
construction-step-7 = Tisztázás
construction-step-7-caption = Törölje az összes segédvonalat: ez a fonat.
construction-step-8 = Törés
construction-step-8-caption = Törje meg a fonatot a kiválasztott forgáspontokon: ott a szál visszafordul ahelyett, hogy keresztezne.
