# DRAFT — machine-assisted, awaiting native review
# Exportdialog (Fertigung), fab-*-Prüfmeldungen, Assistenten, Hilfslinien und Messen.

## Purposes
purpose-transfer = Transferbogen
purpose-cut-stencil = Schneideschablone
purpose-laser = Laser
purpose-plotter = Plotter
purpose-cnc = CNC
purpose-solid = Volumenkörper (3D)
purpose-chart = Zählmuster (Textil)
export-purpose-later = { $purpose } (kommt später)

## Profile, Material, Tool
export-profile = Profil
export-material = Material
export-tool = Werkzeug
export-tool-none = Kein Werkzeug
export-gate-never-laser = nie lasern (PVC)
export-gate-laser-only = nur Laser
export-gate-thickness = { $t } mm dick, der Schneider nimmt { $max } mm
confidence-verified = Geprüft
confidence-supported = Belegt
confidence-convention = Üblich
confidence-unverified = Ungeprüft
export-tested-by = getestet von { $who } am { $date }
export-untested = nicht von Ihnen getestet
export-min-bridge = Mindeststeg { $mm }
format-dxf = DXF

## Cut stencil settings
export-frame-margin = Rahmenbreite
export-frame-margin-note = Mindestens 10 mm; 15 mm ist voreingestellt.
export-tracing-tool = Nachgezogen mit
tracing-pencil05 = Bleistift 0,5 mm
tracing-pencil07 = Bleistift 0,7 mm
tracing-fineliner04 = Fineliner 0,4 mm
tracing-paint = Pinsel, Rolle oder Spray
export-pencil-offset = Stiftversatz
export-calibrate = Kalibrieren…
export-tear-test = Reißtest…
export-registration = Passer
registration-crosshair = Fadenkreuz-Schlitze
registration-tick = Löcher für Bleistiftmarken
registration-none = Keine
export-registration-pair = Marken ohne Rapport
export-repeat = Rapportlänge
export-flip-set = Satz wenden
export-two-layer = Zweilagiger Satz (oben und unten)
export-mat-tiling = Auf die Schneidematte aufteilen
export-stencil-edits =
    { $n ->
        [one] { $n } Schablonenänderung aus einer Korrektur
       *[other] { $n } Schablonenänderungen aus Korrekturen
    }
export-stencil-edits-clear = Änderungen rückgängig machen

## Laser and plotter settings
export-kerf-mode = Schnittfuge
kerf-profile-default = Vorgabe des Profils ({ $mode })
kerf-baked = In die Geometrie eingerechnet
kerf-cam = Der Schneidsoftware überlassen
kerf-none = Keine
export-kerf = Schnittfugenbreite
export-kerf-effective = Verwendet: { $mode }, { $mm }
export-layers = Ebenen
export-score = Ritzen
score-centrelines = Mittellinien
score-edges = Bandkanten
score-none = Nichts
export-score-under-gaps = Ritzlinie an unteren Kreuzungen unterbrechen
export-engrave-regions = Felder gravieren
export-engrave-parity = Welche Felder
parity-both = Alle
parity-a = Schachbrett A
parity-b = Schachbrett B
export-engrave-ribbons = Bänder gravieren
export-laser-stencil = Durchgeschnittene Schablone (Rahmen- und Inselprüfung)
export-plotter-mode = Plotterbetrieb
plotter-cut = Messer (Bandumrisse)
plotter-draw = Stift (Mittellinien)
export-order = Pfadreihenfolge
order-strand = Nach Strang
order-layer = Wie gezeichnet
order-inner-first = Innen zuerst
export-under-gap = Untere Lücke
export-under-gap-none = keine
export-pen-width = Stiftbreite

