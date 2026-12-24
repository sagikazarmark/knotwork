# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Erklärungen (Fakten), Deutsch. Übersetzt aus den
# normativen englischen Vorlagen; ggT = größter gemeinsamer Teiler. Die
# Parameter sind Rohwerte: ganze Zahlen, halbe Werte als Text („6½“),
# Schlüssel (`$break`: horizontal | vertical; `$state`: wall-along |
# wall-across; `$edge_dir`: horizontal | vertical; `$parity`: even | odd;
# Wahrheitswerte `true` | `false`). Die Zeilen, die auf Arbeitsblätter kommen
# (Geflecht-ggT, Parität, Zählungen), verwenden kein ß (Strichschrift).

fact-grid-size = { $cols } × { $rows } Zellen ({ $cols } Spalten, { $rows } Zeilen): primäre Punkte { $primary }, sekundäre Punkte { $secondary }, Drehpunkte { $pivots }.
fact-strands-plait = Ein Geflecht aus { $p } × { $q } Zellen hat ggT({ $p }, { $q }) = { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-annulus = Ein Kreisring aus { $p } Ringen × { $q } Sektoren hat ggT(2·{ $p }, { $q }) = ggT({ $twop }, { $q }) = { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-frame = Ein Rahmen aus { $p } × { $q } Zellen, Breite { $n }, hat 2·ggT(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-frame-half = Ein Rahmen aus { $p } × { $q } Zellen, Breite { $n }, hat ggT(|{ $p } − { $q }|, 2·{ $n }) = { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-lshape = Eine L-Form aus { $p } × { $q } Zellen, Breite { $n }, hat ggT(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-triangle = Ein Dreieck mit { $p } Ecken pro Seite hat ⌊({ $p } + 1)/2⌋ = { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-observed = Dieser Knoten hat { $value } { $value ->
        [one] Strang
       *[other] Stränge
    }.
fact-strands-observed-plait = Ohne { $breaks ->
        [one] diesen Bruch
       *[other] diese { $breaks } Brüche
    } hätte das Geflecht { $plait ->
        [one] { $plait } Strang
       *[other] { $plait } Stränge
    }.
fact-crossings = Kreuzungen: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Kreuzungen: { $value }.
fact-regions = Felder: { $value } — { $at_centres } um Zellmitten und { $at_corners } um Eckpunkte. Sie lassen sich wie ein Schachbrett mit zwei Farben färben.
fact-parity-holds = Paritätsprobe: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Jeder Bruch hier ändert die Zahl der Stränge um genau eins.
fact-parity-holds-sr = Paritätsprobe: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] stimmt
       *[false] stimmt nicht
    }. Jeder Bruch hier ändert die Zahl der Stränge um genau eins.
fact-parity-na = Die Paritätsregel gilt nicht: Einige Brüche verlaufen entlang ihrer Kante (Wand längs), daher kann ein Umschalten die Zahl unverändert lassen.
fact-max-strands = Höchstens { $p }·{ $q } = { $value } Stränge kann ein Raster aus { $p } × { $q } haben: ein Ring in jeder Zelle.
fact-monolinear-budget = Um von ggT = { $k } zu einem einzigen Strang zu kommen, brauchen Sie mindestens { $min } und nie mehr als { $max } Brüche.
fact-alternation-theorem = Jeder geschlossene Knoten, der nur aus Kreuzungen besteht, alterniert: Jeder obere Durchgang wird lokal aus dem Schachbrett gewählt, global kann also nichts schiefgehen.
fact-pass-over-grid = Dieser Drehpunkt liegt in einer { $parity ->
        [even] geraden
       *[odd] ungeraden
    } Spalte, daher liegt der Durchgang { $diag } oben.
fact-pass-over-region = Dieser Durchgang liegt oben, weil das Feld links von ihm schattiert ist.
fact-pass-over-global-flip = „Alles umkehren“ ist ein, daher ist die Über/unter-Regel überall umgekehrt.
fact-pass-flipped = Diese Kreuzung trägt eine Umkehrung, daher ist ihr oberer Durchgang das Gegenteil der Regel.
fact-break-mapping = Ein { $break ->
        [horizontal] horizontaler Bruch
       *[vertical] vertikaler Bruch
    } wird hier zu { $state ->
        [wall-along] Wand längs
       *[wall-across] Wand quer
    }, weil die Kante, auf der er sitzt, { $edge_dir ->
        [horizontal] horizontal
       *[vertical] vertikal
    } verläuft.
fact-break-merge = Dieser Bruch hat zwei Stränge zu einem verbunden (−1).
fact-break-split = Dieser Bruch hat einen Strang in zwei geteilt (+1).
fact-break-none = Dieser Bruch hat einen Strang umgeleitet, ohne die Zahl zu ändern (0).
fact-break-predict = Ein { $break ->
        [horizontal] horizontaler Bruch
       *[vertical] vertikaler Bruch
    } hier würde { $delta ->
        [-1] zwei Stränge verbinden
        [1] einen Strang teilen
       *[0] die Zahl nicht ändern
    }.
fact-validity-alternating = Alternierend: Jeder Strang verläuft ringsum über, unter, über, unter.
fact-validity-flip = Nicht alternierend: { $count ->
        [one] { $count } Kreuzung trägt
       *[other] { $count } Kreuzungen tragen
    } eine Umkehrung, daher geht ein Strang dort zweimal über (oder zweimal unter).
fact-validity-free = Nicht alternierend: Das Geflecht ist an { $count ->
        [one] { $count } Kreuzung
       *[other] { $count } Kreuzungen
    } von Hand festgelegt.
fact-validity-open = Offen: { $count ->
        [one] { $count } Strang endet
       *[other] { $count } Stränge enden
    } an Abschlüssen, statt sich zu schließen.
fact-validity-termination-parity = Die beiden Enden von Strang { $strand } liegen { $passes } Durchgänge auseinander — eine ungerade Zahl —, daher kann er nicht alternieren. Verschieben Sie ein Ende um einen Durchgang.
fact-symmetry-reversing = Spiegelsymmetrie kopiert die Brüche, aber das Geflecht kommt umgedreht heraus, nicht gespiegelt. Verwenden Sie „Alles umkehren“ für die andere Händigkeit.
fact-symmetry-preserving = Drehung und Verschiebung kopieren die Brüche und das Geflecht exakt.
fact-known-knot = Das ist { $name ->
        [solomons-knot] der Salomonsknoten
        [trefoil] der Kleeblattknoten
        [borromean-rings] die Borromäischen Ringe
       *[seven-four] der Knoten 7₄
    }.
fact-strand-detail = Strang { $index }: { $passes } Durchgänge ({ $over } oben, { $under } unten), { $closed ->
        [true] geschlossen
       *[false] offen
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher & Mellor 2004, Satz { $theorem }
source-gross-tucker = Gross & Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = von Knotwork hergeleitet
explain-show-maths = Mathematik zeigen

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } Zellen
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n ->
        [one] { $n } Kreuzung
       *[other] { $n } Kreuzungen
    }
count-regions = { $n ->
        [one] { $n } Feld
       *[other] { $n } Felder
    }
