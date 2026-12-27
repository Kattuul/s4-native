# Prüfung der Implementierung (Spezifikationsseite)

**Deutsch** · [English](REVIEW.en.md)

> Übersetzung. Maßgeblich ist das englische Original.

Geprüft: Commit `a42c14e` („impl: add cipher and decompressor“), 2026-10-21.

## Verfahren
- `PROCESS-LOG.md` vorhanden: eine Sitzung, nennt die gelesenen Dateien des Repositorys und erklärt, dass nichts
  aus den verbotenen Quellen verwendet wurde. Ein `QUESTIONS.md` war nicht nötig.
- Diff des Implementierungs-Commits: nur `src/lib.rs` und `PROCESS-LOG.md` (Vektoren, Spezifikation und Tests unberührt).
- Kein `unsafe`, keine Abhängigkeiten, kein `unimplemented!` übrig.

## Verhalten
- `cargo test`: alle 7 Tests bestehen (Vektoren, lange Schlüsselströme, Aufteilung in Stücke, Selbstumkehrung, Hilfsfunktion mit Standardschlüssel, beschädigte Eingaben).
- **Differenzielles Fuzzing gegen die Referenzimplementierung** (dem Implementierer nicht zugänglich): 370.400
  Fälle für den Entpacker (zufällige Bytefolgen sowie Varianten jedes Vektors mit gekippten Bits, gekürzt, mit
  falscher Länge oder angehängtem Datenmüll) und 20.000 zufällige Schlüssel für die Chiffre. Jedes Ergebnis ist
  gleich, außer in 22 Fällen, deren Strom einen Neuaufbau mit einer Klassenbreite über 32 Bit enthält, einen
  Randfall, den die Spezifikation als nicht festgelegt aufführt (Abschnitt 2.8). Im festgelegten Verhalten wurde
  keine Lücke gefunden.

## Unabhängigkeit
- Token-Ähnlichkeit der Implementierung mit dem Referenzcode nach Umbenennen der Bezeichner: Chiffre 0,49,
  Entpacker 0,28. Der Wert der Chiffre ist hoch, weil die Spezifikation ihre Bitoperationen als Formeln angibt
  (ein so kleiner Grundbaustein ist durch seine Formeln bestimmt); der Entpacker, den die Spezifikation in Worten
  und Tabellen beschreibt, ist anders aufgebaut (Leser Bit für Bit, eingebettete Tabellen, anderer Kontrollfluss).

## Anmerkungen
- Langsamer als die Referenz (Lesen Bit für Bit); bei den vorkommenden Datenmengen unerheblich.

---

# Prüfung von Paket 2 (Commit `da1ac5d`)

- Verfahren: zweiter Eintrag in `PROCESS-LOG.md` vorhanden; nur `src/lib.rs` und das Protokoll geändert; keine Fragen gestellt.
- `cargo test`: alle Tests bestehen (cipher 5, compress 2, format 1, texts 2, archive 3).
- Differenzielles Fuzzing gegen die Referenz: 114.214 Vergleiche (Einlesen von Köpfen und Indizes aus veränderten
  Vektoren und Zufallsbytes, Eintragsnummern, Einlesen von Texttabellen, Ersatzsprachen, Einlesen von Archiven,
  Lesen von Einträgen und Pfadsuche in 2.758 veränderten Archiven, die sich noch einlesen ließen). Keine Unterschiede.

---

# Prüfung von Paket 3 (Commit `1caecc9`)

- Verfahren: Protokolleintrag vorhanden; nur `src/lib.rs` und `PROCESS-LOG.md` geändert; keine Fragen gestellt (das
  Protokoll vermerkt, dass der erste Testlauf im Palettencode einen Grenzfall beim Zugriff mit Länge null fand, der
  anhand der Vektoren behoben wurde).
- `cargo test`: alles besteht (palette 2, png 1, sound 2, dazu die früheren Testreihen).
- Differenzielles Fuzzing gegen die Referenz: insgesamt 400.202 Vergleiche über die ganze Crate; der Anteil von
  Paket 3 umfasst alle 65.536 Farben in jedem der drei Formate, Dateiendungen, zufällige Palettendateien und
  Zugriffe (auch mit Offsets unterhalb des Kopfes und riesigen Längen), 600 zufällige und 8 große Bilder für den
  PNG-Schreiber, veränderte WAV-Dateien (Varianten mit PCM und ADPCM) und veränderte Klangbanken (`.snd` und `.sil`
  getrennt). Keine Unterschiede.
- Token-Ähnlichkeit mit dem Referenzcode (Bezeichner umbenannt): palette 0,66, png 0,33, sound 0,28. Das
  Palettenmodul ist klein, und seine öffentlichen Bestandteile (Typnamen, Felder, die Formel zur Farbskalierung)
  sind durch Spezifikation und Rümpfe vorgegeben; das erklärt den höheren Wert.

---

# Prüfung von Paket 4 (Commit `2fdc359`)

