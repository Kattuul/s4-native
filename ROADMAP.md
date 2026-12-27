# Roadmap von Terra Renovata

Terra Renovata („das erneuerte Land“) macht Die Siedler III auf aktuellen Linux-Systemen spielbar. Diese Roadmap ist ausdrücklich **LLM- und Harness-agnostisch**. Ziele und Abnahmekriterien gelten unabhängig davon, ob ein Mensch oder ein automatisiertes Werkzeug daran arbeitet; es wird kein bestimmtes Modell oder Ausführungssystem vorausgesetzt.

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

## Ziel 4: Hochauflösende Grafik und Schrift

**Angestrebtes Ergebnis:** Boden, Gebäude, Figuren, Oberfläche und Schrift erscheinen optional in deutlich höherer Auflösung und bleiben als Siedler III erkennbar. Vorbild für den Umgang mit dem Original ist *Age of Empires II: Definitive Edition*.

**Ausgangslage:** Das Spiel zeichnet in Software ein Bild von höchstens 1280×720 Pixeln, das danach vergrößert wird. Höher aufgelöste Grafiken würden darin nur größer erscheinen, nicht schärfer. Für mehr Details müssen deshalb Grafiken und Zeichenweg gemeinsam erneuert werden.

**Gewählter Ansatz:** Die Grafiken werden lokal aus der eigenen Spielkopie per KI hochgerechnet. Einzelne wichtige Grafiken können später von Hand verbessert werden. Diese Fassung ist die Grundlage und füllt die Lücken, bis die langfristig geplante Neugestaltung (siehe unten) ein Motiv ersetzt.

**Arbeitsweise:** Die Iterationen bauen aufeinander auf. Jede liefert ein sichtbares oder messbares Ergebnis und endet mit einer Entscheidung des Maintainers: weiter, anpassen oder aufhören. Erst danach wird die nächste Iteration im Einzelnen geplant.

| Iteration | Inhalt | Ergebnis für die Entscheidung |
|---|---|---|
| 1. Stilprobe | Ein Gebäude, ein Siedler mit Laufanimation und ein Stück Boden werden lokal hochgerechnet; am Spiel ändert sich nichts. | Original und neue Fassung nebeneinander: Gefällt der Stil, bleibt die Animation ruhig, stimmen Transparenz, Schatten und Spielerfarben? |
| 2. Machbarkeit des Zeichenwegs | Die Stellen in `S3.EXE` finden, an denen Boden, Gebäude, Figuren, Oberfläche und Schrift gezeichnet werden; außerdem klären, welche Texte fest in Bildern stecken. | Dokumentierte Zeichenaufrufe und eine begründete Einschätzung, ob sie sich einzeln abfangen lassen. |
| 3. Durchstich | Eine einzige Grafikart im Spiel in höherer Auflösung ausgeben, zunächst mit den Originalgrafiken. | Gleiche Position, Verdeckung und Spiellogik wie im Softwarepfad; gemessene Bildrate. |
| 4. Schrift | Vom Spiel über Windows ausgegebene Texte in voller Auflösung zeichnen. | Lesbare Texte ohne Überläufe in Leiste und Menüs. |
| 5. Weitere Grafikarten | Boden, Gebäude, Figuren und Oberfläche nacheinander umstellen, jeweils einzeln prüfbar. | Je Grafikart ein Bildvergleich und eine Messung von Bildrate, Speicher- und Platzbedarf. |
| 6. Lokale Erzeugung | Ein Werkzeug, das die neuen Grafiken auf dem eigenen Rechner aus der eigenen Kopie erstellt. | Wiederholbarer Ablauf ohne Spielinhalte im Repository. |

