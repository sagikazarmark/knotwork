# DRAFT — machine-assisted, awaiting native review
# Ffenestr Allforio (gwneuthuriad), negeseuon adroddiad fab-*, dewiniaid, canllawiau a mesur.

## Purposes
purpose-transfer = Taflen drosglwyddo
purpose-cut-stencil = Stensil wedi'i dorri
purpose-laser = Laser
purpose-plotter = Plotydd
purpose-cnc = CNC
purpose-solid = Solet (3D)
purpose-chart = Siart (tecstilau)
export-purpose-later = { $purpose } (yn nes ymlaen)

## Profile, Material, Tool
export-profile = Proffil
export-material = Deunydd
export-tool = Offeryn
export-tool-none = Dim offeryn
export-gate-never-laser = byth â laser (PVC)
export-gate-laser-only = laser yn unig
export-gate-thickness = { $t } mm o drwch, mae'r torrwr yn cymryd { $max } mm
confidence-verified = Wedi'i ddilysu
confidence-supported = Wedi'i ategu
confidence-convention = Confensiwn
confidence-unverified = Heb ei ddilysu
export-tested-by = profwyd gan { $who } ar { $date }
export-untested = heb ei brofi gennych chi
export-min-bridge = pont leiaf { $mm }
format-dxf = DXF

## Cut stencil settings
export-frame-margin = Ymyl y ffrâm
export-frame-margin-note = O leiaf 10 mm; 15 mm yw'r rhagosodiad.
export-tracing-tool = Dargopïwyd gyda
tracing-pencil05 = Pensil 0.5 mm
tracing-pencil07 = Pensil 0.7 mm
tracing-fineliner04 = Beiro fain 0.4 mm
tracing-paint = Brwsh, rholer neu chwistrell
export-pencil-offset = Gwrthbwyso pensil
export-calibrate = Graddnodi…
export-tear-test = Prawf rhwygo…
export-registration = Cofrestru
registration-crosshair = Slotiau croesflew
registration-tick = Tyllau tic pensil
registration-none = Dim
export-registration-pair = Marciau heb ailadrodd
export-repeat = Hyd yr ailadrodd
export-flip-set = Troi'r set
export-two-layer = Set dwy haen (drosodd a thano)
export-mat-tiling = Rhannu ar draws y mat
export-stencil-edits =
    { $n ->
        [zero] { $n } golygiad stensil o atgyweiriadau
        [one] { $n } golygiad stensil o atgyweiriad
        [two] { $n } olygiad stensil o atgyweiriadau
        [few] { $n } golygiad stensil o atgyweiriadau
        [many] { $n } golygiad stensil o atgyweiriadau
       *[other] { $n } golygiad stensil o atgyweiriadau
    }
export-stencil-edits-clear = Dadwneud y golygiadau

## Laser and plotter settings
export-kerf-mode = Lled rhych
kerf-profile-default = Rhagosodiad y proffil ({ $mode })
kerf-baked = Wedi'i bobi i'r geometreg
kerf-cam = Wedi'i adael i feddalwedd y torrwr
kerf-none = Dim
export-kerf = Lled y rhych
export-kerf-effective = Ar waith: { $mode }, { $mm }
export-layers = Haenau
export-score = Rhychu
score-centrelines = Llinellau canol
score-edges = Ymylon rhuban
score-none = Dim
export-score-under-gaps = Torri'r rhychu wrth y croesiadau dan
export-engrave-regions = Ysgythru ardaloedd
export-engrave-parity = Pa ardaloedd
parity-both = Pob un
parity-a = Bwrdd gwyddbwyll A
parity-b = Bwrdd gwyddbwyll B
export-engrave-ribbons = Ysgythru rhubanau
export-laser-stencil = Stensil wedi'i dorri drwyddo (gwirio'r ffrâm a'r ynysoedd)
export-plotter-mode = Sut mae'r plotydd yn gweithio
plotter-cut = Cyllell (amlinellau rhuban)
plotter-draw = Pin (llinellau canol)
export-order = Trefn y llwybrau
order-strand = Fesul llinyn
order-layer = Fel y'i lluniadwyd
order-inner-first = Y tu mewn yn gyntaf
export-under-gap = Bwlch dan
export-under-gap-none = dim
export-pen-width = Lled y pin

