# DRAFT — machine-assisted, awaiting native review
# Knotwork Studio — Dokument-Lebenszyklus, Vorlagen, Teilen, Zufall und Import (de).
# Begriffe nach locales/de/GLOSSARY.md.

## lifecycle

doc-new = Neu
doc-new-free = Neuer freier Graph
doc-open = Öffnen…
doc-open-recent = Zuletzt geöffnet
doc-recent-empty = Keine zuletzt geöffneten Dokumente
doc-recent-missing = Diese Datei ist nicht mehr vorhanden
doc-clear-recent = Liste leeren
doc-save = Speichern
doc-download = Herunterladen
doc-save-as = Speichern unter…
doc-download-as = Herunterladen als…
doc-file-name = Dateiname
doc-template-note = Ursprüngliche Vorlage: { $note } Lizenz: { $licence }.
doc-share = Teilen…
doc-random = Zufall…
doc-import = Importieren…
doc-downloaded-copy = { $name } — heruntergeladene Kopie
doc-saved = Gespeichert
doc-saved-at = Gespeichert { $time }
doc-autosaved = Automatisch gespeichert { $time }
doc-autosaved-not-downloaded = Automatisch gespeichert { $time } — noch nicht heruntergeladen
doc-downloaded = { $name } heruntergeladen — sehen Sie in Ihrem Download-Ordner nach.
doc-saved-to = { $name } gespeichert
doc-download-bar = Ihre Arbeit wird in diesem Browser nur zur Wiederherstellung aufbewahrt. Laden Sie Ihre Datei herunter, um sie zu behalten.
doc-download-now = Datei herunterladen
doc-unsaved-title = Ungespeicherte Änderungen
doc-unsaved-body = Änderungen an „{ $name }“ speichern, bevor es weitergeht?
doc-dont-save = Nicht speichern
doc-cancel = Abbrechen
doc-recover-title = Ungespeicherte Arbeit wiederherstellen?
doc-recover-body = Ungespeicherte Arbeit an „{ $name }“ vom { $time } wiederherstellen?
doc-recover-privacy = Die Kopie wurde nur auf diesem Gerät aufbewahrt; nichts wurde irgendwohin gesendet.
doc-recover-more =
    { $n ->
        [one] Danach kann noch { $n } weiteres Dokument wiederhergestellt werden.
       *[other] Danach können noch { $n } weitere Dokumente wiederhergestellt werden.
    }
doc-recover = Wiederherstellen
doc-discard = Verwerfen
doc-keep = Für später behalten
doc-recover-gone = Die Wiederherstellungskopie von „{ $name }“ ist nicht mehr vorhanden.
doc-autosave-failed = Automatisches Speichern fehlgeschlagen: { $msg }
doc-drop = Legen Sie eine .knot-Datei oder ein von Knotwork Studio exportiertes SVG/PNG hier ab, um es zu öffnen
doc-underlay = „{ $name }“ enthält kein Knotwork-Dokument — verwenden Sie Unterlage importieren…, um es nachzuzeichnen.
doc-rejected = Kann nicht geöffnet werden: { $reason }
doc-opened-embedded = Das in „{ $name }“ eingebettete Dokument wurde als neues Dokument geöffnet.
doc-opened-code = Der geteilte Code wurde als neues Dokument geöffnet.
a11y-opened = { $name } geöffnet
a11y-opened-copy = Kopie von { $name } geöffnet
a11y-autosaved = Zur Wiederherstellung automatisch gespeichert
err-permission-denied = Zugriff verweigert — wählen Sie mit „Speichern unter…“, wo gespeichert werden soll.
err-not-found = Nicht gefunden: { $what }
err-unsupported = Hier nicht verfügbar: { $what }
err-io = Die Datei konnte nicht gelesen oder geschrieben werden: { $msg }
err-quota = Der Browserspeicher ist voll — laden Sie Ihre Datei jetzt herunter.
err-internal = Etwas ist schiefgegangen: { $msg }