**Stand:** Die Iterationen 1 bis 3 sind erreicht. `s3play --hd` (standardmäßig aus) zeichnet Gebäude, Figuren, Landschaftsobjekte, Schatten und Spielerfarben in doppelter Auflösung; damit ist Iteration 5 für diese Grafikarten vorweggenommen. Der Boden wird weich vergrößert oder, mit `--hd-ground eigen` und lokal erzeugten Kacheln, neu gezeichnet; die Oberfläche wird nur verdoppelt. Die Grafiken erzeugt `tools/hd/make_packs.py` lokal aus der eigenen Kopie (Iteration 6). Offen sind die Schrift (Iteration 4), die Abnahme des eigenen Bodens und die Oberfläche. Belege und Grenzen: `S3-HD` in `EVIDENZREGISTER.md`; Bedienung: `s3/README.md`.

**Abhängigkeiten:** Der Durchstich kam ohne den Grafikkarten-Pfad aus Ziel 3 aus: Das größere Bild entsteht auf der CPU aus der Objektliste des Spiels. Für höhere Vergrößerungen als 2× ist neu zu prüfen, ob dieser Pfad gebraucht wird.

**Zwischenlösung:** Bessere Filter für das fertige Bild, auf der Grafikkarte berechnet, können unabhängig davon erprobt werden. Sie glätten Kanten, fügen aber keine Details hinzu und ersetzen dieses Ziel nicht. Lizenzen von Filtern, KI-Modellen und Werkzeugen sind vor der Aufnahme zu prüfen.

**Abnahme:** Die neue Grafik ist ausdrücklich auswählbar, die Originalgrafik bleibt Standard; Spiellogik, Mauskoordinaten und Savegames sind unverändert; fehlt eine neue Grafik, erscheint das Original; Bildvergleiche und Messbedingungen liegen vor; weder originale noch daraus hochgerechnete Grafiken befinden sich im Repository oder in Veröffentlichungen.

### Neugestaltung der Grafiken in Blender

**Entscheidung des Maintainers (24.12.2026):** Langfristig werden alle Grafiken neu modelliert. Maßstab ist eine Darstellung in 4K, also der dreifachen Originalgröße bei einem Kartenausschnitt von 1280×720. Ein römisches Sägewerk und ein Wachturm sind als Probe bereits lokal entstanden.

**Umfang:** Die Grafikdateien enthalten ohne Schatten und Spielerfarben rund 1.400 Bilder von Landschaftsobjekten, 2.100 von Gebäuden, 48.100 von Figuren und 1.200 übrige (lokal gezählt).

| Schritt | Inhalt | Ergebnis für die Entscheidung |
|---|---|---|
| 0. Regeln und Bestand | Verzeichnis, welche Bildfolge was zeigt; Blickwinkel, Sonne, Maßstab und Farben festlegen. | Geprüfte Vorgaben, die für Landschaft, Gebäude und Figuren gelten. |
| 1. Musterszene | Sägewerk und Wachturm, dazu ein Baum, ein Stein, ein Rohstoffstapel, ein Stück Boden und ein laufender Träger. | Passt der Stil zusammen, und gelingen auch Animation und Spielerfarbe? |
| 2. Allgemeine Objekte | Bäume, Steine, Rohstoffe, Grenzmarkierungen, Gräber, Pilze und gemeinsame Tiere. | Vergleich im Spiel je Gruppe. |
| 3. Boden | Zuerst ein eigener Zeichenweg, dann Sand, Schnee, Sumpf, Wasser und der Nebel des Krieges. Kann parallel zu Schritt 2 laufen. | Gleiche Lage und Übergänge wie im Original; gemessene Bildzeit. |
| 4. Römer | Gebäude mit Baustufen, dann Arbeiter und Soldaten. | Ein vollständiges Volk im neuen Stil. |
| 5. Weitere Völker | Ägypter, Asiaten und Amazonen, jeweils wie Schritt 4. | Je Volk ein vollständiger Stand. |
| 6. Schiffe und Oberfläche | Schiffe, Leiste, Menüs und Symbole. | Vergleich im Spiel. |

