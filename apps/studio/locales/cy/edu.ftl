# DRAFT — machine-assisted, awaiting native review
# Pecynnau patrymau, rhedwr gwersi, ymarferion, porwr y corpws a thaflenni gwaith. Daw
# cynnwys y pecynnau (teitlau, cyfarwyddiadau, cwestiynau, awgrymiadau) o
# i18n/<iaith>/*.ftl pob pecyn. Mae testun y disgybl yn defnyddio "ti"; mae gweddill y rhyngwyneb yn defnyddio
# "chi".

## Pattern packs

packs-title = Pecynnau patrymau
packs-import = Mewnforio pecyn…
packs-import-note = Dewiswch ffeil .knotpack (neu .zip): ffolder pecyn patrymau wedi'i sipio, gyda pack.json wrth ei wraidd. Mae Knotwork Studio yn ei wirio ac yn dangos beth sydd ynddo cyn gosod dim. Mae'n aros ar y ddyfais hon.
packs-imported = Ychwanegwyd y pecyn patrymau “{ $name }”.
packs-import-failed = Ni ellir defnyddio'r pecyn hwn: { $msg }
packs-remove = Tynnu
packs-bundled = Wedi'i gynnwys
packs-counts =
    { $templates ->
        [zero] { $templates } templed
        [one] { $templates } templed
        [two] { $templates } dempled
        [few] { $templates } thempled
        [many] { $templates } thempled
       *[other] { $templates } templed
    }, { $lessons ->
        [zero] { $lessons } gwers
        [one] { $lessons } wers
        [two] { $lessons } wers
        [few] { $lessons } gwers
        [many] { $lessons } gwers
       *[other] { $lessons } gwers
    }, { $exercises ->
        [zero] { $exercises } ymarfer
        [one] { $exercises } ymarfer
        [two] { $exercises } ymarfer
        [few] { $exercises } ymarfer
        [many] { $exercises } ymarfer
       *[other] { $exercises } ymarfer
    }, { $corpus ->
        [zero] { $corpus } cofnod corpws
        [one] { $corpus } cofnod corpws
        [two] { $corpus } gofnod corpws
        [few] { $corpus } chofnod corpws
        [many] { $corpus } chofnod corpws
       *[other] { $corpus } cofnod corpws
    }
packs-not-kept = Rhy fawr i'w gadw ar ôl i Knotwork Studio gau: mewnforiwch ef eto y tro nesaf.
packs-page-note = Ffeiliau cyffredin yw pecynnau patrymau. Chi sy'n dewis beth i'w fewnforio, a chi sy'n allforio pecyn i'w rannu; nid oes gan Knotwork Studio oriel ar-lein ac nid yw'n anfon dim i unman.
packs-source-imported = Wedi'i fewnforio
packs-no-licence = dim trwydded
packs-presets =
    { $n ->
        [zero] { $n } rhagosodiad
        [one] { $n } rhagosodiad
        [two] { $n } ragosodiad
        [few] { $n } rhagosodiad
        [many] { $n } rhagosodiad
       *[other] { $n } rhagosodiad
    }
packs-shadows =
    { $n ->
        [zero] Yn disodli { $n } eitem a lwythwyd o'i flaen: { $ids }
        [one] Yn disodli un eitem a lwythwyd o'i flaen: { $ids }
        [two] Yn disodli { $n } eitem a lwythwyd o'i flaen: { $ids }
        [few] Yn disodli { $n } eitem a lwythwyd o'i flaen: { $ids }
        [many] Yn disodli { $n } eitem a lwythwyd o'i flaen: { $ids }
       *[other] Yn disodli { $n } eitem a lwythwyd o'i flaen: { $ids }
    }
