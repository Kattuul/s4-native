# Die Siedler III

**Deutsch** · [English](README.en.md)

`s3play`, das Programm von Terra Renovata, führt die GOG-Ausgabe von *Die Siedler III* (Ultimate Collection 1.60) ohne Wine aus:
`S3.EXE` wird auf deinem Rechner von `tools/lift` nach Rust übersetzt und läuft auf der Host-Schicht
(`s4/host`), mit SDL3-Fenster, Maus, Tastatur und Ton. Du brauchst eine eigene Kopie des Spiels; nichts davon
liegt in diesem Repository.

## Bauen und Starten

```sh
tools/lift_s3.sh /path/to/the/game      # S3.EXE und ir50_32.dll -> s3/lifted/*/src (erzeugt, wird nie committet)
cargo build --release -j8
target/release/s3play /path/to/the/game
```

Der Spielordner ist der mit `S3.EXE`. Die Dateien, die der Installer in den Unterordner `app/` legt (die leeren
Markierungsdateien wie `S3MCD1.DAT`), müssen neben `S3.EXE` liegen.

Bauzeit und Speicher: Der Lifter teilt `S3.EXE` in 64 Crates auf (`s3/lifted/s3main-pNN`), die rustc parallel
kompiliert; jeder rustc-Prozess braucht etwa 1 GB. Gemessen auf 14 Kernen (vollständiger Build von Spiel und Frontend):

| `-j` | Zeit | höchster Speicherbedarf (alle rustc) |
|---|---|---|
| 14 | 5 min | 11,4 GB |
| 8 | 7,6 min | 7,4 GB |
| 4 | 12 min | 4,4 GB |

Wähle `-j` ungefähr als freien Speicher in GB geteilt durch 1,2. (Als eine einzige Crate dauerte es 45 Minuten und passte nicht in 16 GB.)

`s3play --resolution auto|keep|640x480|800x600|1024x768|1072x600|1280x720` wählt einen der drei eigenen Bildmodi des Spiels (Vorgabe `auto`:
der größte, der auf den Desktop passt). Die Einstellung `Resolution` des Spiels wird dabei für dich in die Registry geschrieben.

`--resolution 1072x600` (oder `wide`) und `--resolution 1280x720` sind Breitbild in 16:9: die Oberfläche des Modus 800x600 mit
einem größeren Kartenausschnitt. 1280x720 ist genau die Hälfte von 2560x1440; der Platz unter der Seitenleiste bleibt schwarz. Die Menüs
bleiben bei 800x600. Breitbild nimmt den Platz des Modus 1024x768 ein, deshalb bewirkt F3 nichts; F1 (640x480) und F2 (zurück zum Breitbild)
funktionieren. Der geliftete Code liest die Größen aus dem Gastspeicher (`tools/lift_s3.sh`, `s3/play/src/wide.rs`); lifte das Spiel
erneut, wenn du von einer Fassung ohne diese Größen aktualisierst.

`s3play --refresh auto|<Hz>` (oder `S3_REFRESH`; Vorgabe `auto`) legt fest, wie oft das Spiel zeichnet. Vorgabe ist die
Bildwiederholrate des Monitors, auf dem das Fenster liegt, auch nachdem es auf einen anderen verschoben wurde; 60 Hz, wenn das System
die Rate nicht nennt. `--refresh 60` entspricht dem Verhalten vor dieser Option. Flüssiger werden nur das Zeichnen und das Scrollen der
Karte: Die eigene Uhr des Spiels behält ihren festen Schritt von 64 ms, Spielgeschwindigkeit und Animationen der Siedler bleiben also gleich.
Das Scrollen am Bildrand (`ScrollMode` 1) bewegt die Karte bei der Vorgabe `ScrollSpeed` 5 so schnell wie mit 60 Hz; bei der langsamsten
Einstellung, 1, war es bei 144 Hz etwa 13 % langsamer.

