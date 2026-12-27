# Tests und Prüfung

**Deutsch** · [English](TESTING.en.md)

Nichts hier beweist, dass die Portierung „perfekt“ ist; jede Schicht hat eine Prüfung, die die bisher gefundenen Fehler
entdeckt hätte, und am Ende stehen die Stellen, an denen die Prüfungen schwächer sind.

## 1. Konformität der Befehle (`tools/test_x86.sh`)

Für jede unterschiedliche *Form* eines Befehls, die in den übersetzten Modulen vorkommt (Operation,
Operanden- und Adressierungsart, Klasse der Direktwerte), führt der Test den Befehl auf dem Prozessor (unter
Wine, 32 Bit) und als übersetzten Rust-Code aus, ausgehend von denselben zufälligen Registern, Flags, Speicherinhalten und
x87-Zuständen, und verlangt gleiche Register, definierte Flags, Speicherfenster und x87-Zustände (Register, Tags, TOP,
Bedingungscodes, Ausnahme-Flags).

Das ursprüngliche Projekt führte ihn mit Die Siedler IV aus (etwa 7.000 Formen, Hunderttausende Läufe je Durchgang). In Terra
Renovata stammen die Fälle aus `S3.EXE` und `ir50_32.dll`; **das wurde noch nicht ausgeführt**.

```sh
S3_GAME=/path/to/the/s3/game tools/test_x86.sh   # anderer Spielordner als extracted/s3
tools/test_x86.sh                      # Fälle aus den Modulen des Spiels neu erzeugen, falls sie fehlen, dann ausführen
S4_X86_ITERS=200 tools/test_x86.sh     # mehr Läufe je Form
S4_X86_ONLY=fsub tools/test_x86.sh     # ein einzelner Befehl
REGEN=1 tools/test_x86.sh              # Fälle neu erzeugen
```

Bewusst ausgenommen (siehe [`s4/docs/lift.md`](../s4/docs/lift.md)): Flags, die laut Handbüchern undefiniert sind,
Divisionsfehler, x87-Werte außerhalb des normalen Bereichs und Formen, die im Spiel nicht vorkommen.

**Die Abdeckung gilt je Modul.** Später hinzugefügte Module bringen neue Formen mit: Bei Die Siedler IV brachte die Übersetzung von
`binkw32.dll` `fsin`, `fcos`, `fpatan` und andere, die das Spiel selbst nie ausführt, und ein Fehler darin (siehe unten) blieb
unbemerkt, bis der Ton falsch klang. Um ein weiteres Modul zu prüfen: `target/release/lift cases s4/x86test/src/cases.rs <module.dll>`,
dann mit `S4_X86_FROM`/`S4_X86_TO` um die Formen herum ausführen, die Segmentregister auf den Stack legen oder von dort holen; sie
bringen die native Seite bauartbedingt zum Absturz. Bei `binkw32.dll` bleiben als Unterschiede `fprem`/`fprem1`/`fptan`/`fscale`/`fyl2x`/`f2xm1`
mit ungültigen Argumenten, `fstp m80` bei einigen Sonderwerten, das von `fnsave`/`fnstenv` geschriebene Speicherabbild
und die von `push cs/ds/es` abgelegten Selektorwerte.

## 2. Die x87 in Software (`s4/x87`)

`cargo test -p s4-x87` und `s4/x87/tests/x87.rs` vergleichen mit der Hardware-FPU, für Arithmetik in allen
Rundungs- und Genauigkeitsmodi. Die transzendenten Funktionen sind korrekt gerundet und stimmen über ihren normalen Bereich mit der
Hardware bis auf ein oder zwei ulp überein (die Ergebnisse der Hardware unterscheiden sich zwischen CPU-Herstellern
im letzten Bit; nahe den Nulldurchgängen von `fsin`/`fcos` verliert die Hardware an relativer Genauigkeit, weil ihr
internes π nur 66 Bit hat, dort sind die relativen Unterschiede also größer, absolut unter 1e-15).
Ein Regressionstest deckt den Fehler in der Argumentreduktion ab, der den Ton von Bink verfälschte.

## 3. Funktionsebene und ganzes Bild

