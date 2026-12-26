# Evidenzregister

Dieses Register ist ausdrücklich **LLM- und Harness-agnostisch**. Es hängt weder von einem bestimmten Sprachmodell noch von einem bestimmten Automatisierungs- oder Ausführungssystem ab; entscheidend sind nachvollziehbare Quellen, Beobachtungen und Reproduktion.

## 1. Beweisführung

| Stufe | Bedeutung |
|---|---|
| **Bestätigt** | Ein benannter Befehl oder Test wurde ausgeführt und sein Ergebnis aufgezeichnet. |
| **Lokal beobachtet** | Eine manuelle Beobachtung ist dokumentiert, aber noch nicht allgemein oder automatisiert abgesichert. |
| **Offen** | Es liegt noch kein ausreichender Nachweis vor; die Aussage ist keine zugesicherte Eigenschaft. |

Der Veröffentlichungsstand ergibt sich allein aus Git-Historie und Remotes, nicht aus einem Eintrag in diesem Register. Lokale Logs, Screenshots und Spieledateien werden nicht zum Beleg veröffentlicht.

## 2. Architekturbasis

- `docs/ARCHITECTURE.md` beschreibt den lokal erzeugten Lift-Code, die Laufzeit, die Windows-/DirectDraw-Schicht und das SDL-Frontend.
- `s3/play/src/main.rs` besitzt die S3-Fenster-, Eingabe- und Präsentationslogik.
- Die originalen S3-Bildmodi sind 640×480, 800×600 und 1024×768; das Spiel rendert auf der CPU.
- Eine größere Ausgabetextur ist noch kein echtes Widescreen: Sie verändert zunächst nur die Präsentation, nicht den sichtbaren Spielausschnitt oder das HUD-Layout.

## 3. Lokale S3-Änderungen

### S3-DISPLAY sowie Hz/VSync

**Technischer Zusammenhang:** `displays()` in `s3/play/src/main.rs` liest Monitore über SDL. Die Auswahl `list`, `primary`, `largest`, Index oder Name bestimmt das Ziel-Display; dessen nutzbare Fläche beeinflusst die automatische Fenstergröße. Die aktuelle Bildwiederholrate kommt aus dem SDL-Displaymodus. VSync wird über `S4_VSYNC` angefordert.

**Evidenz:** `--display list` erkannte lokal zwei Monitore mit 2560×1440 und 1920×1080. Ein lokaler Vollbildlauf auf dem WQHD-Monitor protokollierte 74,99 Hz und die Anforderung von VSync. **Stufe: lokal beobachtet.**

**Grenzen:** Keine Matrix aus Treibern, Display-Servern, Hotplug-Fällen oder Monitoren. Der Rückgabewert von `SDL_SetRenderVSync` wird derzeit nicht ausgewertet; aus der Logzeile allein folgt keine nachgewiesene VSync-Wirkung. Die Hz-Erkennung ersetzt keine eigene Frame-Pacing-Prüfung.

### S3-FILTER

**Technischer Zusammenhang:** `s3/play/src/filter.rs` erzeugt optional eine 2×-Textur mit Scale2x oder HQ2x. Der Gastframe und seine Koordinaten bleiben unverändert; gefilterte Frames werden zwischengespeichert und bei jedem neuen Gastframe invalidiert. Die Mausumrechnung berücksichtigt den Filterfaktor. `--scale integer` wird zusammen mit einem aktiven Filter abgelehnt.

**Evidenz:** `cargo test --target x86_64-unknown-linux-gnu -p s3-play filter::tests` lieferte lokal 5/5 bestandene Tests. Der Release-Build war erfolgreich. Lokale Läufe protokollierten 800×600 → 1600×1200 und 1024×768 → 2048×1536. **Stufe: bestätigt für diese Aufrufe und Testfälle.**

**Grenzen:** Kein automatisierter visueller A/B-Vergleich und keine Benchmark-Aussage zu CPU-Kosten. Vor dem ersten Frame ist die logische Präsentation zunächst auf 800×600 mit Filterfaktor eingestellt; dieses Übergangsverhalten ist noch gesondert zu prüfen. HQ2x verwendet die in `docs/LEGAL.md` dokumentierte Abhängigkeit `hqx`; die Filter erzeugen kein Widescreen.

### S3-COLOR und S3-DUMPS

**Technischer Zusammenhang:** Die Frame-Daten liegen byteweise als RGBA vor. Auf Little-Endian-Systemen wurde das SDL-Texturformat auf `XBGR8888` umgestellt. PPM-Dumps lesen nun vier Bytes pro Pixel und schreiben nur RGB.