`s3play --output auto|<Breite>x<Höhe>` (oder `S4_OUTPUT`; Vorgabe `auto`) legt die Ausgabegröße (Fenster/Vollbild) in Pixeln
fest, unabhängig von der Spielauflösung (AP 4K-03). Vorgabe `auto` entspricht dem bisherigen Verhalten: Das Fenster ist höchstens
so groß wie das Spielbild. `--output 3840x2160` präsentiert das logische 1280×720-Bild in 4K: ohne `--hd` skaliert SDL es mit
`--scale` (Letterbox, definierte Skalierung — keine native Detailstufe), mit `--hd --hd-factor 3` setzt das Spiel es nativ in
3840×2160 zusammen. Spielauflösung, Kartenausschnitt, Mauskoordinaten und Savegames bleiben unverändert; passt die Wunschgröße
nicht auf den Monitor, wird sie auf die sichtbare Fläche begrenzt (zweisprachige Meldung; die `info`-Zeile von `S4_PERF_CSV`
zeigt Wunsch (`wanted_output=`) und Ist-Zustand (`output=`, `window=`)). Im Vollbild wird der nächste Modus zur Wunschgröße
gewählt. Eine physische 4K-Ausgabe braucht einen 4K-Monitor; ohne ihn bleibt 3840×2160 synthetisch/offen (siehe
`EVIDENZREGISTER.md` S4-4K-03).

`s3play --preset original|1080p|wqhd|4k` (oder `S3_PRESET`) fasst beides zu einer Auflösungsstufe zusammen:

| Stufe | entspricht |
|---|---|
| `original` | `--resolution auto --output auto` (4:3, bis 1024x768) |
| `1080p` | `--resolution 1280x720 --output 1920x1080` |
| `wqhd` | `--resolution 1280x720 --output 2560x1440` |
| `4k` | `--resolution 1280x720 --output 3840x2160` |

Ein ausdrückliches `--resolution` oder `--output` (oder die Variable dazu) geht der Stufe vor. `1080p`, `wqhd` und `4k` zeigen denselben
Kartenausschnitt. Die Stufe ändert den HD-Faktor nicht: Mit `--hd` (Faktor 2) passt das Bild genau zu `wqhd`, für `1080p` wird es
verkleinert und für `4k` vergrößert; nativ in 4K braucht es `--hd-factor 3` und passende Pakete.

`s3play --renderer auto|opengl|vulkan|gpu|software` (oder `S4_RENDERER`; Vorgabe `auto`) wählt den SDL-Renderer, der das Bild zeigt (`gpu` ist der SDL_GPU-Renderer).
`auto` übergibt keinen Namen an SDL, sodass `SDL_RENDER_DRIVER` und danach SDLs eigene Reihenfolge wie bisher entscheiden; das
Programm protokolliert den tatsächlich aktiven Renderer. Die Präzedenz ist `--renderer` > `S4_RENDERER` > `SDL_RENDER_DRIVER` >
SDL-Vorgabe. Ein erzwungener Renderer, den SDL nicht erzeugen kann, endet mit einer Meldung und Exit-Code 1, statt still auf ein
anderes Backend auszuweichen. `s3play --renderer list` (auch `S4_RENDERER=list`) zeigt die verfügbaren SDL-Render-Treiber und
beendet sich, bevor Fenster oder Spielordner eingerichtet werden. Mit `S4_RENDERER_TRACE=1` protokolliert das Programm beim Start
und bei Fenster-/Display-Ereignissen den Zustand des aktiven Renderers (Debug-Ausgabe, englisch): Output-Größe, logische
Präsentation, VSync, native Texturformate, Output-Farbraum und bei Vulkan Gerät, Queue-Familien, Swapchain-Image-Count und
Surface. Führt ein Renderer das Bildformat der Gast-Bilder (byte-weises RGBA, als XBGR8888-Textur) nicht nativ, meldet das
Programm das beim Start zweisprachig; SDL ersetzt das Format dann still durch ein Ersatzformat und konvertiert bei jedem Upload
(die Farben bleiben dabei korrekt, es kostet aber Rechenzeit je Bild). Zur Präsentationsgrenze, zum Format-Vertrag und zu den
Grenzen der Geräteauswahl in SDL siehe `docs/ARCHITECTURE.md`, Abschnitt „Die Präsentationsgrenze“.

