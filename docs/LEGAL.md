# Rechtliche Hinweise

**Deutsch** · [English](LEGAL.en.md)

Dies sind Arbeitsnotizen der Autoren, keine Rechtsberatung. Wer etwas weiterverbreiten möchte, sollte sich
für seine Rechtsordnung beraten lassen.

## Rechte und Zweck

Dieses Projekt besitzt keine Rechte an *Die Siedler III* oder *Die Siedler IV* und beansprucht keine. Es besteht, um die Spiele zu
bewahren. Bei Terra Renovata geht es um Die Siedler III: Der Maintainer hat *Die Siedler III Ultimate Collection* legal bei GOG.com
gekauft und möchte sie auf aktuellen Systemen weiterspielen. Eine Kopie von Die Siedler IV besitzt der Maintainer nicht. Der
gemeinsame Code unter `s4/` stammt aus dem ursprünglichen Projekt [rengare/s4-native](https://github.com/rengare/s4-native), dessen
Autor beide Spiele bei GOG.com gekauft hat. Das Programm für Die Siedler IV liegt nicht mehr im Verzeichnisbaum; frühere Fassungen
davon bleiben in der Git-Historie.

Das Projekt liefert keine Spieldateien und arbeitet nur mit einer Originalkopie der unterstützten GOG-Fassung (Die Siedler III
Ultimate Collection 1.60). Rechteinhaber, die etwas in diesem Repository beanstanden, können sich auf GitHub an den Maintainer
[Kattuul](https://github.com/Kattuul) wenden; die Beanstandung wird zügig geprüft.

## Was dieses Projekt ist

Ein Programm, das *Die Siedler III Ultimate Collection* aus **deiner eigenen Kopie des Spiels** auf einem modernen Linux-Desktop
ausführt. Dazu übersetzt es den Maschinencode des Spiels auf deinem Rechner nach Rust und stellt die Windows-Funktionen bereit, die
das Spiel erwartet. Die Werkzeuge wurden zuerst für *Die Siedler IV Gold* geschrieben, das Spiel, mit dem das ursprüngliche Projekt
begann. Es ist **keine Clean-Room-Neuimplementierung**: Die originalen ausführbaren Dateien wurden analysiert (Disassemblierung,
Ausgaben von Decompilern, Beobachtung zur Laufzeit) und werden mechanisch übersetzt. Ein Clean-Room-Projekt hätte genau das
vermeiden müssen. Die Folgen sind bewusst gezogen:

- Alles, was aus der Übersetzung gebaut wird, enthält Code, der vom Spiel abgeleitet ist. Das Repository enthält ihn
  deshalb nicht, und ein gebautes `s3play` ist wie die Dateien des Spiels selbst zu behandeln: nicht weitergeben.
- Abgesehen von einzelnen Befehlen, die in den Analysenotizen zitiert werden (siehe unten), enthält das Repository nur Code und Text, die
  für dieses Projekt geschrieben wurden: den Lifter, die Laufzeit, die Host-Schicht, das Frontend, die Tests, die Werkzeuge und diese Dokumentation.
- Die Siedler III wird ohne Funktionsliste übersetzt. Listen für Die Siedler IV (`tools/lift/functions/*.tsv`: Startadressen,
  reine Zahlen, die mit Hilfe eines Decompilers entstanden, keine Namen, kein Code) wurden entfernt; sie bleiben in der Git-Historie.
- `tools/lift_s3.sh` nennt Befehlsadressen von `S3.EXE` und einige Konstanten, damit das übersetzte Spiel Bildschirmgrößen aus dem
  Gastspeicher lesen und an bestimmten Stellen den Host aufrufen kann. Das sind Adressen und Zahlen, kein Code.
- `tools/lift/S3.EXE.patch.tsv` ändert eine Stelle von `S3.EXE`, bevor sie übersetzt wird (wo eine Baustelle „0 %
  planiert“ anzeigt). Die Datei enthält die Adresse, eine SHA-256-Prüfsumme der Originalbytes, um die richtige Stelle zu erkennen, und die 48
  Ersatzbytes, die für dieses Projekt geschrieben wurden, aber dieselben Aufrufe wie das Original in anderer Reihenfolge ausführen. Bis
  zum 24.12.2026 enthielt die Datei statt der Prüfsumme die Originalbytes; sie bleiben in der Git-Historie.
- Die Analysenotizen in `docs/analyse/ziel1-*.md` zitieren einzelne Befehle von `S3.EXE`.
- `tools/lift_all.sh`, mit dem Programm für Die Siedler IV entfernt, nannte sechs Befehlsadressen von dessen GfxEngine. Das sind
  Adressen und Zahlen, kein Code, und sie bleiben in der Git-Historie.
- Es enthält eine Bibliothek, die aus den *Dateiformaten* von Die Siedler IV abgeleitet ist, `s4/formats-clean`, geschrieben in einem
  **Clean-Room-Prozess**: Eine Seite schrieb aus der Beobachtung der Formate eine Spezifikation und Testvektoren
  (synthetische Eingabedateien und erwartete Ergebnisse; kein Code, keine Namen oder Adressen; die Geländetabellen sind aus dem Spiel
  übernommene Konstanten); ein getrennter Implementierer (ein KI-Programmieragent in einer Sandbox, die nur jenes Repository zeigte)
  schrieb den Code allein aus Spezifikation und Vektoren. Das Repository dieser Bibliothek hält den Prozess fest (`PROCESS.md`,
  `PROCESS-LOG.md`), dazu die Belege zu den Vektoren (`vectors/PROVENANCE.md`) und die Prüfung (`REVIEW.md`: Verhalten, differenzielles
  Fuzzing gegen eine Referenz, Token-Ähnlichkeit). Das verringert die rechtliche Unsicherheit, beseitigt sie aber nicht: Ein
  Clean-Room-Prozess ist ein Beleg für Unabhängigkeit, keine Garantie, und die Spezifikationsseite hatte den Code des Originals gelesen.
- Frühere Fassungen des ursprünglichen Projekts enthielten von Hand geschriebene Portierungen einzelner Engine-Funktionen, die nach der
  Disassemblierung entstanden waren. Sie wurden aus dem Verzeichnisbaum **entfernt**; sie bestehen nur noch in der Historie von dessen
  privatem Repository. Das Programm, das das Spiel ausführt (`s3/play`), verwendet keine davon.

## Was das Repository enthält und was nicht

| Im Repository | Nicht im Repository (von Git ignoriert, nur lokal) |
|---|---|
| Lifter, Laufzeit, Host, Frontend, Tests, Werkzeuge, Dokumentation, die Clean-Room-Bibliothek für Formate | Ausführbare Dateien, DLLs, Datendateien und Installer des Spiels (`extracted/`) |
| Cargo-Manifeste der erzeugten Crates | Der erzeugte Rust-Code (`s3/lifted/*/src/`: `S3.EXE` und auch der Indeo-Video-Codec `ir50_32.dll` des Spiels, übersetzt wie die ausführbare Datei) |
| `tools/hd`, das aus deiner Kopie größere Grafiken für `s3play --hd` erzeugt | Diese Grafiken (`*.s3hd`): Sie sind von denen des Spiels abgeleitet und wie dessen Dateien zu behandeln |
| `tools/hd/render_grass.py`, `render_ground.py` und `make_ground.py`, die die Kacheln für `--hd-ground eigen` erzeugen | Die gerenderten Kacheln und `ground.bin`: Ihre Farben stammen vom Boden des Spiels; sie sind wie die Pakete zu behandeln |
| | Ausgaben von Decompilern und Ghidra-Projekte (`export/`, `ghidra/`) |
| | Screenshots und Protokolle des Spiels (`logs/`) |
| Tests und der Code, der Testfälle erzeugt | Erzeugte Konformitätsfälle (`s4/x86test/src/cases.rs`) |

Screenshots von Grafiken des Spiels werden nicht committet.

## Material Dritter

- **Settlers4-Reforged** (ein Reverse-Engineering-Projekt der Community) wurde nur für Klassen- und Funktionsnamen
  herangezogen. Es hat keine Lizenz; daraus wurde kein Code kopiert.
- **`sserife.fon` von Wine** (der freie Ersatz für die Rasterschrift MS Sans Serif, LGPL 2.1+, vom Wine-Projekt)
  wird zur Laufzeit aus einer Wine-Installation auf deinem Rechner gelesen, falls es eine gibt, für den Text von Die Siedler III. Sie wird
  weder in dieses Repository noch in einen Build kopiert; ohne sie wird eine TrueType-Schrift verwendet. Die Schrift von Microsoft selbst
  wird nicht verwendet.
- **Die angepasste winmm von GOG** (`_INMM.dll` im Ordner von Die Siedler III) wird nicht verwendet: Der Host beantwortet die Aufrufe
  des Spiels selbst und spielt für dessen CD-Audio-Befehle die Dateien `Music/TrackNN.ogg` der GOG-Ausgabe.
- **ffmpeg** dient nur als Vergleichsmaßstab für Tests auf dem Rechner der Entwickler; kein Code von ffmpeg ist Teil dieses
  Projekts.
- Die vom Programm verwendeten Rust-Crates (darunter `sdl3-sys` (mit der SDL3-Bibliothek, zlib-Lizenz), `iced-x86`, `ab_glyph`,
  `symphonia`, `libc`) behalten ihre eigenen Lizenzen. Prüfe sie vor der Veröffentlichung einer Binärdatei mit
  `cargo license` oder Ähnlichem. Liberation Sans, für Text verwendet, steht unter der SIL Open Font License.
- **AMD FidelityFX Super Resolution 1 (FSR 1)** (MIT, Copyright 2021 AMD): `tools/fsr1probe/vendor/` enthält die
  byte-identischen Originaldateien `ffx_a.h` und `ffx_fsr1.h` aus [GPUOpen-Effects/FidelityFX-FSR](https://github.com/GPUOpen-Effects/FidelityFX-FSR),
  Tag `v1.0.2`, sowie `license.txt` mit dem vollständigen MIT-Lizenztext. Die CPU- und WGSL-Implementierung des Prototyps liegt in
  `tools/fsr1probe/src/`; Urheber- und Lizenzvermerke bleiben erhalten.
- Der optionale Präsentationsfilter HQ2x verwendet die Crate `hqx` 0.1.1 (LGPL-2.1-or-later,
  https://github.com/hey-jj/hqx). Sie ist eine eigenständige Rust-Abhängigkeit, kein kopierter Code des Spiels oder von ReShade;
  der Weg über Scale2x ist in diesem Repository implementiert.
- **Super-xBR** von Hyllian (MIT) vergrößert die Köpfe der Siedler in `tools/hd/superxbr.py`. Diese Datei wurde nach zwei Fassungen
  des Verfahrens unter MIT-Lizenz geschrieben und enthält deren Urhebervermerke (2015, 2016 Hyllian; 2020 Matthew Schwartz) und die Lizenz.
- **upscayl-bin** und die **Real-ESRGAN**-Modelle `realesr-animevideov3-x2` und `realesrgan-x4plus`: `tools/hd/make_packs.py`
  startet nur das von dir installierte Programm; weder dieses noch ein Modell liegt in diesem Repository. Das Programm (upscayl-ncnn)
  steht unter der AGPL-3.0, das Flatpak „Upscaler“, das es mitbringt, unter der GPL-3.0. Real-ESRGAN ist unter der BSD-3-Klausel-Lizenz
  veröffentlicht (2021, Xintao Wang). Seine Autoren nennen keine eigene Lizenz für die trainierten Modelle; laut ihrer Dokumentation
  wurden für das Training die Bildsammlungen DIV2K, Flickr2K und OST verwendet. Was daraus für vergrößerte Bilder folgt, ist hier
  nicht geklärt; ein weiterer Grund, sie für dich zu behalten.
- *Die Siedler* und verwandte Namen sind Marken ihrer Inhaber. Dieses Projekt steht in keiner Verbindung zu Ubisoft oder
  Blue Byte und wird nicht von ihnen unterstützt.

## Lizenz dieses Repositorys

MIT (siehe `LICENSE`; dort sind der ursprüngliche Autor und der Maintainer von Terra Renovata genannt). Sie gilt für die Dateien in diesem
Repository. Sie gilt nicht für das Spiel, den aus deiner Kopie erzeugten Rust-Code oder eine daraus gebaute Binärdatei: Diese
unterliegen weiterhin den Rechten der Inhaber des Spiels.
