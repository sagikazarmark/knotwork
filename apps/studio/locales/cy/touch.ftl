# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — pin a chyffwrdd, is-haen, haenau, copïo a gludo, diystyriadau fesul
# elfen, ffynonellau pegynol a dellt,
# Cymraeg. Termau yn ôl GLOSSARY.md.

## Copy and paste

ui-edit = Golygu
ui-copy = Copïo
ui-cut = Torri
ui-paste = Gludo
clip-selected = { $n ->
        [zero] { $n } colyn neu gell wedi'u dewis
        [one] { $n } colyn neu gell wedi'i ddewis
        [two] { $n } golyn neu gell wedi'u dewis
        [few] { $n } cholyn neu gell wedi'u dewis
        [many] { $n } cholyn neu gell wedi'u dewis
       *[other] { $n } colyn neu gell wedi'u dewis
    }
clip-help = Dewiswch golynnau a chelloedd gyda'r offeryn Dewis, yna Copïo (Mod+C); mae Gludo (Mod+V) yn eu gosod wrth y pwyntydd neu'r cyrchwr colyn, yn y ddogfen hon neu un arall.
clip-nothing = Dim i'w gopïo: dewiswch golynnau neu gelloedd yn gyntaf.
clip-empty = Dim i'w ludo: copïwch ran o ddyluniad yn gyntaf.
clip-family = Copïwyd y darn hwn o ddellt o siâp arall ac ni ellir ei ludo yma.
clip-outside = Nid oes dim o'r darn yn glanio ar y dyluniad yno.
clip-no-pivots = Nid oes colynnau gan graff rhydd i ludo toriadau arnynt.
history-clip-cut = { $n ->
        [zero] Torrwyd { $n } elfen
        [one] Torrwyd { $n } elfen
        [two] Torrwyd { $n } elfen
        [few] Torrwyd { $n } elfen
        [many] Torrwyd { $n } elfen
       *[other] Torrwyd { $n } elfen
    }
history-paste = { $n ->
        [zero] Gludwyd { $n } elfen
        [one] Gludwyd { $n } elfen
        [two] Gludwyd { $n } elfen
        [few] Gludwyd { $n } elfen
        [many] Gludwyd { $n } elfen
       *[other] Gludwyd { $n } elfen
    }
a11y-copied = { $count ->
        [zero] Copïwyd { $count } elfen
        [one] Copïwyd { $count } elfen
        [two] Copïwyd { $count } elfen
        [few] Copïwyd { $count } elfen
        [many] Copïwyd { $count } elfen
       *[other] Copïwyd { $count } elfen
    }
a11y-clip-cut = { $count ->
        [zero] Torrwyd { $count } elfen
        [one] Torrwyd { $count } elfen
        [two] Torrwyd { $count } elfen
        [few] Torrwyd { $count } elfen
        [many] Torrwyd { $count } elfen
       *[other] Torrwyd { $count } elfen
    }; { $strands }
a11y-pasted = { $count ->
        [zero] Gludwyd { $count } elfen
        [one] Gludwyd { $count } elfen
        [two] Gludwyd { $count } elfen
        [few] Gludwyd { $count } elfen
        [many] Gludwyd { $count } elfen
       *[other] Gludwyd { $count } elfen
    }; { $strands }

## Context menu (right-click; long press)

ctx-title = Gweithredoedd yma
ctx-strand-colour = Lliw'r llinyn…
ctx-clear-break = Clirio'r toriad hwn
ctx-paste-here = Gludo yma

## Layers

layers-title = Haenau
layers-name = Haen
layers-visible = Gweladwy
layers-locked = Wedi'i chloi
layers-visible-of = { $layer } yn weladwy
layers-locked-of = { $layer } wedi'i chloi
layer-underlay = Is-haen
layer-knot = Cwlwm
layer-construction = Llunio
layer-guides = Canllawiau
layer-locked-knot = Mae haen y Cwlwm wedi'i chloi: datglowch hi yn Haenau i olygu.
layer-locked-guides = Mae haen y Canllawiau wedi'i chloi: datglowch hi yn Haenau i symud canllawiau.
a11y-layer-shown = { $layer } yn cael ei dangos
a11y-layer-hidden = { $layer } wedi'i chuddio
a11y-layer-locked = { $layer } wedi'i chloi
a11y-layer-unlocked = { $layer } wedi'i datgloi

## Reference-image underlay

doc-import-underlay = Mewnforio is-haen…
underlay-import = Mewnforio is-haen…
underlay-reimport = Ei mewnforio eto…
underlay-help = PNG, JPEG neu SVG i'w dargopïo, wedi'i osod o dan y cwlwm. Gallwch hefyd ollwng delwedd ar y ffenestr. Mae'n aros ar y ddyfais hon ac nid yw byth yn cael ei hallforio.
underlay-opacity = Didreiddedd
underlay-adjust = Addasu
    .tooltip = Llusgwch y ddelwedd i'w symud, cornel i newid ei maint, y ddolen gron i'w chylchdroi (Shift: camau 15°)
