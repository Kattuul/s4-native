#!/usr/bin/env bash
# Oberflächentest auf einem unsichtbaren Bildschirm; ändert keine Systemeinstellungen.
# Mit Fotos: FOTOS=<Ordner> oberflaechentest.sh
set -euo pipefail
HIER="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
[ -n "${FOTOS:-}" ] && mkdir -p "$FOTOS"
export GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y="${GTK_A11Y:-none}"
export ADW_DISABLE_PORTAL=1 PYTHONDONTWRITEBYTECODE=1
unset WAYLAND_DISPLAY LD_LIBRARY_PATH
exec dbus-run-session -- xvfb-run -d -s "-screen 0 1920x1200x24" \
    python3 -W ignore "$HIER/test_oberflaeche.py" "$@"
