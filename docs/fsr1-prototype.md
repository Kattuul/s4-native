# FSR-1-Prototyp und Integrationsprüfung (AP 4K-05)

**Deutsch** · [English](fsr1-prototype.en.md)

**Status:** Arbeitspaket 4K-05 von 4K-01 bis 4K-06. Dieser Prototyp ist bewusst **kein**
produktiver Renderer-Eingriff: `s3play`, die Präsentationsgrenze (`docs/ARCHITECTURE.md`), die
Spiellogik, Gastkoordinaten und Savegames bleiben unverändert. Er liefert (a) eine nachprüfbare
FSR-1-Implementierung, (b) kontrollierte Bild- und Laufzeitvergleiche bei 3840×2160 und
(c) eine konkrete Integrationsempfehlung. Messwerte und ihre Grenzen stehen im Evidenzregister
(Eintrag S4-4K-05), die Messregeln in [messgrundlage-4k.md](messgrundlage-4k.md).

## 1. Quelle und Lizenz (verbindlich)

Der Prototyp portiert **AMD FidelityFX Super Resolution 1** ausschließlich aus der offiziellen
Quelle:

| Angabe | Wert |
|---|---|
| Repository | <https://github.com/GPUOpen-Effects/FidelityFX-FSR> (AMD GPUOpen) |
| Stand | Tag **v1.0.2**, Commit **a21ffb8f6c13233ba336352bdff293894c706575** (2021-11-15) |
| Shader-Version im Code | **v1.20210629** (`ffx_fsr1.h`) |
| Lizenz | **MIT**, „Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved.“ |
| Lizenztext | `tools/fsr1probe/vendor/license.txt` (unverändert aus dem Repository) |
| Originaldateien | `tools/fsr1probe/vendor/ffx_fsr1.h`, `ffx_a.h` (unverändert, SHA-256 in `tools/fsr1probe/README.md`) |

Die MIT-Lizenz erlaubt Nutzung, Kopie, Modifikation und Verbreitung unter Beibehaltung von
Copyright- und Permission-Notice; beides ist durch die vendor-Dateien und die Lizenzköpfe der
portierten Quellen erfüllt. Es wurden keine Spielgrafiken, Modelle oder sonstigen lokalen
Bestände auf externe Dienste hochgeladen; die Recherche betraf nur die offizielle AMD-Quelle.

## 2. Was der Prototyp ist

`tools/fsr1probe` (Rust, Workspace-Mitglied, Abhängigkeit wgpu 30 wie die vorhandene `s4/gpu`):

- **CPU-Referenz** (`src/fsr1.rs`): Port der 32-Bit- („F“-)Variante von **EASU** (Edge Adaptive
  Spatial Upsampling, 12-Tap-Kernel mit vier Gather-Footprints, Richtungs-/Längenakkumulation,
  Lanczos2-Approximation, Min/Max-Deringing) und **RCAS** (Robust Contrast Adaptive Sharpening,
  5-Tap-Kreuz, Lobe-Limiter 0,1875, Sharpness in Stops) aus `ffx_fsr1.h` — inklusive der
  Bit-Trick-Approximationen `APrxLoRcpF1`/`APrxMedRcpF1`/`APrxLoRsqF1` (bit-exakt via
  `f32::from_bits`).
- **WGSL-GPU-Pass** (`src/fsr1_easu.wgsl`, `src/fsr1_rcas.wgsl`): dieselben Algorithmen als
  Compute-Shader. EASU nutzt echte `textureGather`-Aufrufe mit filtering Clamp-to-Edge-Sampler
  (wie das offizielle Vulkan-Sample `FSR_Pass.glsl`), RCAS `textureLoad`; die EASU-Zwischenstufe
  liegt als rgba32float vor (das Sample nutzt rgba32f/rgba16f), die RCAS-Ausgabe als rgba8unorm.
  Kompiliert wird zur Laufzeit durch naga (über wgpu) — **kein externer Shader-Compiler nötig**.
- **Kreuzprüfung CPU↔GPU** (`--device both --check`): pixelweiser Vergleich der Ausgaben. Auf dem
  Referenzsystem (AMD Radeon RX Vega, RADV VEGA10, Vulkan) stimmen beide bis auf höchstens
  **1 LSB** überein (Hardware-Rundung des rgba8unorm-Ausgangs); bei den meisten Mustern ist die
  Übereinstimmung bit-exakt (0 LSB). Das verifiziert gleichzeitig den Port und die aus dem
  offiziellen Code abgeleitete Gather-Semantik (Footprint-Reihenfolge).
