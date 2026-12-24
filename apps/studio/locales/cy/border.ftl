# DRAFT — machine-assisted, awaiting native review
# Stribedi a chapsiwlau: Dogfen ▸ Newydd ▸ Stribed, adran
# Stribed panel y Dyluniad, llyfrgell y capsiwlau a'u lleoliadau, terfyniadau.

## Document ▸ New ▸ Border
doc-new-border = Stribed newydd…
new-border = Stribed
new-border-note = Stribed o glymwaith ar hyd llwybr yw stribed: un uned wedi'i hailadrodd, gydag unedau cornel wrth y corneli. Lluniadir llwybrau aml-linell a chaeedig ar y cynfas ar ôl Creu.
source-border = Stribed { $kind }, unedau { $repeats }, { $corners ->
    [zero] { $corners } cornel
    [one] { $corners } gornel
    [two] { $corners } gornel
    [few] { $corners } cornel
    [many] { $corners } chornel
   *[other] { $corners } cornel
}

## Path
border-title = Stribed
border-path = Llwybr
border-path-straight = Syth
border-path-rectangle = Petryal
border-path-polyline = Aml-linell
border-path-closed = Llwybr caeedig
border-length = Hyd (celloedd)
border-rect-w = Lled (celloedd)
border-rect-h = Uchder (celloedd)
border-path-length = Llinell ganol { $cells } cell = { $mm } mm
border-points = { $n ->
    [zero] { $n } pwynt, wedi'u lluniadu ar y cynfas
    [one] { $n } pwynt, wedi'i luniadu ar y cynfas
    [two] { $n } bwynt, wedi'u lluniadu ar y cynfas
    [few] { $n } phwynt, wedi'u lluniadu ar y cynfas
    [many] { $n } phwynt, wedi'u lluniadu ar y cynfas
   *[other] { $n } pwynt, wedi'u lluniadu ar y cynfas
}
border-draw-note = Cliciwch bwyntiau ar y cynfas ar ôl Creu; mae Enter yn gorffen.
border-draw-help = Cliciwch i ychwanegu pwynt (wedi'i snapio at hanner celloedd); cliciwch bwynt cyntaf llwybr caeedig, pwyswch Enter neu glic de i orffen; mae Backspace yn tynnu'r pwynt olaf; mae Esc yn cadw'r hen lwybr.
border-drawing = Wrthi'n lluniadu'r llwybr: { $n ->
    [zero] { $n } pwynt
    [one] { $n } pwynt
    [two] { $n } bwynt
    [few] { $n } phwynt
    [many] { $n } phwynt
   *[other] { $n } pwynt
}
border-path-finish = Gorffen y llwybr
border-path-undo = Tynnu'r pwynt olaf
border-path-cancel = Canslo
border-redraw = Ail-luniadu'r llwybr ar y cynfas

## Unit and Corner unit
border-unit = Uned
border-unit-source = Yr uned yw
border-unit-inline = grid a olygir yma
border-unit-capsule = Capsiwl “{ $id }”
border-unit-cols = Hyd yr uned (celloedd)
border-unit-rows = Lled y stribed (celloedd)
border-unit-editor = Uned: cliciwch golyn i newid ei doriad
border-corner-editor = Uned gornel: cliciwch golyn i newid ei doriad
border-unit-note = Mae'r offeryn Toriad ar y cynfas yn golygu'r uned drwy unrhyw ailadrodd: mae pob ailadrodd yn newid gyda hi.
border-unit-clear = Clirio
border-mask-mode = Cuddio celloedd
border-cell-aria = rhes { $row }, colofn { $col }: { $masked ->
    [true] wedi'i chuddio
   *[false] yn fyw
}
border-pivot-aria = rhes { $row }, colofn { $col }: { $brk }
border-corner = Arddull y corneli
border-corner-plait = Pleth
border-corner-mitre = Meitr
border-corner-bend = Tro
border-corner-unit = Uned gornel
border-corners = { $n ->
    [0] Dim unedau cornel ar y llwybr hwn.
    [zero] { $n } uned gornel ar y llwybr hwn.
    [one] { $n } uned gornel ar y llwybr hwn.
    [two] { $n } uned gornel ar y llwybr hwn.
    [few] { $n } uned gornel ar y llwybr hwn.
    [many] { $n } uned gornel ar y llwybr hwn.
   *[other] { $n } uned gornel ar y llwybr hwn.
}

## Fit and repeats
border-fit = Ffitio
border-fit-policy = Polisi ffitio
border-fit-stretch = Ymestyn yr unedau
border-fit-spacer = Cadw'r unedau, gadael bylchwr
border-fit-exact = Llenwadau union yn unig
border-fit-tolerance = Goddefiant (%)
border-fit-current = Nawr: unedau { $n }, wedi'u hymestyn { $stretch } %.
border-fit-candidates = Ymgeiswyr ffitio
border-fit-auto = Y ffit orau (awtomatig)
border-fit-row = Unedau { $repeats }, ymestyn { $stretch } %: un uned { $unit } mm o { $length } mm
border-repeats = Ailadroddiadau
border-ends = Pennau agored
border-end-start = Dechrau
border-end-end = Diwedd
border-ends-note = Heb derfyniad mae'r llinynnau'n troi'n ôl ar y pen.

## Terminations
termination-none = Dim (troi'n ôl)
termination-point = Pwynt
termination-loop = Dolen
termination-merge = Uno
termination-zoomorph = Sŵomorff
termination-glyph = Glyff

## Errors
border-err-range = Rhaid i feintiau fod rhwng 1 a 24 cell i'r uned ac yn bositif i'r llwybr.
border-err-points = Lluniadwch o leiaf ddau bwynt (tri i lwybr caeedig).
border-err-core = Ni ellir adeiladu'r stribed hwn: { $msg }

## History
history-border-path = Newidiwyd llwybr y stribed
history-border-unit-size = Newidiwyd maint yr uned i { $cols } × { $rows }
history-border-unit-source = Newidiwyd ffynhonnell yr uned
history-border-corner = Arddull y corneli: { $corner ->
    [plait] Pleth
    [mitre] Meitr
    [bend] Tro
   *[unit] Uned gornel
}
history-border-fit = Newidiwyd y polisi ffitio
history-border-repeats = { $n ->
    [0] Ailadroddiadau: y ffit orau
   *[other] Ailadroddiadau: { $n }
}
history-border-end = Newidiwyd pen y stribed
history-border-unit = Newidiwyd toriad yr uned
history-border-mask = Newidiwyd mwgwd yr uned
history-border-clear = Cliriwyd yr uned

## Announcements
a11y-path-started = Wrthi'n lluniadu llwybr stribed: cliciwch bwyntiau ar y cynfas, mae Enter yn gorffen.
a11y-path-point = { $n ->
    [zero] { $n } pwynt
    [one] { $n } pwynt
    [two] { $n } bwynt
    [few] { $n } phwynt
    [many] { $n } phwynt
   *[other] { $n } pwynt
}
a11y-path-cancelled = Canslwyd lluniadu'r llwybr; mae'r stribed yn cadw ei lwybr.
border-unit-to-capsule = Cadw'r uned fel capsiwl

## Capsules
capsule-title = Capsiwlau
capsule-make = Gwneud capsiwl o'r dewis
    .tooltip = Daw'r celloedd a ddewiswyd, gyda'u toriadau, yn gapsiwl; ei byrth yw'r ochrau sy'n wynebu mwy o'r grid neu ffin agored
capsule-make-help = Dewiswch gelloedd gyda'r offeryn Dewis i wneud capsiwl ohonynt.
capsule-library = Llyfrgell capsiwlau
capsule-library-empty = Dim capsiwlau yn y ddogfen hon eto.
capsule-thumb-alt = Capsiwl “{ $id }”
capsule-rename = Enw'r capsiwl “{ $id }”
capsule-size = { $cols } × { $rows } cell, { $ports ->
    [zero] { $ports } porth
    [one] { $ports } porth
    [two] { $ports } borth
    [few] { $ports } phorth
    [many] { $ports } phorth
   *[other] { $ports } porth
}
capsule-place = Gosod
capsule-delete = Dileu
capsule-placing = Wrthi'n gosod “{ $id }”
capsule-placing-help = Symudwch dros y cynfas a chliciwch i'w osod; mae ei byrth yn uno â bonion ffin agored y grid (neu gapsiwl arall) y maent yn eu cyffwrdd. Mae R yn troi, M yn adlewyrchu, Esc neu glic de yn stopio.
capsule-turn = Troi 90°
capsule-mirror = Drych
capsule-placements = Capsiwlau a osodwyd
capsule-placement = “{ $id }” yn rhes { $row }, colofn { $col }, { $deg }°{ $mirror ->
    [true] , wedi'i adlewyrchu
   *[false] {""}
}
capsule-move-left = Symud un gell i'r chwith
capsule-move-up = Symud un gell i fyny
capsule-move-down = Symud un gell i lawr
capsule-move-right = Symud un gell i'r dde
capsule-remove = Tynnu
capsule-ports = Pyrth: { $joined } o { $ports } wedi'u huno
capsule-port-join = Sut mae porth { $port } wedi'i uno
capsule-join-straight = Syth (mae llinynnau'n rhedeg drwodd)
capsule-join-sealed = Wedi'i selio (wal)
capsule-port-open = heb ei uno: yn rhedeg i ffwrdd
capsule-turned-over = Mae'r lleoliad hwn wedi'i adlewyrchu, felly ei wehyddiad yw'r ddelwedd wedi'i throi drosodd.
capsule-err-grid = Gwneir capsiwlau o ddyluniadau grid a'u gosod ynddynt.
capsule-err-empty = Dewiswch rai celloedd yn gyntaf.
capsule-err-id = Mae'r enw yna'n wag neu wedi'i ddefnyddio eisoes.
capsule-err-in-use = Mae'r stribed yn defnyddio'r capsiwl hwn fel ei uned.
capsule-err-unknown = Dim capsiwl o'r fath.
capsule-err-core = Ni all y capsiwl fynd yno: { $msg }

## History (Capsules)
history-capsule-make = Gwnaed y capsiwl “{ $id }”
history-capsule-rename = Ailenwyd y capsiwl yn “{ $id }”
history-capsule-delete = Dilëwyd y capsiwl “{ $id }”
history-capsule-place = Gosodwyd y capsiwl “{ $id }”
history-capsule-turn = Trowyd capsiwl a osodwyd
history-capsule-mirror = Adlewyrchwyd capsiwl a osodwyd
history-capsule-move = Symudwyd capsiwl a osodwyd
history-capsule-remove = Tynnwyd capsiwl a osodwyd
history-capsule-join = Newidiwyd uniad porth

## Announcements (Capsules)
a11y-capsule-placing = Wrthi'n gosod capsiwl: cliciwch ar y cynfas, mae R yn troi, M yn adlewyrchu, Esc yn stopio.

## The Cut tool's Terminations (sandbox)
cut-kind = Mae'r offeryn Torri yn gwneud
cut-zoomorph-note = Mae'r glyff ar ddau ben y toriad, wedi'i ffitio i led y rhuban a'i gadw'n unionsyth; mae Drych yn ei droi drosodd. Mae pecynnau patrymau'n ychwanegu eu pennau eu hunain (heads/*.json).
cut-merge-first = Uno: cliciwch y pen cyntaf.
cut-merge-second = Uno: nawr cliciwch yr ail ben (cliciwch y cyntaf eto i ganslo).
cut-refused = Gwrthodwyd y terfyniad hwnnw: { $msg }
history-termination = { $kind ->
    [loop] Ychwanegwyd terfyniad Dolen
    [merge] Ychwanegwyd terfyniad Uno
    [zoomorph] Ychwanegwyd terfyniad Sŵomorff
   *[other] Ychwanegwyd terfyniad
}
a11y-termination = { $kind ->
    [loop] Ychwanegwyd terfyniad Dolen
    [merge] Unwyd y pennau
    [zoomorph] Ychwanegwyd terfyniad Sŵomorff
   *[other] Ychwanegwyd terfyniad
}; { $strands }
a11y-merge-first = Dewiswyd y pen cyntaf; cliciwch yr ail ben i'w huno.
a11y-merge-cancelled = Canslwyd yr uno.

## Polar and lattice resize
history-resize-source = Newidiwyd y maint i { $a } × { $b }
