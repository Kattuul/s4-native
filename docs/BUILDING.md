# Bauen

**Deutsch** · [English](BUILDING.en.md)

Diese Seite beschreibt, wie Terra Renovata für Die Siedler III gebaut wird. Für Die Siedler IV siehe das ursprüngliche Projekt,
[rengare/s4-native](https://github.com/rengare/s4-native).

## Voraussetzungen

- Linux auf x86-64 mit einer Wayland- oder X11-Sitzung. Terra Renovata zielt zuerst auf Fedora Workstation und Bazzite DX.
- Rust stable über `rustup`.
- Arbeitsspeicher: etwa 1 GB je parallelem Auftrag (`-j`). Wähle `-j` ungefähr als freie GB geteilt durch 1,2; Bauzeiten und
  höchster Speicherbedarf stehen in [s3/README.md](../s3/README.md#bauen-und-starten). Nach Änderungen an `s4/x86` oder am Lifter
  wird alles neu gebaut.
- SDL3 (Fenster, Eingabe, Ton). Fedora: `sudo dnf install SDL3-devel`. Ubuntu/Debian: `sudo apt install libsdl3-0` genügt
  (der Build findet `libSDL3.so.0` selbst). Ohne beides lässt es sich aus dem mitgelieferten Quelltext bauen:
  `cargo build … --features sdl3-from-source` (braucht `cmake` und die üblichen Build-Abhängigkeiten von SDL).
- Deine Kopie des Spiels, siehe unten.

Wenn du in einem Container baust (Toolbx, Distrobox), braucht das fertige Programm SDL3 und eine ausreichend neue glibc dort, wo du
es *startest*.

## Die Spieldateien beschaffen

Dieses Projekt **funktioniert nicht ohne das Originalspiel** und enthält es weder, noch lädt es das Spiel herunter. Kaufe *Die
Siedler III Ultimate Collection* (unterstützt wird die GOG-Ausgabe, Version 1.60) und installiere sie oder entpacke den Installer,
zum Beispiel mit `innoextract --gog -d extracted/gog setup_*.exe`. `extracted/` wird von Git ignoriert.

Der Spielordner ist der mit `S3.EXE`. Dateien, die der Installer in einen Unterordner `app/` gelegt hat (etwa die leere
Markierungsdatei `S3MCD1.DAT`), müssen neben `S3.EXE` liegen. Der Ordner muss beschreibbar sein, weil das Spiel in seinen Ordner
`Save/` speichert; am sichersten ist es, mit einer Kopie des Spielordners zu arbeiten.

## Schritte

```sh
# 1. Den Code des Spiels übersetzen. Schreibt s3/lifted/*/src (erzeugt, wird nie committet).
tools/lift_s3.sh /path/to/the/s3/game

# 2. Das Programm bauen.
cargo build --release -j 8

# 3. Starten.
target/release/s3play /path/to/the/s3/game
```

Ohne Pfad nutzen die Schritte 1 und 3 `extracted/s3`. Wiederhole nach einer Aktualisierung des Repositorys die Schritte 1 und 2:
Viele Änderungen wirken erst, wenn das Spiel neu übersetzt wurde. Die Optionen stehen in [s3/README.md](../s3/README.md).

## Problembehebung

| Anzeichen | Ursache / Abhilfe |
|---|---|
| Build wird abgebrochen oder der Rechner friert ein | Zu viele parallele Aufträge für den Arbeitsspeicher; weniger Aufträge verwenden (je etwa 1 GB) |
| `not built: …` von `tools/install_lutris.sh` | Zuerst bauen oder `--no-build` weglassen |
| In den ersten Sekunden kein Fenster | Wayland zeigt ein Fenster erst nach seinem ersten Bild; während das Spiel startet, wird ein Platzhalterbild gezeichnet |
| `unable to find library -lSDL3` | Kein SDL3 auf dem Rechner: installieren (Fedora: `SDL3-devel`; Ubuntu/Debian: `libsdl3-0`) oder `--features sdl3-from-source` verwenden |
| Kein Ton | Das Protokoll zeigt `audio: …`: Entweder ließ sich das Wiedergabegerät nicht öffnen (SDL wählt den Systemstandard; `SDL_AUDIODRIVER=pipewire` / `pulseaudio` / `alsa` erzwingt eines), oder `S4_NO_AUDIO` ist gesetzt |
| Absturzmeldung `fell off the decoded code` / `lift gap` | Eine Funktion wurde unvollständig übersetzt; `tools/lift_s3.sh` mit dem aktuellen Lifter erneut ausführen und neu bauen |

## Lutris-Eintrag

`tools/install_lutris.sh s3 /path/to/the/s3/game` baut `s3play` und richtet einen Lutris-Eintrag darauf aus; gibt es den Eintrag
nicht, wird er angelegt. `--no-build` überspringt das Bauen.
