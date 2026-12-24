# DRAFT — machine-assisted, awaiting native review
# Mintacsomagok, óravezető, feladatok, történeti gyűjtemény és
# feladatlapok. A csomagok saját szövegei a csomag
# i18n/<nyelv>/*.ftl fájljaiból jönnek.

## Mintacsomagok

packs-title = Mintacsomagok
packs-import = Csomag importálása…
packs-import-note = Válassz egy .knotpack (vagy .zip) fájlt: egy tömörített mintacsomag-mappát, a gyökerében a pack.json fájllal. A Knotwork Studio ellenőrzi, és telepítés előtt megmutatja, mit tartalmaz. Ezen az eszközön marad.
packs-imported = Mintacsomag hozzáadva: „{ $name }”.
packs-import-failed = Ez a csomag nem használható: { $msg }
packs-remove = Eltávolítás
packs-bundled = Beépített
packs-counts = { $templates } sablon, { $lessons } óra, { $exercises } feladat, { $corpus } gyűjteményi tétel
packs-not-kept = Túl nagy ahhoz, hogy a Knotwork Studio bezárása után megmaradjon: legközelebb importáld újra.
packs-page-note = A mintacsomagok egyszerű fájlok. Te döntöd el, mit importálsz, és megosztáshoz magad exportálod őket; a Knotnak nincs online galériája, és semmit sem küld sehová.
packs-source-imported = Importált
packs-no-licence = nincs licenc
packs-presets = { $n } előbeállítás
packs-shadows = Lecserél { $n } korábban betöltött elemet: { $ids }
packs-integrity-verified = Lezárva: a fájlok épek.
packs-integrity-unsealed = Nincs lezárva (kézzel tömörítve).
packs-integrity-mismatch = A fájlok megváltoztak a csomag elkészítése óta.
packs-enabled = A csomag használata
packs-export = .knotpack exportálása…
packs-exported = A(z) { $name } csomag exportálva.
packs-preview-label = Csomag ellenőrzése
packs-preview-title = „{ $name }” ellenőrzése telepítés előtt
packs-preview-meta = { $id } { $version } · Licenc: { $licence }
packs-preview-replaces = Lecseréli a telepített { $version } verziót.
packs-preview-ok = Nem található hiba.
packs-preview-errors = { $n } hiba: ez a csomag nem telepíthető.
packs-preview-warnings = { $n } figyelmeztetés.
packs-preview-shadows = { $n } már betöltött elemet cserél le:
packs-install = Telepítés
packs-cancel = Mégse
packs-make-title = Munkám mentése csomagként
packs-make-note = A megnyitott tervet (a kapszuláival) sablonként, a stílusát előbeállításként és a kalibrált anyagaidat egyetlen lezárt .knotpack fájlba teszi, amelyet megtarthatsz vagy megoszthatsz.
packs-make-id = Csomagazonosító (gyártó.név)
packs-make-name = Név
packs-make-licence = Licenc (SPDX)
packs-make-include = Tartalom
packs-make-design = A megnyitott terv sablonként ({ $capsules } kapszula)
packs-make-style = A stílusa előbeállításként
packs-make-materials = Kalibrált anyagaim ({ $n })
packs-make-save = .knotpack mentése…
packs-make-saved = A(z) „{ $name }” csomag mentve.
packs-make-failed = A csomag nem készíthető el: { $msg }
packs-make-bad-id = Adj a csomagnak azonosítót, például nevem.csomok: kisbetűk, számjegyek, _ és -, pontokkal elválasztva; a knot.* foglalt.
packs-make-bad-licence = A licencet SPDX-azonosítóként add meg, például CC0-1.0 vagy CC-BY-4.0.
packs-make-empty = Válassz valamit, ami a csomagba kerül.

## A Tanulás szakaszai

templates-cat-allen = Allen elemi csomói
templates-cat-border = Bordűrcsíkok
templates-cat-other = További sablonok
corpus-date-circa = kb. { $year }
corpus-date-range = { $from }–{ $to }

## Órák

