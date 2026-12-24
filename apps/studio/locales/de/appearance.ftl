# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Stilbereich, Ansichtswahl, Export- und Druckdialog (de).
# Begriffe nach locales/de/GLOSSARY.md.

## quantity input

qty-err-empty = Geben Sie einen Wert ein.
qty-err-number = „{ $input }“ ist keine Zahl.
qty-err-unit-required = Fügen Sie eine Einheit hinzu: mm oder Zoll.
qty-err-unknown-unit = Unbekannte Einheit „{ $unit }“.
qty-err-unit-not-allowed = { $unit } ist hier nicht vorgesehen.
qty-err-positive = Muss größer als 0 sein.
qty-kept = Der letzte gültige Wert bleibt erhalten.
qty-unit-of = Einheit von { $field }
unit-mm = mm
unit-cm = cm
unit-in = Zoll
unit-cell = Zelle
unit-edge = Kante
unit-width = ×Breite
unit-stitch = Stich
# Kürzel nach einer getippten Zahl (der Parser liest die aller Sprachen).
unit-sfx-mm = mm
unit-sfx-cm = cm
unit-sfx-in = Zoll
unit-sfx-cell = Zelle
unit-sfx-width = ×B
unit-sfx-stitch = St.

## Style panel

style-width = Breite
style-gap = Lücke
style-cell = Zellgröße
style-family = Kurvenfamilie
family-auto = Auto (Tangenten-Bézier)
family-tangent-bezier = Tangenten-Bézier
family-arc-line = Bogen und Gerade
family-biarc = Kreisbögen (Biarc)
style-meta-offset = Wendeversatz
style-meta-offset-auto = Auto
style-meta-offset-hint = Wie weit der Wendepunkt von der Wandmitte entfernt liegt, als Anteil der Kante: kleiner greift tiefer in den Bruch und macht größere Schleifen; größer ist flacher. Auto: ¼ bei Tangenten-Bézier, 0,29 bei Kreisbögen.
style-slide = Kreuzungsversatz
style-slide-hint = Wo jede Kreuzung auf ihrer Zellkante liegt, als Anteil der Kante vom Eckpunkt gerader Parität aus: ½ ist der Drehpunkt. Unter ½ werden die Löcher um diese Punkte kleiner und die Schleifen größer — die Proportion eines geschnitzten Salomonsknotens; über ½ umgekehrt. Gedacht für Motive auf kleinen Rastern; in einem freien Graphen verschiebt es Kreuzungen entlang ihrer Kanten.
style-space-between-runs = { $value } Zelle zwischen parallelen Läufen
style-space-between-runs-none = Parallele Läufe berühren sich.
style-cusp = Spitze
cusp-pointed = Spitz
cusp-round = Rund
cusp-ogee = Kielbogen
cusp-polygonal = Polygonal
style-cusp-radius = Spitzenradius
style-cusp-segments = Segmente
style-colouring = Färbung
colouring-single = Einfarbig
colouring-per-strand = Je Strang
colouring-per-braid = Je Zopf
colouring-region = Felder
colouring-custom = Eigene (aus der Datei)
style-colour = Farbe
style-region-colours = Feldfarben
style-palette = Palette
palette-okabe-ito = Okabe–Ito
palette-tol-bright = Tol Bright
palette-high-contrast = Hoher Kontrast
palette-greys = Grautöne
palette-custom = Eigene
style-custom-palette = Eigene Farben
    .hint = #rrggbb, getrennt durch Leerzeichen oder Kommas
    .error = Keine Liste von #rrggbb-Farben: { $input }
