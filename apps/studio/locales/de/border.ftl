# DRAFT — machine-assisted, awaiting native review
# Bordüren und Kapseln: Dokument ▸ Neu ▸ Bordüre, der
# Bordürenteil des Entwurfsbereichs, Kapselbibliothek und Platzierungen, Abschlüsse.

## Document ▸ New ▸ Border
doc-new-border = Neue Bordüre…
new-border = Bordüre
new-border-note = Eine Bordüre ist ein Streifen Flechtwerk entlang eines Pfads: ein Rapport, wiederholt, mit Eckrapporten an den Ecken. Polylinien und geschlossene Pfade werden nach „Erstellen“ auf der Zeichenfläche gezeichnet.
source-border = Bordüre { $kind }, { $repeats } Rapporte, { $corners ->
    [one] { $corners } Ecke
   *[other] { $corners } Ecken
}

## Path
border-title = Bordüre
border-path = Pfad
border-path-straight = Gerade
border-path-rectangle = Rechteck
border-path-polyline = Polylinie
border-path-closed = Geschlossener Pfad
border-length = Länge (Zellen)
border-rect-w = Breite (Zellen)
border-rect-h = Höhe (Zellen)
border-path-length = Mittellinie { $cells } Zellen = { $mm } mm
border-points = { $n ->
    [one] { $n } Punkt, auf der Zeichenfläche gezeichnet
   *[other] { $n } Punkte, auf der Zeichenfläche gezeichnet
}
border-draw-note = Klicken Sie nach „Erstellen“ Punkte auf die Zeichenfläche; Eingabe schließt ab.
border-draw-help = Klicken, um einen Punkt hinzuzufügen (rastet auf halbe Zellen ein); den ersten Punkt eines geschlossenen Pfads anklicken, Eingabe drücken oder Rechtsklick zum Abschließen; Rücktaste entfernt den letzten Punkt; Esc behält den alten Pfad.
border-drawing = Pfad wird gezeichnet: { $n ->
    [one] { $n } Punkt
   *[other] { $n } Punkte
}
border-path-finish = Pfad abschließen
border-path-undo = Letzten Punkt entfernen
border-path-cancel = Abbrechen
border-redraw = Pfad auf der Zeichenfläche neu zeichnen

## Unit and Corner unit
border-unit = Rapport
border-unit-source = Der Rapport ist
border-unit-inline = ein hier bearbeitetes Raster
border-unit-capsule = Kapsel „{ $id }“
border-unit-cols = Rapportlänge (Zellen)
border-unit-rows = Bordürenbreite (Zellen)
border-unit-editor = Rapport: Klicken Sie auf einen Drehpunkt, um seinen Bruch zu wechseln
border-corner-editor = Eckrapport: Klicken Sie auf einen Drehpunkt, um seinen Bruch zu wechseln
border-unit-note = Das Bruchwerkzeug auf der Zeichenfläche bearbeitet den Rapport über jede Wiederholung: Jede Wiederholung ändert sich mit.
border-unit-clear = Löschen
border-mask-mode = Zellen maskieren
border-cell-aria = Zeile { $row }, Spalte { $col }: { $masked ->
    [true] maskiert
   *[false] aktiv
}
border-pivot-aria = Zeile { $row }, Spalte { $col }: { $brk }
border-corner = Eckstil
border-corner-plait = Geflecht
border-corner-mitre = Gehrung
border-corner-bend = Biegung
border-corner-unit = Eckrapport
border-corners = { $n ->
    [0] Keine Eckrapporte auf diesem Pfad.
    [one] { $n } Eckrapport auf diesem Pfad.
   *[other] { $n } Eckrapporte auf diesem Pfad.
}

## Fit and repeats
border-fit = Einpassen
border-fit-policy = Einpassregel
border-fit-stretch = Rapporte dehnen
border-fit-spacer = Rapporte beibehalten, Zwischenstück lassen
border-fit-exact = Nur exakte Füllungen
border-fit-tolerance = Toleranz (%)
border-fit-current = Jetzt { $n } Rapporte, um { $stretch } % gedehnt.
border-fit-candidates = Kandidaten
border-fit-auto = Beste Lösung (automatisch)
border-fit-row = { $repeats } Rapporte, Dehnung { $stretch } %: ein Rapport { $unit } mm von { $length } mm
border-repeats = Wiederholungen
border-ends = Offene Enden
border-end-start = Anfang
border-end-end = Ende
border-ends-note = Ohne Abschluss kehren die Stränge am Ende um.

## Terminations
termination-none = Keiner (umkehren)
termination-point = Spitzes Ende
termination-loop = Schlaufe
termination-merge = Zusammenführung
termination-zoomorph = Zoomorph
termination-glyph = Glyph

## Errors
border-err-range = Größen müssen für den Rapport zwischen 1 und 24 Zellen liegen und für den Pfad positiv sein.
border-err-points = Zeichnen Sie mindestens zwei Punkte (drei für einen geschlossenen Pfad).
border-err-core = Diese Bordüre lässt sich nicht erstellen: { $msg }

## History
history-border-path = Bordürenpfad geändert
history-border-unit-size = Rapportgröße auf { $cols } × { $rows } geändert
history-border-unit-source = Quelle des Rapports geändert
history-border-corner = Eckstil: { $corner ->
    [plait] Geflecht
    [mitre] Gehrung
    [bend] Biegung
   *[unit] Eckrapport
}
history-border-fit = Einpassregel geändert
history-border-repeats = { $n ->
    [0] Wiederholungen: beste Lösung
   *[other] Wiederholungen: { $n }
}
history-border-end = Bordürenende geändert
history-border-unit = Bruch im Rapport geändert
history-border-mask = Maske im Rapport geändert
history-border-clear = Rapport geleert

