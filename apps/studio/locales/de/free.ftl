# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — freier Graph, Sandkasten, Erklärung der Gültigkeit und Wiedergabe
# der Konstruktion, Deutsch. Begriffe nach
# GLOSSARY.md. `$state` ist ein Kantenzustand: cross | flip | wall-along | wall-across.

## Free-graph tools

tool-add-vertex = Ecke hinzufügen
    .touch = Tippen Sie auf eine freie Stelle, um eine Ecke zu setzen.
    .tooltip = Auf eine leere Stelle klicken, um eine Ecke zu setzen (V)
tool-edge-chain = Kantenzug
    .touch = Tippen Sie zum Verbinden auf Ecken oder für eine neue Ecke auf eine freie Stelle. Tippen Sie zum Abschluss auf „Kantenzug beenden“.
    .tooltip = Ecken nacheinander anklicken, um Kanten zu zeichnen; auf eine leere Stelle klicken für eine neue Ecke; Esc beendet den Kantenzug (E)
tool-edge-state = Kantenzustand
    .touch = Tippen Sie auf eine Kante, um ihren Zustand zu wechseln.
    .tooltip = Eine Kante anklicken, um ihren Zustand zu wechseln: Kreuzen, Wand längs, Wand quer (im Sandkasten auch Umkehren); Umschalt kehrt die Reihenfolge um (T)
tool-move = Verschieben
    .touch = Ziehen Sie eine Ecke an die gewünschte Stelle.
    .tooltip = Eine Ecke ziehen; Pfeiltasten verschieben die fokussierte Ecke um 1 mm, mit Umschalt um 10 mm (O)
tool-pin = Fixieren
    .touch = Tippen Sie auf eine Ecke, um sie zu fixieren oder zu lösen. Fixierte Ecken bleiben beim Entspannen an ihrem Platz.
    .tooltip = Eine Ecke anklicken, um sie zu fixieren, damit Entspannen sie an ihrem Platz lässt (K)
free-panel = Freier Graph
free-counts = { $vertices ->
        [one] { $vertices } Ecke
       *[other] { $vertices } Ecken
    }, { $edges ->
        [one] { $edges } Kante
       *[other] { $edges } Kanten
    }
free-relax = Entspannen
    .tooltip = Die nicht fixierten Ecken gleichmäßig verteilen, ohne den Knoten zu ändern (Umschalt+R)
