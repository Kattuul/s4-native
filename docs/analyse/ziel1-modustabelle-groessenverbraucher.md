# WP3 – Modustabelle und Größenverbraucher

**Deutsch** · [English](ziel1-modustabelle-groessenverbraucher.en.md)

**Evidence-ID:** ZIEL1-WP3-STATIC-001

**Status:** blockiert (Teilbefunde vorhanden)

**Aussagegrenze:** Ausschließlich statische Artefakt-, Instruktions- und Quelltextanalyse. Statische Schreibinstruktionen sind keine beobachteten Laufzeit-Schreibvorgänge. Die REA-/Ghidra-Umgebung war in der WP3-Subsession nicht verfügbar und wurde gemäß Vorgabe nicht repariert; entsprechende Xref-, Byte-Such- und Decompiler-Abdeckung fehlt.

## 1. Quellen und Verfahren

| Quelle | Verwendung | Grenze |
|---|---|---|
| Ziel `extracted/gog/S3.EXE` | SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Vom Hauptagenten (HA) mit `sha256sum` geprüft; Aussagen gelten nur für diesen Stand |
| **HA** – Hauptagenten-Gegenprobe | Lesende `objdump`-, `xxd`-, `grep`-, `sha256sum`- und Git-Aufrufe; Befehle in Abschnitt 7 | Gezielte Stichproben, keine vollständige neue Analyse |
| **SA** – Subsession `ba32e1bc-df0e-4ad9-8275-c7b7abeefc71` | Raw-Suchen, Caller-Listen und objdump-Fenster aus Initialbericht und Addendum | Nicht jeder SA-Befund wurde vom HA reproduziert; das Addendum bestätigt den Blockstatus und die vier HA-Korrekturen |
| **WP1/WP2** | `docs/analyse/ziel1-resolution-registry.md` und `docs/analyse/ziel1-directdraw-scrollmode.md` | Deren Vorbehalte bleiben bestehen, insbesondere EDI-Herkunft, wParam-Zuordnung und unbekannte indirekte Ziele |
| Vorhandene REA-Evidence | `evidence/ziel1-widescreen-phase1/searchbytes-modetable.json` | Nur die dort tatsächlich gesuchte Byte-Sequenz und Abdeckung |

WP2 bleibt unverändert als blockiert dokumentiert. Das neuere Benutzerziel erlaubt die sequenzielle Weiterbearbeitung, ändert aber weder diesen Status noch die vorliegenden Evidence-Grenzen.

## 2. Beobachtet

### 2.1 Aktiv-Modus-Parameterblock und Schreiber

HA las mit `xxd -g4 -c16 -s 0x330ef0 -l 128 S3.EXE` die dateigestützten Anfangswerte. An VA `0x730f08–0x730f40` entsprechen sie dem ersten unten genannten Schreibfall: Modusnummer `1`, Breite `640`, Höhe `480`, BPP `16`, Höhenkopie bei `0x730f1c` und weitere Layout-Werte bis `0x730f40`.

| Selektor bei `0x4c6d70` | Sichtbare Schreibwerte | HA-Quelle / Grenze |
|---|---|---|
| `0` | `0x730f08=1`, `0x730f0c=640`, `0x730f10=480`, `0x730f14=16`, Höhenkopie `0x730f1c=480`; weitere Immediate-Werte in `0x730f18–0x730f40` | HA-objdump `0x4c6d40–0x4c6f60`, Schreibblock `0x4c6d7e–0x4c6e15` |
| `1` | Modusnummer `2`, Breite `800`, Höhe `600`, BPP `16`, Höhenkopie `600`; weitere Immediate-/Registerwerte im selben Feldbereich | HA-objdump desselben Fensters, `0x4c6e18–0x4c6eb3` |
| `2` | Modusnummer `3`, Breite `1024`, Höhe `768`, BPP `16`, Höhenkopie `768`; weitere Immediate-/Registerwerte im selben Feldbereich | HA-objdump desselben Fensters, `0x4c6eb6–0x4c6f47` |
| andere | Sprung zu `0x4c6f51`, dort `ret 4`; im dekodierten Pfad keine Block-Schreibzugriffe | Nur diese Selektordekodierung; keine Aussage über andere Codepfade |

Ein zweites Auswahlfenster enthält drei Blöcke mit Breiten `640`, `800` und `1024`, Calls nach `0x42ce90` bei `0x4c757e`, `0x4c764a` und `0x4c7716` sowie jeweils `0x7dfd44=0xfa` bei `0x4c7583`, `0x4c764f` und `0x4c771b`.