**Evidenz:** Ein temporärer SDL-Einzeltest zeigte bei `XRGB8888` vertauschte Rot-/Blauwerte und bei `XBGR8888` die erwartete Reihenfolge. Ein lokaler 800×600-PPM-Dump hatte einen Body von exakt 1.440.000 Bytes. **Stufe: lokal beobachtet.**

**Grenzen:** Der temporäre SDL-Gegencheck ist noch kein dauerhafter Repository-Test. Die visuelle Farbwirkung im Spiel bleibt gesondert zu beurteilen.

### S3-WIDE

**Technischer Zusammenhang:** `--resolution 1072x600` (oder `wide`) zeigt in der Partie einen 896 statt 624 Pixel breiten Kartenausschnitt mit dem HUD des 800×600-Modus. Menüs bleiben bei 800×600. Der gehobene Code liest die Größen aus Gastspeicher (`tools/lift_s3.sh`, `s3/play/src/wide.rs`); ohne Breitbild stehen dort die Originalkonstanten. Zwei Vergleiche des Originals rechnen senkrecht mit der Breite des Kartenausschnitts (`0x51b528` Kameragrenze, `0x54cdcb` Neuzeichnen nach Sprüngen nach oben) und werden im Breitbild begrenzt. Ohne die zweite Begrenzung schrieb das Spiel hinter seinen Zeichenpuffer und brach ab.

**Evidenz (23.12.2026, Linux-Port auf Bazzite):** 4:3 vor und nach der Änderung: 640×480 und 1024×768 mit je 20 gleichen Speicherabzügen; bei 800×600 wich im ersten Lauf ein Kamera-Byte in 2 von 20 Abzügen ab (auch mit dem Build vor der letzten Korrektur beobachtet), drei weitere Läufe waren gleich. Breitbild: 10 Wiederholungen der zuvor abbrechenden Klickfolge und zwei Läufe von je 640 Sekunden ohne Abbruch; nach 12 großen Kamerasprüngen war der Kartenausschnitt pixelgleich mit einem vollständig neu gezeichneten Bild. **Stufe: bestätigt für diese Läufe.** Von Hand geprüft: Auswahlrahmen, Platzieren von Gebäuden, Speichern und Laden, Ton. **Stufe: lokal beobachtet.**

**Grenzen:** Nur diese eine Größe. Das Spiel legt sichtbare Kacheln in einem ungeprüften Raster von 130×130 Einträgen ab; 1920×1080 würde es überschreiten. Nicht geprüft: Kampagne, Mehrspieler, Filme, Bildrate, das Original unter Windows oder Wine. F3 (1024×768) ist im Breitbild ohne Funktion.

### S3-LAUNCHER

**Technischer Zusammenhang:** Der Launcher liegt in `s3/launcher` (Python, GTK 4, libadwaita). `kern.py` setzt aus der Auswahl die Optionen von `s3play` zusammen und lässt Kombinationen weg, die `s3play` ablehnt (HD mit Kantenfilter oder ganzzahliger Skalierung). `s3-starten.sh` sucht `s3play` in `target/` und eine Rasterschrift in einem vorhandenen Proton. Weil `s3play` nach einem abgefangenen Fehler im Spielcode mit Code 0 endet, liest der Launcher zusätzlich das Protokoll. Angeboten werden nur vorhandene Optionen.

**Evidenz (24.12.2026, Bazzite, Python 3.15, GTK 4.24, libadwaita 1.10):** Aus einem frischen Klon, mit einer Attrappe statt des Spiels: 28/28 Tests in `tests/test_kern.py` und 15/15 in `tests/test_oberflaeche.py` bestanden. `tests/bedientest.sh` bediente das Fenster nur mit der Tastatur, las über AT-SPI die richtige Auswahl und fand kein Bedienelement ohne Namen. **Stufe: bestätigt für diese Tests.** Von Hand hat der Maintainer „Original“ und „HD“ mit dem echten Spiel gestartet, beides lief. Das war die lokale Fassung vor der Übernahme, mit anderem Startskript und anderen Suchorten. Die Fassung aus diesem Repository hat er danach ebenfalls von Hand getestet und auf Anhieb keine Fehler gefunden. **Stufe: lokal beobachtet.**