- **Messung**: `--bench N` misst je Iteration Submit-Zeit und Gesamtzeit **inklusive echtem
  GPU-Completion-Wait** (blockierendes `device.poll` auf die Submission), serialisiert
  (Einzelbild-Latenz, kein Pipelining); RSS aus /proc; optional CSV mit den Spalten
  `device,iteration,submit_ms,total_ms,rss_kb` (die `device`-Spalte unterscheidet CPU- und
  GPU-Zeilen, die sich Iterationsnummern teilen).

Port-Abweichungen vom offiziellen Sample (bewusst, dokumentiert): RCAS-Ladezugriffe klemmen am
Bildrand (Sample: rohes `texelFetch`, außerhalb undefiniert); `FSR_RCAS_DENOISE` ist wie im Sample
nicht aktiv; `FsrRcasInputF` ist leer (keine Eingabetransformation); Alpha wird nicht verarbeitet
(Ausgabe-Alpha 255, Gast-Vertrag); die CPU wertet die vier EASU-Gathers als äquivalente
12-Tap-Zugriffe mit Clamp-to-Edge aus (GPU: echte Gathers). Rust-`min`/`max` ignorieren NaN wie
SPIR-V `FMin`/`FMax` — relevant für reine Schwarz-Umgebungen in RCAS (Unit-Test vorhanden).

## 3. Tatsächlich erfolgreich geprüfte Shader-Features (Vega 56)

Nur was wirklich lief, zählt als Nachweis (Adapter im Log: „AMD Radeon RX Vega (RADV VEGA10)“,
Treiber radv/Mesa, **nicht** llvmpipe — llvmpipe ist auf dem System ebenfalls vorhanden und wird
bei der Adapterwahl ausdrücklich nicht gewählt):

- Compute-Pipelines und Dispatch auf der Vega (EASU- und RCAS-Pass, Workgroup 8×8).
- `textureGather` (EASU, drei Kanal-Gathers je Footprint) mit filtering Clamp-to-Edge-Sampler.
- `textureLoad` (RCAS) auf einer rgba32float-Textur (unfilterable float).
- Write-only Storage-Texturen: rgba32float (EASU-Zwischenstufe) und rgba8unorm (RCAS-Ausgabe),
  jeweils mit Copy-src-Readback.
- Uniform-Buffer (EASU-Konstanten als uint4-Bitmuster wie im Original, RCAS-Sharpness) und
  `bitcast`-Bittricks in WGSL.
- Readback der GPU-Ergebnisse und pixelweiser Vergleich gegen die CPU-Referenz (siehe oben).

Nicht Gegenstand (ausdrücklich): temporales FSR, Frame Generation, DLSS, Reflex, Raytracing.
FSR 1 braucht kein Raytracing; die Vega 56 ist hier nur mit den tatsächlich erfolgreich
ausgeführten Features als Nachweis geführt.

## 4. Integrationsprüfung: wo ließe sich der Pass einbauen?

Geprüft wurden die drei naheliegenden Wege:

1. **Vorhandener SDL-Renderer (Probe-Werkzeug / `s3play`)**: SDLs 2D-Renderer besitzt Fenster,
   Surface und Swapchain, bietet aber **keine benutzerdefinierten Shader/Passes** — ein FSR-Pass
   ist dort nicht einbaubar, `--renderer vulkan` allein macht ihn nicht verfügbar. Einzige
   Möglichkeit auf diesem Weg wäre eine CPU-Vorverarbeitung plus Upload (das misst der Prototyp
   als CPU-Referenz; produktiv wäre das ein CPU-Flaschenhals). Für Vergleiche wurde der
   `scale`-Modus der Probe um eine optionale Eingabe-Datei erweitert (abwärtskompatibel), damit
   SDL-Nearest/Linear-Readbacks auf **identischer Eingabe** wie FSR laufen.
2. **SDL_GPU**: unterstützt Compute-/Render-Passes mit eigenen Shadern, verlangt aber
   **vorkompilierten Shader-Bytecode** (auf Vulkan SPIR-V). Lokal ist **kein Shader-Compiler**
   installiert (geprüft: glslangValidator, glslc, dxc, spirv-cross fehlen alle); naga im
   Cargo-Cache könnte SPIR-V erzeugen, doch die Verdrahtung (Rust-Build-Schritt plus C-SDL_GPU-
   Aufruf) und vor allem die **eigene Device-/Swapchain-Kette** neben dem SDL-Renderer, der
   Präsentation und Swapchain besitzt, wären kein kleiner Eingriff. Daher nicht gewählt.
