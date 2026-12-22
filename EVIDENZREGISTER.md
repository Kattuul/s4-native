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
- Die bisherigen S3-Bildmodi sind 640×480, 800×600 und 1024×768; das Spiel rendert auf der CPU.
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

### S3-LAUNCHER

**Technischer Zusammenhang:** Der GTK4-Launcher liegt derzeit **außerhalb dieses Repositories** im übergeordneten lokalen Arbeitsverzeichnis. Er übergibt Argumente und Umgebung an das vorhandene Startskript; wiederholte Optionen werden dort zuletzt ausgewertet. Angeboten werden nur implementierte Präsentationsoptionen.

**Evidenz:** Lokal sind 12/12 GUI-unabhängige Tests, Syntaxprüfungen und ein realer GTK-Selbsttest aufgezeichnet. Ein kontrolliertes Startskript bestätigte Argumentübergabe, Konfiguration, Logging und sichtbare Fehlerbehandlung. **Stufe: bestätigt für diese Tests.**

**Grenzen:** Ein echter End-to-end-Start Launcher → Startskript → `s3play` steht noch aus. Der Launcher ist durch dieses Register allein nicht im Fork enthalten und muss für eine Veröffentlichung separat integriert und geprüft werden.

## 4. Nachweisbedarf der nächsten Ziele

| Ziel | Vor einer Abschlussmeldung erforderlich |
|---|---|
| Widescreen | Herleitung der Auflösungsgrenzen, HUD- und Kartenverhalten, Koordinatenmapping, 4:3-Regression, Vergleichsaufnahmen ohne Verzerrung oder ungewollten Beschnitt |
| Modernisierte Steuerung | Ausgangsbelegung, optionale Aktivierung, Originalmodus als Standard, Eingabetests auf den unterstützten Display-Servern und Regression der bestehenden Kameraführung |
| Vulkan | Backend-Auswahl, Formate, Surface/Swapchain, Größenänderung, Frame-Pacing, Validierung, Software-Fallback und Bildvergleich mit dem Referenzpfad |