**Wichtige Differenz:** Die beiden Schreiber sind nicht in allen Layout-Feldern identisch. Im 640er-Block schreibt `0x4c6dd9` den Wert `5` nach `0x730f2c`, während `0x4c7546` den Wert `4` dorthin schreibt. Weitere Felder werden in der Auswahlfunktion registerabhängig statt mit denselben Immediate-Werten geschrieben. Das SA-Addendum bestätigte die Abweichung mit Rawbytes und stufte die Pfade ausdrücklich nicht als identische Tabelleneinträge ein. Breite, Höhe und BPP sind in den drei Blöcken gleich; die semantische Bedeutung der übrigen Unterschiede ist offen.

### 2.2 Resolution-, Config- und Argumentkette

| Beobachtung | HA-Quelle | Grenze |
|---|---|---|
| `0x4c6d40` setzt `ecx=0x7a7af0`, ruft `0x49dec0`, schiebt EAX als Argument und ruft `0x4c6d70`. `0x49dec0` liest `[ecx+0x70]`; `0x49ded0` schreibt `[ecx+0x70]` aus `[esp+4]`. | HA-objdump `0x4c6d40–0x4c6f60` und `0x49dec0–0x49dee0` | Statische Kette ab Config-Feld `+0x70`; kein beobachteter Registry- oder Laufzeitwert |
| `0x40b4ac/0x40b4b1` setzt `ecx=0x7a7af0` und ruft `0x40d700`. | HA-objdump `0x40b480–0x40b4c0` | Belegt die Verwendung dieser Objektbasis, nicht sämtliche Objektidentitäten |
| Accessoren: `0x412300` liest `+0x74`, `0x412310` `+0x78`, `0x412320` `+0x7c`, `0x412330` `+0x80`, `0x412340` `+0x84`, `0x412350` `+0x8c`, `0x412360` `+0x90`, `0x412370` `+0x94`. | HA-objdump `0x412300–0x412380` | Nur diese Accessor-Instruktionen; nicht jeder Caller-ecx wurde verifiziert |
| `0x42ca70` liest `0x730f14`, `0x730f10` und `0x730f0c`, pusht `0,0,BPP,Höhe,Breite` und ruft `0x42ce90` bei `0x42ca87`. | HA-objdump `0x42ca70–0x42ca90` | Breite-/Höhe-/BPP-Rollen folgen zusätzlich aus der WP2-Aufrufstellen- und API-Signaturableitung |

HA bestätigte im Konstruktor `0x40d170` folgende Schreibwerte: `+0x70=0`, `+0x74=3`, `+0x78=0`, `+0x7c=5`, `+0x80=1`, `+0x84=1`, `+0x88=0`, `+0x8c=800`, `+0x90=600`, `+0x94=16`.

**Grenze:** Die Gleichheit des Konstruktor-`this` mit `0x7a7af0` ist aus dem Fenster nicht direkt bewiesen und wird daher nur als Ableitung geführt. Die Konstruktorwerte sind außerdem keine beobachteten Laufzeit-Defaults.

### 2.3 Größen- und Config-Verbraucher

| Verbraucher | Beobachtung | Quelle / Grenze |
|---|---|---|
| `0x497d50` | Liest über `0x412350/0x412360/0x412370` die Config-Werte `+0x8c/+0x90/+0x94` und speichert sie in Objektfelder `+0x80/+0x84/+0x88`. Ist die Rückgabe von `0x412290` ungleich `0`, überschreiben `0x497dee/0x497df8` nur Breite und Höhe mit `640/480`. | HA-objdump `0x497d50–0x497e60`; Bedeutung von `0x412290` und weitere Verbraucher offen |
| `0x53ca43–0x53ca70` | Liest nacheinander `+0x78`, `+0x7c` und `+0x80`; nach dem zweiten Lesezugriff folgt `shl eax,2`. Speicherziele sind `0x7dfd80`, `0x7acf84` und `0x7acf80`. | HA-objdump desselben Fensters; semantische Rollen und weitere Consumer offen |
| Init-Pfad | WP2/HA: `0x404e8b–0x404ea8` liest über die Accessoren `+0x8c/+0x90/+0x94`; `0x404ebd` ruft über COM-Vtable `+0x54`. | Aus committed WP2 übernommen; Schreiber und Laufzeitwerte weiter offen |
| Präsentationskontext | WP2/HA: `0x42cdad/0x42cdb3` liest `0x730f10` und `0x730f0c`. | Nur diese Stellen; keine vollständige Verbraucherliste |

