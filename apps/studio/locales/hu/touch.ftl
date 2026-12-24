# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — toll és érintés, alátétkép, rétegek, másolás és beillesztés,
# elemenkénti stílus, poláris és rácsos források, magyar. A szakszavak a GLOSSARY.md szerint.

## Másolás és beillesztés

ui-edit = Szerkesztés
ui-copy = Másolás
ui-cut = Kivágás
ui-paste = Beillesztés
clip-selected = { $n } forgáspont vagy cella kijelölve
clip-help = A Kijelölés eszközzel jelöljön ki forgáspontokat és cellákat, majd Másolás (Mod+C); a Beillesztés (Mod+V) a mutatóhoz vagy a forgáspont-kurzorhoz teszi őket, ebben vagy egy másik dokumentumban.
clip-nothing = Nincs mit másolni: előbb jelöljön ki forgáspontokat vagy cellákat.
clip-empty = Nincs mit beilleszteni: előbb másoljon ki egy tervrészletet.
clip-family = Ez a részlet más alakú hálóról származik, ide nem illeszthető be.
clip-outside = A részletből ott semmi sem esik a tervre.
clip-no-pivots = A szabad gráfnak nincsenek forgáspontjai, amelyekre töréseket lehetne illeszteni.
history-clip-cut = { $n } elem kivágva
history-paste = { $n } elem beillesztve
a11y-copied = { $count } elem kimásolva
a11y-clip-cut = { $count } elem kivágva; { $strands }
a11y-pasted = { $count } elem beillesztve; { $strands }

## Helyi menü

ctx-title = Műveletek itt
ctx-strand-colour = A szál színe…
ctx-clear-break = A törés törlése
ctx-paste-here = Beillesztés ide

## Rétegek

layers-title = Rétegek
layers-name = Réteg
layers-visible = Látható
layers-locked = Zárolt
layers-visible-of = { $layer }: látható
layers-locked-of = { $layer }: zárolt
layer-underlay = Alátétkép
layer-knot = Csomó
layer-construction = Szerkesztés
layer-guides = Segédvonalak
layer-locked-knot = A Csomó réteg zárolt: a szerkesztéshez oldja fel a Rétegek között.
layer-locked-guides = A Segédvonalak réteg zárolt: a mozgatáshoz oldja fel a Rétegek között.
a11y-layer-shown = { $layer }: megjelenítve
a11y-layer-hidden = { $layer }: elrejtve
a11y-layer-locked = { $layer }: zárolva
a11y-layer-unlocked = { $layer }: feloldva

## Alátétkép

doc-import-underlay = Alátétkép betöltése…
underlay-import = Alátétkép betöltése…
underlay-reimport = Újra betöltés…
underlay-help = PNG, JPEG vagy SVG kép átrajzoláshoz, a csomó alá helyezve. Képet az ablakra húzva is betölthet. Az eszközön marad, és egyetlen exportba sem kerül.
underlay-opacity = Átlátszatlanság
underlay-adjust = Igazítás
    .tooltip = Húzza a képet a mozgatáshoz, a sarkát a méretezéshez, a kerek fogantyút a forgatáshoz (Shift: 15°-os lépések)
underlay-fit = Igazítás a tervhez
underlay-upright = Egyenesbe
underlay-remove = Az alátétkép eltávolítása
underlay-stored = A .knot fájlban tárolva.
underlay-session-only = 1 MB fölött: csak erre a munkamenetre marad meg. A fájl megjegyzi a nevét és a helyét; újranyitás után töltse be újra.
underlay-missing = „{ $name }” túl nagy volt a fájlban tároláshoz. Töltse be újra, és a helyén jelenik meg.
underlay-too-large = „{ $name }” mérete { $mb } MB, több mint az 1 MB, ami a .knot fájlban tárolható: csak erre a munkamenetre marad meg.
underlay-unsupported = „{ $name }” nem PNG, JPEG vagy SVG kép.
underlay-privacy = Az alátétkép nem hagyja el az eszközt, és egyetlen exportban sincs benne.
a11y-underlay-added = A(z) „{ $name }” alátétkép a csomó alá került
a11y-underlay-removed = Alátétkép eltávolítva

