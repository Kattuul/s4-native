# Ziel 2 – Bestandsaufnahme der heutigen Steuerung

**Deutsch** · [English](ziel2-eingabe-bestandsaufnahme.en.md)

**Evidence-ID:** ZIEL2-EINGABE-STATIC-001 (Vorschlag, noch nicht in `EVIDENZREGISTER.md` eingetragen)

**Stand:** Commit `56f3be4`, 2026-12-23

**Aussagegrenze:** Quelltextlektüre, ergänzt um einen kurzen manuellen Spieltest am selben Tag (Abschnitt 6.1). Alles ohne Kennzeichen **[T]** ist nicht am Spiel geprüft. Kein Code wurde geändert.

| Kennzeichen | Bedeutung |
|---|---|
| **[B]** belegt | Steht so im Quelltext, Fundstelle angegeben. Beschreibt, was der Host *liefert*, nicht, was das Spiel daraus macht. |
| **[D]** dokumentiert | Behauptung in README, Doku oder Codekommentar, hier nicht nachgeprüft. |
| **[E]** extern | Angabe einer Website, am Spiel nicht geprüft. |
| **[T]** getestet | Im Spieltest beobachtet oder im Protokoll dieses Tests gezählt (Abschnitt 6.1). Gilt nur für diesen Lauf. |
| **[V]** vermutet | Eigene Schlussfolgerung. |

Kurzformen: `main.rs` = `s3/play/src/main.rs`, `keys.rs` = `s3/play/src/keys.rs`, `user32.rs`/`dinput.rs` = `s4/host/src/…`. SDL-Aussagen beziehen sich auf den Quelltext von SDL 3.4.18, der Version der Crate in `Cargo.lock`. Wird gegen eine System-SDL gelinkt, kann deren Version abweichen.

## 1. Ergebnis

1. Das Frontend kennt fast keine Spielfunktionen. Es übersetzt Tasten und Maus in Windows-Eingaben. Welche Taste welche Funktion auslöst, entscheidet `S3.EXE`. Eine vollständige Funktionsbelegung lässt sich aus dem Repository deshalb **nicht** belegen.
2. Selbst belegt das Frontend nur Alt+Enter für Vollbild. Dazu behandelt es die rechte Maustaste besonders, weil daran die Kamera hängt.
3. Alle Tasten und Mausereignisse laufen durch `App::handle` (`main.rs:277-404`). Dort kann eine optionale Umbelegung ansetzen, ohne das Spiel zu verändern.
4. Es gibt vier Abweichungen vom Verhalten unter Windows, die vor einer Umbelegung am Spiel geprüft werden sollten (Abschnitt 5). Y und Z kommen auf deutschen Tastaturen als Tastendruck vertauscht an. Beim Statistik-Menü stört das nicht, weil im Test beide Tasten es öffneten.
5. Mausrad und mittlere Taste kommen beim Spiel an, lösten im Test aber nichts aus. Sie sind damit die besten Kandidaten für neue Funktionen.

## 2. Eingabeweg

```text
Gerät → SDL3 → Hauptschleife (main.rs:962-977) → App::handle (main.rs:277)
   ├─ Zustand:    set_key / set_cursor / add_mouse_delta   (user32.rs:104, 115, 123)
   └─ Nachricht:  post_message → Warteschlange             (user32.rs:85)

S3.EXE (eigener Thread) kann lesen über
   ├─ GetMessageA / PeekMessageA → DispatchMessageA → Fensterprozedur (user32.rs:379-385)
   ├─ GetAsyncKeyState / GetKeyState / GetCursorPos                   (user32.rs:403-410)
   └─ DirectInput: GetDeviceState / GetDeviceData                     (dinput.rs:126, 164)
```