## Preview and validation
export-preview-stencil = Vorschau — Ansicht Schablonenvorschau
export-preview-layers = Vorschau — Schneid-, Ritz- und Gravurebenen
size-width-conflict = Ein Band von { $width } mm ist zu breit für eine Zelle von { $cell } mm. Vergrößere die Ausgabe oder verringere die Bandbreite im Stil.
hint-break-grid = Klicke auf einen Punkt, um das Geflecht umzulenken. Oder verwende Pfeiltasten und Eingabetaste.
style-preset-manage = Vorgaben verwalten und Stil zurücksetzen
proof-previous = Vorherige Vorschau. Die aktuellen Einstellungen wurden noch nicht bestätigt.
proof-failed = Ausgabe nicht möglich. Größe und Geometrie prüfen.
proof-reset-size = Entwurfsgröße wiederherstellen
proof-try-scale = Ausgabevorschau · Maßstab × { $factor }
proof-try-gap = Dokumentvorschau · Alle Abstände auf { $gap }
proof-occurrences = { $n } Stellen
proof-narrow-bridges = { $n } Stege sind zu schmal
proof-all-locations = Alle Stellen anzeigen
proof-hide-locations = Stellen ausblenden
proof-locate = Anzeigen
proof-return = Zurück zum Befund
proof-job-only = Nur die Ausgabegröße ändert sich. Der Entwurf behält seine Maße.
proof-edit-style = Dies ändert alle Abstände im Dokument, auch für andere Ausgaben. Prüfe vor dem Anwenden die Vorschau.
proof-apply-output = Ausgabegröße übernehmen
proof-apply-style = Dokument ändern
proof-style-changed = Dokumentstil geändert.
proof-no-improvement = Die Fehlerzahl sinkt nicht. Versuche eine andere Größe oder ein anderes Material.
proof-trial-failed = Keine brauchbare Vorschau. Versuche eine größere Ausgabe oder ein anderes Material.
export-paths =
    { $n ->
        [one] { $n } Pfad
       *[other] { $n } Pfade
    }
export-islands =
    { $n ->
        [one] { $n } Insel
       *[other] { $n } Inseln
    }
proof-try-margin = Vorschau mit Rahmenbreite { $margin }
proof-apply-margin = Rahmenbreite übernehmen
proof-margin-frame = Die längste Rahmenseite bleibt gleich. Die Motivgröße passt sich dem Platz im Rahmen an.
proof-margin-art = Die Motivgröße bleibt gleich. Die Außenkante des Rahmens verschiebt sich.
proof-fab-boundary = Das fertige Motiv umfasst die Pfade für diesen Zweck ohne Rahmen. Schnitt- und Werkzeugpfade können über die Bandkanten in der Analyse hinausragen.
export-narrowest-bridge = schmalster Steg { $mm }
export-validation = Prüfung
export-validating-layout = Wird angeordnet…
export-validating-checks = Wird geprüft…
export-validating-preview = Vorschau wird gezeichnet…
export-no-knot = Der Entwurf lässt sich nicht flechten.
export-errors = Fehler
export-warnings = Warnungen
export-notes = Hinweise
export-show-location = Zeigen, wo das ist
export-measured = gemessen { $measured }
export-measured-limit = { $measured }, Grenze { $limit }
export-loc-point = bei { $x } × { $y } mm
export-loc-island = Insel { $id } bei { $x } × { $y } mm
export-loc-bridge = Steg an Kreuzung { $id } ({ $x } × { $y } mm)
export-loc-crossing = Kreuzung { $id }
export-loc-strand = Strang { $id }
export-loc-path = { $layer } Pfad { $id }
export-loc-layer = Ebene { $layer }
export-loc-page = Seite { $page }
export-blocked = { $errors ->
        [one] { $errors } Fehler blockiert den Export.
       *[other] { $errors } Fehler blockieren den Export.
    }
export-force = Erzwingen
export-force-title = Trotz dieser Fehler exportieren?
export-force-note = Die Datei vermerkt, dass der Export erzwungen wurde. Der Schneider kann Teile erzeugen, die herausfallen oder reißen.
export-force-confirm = Export mit diesen Fehlern erlauben
export-do-forced = Trotzdem exportieren
export-saved-forced = Trotz Fehlern exportiert: { $name }
history-apply-fix = Korrektur: { $fix }

## Words used in report messages
fab-word-window = Fenster
fab-word-gap = Lücke
fab-word-cut = Schnitt
fab-word-score = Ritzen
fab-word-engrave = Gravur
fab-word-registration = Passer