lesson-steps = Az óra lépései
lesson-step-of = { $n }. lépés / { $total }
lesson-step-opened = { $n }. lépés: { $title }
lesson-leave = Kilépés az órából
lesson-locked-size = A rács mérete ebben a lépésben rögzített; töréseket elhelyezhetsz.
lesson-locked-breaks = A rács és a törései ebben a lépésben rögzítettek.
lesson-predict-first = Előbb becsülj: a számok a felfedés után jelennek meg.
lesson-skip = Kihagyás
lesson-reveal = Felfedés
lesson-reveal-disabled = Válaszolj minden kérdésre (vagy hagyd ki), hogy felfedhesd
lesson-facts = Amit a csomó mutat
lesson-next = Következő lépés
lesson-finish = Az óra befejezése
lesson-finished = Az óra véget ért. Ügyes voltál!
lesson-design-missing = Ennek a lépésnek a terve („{ $id }”) egyik betöltött mintacsomagban sincs meg.
prediction-correct = Azt mondtad: { $guess }; a helyes válasz: { $answer }. Eltaláltad!
prediction-off-by = Azt mondtad: { $guess }; a helyes válasz: { $answer }.
prediction-skipped = Kihagytad; a helyes válasz: { $answer }.
prediction-not-computable = Ennél a tervnél a válasz nem számolható ki.
edu-count-hidden = a szám a felfedésig rejtve
edu-validity-hidden = az érvényesség a felfedésig rejtve
edu-counts-after-reveal = A szálak, a keresztezések és az érvényesség a felfedés után jelennek meg
edu-pivot-announce = { $r }. sor, { $c }. oszlop: { $state ->
        [none] nincs törés
        [horizontal] vízszintes törés
       *[vertical] függőleges törés
    }
edu-locked-size = A rács mérete ezen az órán rögzített.
edu-locked-breaks = A törések ezen az órán rögzítettek.

## Történeti gyűjtemény

corpus-citation = Hivatkozás
corpus-licence-note = Képek
corpus-reconstruction = A rekonstrukcióról
corpus-reviewed-by = A forrással egybevetette: { $name }.
corpus-region-irish = Ír
corpus-region-northumbrian = Northumbriai
corpus-region-welsh = Walesi
corpus-region-pictish = Pikt
corpus-region-scottish = Skót
corpus-region-other = Egyéb
corpus-confidence-exact = Pontos
corpus-confidence-close = Közelítő
corpus-confidence-schematic = Vázlatos
corpus-open-read-only = Megnyitás csak olvasásra
corpus-open-copy = Megnyitás másolatként
corpus-opened-read-only = Csak olvasásra megnyitva: a rács és a törései zároltak. Szerkesztéshez nyisd meg másolatként.
corpus-opened-copy = Szerkeszthető másolatként megnyitva.

## Órák a Tanulás oldalon

lessons-title = Órák
lessons-note = Óratervek a mintacsomagokból: minden lépés megnyit egy tervet, becslést kér, aztán felfed. A haladás csak ezen az eszközön tárolódik.
lessons-steps = { $n } lépés
lessons-start = Indítás
lessons-resume = Folytatás: { $n }. lépés
lessons-reset = Haladás törlése

## A csomagok sablonjai, a feladatok és a gyűjtemény

templates-repeat = ismétlődés: { $n } cella
templates-unverified = ellenőrizetlen
    .tooltip = A törések helyét Allen ábráiról olvastuk le; a táblákkal még nincs egybevetve.
