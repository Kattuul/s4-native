# WP4 – Widescreen-Geometrie, HUD und Eingabe

**Deutsch** · [English](ziel1-widescreen-geometrie-hud-eingabe.en.md)

**Evidence-ID:** ZIEL1-WP4-STATIC-001

**Status:** teilweise abgeschlossen

**Aussagegrenze:** Ausschließlich statische Artefakt- und Instruktionsanalyse sowie ausdrücklich gekennzeichnete, wiederverwendete Evidence. „Beobachtet“ bedeutet Beobachtung am Artifact oder in ausgewiesener Evidence, nicht zur Laufzeit. Minimap, Right-Drag, Pitch und mehrere Layout-Semantiken sind weiterhin offen; eine vollständige Widescreen-Untersuchung oder Patch-Strategie wird nicht behauptet. WP2 und WP3 bleiben blockiert dokumentiert.

## 1. Quellen, Versionen und Evidence-Trennung

| Quelle | Verwendung | Grenze |
|---|---|---|
| Ziel `extracted/gog/S3.EXE` | SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Vom Hauptagenten (HA) mit `sha256sum` bestätigt; Git sauber bei `e8954030bffea5138dfdd4770c3cfc2e8d0ddffc` |
| **HA** – Hauptagenten-Gegenprobe | Lesende objdump-/xxd-/jq-/Git-Aufrufe; Befehle in Abschnitt 8 | Gezielte Stichproben, keine vollständige Wiederholung der SA-Zensus |
| **SA** – WP4-Subsession `b02d2d68-9e88-4f70-bd8e-38ddfa5ab4ac` | Initialbericht, sechs REA-Calls und kompaktes Addendum | Neue REA-Records wurden wegen `--no-retain` nicht vom HA unabhängig geöffnet; Summary-only-Grenzen bleiben bestehen |
| **WP1–WP3** | Committed Docs `ziel1-resolution-registry.md`, `ziel1-directdraw-scrollmode.md`, `ziel1-modustabelle-groessenverbraucher.md` | Deren Vorbehalte gelten fort, insbesondere EDI-Herkunft, wParam, Desync und unbekannte indirekte Ziele |

**Neue SA-REA-Umgebung:** REA 7.2.0, Ghidra 12.2, JDK 27.0.1.1. Analysis-Profile-Digest `3b992a7c21961798d8d13a284838fa10ee95d81905cf20519406eca630428e57`, `sources_sha256=41670b65f046fb48507b183808cd80fffc9415f75c14540a8873fb1ceec36aff`, `mapping_sha256=55a7964dc0bcdf067484a281c658e6ca8457a49405e0ea9dbd080366ee4c3198`.

**Ältere Evidence:** REA 7.0.0/Ghidra 12.2, Profile-Digest `bd30f670777314b7c04bf712ce8028ecc40bb3ccb5e281e3e225c111922719e9`. Alte und neue Profile/Evidence-IDs werden nicht vermischt oder automatisch als vergleichbar behandelt.

## 2. Inventar der belegten 4:3-Annahmen

Die folgende Liste ist innerhalb der genannten Suchgrenzen vollständig ausgewertet, aber wegen offener Bereiche nicht als vollständiges Spielinventar bewiesen.

