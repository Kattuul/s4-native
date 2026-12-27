# Starten und Fehlersuche

**Deutsch** · [English](RUNNING.en.md)

Wie das Spiel gestartet wird, seine Optionen und seine Steuerung stehen in [s3/README.md](../s3/README.md); `s3play --help` nennt
alle Optionen. Diese Seite sammelt die Schalter der Host-Schicht und des Frontends, die bei der Fehlersuche helfen. Sie wurden vom
ursprünglichen Projekt für Die Siedler IV geschrieben, und nicht jeder davon wurde mit Die Siedler III ausprobiert.

## Umgebungsvariablen

Alle sind optional; sie dienen der Fehlersuche und den skriptgesteuerten Tests.

| Variable | Wirkung |
|---|---|
| `S4_NO_AUDIO=1` | Mischen, aber nicht abspielen (der Mixer hält den Takt der Uhr) |
| `S4_AUDIO_DUMP=file` | Ausgabe des Mixers (rohes S16 stereo in der Rate des Mixers) in eine Datei statt auf das Tongerät schreiben |
| `SDL_VIDEODRIVER=wayland\|x11`, `SDL_AUDIODRIVER=…` | SDL-eigene Schalter für Fenstersystem und Tonsystem |
| `S4_TITLE=text` | Fenstertitel (um zwei Instanzen zu unterscheiden) |
| `S4_VSYNC=0` | Beim Präsentieren nicht auf die Anzeige warten (Vorgabe: VSync an) |
| `S4_FONT=path.ttf` | TrueType-Schrift für GDI-Text (Vorgabe: Liberation Sans, dann DejaVu) |
| `S4_FPS=1` | Jede Sekunde Bildstatistik ausgeben |
| `S4_AUTOCLICK="x,y@t[:l\|r\|m];…"` | Zum Zeitpunkt t (Sekunden) an den Spielkoordinaten x,y klicken |
| `S4_AUTOKEY="vk@t;…"` | Zum Zeitpunkt t eine virtuelle Taste drücken (1,5 s gehalten; Buchstaben und Ziffern senden auch ein Zeichen) |
| `S4_AUTODRAG="x0,y0,x1,y1@t[:l\|r]"` | Bei x0,y0 drücken und innerhalb von 2 s nach x1,y1 ziehen |
| `S4_FRAME_DUMP=file` + `S4_FRAME_AT=t` | Das Bild des Spiels zum Zeitpunkt t als PPM speichern |
| `S4_CURSOR_DUMP=dir` | Jeden dekodierten Cursor als Bild speichern |
| `S4_HOST_TRACE=1` | Jeden Aufruf des Spiels an den Host protokollieren (sehr ausführlich) |
| `S4_INPUT_TRACE=1` | SDL-Ereignisse, Cursorpositionen des Spiels und Cursorsprünge protokollieren |
| `S4_WIN_TRACE=1`, `S4_MSG_TRACE=1` | Fenster- und Nachrichtenaktivität protokollieren |
| `S4_JUMP_TRACE=1` | Nicht lokale Sprünge protokollieren (Ausnahmen, `longjmp`) |
| `S4_FPU_CW=hex` | Anfängliches x87-Steuerwort jedes Threads |
| `S4_GIL=1` | Immer nur einen Gast-Thread ausführen, Wechsel nur bei Host-Aufrufen |
| `S4_ZERO_HEAP=1` | Wiederverwendete Heap-Blöcke mit Nullen füllen (um Lesen nicht initialisierten Speichers zu testen) |
| `S4_STDOUT=1` | Zeigen, was das Spiel auf die Standardausgabe schreibt |

Weitere Schalter, für DirectPlay, die Registry, MCI und `--hd`, stehen am Ende von [s3/README.md](../s3/README.md).
