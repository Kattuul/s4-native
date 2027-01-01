"""Englische Fassung aller Texte des Launchers, nach dem deutschen Text im Programm.

Ein Unterstrich steht vor dem Buchstaben für Alt; er darf auf einer Seite nur einmal vorkommen.
tests/test_kern.py prüft, dass nichts fehlt und nichts übrig ist.
"""

TEXTE = {
    # Startseite
    "für Die Siedler III": "for The Settlers III",
    "Grafik": "Graphics",
    "Wie soll das Spiel aussehen?": "How should the game look?",
    "_Original": "_Original",
    "Die unveränderte Grafik von früher, mit sichtbaren Pixeln": "The unchanged graphics of old, with visible pixels",
    "_Modernisiert": "Mode_rnized",
    "Schärfer und mit mehr Details (HD)": "Sharper and with more detail (HD)",
    "Dafür fehlen die HD-Pakete. Wähle ihren Ordner unter „Erweitert“.":
        "This needs the HD packs. Choose their folder under “Advanced”.",
    "Wie groß soll das Bild sein?": "How large should the picture be?",
    "K_lassisch": "Class_ic",
    "Fast quadratisches Bild wie auf alten Monitoren (4:3)": "Almost square picture as on old monitors (4:3)",
    "_Full HD": "_Full HD",
    "_WQHD": "_WQHD",
    "_4K": "_4K",
    "Passt zu deinem Monitor": "Fits your monitor",
    "Du kannst das jederzeit ändern, deine Spielstände bleiben erhalten.":
        "You can change this at any time, your saved games are kept.",
    "Dein Monitor zeigt nur {b} × {h} Bildpunkte. {stufe} bringt dort keinen Vorteil.":
        "Your monitor only shows {b} × {h} pixels. {stufe} has no advantage there.",
    "Mehr Details in 4K: Stelle unter „Erweitert“ die HD-Detailstufe auf 3×.":
        "More detail in 4K: set the HD detail level to 3× under “Advanced”.",
    "Die HD-Grafik wird für WQHD berechnet und auf 4K vergrößert. Echte 4K-Details brauchen HD-Pakete der Stufe 3×.":
        "The HD graphics are made for WQHD and enlarged to 4K. Real 4K detail needs HD packs of level 3×.",
    "Empfohlen": "Recommended",
    "Die Bildgröße ist unter „Erweitert“ eingestellt, im Breitbild (16:9).":
        "The picture size is set under “Advanced”, in widescreen (16:9).",
    "Die Bildgröße ist unter „Erweitert“ eingestellt, im klassischen Format (4:3).":
        "The picture size is set under “Advanced”, in the classic format (4:3).",
    "Dein Monitor hat {b} × {h} Bildpunkte und vergrößert Full HD. Schärfer ist WQHD.":
        "Your monitor has {b} × {h} pixels and enlarges Full HD. WQHD is sharper.",
    "Komfort": "Convenience",
    "_Karte mit der Maus bewegen": "_Move the map with the mouse",
    "Rad scrollt, mittlere Taste zieht": "Wheel scrolls, middle button drags",
    "Spielstände be_nennen": "_Name saved games",
    "Fragt vor dem Überschreiben nach": "Asks before overwriting",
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
    "Bereit, aber ohne HD-Grafik": "Ready, but without HD graphics",
    "Bereit, aber der neue HD-Boden fehlt": "Ready, but the new HD ground is missing",
    "Dunkle Ansicht": "Dark mode",
    "Bereit, aber die HD-Detailstufe passt nicht": "Ready, but the HD detail level does not match",
    "Bereit, aber die HD-Pakete sind unvollständig": "Ready, but the HD packs are incomplete",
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
    "Baue es im Ordner dieses Repositorys, wie in s3/README.md beschrieben: erst tools/lift_s3.sh "
    "mit deinem Spielordner, dann\n{befehl}":
        "Build it in the folder of this repository, as described in s3/README.en.md: first "
        "tools/lift_s3.sh with your game folder, then\n{befehl}",
    "Baubefehl kop_ieren": "Copy _build command",
    "Baubefehl kopiert": "Build command copied",
    "Spieldateien nicht gefunden": "Game files not found",
    "Wähle den Ordner, in dem dein Spiel installiert ist. Darin liegt die Datei S3.EXE.":
        "Choose the folder your game is installed in. It contains the file S3.EXE.",
    "Spielordner wä_hlen": "Choose game fol_der",
    "Das Spiel ließ sich nicht starten": "The game could not be started",
    "Das Spiel wurde unerwartet beendet": "The game ended unexpectedly",
    "Das Protokoll zeigt, was zuletzt passiert ist.": "The log shows what happened last.",
    "Pro_tokoll öffnen": "Open _log",
    "Mit Original_grafik starten": "Start with original _graphics",
    # Erweitert: Bildschirm und Grafik
    "Erweitert": "Advanced",
    "Lieblingsvolk": "Favourite people",
    "Bestimmt Bilder und Farben im Launcher, nicht dein Volk im Spiel.":
        "Sets pictures and colours in the launcher, not your people in the game.",
    "Alle Völker": "All peoples",
    "Römer": "Romans",
    "Ägypter": "Egyptians",
    "Asiaten": "Asians",
    "Amazonen": "Amazons",
    "Bildschirm": "Display",
    "_Monitor": "_Monitor",
    "Größter Monitor": "Largest monitor",
    "Immer der Hauptmonitor": "Always the primary monitor",
    "Hier erscheint das Spiel": "The game appears here",
    "Hier erscheint das Spiel, {b} × {h} Bildpunkte": "The game appears here, {b} × {h} pixels",
    "(nicht angeschlossen)": "(not connected)",
    "Nicht angeschlossen, das Spiel erscheint auf {name}": "Not connected, the game appears on {name}",
    "_Vollbild": "Full scree_n",
    "Im Spiel jederzeit mit Alt+Eingabe umschaltbar": "Alt+Enter switches at any time in the game",
    "_Bildrate": "Refresh _rate",
    "So oft wird das Bild neu gezeichnet": "How often the picture is redrawn",
    "Wie der Monitor": "Same as the monitor",
    "Wie der Monitor ({hz} Hz)": "Same as the monitor ({hz} Hz)",
    "60 Hz wie bisher": "60 Hz as before",
    "_Ausgabegröße": "Output si_ze",
    "Folgt der Bildgröße auf der Startseite, nur für Sonderfälle ändern":
        "Follows the picture size on the start page, change only in special cases",
    "Full HD (1920 × 1080)": "Full HD (1920 × 1080)",
    "WQHD (2560 × 1440)": "WQHD (2560 × 1440)",
    "4K (3840 × 2160)": "4K (3840 × 2160)",
    "HD-De_tailstufe": "HD det_ail level",
    "3× zeigt auf einem 4K-Monitor mehr Details": "3× shows more detail on a 4K monitor",
    "Deine Pakete enthalten nur diese Stufe": "Your packs only contain this level",
    "Deine Pakete haben eine andere Detailstufe. Es erscheint die vergrößerte Originalgrafik.":
        "Your packs have another detail level. The enlarged original graphics appear.",
    "2× (für WQHD)": "2× (for WQHD)",
    "3× (für 4K)": "3× (for 4K)",
    "Grafik_schnittstelle": "Graphics _driver",
    "Nur ändern, wenn das Bild fehlerhaft ist": "Change only if the picture is faulty",
    "Automatisch": "Automatic",
    "OpenGL": "OpenGL",
    "Vulkan": "Vulkan",
    "SDL-GPU": "SDL-GPU",
    "Software": "Software",
    "_Kanten glätten": "Smooth _edges",
    "Macht die Treppenstufen der Originalgrafik weicher": "Softens the jagged edges of the original graphics",
    "Aus": "Off",
    "Leicht (Scale2x)": "Light (Scale2x)",
    "Stark (HQ2x)": "Strong (HQ2x)",
    "Ver_größerung": "Enlar_gement",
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
    "HD-_Pakete": "_HD packs",
    "Keine gefunden": "None found",
    "Standardordner": "Default folder",
    "„Kanten glätten“ und „Ganzzahlig“ gibt es nur mit der Grafik „Original“.":
        "“Smooth edges” and “Integer” are only available with the “Original” graphics.",
    "Bei ganzzahliger Vergrößerung werden keine Kanten geglättet. HD-Einstellungen wirken nur mit „Modernisiert“.":
        "Integer enlargement does not smooth edges. HD settings only work with “Modernized”.",
    "HD-Einstellungen wirken nur mit „Modernisiert“.": "HD settings only work with “Modernized”.",
    "Ordner _wählen": "Choose _folder",
    "Ordner mit HD-Paketen wählen": "Choose folder with HD packs",
    "Wird geprüft …": "Checking …",
    "Im gewählten Ordner liegen keine Pakete mehr.": "The chosen folder no longer contains any packs.",
    "Wähle den Ordner mit den HD-Paketen (.s3hd), um „Modernisiert“ freizuschalten.":
        "Choose the folder with the HD packs (.s3hd) to unlock “Modernized”.",
    "Vollständig, {zahl} Pakete": "Complete, {zahl} packs",
    "es fehlen {pakete}": "missing: {pakete}",
    "beschädigt sind {pakete}": "damaged: {pakete}",
    "Unvollständig: {teile}. Dort erscheint die vergrößerte Originalgrafik.":
        "Incomplete ({teile}). The enlarged original graphics appear there.",
    # Erweitert: Experimentell, Sprache und Hilfe bei Problemen
    "Experimentell": "Experimental",
    "Noch nicht fertig erprobt. Du kannst es jederzeit wieder ausschalten.":
        "Not fully tested yet. You can switch it off again at any time.",
    "Mit dieser unbekannten S3.EXE kann es wirkungslos bleiben.": "With this unknown S3.EXE it may have no effect.",
    "Tag und _Nacht": "Da_y and night",
    "Nachts wird die Karte dunkler und bläulich. Ein Tag dauert etwa 8 Minuten.":
        "At night the map turns darker and bluish. A day takes about 8 minutes.",
    "Sprache": "Language",
    "Sp_rache (Language)": "_Language (Sprache)",
    "Für den Launcher und die Meldungen des Spielprogramms": "For the launcher and the messages of the game program",
    "Wie das System": "Same as the system",
    "Deutsch": "Deutsch",
    "English": "English",
    "Hilfe bei Problemen": "Troubleshooting",
    "Startbefehl": "Start command",
    "Für Fachleute: startet das Spiel ohne den Launcher": "For experts: starts the game without the launcher",
    "Befehl": "Command",
    "Kop_ieren": "_Copy",
    "Startbefehl kopieren": "Copy start command",
    "Startbefehl kopiert": "Start command copied",
    "Über Terra Renovata": "About Terra Renovata",
    "Inoffizielles Projekt ohne Verbindung zu Ubisoft oder Blue Byte. „Die Siedler“ ist eine Marke der Rechteinhaber.":
        "Unofficial project, not affiliated with Ubisoft or Blue Byte. “The Settlers” is a trademark of its owners.",
    "Lizenz": "Licence",
    "MIT-Lizenz, © 2026 rengare und Kattuul. Sie gilt nicht für das Spiel.":
        "MIT licence, © 2026 rengare and Kattuul. It does not cover the game.",
    "Lesen": "Read",
    "Lizenz im Browser lesen": "Read licence in the browser",
    "Rechtliche Hinweise": "Legal notes",
    "Auch zu Bestandteilen anderer Projekte und deren Lizenzen":
        "Including components from other projects and their licences",
    "docs/LEGAL.md": "docs/LEGAL.en.md",
    "Rechtliche Hinweise im Browser lesen": "Read legal notes in the browser",
    "Repository": "Repository",
    "Öffnen": "Open",
    "Repository im Browser öffnen": "Open repository in the browser",
    "Die Seite ließ sich nicht öffnen": "The page could not be opened",
    "Protokoll": "Log",
    "Ö_ffnen": "O_pen",
    "Protokoll öffnen": "Open log",
    "Es gibt noch kein Protokoll. Es entsteht beim ersten Start.":
        "There is no log yet. It is created at the first start.",
    "Das Protokoll ließ sich nicht öffnen": "The log could not be opened",
    "Spieldateien": "Game files",
    "Ordner wä_hlen": "Choo_se folder",
    "Spielordner wählen": "Choose game folder",
    "Nicht gefunden": "Not found",
    "Alles zurücksetzen": "Reset everything",
    "Spielstände, Ordner und Sprache bleiben erhalten": "Saved games, folders and language are kept",
    "_Zurücksetzen": "Rese_t",
    "Alles zurückgesetzt": "Everything reset",
    "_Rückgängig": "_Undo",
    # Kurze Hinweise am unteren Rand
    "Einstellungen nicht gespeichert: {grund}": "Settings not saved: {grund}",
    "Dieser Ordner ist nicht auf diesem Rechner erreichbar": "This folder is not accessible on this computer",
    "In diesem Ordner liegen keine HD-Pakete (.s3hd)": "This folder contains no HD packs (.s3hd)",
    "In diesem Ordner liegt keine S3.EXE": "This folder contains no S3.EXE",
    # Ohne Fenster, siehe start.py
    "Der Launcher braucht PyGObject, GTK 4 und libadwaita ({fehler}).\nOhne ihn startet "
    "s3/launcher/s3-starten.sh <Spielordner> das Spiel.":
        "The launcher needs PyGObject, GTK 4 and libadwaita ({fehler}).\nWithout it, "
        "s3/launcher/s3-starten.sh <game folder> starts the game.",
}
