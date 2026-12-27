# Architektur von Terra Renovata

**Deutsch** · [English](ARCHITECTURE.en.md)

```
 deine Kopie des Spiels                        dieses Repository (von Hand geschrieben)
 ──────────────────────                        ────────────────────────────────────────
 S3.EXE, ir50_32.dll ──► tools/lift ──► s3/lifted/*  (lokal erzeugt, von Git ignoriert)
                                              │
                                              ▼  ruft auf
                              s4/x86  s4/x87     CPU-Zustand, Speicher, MMX, Software-FPU
                                              │
                                              ▼  Importe aufgelöst durch
                                  s4/host        Windows, DirectDraw, GDI, Ton, DirectPlay
                                              │
                                              ▼
                                  s3/play        Fenster, Eingabe, Tonausgabe
```

Laufzeit und Host wurden zuerst für Die Siedler IV geschrieben, daher die Pfade unter `s4/` und einige Beispiele unten.

Der Grundgedanke: das Spiel nicht nach dem neu schreiben, was es zu tun scheint, sondern übersetzen, was es *ist*, die
Übersetzung mechanisch prüfen und erst danach Teile durch lesbaren Code ersetzen, wo sich das lohnt.

## 1. Der Lifter (`tools/lift`)

Eingabe: eine PE-Datei (ausführbare Datei oder DLL). Er dekodiert den Code mit dem Decoder `iced-x86`, findet
Funktionen (Exporte, Einstiegspunkt, Relokationen, direkte Aufrufe, Codeadressen in Daten, Ziele von Sprungtabellen,
wahlweise eine Liste aus Ghidra), baut den Kontrollflussgraphen jeder Funktion auf und schreibt je Originalfunktion eine
Rust-Funktion:

```rust
pub fn f_18c2be80(c: &mut Cpu) {
    let (mut eax, mut ecx, /* … */) = /* registers from c */;
    let mut fl = Fl::default();
    let mut pc = 0x18c2be80;
    loop { match pc {
        0x18c2be80 => { /* instruction by instruction, flags exact */ … pc = 0x18c2bea3; continue; }
        …
    } }
}
```

Register und Flags sind lokale Variablen; Speicher, Stack und FPU laufen über die Laufzeit. Folgendes brauchte besondere
Sorgfalt, jeweils mit eigenen Notizen in [`s4/docs/lift.md`](../s4/docs/lift.md):

- **Sprungtabellen** (zu breit gelesene Tabellen dekodieren hinter ihrem Ende Unsinn; harmlos, die echten Einträge sind exakt).
- **Strukturierte Ausnahmen** (MSVC `__try`/C++ `throw`): Funktionen mit Exception-Frames laufen unter
  `catch_unwind`; die Laufzeit löst einen `GuestJump` mit der Zieladresse aus; Fortsetzungen nach `catch`
  werden als zusätzliche Blockanfänge gefunden.
- **`setjmp`/`longjmp`**: Aufrufer von `_setjmp3` erhalten einen Wiedereinstiegsblock nach dem Aufruf.
- **Überlappende Dekodierungen**: Ein Block, der in Code läuft, den ein anderer Befehlsstrom schon dekodiert hat,
  wird dort fortgesetzt (nötig für eine Sprungtabelle in `memcpy`).
- Segmentregister werden nicht nachgebildet (flacher Speicher); beim Ablegen auf dem Stack stehen dort die User-Selektoren von Win32.
- Befehle, die das Spiel nie ausführt (privilegierte Befehle, Port-Ein-/Ausgabe), werden zu Fallen, die nur beim Ausführen auslösen.

Aufrufe aus geliftetem Code versuchen zuerst die gelifteten Dispatcher (einen je Modul) und dann die Shim-Tabelle des Hosts.

## 2. Die Laufzeit (`s4/x86`, `s4/x87`)

- `Mem`: ein flacher 32-Bit-Adressraum innerhalb eines reservierten 4-GiB-Bereichs des Hosts; jedes Modul liegt an seiner
  bevorzugten Basisadresse, wie unter Windows.
- `alu`: Ganzzahloperationen mit exakten Flags (die Befehlstests vergleichen alle definierten Flags).
- `Fpu`: der x87-Registerstapel mit TOP, Tags, Status- und Steuerwort und Ausnahme-Flags; MMX-Register liegen
  wie in der Hardware auf demselben Speicher. Gerechnet wird in Software (`s4/x87`): 64-Bit-Mantisse, alle Rundungs-
  und Genauigkeitsmodi, korrekt gerundete transzendente Funktionen. Das Spiel ändert das Steuerwort zur
  Laufzeit (ein Grafikaufruf hinterlässt Runden gegen null), deshalb ist das nicht optional.
