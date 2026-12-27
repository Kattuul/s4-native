# Building

This page describes how to build Terra Renovata for The Settlers III. For The Settlers IV see the original project,
[rengare/s4-native](https://github.com/rengare/s4-native).

## Requirements

- Linux on x86-64 with a Wayland or X11 session. Terra Renovata targets Fedora Workstation and Bazzite DX first.
- Rust stable via `rustup`. The workspace default target is `i686-pc-windows-gnu` (for tests that run under Wine), so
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
| `not built: …` from `tools/install_lutris.sh` | Build first, or leave out `--no-build` |
| No window for the first seconds | Wayland shows a window only after its first frame; a placeholder frame is drawn while the game starts |
| `unable to find library -lSDL3` | No SDL3 on the machine: install it (Fedora: `SDL3-devel`; Ubuntu/Debian: `libsdl3-0`), or use `--features sdl3-from-source` |
| No sound | The log prints `audio: …`: either the playback device could not be opened (SDL picks the system default; `SDL_AUDIODRIVER=pipewire` / `pulseaudio` / `alsa` forces one) or `S4_NO_AUDIO` is set |
| Crash message `fell off the decoded code` / `lift gap` | A function was translated incompletely; re-run `tools/lift_s3.sh` with the current lifter and rebuild |

## Lutris entry

`tools/install_lutris.sh s3 /path/to/the/s3/game` builds `s3play` and points a Lutris entry at it; the entry is made if it
does not exist. `--no-build` skips the build.