## knotwork-fab report messages
fab-c01-island = Ein Stück von { $area } würde herausfallen (eine Insel).
fab-c01-not-computed = Für dieses Layout wurden keine Inseln berechnet.
fab-c02-bridge = Steg { $width } ist schmaler als { $required }.
fab-bridge-below = Vor dem Runden liegt die Stegbreite knapp unter dem Mindestwert von { $required }.
fab-feature-below = Vor dem Runden liegt das Maß für „{ $feature }“ knapp unter dem Mindestwert von { $min }.
fab-c02-not-measured = Für dieses Layout wurden keine Stege gemessen.
fab-c03-feature = { $feature } ist { $width } breit, unter dem Minimum { $min }.
fab-c04-small-part = Ein loses Teil ist kleiner als { $min }.
fab-c05-bed-fit = Der Entwurf ({ $w } × { $h }) passt nicht auf { $bed } ({ $bed_w } × { $bed_h }).
fab-c05-job-size = Der Auftrag ({ $w } × { $h }) ist größer als { $bed } ({ $bed_w } × { $bed_h }).
fab-c06-open =
    { $count ->
        [one] { $count } Schnittpfad ist offen.
       *[other] { $count } Schnittpfade sind offen.
    }
fab-c07-duplicate = Zwei Schnittsegmente liegen übereinander (ein Doppelschnitt).
fab-c08-forbidden = Die Datei enthält ein Element, das dieses Profil ablehnt ({ $construct }).
fab-c08-stroke-as-geometry = Striche würden als Umrisse geschnitten ({ $construct }).
fab-c09-paths = { $count } Pfade überschreiten das Budget dieses Profils von { $max }.
fab-c09-nodes = { $count } Knotenpunkte überschreiten das Budget dieses Profils von { $max }.
fab-c10-empty = Es gibt nichts zu schneiden.
fab-c10-format-not-accepted = Dieses Profil nimmt keine { $format }-Dateien an.
fab-c10-implausible-size = Eine Größe von { $size } wirkt unplausibel; prüfen Sie die Einheiten.
fab-c10-unit-decl = Die { $format }-Datei kann ihre Einheiten für dieses Profil nicht angeben.
fab-c11-colour-clash = Zwei Ebenen teilen sich die Farbe der Ebene { $layer }.
fab-c11-layer-missing = Das Profil hat keine Farbe für die Ebene { $layer }.
fab-c12-negative = Der Stiftversatz ist negativ.
fab-c12-offset-refused = Ein Stiftversatz von { $offset } würde ein Fenster schließen; höchstens { $max } funktioniert.
fab-c12-offset-too-large = Ein Stiftversatz von { $offset } ist mehr als die Hälfte der kleinsten Lücke ({ $gap }).
fab-c12-offset-with-paint = Ein Stiftversatz von { $offset } ist für Farbe eingestellt; Farbe braucht keinen.
fab-s03-bridge-length = Ein Steg von { $length } Länge ist länger als { $max }.
fab-s05-small-piece =
    { $count ->
        [one] { $count } Abfallstück ist kleiner als { $min } (Messerklinge).
       *[other] { $count } Abfallstücke sind kleiner als { $min } (Messerklinge).
    }
fab-s06-never-laser = { $material } darf nie gelasert werden ({ $profile }).
fab-s06-laser-only = { $material } wird nur per Laser geschnitten, nicht mit { $profile }.
fab-s06-thickness = { $material } ist dicker, als { $profile } schneiden kann.
fab-s06-clearance = { $material } ist dicker als der Walzenabstand von { $profile }.
fab-s06-blade-exposure = { $material } ist dicker als der Klingenüberstand von { $profile }.
fab-s06-width = Die Schablone ist breiter, als { $profile } für { $material } annimmt.
fab-s06-untested-material = { $material } wurde noch keinem Reißtest unterzogen.
fab-s07-no-frame = Die Schablone hat keinen Rahmen.
fab-s07-margin = Die Rahmenbreite liegt unter 10 mm.
fab-s07-margin-setting = Die eingestellte Rahmenbreite liegt unter 10 mm.
fab-s07-marks =
    { $count ->
        [one] { $count } Passermarke liegt nicht im Rahmen.
       *[other] { $count } Passermarken liegen nicht im Rahmen.
    }
