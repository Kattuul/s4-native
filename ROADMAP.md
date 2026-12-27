# Roadmap von Terra Renovata

**Deutsch** · [English](ROADMAP.en.md)

Terra Renovata („das erneuerte Land“) macht Die Siedler III auf aktuellen Linux-Systemen spielbar. Diese Roadmap ist ausdrücklich **LLM- und Harness-agnostisch**. Ziele und Abnahmekriterien gelten unabhängig davon, ob ein Mensch oder ein automatisiertes Werkzeug daran arbeitet; es wird kein bestimmtes Modell oder Ausführungssystem vorausgesetzt.

## Leitplanken

1. Das Originalverhalten bleibt als Vergleichsmaßstab und Standard erhalten.
2. Moderne Darstellung soll den Charme des Originals bewahren, nicht nur technische Maximalwerte erreichen.
3. Jede Funktion wird mit reproduzierbaren Nachweisen und ihren Grenzen in `EVIDENZREGISTER.md` dokumentiert.
4. Eigene Spieledateien, generierter Lift-Code und gebaute Spiel-Binaries bleiben außerhalb des Repositories.
5. Die Reihenfolge beschreibt fachliche Abhängigkeiten, keine Zeit- oder Fertigstellungszusage.

## Ziel 1: Adaptiver Widescreen-Patch

**Angestrebtes Ergebnis:** Unterstützte Breitbildformate und Auflösungen ohne geometrische Verzerrung, ungewollten Beschnitt oder unbenutzbare HUD-Elemente.

**Arbeitspakete:**
- Hardcodierte 4:3-Grenzen in S3-Code, DirectDraw-/GDI-Schicht und Frontend lokalisieren.
- Festlegen, ob ein Breitbildformat mehr Kartenausschnitt zeigt und wie HUD, Menüs, Cursor und Mauskoordinaten verankert werden.
- 4:3-Verhalten als Standard und Regressionstest behalten; Breitbild schrittweise und optional einführen.
- Fenster-, Vollbild-, Monitor- und Bildwiederholratlogik mit dem neuen Renderformat verbinden.

**Abnahme:** Nachvollziehbare Herleitung der geänderten Grenzen; korrekte Eingabe auf dem gesamten sichtbaren Bereich; lesbares HUD; kein Stretching/Cropping als Ersatzlösung; 4:3- und Breitbildtests einschließlich Savegame-Laden.

**Stand (27.12.2026):** Breitbild 1072×600 und 1280×720 ist mit `--resolution` umgesetzt, die Menüs bleiben bei 800×600. Mit `--refresh` zeichnet das Spiel in der Rate des Monitors; `--output` (AP 4K-03) wählt die Ausgabegröße ausdrücklich und unabhängig von der Spielauflösung (4K-Präsentation des logischen 1280×720-Bilds). Offen: größere Kartenausschnitte für WQHD und 4K, Kampagne, Mehrspieler und Filme im Breitbild, Monitore über 75 Hz (mangels Hardware nur synthetisch belegt, S4-4K-03). Belege: `S3-WIDE`, `S3-REFRESH`, `S4-4K-03`. **AP 4K-06 (Gesamtabnahme):** Die Kette 4K-01 bis 4K-05 ist technisch abnahmereif für die belegten Bedingungen; offen bleiben physische 4K-Ausgabe, Raten über 75 Hz und interaktive Mausprüfung bei Faktor 3/4K (Details: `S4-4K-06`, `docs/abnahme-4k.md`).

## Ziel 2: Optional aktivierbare modernisierte Steuerung

**Angestrebtes Ergebnis:** Ein separat aktivierbares Eingabeschema, das moderne Bedienerwartungen erfüllt, ohne das Originalverhalten zu ersetzen.

**Arbeitspakete:**
- Bestehende Maus-, Tastatur-, Kamera- und Bildlaufbelegung vollständig erfassen.
- Konkrete Modernisierungen anhand dieser Bestandsaufnahme festlegen, statt ungeprüfte Neubelegungen einzuführen.
- Auswahl, Persistenz und sichtbaren Status der Steuerungsvariante definieren; Original bleibt Default.
- Wayland/X11, Fenster/Vollbild, relative Mausbewegung und Right-Drag gesondert prüfen.

**Abnahme:** Umschalten zur Laufzeit oder vor dem Start ist dokumentiert; keine Eingaben gehen im Originalmodus verloren; bekannte Cursor- und Right-Drag-Fälle sind regressionsgetestet; die neue Belegung ist vollständig beschrieben.

**Stand (27.12.2026):** Bestandsaufnahme vorhanden (`docs/analyse/`), Kartenbewegung mit mittlerer Taste und Mausrad mit `--mouse-scroll` umgesetzt, Tastenwiederholung behoben. Offen: freie Tastenbelegung, weitere Mausgesten, Touch und Trackpad. Beleg: `S3-MOUSESCROLL`.

## Ziel 3: GPU-Rendering per Vulkan

**Angestrebtes Ergebnis:** Ein optionaler Vulkan-Pfad mit klar abgegrenztem Verantwortungsbereich und erhaltenem Software-Fallback.

**Arbeitspakete:**
- Zuerst festlegen, welche Stufen auf Vulkan verlagert werden: Präsentation, Filter/Passes oder Teile des eigentlichen Spiel-Renderers; diese Begriffe nicht gleichsetzen.
- Backend-Schnittstelle, Geräte- und Surface-Auswahl, Texturformate, Swapchain und Größenänderung definieren.
- Validierungsebenen, Fehlerfallback, Frame-Pacing und Ressourcenlebensdauer von Anfang an mitprüfen.
- Bildausgabe und Laufzeit gegen den vorhandenen Softwarepfad vergleichen.

