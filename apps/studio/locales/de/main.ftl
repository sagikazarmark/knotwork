# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Programmrahmen, Werkzeugleiste, Entwurfsbereich, Statusleiste und
# Verlaufseinträge (de). Begriffe nach locales/de/GLOSSARY.md. Die Oberfläche
# siezt; Texte für Schülerinnen und Schüler (Unterricht, Arbeitsblatt) duzen.

## Shell

app-name = Knotwork Studio
route-loading = Wird geladen…
ui-untitled = Unbenannt
ui-modified = Geändert
ui-unmodified = Keine Änderungen
route-templates = Vorlagen
route-packs = Pakete
route-export = Exportieren
route-print = Drucken
route-settings = Einstellungen
route-help = Hilfe
ui-back-to-editor = Zurück zum Editor
ui-close = Schließen
ui-language = Sprache
ui-language-draft = { $name } (Entwurf)

## Studio shell

studio-analysis = Analyse
studio-inspector = Inspektor
studio-close-inspector = Inspektor schließen
studio-open-inspector = Inspektor öffnen
studio-symmetry-off = Symmetrie: Aus
studio-style-scope = Gesamter Stil · alle Stränge
inspector-expand = Inspektor vergrößern
inspector-restore = Zeichenfläche neben dem Inspektor anzeigen
resize-pending = Raster: { $current } · Ausstehend: { $draft }
resize-review = Ausstehende Rastergröße übernehmen?
resize-discard = Größenänderung verwerfen
resize-apply = Entwurfsgröße ändern
dimensions-proof = Ausgabegröße prüfen
hint-break-help = So funktionieren Brüche
hint-select-touch = Tippen Sie auf ein Band, um einen Strang auszuwählen. Ziehen Sie einen Rahmen um die Drehpunkte.
fit-usable = Platz innerhalb der Ränder
fit-grid-only = Nur Raster
fit-overrun = Motivüberstand (Breite × Höhe)
fit-within = Die Bandkanten liegen innerhalb der Ränder.
fit-unlock-cell = Deaktivieren Sie „Zellgröße beibehalten“, um das Motiv einzupassen.
size-cut = Schnittpfade
size-tool = Werkzeugpfade
job-review = Prüfen
job-recheck = Entwurf oder Einstellungen geändert. Ausgabe erneut prüfen.
strand-identifier = Strangkennung
zoom-to-edit = Zum Bearbeiten vergrößern
last-break = Letzter Bruch
break-consequence = Ein Bruch kann zwei Stränge verbinden oder einen teilen. Prüfen Sie die Anzahl in der Analyse.
hint-flood-touch = Tippen Sie auf einen Bereich, um die Maske zu füllen oder zu entfernen.
flood-ignore = Brüche ignorieren
selection-horizontal = Horizontal
selection-vertical = Vertikal
selection-clear = Brüche entfernen
selection-pivots = Drehpunkte: { $n }
selection-cells = Zellen: { $n }
selection-strands = Stränge: { $n }
studio-style-locked = Der Stil wird von der aktiven Lektion oder Übung verwaltet.
studio-learn = Lernen
studio-tools-menu = Werkzeuge
studio-show-on-canvas = Auf der Zeichenfläche anzeigen
studio-resize-inspector = Inspektorgröße ändern (Pfeiltasten; Doppelklick zum Zurücksetzen)
studio-application-menu = Anwendungsmenü
studio-document-menu = Dokument
studio-no-weave = Kein sichtbares Geflecht
studio-masked = Die Maske verdeckt das Raster. Wähle „Masken löschen“ unter „Analyse“ oder mache die letzte Änderung rückgängig.
studio-zoom = Zoom: Einpassen oder 100 %
fab-empty-recovery = Kein Motiv zum Schneiden. Im Entwurf Zellen freilegen, ein Motiv hinzufügen oder die letzte Änderung rückgängig machen.
fab-stencil-open = Das Geflecht ist { $validity }. Die Schablone folgt den offenen Enden. Ihre Position in der Schnittvorschau prüfen.
fab-stencil-validity = Das Geflecht ist { $validity }. Die Lücken an den Kreuzungen in der Schnittvorschau prüfen.
studio-tool-options = Werkzeugoptionen

## Offline and updates