### 2.4 ScrollSpeed-Schreibzweig

HA bestätigte mit raw-objdump ab `0x40e17d` und einem `xxd`-Gegencheck die Speicherstelle `0x40e185` für `+0x7c`. Ab `0x40e1ab` lautet der sichtbare Abschnitt:

```text
cmp eax, 1
jge 0x40e1c2
cmp eax, 0xa
jle 0x40e1c2
mov DWORD PTR [ecx+0x7c], 5   ; 0x40e1bb
0x40e1c2:
```

Die Instruktionen und Sprungziele sind beobachtet. Das SA-Addendum bestätigte sie mit Rawbytes und nahm die frühere Clamp-Bezeichnung zurück. Die kontrollflusslogische Bewertung steht in Abschnitt 3; eine Laufzeitwirkung wurde nicht beobachtet. Der ScrollMode-Pfad `0x40e0c5–0x40e0d1` ist ein separater, bereits in WP2 dokumentierter `{0,1}`-Vergleich mit sonst `0`.

### 2.5 EnumDisplayModes-Callback

HA bestätigte im Body `0x5b7810–0x5b7924`:

- Kopien von jeweils `27` Dwords, also `108` Bytes;
- Vektorbasis `context+0x5c` und Einfügeposition `context+0x70`;
- Rückgabewert `1` und `ret 8`;
- kein Breiten-, Höhen- oder BPP-Vergleich im sichtbaren Callback-Body.

Die exakte Version der 108-Byte-Desc-Struktur ist offen. Die Bezeichnung „DDSURFACEDESC2“ wird nicht aus der Größe allein abgeleitet. „Kein Größenfilter“ gilt nur für diesen sichtbaren Body, nicht für die Kopierhilfe `0x5b6c30`, Vektor-Konsumenten oder andere Codepfade; das SA-Addendum übernahm diese Präzisierung.

### 2.6 Begrenzte Tabellen- und Mustersuchen

| Suche | Ergebnis | Zulässige Aussage |
|---|---|---|
| Vorhandene REA-Evidence `ev_f7aa3471d4d50607091d081f25f6156e45fe4778ca41ec169d2d8ff85dfc8d56` | Pattern `20 03 00 00 58 02 00 00 00 04 00 00 00 03 00 00` (800, 600, 1024, 768), `matches=[]`, `complete=true`, `4.120.576` durchsuchte Bytes | Nur diese zusammenhängende Sequenz in den gelisteten geladenen Bereichen; kein Beweis gegen andere Tabellenlayouts |
| SA-Raw-Suchen E1–E4 | Alignierte dword-/word-Paare, Tripel und Sequenzen in beiden Reihenfolgen für elf Auflösungen; einziger berichteter Treffer `[640,480,16]` bei VA `0x730f0c` | Nur die tatsächlich gesuchten Ausrichtungen, Strides und Muster; gepackte oder anders strukturierte Tabellen bleiben möglich |
| SA-Aspect-Suchen | Keine Treffer für die gesuchten 4:3-, 16:9- und 1,6-Float-/Double-Muster; einzelne `0,75`- und `1,5`-Floats bei `0x65a8c0` ohne belegte Zwecksemantik | Bounded Negativbefund, keine allgemeine Abwesenheit von Aspect-Ratio-Berechnungen |

Der SA-Bericht verwarf eine initiale unzuverlässige Suchpipeline und korrigierte einen VA-Rechenfehler vor der Verwendung. Nur die danach als verifiziert beschriebenen `xxd -g4/-g2`-Methoden mit Positivkontrollen werden hier berücksichtigt. Der HA reproduzierte nicht sämtliche SA-Raw-Suchen.

## 3. Abgeleitet – keine Laufzeitbeobachtung

