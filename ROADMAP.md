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

> Ziele 5–7 ergänzt am 26.12.2026. Zeilenangaben zu `s3/play/src/` beziehen sich auf den Stand inklusive `S3_CLOCK_TRACE` (dieser Branch).

## Gemeinsame erste Grundlage: Spieluhr semantisch klären (vor Ziel 5, 6 und 7)
Alle drei Ziele leiten ihren Zustand aus der Spieluhr ab. Belegter Ist-Zustand: Die Uhr liegt im Gast-Speicher bei `data + 0x2d2d8` (`CLOCK` in `s3/play/src/gamestate.rs:20`); `data` steht am Map-Loop-Hook in `ebp + 0x3a0` (`DATA`, `gamestate.rs:15`). Gelesen wird — sobald `gamestate` aktiviert ist: mit `--mouse-scroll`/`S3_MOUSE_SCROLL=1` (default aus; Freischaltung `main.rs:1241`) oder zusätzlich mit `S3_CLOCK_TRACE=1` (26.12.2026, dieser Branch; `main.rs:1243,1255-1256`, `gamestate.rs:45-53,122-126`) — einmal pro Map-Loop-Durchlauf am Hook `0x53dcc6` (`slotmenu::FRAME`, `slotmenu.rs:24`; Hook-Bedingung `gamestate.rs` `on_hook`). Laut Kommentar in `mousescroll.rs:14,18`: Schritt +4 je 64 ms bei Normalgeschwindigkeit; bei Pause steht die Uhr. Die Uhr wird als `i32` gelesen (`gamestate.rs:80`), Vergleiche laufen mit `wrapping_sub` (`mousescroll.rs:226`). Klick-Schwelle: < 15 Einheiten gilt als Klick (`HELD = 15 + 4`, `mousescroll.rs:14-15`). Weitere gelesene Größen am selben Hook: Kamera (`0x2d25c`, `gamestate.rs:19`), Pause (`ebp+0x220`, `gamestate.rs:16`), Chat (`ebp+0x408`, `gamestate.rs:17`), ausgewählte Siedler-Art `KIND` (`0x7dfd68`, −1 = keine, `gamestate.rs:24`) und Anzahlen `COUNTS` (`0x7ad620`, je 16 bit, `gamestate.rs:25,98`), letzte Auftrags-/Zeigerposition `ORDER` (`0x2d2e4`, `gamestate.rs:22`). Vorhandene Nachweiswerkzeuge: `S3_MOUSE_TRACE=1` protokolliert die Uhr im Trace (Trace-Aufruf `gamestate.rs:103`, Schalter `gamestate.rs:116-120`); `S4_PEEK=<hexaddr>@<secs>` gibt Gast-Dwords aus (`s3/play/src/main.rs:735-736`); `S4_FRAME_DUMP`/`S4_FRAME_AT` sichern Bilder (`main.rs:76-78,767-768`); neu auf diesem Branch (26.12.2026): `S3_CLOCK_TRACE=1` protokolliert je Map-Loop-Durchlauf Uhr, ΔUhr, Δms und Pause (`gamestate.rs:85-93,122-126`, Aktivierung `main.rs:1243`) — direkt das Messwerkzeug für die G0-Fragen 2–4.
Offene Fragen (Arbeitspaket G0): 1. Savegame-Persistenz: Wird die Uhr gespeichert und beim Laden wiederhergestellt? 2. Wertebereich: Startwert bei Neuspiel und geladenem Spiel; Überlaufverhalten (rechnerisch: 2³¹ Einheiten ÷ 4 Einheiten pro Schritt × 64 ms ≈ 397,7 Tage ≈ 1,09 Jahre bis zum i32-Überlauf; bei u32-Interpretation ≈ 795,4 Tage ≈ 2,18 Jahre — zu verifizieren, nicht anzunehmen). 3. Rate: Ändert eine Spielgeschwindigkeits-Einstellung des Originals den 64-ms-Schritt? 4. Kontexte: Verhalten in Menüs, Kampagnen, Briefing, LAN-Partien. Nachweis: Messreihe mit `S4_PEEK`/`S3_MOUSE_TRACE` bzw. `S3_CLOCK_TRACE` über Speichern/Laden, Pause, Geschwindigkeitsstufen; Ergebnis als neuer Abschnitt S3-CLOCK in `EVIDENZREGISTER.md`.