**Regeln für jeden Schritt:** Stil, Werkzeuge und Abnahme regelt verbindlich die [Designrichtlinie für die Grafik](docs/designrichtlinie-grafik.md). Zusätzlich gilt:
- Ein Modell ist an keine Auflösung gebunden. Gerendert wird je Bildschirm in passender Größe, zweifach für WQHD und dreifach für 4K. Bevor größere Mengen entstehen, muss auch das Zusammensetzen im Spiel den Faktor 3 beherrschen.
- Jedes Motiv durchläuft dieselbe Folge: Original vermessen, modellieren, rendern, Umriss, Schatten und Lage vergleichen, im Spiel ansehen, Urteil des Maintainers.
- Figuren entstehen aus wenigen Grundkörpern mit gemeinsamem Skelett sowie austauschbarer Kleidung und Werkzeug.
- Solange ein neues Motiv fehlt, erscheint die hochgerechnete Fassung oder das Original.
- Ziel ist eine Bildzeit unter 13 ms (75 Hz). Platzbedarf und Bildzeit werden je Schritt gemessen.
- Auch eigene Modelle bilden das Original nach. Solange nicht geklärt ist, ob sie weitergegeben werden dürfen, bleiben Modelle und gerenderte Bilder lokal und gehören nicht ins Repository.

> Ziele 5–7 ergänzt am 26.12.2026; Fassung ohne Binäradressen und Originalinstruktionen.

## Gemeinsame erste Grundlage: Spieluhr semantisch klären (vor Ziel 5, 6 und 7)

> **Gekürzte Fassung – rechtliche Prüfung offen.** Die in dieser Fassung bearbeiteten Abschnitte zu G0 und Zielen 5–7 enthalten keine Originalinstruktionen, genauen Binäradressen oder Lift-Fundstellen. Ältere Doku-, Code- und History-Bestände sind davon nicht automatisch bereinigt und bleiben gesondert zu prüfen.

Alle drei Ziele leiten ihren Zustand aus der Spieluhr ab. Die projekteigene Auswertung erfolgt über `gamestate::current()`; `S3_CLOCK_TRACE=1` dient der lokalen Beobachtung. Gemessen wurden in 13 SDL-Dummy-Läufen Startwert 0, ausschließlich +4-Schritte, ein Median von 64 ms je Schritt, stehende Uhr bei Pause und weiterlaufende Uhr bei den untersuchten Spielmenüs. In den geprüften Ladefällen wurde die Uhr nicht aus dem Savegame wiederhergestellt und startete bei 0. Offen bleiben praktisches Überlaufverhalten, Geschwindigkeitsabhängigkeit, Kampagnen-/Briefing-/LAN-Kontexte und reale Hardware mit VSync. Details und Grenzen stehen in `EVIDENZREGISTER.md` S3-CLOCK.

## Ziel 5: Tag-Nacht-Rhythmus (nur Präsentation)

Angestrebtes Ergebnis: eine optionale, aus der Spieluhr abgeleitete Abdunklung im Render-Pfad. Originalverhalten bleibt Default; Spiellogik, Gastkoordinaten und Savegames bleiben unverändert. Arbeitspakete: Tageszeit-Kurve und Pause-Verhalten festlegen; das in G0 beobachtete Lade-Reset berücksichtigen und über eine optionale eigene Zeitbasis entscheiden; Umsetzung zuerst im Softwarepfad hinter `--day-night`/`S3_DAY_NIGHT` (default aus); Lesbarkeit von HUD, Menüs, Auswahlrahmen und Nebel festlegen; Unit-Tests und Frame-Vergleiche durchführen. Abnahme: ohne Flag pixelgleiche Ausgabe, mit Flag reproduzierbare Bildserie, Spiellogik und Savegames nachweislich unverändert, Evidenz mit Stufe und Grenzen. **[Annahme]** Ein eigener Tag-Nacht-Zyklus des Originals ist im Repo nicht belegt. **[Belegt für die geprüften Ladefälle]** Die Uhr startet dort nach dem Laden bei 0; ein eigener persistenter Zeitstand bleibt offen. **[Stand 27.12.2026]** Als experimentelle Option umgesetzt: Nachts wird nur die Karte dunkler und bläulich, Seitenleiste und Texte bleiben hell, auch mit `--hd`; im Launcher wählbar. Offen bleiben die Abnahme auf echtem Bildschirm und der Savegame-Nachweis (S3-DAYNIGHT).