| Ableitung | Grundlage | Verbleibende Grenze |
|---|---|---|
| Die Werte `640/800/1024`, `480/600/768` und `16` sind als Breite, Höhe und BPP interpretierbar. | Schreibstellen, `0x42ca70`-Push-Reihenfolge und WP2-API-Signaturableitung | Keine formale Prototyp- oder Laufzeitbestätigung |
| `0x7a7af0` ist eine zentral verwendete Config-Objektbasis; der Konstruktor `0x40d170` gehört wahrscheinlich zum selben Objektmodell. | Zahlreiche Verwendungen und passende Accessor-/Feldstruktur | Direkte Gleichheit des Konstruktor-`this` mit `0x7a7af0` nicht bewiesen |
| In den konkret dekodierten Selektorpfaden existiert kein vierter Modus-Slot. | `0x405c80` aus WP2, `0x4c6d70` und das Auswahlfenster `0x4c74c0–0x4c7800` | Keine globale Abwesenheit; WP1-Registry-Clamp mit EDI-Vorbehalt und offene Kontexte wie `0x4c6f88` bleiben zu prüfen |
| Ein 1:1-Transfer des S4-Modus-4-Ansatzes ist in den dekodierten S3-Selektorpfaden nicht angelegt. | S4-Quelltext beschreibt einen vierten Slot; in den dekodierten S3-Pfaden wurden nur drei Fälle gefunden | Nur eine hypothesenbegrenzte Strukturähnlichkeit mit beschreibbaren Datenblöcken; keine globale Slot-Abwesenheit und kein S3-Patchnachweis |
| Der ScrollSpeed-Schreibzweig bei `0x40e1bb` ist unter den dekodierten signed Bedingungen unerreichbar: Bei `eax>=1` springt der erste Zweig nach `0x40e1c2`; andernfalls ist `eax<1`, also auch `eax<=10`, und der zweite Zweig springt ebenfalls dorthin. | Raw-objdump und Boolesche Auswertung der beiden Vergleiche | Keine wirksame Clamp-/Default-Wirkung ableiten; Absicht des Codes und etwaige andere Pfade offen |
| Die Differenzen zwischen `0x4c6d70` und dem Auswahlfenster können unterschiedliche Layout-Zustände oder Pfade bedeuten. | Beispielsweise `0x730f2c`: `5` bei `0x4c6dd9` gegen `4` bei `0x4c7546` | Nur als offener Prüfauftrag, keine semantische Erklärung |

## 4. Statischer Datenfluss-Ausschnitt

```text
Config-Basis 0x7a7af0 [HA Verwendung]
  └─> +0x70 lesen via 0x49dec0 [HA]
       └─> 0x4c6d40 -> 0x4c6d70(Selektor) [HA]
            └─> schreibt 0x730f08–0x730f40 [HA statische Writer]
                 ├─> 0x42ca70 liest BPP/Höhe/Breite -> 0x42ce90 [HA]
                 ├─> 0x42cdad/0x42cdb3 liest Höhe/Breite [WP2/HA]
                 └─> weitere Leser laut SA, Vollständigkeit offen

Config +0x8c/+0x90/+0x94 [HA Accessoren]
  ├─> Init 0x404e8b – 0x404ebd [WP2/HA]
  └─> 0x497d50 -> Objekt +0x80/+0x84/+0x88, bedingter 640x480-Override [HA]

EnumDisplayModes-Callback 0x5b7810
  └─> kopiert 108-Byte-Desc-Elemente in Vektor context+0x5c [HA]
       └─> exakte Struct-Version und weitere Filterpfade offen
```

Dies ist kein geschlossener Laufzeit-Call-Graph und kein Patch-Entwurf.

## 5. Offene Punkte

1. REA-/Ghidra-gestützte Xrefs, Byte-Suchen und Decompiler-Abdeckung nach separat geklärter Umgebungsverfügbarkeit.
2. Pitch-Leser (`lPitch`) und vollständige Width/Height/BPP-Verbraucherlisten.
3. Verifikation des `ecx`/Objektkontexts an weiteren Accessor-Callern.
4. Schreiber und Semantik der BSS-Tabelle `0x7acfe0`.
5. Desynchronisierte Region `0x51f6xx` und Objektidentitäten bei `0x410e23`, `0x417d69` und `0x49fbc0`.
6. Kontext des Vergleichs `cmp eax,4` bei `0x4c6f88` nach `call 0x5ff4e0`; keine Modus-Slot-Semantik abgeleitet.
7. Semantik der Layout-Metriken `0x730f18–0x730f40` und der Differenz zwischen den beiden Schreibern.
8. Absicht und tatsächliche Wirkung des ScrollSpeed-Zweigs `0x40e1bb`.
9. Init-Einstieg vor `0x404dc0` und wParam-Stackzuordnung `0x45ccc8` aus WP1/WP2.
10. Weitere ScrollMode-/ScrollSpeed-Consumer jenseits `0x53ca43`.