## Preview and validation
export-preview-stencil = Rhagolwg — golwg Rhagolwg stensil
export-preview-layers = Rhagolwg — haenau torri, rhychu ac ysgythru
size-width-conflict = Mae rhuban { $width } mm yn rhy llydan i gell { $cell } mm. Cynyddwch faint yr allbwn neu lleihewch y lled yn Arddull.
hint-break-grid = Cliciwch ar ddot i droi’r gwead neu defnyddiwch y saethau ac Enter.
style-preset-manage = Rheoli rhagosodiadau ac ailosod yr arddull
proof-previous = Rhagolwg blaenorol. Nid yw’r gosodiadau hyn wedi pasio’r gwiriadau eto.
proof-failed = Nid yw’r allbwn ar gael. Gwiriwch y maint a’r geometreg.
proof-reset-size = Adfer maint y dyluniad
proof-try-scale = Rhagolwg allbwn · Graddfa × { $factor }
proof-try-gap = Rhagolwg dogfen · Pob bwlch i { $gap }
proof-occurrences = Lleoliadau: { $n }
proof-narrow-bridges = Pontydd rhy gul: { $n }
proof-all-locations = Dangos pob lleoliad
proof-hide-locations = Cuddio lleoliadau
proof-locate = Lleoli
proof-return = Dychwelyd at y broblem
proof-job-only = Dim ond maint yr allbwn sy’n newid. Mae’r dyluniad yn cadw ei ddimensiynau.
proof-edit-style = Bydd pob bwlch yn y ddogfen yn newid, gan gynnwys allbynnau eraill. Gwiriwch y rhagolwg cyn cymhwyso.
proof-apply-output = Cymhwyso maint yr allbwn
proof-apply-style = Golygu’r ddogfen
proof-style-changed = Newidiwyd arddull y ddogfen.
proof-no-improvement = Ni fyddai nifer y gwallau’n gostwng. Rhowch gynnig ar faint neu ddeunydd arall.
proof-trial-failed = Dim rhagolwg defnyddiadwy. Rhowch gynnig ar faint mwy neu ddeunydd arall.
export-paths =
    { $n ->
        [zero] { $n } llwybr
        [one] { $n } llwybr
        [two] { $n } lwybr
        [few] { $n } llwybr
        [many] { $n } llwybr
       *[other] { $n } llwybr
    }
export-islands =
    { $n ->
        [zero] { $n } ynys
        [one] { $n } ynys
        [two] { $n } ynys
        [few] { $n } ynys
        [many] { $n } ynys
       *[other] { $n } ynys
    }
proof-try-margin = Rhagolwg gydag ymyl ffrâm o { $margin }
proof-apply-margin = Gosod ymyl y ffrâm
proof-margin-frame = Mae ochr hiraf y ffrâm yn aros yr un hyd. Mae maint y gwaith celf yn newid i ffitio y tu mewn i’r ffrâm.
proof-margin-art = Mae’r gwaith celf yn aros yr un maint. Mae ymyl allanol y ffrâm yn symud.
proof-fab-boundary = Mae maint y gwaith celf gorffenedig yn seiliedig ar y llwybrau at y diben hwn, heb y ffrâm. Gall llwybrau torri ac offer ymestyn y tu hwnt i ymylon y rhuban yn Dadansoddiad.
export-narrowest-bridge = y bont gulaf { $mm }
export-validation = Dilysu
export-validating-layout = Wrthi'n gosod allan…
export-validating-checks = Wrthi'n gwirio…
export-validating-preview = Wrthi'n lluniadu'r rhagolwg…
export-no-knot = Ni ellir gwehyddu'r dyluniad.
export-errors = Gwallau
export-warnings = Rhybuddion
export-notes = Nodiadau
export-show-location = Dangos ble mae hyn
export-measured = mesurwyd { $measured }
export-measured-limit = { $measured }, terfyn { $limit }
export-loc-point = yn { $x } × { $y } mm
export-loc-island = Ynys { $id } yn { $x } × { $y } mm
export-loc-bridge = Pont wrth groesiad { $id } ({ $x } × { $y } mm)
export-loc-crossing = Croesiad { $id }
export-loc-strand = Llinyn { $id }
export-loc-path = { $layer } llwybr { $id }
export-loc-layer = haen { $layer }
export-loc-page = tudalen { $page }
export-blocked = { $errors ->
        [zero] Mae { $errors } gwall yn atal yr allforio.
        [one] Mae { $errors } gwall yn atal yr allforio.
        [two] Mae { $errors } wall yn atal yr allforio.
        [few] Mae { $errors } gwall yn atal yr allforio.
        [many] Mae { $errors } gwall yn atal yr allforio.
       *[other] Mae { $errors } gwall yn atal yr allforio.
    }