**Abnahme:** Vulkan ist ausdrücklich auswählbar; der Softwarepfad funktioniert unverändert; Resize und Monitorwechsel sind behandelt; Validierungsfehler und Formatabweichungen sind behoben oder dokumentiert; Bildvergleiche und Messbedingungen liegen vor. Stand und Matrix je Kriterium: `S3-RENDERER-ACCEPT` in `EVIDENZREGISTER.md`.

**Stand (27.12.2026):** Die Präsentationsgrenze ist festgelegt (`docs/ARCHITECTURE.md`, Abschnitt „Die Präsentationsgrenze“): Der Gast veröffentlicht RGBA8-Bilder (`s4_host::present::Frame`); Renderer, Skalierung, Letterbox und Mauskoordinaten liegen im Frontend, und ein Backend-Wechsel lässt Spiellogik, Gastkoordinaten und Savegames unverändert. `s3play --renderer auto|opengl|vulkan|software` wählt den SDL-Renderer ausdrücklich (Vorgabe `auto` = bisheriges Verhalten; Präzedenz `--renderer` > `S4_RENDERER` > `SDL_RENDER_DRIVER` > SDL-Vorgabe), protokolliert den aktiven Renderer und bricht bei einem erzwungenen nicht verfügbaren mit zweisprachiger Meldung und Exit-Code 1 ab, statt still auszuweichen. Unter Wayland mit SDL 3.4.22 (Vega 56) wählen `auto` und die Launcher-Kette opengl; erzwungenes `vulkan` und `software` laufen (Details und Grenzen: `S3-RENDERER`). AP 3.3 macht den Zustand der Grenze prüfbar (`S3-RENDERER-INFO`): `--renderer list` zeigt die SDL-Treiber, `S4_RENDERER_TRACE=1` protokolliert Output-Größe, logische Präsentation, VSync, native Texturformate, Output-Farbraum und für Vulkan Gerät (Name/Typ/Versionen), Queue-Familien, Swapchain-Image-Count und Surface — belegt auf der Vega 56 unter Wayland und X11, inklusive Resize und Monitorwechsel (wmctrl) mit Vulkan, OpenGL und Software. Der Texturformat-Vertrag ist dokumentiert und beim Start geprüft: Vulkan und Software führen XBGR8888 nicht nativ, SDL ersetzt still und konvertiert je Upload (Farben per Readback-Probe korrekt). Die SDL-Grenzen sind dokumentiert: kein portabler Adapter-Selektor („first suitable“ in `VULKAN_FindPhysicalDevice`), `MESA_VK_DEVICE_SELECT` nur als mesa-spezifischer Werkzeughinweis. AP 3.4 härtet die Grenze (`S3-RENDERER-ROBUST`): Das Zeichnen wertet die SDL-Rückgabewerte aus (Laufzeitfehler eskalieren nicht mehr als assert/panic), eine unit-testbare Failure-Guard-Policy (5 aufeinanderfolgende Zeichenfehler) löst bei `auto` einen kontrollierten Wechsel durch die endliche Kette opengl → vulkan → software aus (zweisprachige Warnung, Protokollierung des neuen aktiven Renderers; erzwungene Renderer fallen nie zurück), die Cleanup-Grenze zerstört Textur → Cursor → Renderer → Fenster über eine unit-testbare Zustandsmaschine (Hauptschleife räumt vor process::exit auf), `SDL_SetRenderVSync` wird geprüft und der gelesene Zustand unter `S4_RENDERER_TRACE=1` protokolliert (Default unverändert), und `S4_RENDERER_VALIDATE=1` fordert die Vulkan-Validierungsschicht als Opt-in an (Env-Setzung vor SDL_Init mit dokumentierter Safety-Begründung, Nutzervorgabe mit Präzedenz, fehlende Schicht wird zweisprachig gemeldet; ein echter Layer-Lauf ist über externes `VK_LAYER_PATH` belegt, die Meldungsausgabe ist ohne Debug-Callback nicht verdrahtet). Injizierte Fehlerfälle sind als Injektion gekennzeichnet; Device Lost wurde real nicht beobachtet. Das Spiel selbst zeichnet weiterhin auf der CPU. Offen: ein eigentlicher Vulkan-Präsentationspfad mit eigener Geräte- und Surface-Auswahl, real beobachteter Device Lost, die Textur-Lebensdauer mit echten Gast-Frames (der Gast-Start scheitert in dieser Umgebung an einem vorbestehenden Host-Fehler), Wayland-Resize sowie Bildvergleiche und Messbedingungen (AP 3.6). AP 3.5 (27.12.2026, Details und Grenzen: `S3-RENDERER-GPU`) ergänzte den SDL_GPU-Renderer als ausdrückliche Wahl `gpu` (CLI, `S4_RENDERER`, Launcher, zweisprachige Hilfe; erzwungenes `gpu` fällt nie still zurück) und stellte ihn in der endlichen auto-Fallback-Kette zwischen vulkan und software (opengl → vulkan → gpu → software; der erfolgreiche Default-auto-Pfad bleibt unverändert); `S4_RENDERER_TRACE=1` protokolliert für gpu die Geräte-/Treiberinformationen über SDLs GPU-API (auf der Vega 56 belegt: „AMD Radeon RX Vega (RADV VEGA10)“, radv, Mesa 26.3.2 — nicht llvmpipe); die Upload-Formatwahl wählt nun je Renderer das native Format (bevorzugt ABGR8888, Speicherfolge R, G, B, A) statt des festen XBGR8888 — auf Vulkan entfällt die Konvertierung bei jedem Upload, Software konvertiert weiterhin mit sichtbarer Warnung; synthetische Readback-Vergleiche zeigen gpu, opengl und vulkan in allen geprüften Skalierungsfällen (nearest, linear, pixelart, integer) byte-identisch, Software mit dokumentierten Rundungsabweichungen. Offen bleiben: ein eigentlicher Vulkan-Präsentationspfad mit eigener Geräte- und Surface-Auswahl, real beobachteter Device Lost, die Textur-Lebensdauer mit echten Gast-Frames, Wayland-Resize, ein optionaler GPU-Scale2x-Pass (technische Grenze und späterer Ansatz in `S3-RENDERER-GPU` dokumentiert) sowie die vollständige Bild-/Laufzeitabnahme und Messreihe (AP 3.6). AP 3.6 (27.12.2026, Details, Messbedingungen und Abnahme-Matrix: `S3-RENDERER-ACCEPT`) lieferte diese Abnahme nach: Das reproduzierbare Probe-Werkzeug `tools/renderer-probe/` vergleicht identische synthetische RGBA-Frames auf opengl, vulkan, gpu und software (24/24 Format-Proofs PASS; 22 Skalierungskonfigs: opengl/vulkan/gpu überall readback-byte-identisch, software exakt in 13 ganzzahligen Fällen und mit dokumentierten Sampling-Rundungsdifferenzen in 9 — Readback, nicht physische Monitorpixel) und misst Upload/Render/Present mit Warmup 30 + 300 Läufen je Backend, VSync getrennt gemessen (vulkan/gpu pacen bei VSync an auf ≈13,33 ms @74,99 Hz; software-VSync nicht aktiv, Readback 0; opengl Readback=1 ohne sichtbares Present-Blocken in dieser Probe — nur probe-spezifische Beobachtung). Release-Builds von Finalstand und Baseline 2a1701027 (je 8 min, Exit 0) und ein kontrollierter Spielvergleich mit identischem absolutem Skript zeigen: `registry.txt` byte-identisch, Logs identisch bis auf die neuen Renderer-Zeilen, das geschriebene Save innerhalb des Same-Binary-Timing-Rauschens (Kontrollläufe) — kein erkennbarer Logikunterschied, aber keine bewiesene Identität (wanduhr-abhängige Artefakte als `inconclusive_timing` klassifiziert). Reale Spielstarts auf allen vier Backends mit echten Gast-Frames belegen Textur-Erzeugung und -Zerstörung (30-s-Läufe mit Timeout-Kill). Offen bleiben: ein eigentlicher Vulkan-Präsentationspfad mit eigener Geräte- und Surface-Auswahl, real beobachteter Device Lost, interaktiver Wayland-Resize und Wayland-Monitorwechsel, Software-VSync (nicht aktiv), die opengl-Gerätezuordnung, physische Monitorpixel, ein optionaler GPU-Scale2x-Pass (technische Grenze und späterer Ansatz in `S3-RENDERER-GPU` dokumentiert) sowie die Gastframe-Lebensdauer bis zum sauberen Spielende. AP 4K-05 (27.12.2026, Details und Grenzen: `S4-4K-05`, `docs/fsr1-prototype.md`) prüfte die Einbaumöglichkeiten für einen Upscaler-Pass: Der SDL-Renderer besitzt Präsentation und Swapchain, bietet aber keine benutzerdefinierten Passes; SDL_GPU bräuchte vorkompilierten Shader-Bytecode (lokal kein Shader-Compiler installiert) und eine eigene Device-/Swapchain-Kette neben dem SDL-Renderer. Der gewählte Offscreen-Prototyp `tools/fsr1probe` (wgpu, WGSL zur Laufzeit kompiliert) läuft auf der Vega 56 mit CPU↔GPU-Kreuzprüfung bis auf 1 LSB; Messbefund für jede spätere Integration: Der SDL-Vulkan-Textur-Update ist bei 4K sehr teuer (Median 53,6 ms CPU-seitig, VSync 0), opengl (2,1 ms) und gpu (6,2 ms) sind deutlich günstiger. Ein produktiver Pass ist nicht implementiert; eine spätere Option müsste default aus sein, den Software-Fallback behalten und hinter der Präsentationsgrenze bleiben. **AP 4K-06 (Gesamtabnahme):** Die Präsentationsgrenze und die Renderer-Kette sind für die belegten Bedingungen abnahmereif; die FSR-Offscreen-Passzeit allein beweist keinen End-to-End-Gewinn — eine produktive FSR-Integration ist derzeit nicht gerechtfertigt (Details: `S4-4K-06`, `docs/abnahme-4k.md` Abschnitt 4).

