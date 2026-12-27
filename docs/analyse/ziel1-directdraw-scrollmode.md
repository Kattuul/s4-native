# WP2 – DirectDraw- und ScrollMode-Pfad

**Deutsch** · [English](ziel1-directdraw-scrollmode.en.md)

**Evidence-ID:** ZIEL1-WP2-STATIC-001

**Status:** blockiert (Teilbefunde vorhanden)

**Aussagegrenze:** Ausschließlich statische Artefakt-, Instruktions- und Metadatenanalyse. „Beobachtet“ bedeutet hier eine Beobachtung am Artifact, an vorhandenen Evidence oder an Ghidra-Metadaten, nicht eine Laufzeitbeobachtung. Die Identität des tatsächlichen Framebuffers und mehrere indirekte Call-Ziele sind nicht vollständig aufgelöst.

## 1. Verfahrensstand und Quellen

Der Subagent meldete „teilweise abgeschlossen“. Der Hauptagent stuft WP2 gemäß der ausdrücklichen Projektregel für Modellprovider-, REA- und Ghidra-Fehler als **blockiert** ein: Der Subagent legte einen initialen REA-`provider_unavailable`, nachträgliche prozesslokale Umgebungsänderungen, eine kurzzeitige temporäre Datei und einen widersprüchlichen Python-Einsatz offen. Die vorhandenen Teilbefunde werden mit diesen Grenzen dokumentiert; daraus folgt keine Freigabe für WP3 oder einen Patch. Details stehen in Abschnitt 8.

| Quelle | Verwendung | Grenze |
|---|---|---|
| Ziel `extracted/gog/S3.EXE` | SHA-256 `00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b` | Hash vom Hauptagenten mit `sha256sum` erneut geprüft; Aussagen gelten nur für diesen Stand |
| **HA** – Hauptagenten-Gegenprobe | Lesende `objdump`-, `jq`-, `xxd`-, `sha256sum`- und Git-Aufrufe; Fenster und Ergebnisse in Abschnitt 8 | Stichproben, keine vollständige neue Analyse und keine Laufzeitbeobachtung |
| **SA** – Subagentenbericht `wp2-directdraw`, Turn 2 | Weitere objdump-Fenster, Greps, Raw-Scans und fünf neue REA-Evidence-IDs | Die neuen REA-Records und die behauptete Turn-Chronologie wurden vom Hauptagenten nicht unabhängig geöffnet beziehungsweise bewiesen |
| **WP1** | `docs/analyse/ziel1-resolution-registry.md`, Commit `7ba513004a771f8ae97c66bf26f4c5681f505d95`, und vorhandene lokale Evidence | Übernommene Grenzen aus WP1 bleiben bestehen |
| Vorhandene Evidence | `evidence/ziel1-widescreen-phase1/search-scrollmode.json`, `search-directdraw.json`, `pe-imports-s3exe.json` | Lokal gelesen; Roh-Evidence wird nicht committed |

### Von SA gemeldete neue REA-Evidence-IDs

| Evidence-ID | Gemeldeter Gegenstand | Hauptagenten-Grenze |
|---|---|---|
| `ev_b545adfb200c2ba86c8af4bd95276ce70c1c5418c41f8b50c9b36f6d65ef49dc` | `inspect_native_instruction 0x6971a0`; eine gemeldete DATA-Referenz von `0x40c642` | ID und Referenzabdeckung nur aus SA übernommen; der Push bei `0x40c642` wurde mit HA-objdump bestätigt |
| `ev_4deb3e05b501cdcc8eb1761a19aa7d907e2835bcaa98bbf532a576223aa0d477` | Prozedur `0x405c80`; eingehender Call von `0x45ccc8` | ID nur aus SA; Instruktionsfenster und WP1-Call-Evidence getrennt ausgewiesen |
| `ev_abc5f5b5f90eb52554f2c83a807481c671f8fc8cd1dc012d46902b5fb13bbb53` | Prozedur `0x5bec00` und gemeldete Caller/Data-Referenzen | ID und vollständige Xref-Abdeckung nur aus SA |
| `ev_68b2f3f1f41a1c8df3ec659b0fddedece7f34eaa94e725c99f4346bc18d5d409` | Prozedur `0x5beb90`; eingehender Call von `0x5b6ee0` | ID und Xref-Abdeckung nur aus SA |
| `ev_f0a20015a72bea153f8aa83b4eb4bfc29485a28ebbca7a2a8f9f85749aa92eb3` | `0x40dfef` in Prozedur `0x40d700` | ID und Prozedurzuordnung nur aus SA |

