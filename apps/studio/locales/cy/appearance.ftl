# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — panel yr Arddull, newid Golwg, ffenestri Allforio ac Argraffu (cy).
# Termau yn ôl locales/cy/GLOSSARY.md.

## quantity input

qty-err-empty = Rhowch werth.
qty-err-number = Nid yw “{ $input }” yn rhif.
qty-err-unit-required = Ychwanegwch uned: mm neu mod.
qty-err-unknown-unit = Uned anhysbys “{ $unit }”.
qty-err-unit-not-allowed = Nid yw { $unit } ar gael yma.
qty-err-positive = Rhaid iddo fod yn fwy na 0.
qty-kept = Cedwir y gwerth dilys diwethaf.
qty-unit-of = Uned { $field }
unit-mm = mm
unit-cm = cm
unit-in = mod
unit-cell = cell
unit-edge = ymyl
unit-width = ×Lled
unit-stitch = pwyth
# Ôl-ddodiaid ar ôl rhif wedi'i deipio (mae'r dosrannydd yn darllen rhai pob iaith).
unit-sfx-mm = mm
unit-sfx-cm = cm
unit-sfx-in = mod
unit-sfx-cell = cell
unit-sfx-width = ×ll
unit-sfx-stitch = pw

## Style panel

style-width = Lled
style-gap = Bwlch
style-cell = Maint y gell
style-family = Teulu cromliniau
family-auto = Awto (Bézier tangiad)
family-tangent-bezier = Bézier tangiad
family-arc-line = Arc a llinell
family-biarc = Arciau (deuarc)
style-meta-offset = Atred y tro
style-meta-offset-auto = Awtomatig
style-meta-offset-hint = Pa mor bell y mae pwynt y tro yn ôl o ganol y Wal, fel cyfran o'r ymyl: mae llai yn cyrraedd yn ddyfnach i'r Toriad ac yn gwneud llabedau mwy; mae mwy yn fasach. Awtomatig: ¼ i Bézier tangiad, 0.29 i Arciau.
style-slide = Llithriad y croesfannau
style-slide-hint = Ble mae pob croesfan yn eistedd ar ymyl ei chell, fel cyfran o'r ymyl o'r Dot cornel o baredd eilrif: ½ yw'r Colyn. O dan ½ mae'r tyllau o amgylch y Dotiau hynny'n crebachu a'r llabedau'n tyfu — cyfrannedd cwlwm Solomon cerfiedig; uwchlaw ½, y gwrthwyneb. Wedi'i fwriadu ar gyfer motiffau ar Gridiau bach; ar graff rhydd mae'n llithro'r croesfannau ar hyd eu hymylon.
style-space-between-runs = { $value } cell rhwng rhediadau cyfochrog
style-space-between-runs-none = Mae rhediadau cyfochrog yn cyffwrdd.
style-cusp = Cwsb
cusp-pointed = Pigfain
cusp-round = Crwn
cusp-ogee = Ogî
cusp-polygonal = Polygonaidd
style-cusp-radius = Radiws y cwsb
style-cusp-segments = Segmentau
style-colouring = Lliwio
colouring-single = Un lliw
colouring-per-strand = Fesul llinyn
colouring-per-braid = Fesul plethiad
colouring-region = Ardal
colouring-custom = Personol (o'r ffeil)
style-colour = Lliw
style-region-colours = Lliwiau'r ardaloedd
style-palette = Palet
palette-okabe-ito = Okabe–Ito
palette-tol-bright = Tol Bright
palette-high-contrast = Cyferbyniad uchel
palette-greys = Llwydion
palette-custom = Personol
style-custom-palette = Lliwiau personol
    .hint = #rrggbb wedi'u gwahanu gan fylchau neu gomâu
    .error = Nid yw hon yn rhestr o liwiau #rrggbb: { $input }
style-stroke = Arddull y strôc
stroke-ribbon = Rhuban ag amlinell
stroke-double-line = Llinell ddwbl
stroke-stacked = Wedi'u pentyrru
stroke-centreline = Llinell ganol
style-outline = Amlinell
style-outline-width = Lled yr amlinell
style-outline-colour = Lliw'r amlinell
style-line-width = Lled y llinell (mm)
style-background = Cefndir
style-transparent = Tryloyw
style-preset = Rhagosodiad
style-preset-load = Llwytho
style-preset-save = Cadw fel…
style-preset-open = Agor ffeil…
style-preset-reset = Ailosod
style-preset-name = Enw
style-preset-saved = Cadwyd y rhagosodiad fel { $name }
style-preset-bad = Nid yw'n rhagosodiad arddull: { $msg }
style-preset-choose = Dewiswch ragosodiad…
hint-low-contrast = Mae lliw llinyn ar y cefndir hwn yn { $ratio }:1 — o dan 3:1.
hint-mode-forced = Lluniadu Gwir: { $reason }
hint-no-region-geometry = Mae lliwio ardaloedd angen geometreg yr ardaloedd; mae'r llinynnau'n cael eu lluniadu'n blaen.
hint-orphan-override = Nid yw lliw a ddiystyrwyd yn cyfateb i unrhyw linyn.
hint-transparent-true = Mae cefndir tryloyw yn gorfodi lluniadu Gwir.
hint-gap-overlap = Hanner y Lled + Bwlch + amlinell = { $sum } cell, mwy na { $limit } cell (hanner y pellter rhwng croesfannau): mae'r bylchau oddi tano yn torri i mewn i droadau'r groesfan nesaf. Lleihewch y Bwlch neu'r amlinell fel bod y ddau gyda'i gilydd o fewn { $room } cell.
hint-wall-overlap = Mae rhubanau'n gorgyffwrdd lle mae dwy Linyn yn pasio Wal ({ $spacing } cell ar wahân). Codwch atred y tro uwchlaw { $offset } neu lleihewch y Lled.
history-style-width = Lled { $value }
history-style-gap = Bwlch { $value }
history-style-cell = Maint y gell { $value }
history-style-family = Teulu cromliniau { $value }
history-style-meta-offset = Atred y tro { $value }
history-style-slide = Llithriad y croesfannau { $value }
history-style-cusp = Cwsb { $value }
history-style-cusp-radius = Radiws y cwsb { $value }
history-style-cusp-segments = Segmentau'r cwsb { $value }
history-style-colouring = Lliwio { $value }
history-style-colours = Lliwiau
history-style-palette = Palet { $value }
history-style-custom-palette =
    { $n ->
        [zero] Palet personol ({ $n } lliw)
        [one] Palet personol ({ $n } lliw)
        [two] Palet personol ({ $n } liw)
        [few] Palet personol ({ $n } lliw)
        [many] Palet personol ({ $n } lliw)
       *[other] Palet personol ({ $n } lliw)
    }
history-style-stroke = Arddull y strôc { $value }
history-style-outline = Amlinell
history-style-outline-width = Lled yr amlinell { $value }
history-style-line-width = Lled y llinell { $value }
history-style-background = Cefndir
history-style-construction = Gosodiadau'r daflen lunio
history-style-preset = Rhagosodiad arddull { $name }
history-style-reset = Ailosod yr arddull

## View switcher

view-options = Dewisiadau'r olwg
view-forces-true = Bob amser wedi'i luniadu'n Wir: mae'r bylchau dan yn geometreg go iawn.
view-true-badge = Gwir
view-mode-painted = Lluniadu: Wedi'i baentio
view-mode-true = Lluniadu: Gwir
view-keys = Pan fo'r ffocws ar y cynfas, mae bysellau 1–4 yn newid yr olwg.
skeleton-break = Torri wrth y bylchau dan
skeleton-width = Lled y llinell (mm)
xray-hidden = Pasiadau cudd
xray-dashed = Toredig
xray-translucent = Lled-dryloyw
xray-opacity = Didreiddedd (%)
construction-dots = Dotiau
construction-breaks = Marciau toriad
construction-bands = Rhubanau
construction-cell-lines = Llinellau'r celloedd
construction-grey = Llwyd (%K)
construction-note = Mae gosodiadau llunio'n perthyn i'r arddull (gellir eu dadwneud).

## Export dialog

export-purpose = Diben
purpose-screen = Sgrin
purpose-print = Argraffu
export-format = Fformat
format-svg = SVG
format-png = PNG
format-pdf = PDF drwy Argraffu…
pdf-size-title = Dewis maint y gwaith celf i’w argraffu
pdf-screen = Gwaith celf presennol: { $size }
pdf-saved = Maint argraffu wedi’i gadw: { $size }
pdf-use-screen = Defnyddio maint presennol y gwaith celf
pdf-use-print = Cadw’r maint argraffu
output-analysis = Agor Dadansoddiad
export-size = Maint
size-as-designed = Fel y'i dyluniwyd
size-longest = Yr ochr hiraf
size-by = Mesur yn ôl
size-grid = Grid adeiladu
size-artwork = Gwaith celf gorffenedig
size-ribbon = Gwaith celf gorffenedig · ymylon y rhuban
size-frame = Gan gynnwys y ffrâm
size-grid-longest = Grid · yr ochr hiraf
size-artwork-longest = Gwaith celf · yr ochr hiraf
size-unreachable = Nid yw’r gwaith celf yn ffitio. Cynyddwch y hyd neu leihau’r ymyl.
proof-last-valid = Rhagolwg blaenorol. Cywirwch y meysydd a amlygwyd i wirio’r maint newydd.
proof-invalid = Gwiriwch y gosodiadau a amlygwyd
proof-retained = Mae’r ddogfen yn cadw’r gosodiadau argraffu wrth gau’r ffenestr.
hint-break-touch = Tapiwch ddot colyn i newid y toriad. Llusgwch i beintio.
size-cell = Maint y gell
export-size-value = Hyd
export-size-note = Mae angen uned ar feintiau ffisegol: 89 mm, 3.5 mod.
export-dimensions = { $w } × { $h } { $unit }
export-dpi = Cydraniad (DPI)
export-dpi-error = Rhowch gydraniad rhwng 36 a 1200 DPI.
export-px = { $w } × { $h } px
export-background = Cefndir
bg-style = O'r arddull
bg-transparent = Tryloyw
bg-colour = Lliw
export-view = Golwg
export-embed = Mewnosod y ddogfen (mae'r ffeil yn ailagor yn Knotwork Studio)
export-underlay = Cynnwys yr is-haen (y ddelwedd gyfeirio o dan y cwlwm)
export-underlay-svg-only = Dim ond mewn allforion SVG y gellir cynnwys yr is-haen.
export-filename = Enw'r ffeil
export-copy-svg = Copïo SVG
export-copy-svg-text = Copïo cod SVG
export-copy-png = Copïo PNG
export-do = Allforio
export-cancel = Canslo
export-open-print = Agor Argraffu…
export-busy = Wrthi'n allforio…
art-out = Rhagor o allbynnau
art-out-do = Cadw'r allbwn hwn
art-out-psd = PSD haenog (Procreate, Photoshop)
art-out-layers-zip = PNGs yr haenau (zip)
art-out-wall = Rhagolwg: wal wedi'i phaentio
art-out-stitched = Rhagolwg: pwyth croes
art-out-engraved-wood = Rhagolwg: pren wedi'i gerfio
art-out-engraved-metal = Rhagolwg: metel wedi'i ysgythru
art-out-gif = Animeiddiad: GIF (croesiad wrth groesiad)
art-out-apng = Animeiddiad: APNG (llinyn wrth linyn)
art-out-thermal-300 = Stensil thermol, 300 dpi (wedi'i adlewyrchu)
art-out-thermal-203 = Stensil thermol, 203 dpi (wedi'i adlewyrchu)
export-saved = Cadwyd i { $name }
export-downloaded = Lawrlwythwyd { $name }
export-copied = Copïwyd i'r clipfwrdd
export-failed = Methodd yr allforio: { $msg }
export-preview = Rhagolwg

## Print dialog

print-sheet = Taflen
sheet-design = Dyluniad
sheet-transfer = Taflen drosglwyddo
sheet-dot-grid = Grid dotiau
print-paper = Papur
paper-a5 = A5
paper-a4 = A4
paper-a3 = A3
paper-letter = Letter
paper-legal = Legal
paper-tabloid = Tabloid
paper-custom = Personol
print-custom-size = Maint personol
print-custom-w = Lled y papur
print-custom-h = Uchder y papur
print-transfer-preset = Rhagosodiad taflen drosglwyddo
    .tooltip = Ymylon rhuban ar 0.35 mm gyda thiciau stop-torri, i'w dargopïo neu i'w trosglwyddo â haearn
print-dot-grid-note = Dotiau cynradd ar gorneli'r celloedd, dotiau eilaidd yng nghanol y celloedd, a bar 10 mm i wirio'r argraffiad.
print-unsupported = nid yw argraffu ar gael yma; defnyddiwch Lawrlwytho PDF
print-orientation = Cyfeiriadedd
orientation-portrait = Portread
orientation-landscape = Tirlun
print-margin = Ymyl
print-mm-min = Rhowch hyd o { $min } mm o leiaf.
print-invalid-fields = Cywirwch y meysydd Argraffu sydd wedi'u hamlygu cyn parhau.
print-scale = Graddfa
print-scale-locked = 100 % (maint go iawn)
print-scale-note = Nid yw Knotwork Studio byth yn ailraddio argraffiad; dewiswch faint papur neu deilio yn lle hynny.
print-tiling = Teilio ar draws tudalennau
print-overlap = Gorgyffwrdd
print-crop-marks = Marciau tocio
print-registration = Marciau cofrestru
print-scale-bar = Bar graddfa ({ $length } mm)
print-mirror = Drych (trosglwyddo â haearn)
print-view = Golwg
print-construction = Llinellau llunio
construction-grey-15 = Llwyd K 15 %
construction-grey-25 = Llwyd K 25 %
construction-npb = Glas anffotograffig
print-transfer-lines = Llinellau
transfer-edges = Ymylon yn unig
transfer-centreline = Llinell ganol yn unig
transfer-both = Ymylon a llinell ganol
print-line-weight = Trwch y llinell
print-ticks = Ticiau stop-torri
print-caption = Capsiwn y cyfrifon
print-pitch = Bylchiad y dotiau
print-grid-size = Grid { $cols } × { $rows } cell
print-pages =
    { $n ->
        [zero] { $n } tudalen
        [one] { $n } dudalen
        [two] { $n } dudalen
        [few] { $n } tudalen
        [many] { $n } thudalen
       *[other] { $n } tudalen
    }
print-tiles = { $cols } × { $rows } tudalen
print-page-map = a map o'r tudalennau
print-page-map-heading = Map o'r tudalennau
print-fits = Yn ffitio ar un dudalen
print-drawn = Dyluniad { $w } × { $h } { $unit }
print-at-100 = Argraffwch ar 100 % / Maint go iawn — peidiwch â “ffitio i'r dudalen”. Rhaid i'r bar ar y dudalen fesur { $length } mm.
    .pdf = Argraffwch ar 100 % / Maint go iawn - peidiwch a ffitio i'r dudalen
print-do = Argraffu
print-download = Lawrlwytho PDF
print-busy = Wrthi'n adeiladu'r PDF…
print-sent = Anfonwyd i'r ffenestr argraffu.
print-opened-viewer = Agorodd y PDF mewn gwyliwr; argraffwch ef oddi yno ar 100 %.
print-inline-note = Mae'r porwr hwn yn agor y PDF mewn tab newydd; argraffwch oddi yno ar 100 %.
print-issues = Problemau
print-no-issues = ✓ Dim problemau
print-summary-errors = ● { $errors ->
        [zero] { $errors } gwall
        [one] { $errors } gwall
        [two] { $errors } wall
        [few] { $errors } gwall
        [many] { $errors } gwall
       *[other] { $errors } gwall
    } · { $warnings ->
        [zero] { $warnings } rhybudd
        [one] { $warnings } rhybudd
        [two] { $warnings } rybudd
        [few] { $warnings } rhybudd
        [many] { $warnings } rhybudd
       *[other] { $warnings } rhybudd
    }
print-failed = Methu adeiladu'r PDF: { $msg }
print-preview = Y dudalen gyntaf
fab-c05-page-fit = Nid yw'r dyluniad ({ $w } × { $h }) yn ffitio'r dudalen ({ $avail_w } × { $avail_h }).
fab-c05-paper-too-small = Mae'r papur yn rhy fach i deils gyda'r gorgyffwrdd hwn.
fab-c05-too-many-pages = Byddai hyn yn argraffu mwy na 1000 o dudalennau.
fab-c05-many-pages = Mae hyn yn argraffu dros 100 o dudalennau; byddai papur mwy yn well.
fab-s12-validity = Mae'r cwlwm yn { $validity }; mae'n argraffu fel y'i lluniadwyd.
fab-t01-fill = { $count } o lwybrau wedi'u llenwi ar daflen drosglwyddo.
fab-t01-line-weight = Nid yw trwch llinell yn 0.25, 0.35 na 0.5 mm.
fab-fix-enable-tiling = Galluogi teilio
fab-fix-choose-paper = Dewis papur mwy ({ $paper })
fab-fix-rotate-to-fit = Cylchdroi
fab-note-mirrored = Wedi'i adlewyrchu ar gyfer trosglwyddo â haearn.
fab-note-tiled = Wedi'i deilio ar draws tudalennau gyda gorgyffwrdd.
fab-note-forced = Allforiwyd er gwaethaf gwallau.
fab-c05-thermal-width = Mae'r dyluniad yn { $w } ar draws y porthiant; lled argraffadwy { $media } yw { $avail_w }.
fab-t01-thermal-thin = Efallai na fydd llinellau o { $line } yn trosglwyddo o bapur thermol ar { $dpi } dpi (o leiaf { $min }).
fab-note-thermal-rotated = Wedi'i droi 90° i redeg ar hyd y porthiant.
fab-note-thermal-split = Wedi'i rannu'n ddarnau sy'n gorgyffwrdd; aliniwch y ticiau cofrestru.
fab-note-thermal-dpi = Argraffwch ar 100 % ar yr argraffydd thermol ar gydraniad y PNG.
worksheet-grid-too-large = Nid yw'r grid yn ffitio ar y bylchiad hwn: { $max_cols } × { $max_rows } cell ar y mwyaf.
dotgrid-name = Enw
dotgrid-date = Dyddiad
dotgrid-check-bar = 10 mm - mesurwch i wirio bod yr argraffiad yn wir faint
label-scale-bar = {"{"}n{"}"} mm