| # | Beobachtet | Abgeleitet | Offen / Grenze |
|---|---|---|---|
| 1 | In den dekodierten Selektorpfaden `0x405c80`, `0x4c6d70` und `0x4c74c0–0x4c7800` existieren drei Modi: 640×480, 800×600 und 1024×768, jeweils 16 BPP. | Die Originalmodi sind durchgehend 4:3. | Keine globale Slot-Abwesenheit; WP1-Registry-Clamp mit EDI-Vorbehalt und offene Kontexte wie `0x4c6f88`. |
| 2 | Aktiv-Modus-Block `0x730f08–0x730f40` mit Modusnummer, Breite, Höhe, BPP, Höhenkopie und Layout-Metriken `0x730f18–0x730f40`; statische Anfangswerte entsprechen 640×480. | Der Block steuert auflösungsabhängige Darstellung und Layout. | Tatsächliche Laufzeit-Schreibvorgänge und Semantik jeder Metrik nicht beobachtet. |
| 3 | Zwei Schreiber sind nicht identisch: Im 640er-Block schreibt `0x4c6dd9` den Wert `5` nach `0x730f2c`, `0x4c7546` den Wert `4`. Breite, Höhe und BPP stimmen überein; weitere Felder verwenden Register statt Immediates. | Unterschiedliche Pfade können unterschiedliche Layout-Zustände erzeugen. | Welcher Pfad wann läuft und warum die Differenz besteht, ist offen. |
| 4 | Für alle drei Modi gilt numerisch `0x730f18 = 0x730f0c − 0x730f24`: 504=640−136, 624=800−176, 808=1024−216. | `0x730f18` ist ein Viewport-/Spielansichts-Breitenkandidat, `0x730f24` ein rechter Streifen. | Semantik und Viewport-Höhe offen; Arithmetik allein beweist keine Verwendung. |
| 5 | Konstruktor `0x40d170` schreibt `+0x8c=800`, `+0x90=600`, `+0x94=16` sowie weitere Config-Defaults. | Die Config kann einen 800×600-Init-Pfad speisen. | Konstruktor-`this` mit `0x7a7af0` nur abgeleitet; keine Laufzeit-Defaults beobachtet. |
| 6 | `0x497dee/0x497df8` überschreibt nach `0x412290()!=0` nur Breite/Höhe mit 640/480. Zusätzlich ruft `0x498c1c` MoveWindow mit `0x280/0x1e0`; SA-REA ordnet die Stelle Prozedur `0x4988d0` zu. | Mindestens zwei harte 640×480-Pfade müssen bei Widescreen behandelt werden. | Auslösebedingungen, hwnd-Herkunft und Caller von `0x4988d0` offen. |
| 7 | GetClientRect bei `0x498ac4`, ClientToScreen bei `0x498add`; ClipCursor bei `0x45d10d` und `0x45d2e6`. | Fenster-/Client-Rechtecke und Cursor-Abbildung sind auflösungsrelevant. | Vollständige Rechtecke-Datenflüsse und weitere indirekte Aufrufe offen. |
| 8 | ClipCursor bei `0x45d0ee–0x45d10d` baut ein 1×1-RECT: left/top aus dem Punkt, right/bottom jeweils Punkt+1. | Positionsbasierte Cursor-Fixierung für Relative-Maus ist plausibel. | Nicht „Punkt ±1“; Punktquelle und Zweck aller Zwischenaufrufe offen. |
| 9 | SA berichtet Delta-Akkumulation `0x45cea0` mit Event-Übergabe `0x4309c0` sowie GDI-/DirectInput-Mauspfade. | Delta-basierte Mauswerte können auflösungsunabhängig sein, ClientToScreen-Pfade eher nicht. | SA-Befund nicht vollständig vom HA reproduziert; DI-Details und Cursor-Rücksetzung offen. |
| 10 | Edge-Kandidat `0x533a40` liest `0x730f24`, `0x730f0c`, `0x730f10` und verwendet 5, 20, 37 sowie Margen 10/32 und `sar 1`. SA-REA ordnet die Stelle `FUN_00524fa0` zu. | Dynamische Bildschirmgrenzen und ein Edge-Scrolling-Kandidat. | Ob es tatsächlich Edge-Scrolling ist, sowie Mega-Funktion versus Ghidra-Boundary-Artefakt, offen. |
| 11 | `0x53ca43–0x53ca70` liest Config `+0x78`, `+0x7c` und `+0x80`; nach `+0x7c` folgt `shl eax,2`. ScrollSpeed-String liegt bei `0x6971ac`. | ScrollMode/ScrollSpeed beeinflussen Bildlauf und angrenzende Zustandswerte. | Weitere Consumer und Semantik offen. `0x44b620` ist nur ein generischer Getter mit `ecx=edi`, kein bestätigter Config-Consumer. |
| 12 | ScrollSpeed-Speicher `0x40e185` und Konstruktorwert `+0x7c=5` sind statisch sichtbar; der Zweig `0x40e1bb` ist unter den dekodierten signed Vergleichen unerreichbar. | Kein wirksamer ScrollSpeed-Clamp aus `0x40e1bb` ableitbar. | Out-of-Range-Verhalten und Codeabsicht offen; kein Laufzeitnachweis. |
| 13 | SA berichtet Zentrierungs-Logs/Handler bei `0x4dd910` und `0x592691` mit WORD-Tabellen `0x5926aa–0x5926c7`. | Zentrierung erfolgt in Kartenkoordinaten und wird über Viewport-Metriken projiziert. | Right-Drag nicht positiv identifiziert; `0x45ce10`-Dossier nur Summary, Button-Dekodierung offen. |
| 14 | Raw-GUID bei `0x65a918`: `{593817A0-7DB3-11CF-A2DE-00AA00B93356}`. | API-seitig als `CLSID_DirectDrawClipper` interpretierbar. | Clipper-Nutzung offen; negative String-Suche beweist keine Abwesenheit. |
| 15 | SA-REA meldet für `0x730f18` 32 typisierte Referenzen (6 WRITE, 26 READ) und für `0x730f28` 34 (6 WRITE, 28 READ). | Beide Felder werden intensiv gelesen; `0x730f28` ist nur ein Minimap-Kandidat. | Funktionskontexte und Semantik fehlen; keine Minimap-Zuordnung aus Referenzzahl oder `imul` allein ableiten. |