**Grenzen:** Mit der Fassung in diesem Repository ist nur ein Spielstart belegt (HD, 1280×720), „Original“ und 4:3 noch nicht. Im getesteten Klon lag kein gebautes `s3play`; die Suche in `target/` ist nur mit der Attrappe geprüft. Nicht geprüft: Screenreader, ein echter Absturz (nur nachgestellte), andere Distributionen, ältere Versionen von GTK und libadwaita. Die CI führt die Tests des Launchers nicht aus.

### S3-HD

**Technischer Zusammenhang:** `s3play --hd` (standardmäßig aus) setzt ein Bild in doppelter Auflösung zusammen. Zwei Haltepunkte im gehobenen Code vor und nach den Zeichenschleifen (`0x4b34d1`, `0x4b366a`, `tools/lift_s3.sh`) kopieren den Boden, die Objektliste und das fertige Bild; das Spiel liest und schreibt nichts anderes als sonst. `s3/play/src/hd.rs` zeichnet daraus auf der CPU Boden, Schatten, Gebäude und Figuren samt Spielerfarbe neu und legt alles, was das Spiel danach gezeichnet hat, verdoppelt darüber. Die großen Grafiken liest `s3/play/src/hdpack.rs` aus Paketen, die `tools/hd/make_packs.py` lokal aus der eigenen Kopie erzeugt. Fehlt ein Paket, wird das Original verdoppelt.

**Evidenz (24.12.2026, Bazzite, unsichtbare Läufe bei 1280×720):** Mit `S3_HD_CHECK=1` war in je einem Lauf mit allen vier Völkern jedes der je 2000 gemeldeten Bilder pixelgleich mit dem verdoppelten Originalbild. 51 Rust-Tests von `s3-play` (12 davon für `--hd`) und 13 Tests in `tools/hd/test_packs.py` bestehen; sie benutzen künstliche Bilder. Ohne Pakete meldet das Programm den fehlenden Ordner und verdoppelt. Mit Paketen liefen zwei Partien bis zum Ende der Messung (je 500 Bilder: Median 3,1 bis 4,8 ms, 99 % bis 6,0 ms, beim Laden je ein Einzelwert von 32 und 38 ms). Ohne `--hd` waren in zwei Läufen 9 von 10 Vergleichsbildern gleich mit einem Bau ohne diese Änderung; das eine abweichende stammt aus der Startphase (nach 3,5 s), im zweiten Lauf war es gleich. Je 20-mal Beenden mit und ohne `--hd` ergab 40-mal Code 0.
**Stufe: bestätigt für diese Läufe.** Der weiche Boden und die Grafiken mit eigenen Paketen wurden mit einem früheren Stand dieses Codes im Spiel angesehen. **Stufe: lokal beobachtet.**

**Grenzen:** Nur die S3.EXE der GOG-Ausgabe; andere Dateien werden nur verdoppelt. Schrift, Menüs und Oberfläche sind verdoppelt, der Boden weich vergrößert. Schiffe wurden im Spiel nicht gesehen, die Bildzeit großer Kämpfe wurde nicht ohne Nebenlast gemessen. Die Grafiken stammen aus einem KI-Verfahren und weichen in Einzelheiten vom Original ab; wie gut sie aussehen, prüft kein Test. Die CI baut `s3-play` nur, seine Tests laufen dort nicht.

### S3-HD, eigener Boden

**Technischer Zusammenhang:** `--hd-ground eigen` (nur mit `--hd`, standardmäßig aus) zeichnet den Boden neu. Am ersten Haltepunkt (`0x4b34d1`) liest `s3/play/src/karte.rs` zusätzlich Höhe, Helligkeit und Bodenart der Ecken aus dem Bildobjekt des Spiels; geschrieben wird nichts. `s3/play/src/boden.rs` zeichnet daraus auf der CPU Bodenarten, Übergänge, Wege und bewegtes Wasser, mit AVX2 oder ohne. Beim Scrollen entstehen nur die neuen Stücke. Die Kacheln (`S3_HD_BODEN`) erzeugen `tools/hd/render_grass.py`, `render_ground.py` und `make_ground.py` lokal. Die Wellenbilder des Spiels (Datei 01, `0x198c5c` bis `0x19f9ae`) entfallen auf diesem Boden.

