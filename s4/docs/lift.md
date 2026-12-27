# Der Lifter (`tools/lift`) und sein Nachweis

**Deutsch** · [English](lift.en.md)

Strategie (nach einem Blick darauf, wie andere Dekompilierungen vorgingen: übereinstimmende Dekompilierungen wie
SM64/LEGO Island, wörtliche Rekompilierer wie N64Recomp/XenonRecomp und der Ansatz von OpenRCT2, im laufenden Original
eine Prozedur nach der anderen zu ersetzen): **jede Funktion wörtlich nach Rust liften und das Spiel auf dem Ergebnis
ausführen**, wie es die wörtlichen Rekompilierer tun. (Ein früherer Plan, Funktionen einzeln durch von Hand geschriebene
Portierungen zu ersetzen, wurde aufgegeben, siehe `docs/LEGAL.md`.) Der geliftete Code ist von den Binärdateien des Spiels
abgeleitet, wird deshalb lokal erzeugt (`tools/lift_s3.sh`) und nie committet (`s3/lifted/*/src/` wird ignoriert).

Die Ergebnisse unten stammen aus dem ursprünglichen Projekt und wurden mit Die Siedler IV gemessen, dessen Programm nicht mehr in diesem
Repository liegt. Mit Die Siedler III wurden sie nicht wiederholt.

## Bestandteile
| | |
|---|---|
| `tools/lift` | Decoder iced-x86, Ermittlung des Kontrollflusses je Funktion (einschließlich Sprungtabellen), Rust-Erzeuger. Eine Rust-Funktion je Originalfunktion, `loop { match pc { block => ... } }` über fortlaufende Blocknummern (Sprungziele werden zu Indizes, eine enge Schleife zahlt also nicht bei jedem Sprung eine Kette von Adressvergleichen; eine Funktion, deren Kontrollfluss sich neben einer Lücke nicht abbilden lässt, behält Adressen), Register und Flags in lokalen Variablen, Speicher/Stack/x87 über `s4-x86`. `lift cases` schreibt die Konformitätsfälle. |
| `s4/x86` (`s4-x86`) | Laufzeit: `alu` (Ganzzahloperationen mit exakten Flags), `Fpu` (x87-Registerstapel, TOP, Tags, Status- und Steuerwort, C1/PE/IE/ZE), `mmx`, `string`-Operationen, `Mem` (flacher 32-Bit-Adressraum an einem Basiszeiger), `native` (nur Wine: ruft nicht gelifteten Code, also Funktionen des Originals und System-DLLs, auf dem emulierten Stack auf; führt einzelne Befehle auf der CPU aus). |
| `s4/x87` (`s4-x87`) | Die x87-Arithmetik in Software (64-Bit-Mantisse, alle Rundungs- und Genauigkeitsmodi, Quadratwurzel, NaN-Nutzdaten, Status jeder Rundung). In `tests/x87.rs` gegen die Hardware geprüft. |
| `s3/lifted/<module>` | Erzeugte Crates (`tools/lift_s3.sh`): `s3main` mit seinen 64 Teilen und `ir50`. |

Aufrufe aus geliftetem Code an alles, was nicht geliftet ist, gehen über `Cpu::call(addr)`: zuerst die gelifteten Dispatcher,
dann der Rückfallweg (die native Brücke unter Wine, Shims im nativen Programm).

## Nachweis, dass der Lifter richtig arbeitet
1. **Konformität der Befehle** (`tools/test_x86.sh`, Crate `s4-x86test`): Jede unterschiedliche
   Befehlsform, die im Code des Spiels vorkommt (damals S4_Main.exe und ihre DLLs, etwa 7.000
   Formen: Register, Adressierungsart, Klasse der Direktwerte), läuft auf dem Prozessor (unter Wine) und als
   gelifteter Code, ausgehend von denselben zufälligen Registern, Flags, Speicherinhalten und x87-Zuständen; Register, definierte
   Flags, Speicher, x87-Register/Tags/TOP/Bedingungscodes/IE/PE/SF/ZE müssen gleich sein
   (480.000 Läufe je Durchgang). Bewusst ausgenommen und hier aufgeführt:
   * Flags, die laut Handbüchern undefiniert sind (auch OF bei Verschiebungen und Rotationen um mehrere Bits);
   * Divisionsfehler (der geliftete Code löst eine Panic aus, wo die CPU einen Fehler meldet);
   * x87-Werte außerhalb des normalen erweiterten Bereichs (denormale Zahlen, Überlauf und Unterlauf lösen eine Panic mit
     `x87:` aus, statt zu raten) und die Ausnahme-Flags OE/UE/DE;
   * Formen, die im echten Code des Spiels nicht vorkommen (Laden von Segmentregistern, Ein-/Ausgabe, BCD, 16-Bit-push/pop, `enter`,
     `xlat`): `lift cases` führt sie in `cases.rs.unsupported.txt` auf;
   * transzendente x87-Befehle, `fprem`, `fscale`, `frndint`: Nur die CRT-Bibliotheken verwenden sie
     (`MSVCRT.DLL`), nicht der Code des Spiels.
2. **Funktionsebene** (Test inzwischen mit der Crate entfernt): geliftete Funktion gegen originale DLL auf
   zufälligen Eingaben (bisher die Dreiecksauswahl).
3. **Ganzes Bild** (Werkzeug nicht mehr im Verzeichnisbaum): Der Backbuffer wird überschrieben, dann führen
   *alle 342 gelifteten Funktionen der GfxEngine* `RenderFrame` aus; das Bild mit 800x600 gleicht dem des
   Originals Pixel für Pixel.

## Bekannte Grenzen
* Der geliftete Code braucht das Modul an seiner bevorzugten Basisadresse.
* (Veraltete Hinweise entfernt: Strukturierte Ausnahmen, `setjmp`/`longjmp`, `cpuid` und das
  Ablegen der Segmentregister werden inzwischen behandelt; siehe `docs/ARCHITECTURE.md` und `s4/docs/host.md`.)
* Die Konformitätsfälle decken die Befehlsformen der Module ab, aus denen sie erzeugt wurden; wie ein weiteres Modul
  geprüft wird, steht in `docs/TESTING.md`.
