# DRAFT — machine-assisted, awaiting native review
# Musterpakete, Lektionen, Übungen, historisches Korpus und
# Arbeitsblätter. Paketinhalte (Titel,
# Anleitungen, Fragen, Tipps) kommen aus i18n/<Sprache>/*.ftl jedes Pakets.
# Schülertexte duzen.

## Pattern packs

packs-title = Musterpakete
packs-import = Paket importieren…
packs-import-note = Wählen Sie eine .knotpack- (oder .zip-)Datei: einen gepackten Musterpaket-Ordner mit pack.json im Stammverzeichnis. Knotwork Studio prüft sie und zeigt vor der Installation, was sie enthält. Sie bleibt auf diesem Gerät.
packs-imported = Musterpaket „{ $name }“ hinzugefügt.
packs-import-failed = Dieses Paket kann nicht verwendet werden: { $msg }
packs-remove = Entfernen
packs-bundled = Mitgeliefert
packs-counts =
    { $templates ->
        [one] { $templates } Vorlage
       *[other] { $templates } Vorlagen
    }, { $lessons ->
        [one] { $lessons } Lektion
       *[other] { $lessons } Lektionen
    }, { $exercises ->
        [one] { $exercises } Übung
       *[other] { $exercises } Übungen
    }, { $corpus ->
        [one] { $corpus } Korpus-Eintrag
       *[other] { $corpus } Korpus-Einträge
    }
packs-not-kept = Zu groß, um nach dem Schließen von Knotwork Studio erhalten zu bleiben: Importieren Sie es beim nächsten Mal erneut.
packs-page-note = Musterpakete sind einfache Dateien. Sie wählen, was Sie importieren, und exportieren ein Paket selbst, um es weiterzugeben; Knotwork Studio hat keine Online-Galerie und sendet nichts.
packs-source-imported = Importiert
packs-no-licence = keine Lizenz
packs-presets =
    { $n ->
        [one] { $n } Voreinstellung
       *[other] { $n } Voreinstellungen
    }
packs-shadows =
    { $n ->
        [one] Ersetzt ein zuvor geladenes Element: { $ids }
       *[other] Ersetzt { $n } zuvor geladene Elemente: { $ids }
    }
packs-integrity-verified = Versiegelt: Die Dateien sind unverändert.
packs-integrity-unsealed = Nicht versiegelt (von Hand gepackt).
packs-integrity-mismatch = Die Dateien wurden nach dem Erstellen des Pakets geändert.
packs-enabled = Dieses Paket verwenden
packs-export = .knotpack exportieren…
packs-exported = Paket { $name } exportiert.
packs-preview-label = Paketprüfung
packs-preview-title = „{ $name }“ vor der Installation prüfen
packs-preview-meta = { $id } { $version } · Lizenz: { $licence }
packs-preview-replaces = Ersetzt die installierte Version { $version }.
packs-preview-ok = Keine Probleme gefunden.
packs-preview-errors =
    { $n ->
        [one] Ein Fehler: Dieses Paket kann nicht installiert werden.
       *[other] { $n } Fehler: Dieses Paket kann nicht installiert werden.
    }
packs-preview-warnings =
    { $n ->
        [one] Eine Warnung.
       *[other] { $n } Warnungen.
    }
packs-preview-shadows =
    { $n ->
        [one] Es ersetzt ein bereits geladenes Element:
       *[other] Es ersetzt { $n } bereits geladene Elemente:
    }
packs-install = Installieren
packs-cancel = Abbrechen
packs-make-title = Meine Arbeit als Paket speichern
packs-make-note = Legt den geöffneten Entwurf (mit seinen Kapseln) als Vorlage, seinen Stil als Voreinstellung und Ihre kalibrierten Materialien in eine versiegelte .knotpack-Datei zum Aufbewahren oder Weitergeben.
packs-make-id = Paket-ID (anbieter.name)
packs-make-name = Name
packs-make-licence = Lizenz (SPDX)
packs-make-include = Inhalt
packs-make-design =
    { $capsules ->
        [0] Der geöffnete Entwurf als Vorlage
        [one] Der geöffnete Entwurf als Vorlage, mit seiner Kapsel
       *[other] Der geöffnete Entwurf als Vorlage, mit seinen { $capsules } Kapseln
    }
packs-make-style = Sein Stil als Voreinstellung
packs-make-materials =
    { $n ->
        [0] Meine kalibrierten Materialien (noch keine)
        [one] Mein kalibriertes Material
       *[other] Meine { $n } kalibrierten Materialien
    }
packs-make-save = .knotpack speichern…
packs-make-saved = Paket „{ $name }“ gespeichert.
packs-make-failed = Das Paket kann nicht erstellt werden: { $msg }
packs-make-bad-id = Geben Sie dem Paket eine ID wie meinname.knoten: Kleinbuchstaben, Ziffern, _ und -, durch Punkte verbunden; knot.* ist reserviert.
packs-make-bad-licence = Geben Sie die Lizenz als SPDX-ID an, etwa CC0-1.0 oder CC-BY-4.0.
packs-make-empty = Wählen Sie etwas für das Paket aus.

