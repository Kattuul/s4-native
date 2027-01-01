# Launcher von Terra Renovata

**Deutsch** · [English](README.en.md)

Ein kleines Fenster, in dem du die Optionen von `s3play` auswählst und Die Siedler III startest: Originalgrafik oder modernisiert (HD),
4:3 oder Breitbild, Scrollen mit der Maus, benannte Spielstände und unter „Erweitert“ Lieblingsvolk, Monitor, Bildrate,
Grafikschnittstelle, Filter, Ordner und Experimentelles (Tag und Nacht). Seine Texte sind deutsch oder englisch. Er installiert, baut und verändert das Spiel nicht.

## Voraussetzungen

- `s3play`, gebaut in diesem Repository (siehe [../README.md](../README.md))
- deine Kopie des Spiels: der Ordner mit `S3.EXE`
- Python 3.10 oder neuer, PyGObject, GTK 4 und libadwaita. Gelaufen ist er mit GTK 4.24 und libadwaita 1.10 auf Bazzite; ältere
  Versionen wurden nicht ausprobiert.
- für HD-Grafik die Pakete aus `tools/hd/make_packs.py`. Ohne sie ist die Auswahl „Modernisiert“ gesperrt.
- für den neu gestalteten HD-Boden eine Kacheldatei (`ground.bin`, siehe [../README.md](../README.md)). Ohne sie wird der weiche Boden
  verwendet.

## Start

```sh
s3/launcher/s3-launcher.sh
```

Wähle beim ersten Start den Spielordner. Der Launcher sucht `s3play` in `target/release` (und in
`target/<host triple>/release`; die neuere Fassung gilt); HD-Pakete im unter „Erweitert“ gewählten Ordner, dann in `S3_HD_DIR`, dann in
`~/.local/share/s3-native/hd` und dessen Unterordnern. Gibt es mehrere Ordner mit Paketen, wechselt „HD-Pakete“ unter „Erweitert“
zwischen ihnen. „HD-Boden“ wählt dort den Boden: weich, hart oder neu gestaltet. Die Kacheln für den neu gestalteten werden aus
`~/.local/share/s3-native/hd/ground.bin` gelesen. Seine Einstellungen stehen in `~/.config/s3-native/s3-launcher.conf`, die Ausgabe des
Spiels in `~/.local/state/s3-native/s3-launcher.log`.

„Wie soll das Spiel aussehen?“ stellt zwischen „Original“ (unveränderte Grafik) und „Modernisiert“ (HD) um.

„Wie groß soll das Bild sein?“ bietet vier Stufen: „Klassisch“ (4:3), „Full HD“, „WQHD“ und „4K“. Eine Stufe stellt Breitbild und
Ausgabegröße zusammen ein; gespeichert werden weiter diese beiden Einstellungen. Passt keine Stufe zu einer älteren oder unter
„Erweitert“ geänderten Einstellung, ist keine ausgewählt, ein Hinweis steht darunter, und die Einstellung gilt unverändert weiter.
Die Stufe zum gewählten Monitor trägt „Passt zu deinem Monitor“. Hinweise erscheinen, wenn die Stufe größer als der Monitor ist, wenn
„Full HD“ im Vollbild auf einem Monitor ab 2560×1440 vergrößert wird und wenn die HD-Detailstufe nicht zu 4K oder zu den Paketen passt.

Unter „Erweitert“ (AP 4K-03) wählt „Ausgabegröße“ die Fenster-/Vollbildgröße unabhängig von der Spielauflösung
(Vorgabe „Automatisch“ = `auto`; dazu Full HD, WQHD und 4K; „4K (3840 × 2160)“ geht als `--output 3840x2160` an `s3play` und präsentiert
das logische 1280×720-Bild in 4K — ohne HD skaliert SDL, mit `--hd-factor 3` nativ). „HD-Detailstufe“ wählt, um wie viel HD das Bild
zusammensetzt (Vorgabe „2×“; „3×“ geht als `--hd-factor 3` an `s3play` und braucht Pakete mit Faktor 3, Format `S3HD0002`). Wählbar
ist sie nur, wenn die Pakete eine andere Stufe als die eingestellte enthalten. Beide Optionen werden nur bei Abweichung von der
Vorgabe übergeben, damit der Startbefehl bei den Vorgaben unverändert bleibt.
Wie alle `S3_*`/`S4_*`-Variablen werden `S3_HD_FACTOR` und `S4_OUTPUT` aus der geerbten Umgebung herausgefiltert — der Launcher
gibt seine eigenen Einstellungen als Optionen durch, statt sich von Umgebungsvariablen überschreiben zu lassen.

„Grafikschnittstelle“ unter „Hilfe bei Problemen“ wählt den SDL-Renderer des Spiels. Die Vorgabe „Automatisch“ übergibt keine Option,
sodass bei HD die Kette `SDL_RENDER_DRIVER=opengl,vulkan,software` unverändert gilt; eine andere Wahl geht als `--renderer` an `s3play`
und hat dort Vorrang vor der Kette. Den aktiven Renderer protokolliert `s3play` im Protokoll.

„Lieblingsvolk“ unter „Erweitert“ stellt Bilder und Farben des Launchers auf Römer, Ägypter, Asiaten oder Amazonen um, Vorgabe ist
„Alle Völker“. An `s3play` geht davon nichts.

Der Schalter mit Sonne und Mond neben „Erweitert“ stellt den Launcher hell oder dunkel. Ohne deine Wahl folgt er dem System, ebenso
wieder, sobald du auf die Ansicht des Systems zurückstellst. Das Spiel ändert sich dadurch nicht.

Unter „Erweitert“ > „Experimentell“ stehen Funktionen, die noch nicht fertig erprobt sind, derzeit „Tag und Nacht“ (`--day-night`).
Sie sind aus, bis du sie einschaltest. Eine früher eingeschaltete Einstellung gilt weiter.

„Über Terra Renovata“ am Ende von „Erweitert“ nennt die Lizenz und öffnet Lizenztext, rechtliche Hinweise und Repository im Browser.

### Sprache

Der Launcher ist deutsch, wenn das System auf Deutsch eingestellt ist oder keine Sprache nennt, sonst englisch. „Erweitert“ >
„Sprache (Language)“ legt eine Sprache fest; sie gilt sofort und auch für die Meldungen von `s3play`. „Alles
zurücksetzen“ lässt sie und die gewählten Ordner unverändert. Die deutschen Texte stehen im Programm, die englischen in `englisch.py`.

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
