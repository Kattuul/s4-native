# WP1 – Resolution-, Registry- und Moduslogik

**Deutsch** · [English](ziel1-resolution-registry.en.md)

**Evidence-ID:** ZIEL1-WP1-STATIC-001

**Status:** teilweise abgeschlossen

**Aussagegrenze:** Ausschließlich statische Artefakt- und Instruktionsanalyse. „Beobachtet“ bedeutet hier Beobachtung am shipped Artifact oder an Ghidra-Metadaten, nicht Laufzeitbeobachtung.

## 1. Untersuchungsgegenstand und Methode

| Merkmal | Feststellung | Quelle / Grenze |
|---|---|---|
| Ziel | `extracted/gog/S3.EXE`, SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Hash-Abgleich aus WP1; Aussagen gelten nur für diesen Stand |
| Methode | REA 7.0.0 / Ghidra 12.2 und begrenzte lesende `objdump -D -Mintel`-Fenster | Kein Spiel-, Projekt- oder Referenzcode ausgeführt; keine Laufzeitinstrumentierung |
| Evidence | `evidence/ziel1-widescreen-phase1/` und die unten genannten Evidence-IDs | Lokale Evidence wird nicht committed; gekürzte Harness-Ausgaben gelten nicht als vollständige Evidence |
| Frontend-Vergleich | `s3/play/src/main.rs:894-926` enthält die Modi `(640,480)`, `(800,600)`, `(1024,768)` und schreibt `Resolution` als DWORD | Nur Quelltext des Frontends, keine S3.EXE-Evidence; Groß-/Kleinschreibung des dortigen Pfads nicht mit der statischen Literalableitung vermischen |
| Abschlussgrenze | TS53 scheiterte vor der Analyse mit `COMMAND_NOT_FOUND` für `procedure_references` | Auf ausdrückliche Benutzerentscheidung wurde WP1 teilweise abgeschlossen; kein korrigierter Ersatzcall |

## 2. Beobachtet

### 2.1 Resolution-Objekt und String-Helfer

| Beobachtung | Quelle | Grenze |
|---|---|---|
| `"Resolution"` liegt bei `0x697188`; gespeicherter String-Xref ist `0x40c5a2`. | `ev_62809acd1df63b17c3b8de0f3f719e894860ee3bd5e800df085fdeff5663eb8c`, `ev_821b2e0f30728b203e3c6523157bd05f5b520af0b7fe07d4c9034eba65bebe7b` | Gespeicherte Xrefs sind keine vollständige Abdeckung indirekter Zugriffe |
| Der 18-Byte-Block bei `0x40c5a0` verwendet `PUSH -1`, `PUSH 0x697188`, `MOV ECX,0x7a7e48`, `CALL 0x401a10` und `RET`. | `ev_5298404ba2dec7e3ba525858b1eaed883e4d2f051e48567566cd37faa5a0df12` | Nur dieser Block; keine Laufzeit-Lebensdauer des Objekts |
| `FUN_00401a10` endet mit `RET 0x8`. Ghidra meldet `__stdcall`, aber mit niedriger Konfidenz und Default-Signatur; der Aufruf bei `0x40c5a0` verwendet zusätzlich ECX als Ziel. | `ev_76bd4335a1949a31aaa8f12bd4f78bf6d1879d5945aa17cd73401cf42d879837`, `ev_5298404ba2dec7e3ba525858b1eaed883e4d2f051e48567566cd37faa5a0df12` | Metadaten und Aufrufstellenbefund werden nicht zu einer bewiesenen Calling Convention vermischt |
| `0x40c590` ist keiner regulären Ghidra-Funktion zugeordnet; der On-the-fly-Kontext zeigt Calls auf `0x40c5a0` und `0x40c5c0`. | `ev_c0cf22b68a1ea20574f51138379f4423c5967895978cca22f50c37564fead08d`, `ev_f852498cf2d367d10c08c0c6eb22057243f12c325406709e73fdc4c523a416ec` | Code-Insel und partielle Caller-Abdeckung; keine eigenständige Calling Convention belegt |
| Für `0x7a7e48` wurden `0x40c5a7` und `0x40c5d0` gemeldet; `0x7a7e4c` wird bei `0x40de13`, `0x40de32` und `0x40f76f` gelesen. | `ev_9160d23ee5f9cfa54c52e1de74f041537ea2d175149ab89ebe511d424e0c4fe4`, `ev_e99519d0f7df1547e95c3929afd260f0d20dffed870ffebbc06cdf8e71d1776f`, `ev_1cdfb057758c96a2fc13983055bff7c2d109ba7182fab73f2c503642b8d1dd83` | Nur gemeldete direkte Stellen; registerrelative und indirekte Zugriffe bleiben offen |