## Templates

templates-all = Alle
templates-thumb-alt = { $title }, Ansicht „Fertig“
templates-licence = Lizenz: { $licence }
template-kind-plait = Geflecht
template-kind-frame = Rahmen
template-kind-cross = Kreuz
template-kind-window = Fenster
template-kind-rings = Ringe
template-kind-trefoil = Kleeblatt
template-kind-solomon = Salomonsknoten
template-kind-emblem = Emblem

## Share

share-title = Teilen
share-code-aria = Kurzcode
share-copy-code = Code kopieren
share-copy-link = Link kopieren
share-sheet = Teilen…
share-text = Ein Knoten, gemacht mit Knotwork Studio
share-code-copied = Code kopiert
share-link-copied = Link kopiert
share-url-aria = Link zum Teilen
share-qr-aria = QR-Code des Links
share-qr-too-long = Dieser Code ist zu lang für einen QR-Code; teilen Sie stattdessen den Link oder die .knot-Datei.
share-losses = Nicht im Code enthalten
share-loss-style = Stil (Breite, Lücke, Farben): Der Code enthält nur Raster, Brüche, Masken und Rand
share-loss-flips = Umkehrungen einzelner Kreuzungen
share-loss-stitch = Stichparameter
share-loss-terminations = Abschlüsse
share-loss-overrides = Überschreibungen je Strang
share-privacy = Nichts verlässt dieses Gerät, es sei denn, Sie senden diesen Link selbst. Der Code beschreibt nur Rastergröße, Brüche und Masken.
share-grid-only = Kurzcodes gibt es nur für Rasterentwürfe — teilen Sie stattdessen die .knot-Datei.
share-half-rows = Kurzcodes enthalten nur ganze Zeilen; dieses Raster hat eine halbe Zeile — teilen Sie stattdessen die .knot-Datei.
share-too-large = Kurzcodes enthalten Raster bis { $max } × { $max } — teilen Sie stattdessen die .knot-Datei.
share-paste = Code einfügen
share-paste-button = Einfügen
share-open = Öffnen
share-code-error-at = Zeichen { $index }: { $msg }
share-code-error = Dieser Code kann nicht gelesen werden: { $msg }

## Random

random-title = Zufälliger Entwurf
random-density = Dichte
random-wall = Länge der Bruchfolgen
random-wall-min = Kürzeste Folge
random-wall-max = Längste Folge
random-sym-none = Keine
random-sym-four-fold = Vierfach
random-filters = Filter
random-filter-tails = Keine Schwänze
random-filter-donuts = Keine Felder aus einer Zelle
random-filter-twists = Keine Verdrehungen
random-filter-sinks = Keine Senken
random-filter-ladders = Keine Leitern
random-single = Ein einziger Strang
random-masks = Aktuelle Masken verwenden
random-masks-none = Das Raster hat keine Masken
random-border-open = Offener Rand
random-seed = Startwert
random-copy-seed = Kopieren
random-seed-copied = Startwert kopiert
random-shuffle = Neuer Startwert
random-seed-invalid = Der Startwert ist eine ganze Zahl von 0 bis 18446744073709551615.
random-generate = Erzeugen
random-determinism = Gleicher Startwert und gleiche Einstellungen ergeben in dieser Knotwork Studio-Version denselben Entwurf.
random-result = { $label }: { $strands }.
random-single-failed = Mit diesen Einstellungen ließ sich kein einzelner Strang erreichen.
history-random = Zufall { $cols }×{ $rows }, Startwert { $seed }
a11y-random = { $label }; { $strands }

## Import

