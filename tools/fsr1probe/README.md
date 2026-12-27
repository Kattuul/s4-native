# fsr1probe — Offscreen-FSR-1-Prototyp (AP 4K-05)

**Deutsch** · [English](README.en.md)

Kleines Messwerkzeug für den FSR-1-Prototypen aus Arbeitspaket 4K-05. Es gehört zu den
Werkzeugen, nicht zum Produktivcode: `s3play` und die Präsentationsgrenze bleiben unverändert.
Design, Integrationsprüfung und Messgrenzen stehen in [docs/fsr1-prototype.md](../../docs/fsr1-prototype.md),
die Messwerte im Evidenzregister ([EVIDENZREGISTER.md](../../EVIDENZREGISTER.md), Eintrag S4-4K-05).

## Was es tut

- **CPU-Referenz** (`src/fsr1.rs`): getreue Portierung der 32-Bit-Variante von EASU und RCAS aus
  dem offiziellen AMD-Header `ffx_fsr1.h` (siehe unten), inklusive der Bit-Trick-Approximationen.
- **WGSL-GPU-Pass** (`src/fsr1_easu.wgsl`, `src/fsr1_rcas.wgsl`): dieselben Algorithmen als
  Compute-Shader, zur Laufzeit von naga (über wgpu) kompiliert — es wird kein externer
  Shader-Compiler gebraucht. Läuft offscreen auf der realen GPU (Referenzsystem: AMD Radeon RX
  Vega, RADV/Vulkan) mit Readback und Zeitmessung, die auf echte GPU-Completion wartet
  (blockierendes `device.poll` je Iteration).
- **Kreuzprüfung**: `--device both --check` vergleicht CPU- und GPU-Ausgabe pixelweise; auf dem
  Referenzsystem stimmen sie bis auf höchstens 1 LSB (Hardware-Rundung des rgba8unorm-Ausgangs)
  überein — das ist der Nachweis, dass Port und Gather-Semantik stimmen.
- **Synthetische Muster** (`pattern`): `scale` (identisch mit `pattern_scale` aus
  `tools/renderer-probe/probe.c`), `pixelart`, `text`, `edges`, `gradient` — deterministisch,
  Alpha 255.
- **Bench**: `--bench N` misst je Iteration Submit-Zeit und Gesamtzeit inkl. GPU-Completion,
  optional als CSV (`--csv`); RSS kommt aus /proc.
- **Tests**: `cargo test -p fsr1probe` enthält CPU-Tests (Referenz, Muster inkl. Tiny-/Hochformat-
  Grenzfälle, Raw-/PPM-IO inkl. malformed Header, CSV-/Aufrufregeln) sowie GPU-Tests (Fsr1-Kette,
  RCAS-only, Sharpness-Update), die auf einem verfügbaren Adapter wirklich laufen und sonst mit
  Hinweis übersprungen werden.

## Aufruf

```sh
fsr1probe info                                    # Adapter auflisten, Auswahl begründen (Vega statt llvmpipe)
fsr1probe pattern <art> <b> <h> <out.raw>         # art: scale pixelart text edges gradient
fsr1probe run <eingabe> <ausgabe> --in-w W --in-h H --out-w W --out-h H \
    [--method easu|rcas|fsr1] [--sharpness <stops>] [--device cpu|gpu|both] \
    [--bench N] [--csv <datei>] [--check]
```

Eingabe: rohes RGBA8 (braucht `--in-w`/`--in-h`) oder PPM (P6, das Frame-Dump-Format von
`s3play`, automatisch erkannt). Ausgabe: immer rohes RGBA8. Diagnosetexte sind englisch
(Fehlersuche, vgl. AGENTS.md). Exit-Codes: 0 ok, 1 Fehler/Check fehlgeschlagen, 2 Aufruf fehlerhaft.