## Ziel 4: Hochauflösende Grafik und Schrift

**Angestrebtes Ergebnis:** Boden, Gebäude, Figuren, Oberfläche und Schrift erscheinen optional in deutlich höherer Auflösung und bleiben als Siedler III erkennbar. Vorbild für den Umgang mit dem Original ist *Age of Empires II: Definitive Edition*.

**Ausgangslage:** Das Spiel zeichnet in Software ein Bild von höchstens 1280×720 Pixeln, das danach vergrößert wird. Höher aufgelöste Grafiken würden darin nur größer erscheinen, nicht schärfer. Für mehr Details müssen deshalb Grafiken und Zeichenweg gemeinsam erneuert werden.

**Gewählter Ansatz:** Die Grafiken werden lokal aus der eigenen Spielkopie per KI hochgerechnet. Einzelne wichtige Grafiken können später von Hand verbessert werden. Diese Fassung ist die Grundlage und füllt die Lücken, bis die langfristig geplante Neugestaltung (siehe unten) ein Motiv ersetzt.

**Arbeitsweise:** Die Iterationen bauen aufeinander auf. Jede liefert ein sichtbares oder messbares Ergebnis und endet mit einer Entscheidung des Maintainers: weiter, anpassen oder aufhören. Erst danach wird die nächste Iteration im Einzelnen geplant.

