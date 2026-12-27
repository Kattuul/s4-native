# Messgrundlage für die 4K-Vergleiche (AP 4K-01)

**Deutsch** · [English](messgrundlage-4k.en.md)

**Status:** Arbeitsgrundlage für die Arbeitspakete 4K-01 bis 4K-06 (native 4K-Ausgabe mit vorhandenen hochauflösenden Grafiken, bessere Bildqualität, bildwiederholratenabhängige FPS ohne Änderung der Spielgeschwindigkeit). Sie ersetzt keine Abnahme in `ROADMAP.md`; Ziel 4 und seine Bildzeit-Vorgabe (unter 13 ms bei 75 Hz) bleiben maßgeblich.

## Ziel

Eine kleine, reproduzierbare Messgrundlage, damit die späteren Vergleiche 2×/3×/4K (Pakete 02 bis 06) auf denselben Bedingungen beruhen. Erfasst wird — soweit technisch möglich getrennt — : CPU/Gast und HD-Komposition, Pack-Ladevorgänge, Textur-Upload, Präsentation, Gesamtframezeit, Speicherbedarf, Ausgabeauflösung, Monitor-Hz und VSync. Bestehendes (`tools/renderer-probe/`, die Hooks `S4_FPS`, `S4_DRAW_TRACE`, `S4_RENDERER_TRACE`, `S4_FRAME_DUMP`) bleibt unverändert und wird ergänzt, nicht ersetzt. Produktives Renderverhalten ändert sich nicht: Alle neuen Messungen sind über Umgebungsvariablen abschaltbar und ohne sie wirkungslos.

## Werkzeuge

### 1. Reale Spielläufe: `S4_PERF_CSV=<datei>` (Modul `s3/play/src/perf.rs`)

`s3play` schreibt mit gesetzter Variable eine CSV-Datei (eine Kopfzeile, drei Zeilenarten in der Spalte `kind`):

- `info` — Ausgabezustand, den SDL meldet: Renderer, Ausgabe-/Fenstergröße in Pixeln, logische Präsentation, Anzeigemodus mit Hz, VSync-Rücklese; beim Start, bei Anzeige-/Moduswechseln und nach einem erfolgreichen kontrollierten Renderer-Wechsel (`reason=renderer switch`, vor der nächsten Frame-Zeile). `detail` trägt die key=value-Paare.
- `frame` — ein gezeichneter Frame: Gast-Frame-Sequenz (`seq`), Gast-/Textur-/Fenstergrößen, die Frontend-Phasen in ms (`compose_ms`, `update_ms`, `render_ms`, `present_ms`, `total_ms`), die CPU-Deltas seit der vorherigen Frame-Zeile (`cpu_proc_ms` Prozess, `cpu_guest_ms` Haupt-Gast-Thread) und die residente Speichergröße (`rss_kb`). `compose_ms` ist bei Redraws leer (der komponierte Frame wird aus dem Cache wiederverwendet); Redraws erkennt man an wiederholter `seq`.
- `pack` — ein bei erster Benutzung gelesenes Grafikpaket (`.s3hd`): `seq` = Dateinummer, `total_ms` = Ladezeit, `detail` = Dateiname, Jahreszeit, Bytes, Grafikzahl.
- `ground` — eine geladene eigene Bodenkachel-Datei; `total_ms` = Ladezeit.

Auswertung: `python3 tools/renderer-probe/analyze_game.py <csv> [<csv>...]` (Statistiken getrennt für neue Gast-Frames und Redraws, Median/p95/p99, RSS-Verlauf, Paketladungen). Synthetische Tests: `python3 tools/renderer-probe/test_analyze_game.py`. Die CSV ist ein Lauf-Artefakt und wird nicht committet.

### 2. Synthetische Frames: `tools/renderer-probe/` (AP 3.6, erweitert in AP 4K-01)