## 6. Übergabe an WP4 – ohne Patch-Freigabe

WP4 soll insbesondere den Aktiv-Block `0x730f08–0x730f40`, seine Layout-Metriken und die genannten Config-/Objektfelder durch Backbuffer, Viewport, Kamera, HUD, Minimap und Eingabe verfolgen. Die Differenzen zwischen den Schreibern und der 640x480-Override in `0x497d50` sind als Regressionsrisiken zu inventarisieren.

Konkrete Patch-Hypothesen aus dem SA-Bericht werden hier nicht übernommen. Vor einer minimalen Patchstrategie sind WP4, WP5 und das abschließende Coding-Gate erforderlich. Der S4-Quelltext bleibt Referenzhypothese:

- `s3/play/src/main.rs:895` nennt `(640,480)`, `(800,600)`, `(1024,768)`; `:926` schreibt `Resolution`.
- `s4/play/src/display.rs:11-14` (Stand `6e7a020`, seitdem mit dem Siedler-IV-Programm entfernt) beschreibt einen S4-Modus-4-Tabelleneintrag; `:24`, `:27` und `:35` enthalten S4-Modi, Widescreen-Slot und `SIZE_TABLE=0x665b48` für `S4_Main.exe`.
- `s4/host/src/ddraw.rs:30` enthält `set_desired_mode`, `:252` eine weitere Modusliste und `:300` eine 60-Hz-Annahme.

Diese Quelltexte beweisen kein Verhalten der S3.EXE.

## 7. HA-Befehle, Suchgrenzen und Verfahrensoffenlegung

### 7.1 HA-Gegenprobe

Alle HA-Aufrufe waren lesend:

- `sha256sum S3.EXE` und `git status --short --branch` – Hash bestätigt, Git sauber/synchron.
- `xxd -g4 -c16 -s 0x330ef0 -l 128 S3.EXE` – statische Mode-Block-Anfangswerte.
- `objdump -D -Mintel --no-show-raw-insn -j .text --start-address=... --stop-address=... S3.EXE` für `0x4c6d40–0x4c6f60`, `0x42ca70–0x42ca90`, `0x49dec0–0x49dee0`, `0x412300–0x412380`, `0x40d170–0x40d290`, `0x40b480–0x40b4c0`, `0x497d50–0x497e60`, `0x53ca43–0x53ca70`, `0x5b7810–0x5b7960` und `0x4c6f60–0x4c6fd0`.
- Gefiltertes objdump-Fenster `0x4c74c0–0x4c7800` für Mode-Block-Zugriffe und die drei `0x42ce90`-Calls.
- Raw-objdump ab `0x40e17d` und `xxd -g1 -s 0xe1a0 -l 64` für den ScrollSpeed-Zweig.
- `grep -n` auf den in Abschnitt 6 genannten Quelltextstellen.

Objdump-Linearsweep und Fensterstarts können desynchronisieren. Direkte absolute Referenzen erfassen keine registerindirekten oder datentabellenbasierten Zugriffe. BSS-/Laufzeitinhalte sind aus der Datei nicht ableitbar.

### 7.2 SA-Verfahren und Abweichungen

- REA/Ghidra war in der Subsession nicht verfügbar; der Worker veränderte keine Umgebung und reparierte nichts. Das SA-Addendum bestätigte ausdrücklich den Blockstatus.
- Der Initialbericht bestätigt keine Ausführung von S3.EXE, Referenz- oder Projektcode und keine Projektdateiänderungen, legt jedoch Shell-`for`-Schleifen zum Batchen lesender Kommandos trotz der Formulierung „keine Skripte“ offen. Das Addendum meldet demgegenüber einzelne lesende Befehle ohne Schleifen, Skripte, Dateien oder Umgebungsänderungen. Die Pauschalbestätigung des Initialberichts wird wegen der Schleifen nicht als widerspruchsfrei übernommen.
- Der Harness legte zu große Tool-Ausgaben automatisch in Session-Logdateien ab; der Worker schreibt selbst keine Projektdokumentation.
- Die initiale fehlerhafte SA-Suchpipeline und der korrigierte VA-Rechenfehler werden nicht als Evidence verwendet.

Root-`STATUS.md` bleibt unberührt. Diese Dokumentation enthält keinen Patch, keinen generierten Lift-Code, keine Roh-Evidence und keine Logs. Kein Push und keine externe Veröffentlichung.
