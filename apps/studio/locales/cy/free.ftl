# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — graff rhydd, blwch tywod, esbonio dilysrwydd ac ail-chwarae'r
# llunio, Cymraeg. Termau yn ôl GLOSSARY.md. Allwedd cyflwr
# ymyl yw `$state`: cross | flip | wall-along | wall-across.

## Free-graph tools

tool-add-vertex = Ychwanegu fertig
    .touch = Tapiwch fan gwag i osod fertig.
    .tooltip = Cliciwch le gwag i osod fertig (V)
tool-edge-chain = Cadwyn ymylon
    .touch = Tapiwch fertigau i’w cysylltu neu fan gwag i greu fertig newydd. Tapiwch «Gorffen y gadwyn ymylon» i orffen.
    .tooltip = Cliciwch fertigau un ar ôl y llall i luniadu ymylon; cliciwch le gwag am fertig newydd; mae Esc yn gorffen y gadwyn (E)
tool-edge-state = Cyflwr ymyl
    .touch = Tapiwch ymyl i newid ei gyflwr.
    .tooltip = Cliciwch ymyl i newid ei chyflwr: Croesi, Wal ar hyd, Wal ar draws (Gwrthdroi hefyd yn y blwch tywod); mae Shift yn gwrthdroi'r drefn (T)
tool-move = Symud
    .touch = Llusgwch fertig i’w symud.
    .tooltip = Llusgwch fertig; mae'r bysellau saeth yn symud y fertig dan ffocws 1 mm, gyda Shift 10 mm (O)
tool-pin = Pinio
    .touch = Tapiwch fertig i’w binio neu ei ddadbinio. Mae fertigau sydd wedi’u pinio yn aros yn eu lle wrth lacio’r graff.
    .tooltip = Cliciwch fertig i'w binio fel bod Llacio'n ei adael yn ei le (K)
free-panel = Graff rhydd
free-counts = { $vertices ->
        [zero] { $vertices } fertig
        [one] { $vertices } fertig
        [two] { $vertices } fertig
        [few] { $vertices } fertig
        [many] { $vertices } fertig
       *[other] { $vertices } fertig
    }, { $edges ->
        [zero] { $edges } ymyl
        [one] { $edges } ymyl
        [two] { $edges } ymyl
        [few] { $edges } ymyl
        [many] { $edges } ymyl
       *[other] { $edges } ymyl
    }
free-relax = Llacio
    .tooltip = Taenu'r fertigau heb eu pinio'n wastad heb newid y cwlwm (Shift+R)