### 2.2 Registry-Pfadbausteine, Lesen und Schreiben

| Beobachtung | Quelle | Grenze |
|---|---|---|
| `0x6959d4` enthält `Software\Bluebyte\Siedler3\1.0`, `0x6959f4` enthält `\General`. Sichtbare Verarbeitungsstellen sind unter anderem `0x40baf2–0x40bafc`, `0x40bb5b–0x40bb69`, `0x40d7b5–0x40d7da` und `0x40f4c6–0x40f4f3`. | `ev_76b90e0a2ad2273b9d64ab667f747a454aef3bbe1a47a6cd514f519c1e119cbe`, `ev_ea5a2cf88026a9cc9ab8c4808354d72fe9bb51a7100bcda6a441e6d27f95d272` | Einzelne Literal- und Datenflussbeobachtungen; noch kein Laufzeitpfad |
| Die Import-Evidence ordnet `0x655018` `RegOpenKeyExA`, `0x655010` `RegCreateKeyExA`, `0x655004` `RegSetValueExA`, `0x655024` `RegQueryValueExA` und `0x6552f4` `SendMessageA` zu. | `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | PE-Importverzeichnis; keine gebundene oder zur Laufzeit tatsächlich aufgelöste Importkette |
| Im Lesepfad folgen `0x40de25 CALL 0x618030`, bei fehlendem Präsenznachweis `0x40de2c JE 0x40dee6`, im Präsenzpfad `0x40deb8 CALL 0x617c40` und `0x40dec0 MOV [ECX+0x70],EAX`. | `ev_f288934400a8bf870d133064dea0d8b274bd8e68d630adc6e6768fbe3f7a7051`, `ev_f9f2115fab39558057ef1f8ff84b2245e5c790b6e081592c4831323c92a8b2aa`, `ev_f40435e7bb48be39a92f20acb9a46714c43dd9dbed58df63363abd502d60a99b`; bounded objdump TS28 `0x40de13–0x40df00` | Statischer Kontrollfluss; `lpType` und Laufzeitwert nicht beobachtet |
| Der Clamp bei `0x40dee6–0x40def4` setzt negative oder zu große Werte auf `0`; `0x40d7ba` setzt EDI auf `2`. | Bounded objdump TS28 `0x40de13–0x40df00` und TS29 `0x40d700–0x40de13`; Funktionskontext `ev_f288934400a8bf870d133064dea0d8b274bd8e68d630adc6e6768fbe3f7a7051` | Ob EDI bis zum Vergleich unverändert bleibt, ist nicht vollständig verfolgt |
| Ein 128-Byte-Read ab `0x7a7af0` war vollständig und durchgehend `00`, einschließlich `0x7a7b60 = 0x7a7af0 + 0x70`. | `ev_76065cfccfc69b5105ef53ed151cbefc77f19457ddb9d02376d028aba74d1cd2` | Statischer Speicherabzug; kein Laufzeit-Default nach früheren Änderungen |
| Im Schreibpfad liest `0x40f76f` das Feld `0x7a7e4c`, `0x40f7f9` lädt `[EDI+0x70]`, und `0x40f80b` ruft `0x618000`. | `ev_1cdfb057758c96a2fc13983055bff7c2d109ba7182fab73f2c503642b8d1dd83`; bounded objdump `FUN_0040f4a0`, Fenster `0x40f4a0–0x40f840` | Statische Kette; kein beobachteter Schreiberfolg |
| `FUN_00618000` enthält `PUSH 0x4`, `PUSH EDX`, `PUSH 0x4`, `PUSH EAX`, `CALL 0x617c80` und `RET 8`; `FUN_00617c80` ruft bei `0x617cbd` über `0x655004` auf. | `ev_f17a9dc009047ecea27b883b9895e2c5196e0ed58689601213f5ba605a186072`, `ev_cb00e04b8d67c1a29579ef960167b26fe227f4d29dd54973dbcb3178e42639e9`, `ev_722b417014ad2e08daf2d0148d6d231bcad3123275511294cbdfddf74128769c`, `ev_453b4bc9ae6e27cc64726c10b649025f64c7f70dca06ce3374b985096d316165` | Parameterrollen folgen erst aus der API-Signatur; Stringhelfer und endgültiger Wertname nicht vollständig verifiziert |

### 2.3 Modusfunktion und Nachrichtspfad

`FUN_00405c80` liest den Selektor aus `[ESP+4]`. Die statische Dekodierung TS42–TS45 zeigte folgende Immediate-Folgen; der einzige erfasste Xref ist der direkte CALL bei `0x45ccc8` (`ev_f605a0b5bf3e03a81e1e22ca9a91a8d307774f72e69557e16f14f0181c1563b2`, Instruktion `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e`).

| Selektor | Sichtbare Immediate-Werte in Ausführungsreihenfolge | Beobachteter unmittelbarer Pfad | Grenze |
|---|---|---|---|
| `0` | `0x1e0` = 480, dann `0x280` = 640 | Indirekter CALL über `+0x54`, danach `0x405d10` mit `0x695f50` | Breite-/Höhenrolle und Call-Signatur offen |
| `1` | `0x258` = 600, dann `0x320` = 800 | Indirekter CALL über `+0x54`, danach `0x405d10` mit `0x695f50` | Breite-/Höhenrolle und Call-Signatur offen |
| `2` | `0x300` = 768, dann `0x400` = 1024; `0x405ca1` ist als `PUSH 0x400` dekodiert | Gemeinsamer Pfad über `+0x54`, danach `0x405d10` mit `0x695f50` | Breite-/Höhenrolle und Call-Signatur offen |
| andere | Kein Größen-Push auf dem sichtbaren Restpfad | Fehlerpfad ab `0x405d02` | Nur sichtbarer Pfad, keine globale Werteabdeckung |

| Beobachtung | Quelle | Grenze |
|---|---|---|
| Sender `0x42ce90`: EDI stammt aus `[ESP+0x80]`, ESI aus ECX; EBP wird bei EDI `0x400` zu `2`, bei EDI `0x320` zu `1`, sonst `0`. Bei `0x42cf40` folgt `PUSH 0x804`, bei `0x42cf46` der CALL über `0x6552f4`. | Bounded objdump TS47 `0x42ce90–0x42d000`; Import `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | Externe EDI-Quelle und Objekt hinter ESI offen; keine Laufzeitwerte |
| Empfänger: `0x45ccc0 MOV EDX,[ESP+0x10]`, `0x45ccc4 MOV ECX,[ECX+8]`, `0x45ccc7 PUSH EDX`, `0x45ccc8 CALL 0x405c80`. | Bounded objdump TS50 `0x45cc90–0x45cd00`; CALL-Instruktion `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e` | Einstieg, Prolog und Netto-Stackdifferenz nicht bewiesen |
| TS52 meldete genau einen Xref `0x45cbf8 → 0x45cc9a`, ohne Referenzart oder Procedure-Kontext. | `ev_20207b7096e5e7e2786ada3caa19dd8a14bc5b1751f417c77b6c37aad1d0c62e` | Eine Adresse allein beweist weder CALL noch JMP noch Funktionseinstieg |