- `string`: `rep movs/stos/cmps/scas` mit dem Richtungs-Flag; `mmx`: gepackte Ganzzahlbefehle.
- `cpuid` meldet einen Pentium mit MMX (ohne MMX verweigert das Spiel den Start).

## 3. Der Host (`s4/host`)

Importe der übersetzten Module werden an *Shims* gebunden: Rust-Funktionen an magischen Adressen
(`0xfe000000 + 16·n`), die ihre Argumente vom Gast-Stack lesen und stdcall/cdecl einhalten.

| Bereich | Anmerkungen |
|---|---|
| `kernel32` | Dateien (auf Host-Pfade abgebildet, ohne Beachtung der Groß-/Kleinschreibung), Heap, virtueller Speicher, Threads, Events, Mutexe (mit Besitzer, rekursiv), Critical Sections, TLS, Zeit (eine Uhr für alle Threads), `GetLocalTime` in der Zeitzone des Hosts |
| Threads | jeder Gast-Thread ist ein Host-Thread mit eigenem CPU-Zustand; `CREATE_SUSPENDED` wartet auf `ResumeThread` |
| `user32`, `gdi32` | Fenster und Nachrichtenwarteschlange, Cursor (aus den Ressourcen des Spiels dekodiert), GDI-Bitmaps und Text |
| Text | GDI-Text über `ab_glyph` und Liberation Sans (Ersatz für Arial mit gleichen Maßen); siehe [host.md](../s4/docs/host.md) |
| `ddraw` | DirectDraw-Surfaces liegen im Gastspeicher; `Blt` verhält sich wie `memmove`; Änderungen an der primären Surface werden an das Frontend weitergegeben |
| `winsock` | Winsock über Host-Sockets, einschließlich der Windows-Regel, dass ein an eine Adresse gebundener UDP-Socket trotzdem Broadcasts empfängt, und `gethostbyname` für den Namen des eigenen Rechners |
| Miles (`miles.rs`) | die API des Tonsystems, wie das Spiel sie nutzt: WAV-/IMA-ADPCM-Samples, MP3-Musikströme (mit `symphonia` dekodiert), Samples mit Doppelpuffer (für Video), Rückrufe am Ende von Sample oder Puffer, ein Mixer-Thread, dessen Ausgabe in den SDL-Audiostrom des Frontends geht |
| Video-Codec | der eigene Indeo-Codec des Spiels, `ir50_32.dll`, wird wie die ausführbare Datei übersetzt; der Host liefert nur seine Importe |
| SEH / `longjmp` | `seh.rs` und die Unterstützung im Lifter, siehe oben |

## 4. Das Frontend (`s3/play`)

SDL3 übernimmt die Arbeit mit der Plattform: Fenster (in der Größe veränderbar; das Bild des Spiels wird über einen SDL-Renderer
gezeichnet, dessen logische Größe dem Bildmodus des Spiels entspricht, mit Rändern und Pixel-Art-Skalierung), Ereignisse, Cursor
(die vom Spiel gewählten Bilder als farbige SDL-Cursor), Texteingabe und Audiogerät. Das Programm
übersetzt SDL-Ereignisse in die `WM_*`-Nachrichten, die die Nachrichtenschleife des Spiels liest (Maustasten, Rad, Tasten und
Zeichen; bei Fokusverlust werden gehaltene Tasten losgelassen), und der Mixer-Thread des Spiels spielt in einen SDL-Audiostrom
(`audio.rs`), der ihm auch den Takt gibt: Der Strom bleibt etwa 40 ms gefüllt, damit ein Klick zu hören ist, wenn er
geschieht. Die automatische Mausbindung von SDL sorgt dafür, dass Ziehen auch außerhalb des Fensters weitergeht.

Das Spiel bewegt den Cursor selbst, während die rechte Taste gehalten wird (das Kameraziehen setzt den Cursor bei jedem Schritt in
die Bildschirmmitte und liest, wie weit er bewegt wurde), was ein Desktop-Zeiger nicht kann. Das Frontend
wendet die echte Zeigerbewegung relativ zum letzten Sprungziel an, und wenn die Taste losgelassen wird, setzt es
den echten Zeiger dorthin, wo der Cursor des Spiels steht (`SDL_WarpMouseInWindow`; unter Wayland bildet SDL
den Sprung über Pointer Constraints nach). Ein Platzhalterbild wird gezeichnet, bis das Spiel ein eigenes liefert
(Wayland zeigt ein Fenster erst nach seinem ersten Puffer).

