# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Stift und Touch, Unterlage, Ebenen, Kopieren und Einfügen,
# Überschreibungen je Element, polare und Gitter-Quellen, Deutsch. Begriffe nach GLOSSARY.md.

## Copy and paste

ui-edit = Bearbeiten
ui-copy = Kopieren
ui-cut = Ausschneiden
ui-paste = Einfügen
clip-selected = { $n ->
        [one] { $n } Drehpunkt oder Zelle ausgewählt
       *[other] { $n } Drehpunkte und Zellen ausgewählt
    }
clip-help = Wählen Sie Drehpunkte und Zellen mit dem Auswahlwerkzeug, dann Kopieren (Mod+C); Einfügen (Mod+V) setzt sie am Zeiger oder am Drehpunkt-Cursor ein, in diesem oder einem anderen Dokument.
clip-nothing = Nichts zu kopieren: Wählen Sie zuerst Drehpunkte oder Zellen.
clip-empty = Nichts einzufügen: Kopieren Sie zuerst einen Teil eines Entwurfs.
clip-family = Dieses Stück stammt aus einem Gitter anderer Form und kann hier nicht eingefügt werden.
clip-outside = Nichts von dem Stück landet dort auf dem Entwurf.
clip-no-pivots = Ein freier Graph hat keine Drehpunkte, auf die Brüche eingefügt werden könnten.
history-clip-cut = { $n ->
        [one] { $n } Element ausgeschnitten
       *[other] { $n } Elemente ausgeschnitten
    }
history-paste = { $n ->
        [one] { $n } Element eingefügt
       *[other] { $n } Elemente eingefügt
    }
a11y-copied = { $count ->
        [one] { $count } Element kopiert
       *[other] { $count } Elemente kopiert
    }
a11y-clip-cut = { $count ->
        [one] { $count } Element ausgeschnitten
       *[other] { $count } Elemente ausgeschnitten
    }; { $strands }
a11y-pasted = { $count ->
        [one] { $count } Element eingefügt
       *[other] { $count } Elemente eingefügt
    }; { $strands }

## Context menu (right-click; long press)

ctx-title = Aktionen hier
ctx-strand-colour = Strangfarbe…
ctx-clear-break = Diesen Bruch löschen
ctx-paste-here = Hier einfügen

## Layers

layers-title = Ebenen
layers-name = Ebene
layers-visible = Sichtbar
layers-locked = Gesperrt
layers-visible-of = { $layer } sichtbar
layers-locked-of = { $layer } gesperrt
layer-underlay = Unterlage
layer-knot = Knoten
layer-construction = Konstruktion
layer-guides = Hilfslinien
layer-locked-knot = Die Ebene Knoten ist gesperrt: Entsperren Sie sie unter Ebenen, um zu bearbeiten.
layer-locked-guides = Die Ebene Hilfslinien ist gesperrt: Entsperren Sie sie unter Ebenen, um Hilfslinien zu verschieben.
a11y-layer-shown = { $layer } eingeblendet
a11y-layer-hidden = { $layer } ausgeblendet
a11y-layer-locked = { $layer } gesperrt
a11y-layer-unlocked = { $layer } entsperrt

## Reference-image underlay

doc-import-underlay = Unterlage importieren…
underlay-import = Unterlage importieren…
underlay-reimport = Erneut importieren…
underlay-help = Ein PNG, JPEG oder SVG zum Nachzeichnen, unter den Knoten gelegt. Sie können ein Bild auch auf das Fenster ziehen. Es bleibt auf diesem Gerät und wird nie exportiert.
underlay-opacity = Deckkraft
underlay-adjust = Anpassen
    .tooltip = Bild ziehen zum Verschieben, eine Ecke zum Skalieren, den runden Griff zum Drehen (Umschalt: 15°-Schritte)
underlay-fit = An Entwurf anpassen
underlay-upright = Aufrecht
underlay-remove = Unterlage entfernen
underlay-stored = In der .knot-Datei gespeichert.
underlay-session-only = Über 1 MB: nur für diese Sitzung behalten. Die Datei merkt sich Name und Platzierung; importieren Sie es nach dem erneuten Öffnen noch einmal.
underlay-missing = „{ $name }“ war zu groß, um in der Datei gespeichert zu werden. Importieren Sie es erneut, um es zu sehen; es behält seine Platzierung.
underlay-too-large = „{ $name }“ hat { $mb } MB, mehr als die 1 MB, die in einer .knot-Datei gespeichert werden: Es bleibt nur für diese Sitzung.
underlay-unsupported = „{ $name }“ ist kein PNG-, JPEG- oder SVG-Bild.
underlay-privacy = Die Unterlage verlässt dieses Gerät nie und ist in keinem Export enthalten.
a11y-underlay-added = Unterlage „{ $name }“ unter den Knoten gelegt
a11y-underlay-removed = Unterlage entfernt

