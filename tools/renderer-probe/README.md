# Renderer-Probe (AP 3.6, erweitert um AP 4K-01)

**Deutsch** · [English](README.en.md)

Quelltext eines reproduzierbaren Messwerkzeugs für die Bild- und Laufzeitvergleiche an der
Präsentationsgrenze (`s3play --renderer auto|opengl|vulkan|gpu|software`). Nur der Quelltext
gehört ins Repository; gebaute Binaries, Logs, Rohbilder und CSVs bleiben außerhalb (Standard:
ein lokaler Probe-Evidence-Pfad außerhalb des Repositories) und werden nicht committet. Die Messgrundlage für reale Spielläufe
(`S4_PERF_CSV`, Auswertung `analyze_game.py`) und die Abnahmekriterien für die 2×/3×/4K-Vergleiche
stehen in [docs/messgrundlage-4k.md](../../docs/messgrundlage-4k.md).

## Was es misst

- `modes` (AP 4K-01): alle Displays mit allen Modi (Auflösung @ Hz) — das Monitor-Raten-Inventar
  für die Messbedingungen; ohne Renderer und Fenster, nur lesend.
- `info`: aktiver Renderer, SDL-/Video-Treiber, native Texturformate, die nach
  `renderer.rs::select_frame_format` gewählte Upload-Formatwahl (bevorzugt ABGR8888, sonst
  XBGR8888) und ob sie nativ ist, VSync-Rücklese, Monitormodus; für `gpu` die SDL_GPU-Geräteinfo.
- `format`: Upload-/Readback-Nachweis mit synthetischen byte-weisen RGBA-Frames — Gastmuster
  (Alpha 255), Layout-Muster (Alpha 0/64/128/255, Blendmode NONE) und Alpha-Verlauf über ungerade
  Breiten (z. B. 7×5, 13×11, 21×9, 640×480). Erwartung: Farben auf allen Backends exakt;
  ABGR8888 erhält das Alpha-Byte exakt, XBGR8888 ignoriert das vierte Byte; Software konvertiert
  maskenbasiert farbtreu.
- `scale`: Skalierungs-Readback (nearest/linear/pixelart/integer, Letterbox bzw. Integer-Scale)
  mit deterministischem Feature-Muster, flera Framegrößen (8×8, ungerade 13×11, spielnah
  640×480/800×600/1024×768), Letterbox-Geometrie, absoluter Block-Check bei nearest mit
  ganzzahligem Faktor und Rohextrakt je Backend zum backend-übergreifenden Vergleich.
  **Neu in AP 4K-05:** optionaler Parameter `[infile.raw]` — die Quelle wird dann aus einer
  rohen RGBA-Datei (srcW·srcH·4 Bytes) statt aus dem eingebauten Muster gelesen, damit SDL-
  Skalierung und andere Upscaler (z. B. `tools/fsr1probe`) auf **identischer Eingabe** verglichen
  werden können; ohne den Parameter bleibt das Verhalten unverändert (der absolute Block-Check
  gilt nur für das eingebaute Muster).
- `resize`: Fenstergrößen-Anfragen (inkl. ungerader Größen) mit Readback je Schritt; protokolliert,
  welche Größe SDL tatsächlich meldet (unter Wayland entscheidet der Compositor).
- `bench`: Laufzeitmessung mit identischem Inhalt und identischem Frameformat — Warmup, dann
  wiederholte Upload-/Render-/Present-Aufrufe, je Frame Update-/Render-/Present-/Gesamtzeit in
  eine CSV (AP 4K-01: sechste Spalte `rss_kb`, residente Speichergröße aus /proc unter Linux).
  VSync 0 = rohe Backend-Zeiten, VSync 1 = Pacing; beide werden getrennt gemessen und
  nie vermischt verglichen.
- Synthetische 2×/3×/4K-Fälle (AP 4K-01, in `run.sh`): Skalierungs-Readbacks 1280×720 →
  2560×1440 (2×) und → 3840×2160 (3×/4K) sowie Benches mit großen Quelltexturen bei VSync 0.
  Sie messen Upload, Skalierung und Speicher auf der realen GPU — **keine physische 4K-Ausgabe
  und kein 4K-Pacing** und sind in jeder Aussage als synthetisch zu kennzeichnen.