## 3. Abgeleitet – keine Laufzeitbeobachtung

| Ableitung | Grundlage | Verbleibende Grenze |
|---|---|---|
| `0x7a7e48` ist als Resolution-Stringobjekt und `0x7a7e4c` als dessen `+4`-/`_Ptr`-Feld interpretierbar; `0x40c5a0`/`0x40c5d0` als Initialisierung/Abbau. | Objektadressen und Call-Sequenz aus Abschnitt 2.1 | Datenflussinterpretation, keine Laufzeit-Lebensdauer |
| `FUN_00401a10` ist thiscall-artig mit ECX-Ziel und zwei Stackargumenten interpretierbar; Ghidras `__stdcall`-Metadatum ist demgegenüber nur eine Low-Confidence-Default-Angabe. | `RET 0x8`, ECX an der Aufrufstelle und Ghidra-Metadaten | Exakte Calling Convention bleibt offen |
| Aus den Literalbausteinen und ihrer Verkettung folgt statisch `Software\Bluebyte\Siedler3\1.0\General`. `0x80000002` wird API-seitig als HKLM und `0xf003f` als Zugriffsmaske interpretiert. | Abschnitt 2.2; Wrapper `FUN_00616900`/`FUN_006164a0` | Laufzeitpfad, Handle, Öffnungs-/Erzeugungserfolg und Disposition offen |
| Der Lesewert ist ein 4-Byte-Kandidat. Beim Schreiben wird Immediate `4` an der Typ-Position API-seitig als `REG_DWORD` und die andere `4` als Datenlänge interpretiert. | `FUN_00617c40`, `FUN_00618000`, `RegSetValueExA`-Signatur | Gelesener `lpType` und tatsächlicher Registry-Typ bleiben offen |
| Der Fehlendzweig behält den bisherigen Feldwert zunächst und durchläuft danach den Clamp. Der statische Speicherabzug hat den Ausgangswert `0`; die obere Clamp-Schranke ist bei unverändertem EDI `2`. | Kontrollfluss `0x40de2c–0x40def4`, `0x40d7ba`, Null-Read | Laufzeit-Default, Vorbelegung und vollständige EDI-Herkunft offen |
| Die Immediate-Paare sind numerisch mit `640×480`, `800×600` und `1024×768` vereinbar. Als Arbeitshypothese entsprechen Selektor `0/1/2` diesen Modi. | Abschnitt 2.3 | Keine formale Moduszuordnung ohne Breite-/Höhenrollen und Consumer-Signaturen |
| Nach der `SendMessageA`-Signatur lautet die Senderbelegung `hwnd=EAX ([ESI+0xC])`, `Msg=0x804`, `wParam=EBP`, `lParam=0`. | TS47 und Import `0x6552f4` | Ob der Empfänger denselben Pfad verwendet und ob `[ESP+0x10]` dort `wParam`, `lParam` oder ein anderer Slot ist, bleibt offen |