underlay-fit = Ffitio i'r dyluniad
underlay-upright = Unionsyth
underlay-remove = Tynnu'r is-haen
underlay-stored = Wedi'i chadw yn y ffeil .knot.
underlay-session-only = Dros 1 MB: wedi'i chadw ar gyfer y sesiwn hon yn unig. Mae'r ffeil yn cofio ei henw a'i lleoliad; mewnforiwch hi eto ar ôl ailagor.
underlay-missing = Roedd “{ $name }” yn rhy fawr i'w chadw yn y ffeil. Mewnforiwch hi eto i'w gweld; mae'n cadw ei lleoliad.
underlay-too-large = Mae “{ $name }” yn { $mb } MB, dros yr 1 MB a gedwir mewn ffeil .knot: mae'n aros ar gyfer y sesiwn hon yn unig.
underlay-unsupported = Nid yw “{ $name }” yn ddelwedd PNG, JPEG neu SVG.
underlay-privacy = Nid yw'r is-haen byth yn gadael y ddyfais hon ac nid yw mewn unrhyw allforyn.
a11y-underlay-added = Gosodwyd yr is-haen “{ $name }” o dan y cwlwm
a11y-underlay-removed = Tynnwyd yr is-haen

## Per-element Style overrides

inspector-title = Y llinyn a ddewiswyd
inspector-hint = Dewiswch linyn (offeryn Dewis, neu clic de neu wasgu'n hir arno) i roi ei liw ei hun iddo.
inspector-strand = Llinyn { $n }, { $crossings ->
        [zero] { $crossings } croesiad
        [one] { $crossings } croesiad
        [two] { $crossings } groesiad
        [few] { $crossings } chroesiad
        [many] { $crossings } chroesiad
       *[other] { $crossings } croesiad
    }
inspector-fingerprint =
    .tooltip = Ôl bys y llinyn: cedwir y lliw oddi tano ac mae'n dilyn y llinyn drwy olygiadau
inspector-orphans = { $n ->
        [zero] Nid yw { $n } lliw a ddiystyrwyd yn cyfateb i unrhyw linyn
        [one] Nid yw { $n } lliw a ddiystyrwyd yn cyfateb i unrhyw linyn
        [two] Nid yw { $n } liw a ddiystyrwyd yn cyfateb i unrhyw linyn
        [few] Nid yw { $n } lliw a ddiystyrwyd yn cyfateb i unrhyw linyn
        [many] Nid yw { $n } lliw a ddiystyrwyd yn cyfateb i unrhyw linyn
       *[other] Nid yw { $n } lliw a ddiystyrwyd yn cyfateb i unrhyw linyn
    }
inspector-drop = Gollwng
override-needs-per-strand = Mae lliwiau llinynnau'n dangos gyda lliwio Fesul llinyn neu Bersonol.
history-strand-colour = Lliw llinyn { $n }
history-strand-colour-reset = Lliw'r palet i linyn { $n }
history-drop-orphans = Gollyngwyd diystyriadau lliw heb gyfatebiaeth
history-vertex-cusp = Cwsb fertig { $n }
vertex-cusp = Cwsb yma
vertex-cusp-default = Fel yr arddull
vertex-cusp-note = Nid yw cwspiau fesul fertig ar gael eto. Mae'r olygfa'n defnyddio cwsb yr arddull; cedwir unrhyw werth sydd wedi'i storio yn y ddogfen.

## Polar and lattice Sources

doc-new-source = Pegynol neu ddellt newydd…
new-polar = Pegynol
new-lattice = Dellt
new-wrapped = Wedi'i lapio
new-annulus = Anwlws
new-disc = Disg
new-rosette = Rhoséd
new-sectors = Sectorau
new-rings = Cylchoedd
new-k = Corneli
new-triangle = Triongl
new-hexagon = Hecsagon
new-tilted = Grid ar ogwydd
new-side = Pwyntiau'r ochr
new-radius = Radiws
new-cylinder-around = Silindr (chwith a de wedi'u huno)
new-cylinder-up = Silindr (top a gwaelod wedi'u huno)
new-torus = Torws
new-create = Creu
new-err-range = Mae meintiau'n rhedeg o 1 i 120 (o leiaf 3 sector).
new-err-whole-rings = Mae angen nifer cyfan o gylchoedd ar ddisg neu roséd.
new-err-rosette-k = Mae angen 3 chornel neu fwy sy'n rhannu'r sectorau ar roséd.
new-err-core = Ni ellir adeiladu'r dyluniad hwn.
source-title = Ffynhonnell
source-annulus = Anwlws
source-disc = Disg
source-rosette = Rhoséd (corneli: { $k })
source-polar-size = { $kind }, sectorau { $sectors } × cylchoedd { $rings }
source-triangle = Dellt trionglog, pwyntiau'r ochr: { $size }
source-hexagon = Dellt hecsagonol, radiws { $size }
source-tilted = Grid ar ogwydd { $size }
source-lattice = Dellt { $size }
source-cylinder = Silindr { $size }
source-torus = Torws { $size }
source-other = Ffynhonnell arall
source-polar-breaks = Mae toriad llorweddol yn rhedeg ar hyd y cylch, a thoriad fertigol ar hyd y radiws.
source-relative-breaks = Mae toriad llorweddol yn rhedeg ar hyd ei ymyl, a thoriad fertigol ar ei draws.
source-wrapped-note = Wedi'i luniadu heb ei rolio: mae colynnau ar ymyl a unwyd yn ymddangos ar y ddwy ochr.
source-clear = Clirio
source-share-na = Dim ond ar gyfer dyluniadau grid y mae codau cryno'n bodoli — rhannwch y ffeil .knot yn lle hynny.
source-show-pivots = Dangos colynnau a thoriadau
sym-polar-rot-label = Cylchdro
sym-polar-rot = Cylchdro { $k }-plyg
sym-polar-rot-off = Dim cylchdro
sym-polar-mirror = Drych ar draws radiws
sym-none-here = Dim offer cymesuredd ar y dellt hwn eto.
a11y-canvas-summary-source = { $source }; { $strands }; { $validity }
