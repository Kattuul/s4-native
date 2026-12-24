"""Listet Rolle, Name und Beschreibung der bedienbaren Elemente über AT-SPI.

Aufruf: namen.py <PID des Launchers> [auswahl]
Mit „auswahl“ erscheinen nur die Namen der ausgewählten Radioknöpfe.
"""

import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

ohne_namen = 0


def gehen(k, in_auswahl=False):
    global ohne_namen
    if k is None:
        return
    rolle, name = k.get_role_name(), k.get_name()
    fokus = k.get_state_set().contains(Atspi.StateType.FOCUSABLE)
    if fokus or rolle in ("grouping", "radio group", "notification", "alert", "image"):
        print(f"{rolle}: {name!r} {k.get_description()!r}")
        ohne_namen += fokus and not name and rolle not in ("scroll pane", "list", "panel") and not (
            # Anzeige des gewählten Werts innerhalb einer Adw.ComboRow
            rolle == "list item" and in_auswahl)
    for i in range(k.get_child_count()):
        gehen(k.get_child_at_index(i), in_auswahl or rolle == "combo box")


def auswahl(k):
    if k is None:
        return []
    treffer = []
    if k.get_role_name() == "radio button" and k.get_state_set().contains(Atspi.StateType.CHECKED):
        treffer = [k.get_name()]
    for i in range(k.get_child_count()):
        treffer += auswahl(k.get_child_at_index(i))
    return treffer


Atspi.init()
desktop = Atspi.get_desktop(0)
# Nur den gestarteten Launcher auslesen, keine anderen Programme.
gefunden = [a for a in (desktop.get_child_at_index(i) for i in range(desktop.get_child_count()))
            if a and a.get_process_id() == int(sys.argv[1])]
if "auswahl" in sys.argv:
    print(", ".join(n for a in gefunden for n in auswahl(a)))
    sys.exit(not gefunden)
for a in gefunden:
    gehen(a)
print("ohne Namen:", ohne_namen)
sys.exit(ohne_namen > 0 or not gefunden)
