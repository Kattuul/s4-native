# Spezifikation

**Deutsch** · [English](SPEC.en.md)

> Übersetzung. Maßgeblich ist das englische Original, weil nach ihm implementiert wurde.

Zwei Grundbausteine auf Byteebene, die die Datendateien eines älteren Spiels verwenden. Dieses Dokument beschreibt
**beobachtbares Verhalten**: was hineingeht und was herauskommt. Wo der Text mehrdeutig oder unvollständig ist, gelten
die Vektoren in `vectors/` (sie entstanden durch Ausführen der Referenzimplementierung); wo beide schweigen, ist das
Verhalten **nicht festgelegt**, und die Tests decken es nicht ab.

Vereinbarungen: Zahlen sind vorzeichenlos mit 32 Bit, sofern nichts anderes angegeben ist; `>>` ist eine logische
Verschiebung nach rechts, `<<` eine nach links (hinausgeschobene Bits gehen verloren), `^` XOR, `|` OR, `&` AND, alles
auf 32-Bit-Werten; hexadezimal wird `0x…` geschrieben. „Bit 0“ ist das niederwertigste Bit.

---

## 1. Schlüsselstrom-Chiffre

Eine byteweise arbeitende Stromchiffre. Verschlüsseln und Entschlüsseln sind dieselbe Operation: Die Daten werden mit
einem Schlüsselstrom XOR-verknüpft, der nur vom Schlüssel abhängt.

### 1.1 Schnittstelle

- `KeystreamCipher::new(key)`: beliebige Bytefolge, auch die leere.
- `apply(data)`: verknüpft `data` an Ort und Stelle per XOR mit den nächsten `data.len()` Bytes des Schlüsselstroms.
  Der Generator behält seinen Zustand zwischen Aufrufen; `apply` auf aufeinanderfolgende Abschnitte ergibt also
  dasselbe wie ein Aufruf auf das Ganze.
- `DEFAULT_KEY` sind die 20 ASCII-Bytes `01234567890123456789`; `apply_default(data)` verwendet damit eine frische
  Chiffre.

### 1.2 Zustand und Schlüsselaufbereitung

Der Zustand besteht aus drei 32-Bit-Registern **A**, **B**, **C**.

1. *Aufgefüllter Schlüssel.* Ist `key` leer, so ist der aufgefüllte Schlüssel die 12 ASCII-Bytes `Default Seed`. Ist
   er sonst kürzer als 12 Bytes, wird er durch zyklische Wiederholung auf 12 Bytes verlängert (`key[0], key[1], …`
   nach seinem letzten Byte). Ein Schlüssel ab 12 Bytes wird unverändert verwendet; nur seine ersten 12 Bytes zählen.
2. *Register.* Register A entsteht aus den Bytes 0..=3 des aufgefüllten Schlüssels, B aus den Bytes 4..=7, C aus den
   Bytes 8..=11. Für jedes Register beginnt man mit `r = 0` und rechnet für jedes seiner vier Bytes der Reihe nach:
   `r = (r << 8) | s(byte)`, wobei `s(byte)` das **vorzeichenrichtig auf 32 Bit erweiterte** Byte ist (ein Byte
   `0x00..=0x7f` bleibt, wie es ist; ein Byte `0x80..=0xff` wird zu `0xFFFFFF80..=0xFFFFFFFF`). Weil die Erweiterung
   per OR eingeht, setzt ein Byte mit gesetztem höchsten Bit alle darüberliegenden Bits in `r`.
3. *Standardwerte.* Ein Register, das nach Schritt 2 den Wert 0 hat, wird durch seinen Standardwert ersetzt:
   A = `0x13579BDF`, B = `0x2468ACE0`, C = `0xFDB97531`.

### 1.3 Ein Byte des Schlüsselstroms erzeugen

`ob` und `oc` seien einzelne Bits; zu Beginn jedes Bytes setzt man `ob = B & 1` und `oc = C & 1` (die aktuellen
niedrigsten Bits). Dann wiederholt man den folgenden Schritt **achtmal**; nach jedem Schritt wird das Bit `ob ^ oc` an
das entstehende Byte angehängt, höchstwertiges Bit zuerst (der erste Schritt ergibt Bit 7, der letzte Bit 0).

Ein Schritt:

- Wenn `A & 1 == 0`:
  - `A = A >> 1`.
  - Schritt C: wenn `C & 1 == 0`, dann `C = (C >> 1) & 0x0FFFFFFF` und `oc = 0`;
    sonst `C = ((C ^ 0x10000002) >> 1) | 0xF0000000` und `oc = 1`.
- Sonst (`A & 1 == 1`):
  - `A = ((A ^ 0x80000062) >> 1) | 0x80000000`.
  - Schritt B: wenn `B & 1 == 0`, dann `B = (B >> 1) & 0x3FFFFFFF` und `ob = 0`;
    sonst `B = ((B ^ 0x40000020) >> 1) | 0xC0000000` und `ob = 1`.

(Innerhalb desselben Bytes behält `ob` seinen Wert, wenn B nicht weitergeschaltet wird, und `oc`, wenn C nicht
weitergeschaltet wird; beide werden zu Beginn des nächsten Bytes wie oben beschrieben neu gesetzt.)

### 1.4 Vektoren

`vectors/cipher.tsv`: Schlüssel, Eingabe, Ausgabe in Hex; viele Schlüssel (leer, kurz, genau 12 Bytes, länger als 12,
Bytes mit gesetztem höchsten Bit, Schlüssel, die ein Register mit dem Wert null ergeben) und die Ausgabe für eine
Eingabe aus lauter Nullen, also der Schlüsselstrom selbst. `vectors/data/long-*.keystream`: 70.000 Bytes
Schlüsselstrom.

---

## 2. Entpacker (adaptives Huffman + LZ77)

Entpackt einen Bitstrom in eine Bytefolge, deren Länge der Aufrufer bereits kennt.

### 2.1 Schnittstelle

`decompress(src, expected_len) -> Result<Vec<u8>, DecompressError>`, wobei der Fehler `Truncated` (die Eingabe endete,
während ein Code gelesen wurde) oder `Corrupt` (siehe 2.7) ist. Bei Erfolg hat das Ergebnis genau `expected_len` Bytes.

### 2.2 Bits

Die Eingabe wird **höchstwertiges Bit zuerst** gelesen: Das erste gelesene Bit ist Bit 7 von `src[0]`, das achte Bit 0
von `src[0]`, dann Bit 7 von `src[1]` und so weiter. `read(n)` liefert die nächsten `n` Bits als Zahl (das zuerst
gelesene Bit ist das höchstwertige); `read(0)` ist 0 und verbraucht nichts. Sind weniger als `n` Bits übrig, schlägt
`read(n)` fehl und das Entpacken endet mit `Truncated`. Ein Byte gilt als *geholt*, sobald eines seiner Bits gelesen
wurde.

`unary()` zählt, wie viele 0-Bits vor dem nächsten 1-Bit stehen, und verbraucht auch dieses 1-Bit. Endet die Eingabe,
bevor ein 1-Bit gefunden wird, so wird der bisherige Zählerstand geliefert und nichts schlägt fehl.

### 2.3 Tabellen (Zustand des Dekoders)

Sie alle behalten ihre Werte für den ganzen Aufruf, auch über die „Ströme“ aus 2.6 hinweg:

- `classes`: 16 Paare `(extra, first)`, anfangs:
  `(2,0) (3,4) (3,12) (4,20) (4,36) (4,52) (4,68) (4,84) (4,100) (4,116) (4,132) (4,148) (4,164) (5,180) (5,212) (5,244)`.
- `symbols`: eine Liste von 274 Symbolnummern (`0..=0x111`), anfangs in dieser Reihenfolge:
  `0x100, 0x101, …, 0x10F` (16 Werte), dann `0, 32, 48, 255`, dann jeder Wert von `1` bis `254` aufsteigend
  **außer 32 und 48** (252 Werte), dann `0x110`, dann `0x111`.
- `freq`: 274 vorzeichenbehaftete 16-Bit-Zähler (einer je Symbolnummer), anfangs 0. Erhöhungen laufen um.
- `window`: 65.536 Bytes, anfangs alle 0, als Ring verwendet: Position `p` liegt bei `p mod 65536`; dazu ein Zähler
  `w` für die Gesamtzahl der bisher ausgegebenen Bytes (er beginnt bei 0 und zählt die gesamte Ausgabe des Aufrufs).

### 2.4 Ein Symbol dekodieren

1. `c = read(4)`, `(extra, first) = classes[c]`, `i = first + read(extra)`.
2. Wenn `i >= 274`, ist das Ergebnis `Corrupt`. Sonst ist `s = symbols[i]`, und `freq[s]` wird erhöht.
3. Je nach `s`:

**Literal, `s <= 0xFF`.** Hat die Ausgabe bereits `expected_len` Bytes, ist das Ergebnis `Corrupt`. Sonst wird das Byte
`s` an die Ausgabe angehängt und im Fenster bei `w mod 65536` abgelegt, und `w` wächst um eins.

**Wiederholung, `0x100 <= s <= 0x10F`.** Es sei `code = s - 0x100`.
- *Länge:* wenn `code < 8`, dann `length = 4 + code`. Sonst gilt diese mit `code - 8` indizierte Tabelle, Einträge
  `(extra, base)`: `(1,8) (2,10) (3,14) (4,22) (5,38) (6,70) (7,134) (8,262)`, und
  `length = 4 + base + read(extra)`.
- *Abstand:* `k = read(3)`, mit der durch `k` indizierten Tabelle `(extra, base)`:
  `(0,0) (0,1) (1,2) (2,4) (3,8) (4,16) (5,32) (6,64)`; dann `high = read(8)`,
  `low = read(extra + 1)` und `distance = ((high << (extra + 1)) | low) + base * 512`.
- Alle diese Felder werden zuerst gelesen (fehlende Eingabe ergibt also `Truncated`). Ist danach die Länge der Ausgabe
  plus `length` größer als `expected_len`, ist das Ergebnis `Corrupt`.
- Sonst werden `length` Bytes **einzeln nacheinander** kopiert: Jedes Byte ist `window[(w - distance) mod 65536]` (eine
  Kopie kann also Bytes lesen, die sie gerade geschrieben hat); es wird an die Ausgabe angehängt und nach
  `window[w mod 65536]` geschrieben, und `w` wächst um eins.

**Neuaufbau, `s = 0x110`.** Der Zähler genau dieses Symbols wurde in Schritt 2 bereits erhöht.
1. Bilde die 274 Paare `(freq[t], t)` für `t = 0..=273` aus den jetzigen Zählerständen.
2. Sortiere die Paare **absteigend**, zuerst nach dem vorzeichenbehafteten Zähler, dann nach der Symbolnummer (der
   größere Zähler zuerst; bei gleichen Zählern die größere Symbolnummer zuerst). Die neue Liste `symbols` sind die
   Symbolnummern in dieser Reihenfolge.
3. Halbiere jeden Eintrag von `freq` (arithmetische Verschiebung um eins nach rechts, also Rundung gegen minus
   unendlich).
4. Neue `classes`: Beginne mit `width = 0`, `first = 0`; für `c = 0..=15`: `width = width + unary()`, dann
   `classes[c] = (width, first)`, dann `first = first + 2^width` (mit 32 Bit gerechnet; eine Breite ab 32 trägt 0 bei).

**Ende, `s = 0x111`.**
- Ist die Länge der Ausgabe gleich `expected_len`, gelingt der Aufruf und liefert die Ausgabe; noch übrige Eingabe
  wird ignoriert.
- Sonst (die Ausgabe ist kürzer): Hat die Eingabe mindestens ein noch nicht geholtes Byte, wird der Rest des aktuellen
  Bytes übersprungen, und das Dekodieren geht beim nächsten ganzen Byte mit **denselben Tabellen und demselben Fenster**
  weiter (ein neuer „Strom“; siehe 2.6). Gibt es kein solches Byte, ist das Ergebnis `Corrupt`.

### 2.5 Hauptschleife

Symbole (2.4) werden nacheinander dekodiert, bis der Aufruf gelingt (ein Ende mit der richtigen Länge) oder fehlschlägt.

### 2.6 Ströme

Ein Aufruf kann mehrere aneinandergehängte *Ströme* enthalten, die jeweils mit einem Ende-Symbol abschließen und an
einer Bytegrenze beginnen. `expected_len` ist die Gesamtlänge aller Ströme; Tabellen und Fenster werden zwischen
Strömen nicht zurückgesetzt (Wiederholungen können auf Bytes eines früheren Stroms verweisen, und die
Symbolstatistik läuft weiter).

### 2.7 Fehler in Kürze

| Situation | Ergebnis |
|---|---|
| Eingabe endet innerhalb eines Codes (Klasse, Zusatzbits, Felder einer Wiederholung) | `Truncated` |
| Gar keine Eingabe (auch wenn `expected_len` 0 ist) | `Truncated` |
| Symbolindex 274 oder 275 (Klasse 15 mit den Zusatzbits 30 oder 31) | `Corrupt` |
| Ein Literal, obwohl die Ausgabe schon `expected_len` lang ist | `Corrupt` |
| Eine Wiederholung, die `expected_len` überschreiten würde | `Corrupt` |
| Ende, bevor `expected_len` erreicht ist, und kein nicht geholtes Eingabebyte übrig | `Corrupt` |

### 2.8 Nicht festgelegt (nicht getestet)

Eine Wiederholung mit dem Abstand 0 oder mit einem Abstand, der weiter zurückreicht als die bisher geschriebenen Bytes;
ein Symbol, das zwischen zwei Neuaufbauten mehr als 32.767-mal dekodiert wird (Zählerüberlauf); Klassenbreiten ab 32;
ein Neuaufbau, nach dem manche Symbole nicht erreichbar sind.

### 2.9 Vektoren

`vectors/compress.tsv`: erwartete Länge, gepackter Strom (Hex oder eine Datei in `vectors/data/`), Ergebnis
(`ok:<hex>`, `ok-file:<path>`, `err:truncated`, `err:corrupt`) und eine Anmerkung. Die Ströme erzeugte ein unabhängiger
Kodierer; sie decken ab: jedes Literal, jede Länge einer Wiederholung (4..=521), jede Grenze der Abstandsklassen bei
vollem Fenster, Umlauf des Fensters, Neuaufbauten (auch direkt hintereinander, mit Gleichständen, mit verschiedenen
Klassenbreiten), mehrere Ströme in einer Eingabe und die oben genannten Fehlerfälle.

---

# Paket 2: Dateikopf, Indexdateien, Texttabellen, Archive

Alle mehrbytigen Zahlen in diesen Formaten sind **Little-Endian**. `u32_at(d, o)` ist die vorzeichenlose 32-Bit-Zahl in
den Bytes `o..o+4` von `d`; `i32_at` sind dieselben Bytes als vorzeichenbehaftete Zahl. Der Fehlertyp der
Einlesefunktionen ist `FormatError`: `BadMagic(value)` (eine nicht akzeptierte Kennzahl oder Version; der gefundene
Wert) und `Truncated { offset }` (die Daten enden zu früh; `offset` wie unten für jeden Fall festgelegt). Größen und
Offsets werden **exakt** gerechnet (kein Umlauf); ein Bereich liegt „außerhalb der Daten“, wenn sein Ende größer als die
Länge der Daten ist.

## 3. Dateikopf und Indexdateien

### 3.1 `parse_header(data)`

Eine Datendatei beginnt mit einem Kopf von 20 Bytes.
1. Wenn `data.len() < 20`, ist das Ergebnis `Truncated { offset: 0 }`.
2. `magic = u32_at(data, 0)`. Wenn `magic & 0xFFFFFFF0` nicht `0x8000` ist, ist das Ergebnis `BadMagic(magic)`
   (akzeptiert werden also die Kennzahlen `0x8000..=0x800F`; bekannte Werte sind 0x8000 Daten, 0x8001 Palette, 0x8003 Index).
3. Das Ergebnis ist `FileHeader { magic, version: u32_at(data, 16) }`. Die Bytes 4..16 werden ignoriert, ebenso alles
   nach Byte 20.

### 3.2 `parse_index(data)`

Eine Indexdatei ist ein Kopf, gefolgt von einer Tabelle aus 32-Bit-Zahlen. Zuerst wird `parse_header(data)` angewendet
(Fehler werden unverändert weitergegeben). `offsets` ist dann die Folge `u32_at(data, 20 + 4k)` für jedes `k`, für das
alle vier Bytes vorhanden sind; ein bis drei übrige Bytes am Ende werden ignoriert. Das Ergebnis ist
`Index { header, offsets }` (die Offsets können 0 sein, das heißt „kein Eintrag“, und werden nicht geprüft).

### 3.3 `entry_number(offset)`

Die Offsets in einem Index können auf die Tabelle einer anderen Indexdatei zeigen. `entry_number(offset)` ist `None`,
wenn `offset < 20`, sonst `Some((offset - 20) / 4)` mit Ganzzahldivision (abgerundet).

## 4. Texttabellen

Eine Tabellendatei enthält die Texte einer Sprache: rohe Bytes in der eigenen 8-Bit-Codepage der Sprache; dieser Code
deutet die Bytes nicht.