- Verfahren: Protokolleintrag vorhanden; nur `src/lib.rs` und `PROCESS-LOG.md` geändert; keine Fragen gestellt. Laut
  Protokoll meldete `cargo fmt --check` Unterschiede im gesamten Projekt, und die Formatierung blieb unverändert (in Ordnung).
- `cargo test`: alles besteht (dialogs 3, landscape 3, dazu die früheren Testreihen).
- Differenzielles Fuzzing gegen die Referenz: 420.902 Vergleiche über die ganze Crate; der Anteil von Paket 4 sind
  veränderte Dialogsatz- und Landschaftsdateien (Ergebnisse des Einlesens, Positionen der Datensätze, Hardware-Seiten).
  Keine Unterschiede.
- Token-Ähnlichkeit mit dem Referenzcode (Bezeichner umbenannt): dialogs 0,43, landscape 0,52. Beide Formate sind ein
  kurzer, vollständig festgelegter Durchlauf durch eine Tabelle; die Spezifikation gibt den Ablauf Schritt für
  Schritt an, ein ähnlicher Kontrollfluss ist daher zu erwarten.

---

# Prüfung von Paket 5 (Commit `b60d84e`)

- Verfahren: Protokolleintrag vorhanden; nur `src/lib.rs` und `PROCESS-LOG.md` geändert; keine Fragen gestellt.
- `cargo test`: alles besteht (map 4, dazu die früheren Testreihen).
- Differenzielles Fuzzing gegen die Referenz: 434.702 Vergleiche über die ganze Crate; der Anteil von Paket 5 sind
  veränderte Kartendateien (Einlesen, Positionen der Blöcke, entpackte Daten oder Fehler jedes Blocks, `size`, die
  drei Datensatzlisten, Prüfsumme der Datei) und 3.000 zufällige Bytefolgen für die CRC. Keine Unterschiede.
- Token-Ähnlichkeit mit dem Referenzcode (Bezeichner umbenannt): map 0,37.

---

# Prüfung von Paket 6 (Commit `c21d2f7`)

- Verfahren: Protokolleintrag vorhanden; nur `src/lib.rs` und `PROCESS-LOG.md` geändert; keine Fragen gestellt. Die
  Sandbox des Implementierers (ein Container) hat kein `git`, deshalb erstellte die Spezifikationsseite den Commit
  `impl:` aus dessen Arbeitsverzeichnis, unverändert. Das Protokoll hält fest, dass `git` fehlte.
- `cargo test`: alles besteht (sprites 6, dazu die früheren Testreihen).
- Differenzielles Fuzzing gegen die Referenz: 446.952 Vergleiche über die ganze Crate; der Anteil von Paket 6 sind
  Bildköpfe an mehreren Positionen, ganze veränderte Sprite-Dateien (jedes Bild und jede Pixelliste, Fehler
  eingeschlossen) und 4.000 zufällige Animationstabellen. Keine Unterschiede.
- Token-Ähnlichkeit mit dem Referenzcode (Bezeichner umbenannt): sprites 0,50 (Durchsuchen und Dekodieren der
  Lauflängen sind in der Spezifikation Schritt für Schritt beschriebene Abläufe).

# Abdeckung

Die Pakete 1 bis 6 decken jedes Modul der Referenz-Crate ab, außer den Farbtabellen des Geländes (bewusst
ausgelassen: Sie sind Daten, kein Verhalten) und der kleinen Hilfsfunktion zur Suche im Spielordner.

---

# Prüfung von Paket 7 (Commit `d67f2ba`)

- Verfahren: Protokolleintrag vorhanden; nur `src/lib.rs` und `PROCESS-LOG.md` geändert; keine Fragen gestellt. Der
  Implementierer hat diesmal selbst committet.
- `cargo test`: alles besteht (terrain 4, game_files 7, dazu die früheren Testreihen).
- Differenzielles Fuzzing gegen die Referenz: 2.000.000 zufällige Kacheln für die Farbe der Übersichtskarte und alle
  65.536 Klassenpaare für `transition` stimmen mit der Referenz überein (die Vektordateien decken sie für die
  geprüften Bitmuster bereits vollständig ab); nichts weicht ab. `GameFiles` ist durch seine Tests abgedeckt, die
  Ordner anlegen.
- Token-Ähnlichkeit mit dem Referenzcode (Bezeichner umbenannt, Zahlentabellen entfernt): terrain 0,65, game_files
  0,58. Beide sind wenige Zeilen Rechnung oder Nachschlagen, die die Spezifikation als Formeln und Schritte angibt,
  und die Tabellen sind absichtlich aus der Vektordatei übernommene Daten.

# Endgültige Abdeckung

Mit Paket 7 hat jedes Modul der Referenz-Crate eine Spezifikation, Vektoren, Tests und eine unabhängige
Implementierung: Chiffre, Entpacker, Dateikopf und Index, Texttabellen, Archive, Paletten, PNG-Schreiber,
WAV-Dekoder, Klangbanken, Dialogsätze, Landschaftstexturen, Kartendateien, Sprite-Dateien und Animationstabellen,
Geländetabellen, Spielordner.