## Ziel 5: Tag-Nacht-Rhythmus (nur Präsentation)
Angestrebtes Ergebnis: Eine optionale, aus der Spieluhr abgeleitete Abdunklung/Tönung im Render-Pfad. Originalverhalten bleibt Default; Spiellogik, Gastkoordinaten und Savegames bleiben unverändert. Belegter Anschluss: `s3/play/src/filter.rs` lässt „den Gastframe und seine Koordinaten unverändert"; `hd.rs` setzt das Bild auf der CPU zusammen. Die Uhr steht über `gamestate::current()` bereit, sobald `gamestate` aktiviert ist (siehe G0; für das eigene Flag ggf. eigene Aktivierung wie `main.rs:1241-1243`). Arbeitspakete: 1. G0 abschließen; Tageszeit-Kurve definieren (Uhr-Einheiten → Helligkeit/Farbton über feste Tageslänge); Verhalten bei Pause festlegen. 2. Lade-Verhalten klären (hängt an G0-Frage 1; falls Uhr nicht persistiert: Tint springt beim Laden dokumentieren oder Tagesphase aus separater optionaler Datei führen — Maintainer-Entscheidung). 3. Implementation als Präsentationsschritt auf dem fertigen Frame, zuerst Softwarepfad; HD-Pfad und späterer Vulkan-Pfad gesondert. Flag z. B. `--day-night` / `S3_DAY_NIGHT`, default aus; Laufzeit-Umschaltung prüfen (Vorbild: Scroll Lock bei `--hd`). 4. Lesbarkeit festlegen: HUD, Menüs, Auswahlrahmen, Nebel des Krieges mit abgedunkelt oder ausgenommen; Menüs bleiben bei 800×600. 5. Tests: Unit-Tests der Kurve mit künstlichen Uhrwerten (Muster `mousescroll.rs`); Frame-Vergleiche über `S4_FRAME_DUMP` bei protokollierten Uhrwerten. Abnahme: Flag default aus; ohne Flag pixelgleiche Ausgabe zum vorherigen Build; mit Flag reproduzierbare Bildserie über einen virtuellen Tag mit protokollierten Uhrwerten; Spiellogik unverändert (Speicherabzug-Vergleiche mit/ohne Flag, Muster S3-WIDE); Savegame-Dateien bytegleich; Evidenzregister-Eintrag S3-DAYNIGHT mit Stufe und Grenzen. Grenzen/Risiken: [Annahme] Das Original hat keinen eigenen Tag-Nacht-Wechsel — im Repo nicht belegt, vor Planung zu verifizieren. [Offen] Uhr-Persistenz (G0) bestimmt, ob der Tint über Savegames stabil ist.

## Ziel 6: Wechselnde Jahreszeiten (Grafik-Pakete über HD-Mechanik)
Angestrebtes Ergebnis: Optionale Saison-Grafikpakete über die vorhandene HD-Pack-Mechanik; die Saison wird aus der Spieluhr abgeleitet (kein Savegame-Eingriff). Spiellogische Folgen (z. B. Wachstum im Winter) sind ausdrücklich nicht Teil dieses Ziels, sondern ein gesondertes, späteres Arbeitspaket. Belegter Anschluss: Das Pack-Verzeichnis liest `s3/play/src/main.rs:1193` aus `S3_HD_DIR` (Default `data_dir().join("hd")` = `~/.local/share/s3-native/hd`; dokumentiert in `s3/README.md:82`) und übergibt es an `hdpack.rs`; `s3/play/src/hdpack.rs` liest daraus die Pack-Dateien `{datei:02}.s3hd` (zweistellig nummeriert, `hdpack.rs:132`; Magic `S3HD0001`, ein Pack je Grafikdatei des Spiels, `hdpack.rs:1`); erzeugt werden sie lokal durch `tools/hd/make_packs.py` aus der eigenen Kopie. Fallback-Kultur: Fehlt ein Paket, wird das Original verdoppelt und das gemeldet. `boden.rs`/`karte.rs` zeichnen eigenen Boden (`--hd-ground eigen`); Bodenart „Schnee" existiert bereits als Kachel (`boden.rs:5,7`). Arbeitspakete: 1. G0 abschließen; Saison-Kurve definieren (Jahreslänge in Uhr-Einheiten, vier Saisongrenzen, Start-Saison bei Neu- und Ladenspiel). 2. Inventar: Welche Grafikdateien/Motive sind saisonrelevant (Bäume, Boden, ggf. Gebäude)? [Offen]. 3. Pack-Format-Entscheidung: saisonale Variante als Unterverzeichnis (`S3_HD_DIR/<saison>/`), Pack-Suffix oder Format-Version (`S3HD0002`). Fallback-Kette: Saison-Paket fehlt → normales HD-Paket → Original verdoppelt. Abwärtskompatibilität bestehender Packs wahren oder versionieren mit klarer Meldung. 4. Werkzeug: `make_packs.py` um Saison-Varianten erweitern (lokal, aus eigener Kopie). 5. Laufzeit-Wechsel während der Partie anhand der Uhr; Lade-Strategie (on-demand vs. vorab); Speicher beachten: Die heutigen Packs sind ~1,9 GB (`s3/README.md:82`); saisonale Vervielfachung ist zu messen, nicht zu schätzen. 6. Tests: künstliche Bilder wie in `tools/hd/test_packs.py`; `S3_HD_CHECK=1`-Vergleiche; Bildvergleiche je Saison an definierten Uhrwerten. Abnahme: Ohne Saison-Packs/Flag unverändertes Verhalten (Regression nach vorhandenem Muster). Mit Packs: reproduzierbarer sichtbarer Saisonwechsel an protokollierten Uhrwerten; fehlendes Saison-Paket löst den dokumentierten Fallback aus. Savegames unverändert (bytegleich); Spiellogik unangetastet (Speicherabzüge). Speicherbedarf und Ladezeiten je Saison gemessen; Evidenzregister-Eintrag S3-SEASONS. Grenzen: Rein grafisch in diesem Ziel; spiellogische Saison-Folgen wären gesondertes späteres Arbeitspaket mit eigener Savegame-/LAN-Klärung. [Offen] Saisonrelevante Motive und ihre Grafikdateien.