`s3play --lang auto|de|en` (oder `S3_LANG`; Vorgabe `auto`) wählt die Sprache der Meldungen, von `--help` und der Zeilen, die
`--slot-names` im Speichermenü ergänzt. `auto` nimmt Deutsch, wenn das System auf Deutsch eingestellt ist oder keine Sprache nennt, sonst
Englisch. Die Texte des Spiels selbst ändern sich nicht. Ausgaben zur Fehlersuche und `--display list` sind immer englisch.

Mit `s3play --slot-names` (oder `S3_SLOT_NAMES=1`; standardmäßig aus) kannst du die Speicherslots im Speichermenü des Spiels benennen:
Slot anklicken, Namen tippen, Enter drücken; Escape bricht ab. Ein belegter Slot fragt nach, bevor er überschrieben wird. Die Namen
erscheinen auch in der Ladeliste. Die Slots stehen etwas weiter auseinander als im Original. Die Namen liegen in
`Save/slotnames.txt` im Spielordner; die Spielstände selbst werden nicht verändert. Nur Einzelspieler, und nur mit
der S3.EXE der GOG-Ausgabe. Wenn du von einer Fassung ohne diese Option oder mit dem Abstand des Originals aktualisierst, führe
`tools/lift_s3.sh` noch einmal aus und baue neu.

`s3play --mouse-scroll` (oder `S3_MOUSE_SCROLL=1`; standardmäßig aus) bewegt die Karte mit der Maus: mittlere Taste halten und
ziehen oder das Rad drehen (hoch und runter; mit Umschalt oder einem kippbaren Rad seitwärts). Das Spiel selbst kennt beides nicht. Ein
Zug mit der mittleren Taste kommt dort als sein eigenes Ziehen mit der rechten Taste an, aber nie als Rechtsklick: Nach einem sehr kurzen
Zug bleibt die Taste für das Spiel gedrückt, bis dessen Uhr über die Grenze für einen Klick hinaus ist (etwa 0,3 s), und Klicks in diesem
Moment folgen danach. Ein mittlerer Klick ohne Bewegung bewirkt nichts. Das Rad sendet Pfeiltasten (`KEYS_PER_NOTCH` in
`s3/play/src/mousescroll.rs`), dafür gilt also die Scrollgeschwindigkeit des Spiels. Mit dem Registry-Wert `ScrollMode` 1 zieht die rechte
Taste die Karte nicht, und die mittlere Taste bleibt unverändert. Braucht die S3.EXE der GOG-Ausgabe.

`s3play --day-night` (oder `S3_DAY_NIGHT=1`; standardmäßig aus, experimentell) lässt es auf der Karte entlang der Spieluhr Nacht werden:
ein fester Tag von 30000 Uhr-Einheiten (etwa 8 Minuten beim gemessenen Median von 64 ms je +4-Schritt mit dem Dummy-Treiber), am hellsten
bei Uhr 0. Um Mitternacht behält die Karte 31 % ihres Rots, 39 % ihres Grüns und 63 % ihres Blaus, ist also dunkel und bläulich.
Leiste, Minikarte, Texte und alles andere, was das Spiel über die Karte zeichnet, bleiben hell (`s3/play/src/daynight.rs`,
`hd::Scene::colour`). Funktioniert mit `--hd` und mit den Filtern. Gefärbt wird nur das fertige Bild; das Modul schreibt weder
Spielzustand noch Spielstände. In der Pause steht die Uhr des Spiels und damit auch die Tageszeit. In den gemessenen Ladefällen begann
die Uhr wieder bei 0, nach dem Laden ist es also wieder Tag (S3-CLOCK; eine eigene Zeitdatei wird nicht geführt). Menüs, Briefings und
Ladebildschirme ohne Karte bleiben, wie das Spiel sie gezeichnet hat. `S3_DAY_NIGHT_AT=<Uhr>` hält die Tageszeit zum Ansehen fest
(15000 ist Mitternacht). Braucht die S3.EXE der GOG-Ausgabe.