- Neu `probe modes`: alle Displays mit allen Modi (Auflösung @ Hz) — das Monitor-Raten-Inventar für die Messbedingungen; ohne Renderer, lesend.
- `probe bench` schreibt jetzt eine sechste CSV-Spalte `rss_kb` (residente Speichergröße aus /proc, unter Linux).
- `run.sh` fährt zusätzlich eine **synthetische** 2×/3×/4K-Sektion: Skalierungs-Readbacks 1280×720 → 2560×1440 (2×) und → 3840×2160 (3×/4K, nearest/pixelart/linear) sowie Benches mit großen Quelltexturen (2560×1440, 3840×2160) bei VSync 0. Diese Fälle messen Upload, Skalierung und Speicher auf der realen GPU — **keine physische 4K-Ausgabe und kein 4K-Pacing** und müssen in jeder Aussage als synthetisch gekennzeichnet werden.
- `analyze.py` wertet alle `bench*.csv` aus (inkl. RSS-Spalte) und gibt das Modi-Inventar (`modes.log`) aus.

## Messbedingungen, die jeder Vergleich festhalten muss

- Gerät und Treiber (Gerätename im Log prüfen: Referenz „AMD Radeon RX Vega (RADV VEGA10)“, nicht „llvmpipe“), SDL-/Mesa-Version, Session (Wayland/X11).
- Monitore und Modi je Display (aus `probe modes`): Auflösungen und Bildwiederholraten.
- Renderer (`--renderer`), VSync (Wunsch und Rücklese), Fenstergröße in Pixeln, logische Präsentation, Skalierungsmodus.
- Gastbildgröße, Texturgröße (HD-Faktor), Frameinhalt (echte Szene oder synthetisch), Warmup und Anzahl Läufe, Timeout-/Abbruchbedingungen.
- Release-Build; reale Läufe mit temporärer Kopie der legal vorhandenen Spieldateien und frischem `XDG_DATA_HOME` je Lauf; Läufe nacheinander, nicht neben Builds oder Renderings.
- Bei realen Läufen: Spielstand/Szene und die Klickfolge gehören zu den Bedingungen; ein Einzellauf beweist keine Allgemeingültigkeit.

## Abnahmekriterien für die 2×/3×/4K-Vergleiche (verbindlich für AP 4K-02 bis 06)

1. **Getrennte Phasen:** compose/update/render/present/total je Frame aus `S4_PERF_CSV`, als Median und p95/p99 (nicht nur Mittelwert), neue Gast-Frames und Redraws getrennt.
2. **Bildzeit:** Ziel unter 13 ms bei 75 Hz (ROADMAP Ziel 4). Bei VSync an gilt das Pacing des Monitors (≈13,33 ms @74,99 Hz); CPU-seitige Gesamtzeit und Pacing werden getrennt gemessen, VSync aus und an nie vermischt.
3. **Speicher:** RSS-Verlauf (`rss_kb`) und Paket-Bytes je Ladevorgang; 2× gegen 3×/4K mit derselben Szene vergleichen — kein unkontrolliertes Wachstum.
4. **Pack-Ladevorgänge:** Ladezeit und Bytes je Paket (`pack`/`ground`-Zeilen); erster Aufbau und laufender Betrieb getrennt ausweisen.
5. **Ausgabeauflösung, Monitor-Hz, VSync:** `info`-Zeilen beim Start, bei Display-Wechseln und nach erfolgreichem kontrolliertem Renderer-Wechsel. Eine physische 4K-Ausgabe wird nur mit belegtem 4K-Monitor behauptet; sonst gilt 3840×2160 als synthetischer/offener Fall.
6. **Bildgleichheit:** Readback-Vergleiche (`probe format`/`scale`) bleiben auf opengl/vulkan/gpu byte-genau; Readback ist nicht mit physischen Monitorpixeln gleichzusetzen.
7. **Ehrlichkeit:** Keine FPS- oder 4K-Behauptung ohne Messung; automatisiert geprüft, manuell geprüft, injiziert und nicht geprüft klar trennen (AGENTS.md).

## Messgrenzen (stehen in jeder Aussage mit)