[Stand 26.12.2026, gekürzte Fassung: Das optionale Präsentationsinkrement ist integriert; 92/92 Rust- und 17/17 Pack-Tests sowie Release-/CLI-Prüfungen bestehen. Roh-Kompositionsproben bestätigen Default-off-Fälle nur im Bereich Uhr 0–776/Sequenz 1–800 und die Tint-Formel an zehn Proben bis Uhr 15000/Faktor 140 (jeweils nur Scene-Wert 0; Alias-Übertragung inferenziell); frühe Intro-/Hauptmenüframes sind in 15 Paarvergleichen byte-identisch. Nicht abgeschlossen sind Map-weite Default-Identität, Spiellogik-Speicherabzüge, reale Präsentation und Save-Bytegleichheit. Der Save-Vergleich ist `inconclusive_low_power` (nur Faktor 254–255, keine Kompositionsprobe); ein aussagekräftiger Test erfordert Speichern bei Uhr ≥ 7000 mit Tint-Nachweis. Details: `EVIDENZREGISTER.md` S3-DAYNIGHT.]

## Ziel 6: Wechselnde Jahreszeiten (Grafik-Pakete über HD-Mechanik)

Angestrebtes Ergebnis: optionale Saison-Grafikpakete über die vorhandene HD-Pack-Mechanik; die Saison wird aus der Spieluhr abgeleitet. Spiellogische Folgen sind ausdrücklich ausgelagert. Arbeitspakete: Saison-Kurve und Start-Saison festlegen; saisonrelevante Motive inventarisieren; Pack-Format und Fallback-Kette Saison-Paket → normales HD-Paket → Original verdoppelt festlegen; Werkzeug und Laufzeitwechsel mit synthetischen Tests erweitern; Speicherbedarf und Ladezeiten messen. Bestehende Packs müssen weiter funktionieren oder eine klar gemeldete Versionierung erhalten. Abnahme: ohne Saison-Packs/Flag unverändertes Verhalten, mit Packs reproduzierbarer Wechsel an protokollierten Uhrwerten, dokumentierter Fallback, unveränderte Savegames und Spiellogik sowie Evidenz S3-SEASONS. **[Offen]** saisonrelevante Motive, echte Packs, Speicherbedarf und Ladezeiten. In den G0-Ladefällen beginnt die abgeleitete Saison nach dem Reset mit Frühling; eine eigene persistente Zeitbasis bleibt eine Maintainer-Entscheidung.

## Ziel 7: Manuelle Arbeitersteuerung

Angestrebtes Ergebnis: optionale direkte Befehle an einzelne Siedler/Träger; die Original-KI bleibt Standard. Zuerst sind Savegame- und LAN-Fragen sowie lesendes Reverse-Engineering zu klären, erst danach eine kleine Befehls-Injektion hinter einem eigenen Flag. **[Belegt differenziert]** Die Hooks von `gamestate`/`mousescroll`/`hd`/`wide` lesen während des Laufs nur; `slotmenu.rs` (`--slot-names`) enthält bereits begrenzte Laufzeit-Schreibzugriffe und Gast-Aufrufe für Menü-/Speicherslot-Zustand. Schreibzugriffe auf Einheiten-/Auftragszustand sind davon nicht abgeleitet und bleiben eine gesondert zu prüfende Kategorie. Empfohlen, nicht bewiesen: Befehle als synthetische Original-Eingaben und zunächst nur Einzelspieler. Abnahme: dokumentierte Savegame-/LAN-Entscheidung, RE-Befunde mit Quelle und Grenzen, Originalverhalten als regressionsgetesteter Default, Savegame-Rundlauf und geklärte Veröffentlichungsgrenzen. **[Offen]** Einheitenstrukturen, Auftrags-Funktionen, Savegame-Inhalt und LAN-Langzeitsynchronisation.