import-title = Importieren
import-help = Fügen Sie einen celtic-knot-maker-Link, eine ASCII-Karte (eine Zeile „W H“, dann die Karte) oder einen Knotwork-Code ein. Nichts wird irgendwohin gesendet.
import-kind = Art
import-kind-auto = Erkennen
import-kind-ckm = celtic-knot-maker-Link
import-kind-ascii = ASCII-Karte
import-kind-compact = Knotwork-Code oder -Link
import-detected = Erkannt: { $kind }
import-text = Zu importierender Text
import-preview = Raster { $size }, { $strands }
import-losses = Nicht importiert
import-assumptions = Angenommen
import-open = Als neues Dokument öffnen
import-opened = { $kind } als neues Dokument importiert.
import-empty = Fügen Sie etwas zum Importieren ein.
import-error = Import nicht möglich: { $msg }
new-document-title = Neues Dokument
new-home-title = Wie möchtest du beginnen?
new-home-note = Erstelle einen eigenen Entwurf oder beginne mit einer Vorlage.
new-home-create = Raster, Polar, freier Graph und mehr.
new-from-template = Aus Vorlage
new-create-tab = Erstellen
new-grid = Raster
new-inspiration = Etwas Inspiration
new-builtin = Mitgeliefert
new-source-note = Konfiguriere die Quelle vor dem Erstellen. Maße sind Zellzahlen; Aussehen und physische Größe lassen sich im Editor ändern.
new-free-note = Beginne mit einem leeren Gerüst. Füge nach dem Erstellen den ersten Knotenpunkt im Editor hinzu.
new-template-copy-note = Erstellt eine bearbeitbare Kopie mit Stil und Quellenangaben der Vorlage. Das Original bleibt im Katalog.
new-select-template = Wähle eine verfügbare Vorlage, die deinen Filtern entspricht.
new-search = Vorlagen suchen
new-no-templates = Keine passenden Vorlagen. Ändere die Suche oder den Musterpaketfilter.
new-import-packs = Musterpakete importieren / verwalten…
new-back = Zurück zum neuen Dokument
new-create-copy = Bearbeitbare Kopie erstellen
new-preview-label = Vorschau
new-preview-large = Die Vorschau dieses größeren Entwurfs ist nach dem Erstellen im Editor verfügbar.
new-underlay-needs-document = Erstelle oder öffne ein Dokument, bevor du eine Unterlage importierst.

new-home-label = Start
new-home-create-title = Dokument erstellen
new-home-template-title = Mit einer Vorlage beginnen
new-home-template-note = Finde einen Ausgangspunkt. Gestalte ihn nach deinen Wünschen.
new-choose-source = Quelle wählen
new-browse-templates = Vorlagen durchsuchen
new-continue = Dokument fortsetzen
new-choose-source-note = Wähle, wie dein Entwurf aufgebaut wird
new-source-grid-note = Zeilen und Spalten. Beginne mit einem ununterbrochenen Geflecht.
new-source-free-note = Setze Knotenpunkte und zeichne Kanten von Hand.
new-source-polar-note = Ordne Zellen in Ringen und Sektoren an.
new-source-lattice-note = Dreieckige, sechseckige oder geneigte Anordnungen.
new-source-wrapped-note = Führe ein Gitter um einen Zylinder oder Torus fort.
new-source-border-note = Wiederhole einen Rapport entlang eines geraden oder rechteckigen Pfades.
new-cols-cells = Spalten (Zellen)
new-rows-cells = Zeilen (Zellen)
new-grid-units-note = Beginne mit bis zu 120 Zellen pro Seite. Im Entwurf kannst du auf 200 erweitern und die physische Größe anpassen.
new-default-style-note = Beginnt mit dem Standardstil. Passe das Aussehen im Editor an.
new-no-document-note = Kein aktives Dokument. Wähle einen Ausgangspunkt.
new-keep-current-note = Dein aktuelles Dokument bleibt bis zum Erstellen geöffnet.
new-cancel-home = Abbrechen · zurück zum Start
new-cancel-document = Abbrechen · zurück zum Dokument
new-create-document = Dokument erstellen

doc-retry = Erneut versuchen
doc-recovery-copies = Wiederherstellungskopien…
doc-persistence-error-title = Änderungen konnten nicht gespeichert werden