free-snap = Auf 5 mm einrasten
free-show-graph = Graph zeigen
free-pin = Ecke fixieren
free-unpin = Ecke lösen
free-delete = Löschen
free-end-chain = Kantenzug beenden
free-focus-none = Nichts im Fokus — drücken Sie ] für die erste Ecke.
free-focus-vertex = Im Fokus: Ecke { $n }
free-focus-edge = Im Fokus: Kante { $n }
free-keys = Tasten
free-keys-help = ] und [ bewegen den Fokus zwischen Ecken und Kanten; Eingabe wendet das Werkzeug an; A fügt eine Ecke in der Mitte hinzu; C verbindet die fokussierte Ecke mit dem Kantenzug; Pfeiltasten verschieben eine Ecke; Entf löscht; Umschalt+R entspannt; Rechtsklick löscht.
free-refuse-crosses = Nicht gezeichnet: Die Kante würde eine andere Kante kreuzen. Knotwork Studio braucht eine ebene Zeichnung.
free-refuse-through-vertex = Nicht gezeichnet: Eine Kante würde durch eine Ecke laufen.
free-refuse-too-close = Nicht gesetzt: zu nah an einer anderen Ecke.
free-refuse-loop = Nicht gezeichnet: Eine Kante braucht zwei verschiedene Ecken.
free-refuse-parallel = Nicht gezeichnet: Diese beiden Ecken haben schon drei Kanten.
free-refuse-missing = Diese Ecke oder Kante gibt es nicht mehr.
free-refuse-relax = Entspannen würde Kanten kreuzen lassen oder den Knoten ändern; nichts wurde bewegt. Fixieren oder verschieben Sie zuerst eine Ecke.
status-free-vertex = Ecke { $n }{ $pinned ->
        [true] {" "}(fixiert)
       *[false] {""}
    }
status-free-edge = Kante { $n } · { $state ->
        [cross] Kreuzen
        [flip] Umkehren
        [wall-along] Wand längs
       *[wall-across] Wand quer
    }

## History labels

history-free-add-vertex = Ecke { $n } hinzugefügt
history-free-add-edge = Kante von Ecke { $a } zu Ecke { $b }
history-free-state = Kante { $n }: { $state ->
        [cross] Kreuzen
        [flip] Umkehren
        [wall-along] Wand längs
       *[wall-across] Wand quer
    }
history-free-move = Ecke { $n } verschoben
history-free-pin = Ecke { $n } { $pinned ->
        [true] fixiert
       *[false] gelöst
    }
history-free-delete-vertex = Ecke { $n } gelöscht
history-free-delete-edge = Kante { $n } gelöscht
history-free-relax = { $n ->
        [one] { $n } Ecke entspannt
       *[other] { $n } Ecken entspannt
    }
history-flip = { $on ->
        [true] Umkehrung
       *[false] Umkehrung entfernt
    } an Kreuzung { $n }
history-cut = { $on ->
        [true] Strang geschnitten
       *[false] Schnitt entfernt
    }
history-fix-remove-flip = Umkehrung an Kreuzung { $n } entfernen
history-fix-remove-all-flips = Alle Umkehrungen entfernen
history-fix-move-termination = Abschluss um einen Durchgang verschieben (Strang { $n })
history-fix-make-plain = Geflecht schlicht machen

## Announcements

a11y-free-vertex = Ecke { $n } hinzugefügt; { $strands }
a11y-free-edge = Kante von Ecke { $a } zu Ecke { $b }; { $strands }
a11y-free-state = Kante { $n }: { $state ->
        [cross] Kreuzen
        [flip] Umkehren
        [wall-along] Wand längs
       *[wall-across] Wand quer
    }; { $strands }
a11y-free-moved = Ecke { $n } verschoben; { $strands }
a11y-free-pin = Ecke { $n } { $pinned ->
        [true] fixiert
       *[false] gelöst
    }
a11y-free-deleted-vertex = Ecke { $n } gelöscht; { $strands }
a11y-free-deleted-edge = Kante { $n } gelöscht; { $strands }
a11y-free-chain-start = Kantenzug ab Ecke { $n }; wählen Sie die nächste Ecke
a11y-free-chain-end = Kantenzug beendet
a11y-free-focus-vertex = Ecke { $n }, { $degree ->
        [one] { $degree } Kante
       *[other] { $degree } Kanten
    }{ $pinned ->
        [true] , fixiert
       *[false] {""}
    }
a11y-free-focus-edge = Kante { $n } von Ecke { $a } zu Ecke { $b }: { $state ->
        [cross] Kreuzen
        [flip] Umkehren
        [wall-along] Wand längs
       *[wall-across] Wand quer
    }
a11y-free-no-focus = Freier Graph: nichts im Fokus
a11y-free-relaxed = { $n ->
        [one] { $n } Ecke entspannt
       *[other] { $n } Ecken entspannt
    }; { $strands }
a11y-free-relax-none = Entspannen: nichts zu bewegen
a11y-canvas-summary-free = Freier Graph, { $vertices ->
        [one] { $vertices } Ecke
       *[other] { $vertices } Ecken
    }, { $edges ->
        [one] { $edges } Kante
       *[other] { $edges } Kanten
    }; { $strands }; { $validity }
a11y-sandbox = Sandkasten { $on ->
        [true] ein: Werkzeuge Umkehren und Schneiden verfügbar
       *[false] aus
    }
a11y-flip = Kreuzung { $n } { $on ->
        [true] umgekehrt
       *[false] nicht mehr umgekehrt
    }; { $strands }
a11y-cut = { $on ->
        [true] Strang geschnitten
       *[false] Schnitt entfernt
    }; { $strands }
a11y-located-crossing = Kreuzung { $n } ausgewählt
a11y-located-strand = Strang { $n } ausgewählt
a11y-playback-step = Schritt { $n } von 8: { $title }

## Sandbox

sandbox = Sandkasten
sandbox-toggle = Sandkasten: Umkehren und Schneiden
    .tooltip = Umkehrungen einzelner Kreuzungen und Abschlüsse freischalten; der Bereich Gültigkeit erklärt, was sie bewirken
sandbox-help = Umkehren dreht eine Kreuzung um; Schneiden beendet einen Strang mit einem Abschluss. Beides wird gemeldet, nie verboten.
sandbox-keys = Tasten: I kehrt die Kreuzung am Cursor um, U schneidet dort (freier Graph: I und X an der fokussierten Kante).
tool-flip = Umkehren
    .touch = Auf eine Kreuzung tippen, um zu wechseln, welcher Strang oben liegt.
    .tooltip = Auf eine Kreuzung klicken, um ihr Über/unter umzukehren (Sandkasten)
tool-cut = Schneiden
    .touch = Zum Schneiden zwischen zwei Kreuzungen auf einen Strang tippen. Erneut auf den Schnitt tippen, um ihn zu entfernen.
    .tooltip = Einen Strang zwischen Kreuzungen anklicken, um ihn mit einem Abschluss zu beenden; den Schnitt erneut anklicken, um ihn zu entfernen (Sandkasten)

## Validity explanation

panel-validity = Gültigkeit
validity-heading = Gültigkeit
validity-aria-label = Gültigkeit: { $validity }
validity-crossings = Kreuzungen, die das Alternieren brechen
validity-strands = Offene Stränge
validity-chip-crossing = Kreuzung { $n }
validity-chip-strand = Strang { $n }
validity-chip-odd = { $passes } Durchgänge auseinander
validity-fixes = Korrekturen
fix-remove-flip = Umkehrung entfernen
fix-remove-all-flips = Alle Umkehrungen entfernen ({ $n })
fix-move-termination = Abschluss um einen Durchgang verschieben
fix-make-plain = Geflecht schlicht machen
validity-why-not-global-flip = „Alles umkehren“ kehrt jede Kreuzung auf einmal um, daher alternieren die nicht alternierenden Kreuzungen weiterhin nicht: Es kann das Alternieren nicht wiederherstellen. Entfernen Sie die Umkehrungen oder machen Sie das Geflecht schlicht.
    .summary = Warum nicht „Alles umkehren“?
explain-break-removal = Das Entfernen dieses Bruchs würde { $delta ->
        [-1] zwei Stränge verbinden
        [1] einen Strang teilen
       *[0] die Zahl nicht ändern
    }.

## Construction playback

playback-open = Wiedergabe
    .tooltip = Wiedergabe der Konstruktion: Bains acht Schritte von den Punkten zum fertigen Knoten
playback-title = Wiedergabe der Konstruktion
playback-grid-only = Die Wiedergabe der Konstruktion braucht einen Rasterentwurf.
playback-stage-aria = Konstruktionsschritt
playback-step-of = Schritt { $n } von 8: { $title }
playback-controls = Wiedergabesteuerung
playback-play = Abspielen
playback-pause = Pause
playback-prev = Vorheriger Schritt
playback-next = Nächster Schritt
playback-scrub = Schritt
playback-speed = Tempo
playback-loop = Wiederholen
playback-reduced = Weniger Bewegung ist eingeschaltet: Verwenden Sie Nächster und Vorheriger Schritt.
construction-step-1 = Punkte
construction-step-1-caption = Setze einen primären Punkt an jede Zellecke und einen sekundären Punkt in jede Zellmitte.
construction-step-2 = Diagonalen
construction-step-2-caption = Verbinde die Seitenmitten jeder Zelle mit 45°-Diagonalen: eine Raute in jeder Zelle.
construction-step-3 = Verlängern
construction-step-3-caption = Verlängere die Diagonalen über den Rand des Feldes hinaus, bis sie sich in Spitzen treffen.
construction-step-4 = Spitzen
construction-step-4-caption = Verbinde die Punkte mit Bändern gleicher Breite und forme dabei Spitzen; Spitzen in die Ecken laufen spitz zu.
construction-step-5 = Punkte radieren
construction-step-5-caption = Radiere die Punkte weg: Nur die Bänder bleiben.
construction-step-6 = Flechten
construction-step-6-caption = Unterbrich an jeder Kreuzung ein Band, abwechselnd über und unter.
construction-step-7 = Säubern
construction-step-7-caption = Entferne alle Hilfslinien: Das ist das Geflecht.
construction-step-8 = Brüche
construction-step-8-caption = Brich das Geflecht an den gewählten Drehpunkten: Jeder Strang kehrt dort um, statt zu kreuzen.