**Evidenz (25.12.2026, Bazzite, unsichtbare Läufe bei 1280×720):** Alle 72 Rust-Tests von `s3-play` (7 davon für den eigenen Boden) und 16 Tests in `tools/hd/test_packs.py` bestehen; sie benutzen künstliche Daten. Mit AVX2 und ohne entsteht in den Tests dasselbe Bild. Ohne Kacheldatei und mit einer abgeschnittenen meldet das Programm den Grund; der Boden war auf je zwei Spielbildern derselbe wie mit `--hd-ground soft`, Unterschiede gab es nur bei Bewegtem. **Stufe: bestätigt für diese Läufe.** Gras, Sand, Fels, Wüste, Sumpf, Schlamm, Schnee, Wege, Bäche, Teich und Meer wurden mit einem früheren Stand dieses Codes im Spiel angesehen. Gemessen wurde ebenfalls mit einem früheren Stand: sieben Kartensprünge auf „Vulkanauge“ 47 bis 85 ms, Scrollen im Median 3,5 ms, 99 % bis 7,4 ms. **Stufe: lokal beobachtet.**

**Grenzen:** Kartensprünge und das erste Bild nach dem Laden dauern deutlich länger als ein Bild bei 75 Hz (13 ms). Lava kam auf keiner der 178 geprüften Karten vor und wurde nur als nachgestelltes Einzelbild angesehen. Das Spiel nutzt Faktor 2; Faktor 3 ist nur in Tests und einem Vergleichsprogramm gelaufen. Auf anderen Prozessoren als x86-64 wurde nichts ausgeführt. Nach dem Scrollen können einzelne Farbwerte um eine Stufe von einem ganz neu gezeichneten Bild abweichen (Rundung).

### S3-CLOCK

**Technischer Zusammenhang:** Die Spieluhr ist ein 32-Bit-Dword bei `data+0x2d2d8` (`data` = `[object+0x3a0]`; Konstante `CLOCK` in `s3/play/src/gamestate.rs:20`). Der einzige Schreibzugriff im gesamten Lift ist `add dword ptr [eax+2D2D8h],4` bei `0x53dda5` in der Map-Loop `s3_0053db30` (`s3/lifted/s3main-p33/src/lifted_000.rs:11771`) – +4 pro Durchlauf. Das Inkrement wird übersprungen (Sprung nach `0x53e6d3`), wenn `[0x7dfd44]!=0` (`0x53dd63`), `[0x7dfd30]==0` (`0x53dd7e`) oder `paused==1` (`mov eax,[ebp+220h]` :11734, `cmp eax,edi` mit `edi=1` aus `0x53db5b` :11165, `je` :11743); `paused==2` wird zu 1 normalisiert (`0x53dd92`–`0x53dd97`, :11747–11756), dann läuft das +4 weiter. Der Hook `0x53dcc6` (`tools/lift_s3.sh:40`; p33:11537) ist `slotmenu::FRAME` (`s3/play/src/slotmenu.rs:24`) und liegt vor dem +4; dort liest `look()` über `on_hook` die Uhr (`gamestate.rs:56–63, 66–93`). Klick-Zeitbasis: bei `0x534369`–`0x534380` wird `Uhr − [0x7dfd70]` gegen 15 (`0x0F`) verglichen (`s3/lifted/s3main-p26/src/lifted_001.rs:69501–69529`); `0x534ab2`–`0x534ab8` kopiert die Uhr nach `PRESSED_AT` (:71627–71632; Rechtsklick gemäß Doku `gamestate.rs:26–27`). Das deckt sich mit `s3/play/src/mousescroll.rs:14–15` (Schwelle 15, Port `HELD = 15+4 = 19`) und `wrapping_sub` (:226). Die savegame-nahe Kopie `0x508fa0` (`s3/lifted/s3main-p24/src/lifted_003.rs:1777–1822`) schreibt feldweise `data+0x2d2d0` (32 Bit), `+0x2d2dc`, `+0x2d2de`, `+0x2d2e0` (je 16 Bit) sowie `+0x2d260` (:1762) und lässt `0x2d2d8` aus; im gesamten p24 gibt es keinen `2D2D8`-Zugriff. Bit 0x20 des Uhr-Bytes gatet bei `0x51f77e` (`test byte ptr [eax+2D2D8h],20h`, `s3/lifted/s3main-p25/src/lifted_005.rs:2320`) die Inkremente des Zählers `data+0x2d2c8` (:2338 `inc`, :2360 `add …,2`).

