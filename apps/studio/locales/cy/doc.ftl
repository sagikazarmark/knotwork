# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — cylch bywyd y Ddogfen, Templedi, Rhannu, Hap a Mewnforio (cy).
# Termau yn ôl locales/cy/GLOSSARY.md.

## lifecycle

doc-new = Newydd
doc-new-free = Graff rhydd newydd
doc-open = Agor…
doc-open-recent = Agor diweddar
doc-recent-empty = Dim dogfennau diweddar
doc-recent-missing = Nid yw'r ffeil hon yno mwyach
doc-clear-recent = Clirio'r rhai diweddar
doc-save = Cadw
doc-download = Lawrlwytho
doc-save-as = Cadw fel…
doc-download-as = Lawrlwytho fel…
doc-file-name = Enw'r ffeil
doc-template-note = Templed gwreiddiol: { $note } Trwydded: { $licence }.
doc-share = Rhannu…
doc-random = Ar hap…
doc-import = Mewnforio…
doc-downloaded-copy = { $name } — copi wedi'i lawrlwytho
doc-saved = Wedi'i chadw
doc-saved-at = Cadwyd { $time }
doc-autosaved = Cadwyd yn awtomatig { $time }
doc-autosaved-not-downloaded = Cadwyd yn awtomatig { $time } — heb ei lawrlwytho eto
doc-downloaded = Lawrlwythwyd { $name } — edrychwch yn eich ffolder Lawrlwythiadau.
doc-saved-to = Cadwyd { $name }
doc-download-bar = Dim ond ar gyfer adfer y cedwir eich gwaith yn y porwr hwn. Lawrlwythwch eich ffeil i'w chadw.
doc-download-now = Lawrlwythwch eich ffeil
doc-unsaved-title = Newidiadau heb eu cadw
doc-unsaved-body = Cadw'r newidiadau i “{ $name }” cyn parhau?
doc-dont-save = Peidio â chadw
doc-cancel = Canslo
doc-recover-title = Adfer gwaith heb ei gadw?
doc-recover-body = Adfer gwaith heb ei gadw ar “{ $name }” o { $time }?
doc-recover-privacy = Cadwyd y copi ar y ddyfais hon yn unig; ni anfonwyd dim i unman.
doc-recover-more =
    { $n ->
        [zero] Gellir adfer { $n } dogfen arall ar ôl hon.
        [one] Gellir adfer { $n } ddogfen arall ar ôl hon.
        [two] Gellir adfer { $n } ddogfen arall ar ôl hon.
        [few] Gellir adfer { $n } dogfen arall ar ôl hon.
        [many] Gellir adfer { $n } dogfen arall ar ôl hon.
       *[other] Gellir adfer { $n } dogfen arall ar ôl hon.
    }
doc-recover = Adfer
doc-discard = Taflu
doc-keep = Cadw at wedyn
doc-recover-gone = Nid yw copi adfer “{ $name }” yno mwyach.
doc-autosave-failed = Methodd y cadw awtomatig: { $msg }
doc-drop = Gollyngwch ffeil .knot, neu SVG/PNG a allforiwyd gan Knotwork Studio, i'w hagor
doc-underlay = Nid oes dogfen Knotwork y tu mewn i “{ $name }” — defnyddiwch Mewnforio is-haen… i'w dargopïo.
doc-rejected = Methu agor hwn: { $reason }
doc-opened-embedded = Agorwyd y ddogfen a fewnosodwyd yn “{ $name }” fel dogfen newydd.
doc-opened-code = Agorwyd y cod a rannwyd fel dogfen newydd.
a11y-opened = Agorwyd { $name }
a11y-opened-copy = Agorwyd copi o { $name }
a11y-autosaved = Cadwyd yn awtomatig i'w adfer
err-permission-denied = Gwrthodwyd caniatâd — dewiswch ble i gadw gyda Cadw fel…
err-not-found = Heb ei ganfod: { $what }
err-unsupported = Ddim ar gael yma: { $what }
err-io = Methu darllen neu ysgrifennu'r ffeil: { $msg }
err-quota = Mae storfa'r porwr yn llawn — lawrlwythwch eich ffeil nawr.
err-internal = Aeth rhywbeth o'i le: { $msg }

