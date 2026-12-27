# Projektregeln von Terra Renovata

**Deutsch** · [English](AGENTS.en.md)

Diese Regeln gelten für Menschen und automatisierte Werkzeuge gleichermaßen. Sie sind ausdrücklich **LLM- und Harness-agnostisch** und setzen kein bestimmtes Sprachmodell, Produkt oder Ausführungssystem voraus.

## Schutz und Veröffentlichung
- Ausschließlich eigene, legal erworbene Spieledateien verwenden.
- Niemals Installer, Spiel-Binaries, DLLs, Spieldaten, Savegames, Screenshots, Logs oder lokal erzeugten Lift-Code committen.
- Gebaute `s3play`-Binaries nicht veröffentlichen; siehe `docs/LEGAL.md`.
- In Dateien, Commits, Pull Requests und Issues nie den Klarnamen des Maintainers verwenden, sondern „Kattuul“ oder „Maintainer“. Auch Commit-Autor, E-Mail-Adresse und lokale Pfade prüfen.
- Keine Links zu Sitzungen von KI-Werkzeugen in Dateien, Commits oder Pull Requests, auch keine Zeile `Claude-Session:`.
- Vor jedem Commit Diff und Dateiliste prüfen; externe Veröffentlichung nur mit ausdrücklichem Auftrag.

## Sprachen
- Deutsch ist die primäre Sprache des Repositorys, Englisch die Arbeitssprache für Menschen mit anderer Sprache.
- Jedes Dokument gibt es zweimal: `NAME.md` auf Deutsch, `NAME.en.md` auf Englisch, mit einer Umschaltzeile unter der Überschrift. Wer eine Fassung ändert, ändert die andere im selben Commit mit.
- Weichen beide voneinander ab, gilt die deutsche Fassung. Ausnahme: In `s4/formats-clean` ist das englische Original maßgeblich, weil es den Clean-Room-Prozess belegt.
- `LICENSE` bleibt unverändert und nur englisch. Die Issue-Vorlagen enthalten beide Sprachen in einem Formular, Deutsch zuerst.
- Auch die Programmtexte gibt es in beiden Sprachen: Meldungen von `s3play` mit `say!`/`tr!` (`s3/play/src/lang.rs`), Texte des Launchers mit `tr` und einem Eintrag in `s3/launcher/englisch.py`. Nur Ausgaben zur Fehlersuche sind allein englisch.

## Architektur erhalten
- Originalspielcode wird lokal gehoben; handschriftlicher und generierter Code bleiben getrennt.
- Präsentationsfilter verändern weder Spiellogik noch Gastkoordinaten oder Savegames.
- Echtes Widescreen ist nicht mit Stretching oder Cropping gleichzusetzen; Kartenausschnitt und HUD sind ausdrücklich zu prüfen.
- Modernisierte Steuerung bleibt optional; das Originalverhalten bleibt Standard und regressionsgetestet.
- Vulkan wird als austauschbarer Backend-Pfad geführt; der Softwarepfad bleibt Referenz und Fallback.

## Grafik
- Für alle neu gestalteten Spielgrafiken gilt die [Designrichtlinie](docs/designrichtlinie-grafik.md); vor jeder Grafikarbeit lesen. Blender ist das bevorzugte Werkzeug.

## Nachweis und Zusammenarbeit
- Vor Änderungen Git-Status, vorhandene Diffs und relevante Dokumentation lesen; fremde Arbeit nicht überschreiben.
- Änderungen klein halten und mit vorhandenen Tests sowie gezielten Regressionstests prüfen.
- Jede Aussage in `EVIDENZREGISTER.md` mit Quelle, Befehl oder Beobachtung und ihren Grenzen versehen.
- Automatisiert geprüft, manuell geprüft und nicht geprüft klar unterscheiden; aus Einzeltests keine Allgemeingültigkeit ableiten.
- `ROADMAP.md` bei Ziel- oder Umfangsänderungen aktualisieren.
- Die root-`STATUS.md` ist ausschließlich lokal und darf weder committed noch veröffentlicht werden.
- Der veröffentlichte Stand steht in `README.md` (Abschnitt „Status“) und je Ziel in `ROADMAP.md`; beide werden mit jeder Änderung am Funktionsumfang gepflegt.
- Backup-, Cache- und temporäre Dateien nicht committen.
- Abschließend gespeicherte Dateien, `git diff --check`, Testergebnisse und Veröffentlichungsgrenzen kontrollieren.