### 4.1 `parse(data)` liefert die Liste der Texte

1. Wenn `data.len() < 4`, ist das Ergebnis `Truncated { offset: 0 }`.
2. `version = u32_at(data, 0)`. Ist sie nicht `0x15`, ist das Ergebnis `BadMagic(version)`.
3. Beginnend mit `p = 4` wiederhole, solange `p + 4 <= data.len()`: Es sei `n = i32_at(data, p)`, ein negatives `n`
   gilt als 0; `p += 4`; wenn `p + n > data.len()`, ist das Ergebnis `Truncated { offset: p }` (`p` nach den 4
   Längenbytes); sonst ist der Text `data[p .. p + n]` (an die Liste angehängt), und `p += n`.
4. Die Liste wird geliefert. Weniger als 4 übrige Bytes am Ende werden ignoriert. Die Anzahl der Texte wird **nicht**
   geprüft: `parse` liefert, so viele es sind (eine vollständige Datei hat `COUNT = 0xEFC = 3836`).

### 4.2 `with_fallbacks(language, files)`

`files` ist eine nach Sprachnummer indizierte Liste; jedes Element ist `None` (die Datei dieser Sprache fehlt) oder
`Some(strings)` (eine Liste, wie `parse` sie liefert). Das Ergebnis hat immer genau `COUNT` (3836) Texte. Text Nummer
`i` wird so bestimmt: Sieh in den Dateien mit den Nummern `language`, `0` und `1` nach, in dieser Reihenfolge (die Datei
der eigenen Sprache zuerst, auch wenn `language` 0 oder 1 ist; eine Datei zweimal anzusehen schadet nicht). Eine Datei
wird berücksichtigt, wenn die Nummer in `files` existiert, sie `Some` ist und einen Text Nummer `i` hat. Das Ergebnis
ist der erste berücksichtigte Text, der **nicht leer** ist; gibt es keinen, ist das Ergebnis der leere Text.

## 5. Archive

Ein Archiv speichert viele Dateien in einer Datei, mit einem Verzeichnis am Ende.

### 5.1 Aufbau

- Die letzten 4 Bytes des Archivs sind `dir`, der Offset des Verzeichnisses.
- Das Verzeichnis liegt bei `dir`. Es beginnt mit einem Kopf von 24 Bytes aus sechs `u32`-Wörtern: Wort 0 wird
  ignoriert; Wort 1 ist die Version und muss `0x1000` sein; Wort 2 `folder_blob_size`; Wort 3 `folder_count`; Wort 4
  `name_blob_size`; Wort 5 `file_count`.
- Dann folgen der Ordnerblock (`folder_blob_size` Bytes), der Namensblock (`name_blob_size` Bytes) und die
  Dateitabelle: `file_count` Zeilen zu je 24 Bytes. Aufbau einer Zeile: `offset: u32` bei 0, `stored_size: u32` bei 4,
  `size: u32` bei 8, `folder: i16` bei 12 (zwei Bytes, vorzeichenbehaftet), zwei ignorierte Bytes bei 14, `flags: u32`
  bei 16, `checksum: u32` bei 20.
- Die Dateidaten liegen irgendwo vor dem Verzeichnis, an den in den Zeilen angegebenen Offsets.

### 5.2 `Archive::parse(data)`

1. Wenn `data.len() < 4`: `Truncated { offset: 0 }`. Es sei `dir = u32_at(data, data.len() - 4)`.
2. Wenn `dir + 24 > data.len()`: `Truncated { offset: dir }`.
3. Wenn das Versionswort nicht `0x1000` ist: `BadMagic(version)` (das wird vor allem geprüft, was nach dem Kopf kommt).
4. Es sei `p = dir + 24`. Der Ordnerblock ist `data[p .. p + folder_blob_size]`; liegt er außerhalb der Daten:
   `Truncated { offset: p }`. Dann `p += folder_blob_size`. Der Namensblock ist `data[p .. p + name_blob_size]`; liegt
   er außerhalb der Daten: `Truncated { offset: p }`. Dann `p += name_blob_size`. Die Tabelle ist
   `data[p .. p + file_count * 24]`; liegt sie außerhalb der Daten: `Truncated { offset: p }`.
5. *Namen.* Ein Block wird an jedem 0-Byte zerschnitten: Ein Block mit `k` Nullbytes ergibt `k + 1` Stücke (das letzte
   ist, was auf die letzte Null folgt, möglicherweise leer; ein leerer Block ergibt ein leeres Stück). Verwendet werden
   nur die ersten `folder_count` Stücke des Ordnerblocks und die ersten `file_count` Stücke des Namensblocks (alle, wenn
   es weniger sind). Jedes Stück wird durch UTF-8-Dekodierung zu einem `String`, wobei jede ungültige Folge durch U+FFFD
   ersetzt wird (die übliche „verlustbehaftete“ Umwandlung).
6. *Einträge.* Zeile `j` gehört zu Namensstück `j`; die Zuordnung endet bei der kürzeren der beiden Listen (Zeilen ohne
   Namensstück entfallen). Für jedes Paar: `folder` ist der vorzeichenbehaftete 16-Bit-Wert der Zeile; wenn
   `0 <= folder < (Zahl der verwendeten Ordnerstücke)`, ist der `path` des Eintrags `folder_name + "\\" + name`
   (ein einzelner Backslash), sonst `name`. Ein Ordnername kann leer sein (der Pfad beginnt dann mit einem Backslash).
   Die übrigen Felder werden aus der Zeile übernommen (`stored_size`, `size`, `flags`, `checksum`, `offset`). Die
   Einträge stehen in der Reihenfolge der Tabelle.

### 5.3 `Archive::find(path)`