`s3play --hd` (oder `S3_HD=1`; standardmäßig aus) zeigt die Karte in doppelter Auflösung: Gebäude, Siedler, Landschaftsobjekte
und Schatten werden aus größeren Grafiken gezeichnet, die du vorher aus deiner eigenen Kopie erzeugst, und der Boden wird geglättet.
Texte werden anstelle der Buchstaben des Spiels mit doppelt so großen gezeichnet (`s4/host/src/sharptext.rs`; `--hd-text doubled`
oder `S3_HD_TEXT=doubled` schaltet das ab). In der Leiste links halten sie Abstand zu deren Rahmen und zur Vorschau eines
Gebäudes, die etwas kleiner wird, wo kein Platz ist (`s3/play/src/room.rs`); Leiste und Menüs werden nur vergrößert.
Das Spiel selbst zeichnet und rechnet wie zuvor; das Fenster setzt das größere Bild zusammen (`s3/play/src/hd.rs`).
Rollen oder die Menütaste wechselt während des Spiels zwischen den originalen und den großen Grafiken, mit Umschalt zwischen glattem
und hartem Boden (und deinem eigenen, siehe unten); `--hd-ground soft|hard|eigen` (oder `S3_HD_GROUND`) legt den Boden beim Start fest. Nicht
kombinierbar mit `--filter` oder `--scale integer`. Braucht die S3.EXE der GOG-Ausgabe; wenn du von einer Fassung ohne diese Option
oder ohne die großen Texte aktualisierst, führe `tools/lift_s3.sh` noch einmal aus und baue neu.

Mit `--hd-factor 3` (oder `S3_HD_FACTOR=3`; Vorgabe `2`) setzt das Fenster das Bild in dreifacher statt doppelter Größe
zusammen — für 4K bei einem Kartenausschnitt von 1280×720 (AP 4K-02). Dazu braucht es Pakete, die ihren Faktor erklären
(Format `S3HD0002` mit Faktor im Kopf; `S3HD0001` bedeutet weiterhin 2 und funktioniert unverändert). Ein Paket, dessen
Faktor nicht zum eingestellten passt, wird nicht benutzt — ein 2×-Paket wird niemals still als natives 3× gelesen —,
und stattdessen gilt die Grafik des Spiels, um den Faktor vergrößert; das Terminal meldet das je Paket einmal. Die
Fallback-Kette je Grafik ist: Paket der Jahreszeit mit passendem Faktor, Paket ohne Jahreszeit mit passendem Faktor,
dann die Grafik des Spiels vergrößert (`s3/play/src/hdpack.rs`). Boden, Texte, Mauskoordinaten und Packloading folgen
dem Faktor ebenfalls. Ein partielles Paket (nur einige Motive) lässt die übrigen Grafiken je einzeln auf die Kette
zurückfallen, nicht alle gemeinsam. 3×-Pakete erzeugt `tools/hd/make_packs.py --factor 3` (hochgerechnet) und
`tools/hd/blender_pack.py --factor 3` (eigene Renderings, siehe `docs/blender-export.md`); lokal liegen erste
native 3×-Motivpakete (AP 4K-04). Der Launcher bietet die Faktorwahl noch nicht an und filtert `S3_HD_FACTOR` heraus;
3× startest du bisher über die Befehlszeile.

Die großen Grafiken entstehen einmalig auf deinem Rechner:

```sh
flatpak install flathub io.gitlab.theevilskeleton.Upscaler     # bringt upscayl-bin und die Modelle mit; läuft ohne Netzzugriff
tools/hd/make_packs.py /path/to/the/game                       # braucht python3 mit Pillow und eine Grafikkarte mit Vulkan
```

Das schreibt 26 Dateien, 1,9 GB, nach `~/.local/share/s3-native/hd` (`--out`; das Spiel sucht dort oder in `S3_HD_DIR`) und dauerte
mit einer Radeon RX Vega und 16 Threads etwa 1,5 Stunden. Während es läuft, braucht es bis zu 0,5 GB mehr. Es lässt sich anhalten und
wieder starten. `--files 10,11,12,13` erzeugt nur die genannten: 10 bis 13 sind die Römer, 20 bis 23 die Ägypter, 30 bis 33 die
Asiaten, 40 bis 43 die Amazonen (die jeweils letzte der vier enthält die Gebäude). Ohne Pakete, oder wo eines fehlt, werden die
Grafiken des Spiels vergrößert, und das Terminal meldet das. Die Pakete sind die Grafiken des Spiels in anderer Form: Gib sie
nicht weiter.