Wiederverwendete WP1-IDs sind insbesondere `ev_97cc8e200c3b23221a01cd747d10bd8fef9848f2592808413f69388cb9d3bc8c` (ScrollMode-String), `ev_13c3e1135b24b438571cb7e8df1f5b991c23a7b2ded04d26af99738b7193df52` (DirectDraw-Stringinventar), `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` (PE-Imports) sowie `ev_f605a0b5bf3e03a81e1e22ca9a91a8d307774f72e69557e16f14f0181c1563b2` und `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e` (Call `0x45ccc8` zu `0x405c80`).

## 2. Beobachtet

### 2.1 ScrollMode

| Beobachtung | Quelle | Grenze |
|---|---|---|
| `ScrollMode` liegt bei `0x6971a0`; SA meldet genau eine Ghidra-DATA-Referenz von `0x40c642`. HA bestätigt dort `push 0x6971a0`. | WP1 `ev_97cc8e200c3b23221a01cd747d10bd8fef9848f2592808413f69388cb9d3bc8c`; SA `ev_b545adfb200c2ba86c8af4bd95276ce70c1c5418c41f8b50c9b36f6d65ef49dc`; HA-objdump `0x40c640–0x40c690` | Die Einzigartigkeit gilt nur für die von SA gemeldete Ghidra-Reference-Manager-Abdeckung, nicht für indirekte Zugriffe |
| Konstruktorregion `0x40c640`: `push -1`, `push 0x6971a0`, `mov ecx,0x7a7e28`, `call 0x401a10`, `ret`; außerdem sind `call 0x61e812` bei `0x40c665` und `jmp 0x401b60` bei `0x40c675` sichtbar. | HA-objdump `0x40c640–0x40c690` | Nur dieser Codebereich; Bedeutung der beiden weiteren Calls, Aufrufer und Laufzeit-Lebensdauer offen |
| SA ordnet `0x40dfef` der Prozedur `0x40d700` zu. HA bestätigt im Lesepfad `call 0x617c40` bei `0x40e094` und `mov [ecx+0x78],eax` bei `0x40e09c`. | SA `ev_f0a20015a72bea153f8aa83b4eb4bfc29485a28ebbca7a2a8f9f85749aa92eb3`; HA-objdump `0x40e090–0x40e0d8` | Vollständige Funktionsgrenzen, Key-Handle, `lpType` und Laufzeitwert offen |
| Bei `0x40e0c2–0x40e0d1` wird der gespeicherte Wert geladen; Werte ungleich `0` und ungleich `1` werden auf `0` gesetzt. | HA-objdump `0x40e090–0x40e0d8` | Nur dieser Clamp-Pfad; keine Laufzeitbeobachtung |

### 2.2 DirectDraw-Erzeugung und dynamische Auflösung