| Iteration | Inhalt | Ergebnis für die Entscheidung |
|---|---|---|
| 1. Stilprobe | Ein Gebäude, ein Siedler mit Laufanimation und ein Stück Boden werden lokal hochgerechnet; am Spiel ändert sich nichts. | Original und neue Fassung nebeneinander: Gefällt der Stil, bleibt die Animation ruhig, stimmen Transparenz, Schatten und Spielerfarben? |
| 2. Machbarkeit des Zeichenwegs | Die Stellen in `S3.EXE` finden, an denen Boden, Gebäude, Figuren, Oberfläche und Schrift gezeichnet werden; außerdem klären, welche Texte fest in Bildern stecken. | Dokumentierte Zeichenaufrufe und eine begründete Einschätzung, ob sie sich einzeln abfangen lassen. |
| 3. Durchstich | Eine einzige Grafikart im Spiel in höherer Auflösung ausgeben, zunächst mit den Originalgrafiken. | Gleiche Position, Verdeckung und Spiellogik wie im Softwarepfad; gemessene Bildrate. |
| 4. Schrift | Vom Spiel über Windows ausgegebene Texte in voller Auflösung zeichnen. | Lesbare Texte ohne Überläufe in Leiste und Menüs. |
| 5. Weitere Grafikarten | Boden, Gebäude, Figuren und Oberfläche nacheinander umstellen, jeweils einzeln prüfbar. | Je Grafikart ein Bildvergleich und eine Messung von Bildrate, Speicher- und Platzbedarf. |
| 6. Lokale Erzeugung | Ein Werkzeug, das die neuen Grafiken auf dem eigenen Rechner aus der eigenen Kopie erstellt. | Wiederholbarer Ablauf ohne Spielinhalte im Repository. |

**Stand:** Die Iterationen 1 bis 3 sind erreicht. `s3play --hd` (standardmäßig aus) zeichnet Gebäude, Figuren, Landschaftsobjekte, Schatten und Spielerfarben in doppelter Auflösung; damit ist Iteration 5 für diese Grafikarten vorweggenommen. Der Boden wird weich vergrößert oder, mit `--hd-ground eigen` und lokal erzeugten Kacheln, neu gezeichnet; die Oberfläche wird nur verdoppelt. Die Grafiken erzeugt `tools/hd/make_packs.py` lokal aus der eigenen Kopie (Iteration 6). Offen sind die Schrift (Iteration 4), die Abnahme des eigenen Bodens und die Oberfläche. Belege und Grenzen: `S3-HD` in `EVIDENZREGISTER.md`; Bedienung: `s3/README.md`.

**Stand 4K (27.12.2026, AP 4K-03):** Mit `--hd-factor 3` (Vorgabe bleibt 2) setzt das Fenster das Bild nativ in dreifacher Größe zusammen (AP 4K-02). Neu in AP 4K-03 ist `--output auto|<Breite>x<Höhe>` (Variable `S4_OUTPUT`): die Ausgabegröße (Fenster/Vollbild) ist ausdrücklich von der Spielauflösung getrennt wählbar. `--output 3840x2160` präsentiert das logische 1280×720-Bild in 4K — ohne `--hd` skaliert SDL mit `--scale` (Letterbox, definierte Skalierung), mit `--hd --hd-factor 3` nativ in 3840×2160. Gast-Auflösung, Kartenausschnitt, Mauskoordinaten und Savegames bleiben unverändert; passt die Wunschgröße nicht auf den Monitor, wird sie begrenzt (Meldung, Ist-Zustand in der Mess-CSV). Die Refresh-Kette (`--refresh` → DirectDraw-`WaitForVerticalBlank` → SDL-VSync) folgt nachweisbar der Monitorrate; eine 75-Hz-Grenze existiert im Code nicht (Raten darüber mangels Hardware nur synthetisch per Unit-Test belegt). Der Launcher bietet HD-Faktor und Ausgabegröße jetzt als eigene Einstellungen an. Reale 2×/3×-Messungen und Grenzen: `EVIDENZREGISTER.md` S4-4K-03.