## 4. Offene Punkte

1. Vollständige Caller-/Indirect-Call-Abdeckung für `0x40c590`, `0x40c5a0`, `0x401a10` und die Stringobjekte.
2. Exakte Prototypen der String-, Registry- und Modushelfer.
3. Laufzeit-Registry-Pfad, Key-Handle, Öffnungs-/Schreiberfolg, gelesener `lpType` und tatsächlicher Laufzeitwert.
4. Endgültiger Wertname nach den nicht vollständig analysierten Stringhelfern `0x407a50`/`0x4078a0`.
5. Laufzeit-Default und Vorbelegung von `this+0x70`; vollständige EDI-Herkunft für den Clamp.
6. Breite-/Höhenrollen, konkrete indirekte Consumer und Verbindung des Selektors zu `this+0x70`.
7. Externe EDI-Quelle sowie Bedeutung von ESI/`[ESI+0xC]` im Sender.
8. Empfänger-Einstieg, Prolog, Netto-Stackdifferenz, Calling Convention und tatsächlicher Nachrichtenpfad bei `0x45ccc0`.
9. Referenzart und Procedure-Metadaten für `0x45cbf8 → 0x45cc9a`; TS53 lieferte hierzu keine Analyse.

## 5. Such- und Abdeckungsgrenzen

