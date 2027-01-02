# Terra Renovata

**Deutsch** · [English](README.en.md)

**Die Siedler III nativ unter Linux.** Terra Renovata (lateinisch für „das erneuerte Land“) bringt *Die Siedler III
Ultimate Collection* (GOG-Ausgabe, Version 1.60) ohne Wine und Proton auf aktuellen Linux-Systemen zum Laufen und passt
das Spiel an moderne Hardware an: Breitbild, größere Grafiken, Monitore mit mehr als 60 Hz und eine bequemere
Maussteuerung. Gespielt wird das Originalspiel aus **deiner eigenen Kopie**; das Spiel selbst liegt nicht in diesem
Repository. Terra Renovata ist ein inoffizielles Projekt, siehe [Rechtliches](#rechtliches).

*Die Siedler IV* ist nicht Teil dieses Projekts.

> **Zum Bauen und Spielen brauchst du eine eigene Kopie des Spiels.** Das Programm entsteht *aus* der `S3.EXE` deiner
> Kopie und spielt *mit* deren Daten. Das Spiel gibt es zum Beispiel
> [bei GOG](https://www.gog.com/en/game/the_settlers_3_ultimate_collection). Siehe [Rechtliches](#rechtliches).

## Warum kommt „s4“ noch vor?

Terra Renovata ist aus `s4-native` hervorgegangen, einer Portierung von *Die Siedler IV*, zu der später Die Siedler III
hinzukam. Das Projekt konzentriert sich auf Die Siedler III, behält aber den Code, auf dem es aufbaut. Das Repository
hieß bis Dezember 2026 selbst `s4-native`; alte Links dorthin werden weitergeleitet.

- **Die Siedler III braucht den gemeinsamen Code.** Die Verzeichnisse `s4/host`, `s4/x86` und `s4/x87` sind nach dem
  ersten Spiel benannt, aber auch `s3play` läuft darauf. Sie lassen sich nicht einfach entfernen.
- **Die Siedler IV selbst gehört nicht zu Terra Renovata.** Der Maintainer spielt und besitzt es nicht. Das Programm dafür,
  sein Launcher und seine Build-Skripte liegen nicht mehr im Verzeichnisbaum. Wer Die Siedler IV spielen möchte, nutzt
  das ursprüngliche Projekt [rengare/s4-native](https://github.com/rengare/s4-native).

## Schnellstart

Du brauchst:

- Linux auf x86-64 mit Wayland oder X11. Zielsysteme sind Fedora Workstation und Bazzite DX; andere Distributionen
  können funktionieren.
- Rust stable, über [rustup](https://rustup.rs)
- SDL3 (Fedora: `sudo dnf install SDL3-devel`, Ubuntu/Debian: `sudo apt install libsdl3-0`)
- etwa 1 GB freien Arbeitsspeicher je parallelem Build-Auftrag (`-j`)
- deine Kopie des Spiels, installiert oder entpackt: der Ordner, in dem `S3.EXE` liegt. Dateien, die der Installer in
  einen Unterordner `app/` gelegt hat, müssen neben `S3.EXE` verschoben werden.

```sh
git clone https://github.com/Kattuul/terra-renovata && cd terra-renovata
tools/lift_s3.sh /path/to/the/s3/game
cargo build --release -j8
target/release/s3play /path/to/the/s3/game
```

Ein vollständiger Build dauert je nach `-j` etwa 5 bis 12 Minuten.
Führe nach einer Aktualisierung `tools/lift_s3.sh` erneut aus, bevor du baust. Sichere den Ordner `Save/` des Spiels, bevor
du etwas ausprobierst: Das Spiel speichert in seinen eigenen Ordner, und ohne `--slot-names` überschreibt ein Klick auf
einen Slot diesen ohne Rückfrage.

## Was Terra Renovata ergänzt

| Option von `s3play` | Wirkung |
|---|---|
| `--preset original\|1080p\|wqhd\|4k` | Auflösungsstufe: setzt Spielauflösung und Ausgabegröße zusammen. `original` ist das 4:3-Bild des Spiels; die drei anderen zeigen im Breitbild denselben Kartenausschnitt in 1920×1080, 2560×1440 oder 3840×2160 |
| `--resolution 1072x600` oder `1280x720` | Breitbild in 16:9, das mehr von der Karte zeigt, statt das Bild zu strecken. Die Menüs bleiben bei 800×600 |
| `--refresh auto\|<Hz>` | Zeichnet so oft, wie der Monitor das Bild erneuert (Vorgabe). Die Spielgeschwindigkeit ändert sich nicht; `60` ist das frühere Verhalten |
| `--output auto\|<Breite>x<Höhe>` | Ausgabegröße (Fenster/Vollbild) unabhängig von der Spielauflösung (AP 4K-03). `3840x2160` präsentiert das logische 1280×720-Bild in 4K: ohne `--hd` skaliert SDL, mit `--hd --hd-factor 3` nativ. Bei zu großer Wunschgröße Begrenzung auf den Monitor mit Meldung |
| `--slot-names` | Speicherslots im Speichermenü des Spiels benennen, mit Rückfrage vor dem Überschreiben |
| `--mouse-scroll` | Karte mit der mittleren Maustaste oder dem Mausrad bewegen |
| `--hd` | Karte in doppelter Auflösung zeigen, mit größeren Grafiken, die du aus deiner eigenen Kopie erzeugst (`tools/hd`); ohne sie werden die Originalgrafiken verdoppelt. `--hd-factor 3` (AP 4K-02) setzt nativ in 3× zusammen |
| `--hd-seasons`, `--hd-ground eigen` | Mit `--hd`: Grafiken nach Jahreszeit und ein neu gezeichneter Boden. Beide brauchen Dateien, die du selbst erzeugst |
| `--day-night` | Experimentell: Auf der Karte wird es entlang der Spieluhr Nacht |
| `--display list\|primary\|largest\|<index>\|<name>` | Monitor auswählen |
| `--filter scale2x\|hq2x` | Optionaler Pixel-Art-Filter |
| `--lang auto\|de\|en` | Sprache der Meldungen; Vorgabe ist die Sprache des Systems |

Zum Beispiel: `s3play /path/to/the/s3/game --resolution 1280x720 --slot-names --mouse-scroll`. `s3play --help` nennt alle
Optionen, [s3/README.md](s3/README.md) beschreibt die meisten davon ausführlich.

`s3/launcher/s3-launcher.sh` öffnet ein Fenster (deutsch oder englisch), in dem du diese Optionen auswählst und das Spiel startest. Es
braucht GTK 4, libadwaita und PyGObject; siehe [s3/launcher/README.md](s3/launcher/README.md).

## Status

| Bereich | Stand |
|---|---|
| Menüs, Einzelspielerkarten, Speichern und Laden, Ton, Maus und Tastatur | Funktionieren; von Hand auf Bazzite gespielt |
| Breitbild (1072×600, 1280×720) | Funktioniert auf Einzelspielerkarten. Nicht geprüft: Kampagnen, Mehrspieler, Filme |
| Größere Grafiken (`--hd`, `--hd-factor 2\|3`) | Funktionieren in der GOG-Ausgabe. Leiste und Menüs werden nur verdoppelt; Schiffe im Spiel nicht gesehen. Faktor 3 (AP 4K-02) setzt das Bild nativ in 3× zusammen; die Exportpipeline (AP 4K-04) erzeugt native 3×-Pakete aus 6×-Renderings — bislang partiell (7 Pakete + Boden, 3.320 Einträge, 181 MB; fehlende Gruppen fallen je Grafik auf das Original zurück). Gesamtabnahme AP 4K-06: `docs/abnahme-4k.md` |
| 4K-Präsentation (`--output 3840x2160`, AP 4K-03) | Wählt die Ausgabegröße ausdrücklich und unabhängig von der Spielauflösung; ohne `--hd` skaliert SDL (Letterbox), mit `--hd --hd-factor 3` nativ in 3840×2160. Auf dem Monitor begrenzte Wunschgröße mit Meldung; Ist-Zustand in der Mess-CSV. Physische 4K-Ausgabe mangels 4K-Monitor offen (nur synthetisch belegt). AP 4K-06 Smoke-Test bestätigt Begrenzung (3840×2160 → 2560×1440) und native 3×-Textur |
| Tag und Nacht (`--day-night`) | Experimentell; nur in automatisierten Läufen geprüft, nicht auf einem echten Bildschirm |
| Launcher | Mit einer Attrappe anstelle des Spiels getestet; ein Start des echten Spiels (HD) von Hand. Ein Screenreader wurde nicht ausprobiert. AP 4K-03: HD-Detailstufe und Ausgabegröße als eigene Einstellungen. Oberfläche am 01.01.2027 neu gestaltet; mit dieser Fassung das echte Spiel in WQHD (HD) von Hand gestartet und gespielt |
| Deutsch und Englisch (Launcher, Meldungen von `s3play`) | Beide Sprachen automatisiert ohne das Spiel getestet; Englisch samt den Zeilen im Speichermenü von Hand mit dem echten Spiel. Ein Screenreader wurde nicht ausprobiert |
| Zeichnen in der Rate des Monitors | Gemessen bei 75 Hz auf einem echten Monitor und bei 144 Hz nur ohne Fenster. Nicht geprüft: ein echter Monitor über 75 Hz. AP 4K-03: Refresh-Kette untersucht (`--refresh` → DirectDraw → SDL-VSync), keine 75-Hz-Grenze im Code; Raten darüber nur synthetisch per Unit-Test belegt (S4-4K-03) |
| Renderer-Auswahl und -Information (`--renderer auto|opengl|vulkan|gpu|software|list`, `S4_RENDERER_TRACE=1`) | Auswahl unter Wayland mit SDL 3.4.22 gemessen (Vega 56): `auto` und die Launcher-Kette wählen opengl, erzwungenes `vulkan` und `software` laufen. `--renderer list` zeigt die Treiber (auch headless), der Trace belegt Gerät, Formate, Farbraum, VSync sowie Resize und Monitorwechsel (unter X11 mit wmctrl geprüft, mit Vulkan, OpenGL und Software). AP 3.5 wählt das Upload-Format je Renderer aus seiner nativen Liste (bevorzugt ABGR8888, Speicherfolge R, G, B, A): Auf Vulkan entfällt die bisherige Konvertierung je Upload, Software konvertiert weiterhin mit sichtbarer Warnung (Farben per Readback-Probe auf allen vier Backends korrekt). AP 3.4 härtet den Betrieb: Laufzeitfehler werden gezählt statt als Panic zu eskalieren, bei `auto` folgt ein kontrollierter Fallback durch die endliche Kette opengl → vulkan → gpu → software (erzwungene Renderer fallen nie zurück), die Cleanup-Reihenfolge Textur → Renderer → Fenster ist unit-testbar abgesichert, VSync wird geprüft und unter Trace protokolliert, und `S4_RENDERER_VALIDATE=1` fordert die Vulkan-Validierungsschicht als Opt-in an (Details und Grenzen: `S3-RENDERER-ROBUST`). AP 3.5 ergänzte den SDL_GPU-Renderer als Wahl `gpu` (erzwungen fällt er nie still zurück; Trace protokolliert Gerät und Treiber, auf der Vega 56 belegt als RADV VEGA10, nicht llvmpipe) und zeigte in synthetischen Readback-Vergleichen gpu, opengl und vulkan in allen geprüften Skalierungsfällen byte-identisch (Details und Grenzen: `S3-RENDERER-GPU`). Ein eigentlicher Vulkan-Präsentationspfad fehlt noch. AP 3.6 liefert die Bild-/Laufzeitabnahme mit dem Probe-Werkzeug `tools/renderer-probe/` und der Abnahme-Matrix in `S3-RENDERER-ACCEPT` (`EVIDENZREGISTER.md`): opengl/vulkan/gpu in allen 22 Skalierungsfällen readback-byte-identisch, software mit dokumentierten Rundungsdifferenzen; vulkan/gpu pacen bei VSync an auf ≈13,33 ms @74,99 Hz (software-VSync nicht aktiv); Spielvergleich Baseline/Final ohne erkennbaren Logikunterschied |
| Experimentelle Render-Synchronisierung (`S3_KEEP_RENDER_ACK=1`) | Standardmäßig aus; nur für die bekannte GOG-Datei. Lokaler A/B-Vergleich ohne die beobachteten 500-ms-Spikes bei aktivierter Option während der Partie; isolierte Läufe ohne offensichtliche Regression, tatsächlicher Eingriff dort noch nicht beobachtet (S3-RENDER-ACK) |
| Originale 4:3-Modi (640×480, 800×600, 1024×768) | Funktionieren und bleiben verfügbar |
| Kampagnen-Briefings, Intro-Film, LAN | Vom ursprünglichen Projekt als funktionierend gemeldet; hier nicht erneut geprüft |

Noch nicht vorhanden: ein größerer Kartenausschnitt als 1280×720 (das Bild wird auf einen WQHD- oder 4K-Bildschirm
hochskaliert; `--hd` bringt mehr Einzelheiten in doppelter oder dreifacher Größe, nicht mehr Karte; `--output 3840x2160`
präsentiert das logische Bild in 4K, ohne den Kartenausschnitt zu ändern), Rendering auf der GPU (das Spiel zeichnet
auf der CPU), Online-Spiel und Touch-Bedienung. macOS und Windows sind keine Zielsysteme. Der Plan steht in
[ROADMAP.md](ROADMAP.md), die Belege für die Aussagen stehen in [EVIDENZREGISTER.md](EVIDENZREGISTER.md).

## So funktioniert es

Das Spiel ist ein 32-Bit-Programm für Windows. Ein Lifter (`tools/lift`) übersetzt die ausführbare Datei Befehl für Befehl
nach Rust, auf deinem Rechner und aus deinen Dateien. Eine Laufzeit (`s4/x86`, `s4/x87`) gibt diesem Code einen
32-Bit-Adressraum und exakte Ganzzahl- und Gleitkommaarithmetik. Eine Host-Schicht (`s4/host`) stellt bereit, was das Spiel von
Windows erwartet, etwa Dateien, Threads, DirectDraw, Ton und DirectPlay. Ein kleines SDL3-Frontend (`s3/play`) liefert
Fenster, Eingabe und Tonausgabe. Siehe [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Aufbau des Repositorys

| Pfad | Inhalt |
|---|---|
| `s3/play` | `s3play`, das Programm, das Die Siedler III ausführt |
| `s3/launcher` | Launcher-Fenster für `s3play` (Python, GTK 4) |
| `s3/lifted/*` | Crates, die der Lifter lokal füllt (Quellen werden von Git ignoriert) |
| `tools/lift`, `tools/lift_s3.sh` | Der Lifter von x86 nach Rust und sein Startskript für Die Siedler III |
| `tools/hd` | Erzeugt die größeren Grafiken für `s3play --hd` aus deiner Kopie |
| `s4/host`, `s4/x86`, `s4/x87` | Windows-Umgebung und Laufzeit für den übersetzten Code |
| `s4/gpu` | Zeichnen auf der GPU, für Die Siedler IV geschrieben; `s4/host` braucht es zum Bauen |
| `s4/formats-clean` | Clean-Room-Bibliothek für Dateiformate von Die Siedler IV; `s4/host` braucht sie zum Bauen |
| `s4/difftest`, `s4/x86test` | Entwicklung: Tests gegen die originalen Binärdateien und den Prozessor |

## Dokumentation

Deutsch ist die primäre Sprache dieses Repositorys, Englisch die Arbeitssprache für alle, die eine andere Sprache sprechen.
Jedes Dokument gibt es in beiden Sprachen: `NAME.md` ist deutsch, `NAME.en.md` englisch. Die Zeile unter der Überschrift
wechselt zwischen den Fassungen.

Für Die Siedler III:

- [s3/README.md](s3/README.md): Bauen, Optionen, LAN, Fehlersuche
- [s3/launcher/README.md](s3/launcher/README.md): der Launcher
- [ROADMAP.md](ROADMAP.md) und [EVIDENZREGISTER.md](EVIDENZREGISTER.md): Ziele und Belege
- [PRODUCT.md](PRODUCT.md): für wen Terra Renovata gedacht ist und was es erreichen will
- [docs/analyse/](docs/analyse/README.md): Analyse des Spiels
- [docs/designrichtlinie-grafik.md](docs/designrichtlinie-grafik.md): Regeln für neu gestaltete Grafiken
- [docs/BUILDING.md](docs/BUILDING.md): Voraussetzungen, Bauen, Problembehebung
- [docs/LEGAL.md](docs/LEGAL.md): was das Repository enthält und was nicht
- [CONTRIBUTING.md](CONTRIBUTING.md): verbindliche Regeln für Beiträge
- [AGENTS.md](AGENTS.md): Projektregeln für Menschen und Werkzeuge

Wie es im Inneren funktioniert, begonnen vom ursprünglichen Projekt: [ARCHITECTURE](docs/ARCHITECTURE.md),
[RUNNING](docs/RUNNING.md) (Schalter zur Fehlersuche), [TESTING](docs/TESTING.md), [lift.md](s4/docs/lift.md) und
[host.md](s4/docs/host.md).

## Herkunft und Dank

Der Lifter, die Laufzeit, die Host-Schicht und die erste Fassung von `s3play` stammen von
[rengare/s4-native](https://github.com/rengare/s4-native). Terra Renovata wurde von
[RouHim/s4-native](https://github.com/RouHim/s4-native) abgespalten, das selbst ein Fork von rengares Projekt ist. Dessen
Programm und Launcher für Die Siedler IV gehören nicht mehr zu diesem Repository. Ohne diese Arbeit gäbe es Terra Renovata nicht.

## Rechtliches

**Dieses Projekt besitzt keine Rechte an *Die Siedler*.** Code, Grafik, Ton, Musik und Videos des Spiels gehören ihren
Rechteinhabern (Ubisoft / Blue Byte), und *Die Siedler* ist deren Marke. Das Projekt steht in keiner Verbindung zu ihnen und
wird nicht von ihnen unterstützt. Zur Nutzung brauchst du eine eigene, legal erworbene Kopie des Spiels.

Dies ist **keine Clean-Room-Neuimplementierung**: Die originale ausführbare Datei wird analysiert und mechanisch übersetzt.
Damit kein Material des Herausgebers ins Repository gelangt, gilt:

- Ausführbare Dateien, DLLs, Spieldaten, Installer, Spielstände und Ausgaben von Decompilern werden nicht committet.
- Der übersetzte Rust-Code entsteht auf deinem Rechner aus deiner Kopie und wird nie committet.
- Ein gebautes `s3play` enthält Code, der aus dem Spiel übersetzt wurde. **Gib es nicht weiter.**

Einzelheiten stehen in [docs/LEGAL.md](docs/LEGAL.md). Die Dateien in diesem Repository stehen unter der
[MIT-Lizenz](LICENSE). Sie umfasst weder das Spiel noch das, was du aus deiner Kopie erzeugst.