3. **wgpu offscreen** (gewählt): die Repository-eigene wgpu-Abhängigkeit (`s4/gpu`) kompiliert
   WGSL zur Laufzeit; der Prototyp läuft damit ohne neue Systemwerkzeuge auf der realen GPU,
   offscreen und ohne die Swapchain des Spiels zu berühren.

## 5. Integrationsempfehlung (falls eine produktive Option später gewünscht ist)

Eine produktive FSR-1-Option wäre erst nach einer eigenen kleinen Integrationsphase sinnvoll und
müsste dann: standardmäßig **aus** sein, einen Original-/Software-Fallback behalten (die
Fallback-Kette `opengl → vulkan → gpu → software` bleibt unangetastet), ausschließlich hinter der
Präsentationsgrenze arbeiten (keine Änderung an Spiellogik, Gastkoordinaten oder Savegames) und
den FSR-Pass als eigenen SDL_GPU- oder wgpu-Pfad mit eigener Swapchain-Anbindung umsetzen —
letzteres ist der eigentliche Aufwand, nicht der Shader. Vorher sind die offenen Punkte aus dem
Evidenzregister (u. a. fehlende native 3×-Basis für alle Motive, Maintainer-Urteil zur Bildqualität
anhand der Kontaktbögen) zu klären. Bis dahin bleibt der Commit bewusst auf Prototyp, Tests und
Doku begrenzt.

## 6. Messgrenzen (zusammen mit messgrundlage-4k.md maßgeblich)

- Die FSR-Zeiten messen den Pass offscreen inkl. GPU-Completion, **ohne** Fenster-Upload/Present;
  Upload/Present werden getrennt mit `probe bench` gemessen (CPU-seitige Aufrufzeiten um die
  SDL-Aufrufe, keine GPU-Completion — wie in der Messgrundlage festgelegt). Präzisierung zum
  Bench im Prototypen: der Eingabe-Upload (`write_texture`) wird einmal **vor** der Bench-Schleife
  submitted, der Completion-Wait von **Iteration 0** kann dessen GPU-Zeit noch enthalten —
  „ohne Upload“ gilt streng ab der zweiten Iteration (Details und Messwerte: Abschnitt 7).
- Readback-Vergleiche sind keine physischen Monitorpixel; es gibt keinen 4K-Monitor und keine
  >75-Hz-Hardware — 3840×2160 ist eine Textur-/Ausgabegröße, kein Monitor-Nachweis.
- Synthetische Eingaben werden aus der nativen Referenz per Box-Filter abgeleitet (als Simulation
  gekennzeichnet); reale Szenen stammen aus echten Läufen mit identischem Skript (Details je Lauf
  im Evidenzregister).
- Automatisierte Metriken (PSNR, Kanten-PSNR, MAE) ersetzen kein Maintainer-Urteil zur
  Bildqualität; Kontaktbögen liegen nur im lokalen Evidence-Pfad von AP 4K-05 außerhalb des Repositories,
  nicht im Repository. FSR 1 ist nicht als Ersatz für fehlende native Details und nicht als
  automatisch bessere Bildqualität darzustellen.

## 7. Review-Nachbetrachtung (Folge-Commit auf `vibe/4k-05-fsr1`)

Ein unabhängiges Review des AP-4K-05-Commits bestätigte Vendor/Lizenz, EASU/RCAS-Port,
Buffer/Readback/Timing und die begrenzten Evidenzaussagen und meldete Werkzeugbefunde. Der
Folge-Commit behebt sie; **Produktivcode `s3/`/`s4/` bleibt unverändert**, und die publizierten
Messwerte aus Abschnitt 6 und dem Evidenzregister (S4-4K-05) bleiben unverändert — je Befund
begründet:

- **RCAS-only-Binding (`gpu.rs`):** `Method::Rcas` band Binding 0 fest an die EASU-Zwischenstufe,
  die der übersprungene EASU-Pass nie schreibt — RCAS-only verarbeitete Nullen. Jetzt eine eigene
  Bindgroup auf `input_view` (rgba8unorm, nur `textureLoad`; das unfilterable-float-Layout
  akzeptiert das filterable Format). Neuer GPU-Test plus CLI-Lauf `--method rcas --device both
  --check` auf der Vega: **max_abs_diff 0** bei 320×180 und 1280×720, Ausgabe nicht schwarz
  (maximaler Kanalwert 255). Bisherige Evidenz nutzte RCAS nur in der Fsr1-Kette (dort war das
  Binding korrekt) — keine publizierten Werte betroffen.
