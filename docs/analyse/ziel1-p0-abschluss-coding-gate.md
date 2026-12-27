# P0 – Abschlussmatrix und Coding-Gate für Ziel 1

**Deutsch** · [English](ziel1-p0-abschluss-coding-gate.en.md)

**Evidence-ID:** ZIEL1-P0-GATE-001

> **Historische Einschätzung – Nachtrag 26.12.2026:** Dieses Dokument bewertet den Stand vom 23.12.2026 (Git-Stand `9231ad1`, Abschnitt 1). Die Aussagen „Coding-Gate nicht bestanden" und „Widescreen nicht implementiert" beziehen sich auf diesen Stand. Der optionale Widescreen-Pfad ist inzwischen **implementiert und laufzeitgeprüft** (in `fork/main` über PRs #7/#8): `s3/play/src/main.rs`, `s3/play/src/wide.rs`, `tools/lift_s3.sh`; Evidence und Grenzen in `EVIDENZREGISTER.md` → **S3-WIDE**. Details: Abschnitt 9 (Nachtrag). Die Matrix in Abschnitt 2 ist eine historische Momentaufnahme, keine Arbeitsliste.

**Status:**
- **P0-Bewertung:** abgeschlossen als quellenbasierte Synthese der committed WP0–WP5-Dokumente.
- **Technisches Coding-Gate:** **nicht bestanden – keine Implementierungsfreigabe**.
- **Gesamtziel „Widescreen implementiert“:** **nicht erfüllt**.

Diese drei Aussagen sind getrennt zu betrachten. Die abgeschlossene Bewertung dokumentiert den Ist-Zustand und die fehlenden Voraussetzungen; sie ist weder ein Patch noch eine Laufzeit- oder Abnahmebestätigung.

**Aussagegrenze:** Ausschließlich Synthese vorhandener committeter Dokumente und lesender Hauptagenten-Gegenproben. Es wurden keine neuen REA-/Ghidra-/objdump-Analysen, kein Spiellauf, keine Instrumentierung und keine Tests ausgeführt. Statische Befunde, Port-Quelltext, persistierte Port-Konfiguration und dokumentierte frühere Port-Läufe sind keine Laufzeit-Baseline der originalen `S3.EXE`.

## 1. Quellenlage und geprüfter Rahmen

In den zugänglichen Projekt- und Scratchpad-Unterlagen wurde **kein separater wörtlicher Original-P0-Fragenkatalog** gefunden. Die Matrix leitet ihre Fragen deshalb transparent aus folgenden Quellen ab:

1. `ROADMAP.md`, Ziel 1 mit „Arbeitspakete“ und „Abnahme“;
2. der Referenz- und Übertragungsfrage aus WP0;
3. den ausdrücklichen Fragen und offenen Punkten der committed WP1–WP5-Dokumente.

Es wird kein fehlender Katalog rekonstruiert oder als vorhanden dargestellt.

| Quelle | Verwendung | Status/Grenze |
|---|---|---|
| `docs/analyse/referenz-widescreenfixespack.md` (WP0) | Referenzkonzepte und Prüffragen | Keine S3-Evidence, keine übertragenen Pattern oder Adressen |
| `docs/analyse/ziel1-resolution-registry.md` (WP1) | Registry-, Resolution- und Nachrichtenpfad | Teilweise abgeschlossen; Laufzeit- und Stackfragen offen |
| `docs/analyse/ziel1-directdraw-scrollmode.md` (WP2) | DirectDraw- und ScrollMode-Pfad | Blockiert mit Teilbefunden und dokumentierten Verfahrensgrenzen |
| `docs/analyse/ziel1-modustabelle-groessenverbraucher.md` (WP3) | Aktiv-Modusblock, Schreiber und Größenverbraucher | Blockiert mit Teilbefunden; REA-/Ghidra-Abdeckung fehlt |
| `docs/analyse/ziel1-widescreen-geometrie-hud-eingabe.md` (WP4) | Geometrie, HUD, Minimap und Eingabe | Teilweise abgeschlossen; mehrere Semantiken offen |
| `docs/analyse/ziel1-laufzeit-evidence-bestand.md` (WP5) | Vorhandene Laufzeit-Evidence und Suchgrenzen | Blockiert: im bounded Suchumfang keine Original-Laufzeit-Baseline gefunden |
| `ROADMAP.md`, `AGENTS.md`, committed `EVIDENZREGISTER.md` | Abnahmekriterien, Architekturgrenzen und ausdrücklich gekennzeichnete Port-Beobachtungen | Keine neuen Messungen durch diese Synthese |

Geprüfter Git-Stand: HEAD `9231ad198251a1b341010212efa92cfa78075df5`, sauber, `main...fork/main [voraus 3]`. Zielartefakt: `extracted/gog/S3.EXE`, SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b`, vom Hauptagenten mit `sha256sum` bestätigt. Die lokale, nicht versionierte `s4-native/STATUS.md` wurde nicht als Evidence verwendet.

## 2. P0-Abschlussmatrix

Statuswerte: **beantwortet**, **teilweise beantwortet**, **unresolved-blockiert**. „Beobachtet“ bedeutet hier statische Artefakt- oder Dokumentenbeobachtung, keine neue Laufzeitbeobachtung.

| # | Ausgangsfrage und Quelle | Belegter Stand | Status | Verbleibende Grenze und nächste Evidence |
|---|---|---|---|---|
| 1 | Hardcodierte 4:3-Grenzen im S3-Code lokalisieren (ROADMAP AP1) | In den dekodierten Pfaden `0x405c80`, `0x4c6d70` und `0x4c74c0–0x4c7800` sind drei Modi mit 16 BPP belegt. Aktiv-Block `0x730f08–0x730f40`; harte 640×480-Stellen `0x497dee/0x497df8` und MoveWindow `0x498c1c`. | teilweise beantwortet | Keine globale Slot- oder Zugriffsvollständigkeit; EDI-, `0x4c6f88`- und Indirektzugriffsvorbehalte. Vollständige Caller und Laufzeitwerte nötig. |
| 2 | 4:3-Grenzen in DirectDraw-/GDI-Schicht (ROADMAP AP1) | Dynamischer Lader `0x5beb90`, COM-Pfad `0x5bec00`, SetDisplayMode `+0x54`, CreateSurface `0x5bf800 → 0x5bec80`; GetClientRect `0x498ac4`, ClientToScreen `0x498add`, ClipCursor `0x45d10d/0x45d2e6`, MoveWindow `0x498c1c`. | teilweise beantwortet | Laufzeit-Vtables, `call esi`, `call [[esi+0x5f6f8]]`, Pitch, Pixelformat und Desc-Version offen. API-Instrumentierung und statische Strukturklärung nötig. |
| 3 | 4:3-Grenzen im Frontend (ROADMAP AP1) | Port-Quelltext `s3/play/src/main.rs:894-926` enthält die drei Modi und schreibt `Resolution` als DWORD. | teilweise beantwortet | Das beweist nur den Port, nicht das Original-Frontend oder dessen Laufzeit-Registry-Pfad. Original-Laufzeitbeobachtung fehlt. |
| 4 | Zeigt echtes Breitbild mehr Kartenausschnitt statt Stretching/Cropping? (ROADMAP AP2/Abnahme) | Numerisch gilt `0x730f18 = 0x730f0c − 0x730f24` in allen drei Modi; Viewport- und Streifen-Semantik ist nur abgeleitet. | unresolved-blockiert | Projektion, Viewport-Höhe, Kartengrenzen und tatsächlicher sichtbarer Ausschnitt sind unbekannt. Frame-Vergleiche und Metrik-Semantik nötig. |
| 5 | HUD-, Menü-, Cursor- und Mauskoordinaten-Verankerung (ROADMAP AP2) | Layout-Metriken `0x730f18–0x730f40`, `<CENTER>`-Kandidaten, ClipCursor-1×1-RECT und ClientToScreen/GetClientRect sind inventarisiert. | unresolved-blockiert | HUD-Verankerung, Cursor-Rücksetzung, DirectInput-Details und Rechtecke-Datenflüsse offen. Frame- und Eingabeaufzeichnungen nötig. |
| 6 | 4:3 als Standard/Regression, Breitbild schrittweise und optional (ROADMAP AP3) | Drei Originalmodi und Regressionkriterien sind dokumentiert; statische Config-Defaults und persistierte Port-Werte sind getrennt ausgewiesen. | teilweise beantwortet | Kein optionaler Widescreen-Pfad ist implementiert oder zur Laufzeit verifiziert. Konstruktor-`this`, Default-Wirkung und `Resolution=2`-Mapping bleiben offen. *(Stand 23.12.2026 – zwischenzeitlich überholt: Widescreen-Pfad implementiert und laufzeitgeprüft, siehe Abschnitt 9.)* |
| 7 | Fenster-, Vollbild-, Monitor- und Bildwiederholratlogik mit Renderformat verbinden (ROADMAP AP4) | Original: SetCooperativeLevel `+0x50` mit `0x13` bei `0x404e43` und Modusfilter `0x42ce90` statisch sichtbar. Port: Monitore/74,99 Hz/VSync-Anforderung nur in committed `EVIDENZREGISTER.md` dokumentiert. | unresolved-blockiert | Keine Original-Laufzeitdaten zu CooperativeLevel, Fenster-/Monitorwechsel oder Hz. Port-Logs beweisen weder eine VSync-Wirkung noch ein Frame-Pacing. |
| 8 | Nachvollziehbare Herleitung späterer geänderter Grenzen (ROADMAP-Abnahme) | Die Ist-Grenzen sind statisch weitgehend inventarisiert; es existiert keine freigegebene Änderung. | unresolved-blockiert | Erst Baseline und geklärte Semantik erlauben eine Herleitung geänderter Grenzen. Derzeit keine Patchstrategie. *(Stand 23.12.2026 – überholt, siehe Abschnitt 9.)* |
| 9 | Korrekte Eingabe auf dem gesamten sichtbaren Bereich und lesbares HUD (ROADMAP-Abnahme) | ClipCursor-, ClientToScreen-, Delta- und Edge-Kandidaten sind bekannt; Right-Drag ist nicht positiv identifiziert. | unresolved-blockiert | Right-Drag, absolute Positionsabbildung und Delta-Abbildung, Edge-Semantik und HUD-Lesbarkeit sind nicht zur Laufzeit geprüft. |
| 10 | Kein Stretching/Cropping als Ersatzlösung (ROADMAP-Abnahme/Nicht-Ziel) | Als Architekturprinzip in `ROADMAP.md` und `AGENTS.md` verbindlich festgelegt; Port-Filter erzeugen laut `EVIDENZREGISTER.md` kein Widescreen. | beantwortet | Nur das Prinzip ist beantwortet. Die eigentliche Bildabnahme bleibt in Zeilen 4 und 11 offen. |
| 11 | 4:3-/Breitbildtests einschließlich Savegame-Laden (ROADMAP-Abnahme) | WP4 Abschnitt 6 definiert Regressions- und spätere Testkriterien; Save-/Pathing-Regionen sind nur Assert-Näherungen. | unresolved-blockiert | Keine Tests ausgeführt, keine Baseline und kein Nachweis des Original-Savegame-Ladeverhaltens. Ausgeführte Tests nach einem späteren freigegebenen Patch nötig. |
| 12 | Registry-/Resolution-Pfad und Moduszuordnung (WP1) | Literalbausteine ergeben statisch `Software\Bluebyte\Siedler3\1.0\General`; Lese-/Schreibpfad, Clamp und Selektoren 0/1/2 sind teilweise dekodiert. Direkter Call `0x45ccc8 → 0x405c80` ist belegt. | teilweise beantwortet | Laufzeitpfad/Handle/`lpType`/Wert/Default, endgültiger Wertname, EDI-Herkunft und semantische `wParam`-Zuordnung offen. |
| 13 | DirectDraw-/ScrollMode-Pfad (WP2) | ScrollMode `0x6971a0`, Feld `+0x78`, wirksamer Clamp auf `{0,1}`; ScrollSpeed `+0x7c`, Default 5 und unerreichbarer Zweig `0x40e1bb` sind statisch dokumentiert. | unresolved-blockiert | WP2 bleibt blockiert; Laufzeit-Consumer, Objektkontexte und vollständige Evidence-Abdeckung fehlen. |
| 14 | Modustabelle/Aktiv-Modusblock/Größenverbraucher (WP3) | Aktiv-Block `0x730f08–0x730f40`, Config-Kette und Verbraucher sind identifiziert. Zwei Schreiber sind nicht identisch, unter anderem `0x730f2c`: `5` bei `0x4c6dd9` gegen `4` bei `0x4c7546`. | teilweise beantwortet | WP3 bleibt blockiert; Layout-Semantik, Schreiber-Differenz, Pitch, BSS-Schreiber, Desync-Region und Objektidentitäten offen. |
| 15 | S4-Modus-4- und WidescreenFixesPack-Übertragbarkeit (WP0/WP3) | Übertragbar ist allenfalls das Strukturmuster „Größen in schreibbaren Daten“. In den dekodierten S3-Pfaden ist kein vierter Slot belegt; S4-Quelltext bleibt Referenzhypothese. | teilweise beantwortet | Keine globale Slot-Abwesenheit und keine S3-Wirkung aus S4/WidescreenFixesPack ableiten. Eigene statische und Laufzeit-Evidence nötig. |
| 16 | Geometrie/HUD/Eingabe/Minimap/Right-Drag/Pitch/Layout (WP4) | WP4 liefert Metrik-, Accessor-, IAT- und Modulnäherungs-Inventare sowie Clipper-GUID `0x65a918`. | unresolved-blockiert | Minimap, Right-Drag, Pitch, Viewport-Höhe, Clipper-Nutzung, Caller `0x4988d0`, Modulzuordnung und indirekte Zugriffe offen. |
| 17 | Vorhandene Laufzeit-Baseline der originalen `S3.EXE` (WP5) | Im ausdrücklich bounded Suchumfang wurden keine verwertbaren Original-Traces, Frame Dumps oder API-Aufzeichnungen gefunden. Port-Beobachtungen und Port-Registry sind getrennt dokumentiert. | unresolved-blockiert | Keine globale Nichtexistenz-Aussage. Ein separat freizugebender instrumentierter Lauf mit den in Abschnitt 5 genannten Mindestdaten ist erforderlich. |

## 3. Coding-Gate-Entscheidung

**CODING-GATE: NICHT BESTANDEN – NICHT FÜR IMPLEMENTIERUNG FREIGEGEBEN.**

Zwei unabhängige Blockergruppen verhindern eine verantwortbare Patch-Ableitung:

1. **Fehlende Original-Laufzeit-Baseline (WP5):** Für keinen Originalmodus liegen Modusblock-/Config-Verläufe, DirectDraw-Parameter und HRESULTs, Surface-Pitch, Enum-Listen, Fenster-/Cursor-Rechtecke, HUD-/Minimap-Frames oder Eingabe-/Scrollwerte vor. Damit fehlen sowohl die Herleitung geänderter Grenzen als auch eine messbare 4:3-Regression.
2. **Ungeklärte statische Semantik und Evidence-Abdeckung (WP2–WP4):** Insbesondere Layout-Metriken, die Differenz der Modusschreiber, Viewport/HUD/Minimap/Right-Drag/Pitch und indirekte Laufzeitziele sind offen. WP2 und WP3 bleiben zusätzlich ausdrücklich blockiert dokumentiert.

Ein Patch wäre auf dieser Grundlage eine unbewiesene Annahme mit Regressionrisiko für Darstellung, Spiellogik, Gastkoordinaten und Savegames. Die Architekturregeln verlangen dagegen erhaltene Spiellogik/Gastkoordinaten/Savegames und echtes Widescreen statt Stretching oder Cropping.

## 4. Nachgewiesene Voraussetzungen und ihre Grenzen

| # | Vorhandener Nachweis | Grenze |
|---|---|---|
| V1 | Zielartefakt und SHA-256 sind wiederholt verifiziert. | Hash bestätigt Identität, nicht Verhalten. |
| V2 | Drei Modi 640×480, 800×600 und 1024×768 mit 16 BPP sind in den dekodierten Selektorpfaden belegt. | Keine globale Vollständigkeit aller indirekten Pfade. |
| V3 | Aktiv-Modusblock `0x730f08–0x730f40` und zwei Schreiber mit dokumentierten Unterschieden sind inventarisiert. | Semantik und Laufzeitwirksamkeit der Felder offen. |
| V4 | Config-Basis `0x7a7af0`, Accessoren und statische Konstruktorwerte sind dokumentiert. | Konstruktor-`this`-Identität nur abgeleitet; Laufzeit-Defaults offen. |
| V5 | Zwei harte 640×480-Pfade sind lokalisiert: `0x497dee/0x497df8` und MoveWindow `0x498c1c`. | Auslöser, hwnd-Herkunft und Caller `0x4988d0` offen. |
| V6 | DirectDraw-Grundpfade und beobachtete Vtable-Offsets sind statisch sichtbar. | Offsets/Interface-Namen sind API-Ableitungen; Laufzeit-Vtables unbekannt. |
| V7 | Der direkte Call `0x45ccc8 → 0x405c80` ist belegt. | Die semantische Kette `wParam → Selektor` ist nicht geschlossen. |
| V8 | Regression- und spätere Abnahmekriterien sind in WP4 definiert. | Kriterien sind keine ausgeführten Tests. |
| V9 | WP5 hat vorhandene Evidence und Suchgrenzen inventarisiert. | Der Negativbefund ist bounded und ersetzt keine neue Baseline. |

## 5. Blocker, zu klärende Semantiken und nächster Evidencebedarf

| # | Blocker / offene Frage | Erforderliche Klärung |
|---|---|---|
| B1 | Original-Laufzeit-Baseline für alle drei Modi und Moduswechsel | Separat freizugebender instrumentierter Lauf nach WP5 Abschnitt 6. |
| B2 | Layout-/Viewport-Metriken `0x730f18–0x730f40` und Differenz der beiden Modusschreiber | Feldsemantik, Viewport-Höhe, rechter Streifen und pfadspezifische Werte statisch sowie anhand von Frames klären. |
| B3 | Minimap-Codebereich und Größenverbraucher | `0x730f28` nicht vorschnell als Minimap behandeln; Code, Rechteck und Klick-Zentrierung identifizieren. |
| B4 | Right-Drag und Zentrierung | Button-Dekodierung, `FUN_0045ce10`, `0x590c80`/`0x5199e0` und Laufzeitverhalten klären. |
| B5 | Pitch/`lPitch`, Desc-Version, Pixelformat und Backbuffer-Identität | CreateSurface-/Surface-Kette und tatsächliche Laufzeit-Desc aufklären. |
| B6 | Clipper-Nutzung und Clip-Rect-Quelle | GUID-Vorkommen nicht als Nutzung behandeln; COM-Laufzeitpfad und Rechtecke beobachten. |
| B7 | Indirekte Calls, COM-Vtables und Enum-Filterung | `call esi`, `call [[esi+0x5f6f8]]`, Laufzeit-Interfaces sowie Filter in Callback-Hilfsfunktionen/Vektorverbrauchern klären. |
| B8 | Registry- und Nachrichtspfad | Laufzeitpfad/Handle/Typ/Wert/Default, Wertname nach Stringhelfern, EDI-/ESI-Herkunft und Empfänger-Stackoffset/`wParam` schließen. |
| B9 | ScrollMode-/ScrollSpeed-Consumer und Zweig `0x40e1bb` | Weitere Consumer und tatsächliche Wirkung klären; aus dem unerreichbaren Zweig keinen Clamp ableiten. |
| B10 | Desync-/Objekt- und Initialisierungsfragen | `0x51f6xx`, `0x410e23`, `0x417d69`, `0x49fbc0`, BSS `0x7acfe0`, `cmp eax,4` bei `0x4c6f88` und Init-Einstieg vor `0x404dc0` klären. |
| B11 | Maus-, Cursor- und Edge-Details | DirectInput-Pfad, Cursor-Rücksetzung, GetSystemMetrics-Metrik, Rect-Datenflüsse sowie Tastatur-/Edge-Scrolling semantisch und zur Laufzeit prüfen. |
| B12 | Modul- und Zugriffsabdeckung | Assert-Näherungen für große Coderegionen verifizieren; vollständige Caller-, Indirect-Call- und `ecx`/Objektkontext-Abdeckung herstellen. |
| B13 | Evidence-Abdeckung WP2–WP4 | Fehlende REA-/Ghidra-Abdeckung und nur SA gemeldete beziehungsweise nicht aufbewahrte (`--no-retain`) Records transparent nachholen; vergangene Verfahrensabweichungen nicht nachträglich glätten. |
| B14 | S4-/Referenzübertragbarkeit und Slot-Abdeckung | Keine Referenzannahme als S3-Befund verwenden; dekodierte und indirekte Pfade vollständig prüfen. |

### Separat freizugebender Laufzeitnachweis

Ein instrumentierter Spiellauf ist **nicht freigegeben und wurde nicht ausgeführt**. Vor einem erneuten Gate-Beschluss sind mindestens folgende Nachweise erforderlich:

- je ein Lauf in 640×480, 800×600 und 1024×768 mit 16 BPP sowie ein Moduswechsel-Lauf;
- Modusblock-/Config-Werte und Registry-Lese-/Schreibvorgänge vor und nach der Modus-Setzung;
- SetDisplayMode-/CreateSurface-Parameter, HRESULTs, Surface-Desc inklusive `lPitch`, EnumDisplayModes-Liste sowie Flip/Present-Rückcodes;
- Clipper-, ClipCursor-, ClientToScreen-, GetClientRect- und MoveWindow-Rechtecke;
- Cursor-, Edge-/Scroll-, Right-Drag-/Zentrierungswerte und Frame Dumps zur HUD-/Minimap-Zuordnung;
- Auslöser beider 640×480-Fallbacks.

Speicherung nur lokal und ausdrücklich freigegeben, Zielhash/Modus je Aufzeichnung, keine Roh-Logs/Screenshots/Frame Dumps/Savegames im Commit, Bereinigung vor jeder Veröffentlichung und Abbruch bei Verhaltensänderung, Absturz, Desync oder Umfangsüberschreitung. Wine-Prefix-Erstellung und jede Instrumentierung benötigen eigene ausdrückliche Freigaben.

## 6. Regressions- und Abnahmekriterien

Dies sind Kriterien, **keine ausgeführten Tests**.

**Vor einem späteren Patch:**
- Instrumentierte Baseline für alle drei Originalmodi und einen Moduswechsel liegt vor.
- Der 4:3-Istzustand einschließlich pfadspezifischer Modusschreiber-Werte ist als Referenz dokumentiert.

**Nach einem späteren freigegebenen Patch:**
- Alle drei Originalmodi bleiben wählbar und stabil; Modusblockwerte entsprechen je Ausführungspfad den Originalwerten einschließlich dokumentierter Schreiber-Differenzen.
- Kein 640×480-Fallback außerhalb des originalen Fallpfads; HUD/Menüs bleiben in 4:3 pixelidentisch.
- Maus-Deltas, ClipCursor, Cursor-Abbildung, Edge-Schwellen, ScrollMode/ScrollSpeed und Zentrierung bleiben unverändert.
- Vorhandene Savegames lassen sich identisch laden; Spiellogik, Gastkoordinaten und Save-Inhalte bleiben unverändert.
- Im Breitbild vergrößert sich der sichtbare Kartenausschnitt horizontal ohne Stretching oder Cropping; HUD, Menüs, Minimap, Cursor, Edge-Scrolling und Zentrierung erfüllen die WP4-Kriterien.
- Rückschaltung auf 4:3 ohne Neustart und Savegame-Kompatibilität in beide Richtungen sind zu prüfen.
- Automatisiert geprüft, manuell geprüft und nicht geprüft werden getrennt ausgewiesen.

## 7. Keine Patchstrategie und nächster Schritt

Es werden **keine Patch-Bytes, kein vierter Modus und keine konkrete Codeänderung** abgeleitet oder skizziert. S4-Quelltext und WidescreenFixesPack bleiben Referenzhypothesen.

Nächste Schritte sind ausschließlich spätere, separat freizugebende Arbeitspakete: zuerst die erforderlichen statischen Semantiken und Evidence-Lücken sequenziell klären und den instrumentierten Laufzeitnachweis gesondert entscheiden. Erst danach ist ein erneutes Coding-Gate sinnvoll. Eine minimale Patchstrategie wird erst nach bestandenem Gate vertretbar.

## 8. Verfahren und Offenlegung

- P0-Subsession `a07b5faa-9b7a-4acc-9574-b8b4a7acbc66`: read-only Synthese der committed Dokumente, inline Abschlussbericht.
- Hauptagenten-Gegenprobe: `ROADMAP.md`, `AGENTS.md`, WP0–WP5, `EVIDENZREGISTER.md` und konkrete Registry-/DirectDraw-/Port-Quelltextstellen lesend gegengeprüft. Dabei wurden Statuszuordnungen präzisiert, zu weit gehende Slot-/Frontend-Aussagen begrenzt und redaktionelle Fehler nicht übernommen.
- Keine neuen REA-/Ghidra-/objdump-Analysen, kein Spiel-/Projekt-/Referenzcode, keine Builds/Tests/Helper-Skripte, keine Instrumentierung, keine Umgebungsänderungen, keine Hintergrundprozesse und keine weiteren Sessions durch die P0-Subsession.
- Die Subsession meldet keine Dateiänderungen, Commits oder Pushes. Der Hauptagent schrieb nur session-interne Scratchpad-Notizen; Projekt-, Evidence- und Benutzerdateien blieben bis zu einer gesonderten Dokumentationsfreigabe unverändert.
- Vollständige REA-Evidence-IDs und ihre Grenzen stehen in den zitierten WP-Dokumenten. Dieses Dokument enthält keine Roh-Evidence, Logs, Binaries, Savegames, Screenshots, vollständigen Traces oder Decompilat-Funktionen.
- Kein Push und keine externe Veröffentlichung.

## 9. Nachtrag (26.12.2026): Abgleich mit dem zwischenzeitlich implementierten Widescreen-Pfad

Anlass: Review-Hinweis (Codex, PR #21, P2) zur Matrix-Zeile 6. Dieser Nachtrag gleicht das Dokument mit dem aktuellen Repository-Stand ab, ohne die historische Bewertung vom 23.12.2026 umzuschreiben.

**Inzwischen implementiert (in `fork/main` über PRs #7/#8 gemergt):**
- Optionaler Widescreen-Pfad `--resolution 1072x600`/`1280x720`: Modusauswahl in `s3/play/src/main.rs` (um Zeilen 1170–1184), Größen und Gastspeicher-Slots in `s3/play/src/wide.rs` (`SLOTS`, `SIZES`, `slots()`), Lift-Eingriffe `--imm-from`/`--min-from`/`--add-const` in `tools/lift_s3.sh`. Ohne Breitbild stehen in den Slots die Originalkonstanten – das Originalverhalten bleibt Default.
- Laufzeitevidence und Grenzen: `EVIDENZREGISTER.md` → **S3-WIDE** (23.12.2026, Bazzite): bestätigte Regressionsläufe (4:3-Speicherabzüge gleich; Breitbild 10 Wiederholungen der zuvor abbrechenden Klickfolge und 2 Läufe à 640 s ohne Abbruch; nach Kamerasprüngen pixelgleicher Kartenausschnitt), manuell beobachtet (Auswahlrahmen, Gebäudeplatzieren, Speichern/Laden, Ton). Grenzen dort: nur 1072×600 geprüft, Kampagne/Mehrspieler/Filme ungeprüft, F3 im Breitbild ohne Funktion, 1920×1080 würde das 130×130-Kachelraster überschreiten.

**Fortgeltende Grenzen aus dieser P0-Bewertung:**
- Die fehlende instrumentierte **Original-Laufzeit-Baseline** der `S3.EXE` unter Windows/Wine (WP5, Blocker B1) bleibt bestehen; die Port-Laufzeitevidence ersetzt sie nicht.
- Matrix (Abschnitt 2) und Gate (Abschnitt 3) beschreiben den Analyse-Stand vom 23.12.2026. Sie sind **nicht** als Arbeitsliste zu verstehen, bestehende Funktionen (Widescreen) neu zu implementieren oder bereits geführte Prüfungen zu wiederholen.