export-force = Gorfodi
export-force-title = Allforio er gwaethaf y gwallau hyn?
export-force-note = Mae'r ffeil yn cofnodi iddi gael ei gorfodi. Gall y torrwr gynhyrchu darnau sy'n syrthio allan neu'n rhwygo.
export-force-confirm = Caniatáu allforio gyda'r gwallau hyn
export-do-forced = Allforio beth bynnag
export-saved-forced = Allforiwyd er gwaethaf gwallau: { $name }
history-apply-fix = Atgyweiriad: { $fix }

## Words used in report messages
fab-word-window = ffenestr
fab-word-gap = Bwlch
fab-word-cut = Torri
fab-word-score = Rhychu
fab-word-engrave = Ysgythru
fab-word-registration = Cofrestru

## knotwork-fab report messages
fab-c01-island = Byddai darn o { $area } yn syrthio allan (ynys).
fab-c01-not-computed = Ni chyfrifwyd ynysoedd ar gyfer y gosodiad hwn.
fab-c02-bridge = Mae pont { $width } yn gulach na { $required }.
fab-bridge-below = Cyn talgrynnu, mae lled y bont fymryn yn is na’r isafswm o { $required }.
fab-feature-below = Cyn talgrynnu, mae mesuriad «{ $feature }» fymryn yn is na’r isafswm o { $min }.
fab-c02-not-measured = Ni fesurwyd pontydd ar gyfer y gosodiad hwn.
fab-c03-feature = Mae'r { $feature } yn { $width }, o dan yr isafswm { $min }.
fab-c04-small-part = Mae darn rhydd yn llai na { $min }.
fab-c05-bed-fit = Nid yw'r dyluniad ({ $w } × { $h }) yn ffitio { $bed } ({ $bed_w } × { $bed_h }).
fab-c05-job-size = Mae'r swydd ({ $w } × { $h }) yn fwy na { $bed } ({ $bed_w } × { $bed_h }).
fab-c06-open =
    { $count ->
        [zero] Mae { $count } llwybr torri yn agored.
        [one] Mae { $count } llwybr torri yn agored.
        [two] Mae { $count } lwybr torri yn agored.
        [few] Mae { $count } llwybr torri yn agored.
        [many] Mae { $count } llwybr torri yn agored.
       *[other] Mae { $count } llwybr torri yn agored.
    }
fab-c07-duplicate = Mae dau segment torri'n gorwedd ar ben ei gilydd (toriad dwbl).
fab-c08-forbidden = Mae'r ffeil yn cynnwys elfen y mae'r proffil hwn yn ei gwrthod ({ $construct }).
fab-c08-stroke-as-geometry = Byddai strociau'n cael eu torri fel amlinellau ({ $construct }).
fab-c09-paths = Mae { $count } o lwybrau'n mynd dros gyllideb y proffil hwn o { $max }.
fab-c09-nodes = Mae { $count } o nodau'n mynd dros gyllideb y proffil hwn o { $max }.
fab-c10-empty = Does dim i'w dorri.
fab-c10-format-not-accepted = Nid yw'r proffil hwn yn derbyn ffeiliau { $format }.
fab-c10-implausible-size = Mae maint o { $size } yn edrych yn annhebygol; gwiriwch yr unedau.
fab-c10-unit-decl = Ni all y ffeil { $format } ddatgan ei hunedau ar gyfer y proffil hwn.
fab-c11-colour-clash = Mae dwy haen yn rhannu lliw'r haen { $layer }.
fab-c11-layer-missing = Nid oes gan y proffil baent ar gyfer yr haen { $layer }.
fab-c12-negative = Mae'r gwrthbwyso pensil yn negatif.
fab-c12-offset-refused = Byddai gwrthbwyso pensil o { $offset } yn cau ffenestr; mae { $max } ar y mwyaf yn gweithio.
fab-c12-offset-too-large = Mae gwrthbwyso pensil o { $offset } yn fwy na hanner y bwlch lleiaf ({ $gap }).
fab-c12-offset-with-paint = Mae gwrthbwyso pensil o { $offset } wedi'i osod ar gyfer paent; nid oes angen un ar baent.
fab-s03-bridge-length = Mae pont { $length } o hyd yn hirach na { $max }.
fab-s05-small-piece =
    { $count ->
        [zero] Mae { $count } darn gwastraff yn llai na { $min } (llafn cyllell).
        [one] Mae { $count } darn gwastraff yn llai na { $min } (llafn cyllell).
        [two] Mae { $count } ddarn gwastraff yn llai na { $min } (llafn cyllell).
        [few] Mae { $count } darn gwastraff yn llai na { $min } (llafn cyllell).
        [many] Mae { $count } darn gwastraff yn llai na { $min } (llafn cyllell).
       *[other] Mae { $count } darn gwastraff yn llai na { $min } (llafn cyllell).
    }