packs-integrity-verified = Wedi'i selio: mae'r ffeiliau'n gyfan.
packs-integrity-unsealed = Heb ei selio (wedi'i sipio â llaw).
packs-integrity-mismatch = Newidiodd y ffeiliau ar ôl adeiladu'r pecyn.
packs-enabled = Defnyddio'r pecyn hwn
packs-export = Allforio .knotpack…
packs-exported = Allforiwyd y pecyn { $name }.
packs-preview-label = Gwirio'r pecyn
packs-preview-title = Gwirio “{ $name }” cyn ei osod
packs-preview-meta = { $id } { $version } · Trwydded: { $licence }
packs-preview-replaces = Yn disodli'r fersiwn { $version } sydd wedi'i gosod.
packs-preview-ok = Dim problemau.
packs-preview-errors =
    { $n ->
        [zero] { $n } gwall: ni ellir gosod y pecyn hwn.
        [one] Un gwall: ni ellir gosod y pecyn hwn.
        [two] { $n } wall: ni ellir gosod y pecyn hwn.
        [few] { $n } gwall: ni ellir gosod y pecyn hwn.
        [many] { $n } gwall: ni ellir gosod y pecyn hwn.
       *[other] { $n } gwall: ni ellir gosod y pecyn hwn.
    }
packs-preview-warnings =
    { $n ->
        [zero] { $n } rhybudd.
        [one] Un rhybudd.
        [two] { $n } rybudd.
        [few] { $n } rhybudd.
        [many] { $n } rhybudd.
       *[other] { $n } rhybudd.
    }
packs-preview-shadows =
    { $n ->
        [zero] Mae'n disodli { $n } eitem sydd eisoes wedi'u llwytho:
        [one] Mae'n disodli un eitem sydd eisoes wedi'i llwytho:
        [two] Mae'n disodli { $n } eitem sydd eisoes wedi'u llwytho:
        [few] Mae'n disodli { $n } eitem sydd eisoes wedi'u llwytho:
        [many] Mae'n disodli { $n } eitem sydd eisoes wedi'u llwytho:
       *[other] Mae'n disodli { $n } eitem sydd eisoes wedi'u llwytho:
    }
packs-install = Gosod
packs-cancel = Canslo
packs-make-title = Cadw fy ngwaith fel pecyn
packs-make-note = Yn rhoi'r dyluniad agored (gyda'i gapsiwlau) fel templed, ei arddull fel rhagosodiad a'ch deunyddiau wedi'u graddnodi mewn un ffeil .knotpack wedi'i selio, i'w chadw neu ei rhannu.
packs-make-id = Dynodwr y pecyn (gwerthwr.enw)
packs-make-name = Enw
packs-make-licence = Trwydded (SPDX)
packs-make-include = Cynnwys
packs-make-design =
    { $capsules ->
        [zero] Y dyluniad agored fel templed
        [one] Y dyluniad agored fel templed, gyda'i gapsiwl
        [two] Y dyluniad agored fel templed, gyda'i { $capsules } gapsiwl
        [few] Y dyluniad agored fel templed, gyda'i { $capsules } chapsiwl
        [many] Y dyluniad agored fel templed, gyda'i { $capsules } chapsiwl
       *[other] Y dyluniad agored fel templed, gyda'i { $capsules } capsiwl
    }
packs-make-style = Ei arddull fel rhagosodiad
packs-make-materials =
    { $n ->
        [zero] Fy neunyddiau wedi'u graddnodi (dim eto)
        [one] Fy neunydd wedi'i raddnodi
        [two] Fy { $n } ddeunydd wedi'u graddnodi
        [few] Fy { $n } deunydd wedi'u graddnodi
        [many] Fy { $n } deunydd wedi'u graddnodi
       *[other] Fy { $n } deunydd wedi'u graddnodi
    }
packs-make-save = Cadw .knotpack…
packs-make-saved = Cadwyd y pecyn “{ $name }”.
packs-make-failed = Ni ellir gwneud y pecyn: { $msg }
packs-make-bad-id = Rhowch ddynodwr i'r pecyn fel eichenw.clymau: llythrennau bach, digidau, _ a -, wedi'u cysylltu â dotiau; mae knot.* wedi'i gadw.
packs-make-bad-licence = Rhowch y drwydded fel dynodwr SPDX, megis CC0-1.0 neu CC-BY-4.0.
packs-make-empty = Dewiswch rywbeth i'w roi yn y pecyn.

## Learning sections