fab-s09-scale-to-legal = Eine Vergrößerung des Entwurfs um × { $s } macht jeden Steg und jedes Detail zulässig.
fab-n01-depth = Ein V-Fräser mit { $bit }° schneidet { $depth } tief für ein Band von { $width }.
fab-n01-depth-stock = Die Schnitttiefe { $depth } lässt weniger als 1 mm von { $stock } Material übrig.
fab-n01-inlay = Intarsie: Tasche { $pocket } tief, Starttiefe des Einlegers { $start }, Leimfuge { $gap } (Einlegerband { $plug_width }); stellen Sie diese Werte im V-Carve-Intarsien-Werkzeugweg ein.
fab-n01-pocket-stock = Die Intarsientasche von { $depth } Tiefe lässt weniger als 1 mm von { $stock } Material übrig.
fab-n01-layers = Die CNC-Ebenen konnten nicht erstellt werden: { $error }
fab-k01-width = Die Bandbreite { $width } ist schmaler, als { $tool } arbeitet ({ $min }).
fab-k01-gap = Die Lücke { $gap } ist schmaler, als { $tool } braucht ({ $min }).
fab-k01-radius = Eine Innenkurve mit Radius { $radius } ist enger, als { $tool } folgen kann ({ $min }).
fab-c13-build = Der Körper konnte nicht erstellt werden: { $error }
fab-c13-manifold = Das Netz ist kein geschlossener Körper: offene Kanten { $edges }, gedrehte { $inconsistent }, eingeschnürte Ecken { $vertices }, entartete Dreiecke { $degenerate }.
fab-c13-shells = Der Körper zerfällt in { $shells } Teile.
fab-c13-ring-id = Der Innendurchmesser entspricht nicht { $id } der Ringgröße.
fab-c13-ring-stretch = Der Entwurf ist um { $pct } % gedehnt, um den Ring zu umlaufen ({ $design } für { $circumference }); bemessen Sie ihn mit dem Ring.
fab-c13-seam = Die Quelle ist nicht umlaufend: Ihre Ränder treffen an der Naht des Rings aufeinander.
fab-c13-wall = Der Querschnitt ist dünner als die Mindestwandstärke des Materials ({ $min }).
fab-c13-wire = Der Strang ist dünner als die Mindestdrahtstärke des Materials ({ $min }).
fab-c13-mesh = Dreiecke: { $triangles }, { $volume }, Querschnitt { $section } { $width } × { $thickness }, Flechthöhe { $weave_height }.
fab-c13-weight = Etwa { $grams } in diesem Material.
fab-c13-overhang = { $pct } % der Oberfläche hängen wie platziert mehr als 45° über; Stützen sind nötig.
fab-c03-clearance = Eine Öffnung zwischen Strängen ist schmaler als der Mindestabstand des Materials ({ $min }).
fab-c03-detail = Die Flechthöhe liegt unter dem kleinsten Detail des Materials ({ $min }).
fab-m01-triangles = Das Netz hat mehr als { $max } Dreiecke.

## Fixes
fab-fix-scale-to-legal = Um × { $s } auf { $w } × { $h } skalieren
fab-fix-widen-gap = Lücke auf { $gap } verbreitern
fab-fix-widen-gap-all = Jede Lücke auf { $gap } verbreitern
fab-fix-add-bridge = Steg hinzufügen ({ $width })
fab-fix-merge-island = Insel wegschneiden
fab-fix-simplify = Auf { $tol } vereinfachen
fab-fix-split-pages = Auf die Schneidematte aufteilen
fab-fix-auto-close = Pfade innerhalb { $tol } schließen
fab-fix-remove-construct = Entfernen
fab-fix-remove-duplicate = Doppelschnitt entfernen
fab-fix-switch-profile = { $profile } verwenden
fab-fix-switch-material = { $material } verwenden
fab-fix-set-pencil-offset = Stiftversatz auf { $offset } setzen
fab-fix-set-frame-margin = Rahmenbreite auf { $margin } setzen
fab-fix-reduce-depth = V-Fräser mit { $bit }° verwenden
fab-fix-thicken-strand = Strang auf { $to } verstärken
fab-fix-island-gone = Diese Insel gibt es nicht mehr; es wird neu geprüft.
fab-fix-needs-caller = Diese Korrektur braucht eine Wahl von Ihnen (Profil, Material oder Platzierung).
fab-fix-not-applicable = Diese Korrektur greift hier nicht.