free-snap = Snapio at 5 mm
free-show-graph = Dangos y graff
free-pin = Pinio'r fertig
free-unpin = Dadbinio'r fertig
free-delete = Dileu
free-end-chain = Gorffen y gadwyn ymylon
free-focus-none = Dim byd dan ffocws — pwyswch ] am y fertig cyntaf.
free-focus-vertex = Dan ffocws: fertig { $n }
free-focus-edge = Dan ffocws: ymyl { $n }
free-keys = Bysellau
free-keys-help = Mae ] a [ yn symud y ffocws rhwng fertigau ac ymylon; mae Enter yn defnyddio'r offeryn; mae A yn ychwanegu fertig yn y canol; mae C yn uno'r fertig dan ffocws â'r gadwyn ymylon; mae'r saethau'n symud fertig; mae Delete yn dileu; mae Shift+R yn llacio; mae clic de yn dileu.
free-refuse-crosses = Heb ei luniadu: byddai'r ymyl yn croesi ymyl arall. Mae Knotwork Studio angen lluniad planar.
free-refuse-through-vertex = Heb ei luniadu: byddai ymyl yn mynd drwy fertig.
free-refuse-too-close = Heb ei osod: yn rhy agos at fertig arall.
free-refuse-loop = Heb ei luniadu: mae ymyl angen dau fertig gwahanol.
free-refuse-parallel = Heb ei luniadu: mae tair ymyl rhwng y ddau fertig hyn eisoes.
free-refuse-missing = Nid yw'r fertig neu'r ymyl honno'n bodoli mwyach.
free-refuse-relax = Byddai llacio'n gwneud i ymylon groesi neu'n newid y cwlwm; ni symudodd dim. Piniwch neu symudwch fertig yn gyntaf.
status-free-vertex = Fertig { $n }{ $pinned ->
        [true] {" "}(wedi'i binio)
       *[false] {""}
    }
status-free-edge = Ymyl { $n } · { $state ->
        [cross] Croesi
        [flip] Gwrthdroi
        [wall-along] Wal ar hyd
       *[wall-across] Wal ar draws
    }

## History labels

history-free-add-vertex = Ychwanegwyd fertig { $n }
history-free-add-edge = Ymyl o fertig { $a } i fertig { $b }
history-free-state = Ymyl { $n }: { $state ->
        [cross] Croesi
        [flip] Gwrthdroi
        [wall-along] Wal ar hyd
       *[wall-across] Wal ar draws
    }
history-free-move = Symudwyd fertig { $n }
history-free-pin = Fertig { $n } { $pinned ->
        [true] wedi'i binio
       *[false] wedi'i ddadbinio
    }
history-free-delete-vertex = Dilëwyd fertig { $n }
history-free-delete-edge = Dilëwyd ymyl { $n }
history-free-relax = Llaciwyd { $n ->
        [zero] { $n } fertig
        [one] { $n } fertig
        [two] { $n } fertig
        [few] { $n } fertig
        [many] { $n } fertig
       *[other] { $n } fertig
    }
history-flip = { $on ->
        [true] Gwrthdroad
       *[false] Tynnwyd y gwrthdroad
    } wrth groesiad { $n }
history-cut = { $on ->
        [true] Torrwyd llinyn
       *[false] Tynnwyd y toriad llinyn
    }
history-fix-remove-flip = Tynnu'r gwrthdroad wrth groesiad { $n }
history-fix-remove-all-flips = Tynnu pob gwrthdroad
history-fix-move-termination = Symud terfyniad un pasiad (llinyn { $n })
history-fix-make-plain = Gwneud y gwehyddiad yn blaen

## Announcements

a11y-free-vertex = Ychwanegwyd fertig { $n }; { $strands }
a11y-free-edge = Ymyl o fertig { $a } i fertig { $b }; { $strands }
a11y-free-state = Ymyl { $n }: { $state ->
        [cross] Croesi
        [flip] Gwrthdroi
        [wall-along] Wal ar hyd
       *[wall-across] Wal ar draws
    }; { $strands }
a11y-free-moved = Symudwyd fertig { $n }; { $strands }
a11y-free-pin = Fertig { $n } { $pinned ->
        [true] wedi'i binio
       *[false] wedi'i ddadbinio
    }
a11y-free-deleted-vertex = Dilëwyd fertig { $n }; { $strands }
a11y-free-deleted-edge = Dilëwyd ymyl { $n }; { $strands }
a11y-free-chain-start = Cadwyn ymylon o fertig { $n }; dewiswch y fertig nesaf
a11y-free-chain-end = Gorffennwyd y gadwyn ymylon
a11y-free-focus-vertex = Fertig { $n }, { $degree ->
        [zero] { $degree } ymyl
        [one] { $degree } ymyl
        [two] { $degree } ymyl
        [few] { $degree } ymyl
        [many] { $degree } ymyl
       *[other] { $degree } ymyl
    }{ $pinned ->
        [true] , wedi'i binio
       *[false] {""}
    }
a11y-free-focus-edge = Ymyl { $n } o fertig { $a } i fertig { $b }: { $state ->
        [cross] Croesi
        [flip] Gwrthdroi
        [wall-along] Wal ar hyd
       *[wall-across] Wal ar draws
    }
a11y-free-no-focus = Graff rhydd: dim byd dan ffocws
a11y-free-relaxed = Llaciwyd { $n ->
        [zero] { $n } fertig
        [one] { $n } fertig
        [two] { $n } fertig
        [few] { $n } fertig
        [many] { $n } fertig
       *[other] { $n } fertig
    }; { $strands }
a11y-free-relax-none = Llacio: dim i'w symud
a11y-canvas-summary-free = Graff rhydd, { $vertices ->
        [zero] { $vertices } fertig
        [one] { $vertices } fertig
        [two] { $vertices } fertig
        [few] { $vertices } fertig
        [many] { $vertices } fertig
       *[other] { $vertices } fertig
    }, { $edges ->
        [zero] { $edges } ymyl
        [one] { $edges } ymyl
        [two] { $edges } ymyl
        [few] { $edges } ymyl
        [many] { $edges } ymyl
       *[other] { $edges } ymyl
    }; { $strands }; { $validity }
a11y-sandbox = Blwch tywod { $on ->
        [true] ymlaen: mae'r offer Gwrthdroi a Thorri ar gael
       *[false] i ffwrdd
    }
a11y-flip = Croesiad { $n } { $on ->
        [true] wedi'i wrthdroi
       *[false] heb ei wrthdroi mwyach
    }; { $strands }
a11y-cut = { $on ->
        [true] Torrwyd llinyn
       *[false] Tynnwyd y toriad llinyn
    }; { $strands }
a11y-located-crossing = Dewiswyd croesiad { $n }
a11y-located-strand = Dewiswyd llinyn { $n }
a11y-playback-step = Cam { $n } o 8: { $title }

## Sandbox

sandbox = Blwch tywod
sandbox-toggle = Blwch tywod: Gwrthdroi a Thorri
    .tooltip = Datgloi gwrthdroadau fesul croesiad a therfyniadau; mae'r panel Dilysrwydd yn esbonio beth maen nhw'n ei wneud
sandbox-help = Mae Gwrthdroi'n troi un croesiad drosodd; mae Torri'n gorffen llinyn â therfyniad. Adroddir y ddau, ni waherddir yr un.
sandbox-keys = Bysellau: mae I yn gwrthdroi'r croesiad wrth y cyrchwr, mae U yn torri yno (graff rhydd: I ac X ar yr ymyl dan ffocws).
tool-flip = Gwrthdroi
    .touch = Tapiwch groesiad i newid pa linyn sy'n mynd dros y llall.
    .tooltip = Cliciwch groesiad i wrthdroi ei dros/dan (blwch tywod)
tool-cut = Torri
    .touch = Tapiwch linyn rhwng croesiadau i'w dorri. Tapiwch y toriad eto i'w dynnu.
    .tooltip = Cliciwch linyn rhwng croesiadau i'w orffen â therfyniad; cliciwch y toriad eto i'w dynnu (blwch tywod)

## Validity explanation

panel-validity = Dilysrwydd
validity-heading = Dilysrwydd
validity-aria-label = Dilysrwydd: { $validity }
validity-crossings = Croesiadau sy'n torri'r eiledu
validity-strands = Llinynnau agored
validity-chip-crossing = Croesiad { $n }
validity-chip-strand = Llinyn { $n }
validity-chip-odd = { $passes } o basiadau ar wahân
validity-fixes = Atgyweiriadau
fix-remove-flip = Tynnu'r gwrthdroad
fix-remove-all-flips = Tynnu pob gwrthdroad ({ $n })
fix-move-termination = Symud y terfyniad un pasiad
fix-make-plain = Gwneud y gwehyddiad yn blaen
validity-why-not-global-flip = Mae Troi'r cyfan drosodd yn gwrthdroi pob croesiad ar unwaith, felly mae'r croesiadau nad ydynt yn eiledu'n dal heb eiledu: ni all adfer yr eiledu. Tynnwch y gwrthdroadau, neu gwnewch y gwehyddiad yn blaen.
    .summary = Pam nad Troi'r cyfan drosodd?
explain-break-removal = Byddai tynnu'r toriad hwn yn { $delta ->
        [-1] uno dau linyn
        [1] hollti llinyn
       *[0] gadael y nifer heb newid
    }.

## Construction playback

playback-open = Ail-chwarae
    .tooltip = Ail-chwarae'r llunio: wyth cam Bain o'r dotiau i'r cwlwm gorffenedig
playback-title = Ail-chwarae'r llunio
playback-grid-only = Mae ail-chwarae'r llunio angen dyluniad grid.
playback-stage-aria = cam llunio
playback-step-of = Cam { $n } o 8: { $title }
playback-controls = Rheolyddion ail-chwarae
playback-play = Chwarae
playback-pause = Saib
playback-prev = Y cam blaenorol
playback-next = Y cam nesaf
playback-scrub = Cam
playback-speed = Cyflymder
playback-loop = Dolennu
playback-reduced = Mae lleihau symudiad ymlaen: defnyddiwch Y cam nesaf ac Y cam blaenorol.
construction-step-1 = Dotiau
construction-step-1-caption = Rhowch ddot cynradd ar bob cornel cell a dot eilaidd yng nghanol pob cell.
construction-step-2 = Croesliniau
construction-step-2-caption = Unwch ganol ochrau pob cell â chroesliniau 45°: diemwnt ym mhob cell.
construction-step-3 = Estyn
construction-step-3-caption = Estynnwch y croesliniau heibio ymyl y panel nes iddynt gwrdd mewn pwyntiau.
construction-step-4 = Cwsbiau
construction-step-4-caption = Unwch y pwyntiau â rhubanau o led cyson, gan ffurfio cwsbiau; mae'r cwsbiau i mewn i gorneli'n bigfain.
construction-step-5 = Dileu'r dotiau
construction-step-5-caption = Rhwbiwch y dotiau allan: dim ond y rhubanau sydd ar ôl.
construction-step-6 = Gwehyddu
construction-step-6-caption = Ym mhob croesiad torrwch ar draws un rhuban, gan eiledu dros a dan wrth fynd.
construction-step-7 = Glanhau
construction-step-7-caption = Tynnwch bob llinell ganllaw: dyma'r bleth.
construction-step-8 = Toriadau
construction-step-8-caption = Torrwch y bleth wrth y colynnau a ddewiswyd: mae pob llinyn yn troi'n ôl yn lle croesi.
