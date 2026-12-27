# Product

**Deutsch** · [English](PRODUCT.en.md)

<!-- impeccable:product-schema 1 -->

Diese Datei beschreibt Terra Renovata: Die Siedler III unter Linux. Die Abschnittsnamen sind englisch, weil Werkzeuge sie in
dieser Form erwarten.

## Platform

native — Linux-Desktop (Wayland/X11) auf x86-64. Erste Zielsysteme: Fedora Workstation und Bazzite DX. Andere Distributionen
sind nicht ausgeschlossen. macOS und Windows sind derzeit keine Zielsysteme. Keine Oberfläche für Web oder Mobilgeräte.

## Stack

Rust-Workspace. `tools/lift` übersetzt die eigene `S3.EXE` des Nutzers nach Rust; `s3/play` (`s3play`) führt sie auf der
gemeinsamen Host-Schicht und Laufzeit (`s4/host`, `s4/x86`, `s4/x87`) aus, mit SDL3 für Fenster, Eingabe und Ton. Das Spiel
zeichnet auf der CPU. Der Launcher (`s3/launcher`) ist in Python mit GTK 4 und libadwaita geschrieben.

## Users

Menschen, die *Die Siedler III Ultimate Collection* (GOG, Version 1.60) besitzen und sie auf einem aktuellen Linux-Desktop
spielen möchten, wo sie über Wine oder Proton nicht gut genug läuft. Sie kennen das Original und möchten, dass es sich genauso
anfühlt, auf einem Monitor mit Breitbild, hoher Auflösung oder hoher Bildwiederholrate. Derzeit müssen sie mit einem Terminal
umgehen können, weil das Spiel auf ihrem eigenen Rechner übersetzt und gebaut wird.

## Product Purpose

Die Siedler III auf moderner Hardware spielbar halten, ohne zu verändern, was es zu Die Siedler III macht. Erfolg heißt: ein
stabiles Spiel, das einen modernen Bildschirm ohne Verzerrung füllt, flüssig reagiert und denen, die es möchten, eine moderne
Steuerung bietet.

## Positioning

Es läuft die eigene Logik des Originalspiels, übersetzt aus der Kopie des Nutzers. Es ist weder ein Remake noch eine Hülle um
Wine. Dadurch lassen sich Dinge im Spiel selbst ändern, etwa der sichtbare Teil der Karte oder das Speichermenü, während sich
der Rest wie zuvor verhält.

## Operating Context

Der Nutzer baut `s3play` einmal aus dem Spielordner (`tools/lift_s3.sh`, dann `cargo build`) und startet es über den Launcher
(`s3/launcher`) oder im Terminal mit Spielordner und Optionen. Der Spielordner kann überall liegen und muss beschreibbar sein:
Das Spiel speichert in seinen Ordner `Save/`. Einstellungen, die das Spiel in der Windows-Registry ablegt, stehen in
`~/.local/share/s3-native/registry.txt`.

## Capabilities and Constraints

- Bild: die Originalmodi 640×480, 800×600 und 1024×768; 16:9 mit 1072×600 und 1280×720 und einem größeren Kartenausschnitt.
  Die Menüs bleiben bei 800×600. Das Ergebnis wird auf Fenster oder Bildschirm skaliert.
- Grafik: wahlweise die Karte in doppelter Auflösung (`--hd`), mit größeren Grafiken, die auf dem Rechner des Nutzers
  entstehen; Leiste und Menüs werden nur verdoppelt. Grafiken nach Jahreszeit, ein neu gezeichneter Boden und, experimentell,
  Tag und Nacht.
- Zeichenrate: folgt dem Monitor; die Spielgeschwindigkeit bleibt unberührt.
- Spielstände: optionale Namen für die Speicherslots, mit Rückfrage vor dem Überschreiben. Das Format der Spielstände bleibt.
- Steuerung: optionales Bewegen der Karte mit mittlerer Maustaste und Mausrad.
- Nicht geprüft: Kampagnen, Mehrspieler und Filme im Breitbild; echte Monitore über 75 Hz.
- Launcher: wählt Optionen und Spielordner und startet `s3play`. Er baut das Spiel nicht.
- Sprache: Launcher und Meldungen von `s3play` auf Deutsch oder Englisch, nach der Sprache des Systems oder nach Wahl. Die Texte des
  Spiels selbst bleiben, wie sie sind.
- Nicht verfügbar: ein größerer Kartenausschnitt als 1280×720, Rendering auf der GPU, Online-Spiel, Touch-Bedienung.
- Einschränkungen: Nur die GOG-Ausgabe 1.60 wird unterstützt. Spielinhalte, übersetzter Code und gebaute Programme dürfen nicht
  veröffentlicht werden.

## Brand Commitments

Das Projekt heißt Terra Renovata, „das erneuerte Land“. „Die Siedler III“ bezeichnet nur das Spiel, für das es gedacht ist.
Aussehen und Charakter des Originals bleiben erhalten. Grafik, die für dieses Projekt entsteht, muss eigenständig sein;
Spielgrafiken, Logos, Texturen oder Oberflächengrafiken dürfen nicht ins Repository kopiert werden. *Die Siedler* ist eine
Marke ihrer Inhaber, und das Projekt darf nicht wie ein offizielles Produkt aussehen.

## Evidence on Hand

- [EVIDENZREGISTER.md](EVIDENZREGISTER.md) hält fest, was wie getestet wurde und wo die Grenzen liegen.
- [s3/README.md](s3/README.md) beschreibt jede Option und ihre bekannten Grenzen.
- Die Siedler IV gehört nicht zu Terra Renovata: Der Maintainer hat keine Kopie davon, und das Programm dafür wurde entfernt. Der
  gemeinsame Code unter `s4/` bleibt, weil `s3play` darauf läuft; getestet wird nur Die Siedler III.

## Product Principles

1. **Das Original ist der Maßstab.** Sein Verhalten bleibt verfügbar, und Änderungen an der Steuerung sind optional.
2. **Mehr Karte, kein gestrecktes Bild.** Breitbild zeigt mehr von der Welt; Verzerren und Beschneiden zählen nicht.
3. **Deine Kopie, dein Rechner.** Alles, was aus dem Spiel abgeleitet ist, entsteht lokal und bleibt dort.
4. **Sagen, was getestet wurde.** Geprüftes, Beobachtetes und Ungeprüftes werden auseinandergehalten.
5. **Kleine Schritte.** Jede Änderung lässt sich einzeln ausprobieren, vergleichen und rückgängig machen.

## Accessibility & Inclusion

Noch nichts wurde systematisch geprüft. Die Menüs des Spiels haben feste Schriftgrößen; die Skalierung vergrößert sie mit dem
Bild. Der Launcher für Die Siedler III soll vollständig mit Tastatur und Screenreader bedienbar sein, mit sichtbarem Fokus und
ausreichendem Kontrast. Tests bedienen ihn mit der Tastatur und lesen seine barrierefreien Namen; mit einem Screenreader wurde er
nicht ausprobiert.

## Open Decisions

- Ob die Ordner namens `s3-native` im persönlichen Ordner umbenannt werden. Sie enthalten Einstellungen und HD-Pakete, dafür
  bräuchte es also eine Migration.