## 3. Stand der acht WP4-Bereiche

| Bereich | Beobachtet / bestätigt | Offen und Bewertung |
|---|---|---|
| Backbuffer/Surfaces | WP2/HA: CreateSurface-Kette `0x5bf800 → 0x5bec80`, Pixelformat-Kopie `desc+0x48`; SA-Summary bestätigt `FUN_005bf800` mit 46 Instruktionen, 3 Blöcken, 2 Callern und 3 Callees. | Pitch/`lPitch`/`Desc+0x10`, Surfacegrößen-Herkunft, Backbuffer-Objektidentität und exakte Desc-Version offen. Ghidra 2 Caller versus objdump 3 Call-Sites ungeklärt. |
| Viewport/Clipper | Arithmetik `0x730f18=Breite−0x730f24`; GetClientRect/ClientToScreen/MoveWindow und ClipCursor-Stellen; Clipper-GUID vorhanden. | Viewport-Höhe und Metriksemantik, Clip-Rect-Quelle und tatsächliche DDraw-Clipper-Nutzung offen. |
| Kamera/Kartenausschnitt | Modusblock-Leser, Edge-Kandidat und SA-Zentrierungs-Handler; Assert-Nähe zu LogicDraw/landscape. | Exakte Projektionsformel, Kartengrenzen, Neuberechnung bei Moduswechsel und Modulzuordnung großer Regionen offen. |
| HUD/Menüs | Vollständige Immediate-/Registerwerte der beiden Schreiber laut SA; Menü-/Dialog-Asserts und `<CENTER>`-Markup als Kandidaten. | Semantik der Layout-Metriken, konkrete HUD-Verankerungen und Neugestaltungsbedarf im Detail offen. Assert-Dateipfade sind nur Näherungen. |
| Minimap | `0x730f28` hat laut SA-REA 34 typisierte Referenzen; „Karte“-String und `CLandscapeSurface` nur als Kandidaten. | **Größtenteils offen:** Codebereich, Größenverbraucher, Klick-Zentrierung und Semantik. Keine Minimap-Behauptung aus `0x730f28≈W/5` ableiten. |
| Maus/Cursor | MoveWindow 640×480, ClientToScreen/GetClientRect, ClipCursor 1×1, SA-Delta-Pfad und zwei Mausarten. | DI-Details, Cursor-Rücksetzung, GetSystemMetrics-Metrik und exakter Rect-Datenfluss offen. |
| Bildschirmränder/Edge-Scrolling | `0x533a40` mit dynamischen Modusblockwerten und festen Schwellen; ScrollConfig und `0x53ca43` bestätigt. | Edge-Scrolling nicht positiv bewiesen; Tastatur-Scrolling, `FUN_00524fa0`-Boundary und weitere ScrollMode-Consumer offen. |
| Right-Drag/Zentrierung | SA-Zentrierungs-Logs und Handler; `FUN_0045ce10` als eigene Funktion mit 28 Instruktionen bestätigt. | **Right-Drag nicht aufgelöst.** Dossier über Budget nur Summary; Button-Dekodierung, Doppelklick und Semantik von `0x590c80`/`0x5199e0` offen. |