- **Uniform-Buffer (`gpu.rs`):** `UNIFORM` allein reicht für `queue.write_buffer` (`set_sharpness`)
  nicht; beide Konstantenbuffer haben jetzt `UNIFORM | COPY_DST`. Der neue GPU-Test
  `set_sharpness_reaches_the_gpu` zeigt auf der Vega, dass die geänderte Sharpness ankommt und
  CPU/GPU weiterhin übereinstimmen. Ändert kein Rendering bestehender Läufe (Sharpness wurde bisher
  nur bei der Pipeline-Erzeugung gesetzt).
- **Muster-Grenzfälle (`patterns.rs`, `probe.c`):** `pattern_scale` schrieb bei w≤2 den blauen
  Nachbarpixel out of bounds (in `probe.c` ein Heap-Overflow, ohne ASAN still — libasan ist lokal
  nicht installiert), `pattern_pixelart` bei h≥w den Treppenpixel. Beide überspringen den Pixel
  jetzt; Rust-Port und C bleiben byte-identisch (Cross-Check bei 1×1/2×2/3×3/8×8), und alte wie
  neue Probe liefern bei 320×180→1280×720 byte-identische Readbacks. Regressionstests für 1×1,
  2×2, Quadrat und Hochformat; die publizierten Muster-Größen (≥320×180, 16:9) sind unverändert.
- **CSV (`main.rs`):** neue Spalte `device` (`device,iteration,submit_ms,total_ms,rss_kb`), weil
  CPU- und GPU-Zeilen bisher dieselbe Iterationsnummer trugen. Die lokalen Bestands-CSVs im lokalen Probe-Evidence-Verzeichnis von AP 4K-05 außerhalb des
  Repositories haben noch das alte Format (Single-Device-Läufe) — ihre Werte
  bleiben gültig, das Format ist im Werkzeug dokumentiert.
- **Aufrufregeln (`main.rs`):** `--device both` erfordert `--check` und umgekehrt; sonst
  Aufruffehler mit Exit 2 — kein stiller Erfolg ohne Ausgabedatei mehr. `method rcas` verlangt
  weiterhin `--out-w/--out-h` gleich der Eingabegröße.
- **`rawio.rs`:** Der Fehlertext nennt jetzt `--in-w/--in-h` (statt `--width/--height`); PPM-Header
  mit riesigen Dimensionen oder ohne Bilddaten werden mit geprüfter Arithmetik sauber abgelehnt
  (vorher waren Unterlauf in der Längenmeldung und u32-Überlauf in `w*h*3`/`w*h*4` möglich).
  Regressionstests für malformed Header.
- **RCAS-Summationsreihenfolge (Grenze, bewusst keine Code-Änderung):** Das Official rechnet
  `(lobe*b + lobe*d + lobe*h + lobe*f + e) * rcpL` (`ffx_fsr1.h`, Zeilen 766–768 der F-Variante),
  der Port `(lobe*(b+d+h+f) + e) * rcpL` — mathematisch gleich, aber Floating-Point-Addition ist
  nicht assoziativ: **Abweichungen zum Official-Shader in der letzten ULP sind möglich.** Die
  interne CPU↔GPU-Kreuzprüfung ist davon nicht betroffen (beide Ports nutzen dieselbe faktorisierte
  Form); ein pixelweiser Vergleich gegen das Official-Shader wurde nicht durchgeführt.
- **Bench-Iteration 0 enthält Upload-GPU-Zeit (Präzisierung, keine Nachmessung nötig):** Der
  Upload wird einmal vor der Schleife submitted; der Completion-Wait von Iteration 0 (erste
  Iteration, 0-basiert wie die CSV-Spalte `iteration`) kann ihn noch enthalten — „ohne Upload“
  gilt streng ab Iteration 1 (der zweiten Iteration). Im Spot-Check direkt sichtbar (fsr1
  720p→4K: Iteration 0 = 3,673 ms, Iteration 1 = 1,848 ms); die Mediane über 30 Iterationen sind
  davon praktisch unberührt (Spot-Check 1,616 ms gegen publiziert 1,615 ms; EASU 1,052 gegen
  1,055 ms). Es wurden keine Messwerte nachträglich schön gerechnet.
- **`edge_mask` (Grenze, bewusst keine Änderung):** Der zirkuläre Offset in `fsr1_compare.py`
  erzeugt künstliche 1-px-Randkanten; bei 4K vernachlässigbar. Nicht „korrigiert“, damit die
  publizierten Metriken nicht unklar ändern — hier als Grenze dokumentiert.
- **CRLF-PPM:** nicht Bestandteil des Vertrags (das Dump-Format schreibt `\n`); keine Erweiterung.
- **Test-Werkzeug:** `ResourceWarning: unclosed file` in `test_fsr1_compare.py` behoben
  (Kontextmanager); die Suite läuft jetzt auch mit `-W error::ResourceWarning` fehlerfrei.
