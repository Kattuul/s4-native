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

**Stand (27.12.2026):** Breitbild 1072×600 und 1280×720 ist mit `--resolution` umgesetzt, die Menüs bleiben bei 800×600. Mit `--refresh` zeichnet das Spiel in der Rate des Monitors; `--output` (AP 4K-03) wählt die Ausgabegröße ausdrücklich und unabhängig von der Spielauflösung (4K-Präsentation des logischen 1280×720-Bilds). `--preset` (01.01.2027) fasst beides zu vier Stufen zusammen: Original, 1080p, WQHD und 4K, auch im Launcher (`S3-PRESET`). Offen: größere Kartenausschnitte für WQHD und 4K, Kampagne, Mehrspieler und Filme im Breitbild, Monitore über 75 Hz (mangels Hardware nur synthetisch belegt, S4-4K-03). Belege: `S3-WIDE`, `S3-REFRESH`, `S4-4K-03`. **AP 4K-06 (Gesamtabnahme):** Die Kette 4K-01 bis 4K-05 ist technisch abnahmereif für die belegten Bedingungen; offen bleiben physische 4K-Ausgabe, Raten über 75 Hz und interaktive Mausprüfung bei Faktor 3/4K (Details: `S4-4K-06`, `docs/abnahme-4k.md`).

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

**Ist-Zustand:** Die Präsentationsgrenze ist festgelegt: Der Gast veröffentlicht RGBA8-Bilder (`s4_host::present::Frame`); Renderer, Skalierung, Letterbox und Mauskoordinaten liegen im Frontend.

`s3play --renderer auto|opengl|vulkan|gpu|software` wählt den SDL-Renderer aus; Formatvertrag, Geräte- und VSync-Trace, Fallback-Kette und Validierungs-Opt-in sind vorhanden.

Vulkan- und SDL_GPU-Läufe sowie Readback-Vergleiche sind auf dem Referenzsystem belegt (Details: `S3-RENDERER`, `S3-RENDERER-INFO`, `S3-RENDERER-ROBUST`, `S3-RENDERER-GPU`, `S3-RENDERER-ACCEPT`). Die Präsentationsgrenze und Renderer-Kette sind für die dokumentierten Bedingungen abgenommen.

**Das Spiel zeichnet seine Grafik weiterhin auf der CPU.** `--renderer vulkan` präsentiert das fertige CPU-Bild über SDLs Vulkan-Backend; SDL besitzt Surface und Swapchain und bietet keine benutzerdefinierten Passes.

Ein eigener Vulkan-Pfad mit Geräte-/Surface-Auswahl und ein produktiver GPU-Spiele-Renderer fehlen. Die vorhandene wgpu-Schicht und `tools/fsr1probe` können als Ausgangspunkt dienen, sind aber keine produktive S3-Integration.

**Empfohlene Arbeitspakete:**

1. **Umfang festlegen:** Zuerst bestimmen, welche Stufen auf Vulkan verlagert werden — Präsentation, Filter/Passes oder Teile der tatsächlichen Spielzeichnung. Die Spiellogik bleibt davon ausdrücklich unberührt.

2. **Zeichenweg erfassen:** Die verwendeten DirectDraw-/GDI-Zeichenwege und die HD-Komposition inventarisieren und eine Backend-Schnittstelle für die Zeichenbefehle definieren. Der Softwarepfad bleibt Referenz und Fallback.

3. **Vulkan-Grundlage schaffen:** Geräte und Queues, Surface/Swapchain, Texturformate und Farbraum, Render-Passes, Pipelines, Shader, Synchronisation, Resize/Monitorwechsel, VSync, Validierung, Device Lost und Ressourcenlebensdauer definieren und umsetzen. Dabei bewusst zwischen einem eigenen Vulkan-Pfad, SDL_GPU und wgpu entscheiden.