ui-update-available = Update verfügbar — neu laden
ui-update-message = Eine neue Version von Knotwork Studio ist bereit. Speichern Sie Ihre Arbeit und laden Sie dann neu, um sie zu verwenden.
ui-update-aria = App-Update
settings-section-offline = Offline
settings-offline-ready = Offline bereit: Knotwork Studio funktioniert auf diesem Gerät ohne Netzwerkverbindung.
settings-offline-pending = Offline-Nutzung wird vorbereitet…
settings-offline-unavailable = Offline-Nutzung ist in diesem Browser nicht verfügbar; lassen Sie diesen Tab geöffnet oder laden Sie Ihre Arbeit oft herunter.

## Settings

settings-intro = Einstellungen werden auf diesem Gerät gespeichert und gehören zu keinem Dokument.
settings-section-language = Sprache und Zahlen
settings-section-display = Anzeige
settings-language-draft-note = Diese Übersetzung ist ein maschinengestützter Entwurf und wartet auf die Durchsicht durch Muttersprachler. Maßgeblich ist das Englische; Korrekturen sind willkommen.
settings-decimal = Dezimaltrennzeichen
settings-decimal-follow = Wie die Sprache
settings-decimal-point = Punkt (1,234.5)
settings-decimal-comma = Komma (1 234,5)
settings-units = Längeneinheiten
settings-units-mm = Millimeter (mm)
settings-units-in = Zoll (in)
settings-high-contrast = Hoher Kontrast
    .note = Schwarz auf Weiß mit kräftigen Umrissen; die Palette „Hoher Kontrast“ des Stils ist davon unabhängig.
settings-reduced-motion = Weniger Bewegung
settings-motion-follow = Wie das System
settings-motion-on = Ein
settings-motion-off = Aus
settings-dyslexia = Legasthenie-freundlicher Text
    .note = Schlichte serifenlose Buchstaben, größere Abstände, ein gebrochen weißer Hintergrund und linksbündiger Text.
settings-ui-scale = Textgröße
settings-reset = Auf Standard zurücksetzen
settings-example = Beispiel: { $sample }

## toolbar

toolbar-aria = Werkzeuge
tool-break = Bruch
    .tooltip = Klicken Sie auf einen Drehpunkt, um seinen Bruch zu wechseln; ziehen zum Malen (B)
tool-mask = Maske
    .tooltip = Zellen aus- oder wieder einschalten; Alt+Klick füllt (M)
tool-flood = Füllen
    .tooltip = Die Maske eines von Brüchen begrenzten Bereichs füllen; Umschalt ignoriert Brüche
tool-select = Auswählen
    .tooltip = Klicken Sie auf ein Band, um einen Strang auszuwählen. Ziehen Sie einen Rahmen um die Drehpunkte und drücken Sie H, V oder Entf (S)
tool-pan = Verschieben
    .touch = Ziehen Sie, um die Ansicht zu verschieben.
    .tooltip = Ziehen, um die Ansicht zu verschieben (P, oder Leertaste halten)
ui-symmetry = Symmetrie
sym-mirror-h = Spiegel H
    .tooltip = Links ↔ rechts spiegeln (Umschalt+H)
sym-mirror-v = Spiegel V
    .tooltip = Oben ↔ unten spiegeln (Umschalt+V)
sym-rot2 = Drehung 2
    .tooltip = Halbe Drehung um die Mitte
sym-rot4 = Drehung 4
    .tooltip = Vierteldrehung um die Mitte
    .disabled = Drehung 4 braucht ein quadratisches Raster
ui-view = Ansicht
ui-view-finished = Fertig
ui-view-skeleton = Skelett
ui-view-construction-sheet = Konstruktionsblatt
ui-view-xray = Röntgen
ui-zoom-in = Vergrößern
ui-zoom-out = Verkleinern
ui-zoom-fit = Einpassen
ui-zoom-100 = 100 %
ui-undo = Rückgängig
ui-redo = Wiederholen
ui-global-flip = Alles umkehren
    .tooltip = Über/unter an jeder Kreuzung umkehren (F)
ui-rulers = Lineale
ui-what-if = Was-wäre-wenn-Vorschau

## design panel

panel-design = Entwurf
ui-grid = Raster
ui-cols = Spalten
ui-rows = Zeilen
ui-anchor = Anker
anchor-top-left = Oben links
anchor-top = Oben
anchor-top-right = Oben rechts
anchor-left = Links
anchor-centre = Mitte
anchor-right = Rechts
anchor-bottom-left = Unten links
anchor-bottom = Unten
anchor-bottom-right = Unten rechts
ui-resize = Größe ändern
ui-resize-note = Raster mit mehr als 60 Zellen pro Seite lassen sich langsamer bearbeiten.
ui-border = Rand
ui-border-closed = Geschlossen
ui-border-open = Offen
side-n = Oben
side-e = Rechts
side-s = Unten
side-w = Links
ui-join = Stränge verbinden
    .tooltip = Brüche hinzufügen, bis die Stränge zu möglichst wenigen verbunden sind