**Stand 4K (27.12.2026, AP 4K-04):** Die reproduzierbare 2×/3×-Exportpipeline steht. `tools/hd/make_packs.py --factor 2|3` schreibt jetzt ausdrücklich beide Faktoren: 2 bleibt `S3HD0001` und bitkompatibel, 3 schreibt `S3HD0002` mit dem Faktor als Little-Endian-u32 im Kopf; ungültige Faktoren, widersprüchliche Bilddimensionen und vorhandene Pakete anderen Faktors brechen mit klarer Meldung ab, 2×- und 3×-Pakete brauchen getrennte `--out`-Ordner. Neu ist `tools/hd/blender_pack.py`: Es übernimmt eigene Renderings (z. B. Blender, mit dem `render_scale`-fachen der Spielpixel gerendert, üblich 6×) in ein Paket — Verkleinerung um `render_scale // factor`, Zuschnitt auf den Inhalt mit auf ein Vielfaches des Faktors gerundeter Ecke (sonst Ankerfehler bei 3×), Anker `crop // factor - anchor`, Plan-Schema mit optionaler Dateiprüfung. Ohne `--keep-unplanned` entsteht ein partielles Paket; die Fallback-Semantik ist gepinnt: Ein Paket anderen Faktors gilt als leer, und innerhalb eines passenden Pakets fällt **jede fehlende Grafik einzeln** auf die Kette zurück (Jahreszeitenpaket → Paket ohne Jahreszeit → Spielgrafik vergrößert) — ein partielles 3×-Paket zieht also keine intakten Grafiken gemeinsam auf das Original zurück. Damit ist die Roadmap-Regel „fehlt ein Motiv, erscheint die hochgerechnete Fassung oder das Original“ für 3× ausdrücklich definiert: Für ein stimmiges 3×-Bild braucht der Ordner je Datei ein 3×-Paket (hochgerechnete Basis plus eigene Motive). Ablauf, Schema und die Pflicht zur Herkunftsangabe je Motiv (nativ gerendert / KI-hochgerechnet / resampled — nicht gleichsetzen) stehen in `docs/blender-export.md`. Lokal liegen erste native 3×-Motivpakete vor (Boden, Gebäudegruppen, Träger, Bäume/Objekte/Waren, Schweine, Feuer/Fische); nicht exportierbar waren bisher spielergefärbte Figuren (Esel, Grenzstein), komponierte Bienenstöcke und die nur in 2× vorliegenden Musterszene-Gebäude — Details und Messwerte: `EVIDENZREGISTER.md` S4-4K-04. Offen für die folgenden Pakete: FSR-1-Vergleich (05), Gesamtabnahme (06), die offenen Motivgruppen, eine physische 4K-Ausgabe und Raten über 75 Hz (mangels Hardware weiter nur synthetisch belegt).


**Stand 4K (27.12.2026, AP 4K-05):** Der FSR-1-Prototyp und der kontrollierte 4K-Vergleich liegen vor, der Produktivcode bleibt unverändert. `tools/fsr1probe` portiert AMD FidelityFX Super Resolution 1 (offiziell GPUOpen-Effects/FidelityFX-FSR, Tag v1.0.2, Commit a21ffb8f6c13233ba336352bdff293894c706575, Shader v1.20210629, **MIT-Lizenz**, Copyright 2021 AMD; Originaldateien und Lizenz unter `tools/fsr1probe/vendor/`) als CPU-Referenz und als WGSL-Compute-Pass (EASU + RCAS), offscreen auf der Vega 56 mit Readback und Zeitmessung inkl. echtem GPU-Completion-Wait; CPU- und GPU-Ausgabe stimmen in der Kreuzprüfung bis auf 1 LSB überein. Der `scale`-Modus der Renderer-Probe nimmt jetzt optional eine Eingabedatei (abwärtskompatibel), das neue `tools/renderer-probe/fsr1_compare.py` vergleicht Upscaler auf identischer Eingabe bei 3840×2160 gegen eine native Referenz (Metriken + Kontaktbögen, Ausgaben nur im lokalen Evidence-Pfad von AP 4K-05 außerhalb des Repositories). Ergebnisse (Details und Grenzen: `EVIDENZREGISTER.md` S4-4K-05): FSR-Pass offscreen 720p/1080p/1440p→4K Median 1,06–1,62 ms inkl. GPU-Completion (ohne Fenster-Present); reale Läufe reproduzieren AP 4K-04 (3×: compose 7,22 ms, total 9,94 ms) und zeigen 2× mit compose 3,65 ms/total 4,87 ms (−82 MB RSS); in den kontrollierten Vergleichen liegt EASU bei PSNR/Kanten-PSNR vor Linear und Nearest (real 1440p→4K: 32,1/26,8 dB gegen 31,9/26,7 und 30,8/25,6), FSR1+RCAS tauscht etwas PSNR gegen Schärfe, und kein Upscaler rekonstruiert fehlende native Pack-Details (Gast-Frame ohne HD-Grafik: nur ~18–19 dB). Nearest profitiert bei ganzzahligem Faktor von der Box-Ableitung der Vergleichseingaben (Metrik-Bias, kein Qualitätsurteil); das Bildqualitätsurteil bleibt dem Maintainer anhand der lokalen Kontaktbögen vorbehalten. Offen bleiben: die offenen Motivgruppen, eine physische 4K-Ausgabe, Raten über 75 Hz, ein Maintainer-Urteil zur Bildqualität und — falls gewünscht — eine produktive FSR-Option (default aus, mit Fallback, hinter der Präsentationsgrenze; Empfehlung in `docs/fsr1-prototype.md`). **AP 4K-06 (Gesamtabnahme, 27.12.2026):** Die unabhängige Gesamtabnahme ist dokumentiert (`S4-4K-06`, `docs/abnahme-4k.md`): Commit-Kette verifiziert, alle automatisierten Tests auf dem finalen Stand wiederholt (137/137 s3-play, 17/17 s4-host, 31/31 fsr1probe, 36/36 test_packs, 6/6 test_analyze_game, 18/18 test_fsr1_compare, 43/43 test_kern), vorhandene CSV-Evidence re-analysiert (alle publizierten Werte reproduzieren exakt), kleiner realer Smoke-Test (Original-Default gegen `--hd --hd-factor 3 --output 3840x2160`) bestätigt native 3×-Texturgröße, 4K-Begrenzung auf den Monitor und Partial-Pack-Fallbacks. **Abnahmereif:** nativer 3×-Pfad mit Fallback-Kette, `--output` mit Begrenzung, Monitor-Hz-Nachführung (bis 75 Hz real), Exportwerkzeuge, Messgrundlage. **Nur prototypisch/synthetisch:** FSR-1 als Upscaler-Option (offscreen, produktive Integration derzeit nicht gerechtfertigt), 3840×2160 als Ausgabe (am Monitor begrenzt), Raten über 75 Hz. **Offen:** fehlende native 3×-Motivgruppen und hochgerechnete 3×-Basis, physische 4K-Ausgabe, Raten über 75 Hz, interaktive Mausprüfung, Save-Neutralität (inconclusive), Maintainer-Urteil zur Bildqualität, p95 knapp über 13,33 ms bei 3× mit vollen Packs (Einzelläufe).