fab-s06-never-laser = Rhaid peidio byth â thorri { $material } â laser ({ $profile }).
fab-s06-laser-only = Laser yn unig sy'n torri { $material }, nid { $profile }.
fab-s06-thickness = Mae { $material } yn fwy trwchus nag y gall { $profile } ei dorri.
fab-s06-clearance = Mae { $material } yn fwy trwchus na bwlch rholer { $profile }.
fab-s06-blade-exposure = Mae { $material } yn fwy trwchus na llafn agored { $profile }.
fab-s06-width = Mae'r stensil yn lletach nag y mae { $profile } yn ei gymryd ar gyfer { $material }.
fab-s06-untested-material = Nid yw { $material } wedi cael prawf rhwygo eto.
fab-s07-no-frame = Nid oes ffrâm gan y stensil.
fab-s07-margin = Mae ymyl y ffrâm o dan 10 mm.
fab-s07-margin-setting = Mae gosodiad ymyl y ffrâm o dan 10 mm.
fab-s07-marks =
    { $count ->
        [zero] Nid yw { $count } marc cofrestru y tu mewn i ymyl y ffrâm.
        [one] Nid yw { $count } marc cofrestru y tu mewn i ymyl y ffrâm.
        [two] Nid yw { $count } farc cofrestru y tu mewn i ymyl y ffrâm.
        [few] Nid yw { $count } marc cofrestru y tu mewn i ymyl y ffrâm.
        [many] Nid yw { $count } marc cofrestru y tu mewn i ymyl y ffrâm.
       *[other] Nid yw { $count } marc cofrestru y tu mewn i ymyl y ffrâm.
    }
fab-s09-scale-to-legal = Mae chwyddo'r dyluniad × { $s } yn gwneud pob pont a nodwedd yn ddilys.
fab-n01-depth = Mae did-V { $bit }° yn torri { $depth } o ddyfnder ar gyfer rhuban { $width }.
fab-n01-depth-stock = Mae dyfnder torri { $depth } yn gadael llai nag 1 mm o'r stoc { $stock }.
fab-n01-inlay = Mewnosodiad: poced { $pocket } o ddyfnder, dyfnder cychwyn y plwg { $start }, bwlch glud { $gap } (rhuban y plwg { $plug_width }); gosodwch y rhain yn llwybr offer mewnosod V-cerfio.
fab-n01-pocket-stock = Mae'r boced fewnosod { $depth } o ddyfnder yn gadael llai nag 1 mm o'r stoc { $stock }.
fab-n01-layers = Methu adeiladu'r haenau CNC: { $error }
fab-k01-width = Mae lled rhuban { $width } yn gulach nag y mae { $tool } yn gweithio ({ $min }).
fab-k01-gap = Mae'r bwlch { $gap } yn gulach nag sydd ei angen ar { $tool } ({ $min }).
fab-k01-radius = Mae cromlin fewnol o radiws { $radius } yn dynnach nag y mae { $tool } yn ei dilyn ({ $min }).
fab-c13-build = Methu adeiladu'r solet: { $error }
fab-c13-manifold = Nid yw'r rhwyll yn solet caeedig: ymylon agored { $edges }, wedi'u troi { $inconsistent }, fertigau wedi'u pinsio { $vertices }, trionglau dirywiedig { $degenerate }.
fab-c13-shells = Mae'r solet yn syrthio'n ddarnau: { $shells }.
fab-c13-ring-id = Nid y diamedr mewnol yw { $id } maint y fodrwy.
fab-c13-ring-stretch = Mae'r dyluniad wedi'i ymestyn { $pct } % i fynd o amgylch y fodrwy ({ $design } ar gyfer { $circumference }); rhowch ei faint gyda'r fodrwy.
fab-c13-seam = Nid yw'r ffynhonnell wedi'i lapio: mae ei ffiniau'n cwrdd wrth wythïen y fodrwy.
fab-c13-wall = Mae'r trawstoriad yn deneuach na wal leiaf y deunydd ({ $min }).
fab-c13-wire = Mae'r llinyn yn deneuach na gwifren leiaf y deunydd ({ $min }).
fab-c13-mesh = Trionglau: { $triangles }, { $volume }, trawstoriad { $section } { $width } × { $thickness }, uchder y gwehyddiad { $weave_height }.
fab-c13-weight = Tua { $grams } yn y deunydd hwn.
fab-c13-overhang = Mae { $pct } % o'r arwyneb yn bargodi mwy na 45° fel y'i gosodwyd; mae angen cynhalwyr.
fab-c03-clearance = Mae agoriad rhwng llinynnau'n gulach na chliriad y deunydd ({ $min }).
fab-c03-detail = Mae uchder y gwehyddiad o dan fanylyn lleiaf y deunydd ({ $min }).
fab-m01-triangles = Mae gan y rhwyll fwy na { $max } o drionglau.