## 4. Konzeptueller Änderungsbedarf für echtes Widescreen

Dies ist ein Inventar von Prüf- und Änderungsbedarf, keine Patch-Strategie und kein Code:

1. Ein zusätzlicher Modus müsste in **allen** relevanten Selektor- und Schreiberpfaden einschließlich aller Layout-Metriken behandelt werden, nicht nur in Breite/Höhe. Derzeit ist kein vierter Slot in den dekodierten Pfaden belegt.
2. `0x730f18` und `0x730f24` müssen semantisch geklärt werden, bevor entschieden wird, welcher Bereich horizontal wachsen und welcher konstant bleiben soll. Echtes Widescreen bedeutet sichtbarer Kartenausschnitt statt Stretching oder Cropping.
3. Beide harten 640×480-Pfade (`0x497d50` und MoveWindow `0x4988d0`) sowie Fenster-/Client-Rechtecke müssen in die Inventarprüfung eingeschlossen werden.
4. Cursor-Abbildung muss getrennt für ClientToScreen-/Rechteck-Pfade und Delta-Pfade bewertet werden. Das 1×1-ClipCursor-Rechteck darf nicht ungeprüft als positionsunabhängig angenommen werden.
5. HUD-Verankerung, Minimap, Edge-Scrolling und Right-Drag sind erst nach Klärung ihrer Semantik änderbar. Fehlende Evidence ist hier ein Blocker für eine verantwortbare Umsetzung, kein Freiraum für Annahmen.
6. Die unterschiedlichen Schreiberwerte und registerabhängigen Felder müssen je Pfad erhalten oder bewusst vereinheitlicht werden; eine automatische Gleichsetzung wäre unbewiesen.

## 5. Bewusst unverändert zu lassende Bereiche

- Spiellogik, Gastkoordinaten und Savegames gemäß `AGENTS.md`.
- Kartenkoordinaten der Zentrierung und bestehende Spielzustandsübergänge; SA-Regionen um `0x4dd8e5–0x4dd95e` und `0x5926aa–0x5926ca` sind dafür Kandidaten, keine erschöpfende Modulgrenze.
- Save-/Pathing-Kandidaten aus Assert-Nähe: `GameDataSave.cpp` `0x509e3e–0x50ab92`, `SaveGames.cpp` `0x4a61fc–0x4a673e`, `Pathing.cpp` `0x4a2613–0x4a4ae5`. Diese Regionen sind nicht als vollständige Save-/Logikabgrenzung bewiesen.
- ScrollMode-/ScrollSpeed-Semantik und die drei bestehenden 4:3-Originalmodi einschließlich ihrer pfadspezifischen Layout-Werte.
- Savegame-Formate und bestehende Registry-Kompatibilität; keine Migration oder Änderung gastseitiger Koordinaten.

## 6. Regression- und spätere Testkriterien

### 6.1 4:3-Regressionen

- Alle drei Originalmodi bleiben wählbar und stabil; Modusblockwerte entsprechen je Ausführungspfad den Originaltabellen einschließlich der dokumentierten Schreiber-Differenzen.
- Kein 640×480-Fallback außerhalb des originalen Fallpfads; MoveWindow und Client-Rechtecke verhalten sich wie bisher.
- HUD und Menüs bleiben in 4:3 pixelidentisch; `<CENTER>`-Ausrichtung und Minimap bleiben unverändert.
- Maus-Deltas, ClipCursor, Cursor-Abbildung und Edge-Schwellen bleiben unverändert.
- ScrollMode/ScrollSpeed und Zentrierung in Kartenkoordinaten bleiben unverändert.
- Vorhandene Savegames lassen sich identisch laden; keine Änderung an Gastkoordinaten oder Save-Inhalten.