**Abhängigkeiten:** Der Durchstich kam ohne den Grafikkarten-Pfad aus Ziel 3 aus: Das größere Bild entsteht auf der CPU aus der Objektliste des Spiels. Für höhere Vergrößerungen als 2× ist neu zu prüfen, ob dieser Pfad gebraucht wird.

**Zwischenlösung:** Bessere Filter für das fertige Bild, auf der Grafikkarte berechnet, können unabhängig davon erprobt werden. Sie glätten Kanten, fügen aber keine Details hinzu und ersetzen dieses Ziel nicht. Lizenzen von Filtern, KI-Modellen und Werkzeugen sind vor der Aufnahme zu prüfen.

**Abnahme:** Die neue Grafik ist ausdrücklich auswählbar, die Originalgrafik bleibt Standard; Spiellogik, Mauskoordinaten und Savegames sind unverändert; fehlt eine neue Grafik, erscheint das Original; Bildvergleiche und Messbedingungen liegen vor; weder originale noch daraus hochgerechnete Grafiken befinden sich im Repository oder in Veröffentlichungen.

### Neugestaltung der Grafiken in Blender

**Entscheidung des Maintainers (24.12.2026):** Langfristig werden alle Grafiken neu modelliert. Maßstab ist eine Darstellung in 4K, also der dreifachen Originalgröße bei einem Kartenausschnitt von 1280×720. Ein römisches Sägewerk und ein Wachturm sind als Probe bereits lokal entstanden.

**Umfang:** Die Grafikdateien enthalten ohne Schatten und Spielerfarben rund 1.400 Bilder von Landschaftsobjekten, 2.100 von Gebäuden, 48.100 von Figuren und 1.200 übrige (lokal gezählt).

| Schritt | Inhalt | Ergebnis für die Entscheidung |
|---|---|---|
| 0. Regeln und Bestand | Verzeichnis, welche Bildfolge was zeigt; Blickwinkel, Sonne, Maßstab und Farben festlegen. | Geprüfte Vorgaben, die für Landschaft, Gebäude und Figuren gelten. |
| 1. Musterszene | Sägewerk und Wachturm, dazu ein Baum, ein Stein, ein Rohstoffstapel, ein Stück Boden und ein laufender Träger. | Passt der Stil zusammen, und gelingen auch Animation und Spielerfarbe? |
| 2. Allgemeine Objekte | Bäume, Steine, Rohstoffe, Grenzmarkierungen, Gräber, Pilze und gemeinsame Tiere. | Vergleich im Spiel je Gruppe. |
| 3. Boden | Zuerst ein eigener Zeichenweg, dann Sand, Schnee, Sumpf, Wasser und der Nebel des Krieges. Kann parallel zu Schritt 2 laufen. | Gleiche Lage und Übergänge wie im Original; gemessene Bildzeit. |
| 4. Römer | Gebäude mit Baustufen, dann Arbeiter und Soldaten. | Ein vollständiges Volk im neuen Stil. |
| 5. Weitere Völker | Ägypter, Asiaten und Amazonen, jeweils wie Schritt 4. | Je Volk ein vollständiger Stand. |
| 6. Schiffe und Oberfläche | Schiffe, Leiste, Menüs und Symbole. | Vergleich im Spiel. |

**Regeln für jeden Schritt:** Stil, Werkzeuge und Abnahme regelt verbindlich die [Designrichtlinie für die Grafik](docs/designrichtlinie-grafik.md). Zusätzlich gilt:
- Ein Modell ist an keine Auflösung gebunden. Gerendert wird je Bildschirm in passender Größe, zweifach für WQHD und dreifach für 4K. Bevor größere Mengen entstehen, muss auch das Zusammensetzen im Spiel den Faktor 3 beherrschen.
- Jedes Motiv durchläuft dieselbe Folge: Original vermessen, modellieren, rendern, Umriss, Schatten und Lage vergleichen, im Spiel ansehen, Urteil des Maintainers.
- Figuren entstehen aus wenigen Grundkörpern mit gemeinsamem Skelett sowie austauschbarer Kleidung und Werkzeug.
- Solange ein neues Motiv fehlt, erscheint die hochgerechnete Fassung oder das Original.
- Ziel ist eine Bildzeit unter 13 ms (75 Hz). Platzbedarf und Bildzeit werden je Schritt gemessen.
- Auch eigene Modelle bilden das Original nach. Solange nicht geklärt ist, ob sie weitergegeben werden dürfen, bleiben Modelle und gerenderte Bilder lokal und gehören nicht ins Repository.