style-stroke = Strichart
stroke-ribbon = Band mit Umriss
stroke-double-line = Doppellinie
stroke-stacked = Gestapelt
stroke-centreline = Mittellinie
style-outline = Umriss
style-outline-width = Umrissbreite
style-outline-colour = Umrissfarbe
style-line-width = Linienbreite (mm)
style-background = Hintergrund
style-transparent = Transparent
style-preset = Voreinstellung
style-preset-load = Laden
style-preset-save = Speichern unter…
style-preset-open = Datei öffnen…
style-preset-reset = Zurücksetzen
style-preset-name = Name
style-preset-saved = Voreinstellung als { $name } gespeichert
style-preset-bad = Keine Stil-Voreinstellung: { $msg }
style-preset-choose = Voreinstellung wählen…
hint-low-contrast = Eine Strangfarbe hat auf diesem Hintergrund { $ratio }:1 — unter 3:1.
hint-mode-forced = Echte Zeichnung: { $reason }
hint-no-region-geometry = Die Feldfärbung braucht Feldgeometrie; die Stränge werden einfach gezeichnet.
hint-orphan-override = Eine Farbüberschreibung passt zu keinem Strang.
hint-transparent-true = Ein transparenter Hintergrund erzwingt die echte Zeichnung.
hint-gap-overlap = Halbe Breite + Lücke + Kontur = { $sum } Zelle, mehr als { $limit } Zelle (der halbe Abstand zwischen Kreuzungen): die Unterführungslücken schneiden in die Wenden der nächsten Kreuzung. Verringern Sie Lücke oder Kontur, so dass beide zusammen innerhalb von { $room } Zelle bleiben.
hint-wall-overlap = Bänder überlappen, wo zwei Stränge eine Wand passieren ({ $spacing } Zelle Abstand). Erhöhen Sie den Wendeversatz über { $offset } oder verringern Sie die Breite.
history-style-width = Breite { $value }
history-style-gap = Lücke { $value }
history-style-cell = Zellgröße { $value }
history-style-family = Kurvenfamilie { $value }
history-style-meta-offset = Wendeversatz { $value }
history-style-slide = Kreuzungsversatz { $value }
history-style-cusp = Spitze { $value }
history-style-cusp-radius = Spitzenradius { $value }
history-style-cusp-segments = Spitzensegmente { $value }
history-style-colouring = Färbung { $value }
history-style-colours = Farben
history-style-palette = Palette { $value }
history-style-custom-palette =
    { $n ->
        [one] Eigene Palette ({ $n } Farbe)
       *[other] Eigene Palette ({ $n } Farben)
    }
history-style-stroke = Strichart { $value }
history-style-outline = Umriss
history-style-outline-width = Umrissbreite { $value }
history-style-line-width = Linienbreite { $value }
history-style-background = Hintergrund
history-style-construction = Einstellungen des Konstruktionsblatts
history-style-preset = Stil-Voreinstellung { $name }
history-style-reset = Stil zurückgesetzt

## View switcher

view-options = Ansichtsoptionen
view-forces-true = Immer echt gezeichnet: Die Lücken unter den Kreuzungen sind echte Geometrie.
view-true-badge = Echt
view-mode-painted = Zeichnung: Gemalt
view-mode-true = Zeichnung: Echt
view-keys = Wenn die Zeichenfläche den Fokus hat, wechseln die Tasten 1–4 die Ansicht.
skeleton-break = An den unteren Lücken unterbrechen
skeleton-width = Linienbreite (mm)
xray-hidden = Verdeckte Durchgänge
xray-dashed = Gestrichelt
xray-translucent = Durchscheinend
xray-opacity = Deckkraft (%)
construction-dots = Punkte
construction-breaks = Bruchmarken
construction-bands = Bänder
construction-cell-lines = Zelllinien
construction-grey = Grau (%K)
construction-note = Konstruktionseinstellungen gehören zum Stil (rückgängig machbar).

## Export dialog