templates-cat-allen = Clymau elfennol Allen
templates-cat-border = Stribedi
templates-cat-other = Rhagor o dempledi
corpus-date-circa = tua { $year }
corpus-date-range = { $from }–{ $to }

## Lessons

lesson-steps = Camau'r wers
lesson-step-of = Cam { $n } o { $total }
lesson-step-opened = Cam { $n }: { $title }
lesson-leave = Gadael y wers
lesson-locked-size = Mae maint y grid yn sefydlog yn y cam hwn; gallwch osod toriadau.
lesson-locked-breaks = Mae'r grid a'i doriadau'n sefydlog yn y cam hwn.
lesson-predict-first = Rhagfynega yn gyntaf: mae'r cyfrifon yn ymddangos ar ôl Datgelu.
lesson-skip = Hepgor
lesson-reveal = Datgelu
lesson-reveal-disabled = Ateba bob cwestiwn (neu hepgor ef) i ddatgelu
lesson-facts = Beth mae'r cwlwm yn ei ddangos
lesson-next = Y cam nesaf
lesson-finish = Gorffen y wers
lesson-finished = Gwers wedi'i chwblhau. Da iawn!
lesson-design-missing = Nid yw dyluniad y cam hwn, “{ $id }”, mewn unrhyw becyn patrymau sydd wedi'i lwytho.
prediction-correct = Dywedaist { $guess }; yr ateb yw { $answer }. Cywir!
prediction-off-by = Dywedaist { $guess }; yr ateb yw { $answer }.
prediction-skipped = Hepgorwyd; yr ateb yw { $answer }.
prediction-not-computable = Ni ellir cyfrifo'r ateb ar gyfer y dyluniad hwn.
edu-count-hidden = cyfrif wedi'i guddio tan y datgelu
edu-validity-hidden = dilysrwydd wedi'i guddio tan y datgelu
edu-counts-after-reveal = Mae'r llinynnau, y croesiadau a'r dilysrwydd yn ymddangos ar ôl Datgelu
edu-pivot-announce = rhes { $r }, colofn { $c }: { $state ->
        [none] dim toriad
        [horizontal] toriad llorweddol
       *[vertical] toriad fertigol
    }
edu-locked-size = Mae maint y grid yn sefydlog yn y wers hon.
edu-locked-breaks = Mae'r toriadau'n sefydlog yn y wers hon.

## Historical corpus

corpus-citation = Dyfyniad
corpus-licence-note = Delweddau
corpus-reconstruction = Am yr adluniad hwn
corpus-reviewed-by = Gwiriwyd yn erbyn y ffynhonnell gan { $name }.
corpus-region-irish = Gwyddelig
corpus-region-northumbrian = Northumbriaidd
corpus-region-welsh = Cymreig
corpus-region-pictish = Pictaidd
corpus-region-scottish = Albanaidd
corpus-region-other = Arall
corpus-confidence-exact = Union
corpus-confidence-close = Agos
corpus-confidence-schematic = Sgematig
corpus-open-read-only = Agor i'w ddarllen yn unig
corpus-open-copy = Agor fel copi
corpus-opened-read-only = Agorwyd i'w ddarllen yn unig: mae'r grid a'i doriadau wedi'u cloi. Agorwch ef fel copi i'w olygu.
corpus-opened-copy = Agorwyd fel copi y gellir ei olygu.

## Lessons in Learning

lessons-title = Gwersi
lessons-note = Llifoedd gwersi o'r pecynnau patrymau: mae pob cam yn agor dyluniad, yn gofyn i chi ragfynegi, yna'n datgelu. Cedwir y cynnydd ar y ddyfais hon yn unig.
lessons-steps =
    { $n ->
        [zero] { $n } cam
        [one] { $n } cam
        [two] { $n } gam
        [few] { $n } cham
        [many] { $n } cham
       *[other] { $n } cam
    }
lessons-start = Dechrau
lessons-resume = Ailgychwyn ar gam { $n }
lessons-reset = Ailosod y cynnydd

## Pack Templates, exercises and the corpus