## Export notes
fab-note-72dpi = Silhouette Studio behält die Größe nur bei 72 dpi; prüfen Sie die Größe nach dem Import.
fab-note-bureau-test-cut = Dienstleister berechnen Fehlschnitte; bestellen Sie zuerst einen kleinen Test.
fab-note-dxf-size = Silhouette Studio ignoriert DXF-Einheiten; prüfen Sie nach dem Import, dass 1 Einheit = 1 mm ist.
fab-note-easel-dxf = Easel braucht verbundene DXF-Pfade; sie sind verbunden.
fab-note-glowforge-score = Glowforge schneidet jeden Strich; stellen Sie die blaue Ebene auf Score.
fab-note-missing-glyph = Das Zoomorph-Glyph { $glyph } ist nicht installiert; seine Enden werden als Spitzen gezeichnet.
fab-note-kerf-baked = Die Schnittfuge ist in die Umrisse eingerechnet.
fab-note-kerf-cam = Stellen Sie in der Schneidsoftware einen Schnittfugenversatz von { $kerf } ein.
fab-note-knife-tape = Alle vier Seiten auf der Matte festkleben; höchstens 11 Zoll breit.
fab-note-mat-tiled =
    { $sections ->
        [one] { $sections } Mattenabschnitt, ausgerichtet an den Passermarken.
       *[other] { $sections } Mattenabschnitte, ausgerichtet an den Passermarken.
    }
fab-note-one-sheet = Schneiden Sie jeweils einen Folienbogen.
fab-note-tabs = Knotwork Studio fügt keine Haltestege hinzu; die Stege halten die Teile.
fab-note-tool-case-leather = Das Leder vor dem Punzieren anfeuchten.
fab-note-tool-oak-gap = In Eiche die Lücke mindestens 3,5 mm halten.
fab-note-two-layer = Zwei Schablonen: Oben und unten teilen sich die Passermarken.
fab-note-weed-negatives = Die ausgeschnittenen Fenster entgittern, bevor die Schablone abgehoben wird.
fab-note-xtool-unverified = xTool verwendet die Palette von LightBurn; noch nicht an Hardware getestet.
fab-note-casting-shrink = Gussmetall schrumpft nach dem Polieren um etwa 3 %; die Gießerei hält die Ringgröße ein.
fab-note-stl-units = STL hat keine Einheiten: Die Zahlen sind Millimeter.
fab-note-obj-units = OBJ hat keine Einheiten: Die Zahlen sind Millimeter (mit Maßstab 1 in eine Millimeter-Szene importieren).
fab-note-document-embedded = Das Knotwork-Dokument steckt im 3MF.
fab-note-inlay = Der Einleger (INLAY_M) ist gespiegelt und liegt rechts der Tasche (INLAY_F).
fab-note-heightmap = Weiß ist die Oberseite eines oberen Durchgangs, Schwarz der Hintergrund; der Maßstab steht im PNG-Text "knot:heightmap".

## Material notes
fab-material-note-pet-100 = Am leichtesten zu schneiden, am wenigsten haltbar; leicht genug, um im Wind abzuheben.
fab-material-note-pet-190 = Plotter-Standard; etwas weniger haltbar als 10 mil.
fab-material-note-pet-250 = Die meistgenutzte Folie drinnen; feine Details gelingen.
fab-material-note-pet-360 = Rollen nur auf ebenen Flächen; nicht für feine Zierarbeit.
fab-material-note-petg-laser = Laser-Material von Dienstleistern; ein Rahmen ist nötig.
fab-material-note-pp-sheet = Keine Herstellerangaben; machen Sie einen Reißtest, bevor Sie sich darauf verlassen.
fab-material-note-ldpe = Gelaserte Buchstabenschablonen; für Spray.
fab-material-note-lldpe = Material für Spritzpistolen; Rollen und Pinsel nicht empfohlen.
fab-material-note-board = Nur Laser; 1 mm Luft lassen.
fab-material-note-vinyl = Einweg; nie lasern (PVC).
fab-material-note-card-diode = Karton für einen Diodenlaser.
fab-material-note-cast-shrink = Gussmetall schrumpft nach dem Polieren um etwa 3 %.