`--factor 3` schreibt stattdessen 3×-Pakete im Format `S3HD0002` (Faktor im Kopf); `--factor 2` ist die Vorgabe und bleibt
bitkompatibel. Da das Spiel je Datei nur ein Paket liest und den Faktor darin prüft, brauchen 2×- und 3×-Pakete getrennte
`--out`-Ordner; ein vorhandenes Paket anderen Faktors wird mit Meldung abgelehnt. Für eigene, außerhalb gerenderte Grafiken
(z. B. Blender) übernimmt `tools/hd/blender_pack.py` sie in ein Paket — Ablauf, Plan-Schema, Fallback-Regeln und die
Pflicht, die Herkunft je Motiv auszuweisen (nativ gerendert / KI-hochgerechnet / resampled), steht in
`docs/blender-export.md`.

Mit `--hd-seasons` (oder `S3_HD_SEASONS=1`; standardmäßig aus) können die Grafiken den Jahreszeiten folgen: Die Pakete der
aktuellen Jahreszeit werden zuerst aus den Unterordnern `spring`, `summer`, `autumn`, `winter` des Paketordners genommen
(`tools/hd/make_packs.py ... --season winter` schreibt dorthin), dann die Pakete ohne Jahreszeit, dann die eigenen
Grafiken des Spiels, vergrößert; es gelten nur Pakete, deren Faktor zu `--hd-factor` passt; das Terminal meldet, was gilt. Die Jahreszeit wird aus der Uhr des Spiels abgeleitet
(`s3/play/src/season.rs`): Ein Jahr hat standardmäßig 16000 Uhr-Einheiten (`S3_HD_SEASON_YEAR` ändert das), ein Viertel davon
je Jahreszeit. `S3_HD_SEASON=winter` legt stattdessen eine Jahreszeit fest, was zum Ausprobieren nützlich ist. Das ist nur Grafik:
Das Spiel rechnet wie zuvor, und der Spielstand wird nicht angetastet. Bekannte Grenze: In den G0-Ladefällen wurde die Uhr nicht
wiederhergestellt und begann bei 0, die abgeleitete Jahreszeit war also Frühling, bis die Uhr weiterlief; der Median mit dem Dummy-Treiber
lag bei 64 ms je +4-Schritt, aber die Geschwindigkeitseinstellung des Spiels und echte Hardware sind nicht vermessen, die reale Dauer einer
Jahreszeit ist also nicht festgelegt. Welche Motive ein Jahreszeitenpaket enthalten soll, ist noch offen (ROADMAP, Ziel 6).

Mit passenden Kacheln zeichnet `--hd-ground eigen` den Boden neu, statt ihn zu glätten: Gras, Sand, Erde, Fels, Schnee, Schlamm,
Wüste, Sumpf, Lava, Wege und bewegtes Wasser, mit weichen Rändern, aus den Ecken, die das Spiel selbst berechnet
(`s3/play/src/boden.rs`). Die Kacheln werden mit Blender allein aus Rauschen gerendert und erhalten dann die mittleren Farben des Bodens
im Spiel (etwa 3 MB; braucht python3 mit Pillow):

```sh
raw=$(mktemp -d)
blender --background --factory-startup --python tools/hd/render_grass.py -- "$raw"
for kind in sand erde fels schnee schlamm wueste sumpf lava weg wasser; do
  blender --background --factory-startup --python tools/hd/render_ground.py -- $kind "$raw"
done
tools/hd/make_ground.py /path/to/the/game "$raw"                # schreibt ~/.local/share/s3-native/hd/ground.bin (--out)
S3_HD_BODEN=~/.local/share/s3-native/hd/ground.bin s3play --hd --hd-ground eigen
```

Ohne `S3_HD_BODEN`, oder wenn die Datei nicht passt, meldet das Terminal das, und der Boden wird wie zuvor geglättet. Die Wellenbilder
des Spiels entfallen auf diesem Boden (`S3_HD_WELLEN=1` behält sie). Die Kacheln tragen Farben des Spiels: Gib auch sie
nicht weiter.

Einstellungen (das Spiel legt sie in der Windows-Registry ab) stehen in `~/.local/share/s3-native/registry.txt`; der erste
Start füllt sie aus der eigenen `regs.cmd` des Spiels.

