# Verfahren (vor dem Schreiben von Code lesen)

**Deutsch** · [English](PROCESS.en.md)

> Übersetzung. Maßgeblich ist das englische Original, weil danach gearbeitet wurde.

Dieses Repository ist die **Implementierungsseite** eines Clean-Room-Verfahrens. Sinn des Verfahrens ist, dass der
hier geschriebene Code unabhängig vom Code jedes Originalprogramms ist. Diese Regeln sind das Verfahren.

## Du darfst verwenden

- Die Dateien in diesem Repository: `SPEC.md`, `vectors/`, `tests/`, `src/lib.rs`, diese Datei.
- Allgemeinwissen und die Dokumentation der Rust-Standardbibliothek.
- Allgemeine Algorithmen in ihrer Lehrbuchform (LFSRs, Huffman-Kodierung, LZ77).

## Du darfst nicht verwenden

- Dekompilierten, disassemblierten oder anderweitig zurückgewonnenen Code des Originalprogramms oder seiner
  Bibliotheken sowie jeden daraus abgeleiteten Text (Funktionsnamen, Adressen, Pseudocode).
- Jede andere Implementierung dieser beiden Grundbausteine *für die Daten dieses Spiels*: öffentliche
  Nachbau- oder Modding-Projekte zum Spiel, ihre Repositorys, Forks oder Ausschnitte daraus. Suche nicht danach.
- Das Originalprogramm oder seine Datendateien. Du bekommst sie nicht und darfst nicht danach suchen.
- Netzwerkzugriff, außer um Rust-Dokumentation zu lesen. Füge keine Abhängigkeiten hinzu; es werden keine gebraucht.

Wenn du einen Teil der Spezifikation als etwas wiedererkennst, das du anderswo im Zusammenhang mit diesem Spiel
gesehen hast, schreibe das in `QUESTIONS.md` und nutze diese Erinnerung nicht.

## Wenn etwas unklar ist oder ein Vektor fehlschlägt

Rate nicht anhand fremder Quellen. Schreibe die Frage (und den Namen des fehlschlagenden Vektors) in
`QUESTIONS.md` und halte an dieser Stelle an. Die Spezifikationsseite antwortet, indem sie `SPEC.md` berichtigt
oder Vektoren ergänzt; solche Commits beginnen mit `spec:`. Deine Commits beginnen mit `impl:`.

## Protokoll

Führe `PROCESS-LOG.md`: für jede Arbeitssitzung das Datum, welche Dateien dieses Repositorys du gelesen hast, und
eine Zeile, die bestätigt, dass du nichts aus der Liste „Du darfst nicht verwenden“ benutzt hast (oder was du
stattdessen getan hast). Dieses Protokoll ist der Nachweis, dass das Verfahren eingehalten wurde.

## Fertig, wenn

`cargo test` besteht und weder unsicherer Code noch `unimplemented!` übrig ist.