Weil alles Plattformabhängige im Frontend SDL ist, muss eine Portierung auf ein anderes Betriebssystem nur
die Host-Schicht portieren (`s4/host`: Reservierung des Adressraums, Dateipfade, Sockets, Threads).

### Die Präsentationsgrenze

Gast und Bildausgabe sind durch eine feste Grenze getrennt: Der Gast veröffentlicht sein Bild als
`s4_host::present::Frame` — RGBA8, `w * h * 4` Bytes — mit den Texten darauf und der Szenennummer über
`s4_host::present` (`s4/host/src/present.rs`). Alles, was daraus Fensterpixel macht, liegt im Frontend:
die Renderer-Wahl und -Erzeugung (`s3/play/src/renderer.rs`), die Skalierung und Letterbox (`Scale`),
das Zeichnen in `s3/play/src/main.rs` und die Umrechnung der Mauskoordinaten dort. Spiellogik,
Gastkoordinaten und Savegames kennen diese Seite nicht; ein späterer Backend-Wechsel ersetzt die
SDL-Aufrufe hinter dieser Grenze, nicht den Vertrag.

Der Renderer ist ausdrücklich wählbar: `s3play --renderer auto|opengl|vulkan|gpu|software` (Variable
`S4_RENDERER`, ebenso im Launcher unter „Erweitert“; `gpu` ist der SDL_GPU-Renderer, AP 3.5). Die Präzedenz ist `--renderer` >
`S4_RENDERER` > `SDL_RENDER_DRIVER` > SDL-Vorgabe. `auto` ist die Vorgabe und übergibt keinen Namen an
SDL — dann entscheiden `SDL_RENDER_DRIVER` und danach SDLs eigene Reihenfolge genau wie vorher. Eine
erzwungene Wahl schlägt `SDL_RENDER_DRIVER`, weil SDL die Variable nur ohne Namensangabe liest.
Lässt sich ein erzwungener Renderer nicht erzeugen, endet das Programm mit einer zweisprachigen
Meldung und Exit-Code 1, statt still auf ein anderes Backend auszuweichen; der tatsächlich aktive
Renderer wird mit `SDL_GetRendererName` protokolliert. Nach einem echten Erzeugungs- oder
Zeichenfehler von `auto` folgt die endliche Fallback-Kette opengl → vulkan → gpu → software
(AP 3.5: `gpu` zwischen vulkan und software, in Spiegelung von SDLs eigener Treiberreihenfolge;
software bleibt der letzte Referenzpfad), jeder Eintrag höchstens einmal, mit zweisprachiger
Warnung. SDL besitzt weiterhin Surface und Swapchain;
ein eigener Vulkan-Pfad gehört nicht zu dieser Grenze.

Der Zustand der Grenze ist prüfbar: `s3play --renderer list` (auch `S4_RENDERER=list`) zeigt die
verfügbaren SDL-Render-Treiber und beendet sich, bevor Fenster oder Spielordner eingerichtet werden
(wie `--display list`, sprachunabhängig; die Treiberliste ist in SDL statisch, daher auch headless
nutzbar). `S4_RENDERER_TRACE=1` protokolliert beim Start und bei jedem Fenster-/Display-Ereignis den
Output-Zustand (Debug-Ausgabe, englisch): aktiver Name, verfügbare Treiber, reale Output-Pixelgröße
(`SDL_GetRenderOutputSize`), aktuelle Output-Größe, logische Präsentation, VSync, maximale
Texturgröße, die nativ unterstützten Texturformate und der Output-Farbraum; für Vulkan zusätzlich über
die SDL-Properties und eine lesende `vkGetPhysicalDeviceProperties`-Abfrage (erreicht über SDLs
eigenen Vulkan-Lader, `SDL_Vulkan_GetVkGetInstanceProcAddr`): Gerätename, -typ, Vendor-/Device-ID,
Treiber- und API-Version, Graphics-/Present-Queue-Familie, Swapchain-Image-Count und ob eine Surface
vorhanden ist; für den SDL_GPU-Renderer (`gpu`) zusätzlich über SDLs GPU-API (Renderer-Property
`SDL.renderer.gpu.device`, `SDL_GetGPUDeviceDriver`, `SDL_GetGPUDeviceProperties`): Backend-Treiber,
Gerätename, Treibername, -version und -info (AP 3.5). Rohzeiger (Instance, Device, Surface)
erscheinen nicht in diesen Logs.