## Elemenkénti stílus

inspector-title = Kijelölt szál
inspector-hint = Jelöljön ki egy szálat (Kijelölés eszköz, jobb kattintás vagy hosszú érintés), hogy saját színt kapjon.
inspector-strand = { $n }. szál, { $crossings } keresztezés
inspector-fingerprint =
    .tooltip = A szál ujjlenyomata: a szín ehhez tárolódik, és szerkesztéskor követi a szálat
inspector-orphans = { $n } színbeállítás egyetlen szálhoz sem tartozik
inspector-drop = Elvetés
override-needs-per-strand = A szálak saját színe Szálanként vagy Egyéni színezéssel látszik.
history-strand-colour = A(z) { $n }. szál színe
history-strand-colour-reset = Palettaszín a(z) { $n }. szálnak
history-drop-orphans = Gazdátlan színbeállítások elvetve
history-vertex-cusp = A(z) { $n }. csúcspont csúcsa
vertex-cusp = Csúcs itt
vertex-cusp-default = A stílus szerint
vertex-cusp-note = A csúcspontonkénti csúcsok még nem érhetők el. A jelenet a stílus csúcsát használja; a dokumentum megőrzi a korábban tárolt értéket.

## Poláris és rácsos források

doc-new-source = Új poláris vagy hálós terv…
new-polar = Poláris
new-lattice = Háló
new-wrapped = Összehajtott
new-annulus = Körgyűrű
new-disc = Korong
new-rosette = Rozetta
new-sectors = Szektorok
new-rings = Gyűrűk
new-k = Csúcsok
new-triangle = Háromszög
new-hexagon = Hatszög
new-tilted = Döntött rács
new-side = Pontok oldalanként
new-radius = Sugár
new-cylinder-around = Henger (bal és jobb szél összekötve)
new-cylinder-up = Henger (felső és alsó szél összekötve)
new-torus = Tórusz
new-create = Létrehozás
new-err-range = A méret 1 és 120 közötti lehet (legalább 3 szektor).
new-err-whole-rings = A Korong és a Rozetta egész számú gyűrűt kíván.
new-err-rosette-k = A Rozettához legalább 3 csúcs kell, amely osztja a szektorok számát.
new-err-core = Ez a terv nem építhető fel.
source-title = Forrás
source-annulus = Körgyűrű
source-disc = Korong
source-rosette = Rozetta ({ $k } csúcs)
source-polar-size = { $kind }, { $sectors } szektor × { $rings } gyűrű
source-triangle = Háromszögháló, oldalanként { $size } pont
source-hexagon = Hatszögháló, sugár: { $size }
source-tilted = Döntött rács, { $size }
source-lattice = Háló, { $size }
source-cylinder = Henger, { $size }
source-torus = Tórusz, { $size }
source-other = Más forrás
source-polar-breaks = A vízszintes törés a gyűrű mentén, a függőleges a sugár mentén fut.
source-relative-breaks = A vízszintes törés az éle mentén, a függőleges keresztben fut.
source-wrapped-note = Kiterítve rajzolva: az összekötött szél forgáspontjai mindkét oldalon látszanak.
source-clear = Törlés
source-share-na = Tömör kód csak rácsos tervhez van — ossza meg inkább a .knot fájlt.
source-show-pivots = Forgáspontok és törések
sym-polar-rot-label = Forgatás
sym-polar-rot = { $k }-szoros forgatás
sym-polar-rot-off = Nincs forgatás
sym-polar-mirror = Tükrözés egy sugárra
sym-none-here = Ezen a hálón még nincs szimmetriaeszköz.
a11y-canvas-summary-source = { $source }; { $strands }; { $validity }
