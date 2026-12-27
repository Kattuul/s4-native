#!/usr/bin/env bash
# Startet s3play aus diesem Repository, mit Schriften, die es nicht selbst findet.
# Aufruf: s3-starten.sh [Optionen von s3play] [Spielordner]
#   S3_LAUNCHER_PROGRAMM  anderes s3play
#   S3_LAUNCHER_SPIEL     Spielordner, wenn keiner angegeben ist
set -euo pipefail
WURZEL="$(cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/../.." && pwd)"

# Gleiche Reihenfolge wie programm_suchen() in kern.py.
programm="${S3_LAUNCHER_PROGRAMM:-}"
if [ -z "$programm" ]; then
    # Von mehreren gebauten Fassungen gilt die neueste (target/<Architektur>/ stammt von Aufrufen mit --target).
    for ort in "$WURZEL/target/release" "$WURZEL/target/$(uname -m)-unknown-linux-gnu/release"; do
        if [ -f "$ort/s3play" ] && [ -x "$ort/s3play" ] && { [ -z "$programm" ] || [ "$ort/s3play" -nt "$programm" ]; }; then
            programm="$ort/s3play"
        fi
    done
fi
if [ ! -x "$programm" ]; then
    echo "s3play fehlt. Wie es gebaut wird, steht in s3/README.md." >&2
    echo "s3play is missing. s3/README.en.md says how to build it." >&2
    exit 127
fi

# Rasterschrift für die Menüs aus einem vorhandenen Proton; sie wird nur gelesen.
if [ -z "${S4_BITMAP_FONT_DIR:-}" ]; then
    for steam in "$HOME/.local/share/Steam" "$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam"; do
        for ort in "$steam"/steamapps/common/Proton*/files/share/wine/fonts \
                   "$steam"/compatibilitytools.d/*/files/share/wine/fonts; do
            if [ -f "$ort/sserife.fon" ]; then export S4_BITMAP_FONT_DIR="$ort"; break 2; fi
        done
    done
fi
# s3play kennt nur die Schriftpfade von Debian und Ubuntu, dies ist der von Fedora.
ersatz=/usr/share/fonts/liberation-sans-fonts/LiberationSans-Regular.ttf
if [ -z "${S4_FONT:-}" ] && [ -f "$ersatz" ]; then export S4_FONT="$ersatz"; fi

# s3play nimmt den letzten Ordner: Ein angegebener geht vor.
exec "$programm" ${S3_LAUNCHER_SPIEL:+"$S3_LAUNCHER_SPIEL"} "$@"