4. **Schrittweise migrieren:** Zuerst einen eigenen Präsentationspfad für vorhandene Frames als technischen Meilenstein bauen — das ist noch kein GPU-Spiele-Renderer. Danach einen ersten tatsächlichen Zeichenpass, etwa für Boden oder Sprites, dann weitere Grafikarten, HUD/Text sowie HD-Komposition und Filter auf die GPU verlagern.

5. **Datenpfad optimieren:** GPU-Zwischenergebnisse möglichst ohne CPU-Readback und vermeidbare Vollbild-Uploads zwischen den Passes halten. Upload, Präsentation und Abschluss der GPU-Arbeit Ende-zu-Ende messen; die vorhandenen 4K-Upload-Messungen zeigen die relevante Flaschenhalsstelle.

**Offener Punkt: HD-Bild ohne Umweg über eine größere Zwischengröße (01.01.2027).** Mit `--hd` setzt die CPU das Bild immer im ganzzahligen Faktor 2 oder 3 zusammen, auch wenn die Ausgabe kleiner ist. Bei der Stufe `1080p` entstehen so 2560×1440 Bildpunkte, die danach auf 1920×1080 verkleinert werden; direkt in der Ausgabegröße wären es rund 44 % weniger.

- *Kosten heute:* Das Zusammensetzen dauert bei `1080p` etwa so lange wie bei `wqhd`, im Median 4,8 und 4,4 ms (Einzelläufe). Das Verkleinern selbst fällt auf der CPU-Seite kaum auf; die GPU-Zeit ist nicht erfasst (`S3-PRESET`). Der mögliche Gewinn ist noch nicht gemessen.
- *Bevorzugter Weg:* Die HD-Komposition im Rahmen der Arbeitspakete 2 bis 5 auf die GPU verlagern und dort direkt in der Ausgabegröße zeichnen. Das hilft jeder Stufe und vermeidet zugleich den Upload des fertigen Vollbilds.
- *Alternative:* Ein CPU-Faktor 1,5 mit eigenen Grafikpaketen. Er hilft nur `1080p` und ist erst sinnvoll, wenn diese Stufe in großen Siedlungen nachweislich zu langsam ist.
- *Vorarbeiten:* [PR 36](https://github.com/Kattuul/terra-renovata/pull/36) enthält die Renderer-Auswahl samt Vulkan und SDL_GPU, die Aufstellung, welche Stufe auf CPU oder GPU läuft (`S3-RENDERER-GPU`), die Abnahmematrix (`S3-RENDERER-ACCEPT`), die Messgrundlage (`docs/messgrundlage-4k.md`) und `tools/fsr1probe` als Beispiel für eigene GPU-Passes. Sie verlagern die Komposition noch nicht auf die GPU. Ihre Messungen zeigen außerdem, dass der Upload eines 4K-Bilds über SDLs Vulkan-Renderer im Median 53,6 ms CPU-Zeit kostet (`docs/abnahme-4k.md`); `--renderer vulkan` allein löst den Punkt also nicht.
- *Erledigt, wenn:* für `1080p` kein größeres Zwischenbild mehr entsteht, der Bildvergleich mit dem heutigen Ergebnis keine sichtbaren Nähte oder Lagefehler zeigt und die Ende-zu-Ende-Zeit in einer großen Siedlung vorher und nachher gemessen ist.

**Offener Punkt: Boden beim schnellen Kartenverschieben auf der GPU zeichnen (01.01.2027).** Der eigene Boden (`--hd-ground eigen`) entsteht auf der CPU. Solange nur schmale Streifen neu ins Bild kommen, reicht das. Bei schnellen Bewegungen und Kartensprüngen muss ein großer Teil des Bilds in einem einzigen Schritt entstehen.

- *Kosten ohne die Zwischenlösung:* In einem gemessenen Spiellauf (Stufe `4k`, Monitor mit 2560×1440 und 75 Hz, ein Lauf) brauchten in Abschnitten mit viel Bewegung 11 bis 24 % der Bilder länger als 13,3 ms, meist 20 bis 40 ms. Rund 15 Bilder lagen um 100 ms; dort kostete das Bild 1,0 bis 1,8 s Rechenzeit über alle Kerne. In Ruhe sind es rund 7 ms.
- *Bevorzugter Weg:* Den Boden als ersten eigenen Zeichenpass aus Arbeitspaket 4 auf die dGPU verlagern: Kartenecken, Licht und Bodenkacheln als Puffer und Texturen, Farbe und Wasser im Shader. Das Ergebnis bleibt nach Arbeitspaket 5 auf der GPU. Ohne den zweiten Teil frisst der Upload den Gewinn wieder auf.
- *Zwischenlösung auf der CPU:* Neue Flächen bei schnellen Bewegungen zuerst gröber zeichnen und in den nächsten Bildern scharf nachziehen. Sie ist umgesetzt und gemessen (`S3-BODEN-SCROLL` im Evidenzregister), ersetzt den GPU-Weg aber nicht.
- *Erledigt, wenn:* schnelles Verschieben und Kartensprünge ohne gröberes Vorzeichnen unter der Bildzeit des Monitors bleiben, der Bildvergleich mit dem CPU-Boden keine sichtbaren Abweichungen zeigt und der Softwarepfad als Fallback erhalten ist.

**Abnahme:** Für jedes Inkrement gelten folgende Kriterien:

- Ausdrückliche Auswahl und unveränderter Softwarepfad mit Fallback.
- Bildvergleiche gegen die Software-Referenz.
- Resize/Monitorwechsel sowie Validierungs-, Format- und Ressourcenfehler behoben oder dokumentiert.
- Reproduzierbare Ende-zu-Ende-Messbedingungen und Ergebnisse in `EVIDENZREGISTER.md`.
- Spiellogik, Gastkoordinaten und Savegames unverändert.
- Deutsche und englische Dokumentation synchron.

**Empfehlung:** FSR erst nach den Arbeitspaketen 1–5 prüfen, standardmäßig aus und mit Software-Fallback; bis dahin bleibt es ein Prototyp.

**Grenzen der bisherigen Evidenz:** Readback ist nicht mit physischen Monitorpixeln gleichzusetzen.

Nicht vollständig belegt sind reale Device-Lost-Fälle, interaktive Größenänderungen und Monitorwechsel unter Wayland, Software-VSync, die OpenGL-Gerätezuordnung und die Gastframe-Lebensdauer bis zum sauberen Spielende. Offen ist außerdem ein optionaler GPU-Scale2x-Pass.

Die FSR-Messungen sind offscreen und beweisen keinen End-to-End-Gewinn. Details und Messbedingungen: `S3-RENDERER-ACCEPT`, `S4-4K-05`, `S4-4K-06` und `docs/fsr1-prototype.md`.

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

**Stand bewegte Grafiken (02.01.2027):** Ein HD-Paket kann zu einer Grafik bis zu 63 weitere Bilder enthalten, die `s3play --hd` nacheinander zeigt, zum Beispiel für eine wehende Fahne. Umgesetzt und mit künstlichen Bildern getestet; die Sichtprüfung im Spiel ist an einem Gebäude mit wehender Fahne bestanden. Format: `docs/blender-export.md`; Beleg: „S3-HD, bewegte Grafiken“ in `EVIDENZREGISTER.md`.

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

## Ideensammlung aus dem Brainstorming (02.01.2027)

Ideen des Maintainers. Sie sind noch nicht zugesagt, haben keine Reihenfolge und keine Arbeitspakete; diese werden als Nächstes nach Aufwand und Komplexität geschnürt. Die Einordnung ist eine erste Einschätzung ohne Untersuchung am Spiel.

### Nur Darstellung (passt zu Ziel 4)

- **Wasser am Wasserwerk:** Wasser fließt sichtbar in das Becken am Gebäude. Bewegte HD-Grafiken gibt es schon.
- **Schiffsbau:** verbesserte Animation.
- **Tragegestell:** Siedler tragen Rohstoffe und Waren auf einem Gestell statt in den Händen. Vor dem Modellieren der Figuren entscheiden.
- **Gesichter:** leicht abweichende Gesichter je Figur eines Volkes für mehr Lebendigkeit. Offen ist, ob sich eine Figur dauerhaft wiedererkennen lässt und ob man den Unterschied bei der Figurengröße sieht.

### Jahreszeiten (ergänzt Ziel 6)

- Jahreszeiten in einem Rhythmus, der noch zeitlich festzulegen ist; eventuell auch Dürreperioden und Ähnliches. Ziel 6 ändert bisher nur die Grafik; Folgen für das Spiel wären neue Spielregeln.

### Neue Spielregeln

Diese Ideen ändern die Spiellogik und gehen damit über die bisherigen Ziele hinaus. Vor jeder Zusage sind zu klären: Machbarkeit in der gehobenen `S3.EXE`, Wegfindung, Computergegner, Spielstände, Mehrspieler und rechtliche Fragen. Sie wären abschaltbar; das Originalverhalten bliebe Standard.

- **Mauern mit Toren**, ähnlich wie in *Age of Empires II*.
- **Straßenbau mit Brücken**, eventuell nur für die Römer.
- **Sümpfe trockenlegen**, um Land zu gewinnen.
- **Staudämme**, die auch als Waffe wirken: Reißt der Gegner sie ein, entsteht eine Flutwelle.
- **Wassermühlen**, die nur an Fließgewässern gebaut werden dürfen.
- **Steinbrüche in Gebirgen.**
- **Pferdezucht** als Ergänzung zur Eselzucht.
- **Transportkarren** für Rohstoffe und Waren, gezogen von Eseln oder Pferden.
- **Anbau weiterer Lebensmittel** neben Getreide.
- **Kriegsschiffe und Fischerboote.**
- **Leuchttürme**, die Navigation und Geschwindigkeit der Schiffe verbessern, vor allem im Dunkeln.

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

### Launcher nach Völkern gestalten

**Wunsch:** Der Launcher soll für Laien verständlich sein und sich in Bildern und Farben an den Völkern des Spiels orientieren.

**Stand (01.01.2027):** Umgesetzt: Startseite mit zwei Fragen (Aussehen, Bildgröße), Lieblingsvolk, helle und dunkle Ansicht, Monitor mit Modellname und Bildrate. Die Gestaltung ändert nichts an den Optionen für `s3play`. Automatisiert mit einer Attrappe anstelle des Spiels getestet, das echte Spiel von Hand in WQHD. Belege: `S3-LAUNCHER`.

**Noch zu prüfen:** ein Screenreader, das Öffnen der Links im Browser und große Systemschrift mit dem Schalter für hell und dunkel.

## Querschnitt und Abschlusskriterium

- Vor Implementierungsbeginn den jeweiligen Ist-Zustand und offene Fragen in `EVIDENZREGISTER.md` festhalten.
- Nach jeder Änderung Tests, manuelle Prüfung und verbleibende Grenzen getrennt ausweisen.
- Den veröffentlichten Stand im README und in den Stand-Absätzen dieser Roadmap pflegen; die root-`STATUS.md` bleibt ausschließlich lokal.
- Ein Ziel ist erst abgeschlossen, wenn Code, Dokumentation, Regressionstests und Abnahmekriterien gemeinsam erfüllt sind.

## Ausdrückliche Nicht-Ziele

- Verzerrendes Stretching oder beschneidendes Cropping als vermeintliches echtes Widescreen.
- Eine standardmäßig erzwungene neue Steuerung oder ein entfernter Software-Renderer.
- Veröffentlichung von Spielinhalten, daraus hochgerechneten Grafiken, Nachbildungen ohne geklärte Rechte, generiertem Code, Savegames, Logs oder gebauten Spiel-Binaries.