| Beobachtung | Quelle | Grenze |
|---|---|---|
| Die vorhandene PE-Import-Evidence meldet `coverage.status=complete`, acht DLLs, 219 Imports und keine Delay-Imports. HA las die DLL-Namen `_INMM.dll`, `KERNEL32.dll`, `USER32.dll`, `GDI32.dll`, `ole32.dll`, `ADVAPI32.dll`, `SHELL32.dll` und `RPCRT4.dll`; `ddraw.dll`, `dinput.dll` und `dsound.dll` sind darin nicht enthalten. | WP1/SA `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d`; HA-`jq` auf `pe-imports-s3exe.json` | Nur das statische PE-Importverzeichnis; keine Aussage über dynamisches Laden zur Laufzeit |
| HA bestätigt die IAT-Zuordnungen `LoadLibraryA=0x65519c`, `GetProcAddress=0x6551b4`, `CoCreateInstance=0x655384`, `Sleep=0x6550dc` und `SendMessageA=0x6552f4`. | HA-`jq` auf `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | Importnamen und Adressen, keine tatsächlich zur Laufzeit gebundenen Ziele |
| Funktion `0x5beb90`: `LoadLibraryA(0x7a00a8)` bei `0x5beb99`, `GetProcAddress(esi,0x7a0068)` bei `0x5bebbc`, danach `call esi` bei `0x5bebe3` mit zwei aus dem Stack weitergereichten Werten; `ret 8` bei `0x5bebf4`. Die vorhandenen Strings sind `ddraw.dll` und `DirectDrawEnumerateA`. | HA-objdump `0x5beb90–0x5bec50`; HA `xxd -g1 -l 96 -s 0x3a0060 S3.EXE`; WP1 `ev_13c3e1135b24b438571cb7e8df1f5b991c23a7b2ded04d26af99738b7193df52` | Laufzeitziel von `call esi` und genaue Argumentpassung zu `DirectDrawEnumerateA` offen |
| Funktion `0x5bec00`: `CoCreateInstance(0x65a908,0,7,0x65a938,&[this+4])` bei `0x5bec16`, danach indirekter Call über `[obj]+0x48` bei `0x5bec33`; `ret 4`. | HA-objdump `0x5beb90–0x5bec50` | Laufzeit-Erfolg, Interface-Objekt und tatsächliches Vtable-Ziel offen |
| HA las 192 Bytes ab Dateioffset `0x25a900`, einschließlich der Bytes an VA `0x65a908`, `0x65a938` und `0x65a978`. | HA `xxd -g1 -l 192 -s 0x25a900 S3.EXE` | Nur Raw-Bytes; die GUID-Namen werden erst in Abschnitt 3 abgeleitet |
| SA meldet für `DirectDrawCreate` einen Raw-Scan der ganzen Datei in beiden Schreibweisen und UTF-16 ohne Treffer. | Nur SA-Bericht, Abschnitt 2.4 seines Entwurfs | Bounded Negativbefund nur für diese Byte-Suchen; zur Laufzeit konstruierte Strings bleiben möglich. HA wiederholte diesen Scan nicht |

### 2.3 Modus- und Surface-Wrapper

Alle folgenden Calls sind statisch beobachtete indirekte Calls. Die Zuordnung zu DirectDraw-Methoden ist in Abschnitt 3 als Ableitung gekennzeichnet; Laufzeit-Vtable-Inhalte sind unbekannt.

| Funktion | Beobachteter Pfad | Quelle / Grenze |
|---|---|---|
| `0x405c80` | Selektor aus `[ESP+4]`; Selektor `0/1/2` wählt die Immediate-Paare `480,640` / `600,800` / `768,1024` in dieser Push-Reihenfolge; zusätzlich `0x10`, zwei Nullen und Objekt-Pushes; Call über `[Vtable+0x54]`; `ret 4` | HA-objdump `0x405c80–0x405d10`; SA `ev_4deb3e05b501cdcc8eb1761a19aa7d907e2835bcaa98bbf532a576223aa0d477`; keine formale Prototyp- oder Laufzeitbestätigung |
| `0x5bed10` | Vier Stackargumente werden durchgereicht; Call über `[Vtable+0x20]`; Namensstring `0x7a0124`; `ret 0x10` | HA-objdump `0x5bed10–0x5bed70` |
| `0x5bed50` | Call über `[Vtable+0x4c]`; Namensstring `0x7a0144`; `ret` | HA-objdump `0x5bed10–0x5bed70` |
| `0x5bed70` | Ausgabebereich mit 27 Dwords genullt, erstes Dword `0x6c`; Call über `[Vtable+0x30]`; Namensstring `0x7a0168`; `ret 4` | HA-objdump `0x5bed70–0x5bedb0` |
| `0x5bee00` | Zwei Stackargumente durchgereicht; Call über `[Vtable+0x58]`; Namensstring `0x7a01a8`; `ret 8` | HA-objdump `0x5bee00–0x5bee40` |
| `0x5bec80` | Call über `[Vtable+0x18]`; danach QueryInterface über Vtable `+0` mit `0x65a978`; Vergleich mit `0x80004002`; sichtbare Rückgabewerte `1` und `3`; `ret 8` | HA-objdump `0x5bec80–0x5bed10`; genaue Struct-/Interface-Version offen |
| `0x5bf740` | Indirekter Surface-Call über `+0x2c` nach indeksierter Objektadressierung; Sonderwert `0x8876021c` wird nicht an den allgemeinen Fehlerhandler übergeben | HA-objdump `0x5bf710–0x5bf780`; indeksierte Adressierung nicht vollständig zu einem Objektmodell aufgelöst |
| `0x5bedb0` | SA meldet Call über `+0x2c`, zwei Ausgabestrukturen mit `dwSize=0x13c` und Namensstring `0x7a0188` | Nur SA-objdump; HA wiederholte dieses Fenster nicht |

### 2.4 Moduswahl, Initialisierung und Enumeration

| Beobachtung | Quelle | Grenze |
|---|---|---|
| `0x42ce90` liest das erste Stackargument nach Prologrechnung nach EDI; `0x400` wird Selektor `2`, `0x320` Selektor `1`, sonst `0`. Die Funktion ruft `0x5bed70`, vergleicht mehrere Ist-/Sollwerte und ruft bei Unterschied `SendMessageA([esi+0xc],0x804,ebp,0)` bei `0x42cf46`; bei Gleichheit wird `0x698f4c` („GFX: Skipping SetDisplayMode“) protokolliert und der SendMessage-Pfad übersprungen. | HA-objdump `0x42ce90–0x42cf60`; HA `xxd -g1 -l 128 -s 0x298f30 S3.EXE`; Import `ev_8ddd41c2b3c9836ba52bb21bc87405ff0afcfacd392bca800aa72c2a5554427d` | Aufrufer, arg5 und Bedeutung von Byte `[esi+0x7c]` offen; keine Laufzeitwerte |
| WP1 belegt den direkten Call `0x45ccc8 -> 0x405c80`; SA meldet ihn als einzigen eingehenden Call auf `0x405c80`. | WP1 `ev_f605a0b5bf3e03a81e1e22ca9a91a8d307774f72e69557e16f14f0181c1563b2`, `ev_bd458306c70bafb12301f3c3520b99c27723bf97b49318bb84aae9c08a011f5e`; SA `ev_4deb3e05b501cdcc8eb1761a19aa7d907e2835bcaa98bbf532a576223aa0d477` | Empfänger-Prolog und Stackoffset bleiben offen; dadurch ist die semantische `wParam`-Zuordnung nicht geschlossen |
| Init-Region: `SetCooperativeLevel` über `+0x50` mit `0x13` bei `0x404e43`. Danach liefern `0x412370`, `0x412360` und `0x412350` Werte aus `[ecx+0x94]`, `[ecx+0x90]` und `[ecx+0x8c]`; bei `0x404ebd` folgt ein Call über `+0x54` mit zwei Nullen und diesen drei Werten. | HA-objdump `0x404e30–0x404ed0` und `0x412350–0x412380` | Einstieg der Init-Funktion und Schreiber der Config-Felder offen |
| `0x5b6f60` und `0x5b6f90` rufen `0x5bec00` und danach `0x5bed10` mit den sichtbaren Werten `0,0,esi,0x5b7810`. | HA-objdump `0x5b6f60–0x5b6fc0` | Body und Filterlogik des Callbacks `0x5b7810` nicht analysiert |

### 2.5 Präsentation und Surfaces

| Beobachtung | Quelle | Grenze |
|---|---|---|
| In `0x42cd70` führt ein config-abhängiger Zweig bei `0x42ce45` zu `ecx=[esi+0x5f6c0]+4` und `call 0x5bf710`, danach zur Rückkehr bei `0x42ce64`. Andere Zweige erreichen `0x5bee00` mit `(1,0)` und/oder den gemeinsamen Pfad ab `0x42ce09`; dort steht bei `0x42ce2e` der indirekte Call `call [[esi+0x5f6f8]]`. | HA-objdump `0x42cd70–0x42ce40` und `0x42ce40–0x42ce90` | Ziel des indirekten Calls und Objektidentität offen; der Flip-Zweig durchläuft diesen Call nicht |
| Flip-Loop `0x5bf710`: Bei `0x8876021c` folgt `Sleep(0)` und ein Retry. Der anschließende Test `test eax,eax; jne 0x5bf71f` wiederholt auch andere Nichtnull-Rückgaben ohne Sleep; der sichtbare Rücksprung erfolgt bei EAX=`0`. | HA-objdump `0x5bf710–0x5bf780` | Nur dieser Loop; keine Laufzeit-HRESULT-Beobachtung |
| CreateSurface-Caller `0x5bf800`: lokale Struktur mit `dwSize=0x6c`, Flags zunächst `1` und bedingt `0x1001`; acht Dwords werden kopiert, danach `call 0x5bec80` bei `0x5bf860`. | HA-objdump `0x5bf800–0x5bf880` | Pixelformat-Bitmasken und indeksierte Quelladressierung offen |

## 3. Abgeleitet – keine Laufzeitbeobachtung

| Ableitung | Grundlage | Verbleibende Grenze |
|---|---|---|
| Die beobachteten Offsets `+0x18`, `+0x20`, `+0x30`, `+0x48`, `+0x4c`, `+0x50`, `+0x54` und `+0x58` sind mit `CreateSurface`, `EnumDisplayModes`, `GetDisplayMode`, `Initialize`, `RestoreDisplayMode`, `SetCooperativeLevel`, `SetDisplayMode` und `WaitForVerticalBlank` im üblichen IDirectDraw/IDirectDraw2-Layout vereinbar; Surface `+0x2c` mit `Flip`. | Beobachtete Offsets, Namensstrings und GUID-Kontext | Laufzeit-Interface-Version und Vtable-Inhalte unbekannt; Offsets allein beweisen keine Methodensemantik |
| In `0x405c80` ist der letzte Größen-Push `640/800/1024` API-seitig als Breite und der vorherige `480/600/768` als Höhe interpretierbar; `0x10` als 16 BPP. Im Init-Pfad entsprechen `+0x8c`, `+0x90` und `+0x94` dieser Rollenreihenfolge Breite, Höhe, BPP. | Push-Reihenfolge und `SetDisplayMode`-Signatur | Keine formale Prototyp-Bestätigung; Schreiber und Laufzeitwerte der Config-Felder offen |
| `0x65a908` ist als `CLSID_DirectDraw` `{D7B70EE0-4340-11CF-B063-0020AFC2CD35}`, `0x65a938` als `IID_IDirectDraw2` `{B3A6F3E0-2B43-11CF-A2DE-00AA00B93356}` und `0x65a978` als `IID_IDirectDrawSurface3` `{DA044E00-69B2-11D0-A1D5-00AA00B8DFBB}` interpretierbar. | HA-Raw-Bytes plus Abgleich mit bekannten DirectX-GUIDs | Ableitung, keine geladene Laufzeitobjekt-Identität |
| `ScrollMode` ist als Config-Feld `+0x78` mit Wertebereich `{0,1}` und Fehlerwert `0` interpretierbar. | Speicherstelle und Clamp aus Abschnitt 2.1 | Empfängerobjekt, Default vor dem Clamp und Laufzeit-Consumer offen |
| `0x42ce90` enthält einen Modusfilter, der bei unveränderten sichtbaren Parametern `SetDisplayMode` über den Nachrichtenpfad überspringt. | Vergleiche und beide Kontrollflusszweige | Vollständige Parameterbedeutung, Aufrufer und Empfängerzuordnung offen |
| Die Stackrechnung ergibt das Kopierziel `desc+0x48`: Desc wird später als `esp+4` nach den Copy-Pops gebildet; während der Kopie ist das Ziel nach zwei zusätzlichen Pushes `esp+0x54`. `0x6c` und die kopierten 32 Bytes sind mit einer `DDSURFACEDESC`-artigen Struktur und einem enthaltenen Pixelformat vereinbar. | HA-objdump `0x5bf800–0x5bf880` und explizite Stackoffset-Rechnung; korrigiert SA `desc+0x50` | Exakte Struct-Version und Bitmasken offen; keine Laufzeitbestätigung |
| `0x8876021c` wird API-seitig als `DDERR_WASSTILLDRAWING`, `0x80004002` als `E_NOINTERFACE` und `0x13` als Kombination der DirectDraw-Cooperative-Level-Flags interpretiert. | API-Konstantenwissen plus beobachtete Vergleiche | Keine Laufzeitbestätigung |

## 4. Belegter Call-Graph-Ausschnitt und seine Lücken

`[B]` = statisch beobachtet, `[A]` = abgeleitete API-/Objektsemantik, `[O]` = offen.

```text
Moduswahl 0x42ce90 [B]
  ├─> 0x5bed70, COM-Vtable+0x30 [B Call; A GetDisplayMode]
  ├─> sichtbare Parameter gleich: Log 0x698f4c, kein SendMessage [B]
  └─> Unterschied: SendMessageA(hwnd=[esi+0xc], 0x804, ebp, 0) [B]
       └─> 0x45ccc8: direkter Call 0x405c80 [B; O wParam-Stackslot]
            └─> Selektor 0/1/2 -> (640,480)/(800,600)/(1024,768), BPP 16 [B Values; A Rollen]
                 └─> COM-Vtable+0x54 [B Call; A SetDisplayMode; O Laufzeitziel]