## Learning sections

templates-cat-allen = Allens elementare Knoten
templates-cat-border = Bordürenstreifen
templates-cat-other = Weitere Vorlagen
corpus-date-circa = um { $year }
corpus-date-range = { $from }–{ $to }

## Lessons

lesson-steps = Schritte der Lektion
lesson-step-of = Schritt { $n } von { $total }
lesson-step-opened = Schritt { $n }: { $title }
lesson-leave = Lektion verlassen
lesson-locked-size = Die Rastergröße ist in diesem Schritt fest; du kannst Brüche setzen.
lesson-locked-breaks = Das Raster und seine Brüche sind in diesem Schritt fest.
lesson-predict-first = Erst vorhersagen: Die Zählungen erscheinen nach dem Aufdecken.
lesson-skip = Überspringen
lesson-reveal = Aufdecken
lesson-reveal-disabled = Beantworte jede Frage (oder überspringe sie), um aufzudecken
lesson-facts = Was der Knoten zeigt
lesson-next = Nächster Schritt
lesson-finish = Lektion beenden
lesson-finished = Lektion geschafft. Gut gemacht!
lesson-design-missing = Der Entwurf „{ $id }“ dieses Schritts ist in keinem geladenen Musterpaket.
prediction-correct = Du hast { $guess } gesagt; es sind { $answer }. Richtig!
prediction-off-by = Du hast { $guess } gesagt; es sind { $answer }.
prediction-skipped = Übersprungen; es sind { $answer }.
prediction-not-computable = Die Antwort lässt sich für diesen Entwurf nicht berechnen.
edu-count-hidden = Anzahl bis zum Aufdecken verborgen
edu-validity-hidden = Gültigkeit bis zum Aufdecken verborgen
edu-counts-after-reveal = Stränge, Kreuzungen und Gültigkeit erscheinen nach dem Aufdecken
edu-pivot-announce = Zeile { $r }, Spalte { $c }: { $state ->
        [none] kein Bruch
        [horizontal] horizontaler Bruch
       *[vertical] vertikaler Bruch
    }
edu-locked-size = Die Rastergröße ist in dieser Lektion fest.
edu-locked-breaks = Die Brüche sind in dieser Lektion fest.

## Historical corpus

corpus-citation = Quellenangabe
corpus-licence-note = Bilder
corpus-reconstruction = Zu dieser Rekonstruktion
corpus-reviewed-by = Von { $name } mit der Quelle abgeglichen.
corpus-region-irish = Irisch
corpus-region-northumbrian = Northumbrisch
corpus-region-welsh = Walisisch
corpus-region-pictish = Piktisch
corpus-region-scottish = Schottisch
corpus-region-other = Andere
corpus-confidence-exact = Exakt
corpus-confidence-close = Nah
corpus-confidence-schematic = Schematisch
corpus-open-read-only = Schreibgeschützt öffnen
corpus-open-copy = Als Kopie öffnen
corpus-opened-read-only = Schreibgeschützt geöffnet: Raster und Brüche sind gesperrt. Öffnen Sie es als Kopie, um es zu bearbeiten.
corpus-opened-copy = Als bearbeitbare Kopie geöffnet.

## Lessons in Learning

lessons-title = Lektionen
lessons-note = Lektionsabläufe aus den Musterpaketen: Jeder Schritt öffnet einen Entwurf, fragt nach einer Vorhersage und deckt dann auf. Der Fortschritt wird nur auf diesem Gerät gespeichert.
lessons-steps =
    { $n ->
        [one] { $n } Schritt
       *[other] { $n } Schritte
    }
lessons-start = Starten
lessons-resume = Bei Schritt { $n } fortsetzen
lessons-reset = Fortschritt zurücksetzen

## Pack Templates, exercises and the corpus

templates-repeat =
    { $n ->
        [one] Rapport { $n } Zelle
       *[other] Rapport { $n } Zellen
    }
templates-unverified = ungeprüft
    .tooltip = Die Bruchpositionen sind aus Allens Abbildungen abgelesen und noch nicht mit den Tafeln abgeglichen.
templates-allen-note = J. Romilly Allens acht elementare Knoten (1904) als Rasterstreifen mit ihrem Rapport, bereit als Bordürenrapporte. Als ungeprüft markierte Knoten müssen noch mit Allens Tafeln abgeglichen werden.
exercises-title = Übungen
exercises-note = Übe die Graphenmethode: Sage eine Anzahl voraus oder ändere den Entwurf, bis „Prüfen“ sagt, dass er stimmt. Tipps kommen einzeln.
exercises-start = Starten
exercise-panel = Übung
exercise-leave = Übung verlassen
exercise-your-strands = Deine Antwort: Wie viele Stränge?
exercise-your-crossings = Deine Antwort: Wie viele Kreuzungen?
exercise-build-note = Bearbeite den Entwurf auf der Zeichenfläche und drücke dann Prüfen.
exercise-check = Prüfen
exercise-hint = Tipp ({ $n } von { $total })
exercise-hints = Tipps
exercise-reveal = Lösung zeigen
exercise-correct = Richtig — gut gemacht!
exercise-not-yet = Noch nicht. Versuche es noch einmal oder hole dir einen Tipp.
exercise-no-guess = Gib zuerst deine Antwort ein.
exercise-error = Dieser Entwurf kann nicht geprüft werden: { $msg }
exercise-answer-strands =
    { $n ->
        [one] Die Lösung ist { $n } Strang.
       *[other] Die Lösung sind { $n } Stränge.
    }