| Suche / Beobachtung | Ergebnis | Zulässige Aussage |
|---|---|---|
| Xrefs auf `0x7a7b60`, `ev_83f0ce09593b4a15079806899005af20bd9a8c71b8818dfb6c4606142687676e` | Leere Ergebnisliste | Keine von dieser Abfrage gemeldeten direkten Xrefs; kein Beweis gegen registerrelative oder indirekte Zugriffe |
| Exakte Bytes `60 7b 7a 00` in `.text 0x401000–0x654fff`, `ev_cc015bdca195ef38a80e6b4328389ab8e96d19ce0cd0608ed4f111d2b1c055a7` | Keine Treffer, `complete:true`, 2.441.216 Bytes | Nur dieses Muster und dieser Bereich; keine allgemeine Abwesenheit |
| Bytes `f0 7a 7a 00`, `ev_dcdf10ad31b526701a45452fe2dd977e0fc8ea420c905ef7aa278d2265d17546` | `complete:false` mit Cursor | Weder vollständige Trefferliste noch Abwesenheitsaussage |
| Maskierte Load-Suche `8b 40 70` / `ff c0 ff`, `ev_e076a48382f298be5f27dda865025bec10a478bba4af60956f6bdc127d38e1b6` | 65 Kandidaten, `complete:true` | Kandidaten, keine automatisch bestätigten `+0x70`-Zugriffe |
| `PUSH 1024`, `ev_ce6b4b6122790e7eeb6a66ef365df0a18ef1b745ac1774f03ea972156288ebcb`; `PUSH 0x804`, `ev_9121d904a6f6b4864fba7e41227b1bd8b783281579f553a6d560ac93d38ce60b` | 24 beziehungsweise fünf Byte-Kandidaten, jeweils `complete:true` | Byte-Kandidaten keine Instruktions- oder Modussemantik; von den fünf `0x804`-Kandidaten wurde nur `0x42cf40` dekodiert |
| Bounded objdump TS51 `0x45cc00–0x45cca0` | Kein verlässlich zuordenbarer Prolog im Fenster | Kein Beweis gegen einen früheren Prolog |
| TS53 `procedure_references` | `COMMAND_NOT_FOUND`, Returncode `1`, keine Evidence-ID | CLI-Syntaxblockade, kein negativer Target-Befund |

Direkte Xref-Listen enthalten teils keine Referenzarten; synthetische Entry-Point-Referenzen ohne actionable memory sources werden ausgelassen. Negative Suchen werden ausschließlich innerhalb ihrer oben genannten Grenzen bewertet.

## 6. Übergabe an WP2 – nur Prüfaufträge

- `FUN_0040d700`/`this+0x70`: unmittelbare Verbraucher, EDI-Herkunft und Default-Vorbelegung klären.
- `FUN_0040f4a0`/`0x40f80b`: Stringhelfer-Semantik, Wertname und tatsächliche Schreibparameter prüfen.
- `FUN_00405c80`: indirekte Ziele über `+0x54`, `0x405d10` und `0x695f50` sowie Breite-/Höhenrollen und Selektorquelle klären.
- Sender `0x42ce90` und Empfänger `0x45ccc8`: externe EDI-/ESI-Herkunft und Empfänger-Stackoffset als offene Frage weiterreichen.
- Diese Übergabe ist keine DirectDraw-, ScrollMode- oder Modustabellenanalyse und nimmt WP2/WP3 nicht vorweg.

## 7. Hauptagenten-Gegenprobe

- Die vorhandene PE-Importdatei wurde strukturiert mit `jq` gelesen; der Eintrag für `0x6552f4` lautet `name="SendMessageA"`, `hint=532`, `ordinal=null`, `iat_rva=2446068`. Das ergänzt die durch `grep` gekürzte TS48-Ausgabe, ohne einen neuen Provider-Call.
- Die im Subagentenentwurf abgekürzten IDs wurden aus automatischen Harness-Aufzeichnungen vollständig aufgelöst; die Dokumentation verwendet keine abgekürzten Evidence-IDs.
- Vor der Dokumentationserstellung war Git sauber: `main...fork/main [voraus 1]`, keine Diffs. Vorgesehen ist ausschließlich diese neue Dokumentationsdatei; kein Code, keine Roh-Evidence, keine Logs und keine Spielartefakte.
- Root-`STATUS.md` bleibt unberührt. Kein Push und keine externe Veröffentlichung.