## Templates

templates-all = Y cyfan
templates-thumb-alt = { $title }, golwg Gorffenedig
templates-licence = Trwydded: { $licence }
template-kind-plait = Pleth
template-kind-frame = Ffrâm
template-kind-cross = Croes
template-kind-window = Ffenestr
template-kind-rings = Modrwyau
template-kind-trefoil = Meillion
template-kind-solomon = Cwlwm Solomon
template-kind-emblem = Arwyddlun

## Share

share-title = Rhannu
share-code-aria = Cod cryno
share-copy-code = Copïo'r cod
share-copy-link = Copïo'r ddolen
share-sheet = Rhannu…
share-text = Cwlwm a wnaed gyda Knotwork Studio
share-code-copied = Copïwyd y cod
share-link-copied = Copïwyd y ddolen
share-url-aria = Dolen rannu
share-qr-aria = Cod QR y ddolen rannu
share-qr-too-long = Mae'r cod hwn yn rhy hir i god QR; rhannwch y ddolen neu'r ffeil .knot yn lle hynny.
share-losses = Heb ei gynnwys yn y cod
share-loss-style = Arddull (lled, bwlch, lliwiau): dim ond y grid, y toriadau, y mygydau a'r ffin sydd yn y cod
share-loss-flips = gwrthdroadau fesul croesiad
share-loss-stitch = paramedrau pwytho
share-loss-terminations = terfyniadau
share-loss-overrides = diystyriadau fesul llinyn
share-privacy = Nid oes dim yn gadael y ddyfais hon oni bai eich bod yn anfon y ddolen hon eich hun. Dim ond maint y grid, y toriadau a'r mygydau y mae'r cod yn eu disgrifio.
share-grid-only = Dim ond ar gyfer dyluniadau grid y mae codau cryno'n bodoli — rhannwch y ffeil .knot yn lle hynny.
share-half-rows = Rhesi cyfan yn unig sydd mewn codau cryno; mae gan y grid hwn hanner rhes — rhannwch y ffeil .knot yn lle hynny.
share-too-large = Mae codau cryno'n cario gridiau hyd at { $max } × { $max } — rhannwch y ffeil .knot yn lle hynny.
share-paste = Gludo cod
share-paste-button = Gludo
share-open = Agor
share-code-error-at = Nod { $index }: { $msg }
share-code-error = Ni ellir darllen y cod hwn: { $msg }

## Random

random-title = Dyluniad ar hap
random-density = Dwysedd
random-wall = Hyd rhediad y toriadau
random-wall-min = Y rhediad byrraf
random-wall-max = Y rhediad hiraf
random-sym-none = Dim
random-sym-four-fold = Pedwarplyg
random-filters = Hidlau
random-filter-tails = Dim cynffonnau
random-filter-donuts = Dim ardaloedd un gell
random-filter-twists = Dim troeon
random-filter-sinks = Dim suddfannau
random-filter-ladders = Dim ysgolion
random-single = Un llinyn
random-masks = Defnyddio'r mygydau presennol
random-masks-none = Nid oes mygydau ar y grid
random-border-open = Ffin agored
random-seed = Hedyn
random-copy-seed = Copïo
random-seed-copied = Copïwyd yr hedyn
random-shuffle = Hedyn newydd
random-seed-invalid = Rhif cyfan o 0 i 18446744073709551615 yw'r hedyn.
random-generate = Cynhyrchu
random-determinism = Mae'r un hedyn a'r un gosodiadau'n rhoi'r un dyluniad yn y fersiwn hon o Knotwork Studio.
random-result = { $label }: { $strands }.
random-single-failed = Nid oedd modd uno'n un llinyn gyda'r gosodiadau hyn.
history-random = Ar hap { $cols }×{ $rows }, hedyn { $seed }
a11y-random = { $label }; { $strands }

## Import