## Was funktioniert

Menüs, Maus und Tastatur, 16-Bit-Bildschirm über DirectDraw, DirectSound (vom Host gemischt), die CD-Musik (die GOG-Dateien
`Music/TrackNN.ogg` beantworten die MCI-Befehle „cdaudio“ des Spiels; der nächste Titel beginnt, wenn einer endet), Filme
(AVI mit Indeo-5-Video, dekodiert von der eigenen `ir50_32.dll` des Spiels, ebenfalls geliftet), die Sprachausgabe der Briefings,
LAN-Spiele (siehe unten). Das Scrollen am Bildrand ist eine eigene Option des Spiels: Es ist aus, solange der Registry-Wert `ScrollMode`
0 ist (`~/.local/share/s3-native/registry.txt`); 1 schaltet es ein.

## LAN

Das Spiel spielt über DirectPlay; der Host implementiert IDirectPlay4A selbst (`s4/host/src/dplay.rs`) im lokalen
Netz. Sitzungen werden über einen Broadcast auf UDP-Port 47624 gefunden (er geht auch an die Broadcast-Adresse jeder Schnittstelle und,
wenn das Feld „Host IP Address“ im LAN-Bildschirm ausgefüllt ist, direkt an diese Adresse); die Spieler einer Sitzung
verbinden sich per TCP mit dem Host, der die Nachrichten weiterleitet. Beide Rechner müssen einander über UDP 47624 und den
TCP-Port des Hosts erreichen (beliebig, beim Start gewählt). Erstelle ein Spiel mit „New Game“, tritt vom anderen Rechner mit
„Search for games“ bei, wähle es aus, „Join Game“; der Gast drückt den roten Knopf neben seinem Namen (grün = bereit), dann
drückt der Host OK. Zwei Instanzen auf einem Rechner finden einander ebenfalls (Loopback). `S4_DP_TRACE=1` protokolliert die Sitzung.

## Schalter zur Fehlersuche

`S4_HOST_TRACE=1` (jeder Host-Aufruf), `S4_SEH_TRACE=1` (C++-Ausnahmen), `S4_DD_TRACE=1` (Surfaces), `S4_REG_TRACE=1`
(Registry), `S4_MCI_TRACE=1` (MCI-Befehle und Filme), `S4_MISSING=1` (Importe, die nichts implementiert), `S4_CD_SECONDS=n` (jeder Musiktitel endet nach n Sekunden), `S4_PEEK=hexaddr@secs` (ein Dword des Gasts ausgeben), `S4_FONT_TRACE=1`, `S4_DP_TRACE=1`,
`S4_FRAME_DUMP=<file.ppm> S4_FRAME_AT=<seconds>` (Bildschirm speichern), `S4_AUDIO_DUMP=<file>` (rohes S16 stereo mit 44,1 kHz).
`S4_PERF_CSV=<datei>` (AP 4K-01) schreibt eine Mess-CSV echter Läufe: Ausgabezustand (Auflösung, Monitor-Hz, VSync), je gezeichnetem
Frame die Phasen Zusammensetzung/Textur-Upload/Render/Präsentation/Gesamtzeit, CPU-Deltas (Prozess und Prozess ohne Fenster-Thread, also die Gast-Threads) und
Speicherbedarf sowie die Ladezeiten der Grafikpakete; Auswertung mit `tools/renderer-probe/analyze_game.py`, Details in
`docs/messgrundlage-4k.md`. Ohne die Variable bleibt alles unverändert.
Mit `--hd`: `S3_HD_CHECK=1` (nutzt keine Pakete und vergleicht jedes Bild mit dem vergrößerten Original), `S3_HD_TRACE=1` (Zeiten
des Zusammensetzens, Grafiken ohne große Fassung), `S3_HD_DUMP=1` (`S4_FRAME_SEQ` speichert auch das Bild in der Größe des Faktors,
mit großen und mit vergrößerten Texten), `S3_HD_WELLEN=1` (die Wellen des Spiels auch auf dem eigenen Boden).
`LIFT_TRACE_CALLS=1` beim Liften lässt jede Funktion ihren Eintritt ausgeben (langsam; um zu finden, wo ein Codec scheitert).