templates-repeat =
    { $n ->
        [zero] ailadrodd { $n } cell
        [one] ailadrodd { $n } gell
        [two] ailadrodd { $n } gell
        [few] ailadrodd { $n } cell
        [many] ailadrodd { $n } chell
       *[other] ailadrodd { $n } cell
    }
templates-unverified = heb ei wirio
    .tooltip = Darllenwyd safleoedd y toriadau o ffigurau Allen ac nid ydynt wedi'u gwirio yn erbyn y platiau eto.
templates-allen-note = Wyth cwlwm elfennol J. Romilly Allen (1904) fel stribedi grid gyda'u hailadrodd, yn barod i'w defnyddio fel unedau stribed. Mae angen gwirio'r clymau sydd wedi'u marcio heb eu gwirio yn erbyn platiau Allen o hyd.
exercises-title = Ymarferion
exercises-note = Ymarfer dull y graff: rhagfynegi cyfrif, neu newid y dyluniad nes bod Gwirio'n dweud ei fod yn gywir. Daw awgrymiadau un ar y tro.
exercises-start = Dechrau
exercise-panel = Ymarfer
exercise-leave = Gadael yr ymarfer
exercise-your-strands = Dy ateb: sawl llinyn?
exercise-your-crossings = Dy ateb: sawl croesiad?
exercise-build-note = Golyga'r dyluniad ar y cynfas, yna pwysa Gwirio.
exercise-check = Gwirio
exercise-hint = Awgrym ({ $n } o { $total })
exercise-hints = Awgrymiadau
exercise-reveal = Dangos yr ateb
exercise-correct = Cywir — da iawn!
exercise-not-yet = Ddim eto. Rho gynnig arall arni, neu gofynna am awgrym.
exercise-no-guess = Teipia dy ateb yn gyntaf.
exercise-error = Ni ellir gwirio'r dyluniad hwn: { $msg }
exercise-answer-strands =
    { $n ->
        [zero] Yr ateb yw { $n } llinyn.
        [one] Yr ateb yw { $n } llinyn.
        [two] Yr ateb yw { $n } linyn.
        [few] Yr ateb yw { $n } llinyn.
        [many] Yr ateb yw { $n } llinyn.
       *[other] Yr ateb yw { $n } llinyn.
    }
exercise-answer-crossings =
    { $n ->
        [zero] Yr ateb yw { $n } croesiad.
        [one] Yr ateb yw { $n } croesiad.
        [two] Yr ateb yw { $n } groesiad.
        [few] Yr ateb yw { $n } chroesiad.
        [many] Yr ateb yw { $n } chroesiad.
       *[other] Yr ateb yw { $n } croesiad.
    }
exercise-answer-design = Yr ateb, wedi'i luniadu wrth ymyl dy ddyluniad:
exercise-open-answer = Agor yr ateb fel copi
exercise-answer-fingerprints = Derbynnir unrhyw ddyluniad y mae ei linynnau'n cyfateb: { $n ->
        [zero] { $n } llinyn
        [one] { $n } llinyn
        [two] { $n } linyn
        [few] { $n } llinyn
        [many] { $n } llinyn
       *[other] { $n } llinyn
    } gyda phasiadau { $passes }.
exercise-source = Yn ôl: { $source }
corpus-title = Corpws hanesyddol
corpus-note = Adluniadau o glymwaith o lawysgrifau a cherrig cerfiedig, wedi'u lluniadu fel dyluniadau — byth ffotograffau. Mae pob un yn enwi ei ffynhonnell a ble y gellir gweld delwedd drwyddedig.
corpus-filter = Hidlo yn ôl rhanbarth

## Worksheets: the printed text, then the dialog