### 6.2 Spätere Tests für 16:9, 16:10 und Ultrawide

- Der sichtbare Kartenausschnitt vergrößert sich horizontal ohne Stretching oder Cropping.
- HUD und Menüs sind vollständig sichtbar und korrekt verankert; Minimap bleibt proportional und klickbar.
- Der Cursor deckt den gesamten Client-Bereich ab; Relative-Maus und absolute Positionsabbildung bleiben konsistent.
- Edge-Scrolling funktioniert an allen vier Rändern mit den neuen Grenzen; Zentrierung liegt mittig im neuen Viewport.
- Kein unerwarteter 640×480-Fallback im Widescreen-Pfad.
- Rückschaltung auf 4:3 ohne Neustart sowie Savegame-Kompatibilität in beide Richtungen.

Dies sind Testkriterien, keine ausgeführten Tests oder Laufzeitnachweise.

## 7. Neue SA-REA-Evidence und ihre Grenzen

| Thema | Vollständige Evidence-ID(s) | Gelesener Umfang / Grenze |
|---|---|---|
| Pitch/Surfaces `0x5bf800` | Dossier `ev_5b1f7a33ca9e96f948f33416b6f594ff45db11f419c5a2d28f2d3a7e58528fba`; Summary `ev_bf171381189625f013494c732261e10071614172a2e11bb57c5867d2392f77ca` | Dossier 64577 Bytes nicht gelesen; nur Summary. Pitch und Objektkontext offen. |
| Edge `0x533a40` | Dossier `ev_3505fdab2b93072c412e1856a29a556ee72602e83400d057c47a4fee8d4c0213`; Summary `ev_29582003274bd16cff33cf0cb33ec2e3bec65ce3a8f5b93953f050b50c69e9ca` | Dossier etwa 10,4 MB nicht gelesen; nur Summary. Edge-Semantik und Funktionsgrenze offen. |
| Maus/Right-Drag `0x45ce10` | Dossier `ev_d1ad22baff1e09b58a78d618ab3e6633bc6af57ff6961a53714b0db69b5f73f3`; Summary `ev_7a4a3ce1209fd2f877bb789361868353434558d967eabc1630ac4d714af17d88` | Dossier 41767 Bytes nicht gelesen; nur Summary. Button-Dekodierung offen. |
| Viewport-Metrik `0x730f18` | `ev_061a710299e831288e858109d89da11064d06445ff1d20b3213c0d9f9644f689` | SA meldet vollständig inline: 32 typisierte Referenzen, 6 WRITE und 26 READ; Semantik/Funktionskontext offen. |
| Minimap-Kandidat `0x730f28` | `ev_ee98be45a295f8b9f7762350362725e550b6f9c139c438417ac16cf22ef44053` | SA meldet vollständig inline: 34 Referenzen, 6 WRITE und 28 READ; keine Minimap-Semantik daraus ableitbar. |
| MoveWindow `0x498c1c` | `ev_b66e86fda3c98c3425d5f979746b83c90b88341df2a5bd5c1ff33d42910e7a98` | SA meldet vollständig inline: Prozedur `0x4988d0`, COMPUTED_CALL über IAT `0x6552c8`; Caller offen. |

Alle genannten neuen Records sind SA-Angaben aus der WP4-Session und wegen `--no-retain` nicht vom HA unabhängig geöffnet worden. Die Anzahlübereinstimmung 32=32 und 34=34 zwischen objdump und Ghidra ist nur ein Zählvergleich, keine Mengenidentität.

Wiederverwendete HA-gelesene Import-Evidence: `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d`. Sie bestätigt unter anderem ClientToScreen `0x6552bc`, ClipCursor `0x6552c0`, GetCursorPos `0x6552c4`, MoveWindow `0x6552c8` und GetClientRect `0x6552cc`. Nicht namentlich gefundene APIs sind nur innerhalb dieser Import-Evidence negativ, nicht bezüglich Ordinal- oder Dynamikimporten.

## 8. HA-Gegenprobe und Verfahrensoffenlegung

### 8.1 HA-Befehle