| Schritt | Befund | Art |
|---|---|---|
| Abholen | Das Frontend wartet höchstens 4 ms auf SDL-Ereignisse und arbeitet dann alle wartenden ab (`main.rs:964-971`). | [B] |
| Zwei Wege | Jede Taste setzt sowohl den Tastenzustand als auch eine Nachricht ab (`main.rs:366`, `379`). Eine Umbelegung muss beide gleich behandeln. | [B] |
| DirectInput | Bildet seine Daten aus denselben Zustandstabellen (`dinput.rs:126-240`). Es ist kein getrenntes Gerät. | [B] |
| Was S3 nutzt | Laut Kommentaren liest die Rechtszieh-Kamera von S3 den DirectInput-Puffer, je zwei Ereignisse, ausgelöst durch `WM_MOUSEMOVE` (`dinput.rs:162-163`, `main.rs:307`). | [D] |
| Import | `dinput.dll` fehlt im statischen Importverzeichnis der EXE (`docs/analyse/ziel1-directdraw-scrollmode.md`, Abschnitt 2.2). Das spricht für Laden zur Laufzeit. | [D] / [V] |
| Text | `TranslateMessage` tut nichts (`user32.rs:381`). `WM_CHAR` erzeugt das Frontend selbst, aus SDL-Textereignissen (`main.rs:389-399`). Ohne Textereignisse greift ein Ersatz mit US-Zeichensetzung (`main.rs:94-105`, `453-462`). | [B] |
| Mausposition | Fensterkoordinaten werden in Spielpixel umgerechnet, Ränder und Filterfaktor eingerechnet, und auf das Spielbild begrenzt (`main.rs:289-329`). | [B] |
| Fokusverlust | Gehaltene Maustasten sowie Umschalt, Strg und Alt werden losgelassen (`main.rs:223-239`, `287`). Für übrige Tasten sendet SDL selbst Loslassen-Ereignisse (`SDL_keyboard.c:224`, `348-351`). | [B] |

## 3. Belegung

### 3.1 Im Code belegt: Maus

| Eingabe | Was das Spiel erhält | Fundstelle | Wirkung im Spiel |
|---|---|---|---|
| Bewegen | `WM_MOUSEMOVE`, Cursorposition | `main.rs:328-329` | Zeiger |
| Links | `WM_LBUTTONDOWN/UP`, VK `0x01` | `main.rs:334` | offen; [E] auswählen |
| Rechts | `WM_RBUTTONDOWN/UP`, VK `0x02` | `main.rs:335` | offen; [E] Einheiten schicken |
| Rechts halten und ziehen | Zeiger wird gefangen, Cursor steht, Bewegung geht als DirectInput-Differenz plus `WM_MOUSEMOVE` ans Spiel | `main.rs:242-258`, `300-312`, `346-348` | [D] Kamera (`main.rs:241`) |
| Mitte | `WM_MBUTTONDOWN/UP`, VK `0x04` | `main.rs:336` | [T] keine beobachtet |
| Rad senkrecht | `WM_MOUSEWHEEL`, 120 je Raste, Bruchteile möglich | `main.rs:353-358` | [T] keine beobachtet |
| Rad waagerecht | nichts, `wheel.x` wird nicht gelesen | `main.rs:354` | keine |
| Seitentasten 4, 5 | nichts, verworfen | `main.rs:337` | keine |
| Doppelklick | zwei normale Klicks, kein `WM_LBUTTONDBLCLK` | `main.rs:331-352` | offen |
| Zeiger am Bildrand | normale Position | `main.rs:324` | [D] Scrollen nur bei `ScrollMode` = 1, Standard laut README aus (`s3/README.md:45-46`) |

Umschalt und Strg stehen auch in den Maus-Nachrichten (`main.rs:212-214`). Alt ist nur über den Tastenzustand sichtbar.

### 3.2 Im Code belegt: Tastatur

Die Zuordnung folgt der **Position** der Taste auf einer US-Tastatur, nicht ihrer Beschriftung (`main.rs:361-365`, `keys.rs:3-104`).