worksheet-title = Cwlwm Celtaidd: cyfrifa'r llinynnau
worksheet-answer-key = allwedd atebion
worksheet-name = Enw
worksheet-class = Dosbarth
worksheet-date = Dyddiad
worksheet-prompt-l1 = Una'r dotiau â chroesliniau a gorffen y bleth. Sawl llinyn sydd?
worksheet-prompt-l2 = Gorffen y bwâu a gwehydda dros-dan. Cyfrifa'r llinynnau ac ysgrifenna ffcm(p, q).
worksheet-prompt-l3 =
    { $target ->
        [zero] Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm { $target } llinyn. Gwiria: llinynnau ≡ ffcm + toriadau (mod 2).
        [one] Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm { $target } llinyn. Gwiria: llinynnau ≡ ffcm + toriadau (mod 2).
        [two] Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm { $target } linyn. Gwiria: llinynnau ≡ ffcm + toriadau (mod 2).
        [few] Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm { $target } llinyn. Gwiria: llinynnau ≡ ffcm + toriadau (mod 2).
        [many] Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm { $target } llinyn. Gwiria: llinynnau ≡ ffcm + toriadau (mod 2).
       *[other] Mae hanner y toriadau wedi'u marcio. Ychwanega'r gweddill fel bod gan y cwlwm { $target } llinyn. Gwiria: llinynnau ≡ ffcm + toriadau (mod 2).
    }
worksheet-level = Lefel { $n }
worksheet-grid-size = { $cols } × { $rows } cell
worksheet-check-bar = 10 mm - mesura i wirio bod yr argraffiad yn wir faint
worksheet-alt-grid = Grid dotiau o { $cols } wrth { $rows } cell ar { $pitch } mm.
worksheet-answer = Ateb: { $strands }.
worksheet-answer-gcd = Ateb: { $strands }; ffcm({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Ateb: { $strands }; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer =
    { $n ->
        [zero] Mae gan y cwlwm gorffenedig { $n } llinyn, wedi'u rhifo ar y lluniad.
        [one] Mae gan y cwlwm gorffenedig { $n } llinyn, wedi'i rifo ar y lluniad.
        [two] Mae gan y cwlwm gorffenedig { $n } linyn, wedi'u rhifo ar y lluniad.
        [few] Mae gan y cwlwm gorffenedig { $n } llinyn, wedi'u rhifo ar y lluniad.
        [many] Mae gan y cwlwm gorffenedig { $n } llinyn, wedi'u rhifo ar y lluniad.
       *[other] Mae gan y cwlwm gorffenedig { $n } llinyn, wedi'u rhifo ar y lluniad.
    }
worksheet-dialog-title = Taflen waith
worksheet-open = Taflen waith…
worksheet-level-label = Lefel
worksheet-level-1 = Lefel 1: dotiau
worksheet-level-2 = Lefel 2: dotiau a chroesliniau
worksheet-level-3 = Lefel 3: llunio a hanner y toriadau
worksheet-set = Set o'r tair lefel
worksheet-steps = Camau Bain wedi'u lluniadu
worksheet-pitch = Bylchiad y dotiau
worksheet-paper = Papur
worksheet-paper-a4 = A4
worksheet-paper-letter = Letter
worksheet-langs = Ieithoedd
worksheet-answer-key-label = Allwedd atebion ar ei thudalen ei hun
worksheet-dyslexia = Cyfeillgar i ddyslecsia (papur hufen, llythrennau clir, bylchau lletach)
worksheet-design = Daw'r toriadau ar Lefel 3 o'r dyluniad presennol ({ $cols } × { $rows } cell).
worksheet-plait = Nid grid yw'r dyluniad presennol: lluniadir pleth o'r maint isod.
worksheet-cols = Colofnau
worksheet-rows = Rhesi
worksheet-download = Lawrlwytho PDF
worksheet-print = Argraffu
worksheet-pages =
    { $n ->
        [zero] { $n } tudalen
        [one] { $n } dudalen
        [two] { $n } dudalen
        [few] { $n } tudalen
        [many] { $n } thudalen
       *[other] { $n } tudalen
    }
worksheet-true-size = Argraffwch ar 100 % (“maint go iawn”); mae'r bar 10 mm yn ei wirio.
worksheet-pitch-range = Rhaid i'r bylchiad fod rhwng 5 a 25 mm.
worksheet-unsupported = Mae taflenni gwaith angen grid gyda rhesi cyfan.
worksheet-saved = Cadwyd y daflen waith.