Regeln: `--device both` erfordert `--check` und umgekehrt (mit `both` werden die Ausgaben im
Speicher verglichen und **keine** Ausgabedatei geschrieben — `both` ohne `--check` wäre ein
stiller Erfolg, deshalb Aufruffehler mit Exit 2). `method rcas` erhält die Bildgröße, `--out-w`/
`--out-h` müssen dann der Eingabegröße entsprechen. Die CSV hat die Spalten
`device,iteration,submit_ms,total_ms,rss_kb`; die `device`-Spalte unterscheidet CPU- und
GPU-Zeilen, die sich Iterationsnummern teilen (Bestands-CSVs vor diesem Folge-Commit haben noch
das alte Format ohne `device`-Spalte).

Die Bildvergleiche (Metriken, Kontaktbögen) macht
[tools/renderer-probe/fsr1_compare.py](../renderer-probe/fsr1_compare.py); dieses Werkzeug liefert
nur die Upscaler-Ausgaben und Zeiten.

## Quelle und Lizenz (verbindlich)

Der Algorithmus ist eine Portierung von **AMD FidelityFX Super Resolution 1**:

- Offizielles Repository: <https://github.com/GPUOpen-Effects/FidelityFX-FSR>
- Stand: Tag **v1.0.2**, Commit **a21ffb8f6c13233ba336352bdff293894c706575** (2021-11-15);
  die Shader-Version im Code ist **v1.20210629** (`ffx_fsr1.h`).
- Lizenz: **MIT**, „Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved.“
  (vollständiger Text: [vendor/license.txt](vendor/license.txt)).
- Die unveränderten Originaldateien liegen zur Nachweisführung in [vendor/](vendor/):
  `ffx_fsr1.h` (SHA-256 93c3922362ea7fc99cbcc698ca30c98de4f8c246d1fbb0b09e015ddef38ce3a5),
  `ffx_a.h` (SHA-256 f60e2722fcd13989523b9164d776ab382b3692791767f3bf8bb19967f763f3fb),
  `license.txt`. Die MIT-Bedingungen (Copyright- und Permission-Notice beilegen) sind durch
  diese Dateien und die Hinweise in den Port-Quellen erfüllt.

Port-Abweichungen vom offiziellen Sample (alle in docs/fsr1-prototype.md begründet): RCAS-Ladezugriffe
klemmen am Bildrand (das Sample nutzt rohes `texelFetch` mit undefiniertem Zugriff außerhalb),
`FSR_RCAS_DENOISE` ist wie im Sample nicht aktiv, Alpha wird nicht verarbeitet (Ausgabe-Alpha 255,
Gast-Vertrag), die EASU-Gathers werden auf der CPU als äquivalente 12-Tap-Zugriffe mit
Clamp-to-Edge ausgewertet (auf der GPU echte `textureGather`-Aufrufe wie im Sample).

## Grenzen

- Offscreen, ohne Präsentation: die Zeiten messen den FSR-Pass (Submit + GPU-Completion), nicht
  Upload/Present des Fensters — dafür existiert `tools/renderer-probe/probe bench`. Streng
  genommen enthält Bench-Iteration 0 noch die GPU-Zeit des einmaligen Uploads vor der Schleife;
  „ohne Upload“ gilt ab der zweiten Iteration (Details: [docs/fsr1-prototype.md](../../docs/fsr1-prototype.md), Abschnitt 7).
- Die CPU-Referenz ist single-threaded und misst nur sich selbst, nicht eine produktive Integration.
- Readback ist nicht mit physischen Monitorpixeln gleichzusetzen; kein 4K-Monitor, kein
  >75-Hz-Nachweis (Details: docs/messgrundlage-4k.md).
- FSR 1 rekonstruiert Kanten aus einer niedriger aufgelösten Eingabe; es ersetzt keine fehlenden
  nativen Details (z. B. native 3×-Blender-Grafik) und ist nicht automatisch „besser“ — das
  Urteil zur Bildqualität bleibt dem Maintainer vorbehalten (Kontaktbögen unter dem lokalen
  Evidence-Pfad, nicht im Repository).