`want` ist `path`, wobei jedes `/` durch `\` ersetzt ist. Das Ergebnis ist der erste Eintrag (Reihenfolge der Tabelle),
dessen `path` gleich `want` ist, wenn ASCII-Buchstaben ohne Rücksicht auf Groß- und Kleinschreibung verglichen werden
(`A-Z` gleich `a-z`; jedes andere Zeichen muss genau übereinstimmen). Kein Treffer ergibt `None`. Die gelieferte
Referenz zeigt in die eigenen `entries` des Archivs.

### 5.4 `Archive::read(entry)`

`entry` ist einer der Einträge des Archivs.
1. Wenn `entry.offset + entry.stored_size > data.len()` (die Daten sind das ganze Archiv): `Err(Range)`.
2. Sonst, wenn `entry.flags & 2 != 0`: `Err(Scrambled)` (diese Variante des Formats wird nicht unterstützt).
3. Sonst `raw = data[offset .. offset + stored_size]`. Wenn `flags & 1 != 0`, ist der Eintrag gepackt: Das Ergebnis ist
   `decompress(raw, entry.size)` (Abschnitt 2), dessen Fehler als `Decompress(error)` verpackt wird. Sonst ist das
   Ergebnis eine Kopie von `raw` (`size` wird nicht verwendet).

### 5.5 Nicht festgelegt (nicht getestet)

Ein Eintrag, dessen `offset + stored_size` nicht in 32 Bit passt; zwei Einträge mit gleichem Pfad, abgesehen von der
Regel „der erste gewinnt“ in `find`.

### 5.6 Vektoren

`header.tsv` (Köpfe, Indizes, Eintragsnummern), `texts.tsv` und `texts-fallback.tsv`, `archive-parse.tsv`,
`archive-read.tsv`, `archive-find.tsv`. Die Archive und Texttabellen sind synthetisch und stammen von der
Spezifikationsseite; die erwarteten Werte sind die Ergebnisse der Referenzimplementierung dazu. Große Eingaben sind
Dateien in `vectors/data/`.


---

# Paket 3: Paletten, PNG-Schreiber, Klang

`FormatError` erhält einen dritten Fall für Indexdateien, die aus ihren Daten hinauszeigen:
`BadOffset { index, offset }` (die Eintragsnummer und der fehlerhafte Offset; siehe 8.2).

## 6. Paletten

Eine Palettendatei enthält Farbeinträge mit 16 Bit; das Pixelformat der Einträge steht nicht in der Datei, sondern
ergibt sich aus der Endung des Dateinamens.

### 6.1 `format_from_extension(ext)`

Entscheidend ist das **letzte Zeichen** von `ext`: `'4'` ergibt `Argb4444`, `'5'` ergibt `Rgb555`, `'6'` ergibt
`Rgb565`; jedes andere letzte Zeichen und ein leeres `ext` ergeben `None`. (Nur dieses eine Zeichen zählt: `"p26"`,
`"pa6"` und `"6"` sind alle `Rgb565`; `"P26"` ebenfalls, weil sein letztes Zeichen `6` ist; `"pa56 "` endet mit einem
Leerzeichen und ergibt `None`.)

### 6.2 `to_rgba(format, color)` → `[red, green, blue, alpha]`

Eine Komponente mit `bits` Bits und dem Wert `v` wird so auf 8 Bit skaliert:
`scale(v, bits) = (v * 255 + (2^bits - 1) / 2) / (2^bits - 1)`, in Ganzzahlrechnung, bei der `/` abschneidet
(der Rundungszuschlag ist also 15 bei 5 Bit, 31 bei 6 Bit und 7 bei 4 Bit).

- `Rgb565`: Rot = `scale(c >> 11, 5)`, Grün = `scale((c >> 5) & 0x3F, 6)`, Blau = `scale(c & 0x1F, 5)`,
  Alpha = 255.
- `Rgb555`: Rot = `scale((c >> 10) & 0x1F, 5)`, Grün = `scale((c >> 5) & 0x1F, 5)`,
  Blau = `scale(c & 0x1F, 5)`, Alpha = 255 (Bit 15 wird ignoriert).
- `Argb4444`: Rot = `scale((c >> 8) & 0xF, 4)`, Grün = `scale((c >> 4) & 0xF, 4)`,
  Blau = `scale(c & 0xF, 4)`, Alpha = `scale(c >> 12, 4)`.

### 6.3 `parse_palette(data, format)`

Zuerst wird `parse_header(data)` angewendet (Fehler werden weitergegeben). `colors` ist dann die Liste der
16-Bit-Little-Endian-Zahlen an den Bytepositionen 20, 22, 24, …, solange beide Bytes vorhanden sind (ein einzelnes
letztes Byte wird ignoriert). Das Ergebnis ist `PaletteFile { header, format, colors }`.

### 6.4 `PaletteFile::at(offset, len)`

Indexdateien enthalten Byte-Offsets in Palettendateien. `at` liefert `len` Farben ab der Farbe, die der Offset
bezeichnet:
1. Wenn `offset < 20`: `Err(BadPalette { len: 0 })`.
2. `start = (offset - 20) / 2` (Ganzzahldivision, abgerundet).
3. Wenn `start + len` (ohne Überlauf gerechnet) größer als die Anzahl der Farben ist: `Err(BadPalette { len: remaining })`, wobei `remaining`
   die Anzahl der Farben von `start` bis zum Ende ist (0, wenn `start` am Ende oder dahinter liegt).
4. Sonst `Ok(colors[start .. start + len])`.

### 6.5 Vektoren

`vectors/data/palette-*.rgba`: das RGBA jeder der 65.536 Farben in jedem Format (4 Bytes je Farbe);
`palette.tsv`: Dateiendungen, Palettendateien und Zugriffe.

## 7. PNG-Schreiber

`encode_rgba(width, height, rgba)` liefert die Bytes einer PNG-Datei. Voraussetzungen: `width >= 1`, `height >= 1`,
`rgba.len() == width * height * 4` (Pixel zeilenweise, oberste Zeile zuerst, jedes Pixel Rot, Grün, Blau, Alpha); sonst
ist das Verhalten nicht festgelegt. Die Ausgabe ist **genau** (Byte für Byte) wie folgt, damit sie sich mit den
Vektoren vergleichen lässt:

- Die Signatur von 8 Bytes `89 50 4E 47 0D 0A 1A 0A`, dann die Blöcke `IHDR`, `IDAT`, `IEND`, in dieser Reihenfolge, und
  sonst nichts.
- Jeder Block besteht aus: der Länge seiner Daten (4 Bytes, Big-Endian), seinem Typ aus 4 Buchstaben, seinen Daten und
  der CRC-32 (4 Bytes, Big-Endian) über Typ und Daten zusammen. CRC-32 ist die in PNG und zlib übliche (gespiegeltes
  Polynom `0xEDB88320`, Anfangswert `0xFFFFFFFF`, Ergebnis invertiert).
- Daten von `IHDR` (13 Bytes): Breite (4, Big-Endian), Höhe (4, Big-Endian), dann die fünf Bytes
  `08 06 00 00 00` (8 Bit je Kanal, Farbtyp 6 = RGBA, keine besondere Kompression/Filterung/Zeilensprung).
- Daten von `IDAT` sind ein zlib-Strom: die zwei Bytes `78 01`; dann die *Rohdaten*, in aufeinanderfolgende Blöcke von
  höchstens 65.535 Bytes geteilt (jeder Block hat 65.535 Bytes außer dem letzten, der den Rest enthält) und ohne
  Kompression abgelegt, jeder Block als: ein Byte, das beim letzten Block `01` und bei den anderen `00` ist, die Länge
  des Blocks (2 Bytes, Little-Endian), das bitweise Komplement der Länge (2 Bytes, Little-Endian), die Bytes des Blocks;
  und zuletzt die Adler-32-Prüfsumme der Rohdaten (4 Bytes, Big-Endian; `a = 1, b = 0`, für jedes Byte
  `a = (a + byte) mod 65521`, `b = (b + a) mod 65521`, Wert `b * 65536 + a`).
- Die Rohdaten sind für jede Zeile: ein Byte `00` (Filter „keiner“), gefolgt von den `4 * width` Bytes der Zeile.
- `IEND` hat keine Daten.

Vektoren: `vectors/png.tsv` mit den erwarteten Dateien in `vectors/data/` (sie wurden auch mit einem unabhängigen
PNG-Dekoder geprüft und ergeben die angegebenen Pixel).

## 8. Klang

### 8.1 `decode_wav(wav)` → `Pcm { channels, rate, samples }`

`samples` sind verschränkte vorzeichenbehaftete 16-Bit-Abtastwerte (ein Wert je Kanal und Rahmen). Fehler: `NotWav`,
`Unsupported(tag)`, `Truncated`.

1. Wenn `wav.len() < 12` oder die Bytes 0..4 nicht `RIFF` oder die Bytes 8..12 nicht `WAVE` sind: `NotWav`. (Das
   Größenfeld in den Bytes 4..8 wird ignoriert.)
2. *Blöcke.* Setze `p = 12`. Solange `p + 8 <= wav.len()`: Die Blockkennung sind die Bytes `p..p+4`,
   `len = u32_at(wav, p+4)`, und der Blockinhalt ist `wav[p+8 ..]` bis zu `len` Bytes, aber **am Ende der Daten
   abgeschnitten**, wenn `len` größer ist als das Vorhandene. Ist die Kennung `fmt ` (mit Leerzeichen am Ende), wird der
   Inhalt als Formatblock gemerkt; ist sie `data`, als Datenblock (ein späterer Block derselben Kennung ersetzt einen
   früheren). Andere Blöcke werden übersprungen. Dann `p = p + 8 + len + (len & 1)` (Blöcke werden auf gerade Länge
   aufgefüllt; ohne Überlauf gerechnet, ein riesiges `len` beendet also einfach die Schleife).
3. Fehlt der Formatblock oder der Datenblock: `Truncated`. Ist der Formatblock kürzer als 16 Bytes: `Truncated`.
4. Aus dem Formatblock: `tag = u16_at(fmt, 0)`, `channels = u16_at(fmt, 2)`, `rate = u32_at(fmt, 4)`,
   `align = u16_at(fmt, 12)` (die „Blockausrichtung“); die Bytes 8..12 und 14..16 werden nicht verwendet.
5. **Tag 1** (16-Bit-PCM): `samples` sind die Bytes des Datenblocks, als 16-Bit-Little-Endian-Zahlen gelesen, je zwei
   Bytes (ein einzelnes letztes Byte wird ignoriert). `channels` und `rate` werden wie gelesen geliefert, ohne Prüfung.
6. **Tag `0x11`** (IMA ADPCM, 4 Bit je Abtastwert):
   - Wenn `channels == 0` oder `align < 4 * channels`: `Truncated`.
   - Der Datenblock wird in Blöcke von `align` Bytes geteilt (der letzte kann kürzer sein). Ein Block mit weniger als
     `4 * channels` Bytes beendet das Dekodieren (er und alles danach werden ignoriert).
   - Für jeden Block, mit `ch = channels`: Jeder Kanal `c` hat einen *Vorhersagewert* (`i16_at(block, 4c)`) und einen
     *Schrittindex* (`block[4c + 2]`, auf höchstens 88 begrenzt; Byte `4c + 3` wird ignoriert).
   - Der Block ergibt zuerst einen Rahmen mit dem Vorhersagewert jedes Kanals. Dann werden die übrigen Bytes des Blocks
     `body = block[4*ch ..]` in *Gruppen* von `4 * ch` Bytes verarbeitet (eine unvollständige letzte Gruppe wird
     ignoriert): In Gruppe `g` gehören Kanal `c` die 4 Bytes `body[(g*ch + c)*4 .. +4]`; sie enthalten 8 Halbbytes, Byte
     für Byte genommen, das **untere Halbbyte zuerst**, dann das obere. Das `k`-te Halbbyte (0..8) von Kanal `c` in
     Gruppe `g` ergibt den Abtastwert von Kanal `c` im Rahmen `1 + g*8 + k` dieses Blocks. Die Rahmen eines Blocks folgen
     auf die des vorigen.
   - Dekodieren eines Halbbytes `n` für einen Kanal: `step = STEP[index]`; `diff = ((2 * (n & 7) + 1) * step) >> 3`;
     ist `n & 8` gesetzt, sinkt der Vorhersagewert um `diff`, sonst steigt er um `diff`; dann wird er auf
     `-32768..=32767` begrenzt; der Index wird `index + INDEX[n]`, begrenzt auf `0..=88`; der Abtastwert ist der
     Vorhersagewert.
   - `INDEX` (16 Einträge): `-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8`.
   - `STEP` (89 Einträge): `7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50,
     55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408,
     449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499,
     2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635,
     13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767`.
   - Das Ergebnis enthält `channels` und `rate` wie gelesen.
7. **Jedes andere Tag**: `Unsupported(tag)`.

### 8.2 Klangbanken: `SoundBank`

Eine Bank ist eine Klangdatei (`snd`) plus eine Indexdatei (`sil`) mit Offsets in diese.
- `SoundBank::parse(snd, sil)`: Zuerst wird `parse_header(snd)` auf die Klangdatei angewendet (Fehler werden
  weitergegeben), dann `parse_index(sil)` auf den Index (Fehler werden weitergegeben).
- `len()` ist die Anzahl der Indexeinträge (wie in 3.2); `is_empty()` ist `len() == 0`.
- `wav(n)`: Wenn `n >= len()` oder Eintrag `n` 0 ist, ist das Ergebnis `Ok(None)`. Sonst sei `o` der Eintrag `n`: Die
  8 Bytes bei `snd[o .. o + 8]` müssen vorhanden sein, sonst `Err(BadOffset { index: n, offset: o })`; `length` ist das
  zweite Wort dieser 8 Bytes (`u32_at(snd, o + 4)`; das erste Wort wird ignoriert); der Klang ist
  `snd[o + 8 .. o + 8 + length]`, und liegt dieser Bereich außerhalb der Daten: `Err(BadOffset { index: n, offset: o })`.
  Sonst `Ok(Some(slice))`. (Offsets werden unverändert verwendet; die 20 Bytes des Dateikopfs werden nicht abgezogen.)

### 8.3 Vektoren

`wav.tsv` (synthetische WAV-Dateien mit den dekodierten Abtastwerten) und `sound-bank.tsv` (Banken und das Ergebnis
jedes Eintrags). Die ADPCM-Daten sind Zufallsbytes mit zufälligen Blockköpfen (alle Halbbytes sind gültig); die
erwarteten Abtastwerte sind die Ergebnisse der Referenzimplementierung.

## 9. Dialogsätze

`dialogs::parse(data)` liest eine Datei, die einen Satz von Dialogen beschreibt (Fenster mit Steuerelementen). Alle
Zahlen sind Little-Endian; `u16_at` / `u32_at` lesen 2 / 4 Bytes an einer Position. Gerechnet wird mit so breiten
Zahlen, dass nichts überläuft (verwende 64 Bit). Das Ergebnis ist `Vec<Dialog>`; Fehler sind
`FormatError::Truncated { offset }` und `FormatError::BadOffset { index, offset }`. Es gibt **keine Prüfung einer
Kennzahl** und keinen Kopftyp: Diese Datei beginnt nicht mit dem 20-Byte-Kopf aus Abschnitt 3.

**Aufbau.** Die ersten 16 Bytes sind vier 32-Bit-Wörter: Wort 0 und die Wörter 2, 3 werden ignoriert; Wort 1 ist die
Anzahl der Dialoge, `count`. Danach folgen `count` 32-Bit-Offsets (vom Dateianfang), einer je Dialog; der Offset von
Dialog `i` ist also `u32_at(data, 16 + 4 i)`.

**Dialogblock** beim Offset `o`: 16 Bytes Kopf, dann `n` Steuerelemente zu je 36 Bytes (`CONTROL_SIZE`).
- `surface = u16_at(o)`, `x = u16_at(o+2)`, `y = u16_at(o+4)`, `width = u16_at(o+6)`, `height = u16_at(o+8)`,
  `background = u16_at(o+10)`, `n = u16_at(o+12)`, `flags = u16_at(o+14)`.
- Steuerelement `j` sind die 36 Bytes `data[o+16+36j .. o+16+36j+36]` (`raw`), mit `id = u16_at(raw, 0x0a)`,
  `kind = raw[0x18]`, `text_slot = raw[0x19]` als **vorzeichenbehaftete** 8-Bit-Zahl gelesen (`0xff` ist `-1`),
  `flags = raw[0x1b]`. Die übrigen Bytes eines Steuerelements werden nicht gedeutet (aber in `raw` geliefert).

**Ablauf.** Wenn `data.len() < 16`: `Truncated { offset: 0 }`. Dann für `i = 0, 1, ..., count-1`, in dieser Reihenfolge
und mit Abbruch beim ersten Fehler:
1. Wenn `16 + 4i + 4 > data.len()`: `Truncated { offset: 16 + 4i }`.
2. `o = u32_at(data, 16 + 4i)`. Liegen die 16 Bytes `o .. o+16` nicht alle in der Datei: `BadOffset { index: i,
   offset: o }`.
3. Liegen die `n * 36` Bytes `o+16 .. o+16+36n` nicht alle in der Datei: `Truncated { offset: o + 16 }`.
4. Sonst wird der Dialog erzeugt.

Bei `count == 0` (und mindestens 16 Bytes) ist das Ergebnis eine leere Liste. Dialoge dürfen sich Daten teilen oder
überlappen: Nichts prüft, ob zwei Offsets verschieden oder die Blöcke geordnet sind. Bytes nach dem letzten Block und
Lücken werden ignoriert. Ein großes `count` kostet nichts, bis ein Fehler auftritt: Der erste fehlende Offset beendet
das Einlesen; die Funktion darf deshalb nicht vorab Speicher für `count` Einträge reservieren.

### 9.1 Vektoren

`gui-set.tsv`: synthetische Dateien (zufällige Kopfwerte und zufällige Steuerelement-Bytes nach dem obigen Aufbau), die
dekodierten Dialoge und die 36 Bytes jedes Steuerelements oder der Fehler.

## 10. Landschaftstexturen

### 10.1 `LandscapeFile::parse(data)`

Eine Landschaftsdatei ist der 20-Byte-Kopf aus Abschnitt 3 (`parse_header`; Fehler werden unverändert weitergegeben,
und das Feld `header` enthält das Ergebnis), gefolgt von einer Kette von *Datensätzen*. Jeder Datensatz ist ein Kopf
von 8 Bytes und danach Daten:

| Bytes | Bedeutung |
|---|---|
| 0..2 | `flags` (16 Bit) |
| 2 | ignoriert |
| 3 | `pages` (8 Bit) |
| 4..8 | `size` (32 Bit) |

Ablauf: `p = 20`. Solange `p + 8 <= data.len()`:
1. `flags = u16_at(data, p)`, `pages = data[p+3]`, `size = u32_at(data, p+4)`, `start = p + 8`.
2. Wenn `size == 0`, sind die Daten des Datensatzes alles von `start` bis zum Dateiende (möglicherweise leer), und der
   Datensatz ist der letzte. Sonst sind die Daten `data[start .. start+size]`, und passt das nicht in die Datei, ist das
   Ergebnis `Truncated { offset: start }` (das ganze Einlesen schlägt fehl; bisher gefundene Datensätze werden
   verworfen). Dann `p = start + size`.

Weniger als 8 übrige Bytes am Ende werden ignoriert. `Record::data` ist ein Ausschnitt der Eingabe (eine Kopie ist
weder nötig noch wird darauf getestet, die Tests prüfen aber, *wo* in der Datei er beginnt). Rechne mit 64 Bit; eine
`size` von 4 Milliarden passt schlicht nicht.

### 10.2 `Record::is_software()` und `LandscapeFile::hardware_pages()`

`is_software()` ist wahr, wenn Bit 1 (Wert `2`) von `flags` gesetzt ist; andere Bits spielen keine Rolle.

`hardware_pages()` liefert `None` oder `Some((side, pages))`:
1. Nimm den ersten Datensatz, der kein Software-Datensatz ist **und** dessen `pages` größer als 0 ist. Keiner: liefere `None`.
2. `page_bytes = data.len() / pages` (Ganzzahldivision). Wenn `page_bytes == 0`: `None`.
3. `side` ist die größte ganze Zahl mit `side * side <= page_bytes / 2` (Ganzzahldivision durch 2). Wenn
   `side * side * 2 != page_bytes`: `None`. (Eine Seite ist also ein Quadrat aus `side * side` 16-Bit-Pixeln ohne Rest;
   ein ungerades `page_bytes` kann nie passen.)
4. Die Seiten sind die aufeinanderfolgenden Stücke von `page_bytes` Bytes der Datensatzdaten, **so viele ganze Stücke,
   wie hineinpassen**, also `data.len() / page_bytes` (mindestens `pages`, und mehr, wenn die Division einen Rest ließ:
   Bei 10 Bytes und `pages = 4` ist `page_bytes = 2`, `side = 1`, und es gibt 5 Seiten). Ein zu kurzes letztes Stück
   wird ignoriert. Jede Seite sind ihre `side * side` 16-Bit-Little-Endian-Pixel in der Reihenfolge der Datei.

Die Software-Datensätze (Flag-Bit 1) werden nie dekodiert: `parse` meldet nur ihre Position und ihre Daten.

### 10.3 Vektoren

`landscape.tsv`: synthetische Dateien; das Ergebnis des Einlesens nennt jeden Datensatz als `flags,pages,start,length`,
wobei `start` die Position seiner Daten in der Datei ist; die letzte Spalte ist das Ergebnis von `hardware_pages()`.


## 11. Kartendateien

Eine Kartendatei ist ein kurzer Kopf, gefolgt von einer Folge von *Blöcken*. Jeder Block hat einen verschlüsselten Kopf
von 24 Bytes und gepackte Nutzdaten. Dieser Abschnitt verwendet die Chiffre aus Abschnitt 1, den Entpacker aus
Abschnitt 2 und `FormatError` (`BadMagic`, `Truncated`). Alle Zahlen sind Little-Endian; rechne mit 64 Bit, damit
nichts überläuft.

### 11.1 Aufbau

```
Bytes 0..4   Prüfsummenwort  (wird übernommen, nie geprüft)
Bytes 4..8   Version         (muss 0x28 oder 0x1f sein)
dann Blöcke, direkt hintereinander:
   24 Bytes  Blockkopf, verschlüsselt
   `stored` Bytes Nutzdaten