**Evidenz (26.12.2026, statische Analyse des Lifts, Linux-Port):** Alle Belege per grep und Direktlektüre in `s3/lifted/` und `s3/play/src/` gegengeprüft – Kernbefunde vom Hauptagenten per grep verifiziert, in dieser Session unabhängig nachgeprüft (repo-weiter grep über alle 55 `2D2D8`-Stellen; `p47/lifted_002.rs:2058` ist eine Adresskollision `0062d2d8 jmp`, kein Uhr-Zugriff; `0x534375`/`0x534ab2` erscheinen wegen Part-Überlappung doppelt in p26–p32). **Stufe: bestätigt (statisch)** für: einziger Schreibzugriff +4 je Map-Loop-Durchlauf; Pause-/Skip-Bedingungen inklusive 2→1-Normalisierung; Hook `0x53dcc6` vor dem +4; Klick-Schwelle 15 und Uhr-Kopie nach `PRESSED_AT`; Auslassen von `0x2d2d8` in der `0x508fa0`-Kopie; Fehlen jedes weiteren Uhr-Schreibzugriffs im Lift. **Stufe: offen** (empirisch, bislang kein Laufzeittest): absolute Rate (64 ms je +4 steht nur als Kommentar in `mousescroll.rs:14`; das Testmodell `:298–300` ist eine Testannahme), ob `0x508fa0` wirklich der Lade-Pfad ist und wie sich die Uhr beim Laden verhält (weiterlaufen/springen/Reset), Startwert (0 durch genullten Objektspeicher vermutet; Allokation `0x53c62f`–`0x53c645`, p33:4534–4554, kein expliziter Init-Schreibzugriff im Lift) und Überlaufverhalten. Zur Klärung dient `S3_CLOCK_TRACE`: auf diesem Branch umgesetzt (26.12.2026; `gamestate.rs:44–53` `enable_clock_trace`, `:85–93` Logblock in `look()` nach `drop(seen)` :84, `:122–126` `clock_tracing()`; `main.rs:1242–1243` Aktivierung allein über die Env-Variable; Logformat `clock trace: frames=<n> clock=<i32> dclock=<Δ> dt_ms=<Wall-ms> paused=<0/1> pressed_at=<i32>`). Geplante Messreihe: Speichern/Laden, Pause, Geschwindigkeitsstufen.

**Grenzen:** Statische Analyse nur für die eine S3.EXE (SHA256-Gate `gamestate.rs:34–53`); Blockkopien mit berechneter Basis (z. B. Helper in gemergten Funktionen wie `s3_00509980_at`, p24:4724) entgehen dem literalen grep – Restrisiko, dass die Uhr doch serialisiert wird. Die Richtung der `0x508fa0`-Kopie ist nicht endgültig geklärt (schreibt in die Spieldaten, Basis `[ebp+3a0]`, Quelle `esi+0x14…0x20`; Aufrufer `s3_0053c9e0`, p33:6227). 64-ms-Rate, Lade-Verhalten, Startwert und Überlauf sind nicht gemessen; der Stand wurde mit `cargo check`/`cargo test -p s3-play` auf dem Host-Target gebaut (75 Tests bestanden), ein Lauf im Spiel steht noch aus. Design-Folge für spätere Ziele: Eine aus der Uhr abgeleitete Tag-Nacht-/Saison-Phase könnte beim Laden springen, weil die Uhr sehr wahrscheinlich nicht serialisiert wird; vor einem solchen Feature muss die `S3_CLOCK_TRACE`-Messreihe das Lade-Verhalten klären. Doku-Negativbefund: `docs/ziel1-*.md` und `EVIDENZREGISTER.md` erwähnen die Spieluhr nicht (grep leer); generische „clock"-Treffer in `docs/ARCHITECTURE.md:74`, `docs/RUNNING.md:70`, `docs/TESTING.md:54,81` betreffen Host-Zeit bzw. Animationsvergleiche, nicht `data+0x2d2d8`.

## 4. Nachweisbedarf der nächsten Ziele

| Ziel | Vor einer Abschlussmeldung erforderlich |
|---|---|
| Widescreen | Herleitung der Auflösungsgrenzen, HUD- und Kartenverhalten, Koordinatenmapping, 4:3-Regression, Vergleichsaufnahmen ohne Verzerrung oder ungewollten Beschnitt |
| Modernisierte Steuerung | Ausgangsbelegung, optionale Aktivierung, Originalmodus als Standard, Eingabetests auf den unterstützten Display-Servern und Regression der bestehenden Kameraführung |
| Vulkan | Backend-Auswahl, Formate, Surface/Swapchain, Größenänderung, Frame-Pacing, Validierung, Software-Fallback und Bildvergleich mit dem Referenzpfad |