- `s4/difftest`: die Testumgebung für Vergleichstests (lädt die originalen DLLs unter Wine und vergleicht übersetzte
  Funktionen mit ihnen auf zufälligen Eingaben).
- `s4/formats-clean`: eigene Testsammlung (`cargo test` in jenem Verzeichnis): Vektoren der Spezifikation für jedes
  Format, dazu das Protokoll der Prüfung und des differenziellen Fuzzings in `REVIEW.md`.

## 4. Die Siedler III

Diese Tests brauchen keine Spieldateien; nur für die Tests von `s3-play` muss der übersetzte Code vorhanden sein (`tools/lift_s3.sh`):

```sh
cargo test --release -p s3-play            # Frontend: Anzeige, Eingabe, Slotnamen, Grafik
cargo test --release -p s4-x87 --lib
cargo test --release -p s4-formats-clean
cargo test -p fsr1probe                     # FSR-1-Prototyp: CPU-Referenz, Muster, WGSL-Validierung (AP 4K-05)
python3 tools/hd/test_packs.py                              # Grafikpakete inkl. Faktor 2/3 und Blender-Export (braucht Pillow)
python3 tools/renderer-probe/test_analyze_game.py           # Mess-CSV-Analyzer (synthetische Zeilen)
python3 tools/renderer-probe/test_fsr1_compare.py           # FSR-Vergleichswerkzeug: Metriken, IO, Bögen (AP 4K-05)
python3 s3/launcher/tests/test_kern.py                      # Launcher
bash s3/launcher/tests/oberflaechentest.sh                  # Launcher-Fenster, auf einer eigenen Anzeige
```

Die CI führt alle außer den Tests von `s3-play` und des Launchers aus und prüft, dass alles mit Platzhaltern für den übersetzten Code
kompiliert. `S4_AUTOCLICK`, `S4_FRAME_DUMP` und `S4_AUDIO_DUMP` ([RUNNING.md](RUNNING.md)) steuern das Spiel per Skript und zeichnen
Bild und Ton auf; `tools/headless.sh` führt es auf einer eigenen Anzeige aus.

**Grafikpakete (AP 4K-02/04):** `tools/hd/test_packs.py` prüft mit synthetischen Bildern und einem Upscaler-Ersatz unter anderem die
Paketheader (`S3HD0001` mit Faktor 2 bitkompatibel, `S3HD0002` mit Little-Endian-Faktorfeld), die Bilddimensionen je Faktor, klare
Fehler bei ungültigen Faktoren, falscher Upscaler-Größe und vorhandenem Paket anderen Faktors, die Wiederholbarkeit sowie den
Blender-Export (`blender_pack.py`): Ankerrechnung `crop // factor - anchor`, Kleiderkanäle, Plan-Fehlerfälle und die Dateiprüfung.
Die Rückgriffskette partieller Pakete ist in `s3/play/src/hdpack.rs` getestet (`a_partial_pack_falls_back_per_graphic`).

**Renderer-Probe (AP 3.6, erweitert in AP 4K-01):** `tools/renderer-probe/run.sh [ergebnis-ordner]` baut das Probe-Werkzeug gegen das System-SDL3 und fährt die
synthetische Bildvergleichs- und Laufzeitmatrix auf der realen Display-Session (ein Prozess je Fall, `timeout`-begrenzt, bereinigte
Umgebung; Ergebnisse standardmäßig in einem lokalen Probe-Evidence-Verzeichnis außerhalb des Repositories und nicht committet). `python3 tools/renderer-probe/analyze.py
<ergebnis-ordner>` vergleicht die Backends (exakte Gleichheit vs. dokumentierte Sampling-Rundungsdifferenzen) und rechnet die
Bench-Statistiken (Median/p95/p99, Ausreißer) getrennt für VSync aus und an. AP 4K-01 ergänzte den Modus `modes` (Monitor-Raten-Inventar),
die Bench-Spalte `rss_kb` (Speicher) und eine synthetische 2×/3×/4K-Sektion in `run.sh`. AP 4K-05 erweiterte den `scale`-Modus um einen optionalen Eingabedatei-Parameter (rohes RGBA, abwärtskompatibel), damit SDL-Skalierung und FSR auf identischer Eingabe verglichen werden können. Für reale Spielläufe schreibt `s3play` mit
`S4_PERF_CSV=<datei>` eine Mess-CSV, die `python3 tools/renderer-probe/analyze_game.py <csv>` auswertet (Tests:
`python3 tools/renderer-probe/test_analyze_game.py`). Voraussetzungen und Grenzen (reale Surface für
vulkan/gpu, Readback ≠ physische Monitorpixel, Xvfb/llvmpipe kein GPU-Nachweis) stehen in `tools/renderer-probe/README.md`; Messbedingungen,
Abnahmekriterien und Grenzen für die 2×/3×/4K-Vergleiche in [messgrundlage-4k.md](messgrundlage-4k.md); die
Referenzmessung mit allen Bedingungen und der Abnahme-Matrix ist in `EVIDENZREGISTER.md` (`S3-RENDERER-ACCEPT`) dokumentiert.