## Per-element Style overrides

inspector-title = Ausgewählter Strang
inspector-hint = Wählen Sie einen Strang (Auswahlwerkzeug, Rechtsklick oder langes Drücken), um ihm eine eigene Farbe zu geben.
inspector-strand = Strang { $n }, { $crossings ->
        [one] { $crossings } Kreuzung
       *[other] { $crossings } Kreuzungen
    }
inspector-fingerprint =
    .tooltip = Der Fingerabdruck des Strangs: Die Farbe ist darunter gespeichert und folgt dem Strang durch Bearbeitungen
inspector-orphans = { $n ->
        [one] { $n } Farbüberschreibung passt zu keinem Strang
       *[other] { $n } Farbüberschreibungen passen zu keinem Strang
    }
inspector-drop = Verwerfen
override-needs-per-strand = Strangfarben sind bei der Färbung „Je Strang“ oder „Eigene“ sichtbar.
history-strand-colour = Farbe von Strang { $n }
history-strand-colour-reset = Palettenfarbe für Strang { $n }
history-drop-orphans = Nicht zugeordnete Farbüberschreibungen verworfen
history-vertex-cusp = Spitze an Ecke { $n }
vertex-cusp = Spitze hier
vertex-cusp-default = Wie der Stil
vertex-cusp-note = Spitzen je Ecke sind noch nicht verfügbar. Die Szene verwendet die Spitze des Stils; ein gespeicherter Wert bleibt im Dokument erhalten.

## Polar and lattice Sources

doc-new-source = Neu: polar oder Gitter…
new-polar = Polar
new-lattice = Gitter
new-wrapped = Umlaufend
new-annulus = Kreisring
new-disc = Scheibe
new-rosette = Rosette
new-sectors = Sektoren
new-rings = Ringe
new-k = Ecken
new-triangle = Dreieck
new-hexagon = Sechseck
new-tilted = Gekipptes Raster
new-side = Punkte je Seite
new-radius = Radius
new-cylinder-around = Zylinder (links und rechts verbunden)
new-cylinder-up = Zylinder (oben und unten verbunden)
new-torus = Torus
new-create = Erstellen
new-err-range = Größen reichen von 1 bis 120 (mindestens 3 Sektoren).
new-err-whole-rings = Eine Scheibe oder Rosette braucht eine ganze Zahl von Ringen.
new-err-rosette-k = Eine Rosette braucht 3 oder mehr Ecken, die die Sektoren teilen.
new-err-core = Dieser Entwurf lässt sich nicht erstellen.
source-title = Quelle
source-annulus = Kreisring
source-disc = Scheibe
source-rosette = Rosette ({ $k } Ecken)
source-polar-size = { $kind }, { $sectors } Sektoren × { $rings } Ringe
source-triangle = Dreiecksgitter, { $size } Punkte je Seite
source-hexagon = Sechseckgitter, Radius { $size }
source-tilted = Gekipptes Raster { $size }
source-lattice = Gitter { $size }
source-cylinder = Zylinder { $size }
source-torus = Torus { $size }
source-other = Andere Quelle
source-polar-breaks = Ein horizontaler Bruch verläuft entlang des Rings, ein vertikaler entlang des Radius.
source-relative-breaks = Ein horizontaler Bruch verläuft entlang seiner Kante, ein vertikaler quer dazu.
source-wrapped-note = Abgerollt gezeichnet: Drehpunkte auf einer verbundenen Kante erscheinen auf beiden Seiten.
source-clear = Löschen
source-share-na = Kurzcodes gibt es nur für Rasterentwürfe — teilen Sie stattdessen die .knot-Datei.
source-show-pivots = Drehpunkte und Brüche zeigen
sym-polar-rot-label = Drehung
sym-polar-rot = { $k }-zählige Drehung
sym-polar-rot-off = Keine Drehung
sym-polar-mirror = An einem Radius spiegeln
sym-none-here = Auf diesem Gitter gibt es noch keine Symmetriewerkzeuge.
a11y-canvas-summary-source = { $source }; { $strands }; { $validity }