**Texturformat-Vertrag.** Der Gast veröffentlicht byte-weises RGBA8 — jedes Pixel die Bytes R, G, B, A
in dieser Speicherfolge, das vierte Byte ist 255 (`s4/host/src/ddraw.rs`). Das Frontend lädt diese
Bytes unverändert in eine Streaming-Textur, deren Format es je Renderer aus dessen nativer
Formatliste wählt (`renderer::select_frame_format`, AP 3.5): Wird das bevorzugte Format auf
Little-Endian-Hosts ABGR8888 geführt — dessen 32-Bit-Wert im Speicher als R, G, B, A liegt, also
exakt die Gast-Bytefolge inklusive Alpha —, wird es gewählt (auf Vulkan nativ und damit ohne die
bisherige Konvertierung je Upload; XBGR8888 ist dort nicht nativ). Andernfalls bleibt der
vertragliche Fallback `FRAME_FORMAT` XBGR8888 (Speicherfolge R, G, B, X, viertes Byte ungenutzt).
Der ähnlich klingende Name RGBA8888 läge im Speicher als
A, B, G, R und würde die Kanäle vertauschen; Unit-Tests sichern die Speicherfolge, die Auswahl
gegen synthetische Formatlisten und die Formatannahme ab. Ist das gewählte Format nicht nativ
(Software führt keines der beiden), meldet das Programm das zweisprachig, statt die Abweichung still
vorbeizulassen: SDL scheitert
daran nicht, sondern ersetzt nicht native Formate durch ein „closest“-Ersatzformat und konvertiert
bei jedem Upload (SDL_render.c, `GetClosestSupportedFormat`; die Konvertierung ist maskenbasiert, die
Farben bleiben korrekt — mit einer externen Readback-Probe auf Vulkan, OpenGL, SDL_GPU und Software
geprüft, siehe `EVIDENZREGISTER.md`, `S3-RENDERER-INFO` und `S3-RENDERER-GPU`). Die Textur erhält
ausdrücklich `SDL_BLENDMODE_NONE` (geprüft): Ein Alpha-tragendes Format wie ABGR8888 stünde sonst
standardmäßig auf BLEND, das bisherige XBGR8888 auf NONE — beim Gast-Alpha 255 identisch, und NONE
hält das Rendering bit-exakt unabhängig von der Formatwahl. Nicht zu verwechseln mit SDLs interner
Swapchain-Wahl: Das Vulkan-Backend wählt für SDR selbst bevorzugt `VK_FORMAT_B8G8R8A8_UNORM` mit
`VK_COLORSPACE_SRGB_NONLINEAR_KHR` — eine andere Ebene als die Textur, die das Frontend anlegt.

**Surface, Swapchain, Resize und Monitorwechsel.** SDL besitzt Fenster, Surface und Swapchain; das
Frontend besitzt nur die Streaming-Textur. SDLs Vulkan-Renderer setzt bei
`SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED` intern `recreateSwapchain` und baut die Swapchain beim nächsten
Present neu auf (SDL_render_vulkan.c, `VULKAN_WindowEvent`); das Frontend zeichnet bei Resize und
Expose neu (`redraw`) und setzt die logische Präsentation neu, wenn sich die Gastbildgröße ändert. Ein
Monitorwechsel (`SDL_EVENT_WINDOW_DISPLAY_CHANGED`) folgt der Bildrate des neuen Monitors
(`follow_refresh`). Unter `S4_RENDERER_TRACE=1` wird bei diesen Ereignissen der neue Output-Zustand
protokolliert (Fenster- und Output-Größe, logische Präsentation, Displaymodus; bei Vulkan
Swapchain-Image-Count und Surface).

