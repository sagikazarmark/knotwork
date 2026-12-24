# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — keret, eszköztár, Terv panel, állapotsor és előzménycímkék (hu).
# A szakszavak a locales/hu/GLOSSARY.md szerint. A magyarban számnév után
# a főnév egyes számú („2 szál”), ezért a többes számú elágazás többnyire
# egyetlen alakra egyszerűsödik.

## Shell

app-name = Knotwork Studio
route-loading = Betöltés…
ui-untitled = Névtelen
ui-modified = Módosítva
ui-unmodified = Nincs változás
route-templates = Sablonok
route-packs = Csomagok
route-export = Exportálás
route-print = Nyomtatás
route-settings = Beállítások
route-help = Súgó
ui-back-to-editor = Vissza a szerkesztőbe
ui-close = Bezárás
ui-language = Nyelv
ui-language-draft = { $name } (vázlat)

## Studio shell

studio-analysis = Elemzés
studio-inspector = Tulajdonságok
studio-close-inspector = Tulajdonságok bezárása
studio-open-inspector = Tulajdonságok megnyitása
studio-symmetry-off = Szimmetria: Ki
studio-style-scope = Teljes stílus · minden szál
inspector-expand = Tulajdonságok kibontása
inspector-restore = Vászon megjelenítése a tulajdonságok mellett
resize-pending = Rács: { $current } · Függőben: { $draft }
resize-review = Alkalmazza a rács új méretét?
resize-discard = Átméretezés elvetése
resize-apply = Terv átméretezése
dimensions-proof = Exportálási méret ellenőrzése
hint-break-help = A törések működése
hint-select-touch = Érintse meg a szalagot a szál kijelöléséhez. Húzzon keretet a forgáspontok köré.
fit-usable = Margókon belüli hely
fit-grid-only = Csak a rács
fit-overrun = A minta túlnyúlása (szélesség × magasság)
fit-within = A szalag szélei a margókon belül vannak.
fit-unlock-cell = Az illesztéshez kapcsolja ki „A cellaméret marad” beállítást.
size-cut = Vágási útvonalak
size-tool = Szerszámpályák
job-review = Ellenőrzés
job-recheck = A minta vagy a beállítások módosultak. Ellenőrizze újra a kimenetet.
strand-identifier = Szálazonosító
zoom-to-edit = Nagyítás szerkesztéshez
last-break = Utolsó törés
break-consequence = Egy törés két szálat egyesíthet vagy egyet kettéoszthat. Ellenőrizze a szálak számát az Elemzésben.
hint-flood-touch = A maszk kitöltéséhez vagy eltávolításához koppintson egy területre.
flood-ignore = Törések figyelmen kívül hagyása
selection-horizontal = Vízszintes
selection-vertical = Függőleges
selection-clear = Törések törlése
selection-pivots = Forgáspontok: { $n }
selection-cells = Cellák: { $n }
selection-strands = Szálak: { $n }
studio-style-locked = A stílust az aktív lecke vagy feladat kezeli.
studio-learn = Tanulás
studio-tools-menu = Eszközök
studio-show-on-canvas = Megjelenítés a vásznon
studio-resize-inspector = Oldalsáv átméretezése (nyílbillentyűk; dupla kattintás az alaphelyzethez)
studio-application-menu = Alkalmazásmenü
studio-document-menu = Dokumentum
studio-no-weave = Nem látható fonat
studio-masked = A maszk az egész rácsot elfedi. Válassza az Elemzés panelen a „Maszkok törlése” lehetőséget, vagy vonja vissza az utolsó módosítást.
studio-zoom = Nagyítás: illesztés vagy 100%
fab-empty-recovery = Nincs kivágható minta. A terven tegye láthatóvá a cellákat, adjon hozzá mintát, vagy vonja vissza az utolsó módosítást.
fab-stencil-open = A fonat állapota: { $validity }. A sablon követi a nyitott végeket. Ellenőrizze a helyüket a vágási előnézetben.
fab-stencil-validity = A fonat állapota: { $validity }. Ellenőrizze a keresztezések hézagait a vágási előnézetben.
studio-tool-options = Eszközbeállítások

## Offline and updates