- Die Phasenzeiten sind CPU-seitige Aufrufzeiten um die SDL-Aufrufe, nicht GPU-Completion.
- `cpu_guest_ms` ist die Prozess-CPU ohne den Fenster-Thread (der Hauptthread führt die SDL-Schleife), also alle Gast-Threads zuzüglich Audio-Mixer; eine Aufteilung je Gast-Thread ist nicht verfügbar.
- RSS und CPU-Zähler kommen aus /proc (Linux) und sind Momentaufnahmen je Zeile; außerhalb Linux leer.
- `compose_ms` ist bei Redraws leer (Cache); die Auswertung trennt Redraws über die Sequenznummer.
- Ein Einzelfenster auf einer laufenden Desktop-Session misst unter Compositor-Bedingungen.
- Die synthetischen 4K-Fälle (3840×2160) messen Upload/Skalierung/Speicher, keine physische 4K-Ausgabe und kein 4K-Pacing; ohne 4K-Monitor bleibt die physische 4K-Ausgabe offen.
- Xvfb/llvmpipe ist kein Vega-Nachweis.
- Asset-Grundlage (AP 4K-01, Details im lokalen Inventar außerhalb des Repositories): Alle vorhandenen Motiv-Packs liegen in 2× vor; nur der eigene Boden existiert zusätzlich in 3×. **Update AP 4K-02:** Der HD-Faktor ist nicht mehr fest auf 2 verdrahtet — `--hd-factor 3` (Vorgabe 2) setzt das Bild nativ in 3× zusammen, das Packformat ist um `S3HD0002` mit Faktor-Feld erweitert, und ein kleiner lokaler Beweisdatensatz (Sägewerk 13_0/13_1, Träger Folge 0, eigener Boden `kacheln_3.bin`) existiert in 3× im lokalen Evidence-Pfad von AP 4K-02 außerhalb des Repositories (nicht committed). Alle übrigen Motive fallen im 3×-Lauf auf die Grafik des Spiels zurück (dokumentierte Fallback-Kette in `s3/play/src/hdpack.rs`); ein 2×-Paket wird niemals still als 3× gelesen. Reale 2×/3×-Messwerte und Grenzen: `EVIDENZREGISTER.md` S4-4K-02. **Update AP 4K-03:** `--output auto|<Breite>x<Höhe>` (Variable `S4_OUTPUT`) wählt die Ausgabegröße (Fenster/Vollbild) ausdrücklich und unabhängig von der Spielauflösung; `--output 3840x2160` präsentiert das logische 1280×720-Bild in 4K (ohne `--hd` skaliert SDL mit `--scale`, mit `--hd --hd-factor 3` nativ). Die `info`-Zeile der Mess-CSV trägt jetzt zusätzlich `wanted_output=` (Wunschgröße) neben `output=`/`window=` (Ist-Zustand), damit eine Begrenzung auf dem Monitor in den Messdaten sichtbar ist. Die Refresh-Kette wurde untersucht: `pacing(hz)` in `s4/host/src/ddraw.rs` kennt keine 75-Hz-Grenze (20–1000 Hz); Raten über 75 Hz sind mangels Hardware nur synthetisch per Unit-Test belegt. Reale Messwerte und Grenzen: `EVIDENZREGISTER.md` S4-4K-03. **Update AP 4K-04:** Die Exportpipeline für 2×/3× steht (`tools/hd/make_packs.py --factor 2|3`, neu `tools/hd/blender_pack.py` für eigene Renderings; Ablauf und Schema in `docs/blender-export.md`). Erste native 3×-Motivpakete liegen lokal vor; nicht exportierte Gruppen fallen je Grafik auf die dokumentierte Rückgriffskette zurück (`a_partial_pack_falls_back_per_graphic` in `s3/play/src/hdpack.rs`). Herkunft je Motiv (nativ gerendert / KI-hochgerechnet / resampled) ist im lokalen Manifest auszuweisen und nicht gleichzusetzen. Reale Messwerte und Grenzen: `EVIDENZREGISTER.md` S4-4K-04. **Update AP 4K-05:** Der FSR-1-Prototyp (`tools/fsr1probe`, Design und Integrationsprüfung in `docs/fsr1-prototype.md`) misst den FSR-Pass **offscreen inkl. echtem GPU-Completion-Wait** (blockierendes `device.poll` je Iteration, serialisiert = Einzelbild-Latenz, kein Pipelining; Adapter im Log prüfen: „AMD Radeon RX Vega (RADV VEGA10)“, nicht llvmpipe) — **ohne** Fenster-Upload/Present; Upload/Present werden weiterhin getrennt mit `probe bench` gemessen (CPU-seitige Aufrufzeiten, keine GPU-Completion). Bildvergleiche laufen über `tools/renderer-probe/fsr1_compare.py`: (a) SDL-Nearest/Linear über den um eine Eingabedatei erweiterten `scale`-Modus (echter GPU-Readback), (b) FSR 1 (EASU, EASU+RCAS) über fsr1probe (WGSL-Compute-Pass auf der realen GPU oder CPU-Referenz; CPU↔GPU-Kreuzprüfung `--device both --check`), (c) native Referenz. Synthetische Eingaben werden per Box-Filter aus der nativen Referenz abgeleitet (**als Simulation gekennzeichnet**, keine echte niedrigere Spielauflösung); reale Szenen stammen aus echten Läufen mit identischem Skript und identischem Pack-Bestand, Frame-Dumps über `S4_FRAME_SEQ`/`S4_FRAME_DUMP`/`S3_HD_DUMP`. Herkunft je Bild ist auszuweisen (native 3×-Blender-Grafik / herunterskalierte 6×-Quellen / FSR-Rekonstruktion); FSR ist nicht als Ersatz für fehlende native Details und nicht als automatisch bessere Bildqualität darzustellen. Kontaktbögen und Vergleichsbilder liegen nur im lokalen Evidence-Pfad von AP 4K-05 außerhalb des Repositories (nicht im Repository); automatisierte Metriken (PSNR, Kanten-PSNR, MAE) ersetzen kein Maintainer-Urteil. Reale Messwerte und Grenzen: `EVIDENZREGISTER.md` S4-4K-05. **Präzisierung im Folge-Commit:** Bench-Iteration 0 des FSR-Prototyps enthält noch die GPU-Zeit des einmaligen Uploads vor der Schleife („ohne Upload“ gilt streng ab der zweiten Iteration; Mediane über 30 Iterationen praktisch unberührt); weitere Werkzeug-Korrekturen und dokumentierte Grenzen (u. a. RCAS-Summationsreihenfolge mit möglicher letzter-ULP-Abweichung zum Official, künstliche 1-px-Randkanten durch `edge_mask`): `docs/fsr1-prototype.md` Abschnitt 7. **Update AP 4K-06 (Gesamtabnahme):** Die unabhängige Gesamtabnahme hat die Kette 4K-01 bis 4K-05 geprüft: Commit-Kette verifiziert, alle automatisierten Tests auf dem finalen Stand (`101232f`) wiederholt (137/137 s3-play, 17/17 s4-host, 31/31 fsr1probe, 36/36 test_packs, 6/6 test_analyze_game, 18/18 test_fsr1_compare, 43/43 test_kern), alle 13 vorhandenen `perf.csv` mit `analyze_game.py` re-analysiert (alle publizierten Werte reproduzieren exakt — Analyse vorhandener Evidence, keine neue Messung), kleiner realer Smoke-Test (Original-Default gegen `--hd --hd-factor 3 --output 3840x2160`) bestätigt native 3×-Texturgröße (3840×2160), 4K-Begrenzung auf den Monitor (2560×1440) und Partial-Pack-Fallbacks. Vollständige Anforderungsmatrix und Gesamtempfehlung: `docs/abnahme-4k.md`, Evidenz: `EVIDENZREGISTER.md` S4-4K-06.