## Priorisierte Reihenfolge-Empfehlung

1. G0 — Spieluhr semantisch klären und Messgrenzen dokumentieren.
2. Ziel 5 — Tag-Nacht-Rhythmus als risikoarmes Präsentationsinkrement.
3. Ziel 6 — Jahreszeiten über die HD-Pack-Mechanik.
4. Ziel 7 — manuelle Arbeitersteuerung erst nach Savegame-/LAN- und Rechtsklärung; lesende Klärung kann parallel laufen, solange nichts geschrieben wird.

## Annahmen vs. Belegtes (Übersicht)

**[Belegt für die genannten Messbedingungen]** Uhr-Startwert 0, +4-Schritte, Median 64 ms unter SDL-Dummy-Bedingungen, Pause-Verhalten, untersuchten Menü-Fälle und Lade-Reset in den geprüften Fällen. **[Belegt differenziert]** vorhandene lesende Hook-Pfade und der begrenzte schreibende `slotmenu`-Präzedenzfall. **[Offen]** Überlauf in der Praxis, Geschwindigkeitsabhängigkeit, weitere Spielkontexte, saisonrelevante Motive, Einheiten-/Auftragsstrukturen, Savegame-Inhalt und LAN-Langzeitsynchronisation. **[Annahme]** ein fehlender Original-Tag-Nacht-Zyklus und die Beschränkbarkeit von Ziel 7 auf den Einzelspieler. **[Offen zur rechtlichen Prüfung]** ältere Analyse-Doku, Adresskonstanten im Code, Commit-Nachrichten und Git-History.

## Funktionswünsche

Noch nicht eingeplant; Umfang und Reihenfolge sind offen.

### Speicherslots selbst benennen

**Wunsch:** Spielstände sollen beim Speichern einen eigenen Namen erhalten können, der auch beim Laden sichtbar ist. Die Eingabe findet direkt im Speichermenü des Spiels statt, nicht im Launcher.

**Stand:** Umgesetzt mit `s3play --slot-names` (standardmäßig aus). Die Namen stehen in `Save/slotnames.txt`, Format und Dateinamen der Spielstände bleiben unverändert. Belegte Slots fragen vor dem Überschreiben nach. Bedienung: `s3/README.md`.

**Noch zu prüfen:** Slotnamen im Breitbild und das Beenden der Partie, während ein Name getippt wird.

## Querschnitt und Abschlusskriterium

- Vor Implementierungsbeginn den jeweiligen Ist-Zustand und offene Fragen in `EVIDENZREGISTER.md` festhalten.
- Nach jeder Änderung Tests, manuelle Prüfung und verbleibende Grenzen getrennt ausweisen.
- `docs/STATUS.md` für den veröffentlichten Projektstatus pflegen; die root-`STATUS.md` bleibt ausschließlich lokal.
- Ein Ziel ist erst abgeschlossen, wenn Code, Dokumentation, Regressionstests und Abnahmekriterien gemeinsam erfüllt sind.

## Ausdrückliche Nicht-Ziele

- Verzerrendes Stretching oder beschneidendes Cropping als vermeintliches echtes Widescreen.
- Eine standardmäßig erzwungene neue Steuerung oder ein entfernter Software-Renderer.
- Veröffentlichung von Spielinhalten, daraus hochgerechneten Grafiken, Nachbildungen ohne geklärte Rechte, generiertem Code, Savegames, Logs oder gebauten Spiel-Binaries.
