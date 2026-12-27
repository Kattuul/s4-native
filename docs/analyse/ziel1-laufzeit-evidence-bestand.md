# WP5 – Bestand und Bewertung vorhandener Laufzeit-Evidence

**Deutsch** · [English](ziel1-laufzeit-evidence-bestand.en.md)

**Evidence-ID:** ZIEL1-WP5-EVIDENCE-001

**Status:** blockiert (Teilbefunde vorhanden) – Die read-only Bestandsaufnahme wurde durchgeführt. Im ausdrücklich genannten Suchumfang wurde keine nutzbare Laufzeit-Baseline der originalen `S3.EXE` gefunden. Das ist keine globale Nichtexistenz-Aussage. Für das spätere Coding-Gate fehlt damit eine Laufzeitreferenz; ein Spiellauf und eine neue Instrumentierung sind nicht freigegeben und wurden nicht ausgeführt.

**Aussagegrenze:** „Beobachtet“ bezeichnet hier entweder einen direkt an einer vorhandenen Datei beobachteten Ist-Zustand oder eine ausdrücklich als solche gekennzeichnete Beobachtung in einem committed Dokument. Statische REA-/Ghidra-Records, Konfigurationsdateien und Dokumentationen über frühere Läufe sind keine API-Ablaufverfolgung der originalen `S3.EXE`.

## 1. Geprüfter Rahmen und Quellen

| Quelle | Verwendung | Grenze |
|---|---|---|
| WP5-Subsession `62312265-6551-4614-a72c-820bd6d7d6f8` | Initiale bounded Bestandssuche, inline Abschlussbericht und Kompakt-Addendum | Suchräume und Nichtdurchsuchungen bleiben ausdrücklich bestehen |
| Hauptagenten-Gegenprobe (HA) | Git-/Hash-Prüfung, Evidence-Dateien, committed `EVIDENZREGISTER.md`, gezielte Registry- und `/tmp`-Prüfung | Keine Wiederholung des gesamten Suchprogramms; keine Laufzeitaufzeichnung |
| `s4-native/EVIDENZREGISTER.md` | Einzige Quelle für die hier übernommenen dokumentierten Frontend-Laufzeitwerte | Die Werte wurden vom HA nicht durch neue Läufe reproduziert; zugehörige Roh-Logs/Frames fehlen im geprüften Bestand |
| Committed Docs WP0–WP4 | Statische Adressen und offene Fragen für die Matrix | WP2/WP3 bleiben blockiert; statische Befunde werden nicht zu Laufzeitbefunden |