Init-Region ab 0x404dc0 [B Fenster; O Funktions-Einstieg]
  ├─> Wrapper/Connect 0x5bec00 [B Call in anderen Pfaden; A COM-Erzeugung]
  │    └─> CoCreateInstance(0x65a908, ..., 0x65a938, ...) [B]
  │         └─> COM-Vtable+0x48 [B Call; A Initialize; O Laufzeitziel]
  ├─> COM-Vtable+0x50 mit 0x13 [B; A SetCooperativeLevel]
  └─> COM-Vtable+0x54 mit Werten aus +0x8c/+0x90/+0x94 [B; A SetDisplayMode]

Geräte-/ModusEnumeration
  ├─> 0x5beb90: LoadLibraryA -> GetProcAddress -> call esi [B; O Laufzeitziel/Args]
  └─> 0x5b6f60/0x5b6f90 -> 0x5bed10, Callback 0x5b7810 [B; O Callback-Body/Filter]

Surface-/Präsentationspfad
  ├─> 0x5bf800 -> 0x5bec80 -> COM-Vtable+0x18 [B; A CreateSurface]
  │    └─> QueryInterface mit 0x65a978 [B; A IID_IDirectDrawSurface3]
  ├─> Flip-Zweig 0x42ce45 -> 0x5bf710 -> 0x5bf740 -> Surface+0x2c [B; A Flip]
  ├─> Nicht-Flip-Zweige -> 0x5bee00 (VBL) und/oder 0x42ce2e [B]
  │    └─> call [[esi+0x5f6f8]] [B Call; O Ziel]
  └─> O: Identität des tatsächlichen Framebuffers und vollständige Objektkette