- `sha256sum S3.EXE` und `git status --short --branch` – Zielhash bestätigt, Git sauber.
- `objdump -D -Mintel --no-show-raw-insn -j .text` für `0x498a80–0x498c50`, `0x45d0c0–0x45d120`, `0x45d2c0–0x45d2f0`, `0x44b5e0–0x44b640`, `0x53ca70–0x53ca90` und `0x533a40–0x533ad9`.
- `xxd -g1 -s 0x297180 -l 64` für ScrollMode/ScrollSpeed und `xxd -g1 -s 0x25a918 -l 16` für die Clipper-GUID.
- `jq` auf `pe-imports-s3exe.json` für die in Abschnitt 7 genannten Win32-Importnamen und IAT-Adressen.

Objdump-Linearsweep und Fensterstarts können desynchronisieren. Direkte Immediate-Referenzen erfassen keine registerindirekten, pointer- oder tabellenbasierten Zugriffe. Die großen SA-Zensuslisten wurden nicht vollständig vom HA reproduziert und gelten nur als direkte Immediate-Treffer im jeweils genannten Fenster.

### 8.2 SA-Verfahren und Abweichungen

- Der Initialbericht nutzte zunächst kein REA trotz der ausdrücklich gewählten REA-Option. Ein Addendum derselben Session führte anschließend sechs gezielte REA-Calls fehlerfrei aus. Es gab keinen Providerfehler und keinen Retry.
- Drei `function`-Dossiers überschritten das 32768-Byte-Agent-Budget und wurden nur als Summary gelesen. `--evidence_output` war verboten; nicht gelesene Dossierteile werden nicht als Evidence verwendet.
- Pro REA-Call wurden ausschließlich die ausdrücklich freigegebenen Variablen prozesslokal gesetzt: `GHIDRA_INSTALL_DIR=$HOME/opt/ghidra/ghidra_12.2_PUBLIC`, `JAVA_HOME=/var/home/linuxbrew/.linuxbrew/Cellar/openjdk/27.0.1.1/libexec` und der zugehörige PATH-Präfix. Keine `REA_*`-Variablen, Checkpoints unset, keine globale Konfigurationsänderung.
- SA meldet keine eigenen Dateien und bei /tmp-Kontrollen keine neuen REA-/Ghidra-Einträge. Der HA hat diese /tmp-Kontrolle nicht unabhängig wiederholt. Harness-Tool-Logs wurden automatisch erstellt und nur lesend ausgewertet.
- Der Initialbericht überlappte drei WP3-Fenster zur Extraktion bisher nicht dokumentierter Metrikwerte und legte das offen. Ein `find` über `.vibe/.config` meldete einen Berechtigungsfehler für `~/.config/searxng`; solche Daten werden nicht verwendet und die Suche nicht wiederholt.
- SA bestätigte keine Ausführung von S3.EXE, Referenz- oder Projektcode und keine Projektdateiänderungen. Der HA führte ebenfalls nur lesende Inspektionen und target-free Providerprüfungen aus.

Root-`STATUS.md` bleibt unberührt. Diese Dokumentation enthält keinen Patch, keinen generierten Lift-Code, keine vollständigen Decompilat-Funktionen, keine Roh-Evidence und keine Logs. Kein Push und keine externe Veröffentlichung.

## 9. Übergabe an WP5 und P0

WP5 soll prüfen, welche der hier statisch identifizierten Modi, Surface-Abmessungen, DirectDraw-Aufrufe, HUD-/Eingabepfade und 640×480-Fallbacks in **vorhandener** Laufzeit-Evidence tatsächlich belegt sind. Fehlende Laufzeitdaten dürfen nicht durch dieses statische Inventar ersetzt werden.

Für die P0-Abschlussmatrix bleiben insbesondere offen: Minimap-Codebereich, Right-Drag, Pitch, Viewport-/Layout-Semantik, Modulzuordnung großer Regionen, Clipper-Nutzung, Caller von `0x4988d0`, indirekte Zugriffe sowie die bereits blockierten WP2-/WP3-Punkte. Eine minimale Patchstrategie ist erst nach WP5 und dem ausdrücklichen Coding-Gate vertretbar.