**FSR-1-Prototyp (AP 4K-05, Folge-Commit):** `cargo test -p fsr1probe` prüft die CPU-Referenz (Konstantenformeln, Bit-Trick-Approximationen, Determinismus, flache Flächen bleiben flach, Quadranten-Geometrie, RCAS schärft Kanten, Schwarz bleibt Schwarz, Roundtrip), die WGSL-Shader (Parse + Validierung durch naga **ohne GPU**), Muster-/IO-Hilfen mit Regressionstests für Tiny-/Hochformat-Größen und malformed PPM-Header sowie die CSV-/Aufrufregeln (`device`-Spalte, `--device both` ↔ `--check`). Dazu kommen **GPU-Tests** (Fsr1-Kette, RCAS-only mit Nicht-Schwarz-Prüfung, `set_sharpness`), die auf einem verfügbaren Adapter wirklich laufen (Referenzsystem: Vega, RADV/Vulkan) und sonst mit Hinweis übersprungen werden — `cargo test` bleibt damit auch auf GPU-losen Maschinen grün. Die **Leistungs**-Nachweise (CPU↔GPU-Kreuzprüfung in 4K, `--bench N`) laufen weiterhin über die CLI (`fsr1probe run ... --device both --check`, `--bench N`); Bedingungen und Ergebnisse stehen im Evidenzregister (S4-4K-05) und in [fsr1-prototype.md](fsr1-prototype.md) Abschnitt 7. `python3 tools/renderer-probe/test_fsr1_compare.py` prüft das Vergleichswerkzeug (Metriken gegen handgerechnete Werte, PPM-/Raw-IO, Box-Ableitung, Kontaktbogen-Layout) ohne GPU und läuft seit dem Folge-Commit auch mit `-W error::ResourceWarning` fehlerfrei. **AP 4K-06 (Gesamtabnahme):** Alle genannten Suiten wurden auf dem finalen Stand (`101232f`) wiederholt — `cargo test -p s3-play -p s4-host --target x86_64-unknown-linux-gnu --offline` (137/137 + 17/17), `cargo test -p fsr1probe … -- --test-threads=1` (31/31, davon 3 echte GPU-Tests auf der Vega), `tools/hd/test_packs.py` (36/36), `tools/renderer-probe/test_analyze_game.py` (6/6), `tools/renderer-probe/test_fsr1_compare.py` (18/18, auch mit `-W error::ResourceWarning`), `s3/launcher/tests/test_kern.py` (43/43). Umgebungshinweis: In dieser Sandbox zeigen Python-Tests ohne saubere Umgebung (`env -u LD_LIBRARY_PATH -u LD_LIBRARY_PATH_ORIG PATH=/usr/bin:/bin /usr/bin/python3`) und fork-Startmethode umgebungsbedingte Fehler (`sys.executable` zeigt auf die Vibe-AppImage; forkserver blockiert) — Repo-Code unverändert, Details in `EVIDENZREGISTER.md` S4-4K-06.

## Was nicht abgedeckt ist

- Nur Teile des Spiels wurden *gespielt*; es gibt keinen Vergleich ganzer aufgezeichneter Partien mit dem Original.
- LAN zwischen zwei echten Rechnern, andere CPU-Architekturen und Betriebssysteme.