> Ziele 5–7 ergänzt am 26.12.2026; Fassung ohne Binäradressen und Originalinstruktionen.

## Gemeinsame erste Grundlage: Spieluhr semantisch klären (vor Ziel 5, 6 und 7)

> **Gekürzte Fassung – rechtliche Prüfung offen.** Die in dieser Fassung bearbeiteten Abschnitte zu G0 und Zielen 5–7 enthalten keine Originalinstruktionen, genauen Binäradressen oder Lift-Fundstellen. Ältere Doku-, Code- und History-Bestände sind davon nicht automatisch bereinigt und bleiben gesondert zu prüfen.

Alle drei Ziele leiten ihren Zustand aus der Spieluhr ab. Die projekteigene Auswertung erfolgt über `gamestate::current()`; `S3_CLOCK_TRACE=1` dient der lokalen Beobachtung. Gemessen wurden in 13 SDL-Dummy-Läufen Startwert 0, ausschließlich +4-Schritte, ein Median von 64 ms je Schritt, stehende Uhr bei Pause und weiterlaufende Uhr bei den untersuchten Spielmenüs. In den geprüften Ladefällen wurde die Uhr nicht aus dem Savegame wiederhergestellt und startete bei 0. Offen bleiben praktisches Überlaufverhalten, Geschwindigkeitsabhängigkeit, Kampagnen-/Briefing-/LAN-Kontexte und reale Hardware mit VSync. Details und Grenzen stehen in `EVIDENZREGISTER.md` S3-CLOCK.

## Ziel 5: Tag-Nacht-Rhythmus (nur Präsentation)

Angestrebtes Ergebnis: eine optionale, aus der Spieluhr abgeleitete Abdunklung im Render-Pfad. Originalverhalten bleibt Default; Spiellogik, Gastkoordinaten und Savegames bleiben unverändert. Arbeitspakete: Tageszeit-Kurve und Pause-Verhalten festlegen; das in G0 beobachtete Lade-Reset berücksichtigen und über eine optionale eigene Zeitbasis entscheiden; Umsetzung zuerst im Softwarepfad hinter `--day-night`/`S3_DAY_NIGHT` (default aus); Lesbarkeit von HUD, Menüs, Auswahlrahmen und Nebel festlegen; Unit-Tests und Frame-Vergleiche durchführen. Abnahme: ohne Flag pixelgleiche Ausgabe, mit Flag reproduzierbare Bildserie, Spiellogik und Savegames nachweislich unverändert, Evidenz mit Stufe und Grenzen. **[Annahme]** Ein eigener Tag-Nacht-Zyklus des Originals ist im Repo nicht belegt. **[Belegt für die geprüften Ladefälle]** Die Uhr startet dort nach dem Laden bei 0; ein eigener persistenter Zeitstand bleibt offen.

**Stand (27.12.2026):** Als experimentelle Option umgesetzt: Nachts wird nur die Karte dunkler und bläulich, Seitenleiste und Texte bleiben hell, auch mit `--hd`; im Launcher wählbar. Offen bleiben die Abnahme auf echtem Bildschirm, der Nachweis, dass Spiellogik und Savegames unverändert bleiben, und eine eigene Zeitbasis über das Laden hinweg. Belege: `S3-DAYNIGHT`.

## Ziel 6: Wechselnde Jahreszeiten (Grafik-Pakete über HD-Mechanik)

Angestrebtes Ergebnis: optionale Saison-Grafikpakete über die vorhandene HD-Pack-Mechanik; die Saison wird aus der Spieluhr abgeleitet. Spiellogische Folgen sind ausdrücklich ausgelagert. Arbeitspakete: Saison-Kurve und Start-Saison festlegen; saisonrelevante Motive inventarisieren; Pack-Format und Fallback-Kette Saison-Paket → normales HD-Paket → Original verdoppelt festlegen; Werkzeug und Laufzeitwechsel mit synthetischen Tests erweitern; Speicherbedarf und Ladezeiten messen. Bestehende Packs müssen weiter funktionieren oder eine klar gemeldete Versionierung erhalten. Abnahme: ohne Saison-Packs/Flag unverändertes Verhalten, mit Packs reproduzierbarer Wechsel an protokollierten Uhrwerten, dokumentierter Fallback, unveränderte Savegames und Spiellogik sowie Evidenz S3-SEASONS. **[Offen]** saisonrelevante Motive, echte Packs, Speicherbedarf und Ladezeiten. In den G0-Ladefällen beginnt die abgeleitete Saison nach dem Reset mit Frühling; eine eigene persistente Zeitbasis bleibt eine Maintainer-Entscheidung.

**Stand (27.12.2026):** Die Mechanik ist mit `--hd-seasons` umgesetzt und mit künstlichen Daten getestet, aber nicht im Spiel. Saisonale Grafiken gibt es noch nicht. Beleg: `S3-SEASONS`.

## Ziel 7: Manuelle Arbeitersteuerung