Geprüfter Git-Stand: HEAD `ae0496819ad798830d1fe7fde4d086c86dc3d7a4`, sauber, `main...fork/main [voraus 2]`. Ziel: `extracted/gog/S3.EXE`, SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b`, vom HA mit `sha256sum` bestätigt.

Die lokale `s4-native/STATUS.md` wurde nur zur Quellenklärung gelesen und ist **nicht** Grundlage dieses Dokuments. Sie ist nicht versioniert und durch `.gitignore` ausgeschlossen; versioniert sind `EVIDENZREGISTER.md` und `docs/STATUS.md`. Die zu Beginn angenommen übergeordnete `STATUS.md` existiert nicht.

## 2. Suchräume und Grenzen

| Suchraum | Umfang | Grenze der Negativaussage |
|---|---|---|
| `evidence/ziel1-widescreen-phase1/` | Vollständige Verzeichnisauflistung, 18 Einträge einschließlich `ghidra-checkpoint/`; JSON-Dateien lesend mit `file`, `head`, `grep` geprüft | Nur dieses Evidence-Verzeichnis; keine allgemeine Aussage über andere Evidence-Ablageorte |
| Projekt `s4-native/` | `find` ohne `.git`/`target` nach Laufzeit-/Dump-Endungen; `git ls-files` und `git log --all --name-only`; Verzeichnisnamensuche; Top-Level von `target/` | Build-Cache unter `target/` nicht rekursiv geöffnet; `.git`-Objekte nicht einzeln gelesen, stattdessen History abgefragt |
| Übergeordneter Arbeitsordner | Top-Level sowie bounded `find` mit maxdepth 2/4 und Prunes für `extracted/`, `.git`, `target`, `__pycache__`; ausgewählte GOG-Ordner gelistet | Der große GOG-Installer und sämtliche Shipped-Game-Daten wurden nicht rekursiv durchsucht |
| `~/.local/share/s3-native/` | HA: maxdepth 1; nur zwei Registry-Dateien vorhanden; ausschließlich WP5-relevante Schlüssel gelesen | Kein weiterer `$HOME`-Bereich durchsucht; keine Aussage über andere Benutzerprofile oder Wine-Prefixe |
| `/tmp` | HA: Dateinamen bis maxdepth 2 für PPM/Trace/Dump/ETL sowie Namen mit `s3play`, `s3-native`, `frame`, `wine` | Keine Treffer in diesem bounded Suchmuster; keine Vollständigkeitsaussage für `/tmp` oder das Dateisystem |
| Session-eigene Code-Attachments | HA: Verzeichnisauflistung | Leer; keine zusätzlichen Anhänge |

Beide explizit geprüften Projekt-Wine-Pfade `s4-native/target/wineprefix` und `s4-native/target/wineprefix-game` existieren nicht. Andere Wine-Prefixe wurden nicht gesucht. `$XDG_RUNTIME_DIR` (`/run/user/1000`) wurde ausdrücklich nicht durchsucht; einige `systemd-private-*`-Pfade unter `/tmp` waren nicht lesbar und wurden nicht umgangen.

## 3. Bestandsinventar

### 3.1 Original-`S3.EXE`

Im genannten Suchumfang wurden **keine verwertbaren Laufzeit-Traces, Frame Dumps oder API-Aufzeichnungen der originalen `S3.EXE` gefunden**. Vorhanden sind statische Analyse-Records und Dokumentation. Eine nicht durchsuchte Ablage bleibt möglich.

Die eigentlichen Analyse-JSON-Records in `evidence/ziel1-widescreen-phase1/` beziehen sich auf das PE-Artefakt mit dem oben genannten SHA-256 und Ghidra 12.2. Die beiden vorhandenen top-level `captures`-Felder in `function-40c5a2.json` und `xrefs-resolution-string.json` sind nach HA-`jq`-Prüfung leer. `search-resolution.stdout.json` (85 Bytes) enthält ausschließlich:

```json
{"code":"PARSE_ERROR","message":"Unknown flag: --evidence_output","retryable":false}
```

Diese Datei ist ein Werkzeug-/Parse-Befund, kein Laufzeitbeleg.

Im Evidence-Verzeichnis verifizierte vollständige Evidence-IDs:

- `ev_03304a463acc9e37cf9d39edc29e12eea8362537a0076ab624c0678235f45669`
- `ev_13c3e1135b24b438571cb7e8df1f5b991c23a7b2ded04d26af99738b7193df52`
- `ev_5298404ba2dec7e3ba525858b1eaed883e4d2f051e48567566cd37faa5a0df12`
- `ev_62809acd1df63b17c3b8de0f3f719e894860ee3bd5e800df085fdeff5663eb8c`
- `ev_821b2e0f30728b203e3c6523157bd05f5b520af0b7fe07d4c9034eba65bebe7b`
- `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d`
- `ev_97cc8e200c3b23221a01cd747d10bd8fef9848f2592808413f69388cb9d3bc8c`
- `ev_a6ee12df14ff39bc4f04cbda38f64457021be347af9e8f3a6a434f8cb990eb95`
- `ev_f7aa3471d4d50607091d081f25f6156e45fe4778ca41ec169d2d8ff85dfc8d56`

Weitere in WP2/WP4 zitierte Records sind dort mit vollständigen IDs und jeweiligen Grenzen dokumentiert. Deren Dateibestand und eine etwaige unabhängige HA-Öffnung sind je Dokument gekennzeichnet; insbesondere die WP4-`--no-retain`-Records werden nicht als unabhängig geöffnete HA-Evidence dargestellt.

### 3.2 Dokumentierte Frontend-Beobachtungen des nativen Ports

Das committed `EVIDENZREGISTER.md` dokumentiert frühere lokale `s3play`-Beobachtungen:

- Monitorliste 2560×1440 und 1920×1080; ein WQHD-Lauf mit 74,99 Hz (Zeile 28).
- Filter-Logs 800×600 → 1600×1200 und 1024×768 → 2048×1536 sowie 5/5 Filter-Tests (Zeile 36).
- Ein 800×600-PPM-Dump mit einem Body von exakt 1.440.000 Bytes (Zeile 44).

**Grenze:** Dies sind dokumentierte Beobachtungen des nativen Ports, keine neuen HA-Messungen und keine internen Werte der originalen `S3.EXE`. Roh-Logs und PPM-Dateien wurden im geprüften Bestand nicht gefunden. Aus Filter- oder Texturgrößen lassen sich weder Modusblock noch DirectDraw-Pitch oder HUD-Layout ableiten.

### 3.3 Persistierte Port-Konfiguration

HA und SA-Addendum prüften die WP5-relevanten Schlüssel in `~/.local/share/s3-native/registry.txt` und `registry.txt.backup-english`. Sie stehen in beiden Dateien in der Sektion `[HKLM\SOFTWARE\Bluebyte\Siedler3\1.0\General]`, Zeilen 57–59, mit Typangabe `4` (DWORD) und Little-Endian-Hex. Nicht WP5-relevante Registry-Werte werden nicht wiedergegeben:

| Datei | Größe | SHA-256 | Relevante Zeilen |
|---|---:|---|---|
| `registry.txt` | 2255 Bytes | `ad3b6f3e1ab9e1fb16d4bc5d83cea55d2a669efed7eaffd001f517409c6fe2c3` | 57–59 |
| `registry.txt.backup-english` | 2255 Bytes | `c2513437944006e2cb72db7b9580dd142f9a6d733beace16b160aa3cfa09e522` | 57–59 |

Beide Dateien enthalten an diesen Stellen identische Rohwerte:

| Schlüssel | Rohdatensatz | Abgeleiteter DWORD-Wert | Grenze |
|---|---|---:|---|
| `Resolution` | `4`, `02000000` | 2 bei Little-Endian-Interpretation | Persistierter Port-Wert; keine Beobachtung eines Moduswechsels |
| `ScrollMode` | `4`, `00000000` | 0 | Keine Wirkungs- oder Zeitreiheninformation |
| `ScrollSpeed` | `4`, `05000000` | 5 | Keine Wirkungs- oder Zeitreiheninformation |

Die Zahlenwerte in der Tabelle sind Umrechnungen der beobachteten Rohdaten. Eine Zuordnung `Resolution=2` zu 1024×768 ist nur eine statische WP1/WP3-Arbeitshypothese und kein Laufzeitbefund. Auch die Übereinstimmung von `ScrollMode=0` und `ScrollSpeed=5` mit statischen Konstruktor-Defaults beweist keine Laufzeitwirkung.

Die beiden Dateien sind nicht byteweise identisch; die abweichenden Schlüsselnamen sind `Language` und `LanguagePlus`, deren Werte hier nicht wiedergegeben werden. Im Verzeichnis liegen keine Trace-/Frame-Dump-Dateien. Diese Registry-Werte belegen nur einen persistierten Konfigurationszustand des Ports, keine interne Laufzeit der originalen EXE.

## 4. Matrix zu den WP4-Themen

| Thema / statischer Ausgangspunkt | Vorhandene Quelle | Laufzeitbefund für originale `S3.EXE` | Status / Grenze |
|---|---|---|---|
| Modi und Modusblock `0x730f08–0x730f40` | WP1/WP3/WP4, statische Records | keiner | **Offen**; statisch drei Modi 640×480/800×600/1024×768 mit 16 BPP |
| Surfaces/Backbuffer inklusive Pitch, CreateSurface `0x5bf800 → 0x5bec80` | WP2/WP4 | keiner | **Offen**; `lPitch`, Desc-Version und tatsächliche Abmessung nicht aufgezeichnet |
| SetDisplayMode, EnumDisplayModes, Flip/Present, Clipper | WP2/WP4 | keiner | **Offen**; keine Parameter, HRESULTs, Vtable-Ziele oder Enum-Listen zur Laufzeit |
| Auflösungswechsel und 640×480-Fallbacks `0x497dee/0x497df8`, `0x498c1c` | WP2–WP4 | keiner | **Offen**; Auslöser und Wechselverläufe unbekannt |
| HUD-/Layout-Metriken `0x730f18–0x730f40` | WP3/WP4 | keiner | **Offen**; keine Frame-Zuordnung oder Metrikwirkung |
| Minimap-Kandidat `0x730f28` | WP4 | keiner | **Offen**; bereits statisch größtenteils ungeklärt |
| Maus/Cursor, ClientToScreen, GetClientRect, ClipCursor | WP4 | keiner | **Offen** für Original-EXE; Port-Trace-Schalter sind nur Fähigkeiten, keine vorhandenen Aufzeichnungen |
| Edge-Scrolling/ScrollMode/ScrollSpeed | WP2–WP4 plus Port-Registry | keiner für Original-EXE | `ScrollMode=0` und `ScrollSpeed=5` sind nur persistierte Port-Werte; Wirkung und Original-Verhalten offen |
| Right-Drag/Zentrierung | WP4 | keiner | **Offen**; statisch nicht positiv identifiziert |
| Frontend-Frames/Filter des Ports | committed `EVIDENZREGISTER.md` | nicht zutreffend | Nur dokumentierte Port-Beobachtungen; keine Original-EXE-Baseline |

## 5. Baseline-Bewertung und fehlende Nachweise

**Im geprüften Suchumfang existiert keine belastbare Laufzeit-Baseline der originalen `S3.EXE`, weder für 4:3 noch für Widescreen.** Die dokumentierten Port-Beobachtungen und die zwei Registry-Dateien schließen diese Lücke nicht.

Für jeden Originalmodus 640×480, 800×600 und 1024×768 fehlen insbesondere:

- Modusblock- und Config-Werte vor/nach der Modus-Setzung;
- SetDisplayMode-/CreateSurface-Parameter, Surface-Desc inklusive `lPitch` und HRESULTs;
- EnumDisplayModes-Ergebnisliste, Flip/Present-Rückcodes und Clipper-Nutzung;
- Auflösungswechsel, 640×480-Fallback-Auslöser und Fenster-/Client-Rechtecke;
- HUD-/Minimap-Framezuordnung und Layout-Metriken;
- Cursorpositionen, ClipCursor-Rechtecke, Edge-/Scroll-Wirkwerte sowie Right-Drag/Zentrierung.

Damit ist WP5 als Bestandsaufnahme abgeschlossen, die fehlende Baseline bleibt aber ein **Blocker für das P0-Coding-Gate**. Sie wird nicht durch statische Analyse oder Annahmen ersetzt.

## 6. Späterer Laufzeitplan – ausdrücklich nicht freigegeben

Dieser Abschnitt ist nur ein Plan. Er ist **keine Ausführungsfreigabe**; es wurde nichts davon gestartet.

1. **Separate Freigaben:** Ein späterer Lauf der originalen `S3.EXE` unter Wine mit API-Instrumentierung und/oder `s3play`-Läufe mit vorhandenen Trace-Schaltern benötigen jeweils einen neuen ausdrücklichen Auftrag. Eine Wine-Prefix-Erstellung ist separat freizugeben.
2. **Instrumentierung:** Für die Original-EXE kämen Wine-Debug-Kanäle und/oder ein protokollierender `ddraw.dll`-Proxy/IAT-Hook für SetDisplayMode, CreateSurface, EnumDisplayModes, Flip/Present, Clipper, ClipCursor, ClientToScreen, GetClientRect und MoveWindow in Frage. Vorher ist an einem 4:3-Lauf zu prüfen, ob die Instrumentierung das Verhalten verändert. Für den Port sind vorhandene Schalter wie `S4_HOST_TRACE`, `S4_INPUT_TRACE`, `S4_FRAME_DUMP`, `S4_FRAME_AT`, `S4_FRAME_SEQ`, `S4_PEEK`, `S4_DUMP` und `S3_RESOLUTION` zu verifizieren; Ihr Vorhandensein im Quelltext belegt keine vorhandene Aufzeichnung.
3. **Aufzuzeichnende Läufe und Werte:** Je ein Baseline-Lauf in 640×480, 800×600 und 1024×768 mit 16 BPP sowie ein Moduswechsel-Lauf, beispielsweise 640×480 → 1024×768 → 640×480. Pro Lauf: Modusblock/Config, Registry-Lesen/Schreiben, API-Parameter und Rückgaben, Surface-Desc inklusive Pitch, Enum-Liste, Flip-Retries, Clip-/Fensterrechtecke, Cursor-/Edge-/Scrollwerte, Right-Drag und Minimap sowie Frame Dumps zur HUD-Zuordnung. Widescreen erst nach einem separat bestandenen Coding-Gate.
4. **Speicherung und Bereinigung:** Ausschließlich lokal außerhalb des Repos oder in ausdrücklichen gitignorierten Pfaden; Zielhash und Modus je Aufzeichnung vermerken. Roh-Logs, Screenshots, Frame Dumps und Savegames niemals committen. Vor jeder Veröffentlichung Rohdaten nach Ableitung der benötigten Befunde bereinigen; Bestands-Savegames nicht verändern. Veröffentlichung erfordert einen gesonderten Auftrag.
5. **Abbruchkriterien:** Verhaltensänderung durch Instrumentierung, Spielabsturz, unerwartete Desyncs, Umfang außerhalb der Freigabe oder Anfrage zur Veröffentlichung von Rohdaten → Stopp und Befunddokumentation. Provider-/REA-/Ghidra-Fehler bei etwaigen statischen Vorprüfungen → blockiert melden, kein Retry oder eigenständige Reparatur.

## 7. Zentrale lesende Befehle

Ausgangspunkt ist der Arbeitsordner `$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port`.

```sh
git -C "$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port/s4-native" status --short --branch
sha256sum "$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port/extracted/gog/S3.EXE"
ls -la "$HOME/Dokumente/GitHub/Die Siedler III - Linux-Port/evidence/ziel1-widescreen-phase1"
grep -nEi 'Resolution|ScrollMode|ScrollSpeed' "$HOME/.local/share/s3-native/registry.txt"
grep -nEi 'Resolution|ScrollMode|ScrollSpeed' "$HOME/.local/share/s3-native/registry.txt.backup-english"
find /tmp -maxdepth 2 -type f \( -iname '*.ppm' -o -iname '*.trace' -o -iname '*.dmp' -o -iname '*.dump' -o -iname '*.etl' -o -iname '*s3play*' -o -iname '*s3-native*' -o -iname '*frame*' -o -iname '*wine*' \) -print
```

Objdump-/REA-Statik ist in WP0–WP4 dokumentiert und wurde für WP5 nicht neu ausgeführt. Negative Suchen gelten nur für die in Abschnitt 2 genannten Muster und Pfade.

## 8. Verfahren und Übergabe an P0

Die WP5-Subsession meldet ausschließlich lesende Befehle, keine Dateien, kein Code, keine Builds/Tests, keine Instrumentierung, keine REA-/Ghidra-Aufrufe, keine Umgebungsänderungen, keine Hintergrundprozesse und kein Commit/Push. Der HA führte unabhängige lesende Gegenproben aus und schrieb nur session-interne Scratchpad-Notizen; Projekt-, Evidence- und Benutzerdateien blieben unverändert. Die lokale `s4-native/STATUS.md` wurde weder verändert noch committed.

Für P0 bleiben neben der fehlenden Original-Laufzeit-Baseline die offenen statischen Punkte aus WP2–WP4 bestehen: insbesondere Pitch/Desc-Version, Minimap, Right-Drag, Viewport-/Layout-Semantik, Clipper-Nutzung, Caller von `0x4988d0`, indirekte Zugriffe sowie die ausdrücklichen WP2-/WP3-Blocker. Eine minimale Patchstrategie ist erst nach einer separaten Bewertung dieses Coding-Gates vertretbar.

Dieses Dokument enthält keine Roh-Logs, Screenshots, Savegames, Binaries, vollständigen Traces oder Decompilat-Funktionen. Kein Push und keine externe Veröffentlichung.