| Tasten (US-Position) | Windows-Code (VK) | DirectInput-Code | `keys.rs` | Besonderheit |
|---|---|---|---|---|
| A–Z | `0x41`–`0x5A` | vorhanden | 5–30 | auf QWERTZ Y und Z vertauscht |
| 1–9, 0 | `0x31`–`0x39`, `0x30` | 2–10, 11 | 31–40 | |
| Enter, Ziffernblock-Enter | `0x0D` | 28 | 41, 85 | nicht unterscheidbar; zusätzlich `WM_CHAR` |
| Escape, Rücktaste, Tab | `0x1B`, `0x08`, `0x09` | 1, 14, 15 | 42–44 | zusätzlich `WM_CHAR` (`main.rs:381-383`) |
| Leertaste | `0x20` | 57 | 45 | |
| `-` `=` `[` `]` `\` | `0xBD` `0xBB` `0xDB` `0xDD` `0xDC` | 12, 13, 26, 27, 43 | 46–50 | auf QWERTZ ß, ´, Ü, + und # |
| `;` `'` `` ` `` `,` `.` `/` | `0xBA` `0xDE` `0xC0` `0xBC` `0xBE` `0xBF` | 39, 40, 41, 51–53 | 51–56 | auf QWERTZ Ö, Ä, ^, Komma, Punkt, - |
| Feststelltaste | `0x14` | 58 | 57 | |
| F1–F12 | `0x70`–`0x7B` | 59–68, 87, 88 | 58–69 | |
| Pause | `0x13` | **keiner** | 70 | |
| Einfg, Pos1, Bild auf, Entf, Ende, Bild ab | `0x2D` `0x24` `0x21` `0x2E` `0x23` `0x22` | 210, 199, 201, 211, 207, 209 | 71–76 | |
| Rechts, Links, Runter, Hoch | `0x27` `0x25` `0x28` `0x26` | 205, 203, 208, 200 | 77–80 | |
| Ziffernblock `/` `*` `-` `+` `1`–`9` `0` `.` | `0x6F` `0x6A` `0x6D` `0x6B` `0x61`–`0x69` `0x60` `0x6E` | **keiner** | 81–84, 86–96 | immer Ziffern, auch ohne Num-Lock |
| Strg, Umschalt, Alt (links und rechts) | `0x11` `0x10` `0x12` | 29, 42, 56 | 97–102 | links und rechts nicht unterscheidbar; AltGr zählt als Alt |

Ohne Zuordnung im Haupt- und Ziffernblock: Druck, Rollen, Num-Lock, die Taste `< > |`, Menütaste und die Super-Tasten. `< > |` kann trotzdem als Zeichen (`WM_CHAR`) ankommen.

### 3.3 Eigene Belegung des Frontends

| Eingabe | Funktion | Fundstelle |
|---|---|---|
| Alt+Enter | Vollbild und Fenster wechseln. Der Tastendruck geht zusätzlich als `WM_KEYDOWN` ans Spiel. | `main.rs:373-379` |
| Fenster schließen | `WM_CLOSE` ans Spiel | `main.rs:284-286` |

### 3.4 Funktionen laut externen Quellen, nicht am Spiel geprüft

