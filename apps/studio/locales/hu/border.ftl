# DRAFT — machine-assisted, awaiting native review
# Bordűrök és kapszulák: Dokumentum ▸ Új ▸ Bordűr, a Terv panel
# bordűr része, a kapszulatár és az elhelyezések, végződések.

## Dokumentum ▸ Új ▸ Bordűr
doc-new-border = Új bordűr…
new-border = Bordűr
new-border-note = A bordűr egy útvonal mentén futó fonatsáv: egy ismétlődő egység, a sarkokban sarokegységekkel. A töröttvonalas és a zárt útvonalat a Létrehozás után a vásznon kell megrajzolni.
source-border = { $kind } bordűr, { $repeats } egység, { $corners } sarok

## Útvonal
border-title = Bordűr
border-path = Útvonal
border-path-straight = Egyenes
border-path-rectangle = Téglalap
border-path-polyline = Töröttvonal
border-path-closed = Zárt útvonal
border-length = Hossz (cella)
border-rect-w = Szélesség (cella)
border-rect-h = Magasság (cella)
border-path-length = Középvonal: { $cells } cella = { $mm } mm
border-points = { $n } pont, a vásznon rajzolva
border-draw-note = A Létrehozás után kattintson pontokat a vásznon; az Enter befejezi.
border-draw-help = Kattintással új pont (fél cellára igazítva); zárt útvonalnál az első pontra kattintva, Enterrel vagy jobb kattintással fejezheti be; a Backspace törli az utolsó pontot; az Esc megtartja a régi útvonalat.
border-drawing = Útvonal rajzolása: { $n } pont
border-path-finish = Útvonal kész
border-path-undo = Utolsó pont törlése
border-path-cancel = Mégse
border-redraw = Útvonal újrarajzolása a vásznon

## Egység és sarokegység
border-unit = Egység
border-unit-source = Az egység
border-unit-inline = itt szerkesztett rács
border-unit-capsule = „{ $id }” kapszula
border-unit-cols = Egység hossza (cella)
border-unit-rows = Bordűr szélessége (cella)
border-unit-editor = Egység: egy forgáspontra kattintva váltja a törését
border-corner-editor = Sarokegység: egy forgáspontra kattintva váltja a törését
border-unit-note = A vásznon a Törés eszköz bármelyik ismétlődésen át az egységet szerkeszti: minden ismétlődés vele változik.
border-unit-clear = Törlés
border-mask-mode = Cellák maszkolása
border-cell-aria = { $row }. sor, { $col }. oszlop: { $masked ->
    [true] maszkolt
   *[false] élő
}
border-pivot-aria = { $row }. sor, { $col }. oszlop: { $brk }
border-corner = Sarokstílus
border-corner-plait = Fonat
border-corner-mitre = Gér
border-corner-bend = Hajlítás
border-corner-unit = Sarokegység
border-corners = { $n ->
    [0] Ezen az útvonalon nincs sarokegység.
   *[other] Ezen az útvonalon { $n } sarokegység van.
}

## Illesztés és ismétlődés
border-fit = Illesztés
border-fit-policy = Illesztési mód
border-fit-stretch = Az egységek nyújtása
border-fit-spacer = Az egységek maradnak, a maradék kitöltés
border-fit-exact = Csak pontos kitöltés
border-fit-tolerance = Tűrés (%)
border-fit-current = Most { $n } egység, { $stretch }% nyújtással.
border-fit-candidates = Illesztési lehetőségek
border-fit-auto = Legjobb illesztés (automatikus)
border-fit-row = { $repeats } egység, nyújtás { $stretch }%: egy egység { $unit } mm, összesen { $length } mm
border-repeats = Ismétlődés
border-ends = Nyitott végek
border-end-start = Eleje
border-end-end = Vége
border-ends-note = Végződés nélkül a szálak a végen visszafordulnak.

## Végződések
termination-none = Nincs (visszafordul)
termination-point = Hegyes vég
termination-loop = Hurok
termination-merge = Összefolyás
termination-zoomorph = Állatfej
termination-glyph = Jel

## Hibák
border-err-range = Az egység mérete 1 és 24 cella között, az útvonal hossza pozitív legyen.
border-err-points = Rajzoljon legalább két pontot (zárt útvonalhoz hármat).
border-err-core = Ez a bordűr nem építhető fel: { $msg }

## Előzmények
history-border-path = A bordűr útvonala megváltozott
history-border-unit-size = Egység átméretezve: { $cols } × { $rows }
history-border-unit-source = Az egység forrása megváltozott
history-border-corner = Sarokstílus: { $corner ->
    [plait] fonat
    [mitre] gér
    [bend] hajlítás
   *[unit] sarokegység
}
history-border-fit = Az illesztési mód megváltozott
history-border-repeats = { $n ->
    [0] Ismétlődés: legjobb illesztés
   *[other] Ismétlődés: { $n }
}
history-border-end = A bordűr vége megváltozott
history-border-unit = Az egység törése megváltozott
history-border-mask = Az egység maszkja megváltozott
history-border-clear = Az egység törölve