```

Dies ist ein Ausschnitt bis zu den Surface- und Präsentationsaufrufen, kein vollständig geschlossener Nachweis bis zu einem Laufzeit-Framebuffer.

## 5. Offene Punkte

1. Laufzeitziel von `call esi` bei `0x5bebe3` und Argumentpassung zu `DirectDrawEnumerateA`.
2. Ziel von `call [[esi+0x5f6f8]]` bei `0x42ce2e`.
3. Sämtliche COM-Vtable-Laufzeitziele und tatsächlichen Interface-Versionen.
4. Body des Modus-Enum-Callbacks `0x5b7810`, Modusfilter und auflösungsabhängige Parameter.
5. Pixelformat-Bitmasken und indeksierte Quelladressierung im CreateSurface-Pfad `0x5bf800`.
6. Schreiber von `config+0x8c/+0x90/+0x94`; SA markierte die Region `0x51f6xx` als objdump-desynchronisiert.
7. Einstieg und Caller der Initialisierungsfunktion vor `0x404dc0`.
8. Laufzeit-Consumer von `ScrollMode` (`+0x78`) und `ScrollSpeed` (`+0x7c`).
9. Objektidentität quer über Config-, Display-, Wrapper- und Video-System-Zugriffe.
10. Empfänger-Prolog/Stackoffset bei `0x45ccc0` und dadurch die semantische `wParam`-Zuordnung.
11. Bedeutung von Byte `[this+0x7c]` und arg5 in `0x42ce90`.
12. Vollständige Caller-Abdeckung der von SA gemeldeten direkten Xrefs.

## 6. Such- und Abdeckungsgrenzen

| Suche / Beobachtung | Zulässige Aussage |
|---|---|
| HA-objdump-Fenster in Abschnitten 2 und 8 | Nur die tatsächlich dekodierten Fenster; Linearsweep und Immediate-Dekodierung können desynchronisieren oder indirekte Zugriffe auslassen |
| SA-Volltext-Greps über `.text`, gemeldeter Bereich `0x401000–0x6547f5` | Nur gemeldete Immediate-/direkte Referenzen; keine Vollständigkeit für registerindirekte oder datentabellenbasierte Zugriffe |
| SA-Region `0x51f6c0–0x51f790` | Als prüfbedürftig/desynchronisiert markiert; keine Modustabellen-Semantik daraus abgeleitet |
| REA-/Ghidra-Xrefs | Bilden die jeweilige Reference-Manager-Abdeckung ab; indirekte/computed Referenzen können fehlen |
| SA-Raw-Scan `DirectDrawCreate` | Nur Abwesenheit in den tatsächlich gescannten Byte-Mustern; keine Aussage über zur Laufzeit konstruierte Strings |
| Negative Xref-Aussagen | Nur innerhalb der jeweils genannten Query- und Provider-Grenzen; keine allgemeine Abwesenheit |
| Gesamtes WP2 | Keine neuen Laufzeitaufzeichnungen und keine Laufzeit-Baseline |

## 7. Übergabe an WP3 – derzeit gesperrt

Falls WP3 später ausdrücklich freigegeben wird, sind dies Prüfaufträge, kein Patch-Entwurf:

- Zwei verschiedene `SetDisplayMode`-Pfade beachten: `0x405c80` mit Immediate-Selektorwerten und fester BPP `16` sowie der Init-Pfad bei `0x404ebd` mit `config+0x8c/+0x90/+0x94`.
- Die Immediate-Auswahl in `0x405c80` nicht ohne weitere Evidence als vollständige globale Modustabelle bezeichnen.
- Modusfilter `0x42ce90`, Callback `0x5b7810`, Config-Schreiber und die desynchronisierte Region `0x51f6xx` getrennt untersuchen.
- Pixelformat-Quelle, Surface-/Backbuffer-Objektkette und unbekannte indirekte Ziele nicht als aufgelöst voraussetzen.
- `ScrollMode` und `ScrollSpeed` nicht ändern; ihre Laufzeit-Consumer sind offen.
- Wegen des Status **blockiert** und der offengelegten Verfahrensabweichungen darf WP3 nicht allein aufgrund dieses Dokuments gestartet werden.

## 8. Hauptagenten-Gegenprobe und Verfahrensabweichungen

### 8.1 Korrekturen am SA-Entwurf

1. In `0x405c80` wird die Höhe **vor** der Breite gepusht; „Breite zuerst gepusht“ ist falsch.
2. Die 32-Byte-Kopie in `0x5bf800` landet nach der HA-Stackrechnung bei `desc+0x48`, nicht `desc+0x50`.
3. Der Flip-Loop wiederholt auch andere Nichtnull-Rückgaben; `Sleep(0)` ist nur für `0x8876021c` sichtbar.
4. Der Flip-Zweig bei `0x42ce45` kehrt zurück, bevor der indirekte Call bei `0x42ce2e` erreicht würde; dieser Call ist nicht ausnahmslos allen Präsentationspfaden nachgeordnet.
5. Der direkte Call `0x45ccc8 -> 0x405c80` ist belegt, aber die semantische Kette `wParam -> Selektor` bleibt wegen des offenen Empfänger-Stackoffsets ungeschlossen.
6. Der frühere lokale Wiederherstellungspunkt „keine WP2-Evidence“ ist nach SA-Angabe zu korrigieren: Analyseergebnisse sollen bereits vor dem Modellprovider-404 entstanden sein. Diese Chronologie ist eine SA-Angabe, kein unabhängig bewiesener HA-Befund.

### 8.2 HA-Befehle und Beobachtungen

Alle Aufrufe waren lesend und auf das oben identifizierte Artifact beziehungsweise vorhandene Evidence bezogen:

- `sha256sum S3.EXE` – erwarteter Hash bestätigt.
- `git status --short --branch`, `git diff --check` – vor der Dokumenterstellung sauber, `main...fork/main [voraus 2]`.
- `jq` auf `pe-imports-s3exe.json` – Coverage `complete`, acht DLLs, 219 Imports, keine Delay-Imports; DLL-Namen und die in Abschnitt 2.2 genannten IAT-Zuordnungen gelesen.
- `xxd -g1 -l 192 -s 0x25a900 S3.EXE` – GUID-Rohbytes gelesen; `xxd -g1 -l 96 -s 0x3a0060 S3.EXE` – Strings `DirectDrawEnumerateA` und `ddraw.dll` gelesen; `xxd -g1 -l 128 -s 0x298f30 S3.EXE` – GFX-Strings gelesen.
- `objdump -D -Mintel --no-show-raw-insn -j .text --start-address=... --stop-address=... S3.EXE` für die Fenster `0x405c80–0x405d10`, `0x5beb90–0x5bec50`, `0x404e30–0x404ed0`, `0x42ce90–0x42cf60`, `0x412350–0x412380`, `0x5bed70–0x5bedb0`, `0x40c640–0x40c690`, `0x40e090–0x40e0d8`, `0x42cd70–0x42ce40`, `0x42ce40–0x42ce90`, `0x5bf710–0x5bf780`, `0x5bf800–0x5bf880`, `0x5bec80–0x5bed10`, `0x5bed10–0x5bed70`, `0x5bee00–0x5bee40` und `0x5b6f60–0x5b6fc0`.

Die HA-Gegenprobe reproduziert nicht jede SA-Suche und öffnet nicht die fünf neuen REA-Records. Entsprechend sind HA-, SA- und WP1-Quellen in diesem Dokument getrennt.

### 8.3 Vom Subagenten offengelegte Abweichungen

1. **REA-Fehler und Umgebung:** Ein initialer Aufruf scheiterte mit `provider_unavailable` (`GHIDRA_INSTALL_DIR is not set`). SA setzte danach nur prozesslokal `GHIDRA_INSTALL_DIR`, `JAVA_HOME` und PATH-Präfixe und führte die Analyse fort. SA meldet, keine `REA_*`-Variable und insbesondere `REA_GHIDRA_CHECKPOINT_DIR` verändert zu haben; die vorhandene Evidence meldet weiterhin deaktivierte Checkpoints. Die nachträgliche Umgebungsänderung war nicht ausdrücklich freigegeben und ist ein Grund für den Blockstatus.
2. **Temporäre Datei:** `/tmp/wp2-timings.txt` wurde durch eine stderr-Umleitung kurzzeitig angelegt und laut SA sofort gelöscht. Das widerspricht der strikten Read-only-Vorgabe, auch wenn keine Projektdatei betroffen war.
3. **Python und Bestätigung:** SA verwendete Python zur Kürzung der Terminalanzeige, bestätigt aber gleichzeitig pauschal „keine Skripte“. Diese Bestätigung ist daher nicht widerspruchsfrei und wird nicht ungeprüft übernommen.
4. **Tool-interne Verzeichnisse:** SA meldet REA-eigene ephemere `/tmp/rea-ghidra-*`-Verzeichnisse als Teil des statischen Analysebetriebs. Der Hauptagent hat deren Inhalt nicht unabhängig geprüft.
5. **Keine Zielausführung:** SA bestätigt, S3.EXE nicht gestartet und keinen Referenzcode ausgeführt zu haben. Der Hauptagent selbst führte ebenfalls nur die in Abschnitt 8.2 genannten lesenden Inspektionen aus; aus der widersprüchlichen SA-Bestätigung wird dennoch keine weitergehende pauschale Unbedenklichkeitsbescheinigung abgeleitet.

Root-`STATUS.md` bleibt unberührt. Diese Dokumentation enthält keinen Patch, keinen generierten Lift-Code, keine Roh-Evidence und keine Logs. Kein Push und keine externe Veröffentlichung.
