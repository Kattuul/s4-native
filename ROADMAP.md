# Roadmap

Diese Roadmap ist ausdrücklich **LLM- und Harness-agnostisch**. Ziele und Abnahmekriterien gelten unabhängig davon, ob ein Mensch oder ein automatisiertes Werkzeug daran arbeitet; es wird kein bestimmtes Modell oder Ausführungssystem vorausgesetzt.

## Leitplanken

1. Das Originalverhalten bleibt als Vergleichsmaßstab und Standard erhalten.
2. Moderne Darstellung soll den Charme des Originals bewahren, nicht nur technische Maximalwerte erreichen.
3. Jede Funktion wird mit reproduzierbaren Nachweisen und ihren Grenzen in `EVIDENZREGISTER.md` dokumentiert.
4. Eigene Spieledateien, generierter Lift-Code und gebaute Spiel-Binaries bleiben außerhalb des Repositories.
5. Die Reihenfolge beschreibt fachliche Abhängigkeiten, keine Zeit- oder Fertigstellungszusage.

## Ziel 1: Adaptiver Widescreen-Patch

**Angestrebtes Ergebnis:** Unterstützte Breitbildformate und Auflösungen ohne geometrische Verzerrung, ungewollten Beschnitt oder unbenutzbare HUD-Elemente.

**Arbeitspakete:**
- Hardcodierte 4:3-Grenzen in S3-Code, DirectDraw-/GDI-Schicht und Frontend lokalisieren.
- Festlegen, ob ein Breitbildformat mehr Kartenausschnitt zeigt und wie HUD, Menüs, Cursor und Mauskoordinaten verankert werden.
- 4:3-Verhalten als Standard und Regressionstest behalten; Breitbild schrittweise und optional einführen.
- Fenster-, Vollbild-, Monitor- und Bildwiederholratlogik mit dem neuen Renderformat verbinden.

**Abnahme:** Nachvollziehbare Herleitung der geänderten Grenzen; korrekte Eingabe auf dem gesamten sichtbaren Bereich; lesbares HUD; kein Stretching/Cropping als Ersatzlösung; 4:3- und Breitbildtests einschließlich Savegame-Laden.

## Ziel 2: Optional aktivierbare modernisierte Steuerung

**Angestrebtes Ergebnis:** Ein separat aktivierbares Eingabeschema, das moderne Bedienerwartungen erfüllt, ohne das Originalverhalten zu ersetzen.

**Arbeitspakete:**
- Bestehende Maus-, Tastatur-, Kamera- und Bildlaufbelegung vollständig erfassen.
- Konkrete Modernisierungen anhand dieser Bestandsaufnahme festlegen, statt ungeprüfte Neubelegungen einzuführen.
- Auswahl, Persistenz und sichtbaren Status der Steuerungsvariante definieren; Original bleibt Default.
- Wayland/X11, Fenster/Vollbild, relative Mausbewegung und Right-Drag gesondert prüfen.

**Abnahme:** Umschalten zur Laufzeit oder vor dem Start ist dokumentiert; keine Eingaben gehen im Originalmodus verloren; bekannte Cursor- und Right-Drag-Fälle sind regressionsgetestet; die neue Belegung ist vollständig beschrieben.

## Ziel 3: GPU-Rendering per Vulkan

**Angestrebtes Ergebnis:** Ein optionaler Vulkan-Pfad mit klar abgegrenztem Verantwortungsbereich und erhaltenem Software-Fallback.

**Arbeitspakete:**
- Zuerst festlegen, welche Stufen auf Vulkan verlagert werden: Präsentation, Filter/Passes oder Teile des eigentlichen Spiel-Renderers; diese Begriffe nicht gleichsetzen.
- Backend-Schnittstelle, Geräte- und Surface-Auswahl, Texturformate, Swapchain und Größenänderung definieren.
- Validierungsebenen, Fehlerfallback, Frame-Pacing und Ressourcenlebensdauer von Anfang an mitprüfen.
- Bildausgabe und Laufzeit gegen den vorhandenen Softwarepfad vergleichen.

**Abnahme:** Vulkan ist ausdrücklich auswählbar; der Softwarepfad funktioniert unverändert; Resize und Monitorwechsel sind behandelt; Validierungsfehler und Formatabweichungen sind behoben oder dokumentiert; Bildvergleiche und Messbedingungen liegen vor.

## Funktionswünsche

Noch nicht eingeplant; Umfang und Reihenfolge sind offen.

### Speicherslots selbst benennen

**Wunsch:** Spielstände sollen beim Speichern einen eigenen Namen erhalten können, der auch beim Laden sichtbar ist. Die Eingabe findet direkt im Speichermenü des Spiels statt, nicht im Launcher.

**Ist-Zustand:** Ein Klick auf einen Slot speichert sofort, ohne Namenseingabe (Spieltest vom 2026-12-23). Die Dateien heißen fest `slot 1.sav`, `slot 2.sav` und so weiter.

**Vor der Umsetzung zu klären:**
- Wo der Name gespeichert wird, ohne Format und Dateinamen der Original-Spielstände zu ändern, etwa in einer getrennten Datei.
- Wie sich Eingabefeld und Namen in das Speicher- und Lademenü des Spiels einfügen lassen.
- Wie Tastenkürzel während der Eingabe gesperrt werden; R schließt das Speichermenü derzeit.
- Ob vor dem Überschreiben eines belegten Slots eine Rückfrage erscheint; im Spielcode wurde bisher keine gefunden.

**Abnahme:** Namen lassen sich im Spiel ohne Launcher eingeben; sie bleiben nach einem Neustart erhalten; vorhandene Spielstände ohne Namen lassen sich weiter laden; das Originalverhalten bleibt Standard.

## Querschnitt und Abschlusskriterium

- Vor Implementierungsbeginn den jeweiligen Ist-Zustand und offene Fragen in `EVIDENZREGISTER.md` festhalten.
- Nach jeder Änderung Tests, manuelle Prüfung und verbleibende Grenzen getrennt ausweisen.
- `docs/STATUS.md` für den veröffentlichten Projektstatus pflegen; die root-`STATUS.md` bleibt ausschließlich lokal.
- Ein Ziel ist erst abgeschlossen, wenn Code, Dokumentation, Regressionstests und Abnahmekriterien gemeinsam erfüllt sind.

## Ausdrückliche Nicht-Ziele

- Verzerrendes Stretching oder beschneidendes Cropping als vermeintliches echtes Widescreen.
- Eine standardmäßig erzwungene neue Steuerung oder ein entfernter Software-Renderer.
- Veröffentlichung von Spielinhalten, generiertem Code, Savegames, Logs oder gebauten Spiel-Binaries.
