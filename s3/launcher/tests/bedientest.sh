#!/usr/bin/env bash
# Startet den Launcher über s3-launcher.sh auf einem unsichtbaren Bildschirm,
# bedient ihn nur mit der Tastatur und liest die zugänglichen Namen aus.
# Nutzt den normalen Sitzungsbus, weil nur dort der Barrierefreiheitsdienst läuft.
# S3_LANG=en prüft die englische Oberfläche, sonst gilt die deutsche.
# Läuft nach einem Fehler weiter und endet dann mit Code 1.
set -euo pipefail
HIER="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
if [ "${1:-}" != innen ]; then
    unset WAYLAND_DISPLAY LD_LIBRARY_PATH XDG_CONFIG_HOME XDG_STATE_HOME XDG_DATA_HOME XDG_CACHE_HOME
    export GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory ADW_DISABLE_PORTAL=1
    export PYTHONDONTWRITEBYTECODE=1
    exec xvfb-run -d -s "-screen 0 1280x1000x24" bash "$HIER/bedientest.sh" innen
fi
export S3_LANG="${S3_LANG:-de}"
# Buchstaben mit Alt für Original, Modernisiert, Klassisch, Erweitert, WQHD, Maus, Slotnamen, HD-Boden, Tag und Nacht;
# dann die angesagten Namen.
if [ "$S3_LANG" = en ]; then
    ORIGINAL=o NEU=r KLASSISCH=i ERWEITERT=a BREIT=w MAUS=m NAMEN=n NACHT=y BODEN=o
    N_ORIGINAL="Original" N_NEU="Modernized" N_KLASSISCH="Classic"
else
    ORIGINAL=o NEU=m KLASSISCH=l ERWEITERT=e BREIT=w MAUS=k NAMEN=n NACHT=n BODEN=o
    N_ORIGINAL="Original" N_NEU="Modernisiert" N_KLASSISCH="Klassisch"
fi
FEHLER=0
fehler() { echo "FEHLER: $1"; FEHLER=$((FEHLER + 1)); }
T="$(mktemp -d)"
trap 'kill "${PID:-}" 2>/dev/null || true; rm -rf "$T"' EXIT
mkdir -p "$T/spiel" "$T/.local/share/s3-native/hd"
touch "$T/spiel/S3.EXE"
python3 - "$T/.local/share/s3-native/hd" "$HIER" <<'P'
import sys; sys.path[:0] = [sys.argv[2], sys.argv[2] + "/.."]
import kern, pathlib; from test_kern import kacheln, paket
for n in kern.HD_DATEIEN: (pathlib.Path(sys.argv[1]) / f"{n}.s3hd").write_bytes(paket())
(pathlib.Path(sys.argv[1]) / "ground.bin").write_bytes(kacheln())
P
export S3_LAUNCHER_STARTSKRIPT="$HIER/attrappe.sh" S3_LAUNCHER_PROGRAMM="$HIER/attrappe.sh"
export S3_LAUNCHER_SPIEL="$T/spiel" ATTRAPPE_ZIEL="$T/ziel" ATTRAPPE_DAUER=1
S3_LAUNCHER_EIGENES_FENSTER=1 HOME="$T" bash "$HIER/../s3-launcher.sh" 2>"$T/fehler" &
PID=$!
W="$(timeout 15 xdotool search --sync --onlyvisible --name 'Terra Renovata' | head -1)"
sleep 1
xdotool windowfocus "$W"
python3 -W ignore "$HIER/namen.py" "$PID" || fehler "zugängliche Namen"
taste() { xdotool key --clearmodifiers "$1"; sleep 0.3; }
taste "alt+$ERWEITERT"; sleep 0.5
python3 -W ignore "$HIER/namen.py" "$PID" || fehler "zugängliche Namen, Erweitert"
taste Escape; sleep 0.5
gewaehlt() {
    local ist; ist="$(python3 -W ignore "$HIER/namen.py" "$PID" auswahl)" || true
    if [ "$ist" = "$1" ]; then echo "Auswahl angesagt: $ist"; else fehler "angesagt '$ist' statt '$1'"; fi
}
gewaehlt "$N_ORIGINAL, $N_KLASSISCH"
taste "alt+$NEU"; taste "alt+$BREIT"; gewaehlt "$N_NEU, WQHD"
taste "alt+$ORIGINAL"; taste "alt+$KLASSISCH"; gewaehlt "$N_ORIGINAL, $N_KLASSISCH"
# Alt+Buchstabe verschiebt den Fokus nicht, er steht noch auf „Original“.
taste Right; taste space; gewaehlt "$N_NEU, $N_KLASSISCH"
taste Left; taste space; gewaehlt "$N_ORIGINAL, $N_KLASSISCH"
taste "alt+$NEU"; taste "alt+$BREIT"; taste "alt+$MAUS"; taste "alt+$NAMEN"
# Unter „Erweitert“ Tag und Nacht einschalten, dann den Boden umstellen: Liste öffnen, zum letzten Eintrag, bestätigen.
taste "alt+$ERWEITERT"; sleep 0.5; taste "alt+$NACHT"; taste "alt+$BODEN"; sleep 0.3; taste End; taste Return; taste Escape; sleep 0.5
cat "$T/.config/s3-native/s3-launcher.conf" || fehler "keine Einstellungen gespeichert"
taste alt+s
sleep 0.2
if wait "$PID"; then echo "Launcher beendet: 0"; else fehler "Launcher beendet mit Code $?"; fi
ARGUMENTE="$(tr '\n' ' ' < "$T/ziel")" || ARGUMENTE=""
echo "Argumente: $ARGUMENTE"
for option in "--resolution 1280x720" "--output 2560x1440" --mouse-scroll --slot-names --day-night --hd "--hd-ground eigen"; do
    case " $ARGUMENTE" in *" $option "*) ;; *) fehler "Option $option fehlt" ;; esac
done
echo "Meldungen:"; cat "$T/fehler"
if [ "$FEHLER" -gt 0 ]; then echo "Bedientest: $FEHLER Fehler"; exit 1; fi
echo "Bedientest: in Ordnung"
