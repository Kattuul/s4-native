#!/usr/bin/env bash
# AP 3.6 renderer probe runner (Terra Renovata). Builds tools/renderer-probe/probe.c against the
# system SDL3 and runs the synthetic image-comparison and runtime-measurement matrix on the real
# display session. One process per case, each bounded by `timeout`; all logs and dumps go to
# $RESULT_DIR (default /tmp/renderer-probe) and are NOT committed.
#
# Usage: tools/renderer-probe/run.sh [result-dir]
# Env:   SDL_CFLAGS / SDL_LIBS override the compiler flags (defaults try pkg-config, then the
#        Homebrew prefix, then /usr/include); PROBE_CC overrides the compiler (default cc);
#        BACKENDS overrides the backend list (default "opengl vulkan gpu software");
#        BENCH_FRAMES / BENCH_WARMUP override the bench frame counts (default 300 / 30).
#
# Requirements: a real display session (Wayland or X11) with the GPU present; the vulkan and gpu
# renderers need a real surface. Xvfb/llvmpipe runs are NOT a Vega proof — check the `info` logs
# for the device name before trusting any number.
set -u
cd "$(dirname "$0")/../.."
RESULT_DIR="${1:-/tmp/renderer-probe}"
mkdir -p "$RESULT_DIR"
BACKENDS="${BACKENDS:-opengl vulkan gpu software}"
BENCH_FRAMES="${BENCH_FRAMES:-300}"
BENCH_WARMUP="${BENCH_WARMUP:-30}"
PROBE_CC="${PROBE_CC:-/usr/bin/gcc}"
[ -x "$PROBE_CC" ] || PROBE_CC=cc

# --- build -------------------------------------------------------------------
if [ -z "${SDL_CFLAGS:-}" ]; then
    if pkg-config --exists sdl3 2>/dev/null; then
        SDL_CFLAGS="$(pkg-config --cflags sdl3)"
        SDL_LIBS="$(pkg-config --libs sdl3)"
    elif [ -d /home/linuxbrew/.linuxbrew/include/SDL3 ]; then
        SDL_CFLAGS="-I/home/linuxbrew/.linuxbrew/include"
        SDL_LIBS="-L/home/linuxbrew/.linuxbrew/lib -lSDL3"
    else
        SDL_CFLAGS="-I/usr/include"
        SDL_LIBS="-lSDL3"
    fi
fi
echo "build: $PROBE_CC $SDL_CFLAGS tools/renderer-probe/probe.c $SDL_LIBS"
# shellcheck disable=SC2086
env -u LD_LIBRARY_PATH -u LD_LIBRARY_PATH_ORIG "$PROBE_CC" -O2 -Wall $SDL_CFLAGS tools/renderer-probe/probe.c -o "$RESULT_DIR/probe" $SDL_LIBS \
    || { echo "build failed"; exit 2; }
PROBE="$RESULT_DIR/probe"

# --- runner ------------------------------------------------------------------
# run <name> <timeout-secs> <args...>: one process, clean environment, log to $RESULT_DIR/<name>.log
run() {
    local name="$1" t="$2"; shift 2
    timeout -k 5 "$t" env -u LD_LIBRARY_PATH -u LD_LIBRARY_PATH_ORIG "$PROBE" "$@" \
        > "$RESULT_DIR/$name.log" 2>&1
    local rc=$?
    echo "$name exit=$rc" | tee -a "$RESULT_DIR/exits.txt"
    return 0
}

: > "$RESULT_DIR/exits.txt"

# --- display modes (monitor-rate inventory, AP 4K-01) ---------------------------
run "modes" 30 modes

# --- info --------------------------------------------------------------------
for b in $BACKENDS; do
    run "info-$b" 30 info "$b"
done

# --- format proofs (upload/readback, alpha patterns, odd sizes) ---------------
for b in $BACKENDS; do
    run "fmt-$b-auto-game-7x5"     30 format "$b" auto game 7 5
    run "fmt-$b-auto-layout-7x5"   30 format "$b" auto layout 7 5
    run "fmt-$b-auto-alphagrid-13x11" 30 format "$b" auto alphagrid 13 11
    run "fmt-$b-abgr-layout-21x9"  30 format "$b" abgr8888 layout 21 9
    run "fmt-$b-xbgr-layout-7x5"   30 format "$b" xbgr8888 layout 7 5
    run "fmt-$b-auto-game-640x480" 60 format "$b" auto game 640 480