ui-update-available = Frissítés érhető el — újratöltés
ui-update-message = Elkészült a Knotwork Studio új változata. Mentse a munkáját, majd töltse újra az oldalt a használatához.
ui-update-aria = Alkalmazásfrissítés
settings-section-offline = Offline
settings-offline-ready = Offline használatra kész: a Knotwork Studio ezen az eszközön hálózat nélkül is működik.
settings-offline-pending = Az offline használat előkészítése…
settings-offline-unavailable = Ebben a böngészőben nem érhető el az offline használat; hagyja nyitva ezt a lapot, vagy töltse le gyakran a munkáját.

## Settings

settings-intro = A beállításokat ez az eszköz tárolja; egyik dokumentumnak sem részei.
settings-section-language = Nyelv és számok
settings-section-display = Megjelenítés
settings-language-draft-note = Ez a fordítás gépi segítséggel készült vázlat, anyanyelvi lektorálásra vár. Az angol változat a mérvadó; a javításokat szívesen fogadjuk.
settings-decimal = Tizedesjel
settings-decimal-follow = A nyelv szerint
settings-decimal-point = Pont (1,234.5)
settings-decimal-comma = Vessző (1 234,5)
settings-units = Hosszmértékegység
settings-units-mm = Milliméter (mm)
settings-units-in = Hüvelyk (in)
settings-high-contrast = Nagy kontrasztú téma
    .note = Fekete a fehéren, erős körvonalakkal; a stílus Nagy kontraszt palettája ettől független.
settings-reduced-motion = Kevesebb animáció
settings-motion-follow = A rendszer szerint
settings-motion-on = Be
settings-motion-off = Ki
settings-dyslexia = Diszlexiabarát szöveg
    .note = Egyszerű talpatlan betűk, nagyobb térköz, törtfehér háttér és balra igazított szöveg.
settings-ui-scale = Betűméret
settings-reset = Alapértékek visszaállítása
settings-example = Példa: { $sample }

## toolbar

toolbar-aria = Eszközök
tool-break = Törés
    .tooltip = Kattintson egy forgáspontra a törés váltásához; húzással festhet (B)
tool-mask = Maszk
    .tooltip = Cellák ki- és visszakapcsolása festéssel; Alt+kattintás kitölt (M)
tool-flood = Kitöltés
    .tooltip = Törésekkel határolt rész maszkjának kitöltése; Shift: a töréseket figyelmen kívül hagyja
tool-select = Kijelölés
    .tooltip = Kattintson a szalagra a szál kijelöléséhez. Húzzon keretet a forgáspontok köré, majd nyomja meg a H, V vagy Delete billentyűt (S)
tool-pan = Mozgatás
    .touch = Húzással mozgathatja a nézetet.
    .tooltip = Húzással mozgatja a nézetet (P, vagy tartsa lenyomva a szóközt)
ui-symmetry = Szimmetria
sym-mirror-h = Vízszintes tükör
    .tooltip = Tükrözés bal ↔ jobb (Shift+H)
sym-mirror-v = Függőleges tükör
    .tooltip = Tükrözés fent ↔ lent (Shift+V)
sym-rot2 = Forgatás 2
    .tooltip = Félfordulat a középpont körül
sym-rot4 = Forgatás 4
    .tooltip = Negyedfordulat a középpont körül
    .disabled = A Forgatás 4 négyzetes rácsot igényel
ui-view = Nézet
ui-view-finished = Kész
ui-view-skeleton = Váz
ui-view-construction-sheet = Szerkesztési lap
ui-view-xray = Röntgen
ui-zoom-in = Nagyítás
ui-zoom-out = Kicsinyítés
ui-zoom-fit = Illesztés
ui-zoom-100 = 100%
ui-undo = Visszavonás
ui-redo = Újra
ui-global-flip = Teljes átfordítás
    .tooltip = Minden keresztezés fölött/alatt viszonyának megfordítása (F)
ui-rulers = Vonalzók
ui-what-if = Előnézet: mi lenne, ha…

## design panel