import-title = Mewnforio
import-help = Gludwch ddolen celtic-knot-maker, map ASCII (llinell “W H”, yna'r map) neu god Knotwork. Nid oes dim yn cael ei anfon i unman.
import-kind = Math
import-kind-auto = Canfod
import-kind-ckm = dolen celtic-knot-maker
import-kind-ascii = map ASCII
import-kind-compact = cod neu ddolen Knotwork
import-detected = Canfuwyd: { $kind }
import-text = Testun i'w fewnforio
import-preview = Grid { $size }, { $strands }
import-losses = Heb ei fewnforio
import-assumptions = Rhagdybiwyd
import-open = Agor fel dogfen newydd
import-opened = Mewnforiwyd { $kind } fel dogfen newydd.
import-empty = Gludwch rywbeth i'w fewnforio.
import-error = Methu mewnforio: { $msg }
new-document-title = Dogfen newydd
new-home-title = Ble hoffech chi ddechrau?
new-home-note = Crëwch eich dyluniad eich hun, neu dechreuwch gyda thempled.
new-home-create = Grid, pegynol, graff rhydd a rhagor.
new-from-template = O dempled
new-create-tab = Creu
new-grid = Grid
new-inspiration = Ychydig o ysbrydoliaeth
new-builtin = Wedi’i gynnwys
new-source-note = Gosodwch y ffynhonnell cyn creu. Niferoedd celloedd yw’r dimensiynau; gellir addasu’r ymddangosiad a’r maint ffisegol yn y golygydd.
new-free-note = Dechreuwch gyda sgaffald gwag. Ychwanegwch y fertig cyntaf yn y golygydd ar ôl creu.
new-template-copy-note = Yn creu copi golygadwy gydag arddull a chydnabyddiaeth y templed. Mae’r gwreiddiol yn aros yn y catalog.
new-select-template = Dewiswch dempled sydd ar gael ac sy’n cyfateb i’r hidlwyr.
new-search = Chwilio templedi
new-no-templates = Dim templedi cyfatebol. Newidiwch y chwiliad neu hidlydd y pecyn patrymau.
new-import-packs = Mewnforio / rheoli pecynnau patrymau…
new-back = Yn ôl i’r ddogfen newydd
new-create-copy = Creu copi golygadwy
new-preview-label = Rhagolwg
new-preview-large = Bydd rhagolwg o’r dyluniad mwy hwn ar gael yn y golygydd ar ôl ei greu.
new-underlay-needs-document = Crëwch neu agorwch ddogfen cyn mewnforio delwedd gyfeirio.

new-home-label = Cartref
new-home-create-title = Creu dogfen
new-home-template-title = Dechrau o dempled
new-home-template-note = Dewch o hyd i fan cychwyn. Gwnewch ef yn eiddo i chi.
new-choose-source = Dewis ffynhonnell
new-browse-templates = Pori templedi
new-continue = Parhau â dogfen
new-choose-source-note = Dewiswch sut i adeiladu eich dyluniad
new-source-grid-note = Rhesi a cholofnau. Dechreuwch gyda phlethen ddi-dor.
new-source-free-note = Gosodwch fertigau a lluniwch ymylon â llaw.
new-source-polar-note = Trefnwch gelloedd mewn cylchoedd a sectorau.
new-source-lattice-note = Trefniadau trionglog, hecsagonol neu ar ogwydd.
new-source-wrapped-note = Parhewch â dellt o amgylch silindr neu dorws.
new-source-border-note = Ailadroddwch uned ar hyd llwybr syth neu betryal.
new-cols-cells = Colofnau (celloedd)
new-rows-cells = Rhesi (celloedd)
new-grid-units-note = Dechreuwch gyda hyd at 120 o gelloedd ar bob ochr. Yn Dyluniad gallwch gynyddu i 200 neu osod y maint ffisegol.
new-default-style-note = Yn dechrau gyda’r arddull ddiofyn. Addaswch yr ymddangosiad yn y golygydd.
new-no-document-note = Dim dogfen weithredol. Dewiswch ble i ddechrau.
new-keep-current-note = Mae eich dogfen bresennol yn aros ar agor nes i chi greu.
new-cancel-home = Canslo · dychwelyd adref
new-cancel-document = Canslo · dychwelyd i’r ddogfen
new-create-document = Creu dogfen

doc-retry = Rhoi cynnig arall arni
doc-recovery-copies = Copïau adfer…
doc-persistence-error-title = Methu cadw'r newidiadau