## Calibration wizards
cal-pencil-title = Stiftversatz kalibrieren
cal-tear-title = Reißtest erfassen
cal-base = { $material } wird kalibriert; das Ergebnis wird als Ihr eigenes Material gespeichert.
cal-pencil-step1 = Schneiden Sie das 20-mm-Testquadrat.
cal-download-square = Testquadrat herunterladen (SVG)
cal-pencil-step2 = Fahren Sie das Fenster dreimal mit Ihrem Stift nach.
cal-pencil-step3 = Messen Sie die Außenkante des Graphits und geben Sie die Werte in mm ein.
cal-readings = Messwerte (mm)
cal-pencil-result = Stiftversatz { $mm } mm
cal-err-too-few = Geben Sie mindestens drei Messwerte ein.
cal-err-unreadable = Ein Messwert ist keine Zahl.
cal-err-spread = Die Messwerte weichen um mehr als 0,2 mm voneinander ab; messen Sie erneut.
cal-err-no-survivor = Kein Steg hat gehalten; versuchen Sie ein dickeres Material.
cal-tear-help = Schneiden Sie das Prüfstück, dann 20-mal nachzeichnen, 20-mal rollen und 5-mal wischen. Entfernen Sie das Häkchen bei jedem gerissenen Steg.
cal-tear-width = Stegbreite
cal-tear-cell = Steg { $w } mm × { $l } mm hat gehalten
cal-tear-result = Mindeststeg { $min }, längster Steg { $len }
cal-who = Getestet von
cal-tool = Werkzeug
cal-save = In meinen Materialien speichern
cal-saved = { $material } gespeichert
cal-save-failed = Fertigungseinstellungen konnten nicht gespeichert werden: { $msg }
cal-download-preset = Materialdatei herunterladen

## Fit wizards
fit-field-open = An Feldgröße anpassen…
fit-length-open = An Länge anpassen…
fit-field-title = An Feldgröße anpassen
fit-length-title = An Länge anpassen
fit-field-width = Feldbreite
fit-field-height = Feldhöhe
fit-margin = Rand
fit-keep-cell = Zellgröße beibehalten
fit-field-row = { $cols } × { $rows } Zellen zu { $cell }: { $w } × { $h } mm, Spielraum { $slack }
fit-length-strip = { $border }: Der Pfad wird bei der Zellgröße des Stils auf die nutzbare Länge skaliert, die Zahl der Wiederholungen liegt fest.
fit-length-target = Länge
fit-length-excluded = Ausgenommen (Schnalle, Löcher)
fit-length-stretch = Dehnung (%)
fit-length-row = Wiederholungen: { $repeats } ({ $cells } Zellen) zu { $cell }, Dehnung { $stretch } %: { $length }
fit-length-spacer = und ein Zwischenstück von { $mm }
fit-intent = Eine Rasteränderung kann das Flechtmuster ändern und außen liegende Brüche entfernen. Verwenden Sie Drucken oder Exportieren, um nur die Größe zu ändern.
fit-positive = { $field } muss größer als 0 mm sein.
fit-nonnegative = { $field } muss mindestens 0 mm betragen.
fit-invalid-stretch = Geben Sie die Dehnung als Prozentzahl ein.
fit-current = Aktuell
fit-proposed = Vorschlag
fit-breaks = Brüche: { $n }
fit-cell = Zelle: { $cell }
fit-slack = Spielraum: { $slack }
fit-show-all = Alle { $count } Größen anzeigen
fit-none = Nichts passt; versuchen Sie ein größeres Feld oder einen kleineren Rand.
fit-apply = Anwenden
history-fit-field = An Feldgröße angepasst: { $cols } × { $rows }
history-fit-length = An Länge angepasst: { $repeats } Wiederholungen

## Tool-aware warnings (Style panel)
tool-ok = Der Entwurf passt zu diesem Werkzeug.

## Guides, dimensions and measure
tool-measure = Messen
    .tooltip = Ziehen, um eine Strecke und einen Winkel in mm zu messen
guides-title = Hilfslinien
guides-dimensions = Bemaßung
guides-snap = An Drehpunkten und Punkten einrasten
guides-help = Ziehen Sie eine Hilfslinie aus einem Lineal; ziehen Sie sie zurück auf das Lineal oder doppelklicken Sie sie, um sie zu entfernen.
guide-x = Senkrechte Hilfslinie bei { $pos }
guide-y = Waagerechte Hilfslinie bei { $pos }
guide-tooltip = Hilfslinie bei { $pos }: ziehen zum Verschieben, Doppelklick zum Entfernen
guide-remove = Hilfslinie entfernen
guide-axis = Richtung der Hilfslinie
guide-axis-x = Senkrecht
guide-axis-y = Waagerecht
guide-position = Position der Hilfslinie (mm)
guide-add = Hilfslinie hinzufügen
guides-clear = Hilfslinien löschen
snap-primary-dot = primärer Punkt
snap-secondary-dot = sekundärer Punkt
snap-pivot = Drehpunkt
measure-label = { $length } · { $angle }°
measure-readout = Gemessen: { $m }
measure-clear = Löschen
a11y-guide-added = Hilfslinie bei { $pos } hinzugefügt
a11y-guide-removed = Hilfslinie entfernt
