# Launcher von Terra Renovata

**Deutsch** · [English](README.en.md)

Ein kleines Fenster, in dem du die Optionen von `s3play` auswählst und Die Siedler III startest: Original- oder HD-Grafik, 4:3 oder
Breitbild, Scrollen mit der Maus, benannte Speicherslots, Tag und Nacht (experimentell) und unter „Erweitert“ Monitor, Zeichenrate,
Renderer, Filter und Ordner. Seine Texte sind deutsch oder englisch. Er installiert, baut und verändert das Spiel nicht.

## Voraussetzungen

- `s3play`, gebaut in diesem Repository (siehe [../README.md](../README.md))
- deine Kopie des Spiels: der Ordner mit `S3.EXE`
- Python 3.10 oder neuer, PyGObject, GTK 4 und libadwaita. Gelaufen ist er mit GTK 4.24 und libadwaita 1.10 auf Bazzite; ältere
  Versionen wurden nicht ausprobiert.
- für HD-Grafik die Pakete aus `tools/hd/make_packs.py`. Ohne sie ist die Auswahl „HD“ gesperrt.
- für den neu gestalteten HD-Boden eine Kacheldatei (`ground.bin`, siehe [../README.md](../README.md)). Ohne sie wird der weiche Boden
  verwendet.

## Start

```sh
s3/launcher/s3-launcher.sh
```

Wähle beim ersten Start den Spielordner. Der Launcher sucht `s3play` in `target/release` (und in
`target/<host triple>/release`; die neuere Fassung gilt); HD-Pakete im unter „Erweitert“ gewählten Ordner, dann in `S3_HD_DIR`, dann in
`~/.local/share/s3-native/hd` und dessen Unterordnern. Gibt es mehrere Ordner mit Paketen, wechselt „Grafikpakete“ unter „Erweitert“
zwischen ihnen. „HD-Boden“ wählt dort den Boden: weich, hart oder neu gestaltet. Die Kacheln für den neu gestalteten werden aus
`~/.local/share/s3-native/hd/ground.bin` gelesen. Seine Einstellungen stehen in `~/.config/s3-native/s3-launcher.conf`, die Ausgabe des
Spiels in `~/.local/state/s3-native/s3-launcher.log`.

Unter „Erweitert“ wählt „Renderer“ den SDL-Renderer des Spiels. Die Vorgabe „Wie bisher“ übergibt keine Option, sodass bei HD die
Kette `SDL_RENDER_DRIVER=opengl,vulkan,software` unverändert gilt; eine andere Wahl geht als `--renderer` an `s3play` und hat dort
Vorrang vor der Kette. Den aktiven Renderer protokolliert `s3play` im Protokoll.

„Auflösung“ auf der Startseite bietet vier Stufen: „Original 4:3“, „1080p“, „WQHD“ und „4K (UHD)“. Eine Stufe stellt Breitbild und
Ausgabegröße zusammen ein; gespeichert werden weiter diese beiden Einstellungen. Passt keine Stufe zu einer älteren oder unter
„Erweitert“ geänderten Einstellung, ist keine ausgewählt, ein Hinweis steht darunter, und die Einstellung gilt unverändert weiter.
Ein Hinweis erscheint auch, wenn „1080p“ im Vollbild auf einem Monitor ab 2560×1440 läuft: Das Bild wird dort vergrößert, WQHD ist schärfer.

Ebenfalls unter „Erweitert“ (AP 4K-03): „Ausgabegröße“ wählt die Fenster-/Vollbildgröße unabhängig von der Spielauflösung
(Vorgabe „Wie bisher“ = `auto`; dazu 1080p, WQHD und 4K; „4K (3840 × 2160)“ geht als `--output 3840x2160` an `s3play` und präsentiert das logische
1280×720-Bild in 4K — ohne HD skaliert SDL, mit `--hd-factor 3` nativ). „HD-Faktor“ wählt, um wie viel HD das Bild
zusammensetzt (Vorgabe „2×“; „3×“ geht als `--hd-factor 3` an `s3play` und braucht Pakete mit Faktor 3, Format `S3HD0002`).
Beide Optionen werden nur bei Abweichung von der Vorgabe übergeben, damit der Startbefehl bei den Vorgaben unverändert bleibt.
Wie alle `S3_*`/`S4_*`-Variablen werden `S3_HD_FACTOR` und `S4_OUTPUT` aus der geerbten Umgebung herausgefiltert — der Launcher
gibt seine eigenen Einstellungen als Optionen durch, statt sich von Umgebungsvariablen überschreiben zu lassen.

### Sprache

Der Launcher ist deutsch, wenn das System auf Deutsch eingestellt ist oder keine Sprache nennt, sonst englisch. „Erweitert“ >
„Sprache (Language)“ legt eine Sprache fest; sie gilt sofort und auch für die Meldungen von `s3play`. „Alles auf Original
zurücksetzen“ lässt sie unverändert. Die deutschen Texte stehen im Programm, die englischen in `englisch.py`.

Ohne das Fenster: `s3/launcher/s3-starten.sh [Optionen von s3play] /path/to/the/game`. Dieses Skript, das auch der Launcher verwendet,
sucht außerdem die Rasterschrift für die Menüs in einem installierten Proton. Gibt es keine, nimmt `s3play`, was es selbst findet.

| Variable | Bedeutung |
|---|---|
| `S3_LAUNCHER_SPIEL` | Spielordner, wenn keiner gewählt ist |
| `S3_LAUNCHER_PROGRAMM` | Ein anderes `s3play` |
| `S3_LAUNCHER_STARTSKRIPT` | Ein anderes Startskript (für Tests) |
| `S3_HD_DIR` | Ein anderer Ordner mit HD-Paketen, wenn keiner gewählt ist |
| `S3_HD_BODEN` | Eine andere Datei mit Bodenkacheln |
| `S3_LANG` | `de` oder `en`, wenn im Fenster „Wie das System“ gewählt ist |
| `S4_BITMAP_FONT_DIR`, `S4_FONT` | Schriften anstelle der gefundenen |

Andere Variablen `S3_*` und `S4_*` werden nicht an das Spiel weitergegeben, weil sie der Auswahl im Fenster widersprechen könnten.

## Tests

Keiner davon braucht das Spiel; `tests/attrappe.sh` nimmt seinen Platz ein.

```sh
python3 s3/launcher/tests/test_kern.py           # Einstellungen, Befehl, Startskript, Überwachung
s3/launcher/tests/oberflaechentest.sh            # das Fenster auf einem unsichtbaren Bildschirm; braucht xvfb-run und dbus-run-session
s3/launcher/tests/bedientest.sh                  # Tastatur und barrierefreie Namen; braucht zusätzlich xdotool und AT-SPI
S3_LANG=en s3/launcher/tests/bedientest.sh       # dasselbe auf Englisch
```

## Grenzen

- Nicht geprüft: ein Screenreader, andere Distributionen und das Erkennen eines echten Absturzes des Spiels (nur nachgestellte).
- Die CI führt diese Tests nicht aus.
- Die Bilder in `bilder/` wurden für dieses Projekt gezeichnet. Sie enthalten keine Grafiken aus dem Spiel.