## Ziel 7: Manuelle Arbeitersteuerung
Angestrebtes Ergebnis: Optionale direkte Befehle an einzelne Siedler/Träger. Die Original-KI bleibt Standard. Tiefster Eingriff der drei Ziele: erst lesendes Reverse-Engineering, dann Befehls-Injektion; Savegame-Kompatibilität zuerst klären. Belegter Anschluss: `gamestate.rs` liest bereits Auswahl-Zustand (`KIND`, `COUNTS`) und `ORDER`. Ghidra-Tooling vorhanden: `tools/ghidra/ExportDecomp.java`, `DecompileAt.java`, `ApplyVtables.java`, `FindMoreCode.java`. Eingriffsmechanismen im Lifter (`tools/lift_s3.sh`): `--hook <addr>`, `--imm-from`/`--min-from`/`--add-const`, `--patch <TSV>` (`tools/lift/S3.EXE.patch.tsv`). Wichtige Grenze des Ist-Zustands [Belegt]: Alle bisherigen Hooks lesen nur den Gast-Speicher; Schreibzugriffe zur Laufzeit wären eine neue Kategorie — `wide.rs` schreibt nur vor Spielstart in die Slots ab `0x7ff10000` (`wide.rs:19`). Arbeitspakete: 1. Savegame- und LAN-Klärung zuerst (vor jeder Implementation): Was steht im Savegame über Einheiten/Aufträge? Verändern injizierte Befehle den Zustand so, dass alte Savegames inkompatibel werden? Bricht es die LAN-Synchronisation (DirectPlay belegt in `s3/README.md:121-123`: Das Spiel spielt über DirectPlay; der Host implementiert IDirectPlay4A selbst (`s4/host/src/dplay.rs`), die Spieler einer Session verbinden sich per TCP zum Host, der die Nachrichten weiterleitet (Relay); `docs/STATUS.md:13-18,45` belegt den Teststand: LAN auf virtual LAN und zwischen zwei realen Rechnern getestet, Langzeit-Synchronisation ungetestet)? Ergebnis: dokumentierte Entscheidung — [Empfehlung/Annahme] Ziel 7 zunächst auf den Einzelspieler beschränken. 2. Lesendes RE der Einheiten-/Träger-KI mit Ghidra: Einheitenstrukturen im Gast-Speicher identifizieren (Position, Auftrag, Pfad, Zustand), Auftragsvergabe-Funktionen lokalisieren (`DecompileAt.java` auf Kandidaten), `KIND`/`COUNTS`/`ORDER` mit der Auswahl verknüpfen. Alle Befunde mit Adressen, Quelle und Grenzen in `EVIDENZREGISTER.md`. 3. Injektionsweg entscheiden: (a) Befehle als synthetische Original-Eingaben reichen — Muster `mousescroll.rs` (Mittelklick wird als Rechtsdrag gereicht) — näher am Original und regressionssicherer [Empfehlung]; oder (b) direkte Schreibzugriffe/Funktionsaufrufe per `--hook` — neue Kategorie, höheres Risiko. 4. Kleine Implementation: genau ein Befehlstyp zuerst (z. B. „gehe zu Punkt X" für einen ausgewählten Träger), hinter eigenem Flag, default aus. 5. Tests: Unit-Tests der Befehlslogik mit künstlichem Game-State; In-Game-Traces; Regression des Originalverhaltens (Speicherabzug-Serien wie S3-WIDE); Savegame-Rundlauf. Abnahme: Savegame-/LAN-Entscheidung vor Implementation dokumentiert; RE-Befunde mit Adressen in `EVIDENZREGISTER.md` (Eintrag S3-UNITCONTROL); injizierte Befehle nur bei explizitem Flag; Originalverhalten Default und regressionsgetestet; LAN explizit ausgeschlossen oder gesondert nachgewiesen; Savegame-Rundlauf bestanden; Veröffentlichungsgrenzen prüfen (AGENTS.md, docs/LEGAL.md) — [Offen] ob RE-Befunde (Adressen, Pseudocode) committed werden dürfen (Vorbild: `tools/lift/S3.EXE.patch.tsv` existiert im Repo — Adressen mit SHA-256 der ersetzten Originalbytes, ausdrücklich ohne die Originalbytes selbst; `tools/lift/functions/` enthält bislang nur S4-Dateien, kein `S3.EXE.tsv`). Grenzen/Risiken: Höchstes Risiko der drei Ziele: erstmals schreibender Zugriff auf den Gast-Zustand; Desync-Gefahr im LAN; Savegame-Format; unbestimmte RE-Dauer [Annahme].

## Priorisierte Reihenfolge-Empfehlung
1. G0 — Spieluhr semantisch klären (Rate, Wertebereich, Pause-Verhalten, Savegame-Persistenz). 2. Ziel 5 — Tag-Nacht-Rhythmus (baut auf G0 + Präsentationsfilter-Muster auf; geringstes Risiko). 3. Ziel 6 — Jahreszeiten (baut auf Uhr-Kurve aus 5 und HD-Pack-Mechanik auf; mittleres Risiko). 4. Ziel 7 — Manuelle Arbeitersteuerung (erst nach geklärter Uhr und Savegame-Frage; lesende RE-Klärung kann parallel zu 5/6 laufen, solange nichts geschrieben wird).

## Annahmen vs. Belegtes (Übersicht)
[Belegt] Uhr bei `data+0x2d2d8`, Hook `0x53dcc6`, +4/64 ms, Pause steht, i32/`wrapping_sub` (`gamestate.rs:18-20,80`; `mousescroll.rs`; Aktivierung `--mouse-scroll` `main.rs:1241`, zusätzlich `S3_CLOCK_TRACE` auf diesem Branch `main.rs:1243`). [Belegt] `KIND`/`COUNTS`/`ORDER`/Kamera/Pause-Adressen (`gamestate.rs:15-28`). [Belegt] Hook-/Patch-Mechanismen (`tools/lift_s3.sh`). [Belegt] HD-Pack-Format `S3HD0001`, Dateiname `{datei:02}.s3hd`, Fallback „Original verdoppelt" (`hdpack.rs:1,132`); `S3_HD_DIR` gelesen in `main.rs:1193`, dokumentiert in `s3/README.md:82`. [Belegt] Ghidra-Skripte (`tools/ghidra/*.java`). [Belegt] Debug-Werkzeuge `S3_MOUSE_TRACE`, `S4_PEEK`, `S4_FRAME_DUMP` (`gamestate.rs:103,116-120`, `main.rs:735-736`, `s3/README.md`); `S3_CLOCK_TRACE` neu auf diesem Branch (`gamestate.rs:85-93,122-126`). [Belegt] Bisherige Hooks nur lesend; Schreiben nur vor Start (`wide.rs`-Slots) (`hd.rs`-Kopfkommentar, `gamestate.rs`, `wide.rs:19`). [Offen] Uhr: Startwert, Überlauf, Savegame-Persistenz, Geschwindigkeitsabhängigkeit, Menüs/LAN (Arbeitspaket G0). [Annahme] Original hat keinen Tag-Nacht-Zyklus (im Repo nicht belegt). [Offen] Saisonrelevante Grafikdateien/Motive. [Offen] Einheitenstrukturen, Auftrags-Funktionen, Savegame-Inhalt zu Einheiten. [Annahme/Empfehlung] Ziel 7 auf Einzelspieler beschränkbar.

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