join-minimal = Wenigste Brüche
join-symmetric = Symmetrie beibehalten
ui-clear-breaks = Brüche löschen
ui-clear-masks = Masken löschen
panel-history = Verlauf
panel-explain = Erklärung
panel-style = Stil
history-start = Dokument geöffnet

## Break names

brk-none = kein Bruch
brk-horizontal = Horizontaler Bruch
brk-vertical = Vertikaler Bruch

## status bar

status-aria = Status
status-strands =
    { $n ->
        [one] { $n } Strang
       *[other] { $n } Stränge
    }
status-crossings-regions = { $c } { $c ->
        [one] Kreuzung
       *[other] Kreuzungen
    } · { $r } { $r ->
        [one] Feld
       *[other] Felder
    }
status-pivot = Drehpunkt Zeile { $row }, Spalte { $col }
status-pivot-break = Drehpunkt Zeile { $row }, Spalte { $col } · { $brk }
status-cell = Zelle Zeile { $row }, Spalte { $col }
status-whatif = Nächste Änderung: { $strands }
status-progress = { $stage } { $pct } %
stage-weaving = Flechten
stage-laying-out = Anordnen
stage-listing = Zeichnen
validity-alternating = Alternierend
validity-non-alternating = Nicht alternierend
validity-open = Offen
validity-non-alternating-open = Nicht alternierend, offen
validity-aria = Gültigkeit: { $validity }. Aktivieren für eine Erklärung.
symmetry-flip-offer = Der Spiegel hat das Geflecht umgedreht — „Alles umkehren“ anwenden?
ui-flip = Umkehren
ui-not-now = Nicht jetzt
err-derive = Der Knoten konnte nicht erstellt werden: { $msg }
hint-view-fallback = { $view } ist für diesen Entwurf nicht verfügbar; „Fertig“ wird angezeigt.
hint-palette-exhausted = Stränge: { $strands }, Farben: { $colours } — Farben wiederholen sich

## history labels

history-set-break = { $break ->
        [none] Kein Bruch
        [horizontal] Horizontaler Bruch
       *[vertical] Vertikaler Bruch
    } in Zeile { $row }, Spalte { $col }
history-paint-breaks =
    { $n ->
        [one] { $n } Bruch gemalt
       *[other] { $n } Brüche gemalt
    }
history-symmetric =
    { $n ->
        [one] { $n } Drehpunkt durch { $op } geschrieben
       *[other] { $n } Drehpunkte durch { $op } geschrieben
    }
history-set-breaks =
    { $n ->
        [one] { $n } Bruch gesetzt
       *[other] { $n } Brüche gesetzt
    }
history-mask =
    { $n ->
        [one] { $n } Zelle maskiert
       *[other] { $n } Zellen maskiert
    }
history-unmask =
    { $n ->
        [one] { $n } Zelle demaskiert
       *[other] { $n } Zellen demaskiert
    }
history-flood = Füllen: { $count } Zellen { $masked ->
        [true] maskiert
       *[false] demaskiert
    }
history-resize = Rastergröße auf { $cols } × { $rows } geändert
history-border = Rand { $border }
history-global-flip-on = Alles umkehren ein
history-global-flip-off = Alles umkehren aus
history-join = Stränge verbinden: { $before } → { $after }
history-clear-breaks = Brüche löschen
history-clear-masks = Masken löschen

about-title = Über
about-version = Knotwork Studio { $version }.
about-code-licence = Der Code ist freie Software unter der MIT-Lizenz oder der Apache-Lizenz 2.0, nach Wahl. Mitgelieferte Vorlagen und Lektionen sind CC0; eigene Zeichnungen, Schablonen und Arbeitsblätter gehören dir.
about-typeface-title = Mitgelieferte Schrift
about-typeface = Arbeitsblatt-PDFs setzen ihren Text in { $family }, die ihnen unter der SIL Open Font License 1.1 eingebettet ist. Damit erstellte Dokumente sind frei.
about-typeface-source = Quelle { $source }; SHA-256 { $sha256 }.
about-typeface-licence = Schriftlizenz anzeigen