templates-allen-note = J. Romilly Allen nyolc elemi csomója (1904) rácscsíkként, az ismétlődésükkel — bordűregységnek is használhatók. Az ellenőrizetlennek jelölteket még össze kell vetni Allen tábláival.
exercises-title = Feladatok
exercises-note = Gyakorold a gráfmódszert: becsülj meg egy számot, vagy változtasd a tervet, amíg az Ellenőrzés helyesnek nem mondja. A tippek egyenként jönnek.
exercises-start = Indítás
exercise-panel = Feladat
exercise-leave = Kilépés a feladatból
exercise-your-strands = A válaszod: hány szál?
exercise-your-crossings = A válaszod: hány keresztezés?
exercise-build-note = Szerkeszd a tervet a vásznon, aztán nyomd meg az Ellenőrzés gombot.
exercise-check = Ellenőrzés
exercise-hint = Tipp ({ $n } / { $total })
exercise-hints = Tippek
exercise-reveal = A megoldás mutatása
exercise-correct = Helyes — ügyes voltál!
exercise-not-yet = Még nem. Próbáld újra, vagy kérj tippet.
exercise-no-guess = Előbb írd be a válaszodat.
exercise-error = Ez a terv nem ellenőrizhető: { $msg }
exercise-answer-strands = A megoldás: { $n } szál.
exercise-answer-crossings = A megoldás: { $n } keresztezés.
exercise-answer-design = A megoldás a terved mellett:
exercise-open-answer = A megoldás megnyitása másolatként
exercise-answer-fingerprints = Minden terv elfogadott, amelynek szálai egyeznek: { $n } szál, { $passes } áthaladással.
exercise-source = Forrás: { $source }
corpus-title = Történeti gyűjtemény
corpus-note = Kéziratok és faragott kövek fonatdíszeinek rekonstrukciói tervként rajzolva — soha nem fényképek. Mindegyik megnevezi a forrását, és azt, hol látható engedélyezett kép.
corpus-filter = Szűrés régió szerint

## Feladatlapok: a nyomtatott szöveg, aztán a párbeszédablak

worksheet-title = Kelta csomó: számold meg a szálakat
worksheet-answer-key = megoldókulcs
worksheet-name = Név
worksheet-class = Osztály
worksheet-date = Dátum
worksheet-prompt-l1 = Kösd össze a pontokat átlókkal, és fejezd be a fonatot. Hány szálból áll?
worksheet-prompt-l2 = Fejezd be az íveket, és szőj felül-alul váltakozva. Számold meg a szálakat, és írd fel: lnko(p, q).
worksheet-prompt-l3 = A törések fele be van jelölve. Rajzold be a többit úgy, hogy a csomó { $target } szálból álljon. Ellenőrzés: szálak ≡ lnko + törések (mod 2).
worksheet-level = { $n }. szint
worksheet-grid-size = { $cols } × { $rows } cella
worksheet-check-bar = 10 mm - mérd meg, hogy a nyomat valódi méretű-e
worksheet-alt-grid = { $cols } × { $rows } cellás pontrács, { $pitch } mm-es pontközzel.
worksheet-answer = Megoldás: { $strands }.
worksheet-answer-gcd = Megoldás: { $strands }; lnko({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Megoldás: { $strands }; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer = A kész csomó { $n } szálból áll; a szálak a rajzon számozva.
worksheet-dialog-title = Feladatlap
worksheet-open = Feladatlap…
worksheet-level-label = Szint
worksheet-level-1 = 1. szint: pontok
worksheet-level-2 = 2. szint: pontok és átlók
worksheet-level-3 = 3. szint: szerkesztés és a törések fele
worksheet-set = Sorozat mindhárom szinttel
worksheet-steps = Előre megrajzolt Bain-lépések
worksheet-pitch = Pontköz
worksheet-paper = Papír
worksheet-paper-a4 = A4
worksheet-paper-letter = Letter
worksheet-langs = Nyelvek
worksheet-answer-key-label = Megoldókulcs külön oldalon
worksheet-dyslexia = Diszlexiabarát (krémszínű papír, jól megkülönböztethető betűk, tágabb sorköz)
worksheet-design = A 3. szint törései az aktuális tervből jönnek ({ $cols } × { $rows } cella).
worksheet-plait = Az aktuális terv nem rács: az alábbi méretű fonat kerül a lapra.
worksheet-cols = Oszlopok
worksheet-rows = Sorok
worksheet-download = PDF letöltése
worksheet-print = Nyomtatás
worksheet-pages = { $n } oldal
worksheet-true-size = 100%-os méretben („tényleges méret”) nyomtasd; a 10 mm-es léc ellenőrzi.
worksheet-pitch-range = A pontköz 5 és 25 mm között lehet.
worksheet-unsupported = A feladatlaphoz egész sorokból álló rács kell.
worksheet-saved = A feladatlap elmentve.