## Announcements
a11y-path-started = Bordürenpfad wird gezeichnet: Klicken Sie Punkte auf die Zeichenfläche, Eingabe schließt ab.
a11y-path-point = { $n ->
    [one] { $n } Punkt
   *[other] { $n } Punkte
}
a11y-path-cancelled = Zeichnen des Pfads abgebrochen; die Bordüre behält ihren Pfad.
border-unit-to-capsule = Rapport als Kapsel speichern

## Capsules
capsule-title = Kapseln
capsule-make = Kapsel aus Auswahl erstellen
    .tooltip = Die ausgewählten Zellen werden mit ihren Brüchen zu einer Kapsel; ihre Anschlüsse sind die Seiten, die mehr dem Raster oder einem offenen Rand zugewandt sind
capsule-make-help = Wählen Sie Zellen mit dem Auswahlwerkzeug, um daraus eine Kapsel zu machen.
capsule-library = Kapselbibliothek
capsule-library-empty = Noch keine Kapseln in diesem Dokument.
capsule-thumb-alt = Kapsel „{ $id }“
capsule-rename = Name der Kapsel „{ $id }“
capsule-size = { $cols } × { $rows } Zellen, { $ports ->
    [one] { $ports } Anschluss
   *[other] { $ports } Anschlüsse
}
capsule-place = Platzieren
capsule-delete = Löschen
capsule-placing = „{ $id }“ wird platziert
capsule-placing-help = Über die Zeichenfläche bewegen und klicken, um sie zu platzieren; ihre Anschlüsse verbinden sich mit den Strangenden des offenen Rasterrands (oder einer anderen Kapsel), die sie berühren. R dreht, M spiegelt, Esc oder Rechtsklick beendet.
capsule-turn = Um 90° drehen
capsule-mirror = Spiegeln
capsule-placements = Platzierte Kapseln
capsule-placement = „{ $id }“ in Zeile { $row }, Spalte { $col }, { $deg }°{ $mirror ->
    [true] , gespiegelt
   *[false] {""}
}
capsule-move-left = Eine Zelle nach links
capsule-move-up = Eine Zelle nach oben
capsule-move-down = Eine Zelle nach unten
capsule-move-right = Eine Zelle nach rechts
capsule-remove = Entfernen
capsule-ports = Anschlüsse: { $joined } von { $ports } verbunden
capsule-port-join = Wie Anschluss { $port } verbunden ist
capsule-join-straight = Durchgehend (Stränge laufen durch)
capsule-join-sealed = Verschlossen (eine Wand)
capsule-port-open = nicht verbunden: läuft hinaus
capsule-turned-over = Diese Platzierung ist gespiegelt, daher ist ihr Geflecht das umgedrehte Bild.
capsule-err-grid = Kapseln werden aus Rasterentwürfen erstellt und in sie platziert.
capsule-err-empty = Wählen Sie zuerst einige Zellen.
capsule-err-id = Dieser Name ist leer oder schon vergeben.
capsule-err-in-use = Die Bordüre verwendet diese Kapsel als Rapport.
capsule-err-unknown = Keine solche Kapsel.
capsule-err-core = Die Kapsel kann dort nicht hin: { $msg }

## History (Capsules)
history-capsule-make = Kapsel „{ $id }“ erstellt
history-capsule-rename = Kapsel umbenannt in „{ $id }“
history-capsule-delete = Kapsel „{ $id }“ gelöscht
history-capsule-place = Kapsel „{ $id }“ platziert
history-capsule-turn = Platzierte Kapsel gedreht
history-capsule-mirror = Platzierte Kapsel gespiegelt
history-capsule-move = Platzierte Kapsel verschoben
history-capsule-remove = Platzierte Kapsel entfernt
history-capsule-join = Anschlussverbindung geändert

## Announcements (Capsules)
a11y-capsule-placing = Kapsel wird platziert: auf die Zeichenfläche klicken, R dreht, M spiegelt, Esc beendet.

## The Cut tool's Terminations (sandbox)
cut-kind = Das Schneidewerkzeug erzeugt
cut-zoomorph-note = Beide Enden des Schnitts erhalten das Glyph, an die Bandbreite angepasst und aufrecht gehalten; Spiegeln dreht es um. Musterpakete bringen eigene Köpfe mit (heads/*.json).
cut-merge-first = Zusammenführen: Klicken Sie das erste Ende an.
cut-merge-second = Zusammenführen: Klicken Sie jetzt das zweite Ende an (das erste erneut anklicken bricht ab).
cut-refused = Dieser Abschluss wird abgelehnt: { $msg }
history-termination = { $kind ->
    [loop] Abschluss Schlaufe hinzugefügt
    [merge] Abschluss Zusammenführung hinzugefügt
    [zoomorph] Abschluss Zoomorph hinzugefügt
   *[other] Abschluss hinzugefügt
}
a11y-termination = { $kind ->
    [loop] Abschluss Schlaufe hinzugefügt
    [merge] Enden zusammengeführt
    [zoomorph] Abschluss Zoomorph hinzugefügt
   *[other] Abschluss hinzugefügt
}; { $strands }
a11y-merge-first = Erstes Ende gewählt; klicken Sie das zweite Ende an, um sie zusammenzuführen.
a11y-merge-cancelled = Zusammenführen abgebrochen.

## Polar and lattice resize
history-resize-source = Größe auf { $a } × { $b } geändert