Angestrebtes Ergebnis: optionale direkte Befehle an einzelne Siedler/Träger; die Original-KI bleibt Standard. Zuerst sind Savegame- und LAN-Fragen sowie lesendes Reverse-Engineering zu klären, erst danach eine kleine Befehls-Injektion hinter einem eigenen Flag. **[Belegt differenziert]** Die Hooks von `gamestate`/`mousescroll`/`hd`/`wide` lesen während des Laufs nur; `slotmenu.rs` (`--slot-names`) enthält bereits begrenzte Laufzeit-Schreibzugriffe und Gast-Aufrufe für Menü-/Speicherslot-Zustand. Schreibzugriffe auf Einheiten-/Auftragszustand sind davon nicht abgeleitet und bleiben eine gesondert zu prüfende Kategorie. Empfohlen, nicht bewiesen: Befehle als synthetische Original-Eingaben und zunächst nur Einzelspieler. Abnahme: dokumentierte Savegame-/LAN-Entscheidung, RE-Befunde mit Quelle und Grenzen, Originalverhalten als regressionsgetesteter Default, Savegame-Rundlauf und geklärte Veröffentlichungsgrenzen. **[Offen]** Einheitenstrukturen, Auftrags-Funktionen, Savegame-Inhalt und LAN-Langzeitsynchronisation.

**Stand (27.12.2026):** Nur die lesende Vorklärung ist erfolgt (`S3-UNITCONTROL`).

## Priorisierte Reihenfolge-Empfehlung

Die Spieluhr (G0) ist geklärt, Ziel 5 und die Mechanik von Ziel 6 stehen als Optionen. Als Nächstes:

1. Ziel 4 fortsetzen: Neugestaltung mit der Musterszene, eigener Boden und Oberfläche.
2. Offene Abnahmen nachholen: Ziele 1 und 5 auf echtem Bildschirm, Kampagne und Mehrspieler im Breitbild.
3. Ziel 7 erst nach Savegame-, LAN- und Rechtsklärung; lesende Klärung kann parallel laufen, solange nichts geschrieben wird.

## Spätere Ziele

Noch ohne Arbeitspakete und Reihenfolge:

- Mehrspieler im LAN prüfen und Online-Spiel ermöglichen
- Cutscenes verlustfrei hochskalieren
- Touchscreens und Gesten auf Trackpads
- Raytracing oder Pathtracing und Lossless Scaling

## Annahmen vs. Belegtes (Übersicht)

**[Belegt für die genannten Messbedingungen]** Uhr-Startwert 0, +4-Schritte, Median 64 ms unter SDL-Dummy-Bedingungen, Pause-Verhalten, untersuchten Menü-Fälle und Lade-Reset in den geprüften Fällen. **[Belegt differenziert]** vorhandene lesende Hook-Pfade und der begrenzte schreibende `slotmenu`-Präzedenzfall. **[Offen]** Überlauf in der Praxis, Geschwindigkeitsabhängigkeit, weitere Spielkontexte, saisonrelevante Motive, Einheiten-/Auftragsstrukturen, Savegame-Inhalt und LAN-Langzeitsynchronisation. **[Annahme]** ein fehlender Original-Tag-Nacht-Zyklus und die Beschränkbarkeit von Ziel 7 auf den Einzelspieler. **[Offen zur rechtlichen Prüfung]** ältere Analyse-Doku, Adresskonstanten im Code, Commit-Nachrichten und Git-History.

## Funktionswünsche

Noch nicht eingeplant; Umfang und Reihenfolge sind offen.

### Speicherslots selbst benennen

**Wunsch:** Spielstände sollen beim Speichern einen eigenen Namen erhalten können, der auch beim Laden sichtbar ist. Die Eingabe findet direkt im Speichermenü des Spiels statt, nicht im Launcher.

**Stand:** Umgesetzt mit `s3play --slot-names` (standardmäßig aus). Die Namen stehen in `Save/slotnames.txt`, Format und Dateinamen der Spielstände bleiben unverändert. Belegte Slots fragen vor dem Überschreiben nach. Bedienung: `s3/README.md`.

**Noch zu prüfen:** Slotnamen im Breitbild und das Beenden der Partie, während ein Name getippt wird.

### Programmtexte auf Deutsch und Englisch

**Wunsch:** Launcher und Meldungen von `s3play` in beiden Sprachen des Repositorys, Deutsch zuerst.

**Stand (27.12.2026):** Umgesetzt. Die Sprache folgt dem System, wählbar im Launcher und mit `--lang`. Automatisiert ohne das Spiel getestet, Englisch auch von Hand mit dem echten Spiel. Belege: `S3-LAUNCHER`.

**Noch zu prüfen:** ein Screenreader.

## Querschnitt und Abschlusskriterium

- Vor Implementierungsbeginn den jeweiligen Ist-Zustand und offene Fragen in `EVIDENZREGISTER.md` festhalten.
- Nach jeder Änderung Tests, manuelle Prüfung und verbleibende Grenzen getrennt ausweisen.
- Den veröffentlichten Stand im README und in den Stand-Absätzen dieser Roadmap pflegen; die root-`STATUS.md` bleibt ausschließlich lokal.
- Ein Ziel ist erst abgeschlossen, wenn Code, Dokumentation, Regressionstests und Abnahmekriterien gemeinsam erfüllt sind.

## Ausdrückliche Nicht-Ziele

- Verzerrendes Stretching oder beschneidendes Cropping als vermeintliches echtes Widescreen.
- Eine standardmäßig erzwungene neue Steuerung oder ein entfernter Software-Renderer.
- Veröffentlichung von Spielinhalten, daraus hochgerechneten Grafiken, Nachbildungen ohne geklärte Rechte, generiertem Code, Savegames, Logs oder gebauten Spiel-Binaries.