done

# --- scale readback dumps -----------------------------------------------------
# name|mode|srcW|srcH|outW|outH  (letterbox unless mode=integer)
SCALE_CASES="
A|nearest|8|8|32|32
B|nearest|8|8|20|20
C|linear|8|8|32|32
D|linear|8|8|20|20
E|pixelart|8|8|32|32
F|pixelart|8|8|20|20
G|integer|8|8|32|24
H|integer|8|8|20|20
I|nearest|13|11|26|22
J|nearest|13|11|39|33
K|linear|13|11|26|22
L|pixelart|13|11|33|22
M|integer|13|11|40|30
N|nearest|13|11|30|30
O|nearest|640|480|1280|960
P|nearest|800|600|1600|1200
Q|nearest|1024|768|2048|1536
R|linear|800|600|1600|1200
S|pixelart|640|480|1280|960
T|nearest|800|600|1000|750
U|nearest|640|480|1000|800
V|linear|1024|768|1000|750
"
echo "$SCALE_CASES" | grep -v '^[[:space:]]*$' > "$RESULT_DIR/scale-cases.txt"
for b in $BACKENDS; do
    echo "$SCALE_CASES" | while IFS='|' read -r name mode sw sh ow oh; do
        [ -z "$name" ] && continue
        run "scale-$name-$b" 120 scale "$b" "$mode" "$sw" "$sh" "$ow" "$oh" "$RESULT_DIR/scale-$name-$b.raw"
    done
done

# --- resize -------------------------------------------------------------------
for b in $BACKENDS; do
    run "resize-$b" 60 resize "$b" "$RESULT_DIR/resize-$b"
done

# --- runtime measurement (bench) ----------------------------------------------
# Identical content (800x600 guest-contract frame), identical format per backend (auto-selected),
# logical presentation 800x600 letterbox, pixelart scale (game default), small real window.
# VSync 0 = raw backend times, VSync 1 = pacing; never mixed in one comparison.
for b in $BACKENDS; do
    run "bench-$b-vsync0" 300 bench "$b" 0 "$BENCH_WARMUP" "$BENCH_FRAMES" 800 600 640 480 "$RESULT_DIR/bench-$b-vsync0.csv"
    run "bench-$b-vsync1" 300 bench "$b" 1 "$BENCH_WARMUP" "$BENCH_FRAMES" 800 600 640 480 "$RESULT_DIR/bench-$b-vsync1.csv"
done

# --- synthetic 2x/3x/4K cases (AP 4K-01) ----------------------------------------
# SYNTHETIC: no physical 4K monitor is assumed. These cases stress upload, scaling
# and memory at 2x (2560x1440) and 3x/4K (3840x2160) frame sizes on the real GPU.
# They are NOT a physical 4K output measurement and must be labelled as synthetic
# in every statement. VSync pacing at 4K cannot be measured without a 4K display,
# so the large benches run with VSync 0 (raw backend times) only.
SCALE_CASES_4K="
W|nearest|1280|720|2560|1440
X|nearest|1280|720|3840|2160
Y|pixelart|1280|720|3840|2160
Z|linear|1280|720|3840|2160
"
echo "$SCALE_CASES_4K" | grep -v '^[[:space:]]*$' >> "$RESULT_DIR/scale-cases.txt"
for b in $BACKENDS; do
    echo "$SCALE_CASES_4K" | while IFS='|' read -r name mode sw sh ow oh; do
        [ -z "$name" ] && continue
        run "scale-$name-$b" 300 scale "$b" "$mode" "$sw" "$sh" "$ow" "$oh" "$RESULT_DIR/scale-$name-$b.raw"
    done
    # Large source textures into a small window: upload + memory stress, synthetic.
    run "bench2x-$b-vsync0" 300 bench "$b" 0 10 60 2560 1440 640 480 "$RESULT_DIR/bench2x-$b-vsync0.csv"
    run "bench4k-$b-vsync0" 300 bench "$b" 0 10 60 3840 2160 640 480 "$RESULT_DIR/bench4k-$b-vsync0.csv"
done

echo "done. results in $RESULT_DIR (logs, raw dumps, CSVs — not committed)"
echo "next: python3 tools/renderer-probe/analyze.py $RESULT_DIR"