export-purpose = Zweck
purpose-screen = Bildschirm
purpose-print = Druck
export-format = Format
format-svg = SVG
format-png = PNG
format-pdf = PDF über Drucken…
pdf-size-title = Motivgröße für den Druck wählen
pdf-screen = Aktuelles Motiv: { $size }
pdf-saved = Gespeicherte Druckgröße: { $size }
pdf-use-screen = Aktuelle Motivgröße verwenden
pdf-use-print = Druckgröße beibehalten
output-analysis = Analyse öffnen
export-size = Größe
size-as-designed = Wie entworfen
size-longest = Längste Seite
size-by = Bezugsmaß
size-grid = Konstruktionsraster
size-artwork = Fertiges Motiv
size-ribbon = Fertiges Motiv · Bandkanten
size-frame = Mit Rahmen
size-grid-longest = Raster · längste Seite
size-artwork-longest = Motiv · längste Seite
size-unreachable = Das Motiv passt nicht. Länge vergrößern oder Rand verkleinern.
proof-last-valid = Vorherige Vorschau. Markierte Felder für die neue Prüfung korrigieren.
proof-invalid = Markierte Einstellungen prüfen
proof-retained = Das Dokument behält die Druckeinstellungen beim Schließen.
hint-break-touch = Auf einen Drehpunkt tippen, um den Bruch zu ändern. Zum Malen ziehen.
size-cell = Zellgröße
export-size-value = Länge
export-size-note = Physische Größen brauchen eine Einheit: 89 mm, 3,5 Zoll.
export-dimensions = { $w } × { $h } { $unit }
export-dpi = Auflösung (DPI)
export-dpi-error = Geben Sie eine Auflösung von 36 bis 1200 DPI ein.
export-px = { $w } × { $h } px
export-background = Hintergrund
bg-style = Aus dem Stil
bg-transparent = Transparent
bg-colour = Farbe
export-view = Ansicht
export-embed = Dokument einbetten (die Datei lässt sich in Knotwork Studio wieder öffnen)
export-underlay = Unterlage einschließen (das Referenzbild unter dem Knoten)
export-underlay-svg-only = Die Unterlage kann nur in SVG-Exporte aufgenommen werden.
export-filename = Dateiname
export-copy-svg = SVG kopieren
export-copy-svg-text = SVG-Code kopieren
export-copy-png = PNG kopieren
export-do = Exportieren
export-cancel = Abbrechen
export-open-print = Drucken öffnen…
export-busy = Wird exportiert…
art-out = Weitere Ausgaben
art-out-do = Diese Ausgabe speichern
art-out-psd = PSD mit Ebenen (Procreate, Photoshop)
art-out-layers-zip = Ebenen als PNG (zip)
art-out-wall = Vorschau: bemalte Wand
art-out-stitched = Vorschau: Kreuzstich
art-out-engraved-wood = Vorschau: geschnitztes Holz
art-out-engraved-metal = Vorschau: graviertes Metall
art-out-gif = Animation: GIF (Kreuzung für Kreuzung)
art-out-apng = Animation: APNG (Strang für Strang)
art-out-thermal-300 = Thermoschablone, 300 dpi (gespiegelt)
art-out-thermal-203 = Thermoschablone, 203 dpi (gespiegelt)
export-saved = Gespeichert in { $name }
export-downloaded = { $name } heruntergeladen
export-copied = In die Zwischenablage kopiert
export-failed = Export fehlgeschlagen: { $msg }
export-preview = Vorschau

## Print dialog

print-sheet = Blatt
sheet-design = Entwurf
sheet-transfer = Transferbogen
sheet-dot-grid = Punktraster
print-paper = Papier
paper-a5 = A5
paper-a4 = A4
paper-a3 = A3
paper-letter = Letter
paper-legal = Legal
paper-tabloid = Tabloid
paper-custom = Eigenes Format
print-custom-size = Eigene Größe
print-custom-w = Papierbreite
print-custom-h = Papierhöhe
print-transfer-preset = Voreinstellung Transferbogen
    .tooltip = Bandkanten in 0,35 mm mit Stoppmarken, zum Durchpausen oder Aufbügeln
print-dot-grid-note = Primäre Punkte an den Zellecken, sekundäre Punkte in den Zellmitten und ein 10-mm-Balken zur Kontrolle des Drucks.
print-unsupported = Drucken ist hier nicht verfügbar; verwenden Sie PDF herunterladen
print-orientation = Ausrichtung
orientation-portrait = Hochformat
orientation-landscape = Querformat
print-margin = Rand
print-mm-min = Geben Sie eine Länge von mindestens { $min } mm ein.
print-invalid-fields = Korrigieren Sie die hervorgehobenen Druckfelder, bevor Sie fortfahren.
print-scale = Maßstab
print-scale-locked = 100 % (Originalgröße)
print-scale-note = Knotwork Studio skaliert einen Druck nie; wählen Sie stattdessen eine Papiergröße oder die Aufteilung auf Seiten.
print-tiling = Auf Seiten aufteilen
print-overlap = Überlappung
print-crop-marks = Schnittmarken
print-registration = Passermarken
print-scale-bar = Maßstabsleiste ({ $length } mm)
print-mirror = Spiegeln (Aufbügeln)
print-view = Ansicht
print-construction = Konstruktionslinien
construction-grey-15 = Grau K 15 %
construction-grey-25 = Grau K 25 %
construction-npb = Blau (nicht reproduzierbar)
print-transfer-lines = Linien
transfer-edges = Nur Kanten
transfer-centreline = Nur Mittellinie
transfer-both = Kanten und Mittellinie
print-line-weight = Linienstärke
print-ticks = Stoppmarken
print-caption = Zählungen als Bildunterschrift
print-pitch = Punktabstand
print-grid-size = Raster { $cols } × { $rows } Zellen
print-pages =
    { $n ->
        [one] { $n } Seite
       *[other] { $n } Seiten
    }
