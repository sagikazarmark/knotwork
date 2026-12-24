# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Texte für die Barrierefreiheit, Deutsch. `$strands` ist ein
# fertiger `status-strands`-Ausdruck („2 Stränge“).

## Canvas

canvas-aria = Knoten-Editor
canvas-empty = Noch nichts zu zeichnen
canvas-updating = Wird aktualisiert…
a11y-canvas-summary = Raster { $cols } mal { $rows }; { $strands }; { $validity }
a11y-cursor-grid = Drehpunkt-Cursor
a11y-canvas-help = Pfeiltasten bewegen den Drehpunkt-Cursor; Leertaste oder Eingabe wechselt seinen Bruch; H und V setzen, Entf löscht; F6 wechselt zwischen den Bereichen.

## Live-region messages

a11y-cursor = Zeile { $row }, Spalte { $col }: { $brk }
a11y-pivot = Zeile { $row }, Spalte { $col }: { $brk }; { $strands }
# Beschreibung des Drehpunkt-Cursors, auch Text der Rasterzelle.
a11y-pivot-announce = Zeile { $r }, Spalte { $c }: { $state ->
        [none] kein Bruch
        [horizontal] horizontaler Bruch
       *[vertical] vertikaler Bruch
    }; Stränge: { $n }
a11y-painted = Brüche gemalt: { $count }; { $strands }
a11y-mask = Zellen geändert: { $count }; { $strands }
a11y-symmetry = Drehpunkte durch { $op } geschrieben: { $count }; { $strands }
a11y-edge = Rand des Rasters
a11y-undo = Rückgängig: { $label }; { $strands }
a11y-redo = Wiederholt: { $label }; { $strands }
a11y-view = Ansicht: { $view }
a11y-zoom = Zoom { $pct } Prozent
a11y-flip-offer = Der Spiegel hat das Geflecht umgedreht. Drücken Sie F, um alles umzukehren.
a11y-resized = Rastergröße auf { $cols } mal { $rows } geändert; { $strands }
a11y-join = Stränge verbinden: { $before } zu { $after }
a11y-validity = Das Geflecht ist jetzt { $validity ->
        [alternating] alternierend
        [non-alternating] nicht alternierend
        [non-alternating-open] nicht alternierend, offen
       *[open] offen
    }
a11y-tool = Werkzeug: { $tool }
a11y-symmetry-on = { $op } ein
a11y-symmetry-off = { $op } aus

## Shell regions cycled by F6

a11y-region-canvas = Zeichenfläche