exercise-answer-crossings =
    { $n ->
        [one] Die Lösung ist { $n } Kreuzung.
       *[other] Die Lösung sind { $n } Kreuzungen.
    }
exercise-answer-design = Die Lösung, neben deinem Entwurf gezeichnet:
exercise-open-answer = Lösung als Kopie öffnen
exercise-answer-fingerprints = Jeder Entwurf mit passenden Strängen wird angenommen: { $n ->
        [one] { $n } Strang
       *[other] { $n } Stränge
    } mit { $passes } Durchgängen.
exercise-source = Nach: { $source }
corpus-title = Historisches Korpus
corpus-note = Rekonstruktionen von Flechtwerk aus Handschriften und behauenen Steinen, gezeichnet als Entwürfe — nie Fotografien. Jede nennt ihre Quelle und wo ein lizenziertes Bild zu sehen ist.
corpus-filter = Nach Region filtern

## Worksheets: the printed text, then the dialog

worksheet-title = Keltischer Knoten: Zähle die Stränge
worksheet-answer-key = Lösungen
worksheet-name = Name
worksheet-class = Klasse
worksheet-date = Datum
worksheet-prompt-l1 = Verbinde die Punkte mit Diagonalen und vervollständige das Geflecht. Wie viele Stränge hat es?
worksheet-prompt-l2 = Vervollständige die Bögen und flechte abwechselnd über und unter. Zähle die Stränge und schreibe ggT(p, q) auf.
worksheet-prompt-l3 =
    { $target ->
        [one] Die Hälfte der Brüche ist markiert. Ergänze die übrigen, sodass der Knoten { $target } Strang hat. Prüfe: Stränge ≡ ggT + Brüche (mod 2).
       *[other] Die Hälfte der Brüche ist markiert. Ergänze die übrigen, sodass der Knoten { $target } Stränge hat. Prüfe: Stränge ≡ ggT + Brüche (mod 2).
    }
worksheet-level = Stufe { $n }
worksheet-grid-size = { $cols } × { $rows } Zellen
worksheet-check-bar = 10 mm - nachmessen, ob der Druck 1:1 ist
worksheet-alt-grid = Ein Punktraster aus { $cols } mal { $rows } Zellen mit { $pitch } mm Abstand.
worksheet-answer = Lösung: { $strands }.
worksheet-answer-gcd = Lösung: { $strands }; ggT({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Lösung: { $strands }; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer =
    { $n ->
        [one] Der fertige Knoten hat { $n } Strang, in der Zeichnung nummeriert.
       *[other] Der fertige Knoten hat { $n } Stränge, in der Zeichnung nummeriert.
    }
worksheet-dialog-title = Arbeitsblatt
worksheet-open = Arbeitsblatt…
worksheet-level-label = Stufe
worksheet-level-1 = Stufe 1: Punkte
worksheet-level-2 = Stufe 2: Punkte und Diagonalen
worksheet-level-3 = Stufe 3: Konstruktion und die Hälfte der Brüche
worksheet-set = Ein Satz aus allen drei Stufen
worksheet-steps = Gezeichnete Schritte nach Bain
worksheet-pitch = Punktabstand
worksheet-paper = Papier
worksheet-paper-a4 = A4
worksheet-paper-letter = Letter
worksheet-langs = Sprachen
worksheet-answer-key-label = Lösungen auf eigener Seite
worksheet-dyslexia = Legasthenie-freundlich (cremefarbenes Papier, klare Buchstaben, größere Abstände)
worksheet-design = Die Brüche auf Stufe 3 kommen aus dem aktuellen Entwurf ({ $cols } × { $rows } Zellen).
worksheet-plait = Der aktuelle Entwurf ist kein Raster: Es wird ein Geflecht der unten angegebenen Größe gezeichnet.
worksheet-cols = Spalten
worksheet-rows = Zeilen
worksheet-download = PDF herunterladen
worksheet-print = Drucken
worksheet-pages =
    { $n ->
        [one] { $n } Seite
       *[other] { $n } Seiten
    }
worksheet-true-size = Mit 100 % („Originalgröße“) drucken; der 10-mm-Balken prüft es.
worksheet-pitch-range = Der Punktabstand muss zwischen 5 und 25 mm liegen.
worksheet-unsupported = Arbeitsblätter brauchen ein Raster mit ganzen Zeilen.
worksheet-saved = Arbeitsblatt gespeichert.