print-tiles = { $cols } × { $rows } Seiten
print-page-map = und eine Seitenübersicht
print-page-map-heading = Seitenübersicht
print-fits = Passt auf eine Seite
print-drawn = Entwurf { $w } × { $h } { $unit }
print-at-100 = Mit 100 % / Originalgröße drucken — nicht „an Seite anpassen“. Der Balken auf der Seite muss { $length } mm messen.
    .pdf = Mit 100 % / Originalgröße drucken - nicht an Seite anpassen
print-do = Drucken
print-download = PDF herunterladen
print-busy = PDF wird erstellt…
print-sent = An den Druckdialog gesendet.
print-opened-viewer = Das PDF wurde in einem Betrachter geöffnet; drucken Sie es dort mit 100 %.
print-inline-note = Dieser Browser öffnet das PDF in einem neuen Tab; drucken Sie es dort mit 100 %.
print-issues = Probleme
print-no-issues = ✓ Keine Probleme
print-summary-errors = ● { $errors ->
        [one] { $errors } Fehler
       *[other] { $errors } Fehler
    } · { $warnings ->
        [one] { $warnings } Warnung
       *[other] { $warnings } Warnungen
    }
print-failed = Das PDF konnte nicht erstellt werden: { $msg }
print-preview = Erste Seite
fab-c05-page-fit = Der Entwurf ({ $w } × { $h }) passt nicht auf die Seite ({ $avail_w } × { $avail_h }).
fab-c05-paper-too-small = Das Papier ist für Kacheln mit dieser Überlappung zu klein.
fab-c05-too-many-pages = Das würde mehr als 1000 Seiten drucken.
fab-c05-many-pages = Das druckt über 100 Seiten; größeres Papier ist ratsam.
fab-s12-validity = Der Knoten ist { $validity }; er wird wie gezeichnet gedruckt.
fab-t01-fill = { $count } gefüllte Pfade auf einem Transferbogen.
fab-t01-line-weight = Eine Linienstärke ist nicht 0,25, 0,35 oder 0,5 mm.
fab-fix-enable-tiling = Aufteilung einschalten
fab-fix-choose-paper = Größeres Papier wählen ({ $paper })
fab-fix-rotate-to-fit = Drehen
fab-note-mirrored = Für das Aufbügeln gespiegelt.
fab-note-tiled = Mit Überlappung auf Seiten aufgeteilt.
fab-note-forced = Trotz Fehlern exportiert.
fab-c05-thermal-width = Der Entwurf ist quer zum Vorschub { $w } breit; die bedruckbare Breite von { $media } ist { $avail_w }.
fab-t01-thermal-thin = Linien von { $line } übertragen sich bei { $dpi } dpi womöglich nicht vom Thermopapier (mindestens { $min }).
fab-note-thermal-rotated = Um 90° gedreht, um entlang des Vorschubs zu laufen.
fab-note-thermal-split = In überlappende Stücke geteilt; richten Sie die Passermarken aus.
fab-note-thermal-dpi = Mit 100 % auf dem Thermodrucker in der Auflösung des PNG drucken.
worksheet-grid-too-large = Das Raster passt bei diesem Punktabstand nicht: höchstens { $max_cols } × { $max_rows } Zellen.
dotgrid-name = Name
dotgrid-date = Datum
dotgrid-check-bar = 10 mm - nachmessen, ob der Druck 1:1 ist
label-scale-bar = {"{"}n{"}"} mm
