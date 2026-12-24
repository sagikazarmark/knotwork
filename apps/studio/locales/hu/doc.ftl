# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Dokumentum-életciklus, Sablonok, Megosztás, Véletlen és Importálás (hu).
# A szakszavak a locales/hu/GLOSSARY.md szerint.

## lifecycle

doc-new = Új
doc-new-free = Új szabad gráf
doc-open = Megnyitás…
doc-open-recent = Legutóbbiak
doc-recent-empty = Nincs legutóbbi dokumentum
doc-recent-missing = Ez a fájl már nincs meg
doc-clear-recent = Lista törlése
doc-save = Mentés
doc-download = Letöltés
doc-save-as = Mentés másként…
doc-download-as = Letöltés másként…
doc-file-name = Fájlnév
doc-template-note = Eredeti sablon: { $note } Licenc: { $licence }.
doc-share = Megosztás…
doc-random = Véletlen…
doc-import = Importálás…
doc-downloaded-copy = { $name } — letöltött másolat
doc-saved = Mentve
doc-saved-at = Mentve: { $time }
doc-autosaved = Automatikusan mentve: { $time }
doc-autosaved-not-downloaded = Automatikusan mentve: { $time } — még nincs letöltve
doc-downloaded = Letöltve: { $name } — a Letöltések mappában találja.
doc-saved-to = Mentve: { $name }
doc-download-bar = A munkáját ez a böngésző csak helyreállításhoz őrzi meg. A megtartásához töltse le a fájlt.
doc-download-now = Fájl letöltése
doc-unsaved-title = Nem mentett változások
doc-unsaved-body = Menti a változásokat („{ $name }”), mielőtt továbblép?
doc-dont-save = Nem mentem
doc-cancel = Mégse
doc-recover-title = Helyreállítja a nem mentett munkát?
doc-recover-body = Helyreállítja a nem mentett munkát („{ $name }”, { $time })?
doc-recover-privacy = A másolat csak ezen az eszközön volt; semmi sem került elküldésre.
doc-recover-more = Ezután még { $n } dokumentum állítható helyre.
doc-recover = Helyreállítás
doc-discard = Elvetés
doc-keep = Megtartás későbbre
doc-recover-gone = „{ $name }”: a helyreállítási másolat már nincs meg.
doc-autosave-failed = Az automatikus mentés nem sikerült: { $msg }
doc-drop = Ejtsen ide egy .knot fájlt vagy a Knotwork Studio által exportált SVG/PNG fájlt a megnyitáshoz
doc-underlay = „{ $name }”: nincs benne Knotwork-dokumentum — átrajzoláshoz használja az Alátétkép betöltése… parancsot.
doc-rejected = Ez nem nyitható meg: { $reason }
doc-opened-embedded = A beágyazott dokumentum („{ $name }”) új dokumentumként megnyitva.
doc-opened-code = A megosztott kód új dokumentumként megnyitva.
a11y-opened = Megnyitva: { $name }
a11y-opened-copy = Megnyitva: { $name } másolata
a11y-autosaved = Automatikusan mentve helyreállításhoz
err-permission-denied = Hozzáférés megtagadva — válassza ki a mentés helyét a Mentés másként… paranccsal
err-not-found = Nem található: { $what }
err-unsupported = Itt nem érhető el: { $what }
err-io = A fájl nem olvasható vagy írható: { $msg }
err-quota = A böngésző tárhelye megtelt — töltse le most a fájlt.
err-internal = Hiba történt: { $msg }

## Templates

templates-all = Mind
templates-thumb-alt = { $title }, Kész nézet
templates-licence = Licenc: { $licence }
template-kind-plait = Fonat
template-kind-frame = Keret
template-kind-cross = Kereszt
template-kind-window = Ablak
template-kind-rings = Gyűrűk
template-kind-trefoil = Lóhere
template-kind-solomon = Salamon-csomó
template-kind-emblem = Embléma

## Share

share-title = Megosztás
share-code-aria = Tömör kód
share-copy-code = Kód másolása
share-copy-link = Hivatkozás másolása
share-sheet = Megosztás…
share-text = Egy csomó, amelyet a Knotwork Studio készített
share-code-copied = Kód másolva
share-link-copied = Hivatkozás másolva
share-url-aria = Megosztási hivatkozás
share-qr-aria = A megosztási hivatkozás QR-kódja
share-qr-too-long = Ez a kód túl hosszú egy QR-kódhoz; ossza meg inkább a hivatkozást vagy a .knot fájlt.
share-losses = A kódban nem szerepel
share-loss-style = Stílus (szélesség, rés, színek): a kód csak a rácsot, a töréseket, a maszkokat és a szegélyt tartalmazza
share-loss-flips = keresztezésenkénti átfordítások
share-loss-stitch = öltésparaméterek
share-loss-terminations = Végződések
share-loss-overrides = szálankénti felülírások
share-privacy = Semmi sem hagyja el ezt az eszközt, hacsak ön el nem küldi ezt a hivatkozást. A kód csak a rács méretét, a töréseket és a maszkokat írja le.
share-grid-only = Tömör kód csak rácsos tervekhez létezik — ossza meg inkább a .knot fájlt.
share-half-rows = A tömör kód csak egész sorokat tartalmaz; ennek a rácsnak fél sora van — ossza meg inkább a .knot fájlt.
share-too-large = A tömör kód legfeljebb { $max } × { $max } méretű rácsot tartalmazhat — ossza meg inkább a .knot fájlt.
share-paste = Kód beillesztése
share-paste-button = Beillesztés
share-open = Megnyitás
share-code-error-at = { $index }. karakter: { $msg }
share-code-error = Ez a kód nem olvasható: { $msg }

