"""Englische Fassung aller Texte des Launchers, nach dem deutschen Text im Programm.

Ein Unterstrich steht vor dem Buchstaben für Alt; er darf auf einer Seite nur einmal vorkommen.
tests/test_kern.py prüft, dass nichts fehlt und nichts übrig ist.
"""

TEXTE = {
    # Startseite
    "– für Die Siedler III": "– for The Settlers III",
    "Grafik": "Graphics",
    "_Original": "_Original",
    "Unveränderte Spielgrafik": "Unchanged game graphics",
    "_HD": "_HD",
    "Doppelte Auflösung": "Twice the resolution",
    "Pakete fehlen, siehe Erweitert": "Packs are missing, see Advanced",
    "Auflösung": "Resolution",
    "Original _4:3": "Original _4:3",
    "Auflösung des Originals, bis 1024 × 768": "Resolution of the original, up to 1024 × 768",
    "_1080p": "_1080p",
    "Breitbild, 1920 × 1080": "Widescreen, 1920 × 1080",
    "_WQHD": "_WQHD",
    "Breitbild, 2560 × 1440": "Widescreen, 2560 × 1440",
    "4K (_UHD)": "4K (_UHD)",
    "Breitbild, 3840 × 2160": "Widescreen, 3840 × 2160",
    "Keine Stufe gewählt: Es gilt Breitbild 16:9 mit der Ausgabegröße unter „Erweitert“.":
        "No step selected: 16:9 widescreen with the output size under “Advanced” applies.",
    "Keine Stufe gewählt: Es gilt 4:3 mit der Ausgabegröße unter „Erweitert“.":
        "No step selected: 4:3 with the output size under “Advanced” applies.",
    "Dein Monitor hat {b} × {h} Bildpunkte und vergrößert 1080p. Schärfer ist WQHD.":
        "Your monitor has {b} × {h} pixels and enlarges 1080p. WQHD is sharper.",
    "Komfort": "Convenience",
    "_Karte mit der Maus bewegen": "_Move the map with the mouse",
    "Rad scrollt, mittlere Taste zieht": "Wheel scrolls, middle button drags",
    "Spielstände be_nennen": "_Name saved games",
    "Fragt vor dem Überschreiben nach": "Asks before overwriting",
    "_Tag und Nacht (experimentell)": "_Day and night (experimental)",
    "Nachts wird die Karte dunkler und bläulich": "At night the map turns darker and bluish",
    "Diese S3.EXE ist eine unbekannte Fassung. HD und Komfort können wirkungslos bleiben.":
        "This S3.EXE is an unknown version. HD and the convenience options may have no effect.",
    "_Erweitert": "_Advanced",
    "Spiel _starten": "_Start game",
    # Statuszeile
    "Das Spiel läuft": "The game is running",
    "Spiel startet …": "The game is starting …",
    "Dateien werden geprüft …": "Checking files …",
    "Spielprogramm fehlt": "The game program is missing",
    "Spieldateien fehlen": "The game files are missing",
    "Das Spiel läuft bereits": "The game is already running",
    "Spiel gefunden, HD-Pakete fehlen": "Game found, HD packs are missing",
    "Neuer HD-Boden fehlt, es gilt der weiche": "New HD ground is missing, the soft one applies",
    "Spiel und HD-Pakete gefunden": "Game and HD packs found",
    "Spiel gefunden, HD-Pakete unvollständig": "Game found, HD packs incomplete",
    # Meldungen auf der Startseite
    "Einstellungen geprüft": "Settings checked",
    "Ver_standen": "_Understood",
    "Die gespeicherten Einstellungen sind nicht lesbar. Es gelten die Vorgaben.":
        "The saved settings cannot be read. The defaults apply.",
    "Die gespeicherten Einstellungen sind unvollständig. Es gelten die Vorgaben.":
        "The saved settings are incomplete. The defaults apply.",
    "Unbekannte Einstellung „{name}“ wird nicht beachtet.": "Unknown setting “{name}” is ignored.",
    "Unbekannter Wert „{wert}“ bei „{name}“. Es gilt die Vorgabe.":
        "Unknown value “{wert}” for “{name}”. The default applies.",
    "Erneut _prüfen": "_Check again",
    "Startskript nicht gefunden": "Start script not found",
    "Es fehlt {datei}. Hole die Datei aus dem Projekt zurück.":
        "{datei} is missing. Restore the file from the project.",
    "Spielprogramm nicht gefunden": "Game program not found",
    "Baue es im Ordner dieses Repositorys, wie in s3/README.md beschrieben: erst "
    "tools/lift_s3.sh mit deinem Spielordner, dann\n{befehl}":
        "Build it in the folder of this repository, as described in s3/README.en.md: first "
        "tools/lift_s3.sh with your game folder, then\n{befehl}",
    "Baubefehl _kopieren": "Copy _build command",
    "Baubefehl kopiert": "Build command copied",
    "Spieldateien nicht gefunden": "Game files not found",
    "Wähle den Ordner, in dem dein Spiel installiert ist. Darin liegt die Datei S3.EXE.":
        "Choose the folder your game is installed in. It contains the file S3.EXE.",
    "Spielordner _wählen": "Choose game _folder",
    "Das Spiel ließ sich nicht starten": "The game could not be started",
    "Das Spiel wurde unerwartet beendet": "The game ended unexpectedly",
    "Das Protokoll zeigt, was zuletzt passiert ist.": "The log shows what happened last.",
    "_Protokoll öffnen": "Open _log",
    "_Mit Original-Grafik starten": "Start with original _graphics",
    # Erweitert: Bildschirm und Grafik
    "Erweitert": "Advanced",
    "Bildschirm": "Display",
    "_Monitor": "_Monitor",
    "Größter Monitor": "Largest monitor",
    "Hauptmonitor": "Primary monitor",
    "Hier erscheint das Spiel": "The game appears here",
    "(nicht angeschlossen)": "(not connected)",
    "Nicht angeschlossen, es gilt der größte Monitor": "Not connected, the largest monitor applies",
    "_Vollbild": "Full scree_n",
    "Im Spiel jederzeit mit Alt+Eingabe umschaltbar": "Alt+Enter switches at any time in the game",
    "_Bildrate": "Refresh _rate",
    "So oft wird das Bild neu gezeichnet": "How often the picture is redrawn",
    "Wie der Monitor": "Same as the monitor",
    "60 Hz wie bisher": "60 Hz as before",
    "_Ausgabegröße": "Output si_ze",
    "Fenster-/Vollbildgröße; die Auflösungsstufen stellen sie mit ein":
        "Window/full screen size; the resolution steps set it too",
    "1080p (1920 × 1080)": "1080p (1920 × 1080)",
    "WQHD (2560 × 1440)": "WQHD (2560 × 1440)",
    "4K (3840 × 2160)": "4K (3840 × 2160)",
    "HD-Fak_tor": "HD f_actor",
    "Um wie viel HD das Bild zusammensetzt; 3× für native 4K-Details":
        "How many times HD composes the picture; 3× for native 4K detail",
    "2× (Vorgabe)": "2× (default)",
    "3× (für 4K)": "3× (for 4K)",
    "R_enderer": "Ren_derer",
    "Welches SDL-Backend das Bild auf den Monitor bringt": "Which SDL backend brings the picture to the monitor",
    "Wie bisher": "As before",
    "OpenGL": "OpenGL",
    "Vulkan": "Vulkan",
    "SDL-GPU": "SDL-GPU",
    "Software": "Software",
    "_Kantenfilter": "_Edge filter",
    "Glättet die Kanten der Originalgrafik": "Smooths the edges of the original graphics",
    "Aus": "Off",
    "Scale2x": "Scale2x",
    "HQ2x": "HQ2x",
    "_Skalierung": "_Scaling",
    "So wird das Bild auf Monitorgröße gebracht": "How the picture is fitted to the monitor",
    "Pixelgrafik": "Pixel art",
    "Weich": "Soft",
    "Hart": "Hard",
    "Ganzzahlig": "Integer",
    "HD-B_oden": "HD gr_ound",
    "Neu gestaltet": "Redesigned",
    "Neu (fehlt)": "New (missing)",
    "Aussehen des Geländes und seiner Übergänge": "Look of the terrain and its transitions",
    "{datei} fehlt oder ist beschädigt, es gilt der weiche Boden":
        "{datei} is missing or damaged, the soft ground applies",
    "_Grafikpakete": "_Graphics packs",
    "Aussehen von Bäumen, Waren, Tieren und Gebäuden mit HD": "Look of trees, goods, animals and buildings with HD",
    "Keine gefunden": "None found",
    "Standardordner": "Default folder",
    "Mit HD bleibt der Kantenfilter aus und „Ganzzahlig“ entfällt: Beides passt nur zur Originalgrafik.":
        "With HD the edge filter stays off and “Integer” is not available: both only suit the original graphics.",
    "Bei ganzzahliger Skalierung bleibt der Kantenfilter aus. HD-Boden wirkt nur mit HD-Grafik.":
        "With integer scaling the edge filter stays off. HD ground only works with HD graphics.",
    "HD-Boden wirkt nur mit HD-Grafik.": "HD ground only works with HD graphics.",
    "HD-Pakete": "HD packs",
    "Ordner _wählen": "Choose _folder",
    "Ordner mit HD-Paketen wählen": "Choose folder with HD packs",
    "Wird geprüft …": "Checking …",
    "Im gewählten Ordner liegen keine Pakete mehr.": "The chosen folder no longer contains any packs.",
    "Nicht gefunden. HD ist gesperrt, bis du einen Ordner mit Paketen (.s3hd) wählst.":
        "Not found. HD is disabled until you choose a folder with packs (.s3hd).",
    "Vollständig, {zahl} Pakete": "Complete, {zahl} packs",
    "es fehlen {pakete}": "missing: {pakete}",
    "beschädigt sind {pakete}": "damaged: {pakete}",
    "Unvollständig: {teile}. Dort erscheint die Originalgrafik verdoppelt.":
        "Incomplete ({teile}). The original graphics appear there, doubled.",
    # Erweitert: Sprache und Hilfe bei Problemen
    "Sprache": "Language",
    "Sp_rache (Language)": "_Language (Sprache)",
    "Für den Launcher und die Meldungen des Spielprogramms": "For the launcher and the messages of the game program",
    "Wie das System": "Same as the system",
    "Deutsch": "Deutsch",
    "English": "English",
    "Hilfe bei Problemen": "Troubleshooting",
    "Startbefehl": "Start command",
    "Ko_pieren": "_Copy",
    "Startbefehl kopieren": "Copy start command",
    "Startbefehl kopiert": "Start command copied",
    "Protokoll": "Log",
    "Ö_ffnen": "O_pen",
    "Protokoll öffnen": "Open log",
    "Es gibt noch kein Protokoll. Es entsteht beim ersten Start.":
        "There is no log yet. It is created at the first start.",
    "Das Protokoll ließ sich nicht öffnen": "The log could not be opened",
    "Spieldateien": "Game files",
    "Ordner wä_hlen": "C_hoose folder",
    "Spielordner wählen": "Choose game folder",
    "Nicht gefunden": "Not found",
    "Alles auf Original zurücksetzen": "Reset everything to original",
    "Spielstände bleiben erhalten": "Saved games are kept",
    "_Zurücksetzen": "Rese_t",
    "Alles auf Original zurückgesetzt": "Everything reset to original",
    "_Rückgängig": "_Undo",
    # Kurze Hinweise am unteren Rand
    "Einstellungen nicht gespeichert: {grund}": "Settings not saved: {grund}",
    "Dieser Ordner ist nicht auf diesem Rechner erreichbar": "This folder is not accessible on this computer",
    "In diesem Ordner liegen keine HD-Pakete (.s3hd)": "This folder contains no HD packs (.s3hd)",
    "In diesem Ordner liegt keine S3.EXE": "This folder contains no S3.EXE",
    # Ohne Fenster, siehe start.py
    "Der Launcher braucht PyGObject, GTK 4 und libadwaita ({fehler}).\n"
    "Ohne ihn startet s3/launcher/s3-starten.sh <Spielordner> das Spiel.":
        "The launcher needs PyGObject, GTK 4 and libadwaita ({fehler}).\n"
        "Without it, s3/launcher/s3-starten.sh <game folder> starts the game.",
}