```

Der Blockkopf besteht nach dem Entschlüsseln aus sechs 32-Bit-Wörtern:

| Wort | Bytes | Feld |
|---|---|---|
| 0 | 0..4 | `kind`: das Typwort |
| 1 | 4..8 | `stored`: Anzahl der Nutzdatenbytes in der Datei |
| 2 | 8..12 | `size`: Größe der Nutzdaten nach dem Entpacken |
| 3 | 12..16 | `checksum` (wird übernommen, nie geprüft) |
| 4 | 16..20 | ignoriert |
| 5 | 20..24 | `param` (bei mehreren Arten die Seitenlänge der quadratischen Karte) |

Entschlüsselung: `apply_default` (Abschnitt 1) auf die 24 Kopfbytes, mit einer **frischen** Chiffre für jeden Kopf (der
Schlüsselstrom beginnt bei jedem Block von vorn; er wird nicht von einem Kopf in den nächsten fortgesetzt).

### 11.2 `MapFile::parse(data)`

1. Wenn `data.len() < 8`: `Truncated { offset: 0 }`.
2. `checksum = u32_at(data, 0)`, `version = u32_at(data, 4)`. Ist `version` weder `0x28` noch `0x1f`:
   `BadMagic(version)`.
3. `p = 8`. Solange `p + 24 <= data.len()`:
   1. Entschlüssle die 24 Bytes `data[p .. p+24]` in die obigen Kopffelder.
   2. `start = p + 24`. Die Nutzdaten sind `data[start .. start + stored]`. Liegen sie nicht ganz in der Datei:
      `Truncated { offset: start }` (das ganze Einlesen schlägt fehl; bisher gefundene Blöcke werden verworfen).
   3. Der Block (Kopf und ein Ausschnitt mit den Nutzdaten) kommt in die Liste.
   4. Ist `kind & 0xFFFF` gleich `0` oder `5`, höre auf: Das ist die Endmarke. (Sie kommt **mit** in die Liste, mit den
      Nutzdaten, die sie hat; die oberen 16 Bits von `kind` spielen für diese Prüfung keine Rolle.) Sonst
      `p = start + stored` und weiter.
4. Bleiben nach dem letzten Block weniger als 24 Bytes, werden sie ignoriert, ebenso alles nach einer Endmarke. Eine
   Datei, die nur aus dem 8-Byte-Kopf besteht, ergibt null Blöcke. Das Ergebnis ist
   `MapFile { checksum, version, chunks }`.

### 11.3 Blöcke

- `ChunkHeader::kind()` ist `kind & 0xFFFF` als `u16`; `index()` ist `kind >> 16` als `u16`.
- `Chunk::data()` ist das Entpacken (Abschnitt 2) des Nutzdatenausschnitts `stored` mit `expected_len = header.size`;
  Fehler werden unverändert weitergegeben.
- `MapFile::chunk(k)` ist der erste Block der Liste, dessen `header.kind()` gleich `k` ist (auch die Endmarke lässt sich
  so finden: `chunk(0)`).
- `MapFile::size()` ist `Some(param)` des ersten Blocks der Art `LANDSCAPE` (13), sonst `None`.
- Arten, die in echten Karten vorkommen, nur zur Orientierung (sonst ist nichts festgelegt oder getestet): 1 allgemeine
  Angaben, 2 Spieleraufstellung, 3 Teamaufstellung (der Index ist die Teamnummer), 4 Vorschaubild, 6 Objektraster,
  13 Landschaftsraster, 7 Siedler, 8 Gebäude, 9 Warenstapel, 15 Beschreibungstext. Blöcke anderer Arten werden einfach
  übernommen.

### 11.4 Datensätze: `settlers()`, `buildings()`, `piles()`

Jede Funktion nimmt den **ersten** Block der Art 7 / 8 / 9, entpackt ihn und teilt die Daten in aufeinanderfolgende
Datensätze fester Größe (6, 20, 8 Bytes); ein unvollständiger Datensatz am Ende wird ignoriert. Gibt es keinen solchen
Block oder lassen sich seine Daten nicht entpacken (gleich welcher Fehler), ist das Ergebnis eine leere Liste. `x` und
`y` sind immer `u16_at(record, 0)` und `u16_at(record, 2)`.

| Liste | Größe des Datensatzes | Felder |
|---|---|---|
| `settlers` | 6 | `kind = record[4]`, `player = record[5]` |
| `buildings` | 20 | `kind = record[4]`, `player = record[5]`, `occupied = record[6]`, `soldiers = record[7 .. 16]` (neun Bytes); die Bytes 16..20 werden ignoriert |
| `piles` | 8 | `good = record[4]`, `amount = record[5]`, `flag = record[6]`; Byte 7 wird ignoriert |

Kein Wert wird geprüft oder begrenzt (Arten und Positionen werden geliefert, wie sie sind).

### 11.5 Prüfsummen

`crc16_swapped(data)` ist eine zyklische Redundanzprüfung mit 16 Bit, Bit für Bit: `crc = 0`; für jedes Byte `b`:
`crc ^= b`, dann 8-mal: ist `crc & 1` gesetzt, `crc = (crc >> 1) ^ 0xA001`, sonst `crc = crc >> 1`. Das Ergebnis ist
`crc` mit vertauschten Bytes (`crc.swap_bytes()`) als `u32`. (Für die 9 ASCII-Bytes `123456789` ist die CRC
`0xBB3D`, das Ergebnis also `0x3DBB`.)

`checksum(file)` ist `crc16_swapped` der Bytes von `file` nach den ersten 8 (alles in `file` ab Index 8); bei einer
Datei mit weniger als 8 Bytes sind die Daten leer, und das Ergebnis ist `0`. Das ist der Wert, den das Prüfsummenwort
einer Kartendatei enthalten würde; die Einlesefunktion vergleicht sie nicht.

### 11.6 Vektoren

`map.tsv`: synthetische Kartendateien (von der Spezifikationsseite, mit gepackten Blöcken, beschädigten Blöcken und
jedem Fehler im Rahmenaufbau), jeweils mit dem Ergebnis des Einlesens, `size()`, den drei Datensatzlisten, den
entpackten Daten jedes Blocks (oder seinem Fehler) und `checksum(file)`. `map-checksum.tsv`: `crc16_swapped` und
`checksum` über synthetische Bytefolgen.


## 12. Sprite-Dateien

Eine Sprite-Datei enthält Bilder (kleine Bitmaps mit einem Positionsversatz). Jedes Pixel ist entweder transparent, ein
Schatten oder ein Index in eine Palette. Für den Dateikopf gilt Abschnitt 3 (`parse_header`, `entry_number`); die Bilder
folgen ab Byte 20. Alle Zahlen sind Little-Endian, `u16_at(d, p)` liest zwei Bytes, und `i8` / `i16` sind
vorzeichenbehaftet. Positionen sind `usize`; rechne `p + n` ohne Überlauf (mit 64 Bit).

### 12.1 `ImageHeader::parse(data, at)`

Ein Bild beginnt mit einem Kopf in einer von zwei Formen. Welche Form vorliegt, hängt von der ersten 16-Bit-Zahl des
Kopfes ab: `w0 = u16_at(data, at)`.

1. Wenn `at + 2 > data.len()`: `Truncated { offset: at }`.
2. Wenn `w0 >= 861` (**kurze Form**, 8 Bytes): Wenn `at + 8 > data.len()`: `Truncated { offset: at }`. Sonst
   `width = data[at]`, `height = data[at+1]` (je 0..255), `x = data[at+2]` als vorzeichenbehaftete 8 Bit,
   `y = data[at+3]` als vorzeichenbehaftete 8 Bit, `flags = u16_at(data, at+4)`, `extra = u16_at(data, at+6)`,
   `size = 8`.
3. Sonst (`w0 <= 860`, **lange Form**, 12 Bytes): Wenn `at + 12 > data.len()`: `Truncated { offset: at }`.
   Sonst `width = u16_at(data, at)`, `height = u16_at(data, at+2)`, `x = u16_at(data, at+4)` als vorzeichenbehaftete
   16 Bit, `y = u16_at(data, at+6)` als vorzeichenbehaftete 16 Bit, `flags = u16_at(data, at+8)`,
   `extra = u16_at(data, at+10)`, `size = 12`.

(In der kurzen Form ist die erste Zahl `w0` gleich `width + 256 * height`; die Form ist also „kurz“, wenn das mindestens
861 ist, zum Beispiel bei `height >= 4` oder bei `height == 3` und `width >= 94`; geprüft wird `w0` selbst, was immer
die Felder ergeben.)

### 12.2 `ImageHeader::is_raw()`

Wahr, wenn `size == 12` und Bit `0x20` (`FLAG_RAW`) von `flags` gesetzt ist. (Ein Kopf in kurzer Form ist nie roh, auch
nicht mit gesetztem Flag-Bit; andere Flag-Bits spielen keine Rolle.)

### 12.3 `Image::at(data, offset)` und `end()`

`header = ImageHeader::parse(data, offset)?` (Fehler werden weitergegeben), `start = offset + header.size`.

- **Rohes Bild** (`header.is_raw()`): Die Bilddaten sind `data[start .. start + width * height]`. Liegen sie nicht ganz
  in der Datei: `Truncated { offset: start }`.
- **Lauflängenkodiertes Bild**: Durchlaufe ab `p = start`: Lies ein Byte `b` (wenn `p >= data.len()`:
  `Truncated { offset: p }`), `p += 1`. Ist `b >= 2`, ist es ein Pixel: Durchlauf fortsetzen. Sonst (`b` ist 0 oder 1)
  lies ein zweites Byte `n` (wenn `p >= data.len()`: `Truncated { offset: p }`), `p += 1`; ist `n == 0`, endet der
  Durchlauf, sonst (ein Lauf) geht er weiter. Die Bilddaten sind `data[start .. p]`, also einschließlich der Endmarke
  `00 00` oder `01 00`. Breite und Höhe spielen beim Finden des Endes keine Rolle.

Das Ergebnis ist `Image { header, offset, data }`. `end()` ist `offset + header.size + data.len()`, die Position direkt
nach dem Bild.

### 12.4 `Image::pixels()`

Das Ergebnis hat genau `total = width * height` Pixel, zeilenweise (von links nach rechts, von oben nach unten; Läufe
können in die nächste Zeile hineinreichen). Bilder mit mehr als 70.000 Pixeln werden in den Tests nie dekodiert.

- **Rohes Bild**: ein Pixel je Datenbyte: `0` ist `Transparent`, jeder andere Wert `b` ist `Index(b)`.
- **Lauflängenkodiertes Bild**: Beginne ohne Pixel und lies die Datenbytes der Reihe nach, **solange weniger als `total`
  Pixel erzeugt sind**:
  - die Daten sind aufgebraucht: aufhören;
  - ein Byte `b >= 2` ergibt einen `Index(b)`;
  - auf ein Byte `b` von 0 oder 1 folgt ein Zählbyte `n` (ein fehlendes zählt als 0). Ist `n == 0`, aufhören
    (Endmarke). Sonst ergibt es `n` Pixel, `Transparent` bei `b == 0` und `Shadow` bei `b == 1`, aber nie mehr als die
    bis `total` noch fehlenden (ein längerer Lauf wird abgeschnitten).
  - Zuletzt: Wurden weniger als `total` Pixel erzeugt, sind die übrigen `Transparent`. Daten nach dem Pixel, das das
    Bild vervollständigt (auch die Endmarke), werden nicht betrachtet.

### 12.5 `GfxFile`

- `GfxFile::parse(data)`: `parse_header(data)` (Abschnitt 3.1; Fehler werden unverändert weitergegeben), Kopf und Daten
  werden behalten.
- `image_at(offset)`: `Image::at(data, offset as usize)`.
- `images()`: ein Iterator über die direkt hintereinander abgelegten Bilder. Er beginnt an Position 20. Je Schritt:
  Liegt die Position am Ende der Daten oder dahinter, ist der Iterator fertig. Sonst liest er `Image::at` an der
  Position und liefert das Ergebnis; nach einem `Ok(image)` wird die Position `image.end()`, nach einem `Err` das Ende
  der Daten (ein Fehler ist also das letzte Element).
- `indexed(index)`: für jeden Offset `o` von `index.offsets` der Reihe nach (Eintragsnummer `i`):
  - `o == 0`: der Eintrag ist `None`;
  - `o >= data.len()`: der ganze Aufruf schlägt mit `BadOffset { index: i, offset: o }` fehl;
  - sonst `image_at(o)`; ein Fehler beendet den Aufruf mit diesem Fehler, ein Bild ergibt `Some(image)`.

  Der erste fehlschlagende Eintrag entscheidet; das Ergebnis hat ein Element je Offset. (Ein Offset innerhalb des
  20-Byte-Dateikopfs ist für sich kein Fehler: Von dort wird ein Bild gelesen wie von jeder anderen Stelle.)

### 12.6 Vektoren

`gfx.tsv`: synthetische Bildköpfe und Bilder (beide Formen, roh und lauflängenkodiert, alle Arten von Beschädigung),
ganze Dateien, Zugriff über Index und Animationstabellen (Abschnitt 13); die Datei erklärt das Format jeder Zeilenart
in ihren ersten Zeilen. Pixellisten werden als `T` (transparent), `S` (Schatten) und `[hh]` (Palettenindex in Hex)
geschrieben.

## 13. Animationstabellen

Drei Indexdateien arbeiten zusammen: Ein *Auftragsindex* nennt für jeden Auftrag, wo seine Richtungen im
*Richtungsindex* beginnen; ein Richtungseintrag sagt, wo seine Bilder im *Bildindex* beginnen; die Bilder einer Richtung
sind die Einträge des Bildindex von dort bis zu der Stelle, an der die nächste Richtung (gleich welchen Auftrags)
beginnt. Alle Offsets sind Byte-Offsets in die Tabelle, auf die sie zeigen, und `entry(o)` (= `entry_number(o)` aus
Abschnitt 3.3) macht daraus eine Eintragsnummer: `None`, wenn `o < 20`, sonst `(o - 20) / 4` (abgerundet).

`job_frames(jobs, directions, image_count)` nimmt zwei `Index`-Werte (nur ihre `offsets` werden verwendet) und die
Anzahl der Einträge des Bildindex. Die Funktion liefert für jeden Auftrag (in der Reihenfolge von `jobs.offsets`) eine
Liste von Richtungen, jede eine Liste von Nummern im Bildindex.

Festlegungen (alles Listen ganzer Zahlen; „das kleinste Element größer als `v`“ ist das kleinste Element, das echt größer
als `v` ist):

1. `starts`: die Zahlen `entry(o)` für jedes `o` in `directions.offsets`, für das sie `Some` ist, dazu `image_count`;
   aufsteigend sortiert, Doppelte entfernt.
2. `frames_from(first)`: `next` sei das kleinste Element von `starts` größer als `first`, oder `image_count`, wenn es
   keines gibt. Das Ergebnis ist die Liste `first, first+1, ..., next-1` (leer, wenn `next <= first`).
3. `job_starts`: die Zahlen `entry(o)` für jedes `o` in `jobs.offsets`, für das sie `Some` ist (in beliebiger
   Reihenfolge, Doppelte erlaubt), dazu die Anzahl der Einträge von `directions.offsets`.
4. Für einen Auftrag mit dem Offset `o`: Ist `entry(o)` `None`, hat der Auftrag keine Richtungen (eine leere Liste).
   Sonst sei `first = entry(o)`; `next` sei das kleinste Element von `job_starts` größer als `first` (es gibt immer
   eines, wenn `first` kleiner als die Anzahl der Einträge von `directions.offsets` ist; sonst gilt `next` als diese
   Anzahl). Die Richtungen des Auftrags sind die Einträge `d = first, first+1, ..., min(next, Anzahl der Richtungen) - 1`
   von `directions.offsets` (keine, wenn dieser Bereich leer ist), und für jedes solche `d` mit dem Offset
   `q = directions.offsets[d]`:
   - `q == 0`, oder `entry(q)` ist `None`: eine leere Bilderliste;
   - sonst `frames_from(entry(q))`.

Ergebnisse, die insgesamt mehr als eine Million Zahlen brauchen würden, werden nicht getestet (die Offsets in den
Tabellen sind beliebige 32-Bit-Zahlen, eine unsinnige Tabelle könnte also Milliarden verlangen). Alles andere (Tabellen,
die über das Ende hinauszeigen, wiederholte Offsets, unsortierte Tabellen) folgt aus den obigen Regeln.

### 13.1 Vektoren

Zeilen der Art `jobs` in `gfx.tsv`: Die drei Tabellen sind als durch Kommas getrennte Offsetlisten angegeben, und das
Ergebnis ist `J(<direction>;<direction>...)` je Auftrag, durch Leerzeichen getrennt, jede Richtung eine durch Kommas
getrennte Liste von Zahlen.


## 14. Geländetabellen

Die Landschaft einer Karte ist ein Raster aus Kacheln zu je vier Bytes (Byte 0: Höhe, Byte 1: Geländetyp, Byte 2: Licht
und Flags, Byte 3: Nebel und Flags). Dieser Abschnitt gibt die Konstantentabellen an, die Geländetypen einordnen, und
die Farbe, die eine Kachel auf der kleinen Übersichtskarte hat.

### 14.1 Tabellen

`vectors/terrain.tsv` enthält die Tabellen als durch Kommas getrennte Zahlen, eine Tabelle je Zeile (die ersten Zeilen
der Datei erklären den Aufbau). **Übernimm sie als Konstanten in den Code**, mit genau diesen Namen und Typen:

| Name | Typ | Inhalt |
|---|---|---|
| `TERRAIN_COLORS` | `[[u8; 3]; 256]` | Übersichtsfarbe (Rot, Grün, Blau) jedes Geländetyps |
| `TEXTURE_CLASS` | `[u8; 256]` | Texturklasse jedes Geländetyps |
| `CLASS_PAGE` | `[i8; 256]` | Texturseite jeder Klasse (-1: keine) |
| `TRANSITION_INDEX` | `[u8; 256]` | Übergangsindex jeder Klasse |
| `TEXELS_PER_TILE` | `u32` | `32` |
| `TRANSITIONS` | `&[(u8, u8, [u8; 4])]` | die Liste der Übergänge in der Reihenfolge der Datei: `(pair index, odd index, [four values])` |

Die Zeile `colors` nennt die 768 Zahlen von `TERRAIN_COLORS` Eintrag für Eintrag (Rot, Grün, Blau von Typ 0, dann von
Typ 1, ...). Die Zeile `transitions` nennt sechs Zahlen je Übergang (`pair`, `odd`, dann die vier Werte).

### 14.2 `transition(pair, odd)`

`pair` und `odd` sind Texturklassen (0..255). Es sei `a = TRANSITION_INDEX[pair]` und `b = TRANSITION_INDEX[odd]`.
Das Ergebnis sind die vier Werte des **ersten** Eintrags von `TRANSITIONS`, dessen erste Zahl gleich `a` und dessen
zweite gleich `b` ist, oder `None`, wenn es keinen gibt. (Verglichen werden also die *Indizes*; viele verschiedene
Klassen haben den Index 0.)

### 14.3 `minimap_color(tile)`

`tile` ist `[u8; 4]`. Byte 0 wird nicht verwendet. Rechne mit vorzeichenbehafteten 32-Bit-Zahlen:

1. `c = TERRAIN_COLORS[tile[1]]` (drei Zahlen) und `shade = (tile[2] & 0x0F) * 8 - 64`. Addiere `shade` zu jeder der
   drei Komponenten.
2. Ist `tile[2] & 0x40` gesetzt: `grey = (c0 + c1 + 2 * c2) / 4` mit **Ganzzahldivision, die zur Null hin abschneidet**
   (die Summe kann negativ sein), und alle drei Komponenten werden `grey`.
3. `fog = (tile[3] >> 3) & 7`. Bei `fog == 7` ist das Ergebnis `[9, 9, 9]` (sonst wird nichts berechnet). Bei
   `fog == 0` ändert sich nichts. Sonst wird jede Komponente durch 2 geteilt (wieder zur Null hin abgeschnitten).
4. Jede Komponente wird auf den Bereich `9..=255` begrenzt und als `u8` geliefert.

Die übrigen Bits von `tile[2]` und `tile[3]` (und Byte 0) spielen keine Rolle.

### 14.4 Vektoren

`terrain.tsv` (die Tabellen); `data/terrain-transition.bin` (5 Bytes je Klassenpaar `(pair, odd)`, in der Reihenfolge
`pair * 256 + odd`: ein Byte 1, wenn es einen Eintrag gibt, sonst 0, dann die vier Werte oder vier Nullen);
`data/terrain-minimap.bin` (3 Bytes je Kachel, für jeden Geländetyp 0..255, jeden Wert von Byte 2 und die acht
Nebelwerte; die Reihenfolge ist `((type * 256 + byte2) * 8 + fog) * 3`; Byte 0 und die unteren Bits von Byte 3 der
Kacheln sind mit unabhängigen Werten gefüllt, siehe `tests/terrain.rs`).

## 15. Der Spielordner

`GameFiles` findet die Dateien des Spiels: zuerst lose Dateien in einem Ordner, dann Dateien in bis zu zwei Archiven
(Abschnitt 5), die in diesem Ordner liegen.

### 15.1 `GameFiles::open(root)`

`root` ist ein Ordnerpfad (er muss nicht existieren; `open` gelingt trotzdem: `open` liefert in jedem Fall, den die
Spezifikation abdeckt, `Ok`). Die Funktion sieht nach den zwei Dateinamen `game.lib` und `gfx.lib`, in dieser
Reihenfolge und **genau in dieser Schreibweise**, in `root`. Jede Datei, die sich vollständig lesen lässt **und** die
`Archive::parse` (Abschnitt 5.2) akzeptiert, wird behalten (ihre Bytes bleiben im Speicher); die anderen werden
stillschweigend übergangen. Die behaltenen Archive bleiben in dieser Reihenfolge.

### 15.2 `GameFiles::read(path)`

`path` ist ein Text wie `Gfx\10.gil` oder `Gfx/10.gil`.
1. Ersetze jedes `\` durch `/` und versuche, die Datei mit diesem relativen Namen in `root` zu lesen; gelingt das (eine
   gewöhnliche lesbare Datei), liefere ihren Inhalt. (Ein Ordner dieses Namens zählt nicht: Das Lesen schlägt fehl.) Wie
   Groß- und Kleinschreibung des Namens behandelt wird, bestimmt das Dateisystem des Betriebssystems.
2. Sonst für jedes behaltene Archiv der Reihe nach: Lies es ein und suche den **ursprünglichen** `path` mit `find`
   (Abschnitt 5.3, das beide Schrägstriche akzeptiert und die Groß- und Kleinschreibung ignoriert); wird ein Eintrag
   gefunden und liefert `Archive::read` (Abschnitt 5.4) seinen Inhalt, liefere ihn; sonst gehe zum nächsten Archiv.
3. Sonst `None`.

Nicht festgelegt (nicht getestet): Pfade, die absolut sind oder `..` enthalten; ob ein fehlschlagendes `read` im ersten
Archiv zum zweiten weitergeht (die obige Beschreibung sagt: ja).

### 15.3 Vektoren

`tests/game_files.rs` legt im temporären Verzeichnis Ordner aus den Archiv-Vektordateien von Abschnitt 5 an und prüft
die obigen Regeln.
