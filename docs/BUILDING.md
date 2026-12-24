# Building

This page describes The Settlers III first, the game this fork is about. The second part, on
[The Settlers IV](#the-settlers-iv), comes from the original project and is not tested in this fork.

## Requirements

- Linux on x86-64 with a Wayland or X11 session. This fork targets Fedora Workstation and Bazzite DX first.
- Rust stable via `rustup`. The workspace default target is `i686-pc-windows-gnu` (for older Wine-side DLLs), so
  **always pass `--target <your host triple>`**.
- RAM: about 1 GB per parallel job (`-j`). Choose `-j` as about the free GB divided by 1.2; build times and peak memory
  are in [s3/README.md](../s3/README.md#build-and-run). Changing `s4/x86` or the lifter rebuilds everything.
- SDL3 (window, input, audio). Fedora: `sudo dnf install SDL3-devel`. Ubuntu/Debian: `sudo apt install libsdl3-0` is enough
  (the build finds `libSDL3.so.0` itself). With neither, build it from its bundled source:
  `cargo build … --features sdl3-from-source` (needs `cmake` and the usual SDL build dependencies).
- Your copy of the game, see below.

If you build in a container (Toolbx, Distrobox), the finished program needs SDL3 and a new enough glibc where you *run* it.

## Getting the game files

This project **does not work without the original game** and does not include or download it. Buy *The Settlers III
Ultimate Collection* (the supported edition is GOG's, version 1.60) and install it, or unpack its installer, for example
with `innoextract --gog -d extracted/gog setup_*.exe`. `extracted/` is git-ignored.

The game folder is the one with `S3.EXE`. Files that the installer put into an `app/` subfolder (such as the empty marker
file `S3MCD1.DAT`) must be next to `S3.EXE`. The folder must be writable, because the game saves into its `Save/` folder;
working with a copy of the game folder is the safest way.

## Steps

```sh
HOST=$(rustc -vV | sed -n 's/host: //p')

# 1. Translate the game's code. Writes s3/lifted/*/src (generated, never committed).
tools/lift_s3.sh /path/to/the/s3/game

# 2. Build the program.
cargo build --release -j 8 --target "$HOST" -p s3-play

# 3. Run it.
target/$HOST/release/s3play /path/to/the/s3/game
```

Without a path, steps 1 and 3 use `extracted/s3`. After updating the repository, repeat steps 1 and 2: many changes only
take effect once the game has been translated again. The options are in [s3/README.md](../s3/README.md).

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `--target takes a target architecture` | `$HOST` was empty; run the `HOST=$(…)` line in the same shell |
| Build killed or machine freezes | Too many parallel jobs for the RAM; use fewer jobs (about 1 GB each) |
| `not built: …` from the installer (S4) | Build first, or pass nothing so it builds |
| No window for the first seconds | Wayland shows a window only after its first frame; a placeholder frame is drawn while the game starts |
| `unable to find library -lSDL3` | No SDL3 on the machine: install it (Fedora: `SDL3-devel`; Ubuntu/Debian: `libsdl3-0`), or use `--features sdl3-from-source` |
| No sound | The log prints `audio: …`: either the playback device could not be opened (SDL picks the system default; `SDL_AUDIODRIVER=pipewire` / `pulseaudio` / `alsa` forces one) or `S4_NO_AUDIO` is set |
| Crash message `fell off the decoded code` / `lift gap` | A function was translated incompletely; re-run `tools/lift_s3.sh` (The Settlers IV: `tools/lift_all.sh`) with the current lifter and rebuild |

## The Settlers IV

This part comes from the original project. The maintainer of this fork has no copy of The Settlers IV, so these steps are
not tested here. For that game, use [rengare/s4-native](https://github.com/rengare/s4-native).

It needs the same tools as above and your copy of *The Settlers IV Gold* (GOG, 2.50.1516) as a directory that contains
`S4.exe`, `Exe/`, `Gfx/`, `Snd/` and `Video/`, by convention `extracted/s4`. `tools/check_game.sh path/to/that/directory`
compares its executables with recorded hashes (`tools/game-files.sha256`). The lifter splits `S4_Main.exe` into 48 crates;
the original project measured 2 minutes at `-j14` with a peak of 9.5 GB for a clean build.

Optional, for the test tooling: `wine`, the `i686-pc-windows-gnu` Rust target and `gcc-mingw-w64-i686` (Wine-side tests),
`sway` + `grim` (a private headless display), `python3` with Pillow (frame comparison), `ffmpeg` (only as a test oracle for
video audio).

### The short way

```sh
tools/setup.sh path/to/game-folder-or-GOG-installer   # add --run to start the game afterwards
```

It does the steps below for you and stops with a clear message when something is missing.

### Step by step

```sh
HOST=$(rustc -vV | sed -n 's/host: //p')

# 1. Translate the game's code. Writes s4/lifted/<module>/src (generated, never committed).
tools/lift_all.sh

# 2. Build the program.
cargo build --release -j 8 --target "$HOST" -p s4-play

# 3. Run it (see RUNNING.md).
target/$HOST/release/s4play extracted/s4
```

`tools/lift_all.sh` translates S4_Main.exe, the engine DLLs, the C and C++ runtimes the game ships
(MSVCRT, MSVCP60, MSVCIRT), `binkw32.dll` (video) and the rest of the modules listed in the script.
To translate one module: `tools/lift.sh GfxEngine.dll gfxengine`.

### Function start addresses

Translating needs to know where each function starts. For the supported build (GOG 2.50.1516)
`tools/lift/functions/<binary>.tsv` lists the start addresses (numbers and a catch-funclet flag, no
names), checked against the binary's SHA-256; `tools/lift_all.sh` uses a list only if the hash matches.
`tools/make_function_lists.py` regenerates them from a Ghidra export (`tools/decomp_all.sh`). For any other
build, or for modules without a list (the C/C++ runtimes, `binkw32.dll`), the lifter finds functions by
itself from the exports, entry point, direct calls, code pointers in data and the C++ exception tables.
That fallback is good (98% of the list's functions in `S4_Main.exe`) but not complete, and a missing
function shows up as `nothing lifted or implemented there` at run time.

### Profile-guided build

`tools/pgo.sh` builds a faster `s4play` for this machine's copy of the game: it instruments the code,
plays a scripted match on the private display (`tools/headless.sh`), and rebuilds with the recorded
profile. The profile only records which branches the game takes, so the binary stays generic x86-64;
regenerate it after changing the lifter or the runtime. It needs `llvm-profdata` (package `llvm`).

```sh
tools/pgo.sh extracted/s4
target-pgo/$HOST/release/s4play extracted/s4
```

### The iced launcher (`s4launch`)

The optional desktop launcher detects the game, runs `tools/setup.sh` with its output shown in the
window, and starts `s4play` with the chosen resolution and scaling:

```sh
tools/build_launcher.sh
target/$HOST/release/s4launch
```

It needs the same X11/Wayland libraries as any iced/winit program; the binary is dynamically linked to
the system windowing libraries (winit loads them at run time, so a fully static binary cannot open a
window). The launcher stores only the last resolution/scaling in `~/.config/s4-native/launcher.conf`;
game and `s4play` paths are detected on every start and never written. Without a repository it still
launches an installed `s4play` from `PATH`.

Install it for the desktop (the icon in the repository is an original drawing; the window icon is read
from the user's own game folder at run time):

```sh
tools/install_launcher.sh                 # ~/.local, builds first
PREFIX=/usr/local tools/install_launcher.sh --no-build
```

The script installs `bin/s4launch`, the original `s4launch.png` icon and the `.desktop` entry under
`PREFIX` (default `$HOME/.local`).

### Installing a launcher entry (Lutris)

`tools/install_s4.sh` builds `s4play` and points an existing Lutris entry named *Settlers IV (decomp:
native Rust)* (`~/.local/share/lutris/games/settlers-iv-decomp-native-*.yml`) at it. Create that entry
once by hand (runner: Linux, executable: anything, game directory arguments: your `extracted/s4`).