## Fixes
fab-fix-scale-to-legal = Graddio × { $s } i { $w } × { $h }
fab-fix-widen-gap = Lledu'r bwlch i { $gap }
fab-fix-widen-gap-all = Lledu pob bwlch i { $gap }
fab-fix-add-bridge = Ychwanegu pont ({ $width })
fab-fix-merge-island = Torri'r ynys i ffwrdd
fab-fix-simplify = Symleiddio i { $tol }
fab-fix-split-pages = Rhannu ar draws y mat
fab-fix-auto-close = Cau llwybrau o fewn { $tol }
fab-fix-remove-construct = Ei dynnu
fab-fix-remove-duplicate = Tynnu'r toriad dwbl
fab-fix-switch-profile = Defnyddio { $profile }
fab-fix-switch-material = Defnyddio { $material }
fab-fix-set-pencil-offset = Gosod y gwrthbwyso pensil i { $offset }
fab-fix-set-frame-margin = Gosod ymyl y ffrâm i { $margin }
fab-fix-reduce-depth = Defnyddio did-V { $bit }°
fab-fix-thicken-strand = Gwneud y llinyn yn { $to }
fab-fix-island-gone = Nid yw'r ynys honno yno mwyach; yn dilysu eto.
fab-fix-needs-caller = Mae'r atgyweiriad hwn angen dewis gennych chi (proffil, deunydd neu leoliad).
fab-fix-not-applicable = Nid yw'r atgyweiriad hwn yn berthnasol yma.

## Export notes
fab-note-72dpi = Dim ond ar 72 dpi y mae Silhouette Studio yn cadw'r maint; gwiriwch y maint ar ôl mewnforio.
fab-note-bureau-test-cut = Mae canolfannau torri'n codi tâl am doriadau a fethodd; archebwch brawf bach yn gyntaf.
fab-note-dxf-size = Mae Silhouette Studio yn anwybyddu unedau DXF; gwiriwch fod 1 uned = 1 mm ar ôl mewnforio.
fab-note-easel-dxf = Mae Easel angen llwybrau DXF wedi'u huno; maen nhw wedi'u huno.
fab-note-glowforge-score = Mae Glowforge yn torri pob strôc; gosodwch yr haen las i Score.
fab-note-missing-glyph = Nid yw'r glyff sŵomorff { $glyph } wedi'i osod; lluniadir ei bennau fel pwyntiau.
fab-note-kerf-baked = Mae lled y rhych wedi'i bobi i'r amlinellau.
fab-note-kerf-cam = Gosodwch wrthbwyso'r rhych i { $kerf } ym meddalwedd y torrwr.
fab-note-knife-tape = Tapiwch y pedair ochr i'r mat; 11 modfedd o led ar y mwyaf.
fab-note-mat-tiled =
    { $sections ->
        [zero] { $sections } rhan o'r mat, wedi'u halinio gan y marciau cofrestru.
        [one] { $sections } rhan o'r mat, wedi'i halinio gan y marciau cofrestru.
        [two] { $sections } ran o'r mat, wedi'u halinio gan y marciau cofrestru.
        [few] { $sections } rhan o'r mat, wedi'u halinio gan y marciau cofrestru.
        [many] { $sections } rhan o'r mat, wedi'u halinio gan y marciau cofrestru.
       *[other] { $sections } rhan o'r mat, wedi'u halinio gan y marciau cofrestru.
    }