## Grenzen (stehen in jeder Aussage mit)

- `SDL_RenderReadPixels` liest das aktuelle Render-Ziel (Offscreen-Textur oder Fenster-Backbuffer).
  Das ist **nicht** mit physischen Monitorpixeln gleichzusetzen; „identische Ausgabe“ bedeutet
  immer identischen Readback.
- Xvfb/llvmpipe ist kein Vega-Nachweis: Vor jeder Zahl in den `info`-Logs den Gerät namen prüfen
  (Referenz: „AMD Radeon RX Vega (RADV VEGA10)“, nicht „llvmpipe“).
- Sampling-Rundungsdifferenzen (z. B. linear/pixelart bei nicht ganzzahligem Faktor auf Software)
  sind dokumentiert und von exakt erwarteter Gleichheit unterschieden; `analyze.py` weist beides
  getrennt aus.
- Ein Einzelfenster auf einer laufenden Desktop-Session misst unter Compositor-Bedingungen; die
  Messbedingungen (Fenstergröße, Modus, VSync, Warmup, Läufe) stehen in jedem Log und in
  `EVIDENZREGISTER.md`.

## Bauen und Ausführen

```sh
tools/renderer-probe/run.sh [result-dir]     # baut und fährt die ganze Matrix
python3 tools/renderer-probe/analyze.py [result-dir]   # Vergleiche und Statistiken
python3 tools/renderer-probe/test_analyze_game.py      # synthetische Tests des Spiellauf-Analyzers
```

**FSR-1-Vergleiche (AP 4K-05):** `python3 tools/renderer-probe/fsr1_compare.py matrix|files ...`
vergleicht Upscaler auf identischer Eingabe bei 3840×2160: (a) SDL-Nearest/Linear über den
`scale`-Modus mit Eingabedatei (echter GPU-Readback je Backend), (b) FSR 1 (EASU, EASU+RCAS) über
`tools/fsr1probe` (WGSL-Compute-Pass auf der realen GPU oder CPU-Referenz), (c) eine native
Referenz. Synthetische Eingaben werden per Box-Filter aus der Referenz abgeleitet (als Simulation
gekennzeichnet); reale Szenen sind Frame-Dumps, die der Aufrufer bereitstellt. Ausgaben (Rohbilder,
Metriken als CSV/Markdown, Kontaktbögen als PNG) gehen ausschließlich in das mit `--out` angegebene
Verzeichnis außerhalb des Repositorys. Tests: `python3 tools/renderer-probe/test_fsr1_compare.py`
(reine FunktionsTests, kein GPU/SDL nötig). Design und Grenzen: `docs/fsr1-prototype.md`.

Für reale Spielläufe schreibt `s3play` mit `S4_PERF_CSV=<datei>` eine Mess-CSV (Schema in
`s3/play/src/perf.rs`); `python3 tools/renderer-probe/analyze_game.py <csv> [<csv>...]` wertet sie
aus (Phasen je Frame, neue Gast-Frames vs. Redraws, Paketladungen, RSS). Details, Messbedingungen,
Abnahmekriterien und Grenzen: [docs/messgrundlage-4k.md](../../docs/messgrundlage-4k.md).

Voraussetzungen: eine reale Display-Session (Wayland oder X11) mit der GPU; `vulkan` und `gpu`
brauchen eine reale Surface. Das Skript findet die SDL3-Header über `pkg-config`, sonst über den
Homebrew-Präfix (`/home/linuxbrew/.linuxbrew/include`, Referenzsystem Bazzite mit SDL 3.4.22 aus
Homebrew, Runtime `/usr/lib64/libSDL3.so.0`); `SDL_CFLAGS`/`SDL_LIBS` überschreiben das. Jeder
Fall läuft als eigener Prozess unter `timeout` mit bereinigter Umgebung
(`LD_LIBRARY_PATH`/`LD_LIBRARY_PATH_ORIG` entfernt).

Die Ausgabe des Werkzeugs ist reine Diagnoseausgabe (englisch, vgl. AGENTS.md); dieses README
existiert zweisprachig.