## Random

random-title = Véletlen terv
random-density = Sűrűség
random-wall = Törésfutás hossza
random-wall-min = Legrövidebb futás
random-wall-max = Leghosszabb futás
random-sym-none = Nincs
random-sym-four-fold = Négyszeres
random-filters = Szűrők
random-filter-tails = Nincsenek farkak
random-filter-donuts = Nincsenek egycellás mezők
random-filter-twists = Nincsenek csavarodások
random-filter-sinks = Nincsenek nyelők
random-filter-ladders = Nincsenek létrák
random-single = Egyetlen szál
random-masks = A jelenlegi maszkok használata
random-masks-none = A rácson nincs maszk
random-border-open = Nyitott szegély
random-seed = Mag
random-copy-seed = Másolás
random-seed-copied = Mag másolva
random-shuffle = Új mag
random-seed-invalid = A mag egy egész szám 0 és 18446744073709551615 között.
random-generate = Létrehozás
random-determinism = Ugyanaz a mag és ugyanazok a beállítások a Knotwork Studio ezen változatában ugyanazt a tervet adják.
random-result = { $label }: { $strands }.
random-single-failed = Ezekkel a beállításokkal nem sikerült egyetlen szállá összekötni.
history-random = Véletlen { $cols }×{ $rows }, mag: { $seed }
a11y-random = { $label }; { $strands }

## Import

import-title = Importálás
import-help = Illesszen be egy celtic-knot-maker hivatkozást, egy ASCII-térképet (egy „W H” sor, majd a térkép) vagy egy Knotwork-kódot. Semmi sem kerül elküldésre.
import-kind = Fajta
import-kind-auto = Felismerés
import-kind-ckm = celtic-knot-maker hivatkozás
import-kind-ascii = ASCII-térkép
import-kind-compact = Knotwork-kód vagy hivatkozás
import-detected = Felismerve: { $kind }
import-text = Importálandó szöveg
import-preview = { $size } rács, { $strands }
import-losses = Nem importált
import-assumptions = Feltételezve
import-open = Megnyitás új dokumentumként
import-opened = Importálva ({ $kind }) új dokumentumként.
import-empty = Illesszen be valamit az importáláshoz.
import-error = Nem importálható: { $msg }
new-document-title = Új dokumentum
new-home-title = Hogyan szeretnél kezdeni?
new-home-note = Készíts saját tervet, vagy indulj ki egy sablonból.
new-home-create = Rács, poláris forrás, szabad gráf és további lehetőségek.
new-from-template = Sablonból
new-create-tab = Létrehozás
new-grid = Rács
new-inspiration = Egy kis inspiráció
new-builtin = Beépített
new-source-note = Létrehozás előtt állítsd be a forrást. A méretek cellaszámok; a megjelenés és a fizikai méret a szerkesztőben módosítható.
new-free-note = Kezdj üres vázzal. Létrehozás után add hozzá az első csúcsot a szerkesztőben.
new-template-copy-note = Szerkeszthető másolatot készít a sablon stílusával és forrásmegjelölésével. Az eredeti a katalógusban marad.
new-select-template = Válassz a szűrőknek megfelelő, elérhető sablont.
new-search = Sablonok keresése
new-no-templates = Nincs megfelelő sablon. Módosítsd a keresést vagy a mintacsomagszűrőt.
new-import-packs = Mintacsomagok importálása / kezelése…
new-back = Vissza az új dokumentumhoz
new-create-copy = Szerkeszthető másolat létrehozása
new-preview-label = Előnézet
new-preview-large = A nagyobb terv előnézete létrehozás után a szerkesztőben érhető el.
new-underlay-needs-document = Hozz létre vagy nyiss meg egy dokumentumot a háttérkép importálása előtt.

new-home-label = Kezdőlap
new-home-create-title = Dokumentum létrehozása
new-home-template-title = Kezdés sablonból
new-home-template-note = Találj kiindulópontot. Alakítsd a sajátodra.
new-choose-source = Forrás kiválasztása
new-browse-templates = Sablonok böngészése
new-continue = Dokumentum folytatása
new-choose-source-note = Válaszd ki, hogyan épüljön fel a terved
new-source-grid-note = Sorok és oszlopok. Kezdj törések nélküli fonattal.
new-source-free-note = Helyezz el csúcsokat és rajzolj éleket kézzel.
new-source-polar-note = Rendezd a cellákat gyűrűkbe és szektorokba.
new-source-lattice-note = Háromszögű, hatszögű vagy döntött elrendezés.
new-source-wrapped-note = Folytasd a rácsot egy henger vagy tórusz körül.
new-source-border-note = Ismételj egy egységet egyenes vagy téglalap alakú útvonalon.
new-cols-cells = Oszlopok (cellák)
new-rows-cells = Sorok (cellák)
new-grid-units-note = Kezdéskor oldalanként legfeljebb 120 cellát adhat meg. A Terv panelen ezt 200-ra növelheti, vagy beállíthatja a fizikai méretet.
new-default-style-note = Az alapértelmezett stílussal indul. A megjelenést a szerkesztőben finomíthatod.
new-no-document-note = Nincs aktív dokumentum. Válassz kiindulópontot.
new-keep-current-note = A jelenlegi dokumentum az új létrehozásáig nyitva marad.
new-cancel-home = Mégse · vissza a kezdőlapra
new-cancel-document = Mégse · vissza a dokumentumhoz
new-create-document = Dokumentum létrehozása

doc-retry = Újra
doc-persistence-error-title = A művelet nem sikerült
doc-recovery-copies = Helyreállítási másolatok…