fab-note-one-sheet = Torrwch un ddalen o ffilm ar y tro.
fab-note-tabs = Nid yw Knotwork Studio yn ychwanegu tabiau dal; y pontydd sy'n dal y darnau.
fab-note-tool-case-leather = Lleithiwch y lledr cyn ei offeru.
fab-note-tool-oak-gap = Mewn derw, cadwch y bwlch yn 3.5 mm o leiaf.
fab-note-two-layer = Dau stensil: mae'r rhai drosodd a'r rhai dano'n rhannu'r marciau cofrestru.
fab-note-weed-negatives = Chwynnwch y ffenestri a dorrwyd cyn codi'r stensil.
fab-note-xtool-unverified = Mae xTool yn defnyddio palet LightBurn; heb ei brofi ar galedwedd eto.
fab-note-casting-shrink = Mae metel wedi'i gastio'n crebachu tua 3 % ar ôl ei loywi; mae'r tŷ castio'n cadw maint y fodrwy.
fab-note-stl-units = Nid oes unedau gan STL: milimetrau yw'r rhifau.
fab-note-obj-units = Nid oes unedau gan OBJ: milimetrau yw'r rhifau (mewnforiwch ar raddfa 1 i olygfa filimetr).
fab-note-document-embedded = Mae'r ddogfen Knotwork y tu mewn i'r 3MF.
fab-note-inlay = Mae'r plwg (INLAY_M) wedi'i adlewyrchu ac yn gorwedd i'r dde o'r boced (INLAY_F).
fab-note-heightmap = Gwyn yw top pasiad drosodd, du yw'r cefndir; mae'r raddfa yn nhestun y PNG "knot:heightmap".

## Material notes
fab-material-note-pet-100 = Y hawsaf i'w dorri, y lleiaf gwydn; yn ddigon ysgafn i godi yn y gwynt.
fab-material-note-pet-190 = Rhagosodiad y plotydd; ychydig yn llai gwydn na 10 mil.
fab-material-note-pet-250 = Y ffilm a ddefnyddir fwyaf dan do; mae manylion mân yn iawn.
fab-material-note-pet-360 = Rholeri ar arwynebau gwastad yn unig; nid ar gyfer gwaith addurnol mân.
fab-material-note-petg-laser = Stoc laser canolfan dorri; mae angen ffrâm.
fab-material-note-pp-sheet = Dim data gan y gwerthwr; cofnodwch brawf rhwygo cyn dibynnu arno.
fab-material-note-ldpe = Stensiliau llythrennau wedi'u torri â laser; ar gyfer chwistrellu.
fab-material-note-lldpe = Stoc gwn chwistrellu; ni argymhellir rholeri na brwshys.
fab-material-note-board = Laser yn unig; gadewch 1 mm o le i anadlu.
fab-material-note-vinyl = Defnydd untro; byth â laser (PVC).
fab-material-note-card-diode = Cerdyn ar gyfer laser deuod.
fab-material-note-cast-shrink = Mae metel wedi'i gastio'n crebachu tua 3 % ar ôl ei loywi.

## Calibration wizards
cal-pencil-title = Graddnodi'r gwrthbwyso pensil
cal-tear-title = Cofnodi prawf rhwygo
cal-base = Wrthi'n graddnodi { $material }; cedwir y canlyniad fel eich deunydd eich hun.
cal-pencil-step1 = Torrwch y sgwâr prawf 20 mm.
cal-download-square = Lawrlwytho'r sgwâr prawf (SVG)
cal-pencil-step2 = Dargopïwch y ffenestr dair gwaith gyda'ch pensil.
cal-pencil-step3 = Mesurwch ymyl allanol y graffit a rhowch y darlleniadau mewn mm.
cal-readings = Darlleniadau (mm)
cal-pencil-result = Gwrthbwyso pensil { $mm } mm
cal-err-too-few = Rhowch o leiaf dri darlleniad.
cal-err-unreadable = Nid yw darlleniad yn rhif.
cal-err-spread = Mae'r darlleniadau'n amrywio o fwy na 0.2 mm; mesurwch eto.
cal-err-no-survivor = Ni oroesodd yr un bont; rhowch gynnig ar ddeunydd mwy trwchus.
cal-tear-help = Torrwch y cwpon, yna dargopïwch 20 gwaith, rholiwch 20 gwaith a sychwch 5 gwaith. Dad-diciwch bob pont a rwygodd.
cal-tear-width = Lled y bont
cal-tear-cell = Goroesodd pont { $w } mm × { $l } mm
cal-tear-result = Pont leiaf { $min }, pont hiraf { $len }
cal-who = Profwyd gan
cal-tool = Offeryn
cal-save = Cadw i'm deunyddiau
cal-saved = Cadwyd { $material }
cal-save-failed = Methu cadw'r gosodiadau gweithgynhyrchu: { $msg }
cal-download-preset = Lawrlwytho ffeil y deunydd

