#!/usr/bin/env python3
"""Einstieg des Launchers."""

import sys

try:
    import gi

    gi.require_version("Gtk", "4.0")
    gi.require_version("Adw", "1")
    from gi.repository import Adw, Gtk  # noqa: F401
except (ImportError, ValueError) as fehler:
    sys.exit(
        f"Der Launcher braucht PyGObject, GTK 4 und libadwaita ({fehler}).\n"
        "Ohne ihn startet s3/launcher/s3-starten.sh <Spielordner> das Spiel."
    )

from oberflaeche import main

if __name__ == "__main__":
    sys.exit(main(sys.argv))