panel-design = Terv
ui-grid = Rács
ui-cols = Oszlopok
ui-rows = Sorok
ui-anchor = Rögzítés
anchor-top-left = Bal felső sarok
anchor-top = Felső szél
anchor-top-right = Jobb felső sarok
anchor-left = Bal szél
anchor-centre = Közép
anchor-right = Jobb szél
anchor-bottom-left = Bal alsó sarok
anchor-bottom = Alsó szél
anchor-bottom-right = Jobb alsó sarok
ui-resize = Átméretezés
ui-resize-note = Az oldalanként 60 cellánál nagyobb rácsok szerkesztése lassabb.
ui-border = Szegély
ui-border-closed = Zárt
ui-border-open = Nyitott
side-n = Fent
side-e = Jobbra
side-s = Lent
side-w = Balra
ui-join = Szálak összekötése
    .tooltip = Töréseket ad hozzá, amíg a szálak a lehető legkevesebbé nem kapcsolódnak össze
join-minimal = Legkevesebb törés
join-symmetric = Szimmetria megtartása
ui-clear-breaks = Törések törlése
ui-clear-masks = Maszkok törlése
panel-history = Előzmények
panel-explain = Magyarázat
panel-style = Stílus
history-start = Dokumentum megnyitva

## Break names

brk-none = nincs törés
brk-horizontal = vízszintes törés
brk-vertical = függőleges törés

## status bar

status-aria = Állapot
status-strands = { $n } szál
status-crossings-regions = { $c } keresztezés · { $r } mező
status-pivot = Forgáspont: { $row }. sor, { $col }. oszlop
status-pivot-break = Forgáspont: { $row }. sor, { $col }. oszlop · { $brk }
status-cell = Cella: { $row }. sor, { $col }. oszlop
status-whatif = Következő módosítás: { $strands }
status-progress = { $stage } { $pct }%
stage-weaving = Szövés
stage-laying-out = Elrendezés
stage-listing = Rajzolás
validity-alternating = Váltakozó
validity-non-alternating = Nem váltakozó
validity-open = Nyitott
validity-non-alternating-open = Nem váltakozó, nyitott
validity-aria = Érvényesség: { $validity }. Aktiválja a magyarázathoz.
symmetry-flip-offer = A tükrözés átfordította a szövést — alkalmazza a teljes átfordítást?
ui-flip = Átfordítás
ui-not-now = Most nem
err-derive = Nem sikerült felépíteni a csomót: { $msg }
hint-view-fallback = Ez a nézet ({ $view }) ehhez a tervhez nem érhető el; a Kész nézet látható.
hint-palette-exhausted = { $strands } szál, { $colours } szín — a színek ismétlődnek

## history labels

history-set-break = { $break ->
        [none] Nincs törés
        [horizontal] Vízszintes törés
       *[vertical] Függőleges törés
    }: { $row }. sor, { $col }. oszlop
history-paint-breaks = { $n } törés festve
history-symmetric = { $n } forgáspont írva ({ $op })
history-set-breaks = { $n } törés beállítva
history-mask = { $n } cella maszkolva
history-unmask = { $n } cella maszkja levéve
history-flood = Kitöltés: { $count } cella { $masked ->
        [true] maszkolva
       *[false] maszk nélkül
    }
history-resize = Rács átméretezve: { $cols } × { $rows }
history-border = Szegély: { $border }
history-global-flip-on = Teljes átfordítás be
history-global-flip-off = Teljes átfordítás ki
history-join = Szálak összekötése: { $before } → { $after }
history-clear-breaks = Törések törlése
history-clear-masks = Maszkok törlése

about-title = Névjegy
about-version = Knotwork Studio { $version }.
about-code-licence = A kód szabad szoftver, választás szerint MIT vagy Apache 2.0 licenc alatt. A mellékelt sablonok és leckék CC0-ásak; a saját rajzaid, stenciljeid és feladatlapjaid a tieid.
about-typeface-title = Mellékelt betűtípus
about-typeface = A feladatlap-PDF-ek szövege { $family } betűtípussal készül, amely a SIL Open Font License 1.1 alatt van beágyazva. A vele készült dokumentumok szabadon felhasználhatók.
about-typeface-source = Forrás { $source }; SHA-256 { $sha256 }.
about-typeface-licence = Betűtípus licencének megjelenítése
