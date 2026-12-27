#!/usr/bin/env python3
"""Einstieg des Launchers."""

import sys

from sprache import einstellen, tr

try:
    import gi

    gi.require_version("Gtk", "4.0")
    gi.require_version("Adw", "1")
    from gi.repository import Adw, Gtk  # noqa: F401
except (ImportError, ValueError) as fehler:
    einstellen()
    sys.exit(tr(
        "Der Launcher braucht PyGObject, GTK 4 und libadwaita ({fehler}).\n"
        "Ohne ihn startet s3/launcher/s3-starten.sh <Spielordner> das Spiel.",
        fehler=fehler,
    ))

from oberflaeche import main

if __name__ == "__main__":
    sys.exit(main(sys.argv))