**Alles hier ist [E]** und dient als Prüfliste. Quellen: [SW] [StrategyWiki](https://strategywiki.org/wiki/The_Settlers_III/Controls), [MGW] [Magic Game World](https://www.magicgameworld.com/the-settlers-3-pc-controls-hotkeys/), [MP] [Mogelpower-Keycard](https://www.mogelpower.de/keycards/Die_Siedler_3_Keycard.pdf). Von [MP] lag nur ein maschinell ausgelesener Text vor, dessen Buchstabenzuordnung unklar war.

| Eingabe | Funktion | Quelle |
|---|---|---|
| Q, W, E, R | Baumenüs: Rohstoffe, Nahrung, Militär, Siedlung | SW, MGW |
| A, S, D, F | Warenmenüs: Übersicht, Werkzeuge/Waffen, Verteilung, Transport | SW, MGW |
| Z **oder** Y, X, C, V | Siedlermenüs: Statistik, Berufe, Rekrutierung, Produktion | SW (MGW nennt nur Z) |
| P | Pause | SW, MGW, MP |
| T | Spielzeit anzeigen | SW |
| F1, F2, F3 | 640×480, 800×600, 1024×768 | SW, MGW, MP |
| F5, F6, Enter | Chat an alle, Chat an Verbündete, Chat öffnen | MGW; F5 und F6 auch MP |
| F12 oder F9 | eine Minute überspringen; **Widerspruch:** SW und MP nennen F12, MGW F9 | SW, MP, MGW |
| `+`, `-` | Effektlautstärke | MGW |
| Esc | Beenden oder Aufgeben | MGW, MP |
| Pfeiltasten | Karte scrollen | MGW, MP |
| Alt+1–9, 1–9 | Gruppe bilden, Gruppe wählen | MGW; MP nennt die Zusatztaste nicht lesbar |
| Tab | durch gewählte Gruppen schalten | MGW |
| Linksklick; mit Umschalt | auswählen; zur Auswahl hinzufügen | MGW (ohne Umschalt auch MP) |
| Alt+Links; Strg+Links | gleicher Typ; alle Einheiten | MGW, MP |
| Rechtsklick; mit Strg | hinlaufen; dabei Feinde ignorieren | MGW, MP |
| Umschalt+Rechts; Alt+Rechts | Wegpunkte; patrouillieren oder Arbeit beginnen | MGW, MP |

Die Rechtszieh-Kamera nennt keine der ausgewerteten Zusammenfassungen. Für sie gibt es nur den Beleg aus dem Repository.

## 4. Einstellungen des Spiels

| Einstellung | Befund | Art |
|---|---|---|
| `ScrollMode` | 0 = Randscrollen aus, 1 = an, in `~/.local/share/s3-native/registry.txt` (`s3/README.md:45-46`) | [D] |
| `ScrollMode`, statisch | Das Spiel lässt nur 0 und 1 zu, sonst gilt 0. Wo der Wert wirkt, ist offen (`docs/analyse/ziel1-directdraw-scrollmode.md`, Abschnitte 2.1 und 5). | [D] |
| `ScrollSpeed` | Als Konfigurationsfeld genannt, Wirkung offen (ebenda, Abschnitt 5, Punkt 8) | [D] |

Eine Einstellung für Tastenbelegungen kommt im Repository nicht vor. Ob das Spiel selbst eine hat, ist offen.

## 5. Auffälligkeiten vor einer Umbelegung

Das abweichende Verhalten steht im Code. Ob es im Spiel stört, ist jeweils offen.

| Nr. | Auffälligkeit | Mögliche Folge [V] |
|---|---|---|
| A1 | **QWERTZ:** Buchstaben-Codes folgen der US-Position. Die Taste Z liefert den Code für Y und umgekehrt (`keys.rs:29-30`). `WM_CHAR` liefert dagegen das richtige Zeichen. | [T] Vertauschung im Protokoll bestätigt. Beide Tasten öffnen die Statistik, dort also keine Folge. Bei Satzzeichen wie `+` und `-` noch offen. |
| A2 | **Tastenwiederholung:** Beim Halten kommen wiederholte `WM_KEYDOWN`, deren Wiederholungs-Bit fehlt (`main.rs:378-379`, `dinput.rs:308-313`). Windows setzt dieses Bit. | [T] Fehlendes Bit im Protokoll bestätigt. Beim Halten von P flackert die Pause-Anzeige leicht. Mit gesetztem Bit blieb sie ruhig. Korrektur in [PR 2](https://github.com/Kattuul/s4-native/pull/2). |
| A3 | **Alt-Kombinationen** kommen als `WM_KEYDOWN`, nicht als `WM_SYSKEYDOWN` (`main.rs:379`). | Alt+1–9 könnte anders wirken als unter Windows. |
| A4 | **Ziffernblock und Pause** haben keinen DirectInput- und Scan-Code (`dinput.rs:44-87`). | Ohne Funktion, falls das Spiel die Tastatur über DirectInput liest. [T] Dafür gab es im Test kein Anzeichen. |
| A5 | **Kameraziehen** wird in Spielpixel umgerechnet (`main.rs:294-306`). | Bei starker Vergrößerung, etwa auf 4K, ist für denselben Kameraweg mehr Mausweg nötig. |
| A6 | Alt+Enter erreicht auch das Spiel (`main.rs:374-379`). | Könnte nebenbei den Chat öffnen. |

## 6. Klärung am laufenden Spiel

### 6.1 Spieltest vom 2026-12-23 [T]

Aufbau: Bazzite, deutsche Tastatur, `s3play` im Fenster mit `--resolution keep`, `--filter scale2x`, ohne Ton. Der Build stammt nach Zeitstempeln sehr wahrscheinlich vom Code aus `6045cce`; bis `56f3be4` folgten nur Dokumentations-Commits. Das Protokoll bleibt lokal.

| Eingabe | Beobachtung im Spiel | Protokoll |
|---|---|---|
| Y und Z | Beide öffnen die Siedlerstatistik. | Beschriftung Z: VK `0x59` (Y), Zeichen `z`. Beschriftung Y: VK `0x5A` (Z), Zeichen `y`. |
| P | Schaltet den Pausemodus. Zwei Sekunden gehalten, flackert „Spiel im Pause-Modus“ leicht. | Ein Druck mit drei Wiederholungen ergab viermal `WM_KEYDOWN`, alle ohne Wiederholungs-Bit (früherer Versuch im selben Lauf). |
| Rechts halten und ziehen | Karte bewegt sich sauber, auch mit ausgewählter Einheit. | 12-mal gedrückt und losgelassen, Bewegung über DirectInput. `SetCursorPos` kam nicht vor. |
| Mausrad | Nichts. | 71-mal `WM_MOUSEWHEEL` an die Fensterprozedur zugestellt. |
| Mittlere Taste | Nichts. | Je 9-mal `WM_MBUTTONDOWN` und `WM_MBUTTONUP` zugestellt, auch über DirectInput. |
| DirectInput | entfällt | Mausdaten wurden laufend gelesen, gepufferte Tastaturdaten nicht. |

Nachtest mit der Korrektur aus PR 2, gleicher Tag:

| Eingabe | Beobachtung |
|---|---|
| P zwei Sekunden halten | Pause-Anzeige bleibt ruhig. |
| Pfeiltaste halten | Karte scrollt durchgehend. |
| Speichermenü: Klick auf leeren Slot | „Spiel gespeichert“ erscheint sofort, ohne Namenseingabe. |
| Speichermenü: R | Menü schließt sich, mit und ohne Korrektur gleich. [V] R öffnet das Baumenü und ersetzt es. |

Nicht getestet: übrige Tasten, Gruppen, Chat, Wayland gegen X11. Ob das Spiel Tasten-Codes oder Zeichen auswertet, folgt aus Y und Z nicht: Beide Tasten liefern je eines der beiden Zeichen und einen der beiden Codes, und laut [SW] gelten Z und Y ohnehin beide.

### 6.2 Offene Fragen

Protokollschalter: `S4_INPUT_TRACE=1` (SDL-Ereignisse), `S4_MSG_TRACE=1` (Nachrichten an die Fensterprozedur), `S4_DI_TRACE=1` (gepufferte DirectInput-Daten), `S4_HOST_TRACE=1` (Host-Aufrufe, sehr umfangreich).

| Nr. | Frage | Vorgehen |
|---|---|---|
| L1 | Liest das Spiel Tasten-Codes oder Zeichen? Y und Z entscheiden das nicht (6.1). | Auf QWERTZ `+` und `-` im Hauptblock drücken: Ändert sich die Effektlautstärke [E]? Dort weichen Code und Zeichen voneinander ab. Test mit Ton. |
| L2 | Fragt das Spiel die Tastatur ungepuffert über DirectInput ab? Gepuffertes Lesen trat im Test nicht auf. | `S4_HOST_TRACE=1`, nach `GetDeviceState` suchen. |
| L3 | Welche Funktionen aus 3.4 stimmen in der GOG-Fassung? | Liste einzeln abhaken, dabei F9 und F12 vergleichen. |
| L4 | Reagieren Listen und Menüs auf das Mausrad? | In Listen testen, etwa bei Spielständen. |
| L5 | Wie wirkt Alt+1–9 (A3)? | Gruppe bilden und wählen, möglichst mit dem Original unter Windows vergleichen. |
| L6 | Ab welchem Weg wird aus einem Rechtsklick ein Ziehen? | Einheit wählen, kurz klicken, dann mit wenig und viel Weg ziehen. |
| L7 | Funktioniert die Texteingabe mit der Korrektur zu A2? | Im Chat tippen und eine Taste halten. |
| L8 | Wirkung von `ScrollMode` und `ScrollSpeed` | Spiel beenden, Registry-Datei sichern, je einen Wert ändern. |
| L9 | Wayland und X11, Fenster und Vollbild | Kameraziehen und Loslassen je Kombination prüfen, mit `SDL_VIDEODRIVER=wayland` bzw. `x11`. |

`S4_AUTOKEY`, `S4_AUTOCLICK` und `S4_AUTODRAG` eignen sich für wiederholbare Tests der Spielreaktion. Sie umgehen aber `App::handle` (`main.rs:465-518`, `585-622`) und prüfen daher weder Tastenzuordnung noch Umbelegung.

## 7. Ansatzstellen

Alles hier ist ein Vorschlag, nichts davon ist umgesetzt. Laut `ROADMAP.md` und `AGENTS.md` bleibt die Originalsteuerung Standard.

| Vorhaben | Ansatzstelle | Zu beachten |
|---|---|---|
| **Tasten umbelegen** | Zwischen `keys::vk` und `set_key` (`main.rs:365-366`) | Zustand, Nachricht und Zeichen gemeinsam umsetzen. Gedrückte Zuordnung bis zum Loslassen merken. Beim Tippen (etwa im Chat) abschalten; wie sich das erkennen lässt, ist offen. |
| **QWERTZ-Korrektur** | `keys::vk`, ergänzt um den layoutabhängigen SDL-Keycode `ev.key.key` | Beim Statistik-Menü nicht nötig (6.1), daher nachrangig. Erst nach L1. |
| **WASD-Kamera** | Umsetzung auf Pfeiltasten an derselben Stelle | Laut [E] sind W, A, S und D schon mit Menüs belegt. |
| **Maustasten 4, 5 und Rad** | `main.rs:337` und `353-358` | Auf Tastendrücke abbildbar. Das Rad löste im Test nichts aus, Listen noch prüfen (L4). |
| **Mausgesten** | `SDL_EVENT_MOUSE_*` (`main.rs:289-352`) | Die rechte Taste ist doppelt belegt (Befehl und Kamera). Die mittlere Taste ist der risikoärmere Kandidat, im Test war sie ohne Funktion. |
| **Trackpad: zwei Finger** | `SDL_EVENT_MOUSE_WHEEL`, `wheel.x` und `wheel.y` (`main.rs:353`) | Kommt als Rad an. Könnte wie ein künstliches Rechtsziehen über `add_mouse_delta` die Karte schieben. Vom echten Mausrad zu unterscheiden, ist nicht trivial. |
| **Trackpad: Aufziehen** | `SDL_EVENT_PINCH_*`, derzeit ignoriert (`main.rs:401`) | SDL 3.4.18 enthält Code dafür unter Wayland und X11. Ein Zoom des Spiels ist nicht belegt. |
| **Touch** | `SDL_EVENT_FINGER_*`, derzeit ignoriert (`main.rs:401`) | Ein Finger wirkt schon heute als linke Maustaste, weil SDL das [standardmäßig](https://wiki.libsdl.org/SDL3/SDL_HINT_TOUCH_MOUSE_EVENTS) umsetzt. Bei eigenen Gesten diese Umsetzung abschalten, sonst doppelte Eingaben. Rechtsklick und Kamera fehlen. |
| **Auswahl der Variante** | Neben den vorhandenen Optionen (`main.rs:804-834`) | Etwa `--controls original\|modern`, Standard `original`. Speicherung im Launcher. |

**Empfohlene Reihenfolge:** Zuerst L5 und L6 am Spiel klären, danach eine abschaltbare Umbelegung mit Tests der reinen Zuordnung, zuletzt Gesten und Touch.