**Fehlerpolitik und kontrollierter Fallback (AP 3.4).** Das Zeichnen wertet die relevanten
SDL-Rückgabewerte aus (`SDL_UpdateTexture`, `SDL_RenderClear`, `SDL_RenderTexture`,
`SDL_RenderPresent`, die Texturerzeugung): Ein Fehlschlag zählt als aufeinanderfolgender
Zeichenfehler (`FailureGuard`, Grenze 5); die erste Meldung einer Serie erscheint zweisprachig,
jeder Fehler unter `S4_RENDERER_TRACE=1`, und Laufzeitfehler eskalieren nicht mehr als
`assert`/`panic`. Ein erzwungener Renderer endet am Limit mit klarer zweisprachiger Meldung und
Exit-Code 1 — nie mit stillem Fallback (AP 3.2 bleibt erhalten). Bei `auto` löst ein echter
Erzeugungs- oder Present-Fehler einen kontrollierten Wechsel durch die endliche Kette
`opengl → vulkan → software` aus (`FALLBACK_ORDER`): jedes Glied höchstens einmal, keine
Rekursion, zweisprachige Warnung und Protokollierung des neuen aktiven Renderers; der erste
`auto`-Versuch bleibt NULL, damit der erfolgreiche Default-Pfad unverändert bleibt, und bei
bloßen Format-Hinweisen wird nicht gewechselt. Ist die Kette erschöpft, endet das Programm mit
Exit-Code 1. Nach einem erfolgreichen Wechsel wird neu gezeichnet (`redraw = true`), damit auch
ein inaktiver Gast nicht erst auf das nächste Frame oder Fensterereignis warten muss (Review-
Nachbearbeitung zu AP 3.4). Die Policy ist als reine Funktionen unit-getestet (`next_fallback`,
`choice_of_name`, `mark_tried`, `FailureGuard`). Der Test-Hook
`S4_RENDERER_INJECT_PRESENT_FAIL=n|a-b` injiziert Present-Fehler zu Prüfzwecken; injizierte
Fehler sind in Meldungen als Injektion gekennzeichnet und nie als beobachtete Fehler
(Device Lost / outdated Swapchain wurden auf dem Referenzsystem nicht beobachtet).

**Cleanup-/Recreation-Grenze (AP 3.4).** Die Zerstörreihenfolge ist Textur → Cursor → Renderer →
Fenster (eine Textur gehört zu ihrem Renderer, ein Renderer zu seinem Fenster). Die reine
Zustandsmaschine `Holdings` (`renderer.rs`) führt die Zustandsübergänge der Präsentationsressourcen:
verbotene Übergänge (doppelte Operation, falsche Reihenfolge, Kind ohne Eltern) werden als Fehler
abgelehnt, und die Erzeugungsstellen in `App` machen einen abgelehnten Übergang mit `expect`
laut (unit-getestet inkl. wiederholter Zyklen und Fallback-Zyklus). Die SDL-Zeiger bleiben dabei
in `App` gespiegelt; der Cursor ist separat per Null-Check geschützt. `App` führt die Zerstörungen
von Textur und Renderer über `Holdings` aus (`destroy_texture`, `destroy_renderer`, `shutdown`,
`Drop`; ein wiederholter Destroy ist dort ein No-op). Die Hauptschleife
bricht mit dem Exit-Code des Gastes, ruft `drop(app)` auf dem Fenster-Thread auf und beendet
erst danach den Prozess; auch die Fehler-Exits räumen vorher geordnet auf. Ein kontrollierter
Renderer-Wechsel baut Textur und Renderer auf demselben Fenster neu auf (das Fenster bleibt
bestehen); unter `S4_RENDERER_TRACE=1` protokollieren create/destroy die Grenze im Ablauf.

**Frame-Pacing (AP 3.4).** Das Ergebnis von `SDL_SetRenderVSync` wird geprüft, und unter
`S4_RENDERER_TRACE=1` wird der tatsächlich gelesene Zustand protokolliert
(`vsync wanted=… setter_ok=… readback=…` aus `SDL_GetRenderVSync`). Das bisherige
Default-Verhalten bleibt erhalten: VSync standardmäßig an, `S4_VSYNC=0` ruft den Setter nicht
auf (SDL-Vorgabe gilt). Das Warteverhalten des Frontends: Die Hauptschleife wartet mit
`SDL_WaitEventTimeout` bis zu 4 ms, wenn kein neuer Frame ansteht, sonst 0 ms; gezeichnet wird
nur der neueste Gast-Frame (`present::newer_than`, newest-frame-only — keine unbounded
Frontend-Queue), bei unverändertem Bild nur bei `redraw`. Die Swapchain-Tiefe meldet SDL (auf
dem Referenzsystem Vulkan: 5 Images — Beobachtung). Messvergleiche liegen seit AP 3.6 vor
(`S3-RENDERER-ACCEPT` in `EVIDENZREGISTER.md`): vulkan und gpu pacen bei VSync an auf ≈13,33 ms
@74,99 Hz (Median der Gesamtzeit, Readback=1); software-VSync ist auf dem Referenzsystem nicht
aktiv (Setter ok, Readback 0) und aus der Pacing-Wertung ausgeschlossen; opengl meldet Readback=1,
blockiert in der Probe aber nicht sichtbar im Present — nur als probe-spezifische Beobachtung
unter Wayland berichtet. Die Bench-Zahlen messen CPU-seitige SDL-Aufrufzeiten, nicht
GPU-Completion; VSync aus und an wurden getrennt gemessen, nie vermischt.

