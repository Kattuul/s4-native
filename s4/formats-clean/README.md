# s4-formats-clean

**Deutsch** · [English](README.en.md)

> Übersetzung. Maßgeblich ist das englische Original, weil es das Clean-Room-Verfahren in der ursprünglichen Fassung festhält.

Lese- und Schreibfunktionen für die Datenformate von *Die Siedler IV Gold*, entstanden in einem **Clean-Room-Verfahren**:

| Modul | Aufgabe |
|---|---|
| `cipher`, `compress` | die Schlüsselstrom-Chiffre und der Entpacker (adaptives Huffman + LZ77) |
| `format`, `texts`, `archive` | Dateiköpfe, Indexdateien, Texttabellen, `.lib`-Archive |
| `palette`, `png`, `sound` | Paletten, ein PNG-Schreiber, der WAV-/IMA-ADPCM-Dekoder, Klangbanken |
| `dialogs`, `landscape`, `sprites` | Dialogsätze, Landschaftstexturen, Sprite-Dateien und Animationstabellen |
| `map`, `terrain`, `game_files` | Kartendateien, Geländetabellen, die Suche im Spielordner |

## Entstehung

- Die **Spezifikationsseite** (ein KI-Programmieragent zusammen mit dem Projektinhaber) schrieb `SPEC.md`, die
  Testvektoren in `vectors/` (synthetische Eingabedateien mit den erwarteten Ergebnissen), den Testrahmen in
  `tests/` und die Rümpfe in `src/lib.rs`. Diese Seite hatte die Dateien und den Code des Originalprogramms
  analysiert; die Spezifikation nennt nur Verhalten, Konstanten und Formattabellen: keinen Code, keine
  Funktionsnamen, keine Adressen.
- Die **Implementierungsseite** (ein anderer KI-Programmieragent in einer Sandbox, die nur die Dateien dieser
  Crate zeigte) schrieb den Inhalt der Funktionen in `src/lib.rs` allein aus `SPEC.md` und `vectors/`, nach den
  Regeln in `PROCESS.md`, und protokollierte jede Sitzung in `PROCESS-LOG.md`.
- **Prüfung**: Nach jedem Paket prüfte die Spezifikationsseite das Ergebnis (`REVIEW.md`): die Tests,
  differenzielles Fuzzing gegen eine Referenzimplementierung, die der Implementierer nie gesehen hat, und ein Maß
  für die Token-Ähnlichkeit mit dieser Referenz.

Was unabhängig ist und was nicht: Die *Implementierung* ist unabhängig vom Code des Originalprogramms und von der
Referenzimplementierung. Die *Spezifikation und die Vektoren* sind nicht unabhängig vom Original: Sie beschreiben
dessen Formate, die erwarteten Ausgaben stammen aus einer Referenzimplementierung, die an echten Spieldateien
geprüft wurde, und die Geländetabellen in `vectors/terrain.tsv` sind Konstanten aus dem Spiel. Keine Datei des
Spiels ist enthalten; die Eingaben der Vektoren sind synthetisch. Einzelheiten und Prüfsummen der Dateien stehen
in `vectors/PROVENANCE.md`.

**Verlauf:** Diese Crate wurde in einem eigenen Repository mit getrennten Commits `spec:` und `impl:` entwickelt.
Bei der Veröffentlichung des Projekts wurde der Verlauf zusammengefasst; `PROCESS-LOG.md` und `REVIEW.md` sind der
erhaltene Nachweis des Verfahrens, und die darin genannten Commit-Hashes beziehen sich auf den Verlauf vor der
Veröffentlichung.

```sh
cargo test
```

Das ist eine Darstellung dessen, was getan wurde, keine Rechtsberatung; siehe `docs/LEGAL.md` des Hauptprojekts.
