# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — akadálymentesítési szövegek, magyar. A `$strands` egy
# kész `status-strands` kifejezés („2 szál”).

## Canvas

canvas-aria = csomószerkesztő
canvas-empty = Még nincs mit rajzolni
canvas-updating = Frissítés…
a11y-canvas-summary = { $cols } × { $rows } rács; { $strands }; { $validity }
a11y-cursor-grid = Forgáspont-kurzor
a11y-canvas-help = A nyílbillentyűk mozgatják a forgáspont-kurzort; a szóköz vagy az Enter váltja a törését; H és V beállít, Delete töröl; F6 a panelek között lép.

## Live-region messages

a11y-cursor = { $row }. sor, { $col }. oszlop: { $brk }
a11y-pivot = { $row }. sor, { $col }. oszlop: { $brk }; { $strands }
a11y-pivot-announce = { $r }. sor, { $c }. oszlop: { $state ->
        [none] nincs törés
        [horizontal] vízszintes törés
       *[vertical] függőleges törés
    }; szálak: { $n }
a11y-painted = { $count } törés festve; { $strands }
a11y-mask = { $count } cella változott; { $strands }
a11y-symmetry = { $count } forgáspont írva ({ $op }); { $strands }
a11y-edge = A rács széle
a11y-undo = Visszavonva: { $label }; { $strands }
a11y-redo = Újra végrehajtva: { $label }; { $strands }
a11y-view = Nézet: { $view }
a11y-zoom = Nagyítás: { $pct } százalék
a11y-flip-offer = A tükrözés átfordította a szövést. Az F billentyű alkalmazza a teljes átfordítást.
a11y-resized = A rács új mérete { $cols } × { $rows }; { $strands }
a11y-join = Szálak összekötése: { $before } helyett { $after }
a11y-validity = A szövés mostantól { $validity ->
        [alternating] váltakozó
        [non-alternating] nem váltakozó
        [non-alternating-open] nem váltakozó és nyitott
       *[open] nyitott
    }
a11y-tool = Eszköz: { $tool }
a11y-symmetry-on = { $op } be
a11y-symmetry-off = { $op } ki

## Shell regions cycled by F6

a11y-region-canvas = Vászon