## Fit wizards
fit-field-open = Ffitio i faes…
fit-length-open = Ffitio i hyd…
fit-field-title = Ffitio i faes
fit-length-title = Ffitio i hyd
fit-field-width = Lled y maes
fit-field-height = Uchder y maes
fit-margin = Ymyl
fit-keep-cell = Cadw maint y gell
fit-field-row = { $cols } × { $rows } cell o { $cell }: { $w } × { $h } mm, llacrwydd { $slack }
fit-length-strip = { $border }: graddir y llwybr i'r hyd defnyddiadwy ar faint cell yr arddull a phennir nifer yr ailadroddiadau.
fit-length-target = Hyd
fit-length-excluded = Wedi'i eithrio (bwcl, tyllau)
fit-length-stretch = Ymestyn (%)
fit-length-row = Ailadroddiadau { $repeats } ({ $cells } cell) o { $cell }, ymestyn { $stretch } %: { $length }
fit-length-spacer = a bylchwr o { $mm }
fit-intent = Gall newid maint y grid newid y gwead a dileu toriadau y tu allan iddo. I newid y maint yn unig, defnyddiwch Argraffu neu Allforio.
fit-positive = Rhaid i’r maes { $field } fod yn fwy na 0 mm.
fit-nonnegative = Rhaid i’r maes { $field } fod yn 0 mm neu fwy.
fit-invalid-stretch = Rhowch ganran ymestyn fel rhif.
fit-current = Cyfredol
fit-proposed = Arfaethedig
fit-breaks = Toriadau: { $n }
fit-cell = Cell: { $cell }
fit-slack = Lle ar ôl: { $slack }
fit-show-all = Dangos pob maint ({ $count })
fit-none = Nid oes dim yn ffitio; rhowch gynnig ar faes mwy neu ymyl llai.
fit-apply = Gweithredu
history-fit-field = Ffitio i faes: { $cols } × { $rows }
history-fit-length = Ffitio i hyd: ailadroddiadau { $repeats }

## Tool-aware warnings (Style panel)
tool-ok = Mae'r dyluniad yn addas i'r offeryn hwn.

## Guides, dimensions and measure
tool-measure = Mesur
    .tooltip = Llusgwch i fesur pellter ac ongl mewn mm
guides-title = Canllawiau
guides-dimensions = Dimensiynau
guides-snap = Snapio at golynnau a dotiau
guides-help = Llusgwch ganllaw allan o bren mesur; llusgwch ef yn ôl i'r pren mesur neu cliciwch ddwywaith arno i'w dynnu.
guide-x = Canllaw fertigol yn { $pos }
guide-y = Canllaw llorweddol yn { $pos }
guide-tooltip = Canllaw yn { $pos }: llusgwch i'w symud, cliciwch ddwywaith i'w dynnu
guide-remove = Tynnu'r canllaw
guide-axis = Cyfeiriad y canllaw
guide-axis-x = Fertigol
guide-axis-y = Llorweddol
guide-position = Safle'r canllaw (mm)
guide-add = Ychwanegu canllaw
guides-clear = Clirio'r canllawiau
snap-primary-dot = dot cynradd
snap-secondary-dot = dot eilaidd
snap-pivot = colyn
measure-label = { $length } · { $angle }°
measure-readout = Mesurwyd: { $m }
measure-clear = Clirio
a11y-guide-added = Ychwanegwyd canllaw yn { $pos }
a11y-guide-removed = Tynnwyd y canllaw