**Vulkan-Validierung (AP 3.4, Opt-in).** `S4_RENDERER_VALIDATE=1` setzt vor `SDL_Init` — auf dem
Hauptthread, bevor irgend ein anderer Thread existiert; die Rust-2024-Safety-Begründung steht in
`renderer::validation_env_setup` — `VK_INSTANCE_LAYERS=VK_LAYER_KHRONOS_validation`, damit der
Loader die Schicht aktiviert, wenn SDL in `SDL_CreateRenderer` die Vulkan-Instance erzeugt. Nur
wenn die Renderer-Wahl `auto`/`vulkan` ist und die Variable nicht bereits vom Nutzer gesetzt
ist: Eine vorhandene Nutzervorgabe hat Präzedenz und wird nie überschrieben. Nach `SDL_Init`
prüft ein lesender Loader-Aufruf (`vkEnumerateInstanceLayerProperties` über SDLs eigenen Lader,
ohne Instance) die Präsenz der Schicht; eine fehlende Schicht wird zweisprachig gemeldet
(„es findet keine Validierung statt“) — Validierung wird nie ohne Schicht behauptet. Die Abfrage
wiederholt `VK_INCOMPLETE` begrenzt mit aktualisiertem Count (Policy `layer_query_step`); ein
anderer Abfragefehler (Loader nicht ladbar, Einstiegsfunktion fehlt, VkResult-Fehler) wird als
„Präsenz nicht prüfbar“ gemeldet und nie als „Schicht fehlt“ fehlinterpretiert.
Externes Validierungsprozedere: Validierungsschicht-Paket installieren oder `VK_LAYER_PATH` auf
ein Verzeichnis mit Manifest und Bibliothek setzen, dann `S4_RENDERER_VALIDATE=1 s3play
--renderer vulkan` (oder `VK_INSTANCE_LAYERS` direkt setzen). Grenze: SDL registriert keinen
Debug-Callback, deshalb erscheinen Validierungsmeldungen nicht im Protokoll; die
Schicht-Aktivität ist über das Loader-Log (`VK_LOADER_DEBUG=layer`) belegbar, nicht über
Meldungen. Die Projektintegration ist als Opt-in vorhanden; ein Layer-Lauf mit installierter
Schicht blieb auf dem Referenzsystem ohne Systempaket nur über einen externen `VK_LAYER_PATH`
möglich.

**Grenzen der Geräteauswahl in SDL.** SDL bietet keinen portablen Adapter-Selektor:
`VULKAN_FindPhysicalDevice` (SDL_render_vulkan.c) nimmt das erste Gerät in der Reihenfolge von
`vkEnumeratePhysicalDevices`, das Graphics- und Present-Queues sowie die Swapchain-Erweiterung
besitzt („first suitable“). Eine generische `--gpu`-Auswahl wird deshalb nicht vorgetäuscht.
`MESA_VK_DEVICE_SELECT` (beziehungsweise der Layer `VK_LAYER_MESA_device_select`) ist ein
mesa-spezifischer Werkzeughinweis für die Gerätewahl unter Mesa, keine Projektfunktion und auf
anderen Treibern wirkungslos. Eine eigene wgpu-Swapchain gehört nicht zu diesem Paket.

## 5. Dateiformate

Das Programm braucht einige Dateiformate des Spiels selbst (WAV-Ton für den Miles-Shim, PNG für
Screenshots). Sie kommen aus `s4/formats-clean`, einer eigenständigen Crate (mit eigener Spezifikation, Testvektoren und
Prozessprotokollen), geschrieben in einem Clean-Room-Prozess (Spezifikation und Testvektoren, kein Zugang zu Code oder Daten des Spiels).

Das Programm für Die Siedler IV und die ihm vorausgegangenen, von Hand geschriebenen Portierungen einzelner Engine-DLLs liegen
nicht im Verzeichnisbaum. Das Spiel läuft vollständig auf dem übersetzten Code, der lokal aus deiner Kopie des Spiels entsteht,
wie bei anderen Projekten mit statischer Rekompilierung. `s4/difftest` bleibt als Testumgebung für Vergleichstests der Laufzeit.