## Bejelentések
a11y-path-started = Bordűrútvonal rajzolása: kattintson pontokat a vásznon, az Enter befejezi.
a11y-path-point = { $n } pont
a11y-path-cancelled = Útvonalrajzolás visszavonva; a bordűr megtartja az útvonalát.
border-unit-to-capsule = Az egység mentése kapszulaként

## Kapszulák
capsule-title = Kapszulák
capsule-make = Kapszula a kijelölésből
    .tooltip = A kijelölt cellák a töréseikkel kapszulává válnak; csatlakozói azok az oldalak, amelyek a rács további része vagy nyitott szegély felé néznek
capsule-make-help = Jelöljön ki cellákat a Kijelölés eszközzel, hogy kapszulát készítsen belőlük.
capsule-library = Kapszulatár
capsule-library-empty = Ebben a dokumentumban még nincs kapszula.
capsule-thumb-alt = „{ $id }” kapszula
capsule-rename = Kapszula neve: „{ $id }”
capsule-size = { $cols } × { $rows } cella, { $ports } csatlakozó
capsule-place = Elhelyezés
capsule-delete = Törlés
capsule-placing = „{ $id }” elhelyezése
capsule-placing-help = Vigye a vászon fölé, és kattintson az elhelyezéshez; csatlakozói a rács nyitott szegélyének (vagy egy másik kapszulának) azokhoz a csonkjaihoz kapcsolódnak, amelyekhez érnek. R: forgatás, M: tükrözés, Esc vagy jobb kattintás: befejezés.
capsule-turn = Forgatás 90°-kal
capsule-mirror = Tükrözés
capsule-placements = Elhelyezett kapszulák
capsule-placement = „{ $id }”: { $row }. sor, { $col }. oszlop, { $deg }°{ $mirror ->
    [true] , tükrözve
   *[false] {""}
}
capsule-move-left = Mozgatás egy cellával balra
capsule-move-up = Mozgatás egy cellával fel
capsule-move-down = Mozgatás egy cellával le
capsule-move-right = Mozgatás egy cellával jobbra
capsule-remove = Eltávolítás
capsule-ports = Csatlakozók: { $joined } kapcsolva, összesen { $ports }
capsule-port-join = Csatlakozó kapcsolása: { $port }
capsule-join-straight = Egyenes (a szálak áthaladnak)
capsule-join-sealed = Zárt (fal)
capsule-port-open = nincs kapcsolva: kifut
capsule-turned-over = Ez az elhelyezés tükrözött, ezért a szövése a megfordított kép.
capsule-err-grid = Kapszulát rácsból lehet készíteni, és rácsba lehet elhelyezni.
capsule-err-empty = Előbb jelöljön ki cellákat.
capsule-err-id = Ez a név üres vagy már foglalt.
capsule-err-in-use = A bordűr ezt a kapszulát használja egységként.
capsule-err-unknown = Nincs ilyen kapszula.
capsule-err-core = A kapszula nem kerülhet oda: { $msg }

## Előzmények (kapszulák)
history-capsule-make = „{ $id }” kapszula elkészült
history-capsule-rename = Kapszula átnevezve: „{ $id }”
history-capsule-delete = „{ $id }” kapszula törölve
history-capsule-place = „{ $id }” kapszula elhelyezve
history-capsule-turn = Elhelyezett kapszula elforgatva
history-capsule-mirror = Elhelyezett kapszula tükrözve
history-capsule-move = Elhelyezett kapszula áthelyezve
history-capsule-remove = Elhelyezett kapszula eltávolítva
history-capsule-join = Csatlakozó kapcsolása megváltozott

## Bejelentések (kapszulák)
a11y-capsule-placing = Kapszula elhelyezése: kattintson a vásznon, R: forgatás, M: tükrözés, Esc: befejezés.

## A Vágás eszköz végződései (homokozó)
cut-kind = A Vágás eszköz ezt készíti
cut-zoomorph-note = A vágás mindkét vége megkapja a jelet, a szalag szélességéhez illesztve és felállítva; a Tükrözés megfordítja. A mintacsomagok saját fejeket is hozhatnak (heads/*.json).
cut-merge-first = Összefolyás: kattintson az első végre.
cut-merge-second = Összefolyás: most kattintson a második végre (az elsőre kattintva visszavonja).
cut-refused = Ez a végződés nem lehetséges: { $msg }
history-termination = { $kind ->
    [loop] Hurok végződés hozzáadva
    [merge] Összefolyó végződés hozzáadva
    [zoomorph] Állatfej végződés hozzáadva
   *[other] Végződés hozzáadva
}
a11y-termination = { $kind ->
    [loop] Hurok végződés hozzáadva
    [merge] A végek összefolynak
    [zoomorph] Állatfej végződés hozzáadva
   *[other] Végződés hozzáadva
}; { $strands }
a11y-merge-first = Az első vég kiválasztva; kattintson a második végre az összefolyáshoz.
a11y-merge-cancelled = Összefolyás visszavonva.

## Polár és rácsos források átméretezése
history-resize-source = Átméretezve: { $a } × { $b }
