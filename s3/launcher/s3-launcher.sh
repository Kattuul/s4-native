#!/usr/bin/env bash
# Öffnet den Launcher von Terra Renovata für Die Siedler III (GTK 4 und libadwaita).
set -euo pipefail
SKRIPT="$(readlink -f "${BASH_SOURCE[0]}")"
# In einem Distrobox- oder Toolbox-Container fehlt libadwaita meist, das Hauptsystem hat es.
if [ -e /run/.containerenv ]; then
    for spawn in distrobox-host-exec host-spawn; do
        command -v "$spawn" >/dev/null && exec "$spawn" bash "$SKRIPT" "$@"
    done
fi
unset LD_LIBRARY_PATH
exec python3 "$(dirname "$SKRIPT")/start.py" "$@"
