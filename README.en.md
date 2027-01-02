# Terra Renovata

[Deutsch](README.md) · **English**

**The Settlers III on Linux, natively.** Terra Renovata (Latin for "the renewed land") makes *The Settlers III Ultimate
Collection* (GOG edition, version 1.60) run on current Linux systems without Wine or Proton, and adapts it to modern
hardware: widescreen, larger graphics, monitors above 60 Hz, more comfortable mouse control. It plays the original game from **your own
copy**; the game itself is not in this repository. Terra Renovata is an unofficial project, see
[Legal status](#legal-status).

*The Settlers IV* is not part of this project.

> **You need your own copy of the game to build or run this.** The program is built *from* your copy's `S3.EXE` and plays
> *with* its data. The game is sold, for example, [at GOG](https://www.gog.com/en/game/the_settlers_3_ultimate_collection).
> See [Legal status](#legal-status).

## Why does "s4" still appear?

Terra Renovata grew out of `s4-native`, a port of *The Settlers IV* to which The Settlers III was added later. It
concentrates on The Settlers III, but keeps the code it is built on. The repository was itself called `s4-native` until
December 2026; old links to it are redirected.

- **The Settlers III needs the shared code.** The directories `s4/host`, `s4/x86` and `s4/x87` are named after the first
  game, but `s3play` runs on them too. They cannot simply be removed.
- **The Settlers IV itself is not part of Terra Renovata.** Its maintainer neither plays nor owns it. The program for it, its
  launcher and its build scripts are no longer in the tree. If you want to play The Settlers IV, use
  [rengare/s4-native](https://github.com/rengare/s4-native), the original project.

## Quick start

You need:

- Linux on x86-64 with Wayland or X11. The targets are Fedora Workstation and Bazzite DX; other
  distributions may work.
- Rust stable, through [rustup](https://rustup.rs)
- SDL3 (Fedora: `sudo dnf install SDL3-devel`, Ubuntu/Debian: `sudo apt install libsdl3-0`)
- about 1 GB of free memory per parallel build job (`-j`)
- your copy of the game, installed or unpacked: the folder that contains `S3.EXE`. Files that the installer put into an
  `app/` subfolder must be moved next to `S3.EXE`.

```sh
git clone https://github.com/Kattuul/terra-renovata && cd terra-renovata
tools/lift_s3.sh /path/to/the/s3/game
cargo build --release -j8
target/release/s3play /path/to/the/s3/game
```

A clean build takes about 5 to 12 minutes, depending on `-j`.
After an update, run `tools/lift_s3.sh` again before you build. Back up the game's `Save/` folder before you try things
out: the game saves into its own folder, and without `--slot-names` a click on a slot overwrites it without asking.

## What Terra Renovata adds

| Option of `s3play` | What it does |
|---|---|
| `--preset original\|1080p\|wqhd\|4k` | Resolution preset: sets the game resolution and the output size together. `original` is the game's 4:3 picture; the other three show the same widescreen map section at 1920×1080, 2560×1440 or 3840×2160 |
| `--resolution 1072x600` or `1280x720` | 16:9 widescreen that shows more of the map instead of stretching the picture. The menus stay at 800×600 |
| `--refresh auto\|<Hz>` | Draws as often as the monitor refreshes (the default). The game's speed does not change; `60` is the earlier behaviour |
| `--output auto\|<width>x<height>` | Output size (window/full screen) independent of the game resolution (AP 4K-03). `3840x2160` presents the logical 1280×720 picture in 4K: without `--hd` SDL scales, with `--hd --hd-factor 3` natively. An oversized request is capped to the monitor with a message |
| `--slot-names` | Name the save slots in the game's own save menu, and be asked before one is overwritten |
| `--mouse-scroll` | Move the map with the middle mouse button or the wheel |
| `--hd` | Show the map at twice the resolution, with larger graphics you make from your own copy (`tools/hd`); without them the original graphics are doubled. `--hd-factor 3` (AP 4K-02) composes natively at 3× |
| `--hd-seasons`, `--hd-ground eigen` | With `--hd`: season graphics, and a redrawn ground. Both need files you make yourself |
| `--day-night` | Experimental: night falls on the map along the game's own clock |
| `--display list\|primary\|largest\|<index>\|<name>` | Choose the monitor |
| `--filter scale2x\|hq2x` | Optional pixel-art filter |
| `--lang auto\|de\|en` | Language of the messages; the default is the system's language |

For example: `s3play /path/to/the/s3/game --resolution 1280x720 --slot-names --mouse-scroll`. `s3play --help` lists every
option, and [s3/README.md](s3/README.en.md) describes most of them in detail.

`s3/launcher/s3-launcher.sh` opens a window (in German or English) for choosing these options and starting the game. It needs GTK 4,
libadwaita and PyGObject; see [s3/launcher/README.md](s3/launcher/README.en.md).

## Status

| Area | State |
|---|---|
| Menus, single-player maps, saving and loading, sound, mouse and keyboard | Work; played by hand on Bazzite |
| Widescreen (1072×600, 1280×720) | Works in single-player maps. Not checked: campaigns, multiplayer, movies |
| Larger graphics (`--hd`, `--hd-factor 2\|3`) | Work in the GOG version. Bar and menus are only doubled; ships in game not seen. Factor 3 (AP 4K-02) composes the image natively at 3×; the export pipeline (AP 4K-04) produces native 3× packs from 6× renderings — so far partial (7 packs + ground, 3,320 entries, 181 MB; missing groups fall back per graphic to the original). Overall acceptance AP 4K-06: `docs/abnahme-4k.en.md` |
| 4K presentation (`--output 3840x2160`, AP 4K-03) | Selects the output size explicitly and independently of the game resolution; without `--hd` SDL scales (letterbox), with `--hd --hd-factor 3` natively at 3840×2160. An oversized request is capped to the monitor with a message; actual state in the measurement CSV. Physical 4K output open for lack of a 4K monitor (only synthetically proven) |
| Day and night (`--day-night`) | Experimental; checked in automated runs only, not on a real screen |
| Launcher | Tested with a stand-in for the game; one start of the real game (HD) by hand. A screen reader has not been tried. AP 4K-03: HD detail level and output size as own settings. Interface redesigned on 2027-01-01; with that version the real game was started and played by hand in WQHD (HD) |
| German and English (launcher, messages of `s3play`) | Both languages tested automatically without the game; English, including the lines in the save menu, by hand with the real game. A screen reader has not been tried |
| Drawing at the monitor's rate | Measured at 75 Hz on a real monitor, and at 144 Hz only without a window. Not checked: a real monitor above 75 Hz. AP 4K-03: refresh chain investigated (`--refresh` → DirectDraw → SDL VSync), no 75 Hz cap in the code; rates above it only synthetically proven by unit test (S4-4K-03) |
| Renderer selection and information (`--renderer auto|opengl|vulkan|gpu|software|list`, `S4_RENDERER_TRACE=1`) | Selection measured under Wayland with SDL 3.4.22 (Vega 56): `auto` and the launcher chain choose opengl, forced `vulkan` and `software` run. `--renderer list` shows the drivers (headless too), the trace evidences device, formats, colorspace, VSync as well as resize and monitor change (checked under X11 with wmctrl, with Vulkan, OpenGL and software). AP 3.5 chooses the upload format per renderer from its native list (preferred ABGR8888, memory order R, G, B, A): on Vulkan the previous per-upload conversion is eliminated, software keeps converting with a visible warning (colours verified correct by a read-back probe on all four backends). AP 3.4 hardens operation: runtime errors are counted instead of escalating as panics, with `auto` a controlled fallback follows through the finite chain opengl → vulkan → gpu → software (forced renderers never fall back), the cleanup order texture → renderer → window is secured by unit tests, VSync is checked and logged under trace, and `S4_RENDERER_VALIDATE=1` requests the Vulkan validation layer as an opt-in (details and limits: `S3-RENDERER-ROBUST`). AP 3.5 added the SDL_GPU renderer as choice `gpu` (forced never silently falls back; the trace logs device and driver, proven on the Vega 56 as RADV VEGA10, not llvmpipe) and showed gpu, opengl and vulkan byte-identical in all checked scaling cases in synthetic read-back comparisons (details and limits: `S3-RENDERER-GPU`). An actual Vulkan presentation path is still missing. AP 3.6 delivers the image/runtime acceptance with the probe tool `tools/renderer-probe/` and the acceptance matrix in `S3-RENDERER-ACCEPT` (`EVIDENZREGISTER.en.md`): opengl/vulkan/gpu readback-byte-identical in all 22 scaling cases, software with documented rounding differences; vulkan/gpu pace at VSync on to ≈13.33 ms @74.99 Hz (software VSync not active); baseline/final game comparison without detectable logic difference |
| Experimental render synchronisation (`S3_KEEP_RENDER_ACK=1`) | Off by default; only for the known GOG executable. Local A/B comparison without the observed 500 ms spikes during gameplay with the option enabled; isolated runs without obvious regression, actual intervention not yet observed there (S3-RENDER-ACK) |
| Original 4:3 modes (640×480, 800×600, 1024×768) | Work, and stay available |
| Campaign briefings, intro movie, LAN | Reported as working by the original project; not checked again here |

Not there yet: a map view larger than 1280×720 (the picture is scaled up to fill a WQHD or 4K screen; `--hd` adds detail
at twice or three times the size, not more map; `--output 3840x2160` presents the logical picture in 4K without changing the
map view), GPU rendering (the game draws on the CPU), online play and touch control. macOS and
Windows are not targets. The plan is in [ROADMAP.md](ROADMAP.en.md), the evidence behind claims in
[EVIDENZREGISTER.md](EVIDENZREGISTER.en.md).

## How it works

The game is a 32-bit Windows program. A lifter (`tools/lift`) translates its executable, instruction by instruction, into
Rust, on your machine and from your files. A runtime (`s4/x86`, `s4/x87`) gives that code a 32-bit address space and
exact integer and floating-point arithmetic. A host layer (`s4/host`) supplies what the game expects from Windows, such as
files, threads, DirectDraw, sound and DirectPlay. A small SDL3 front end (`s3/play`) provides the window, input and audio
output. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.en.md).

## Repository map

| Path | What it is |
|---|---|
| `s3/play` | `s3play`, the program that runs The Settlers III |
| `s3/launcher` | Launcher window for `s3play` (Python, GTK 4) |
| `s3/lifted/*` | Crates the lifter fills in locally (sources are git-ignored) |
| `tools/lift`, `tools/lift_s3.sh` | The x86 → Rust lifter, and its driver for The Settlers III |
| `tools/hd` | Makes the larger graphics for `s3play --hd` from your copy |
| `s4/host`, `s4/x86`, `s4/x87` | Windows environment and runtime for the translated code |
| `s4/gpu` | GPU drawing, written for The Settlers IV; `s4/host` needs it to build |
| `s4/formats-clean` | Clean-room library for file formats of The Settlers IV; `s4/host` needs it to build |
| `s4/difftest`, `s4/x86test` | Development: tests against original binaries and the processor |

## Documentation

German is the primary language of this repository; English is the working language for everyone who speaks another one.
Every document exists in both: `NAME.md` is German, `NAME.en.md` is English. The line below the title switches between them.

For The Settlers III:

- [s3/README.md](s3/README.en.md): building, options, LAN, debugging
- [s3/launcher/README.md](s3/launcher/README.en.md): the launcher
- [ROADMAP.md](ROADMAP.en.md) and [EVIDENZREGISTER.md](EVIDENZREGISTER.en.md): goals and evidence
- [PRODUCT.md](PRODUCT.en.md): who Terra Renovata is for and what it aims at
- [docs/analyse/](docs/analyse/README.en.md): analysis of the game
- [docs/designrichtlinie-grafik.md](docs/designrichtlinie-grafik.en.md): rules for redesigned graphics
- [docs/BUILDING.md](docs/BUILDING.en.md): requirements, building, troubleshooting
- [docs/LEGAL.md](docs/LEGAL.en.md): what the repository contains and what it does not
- [CONTRIBUTING.md](CONTRIBUTING.en.md): binding rules for contributions
- [AGENTS.md](AGENTS.en.md): project rules for people and tools

How it works inside, begun by the original project: [ARCHITECTURE](docs/ARCHITECTURE.en.md), [RUNNING](docs/RUNNING.en.md)
(debugging switches), [TESTING](docs/TESTING.en.md), [lift.md](s4/docs/lift.en.md) and [host.md](s4/docs/host.en.md).

## Origin and credits

The lifter, the runtime, the host layer and the first version of `s3play` come from
[rengare/s4-native](https://github.com/rengare/s4-native). Terra Renovata was forked from
[RouHim/s4-native](https://github.com/RouHim/s4-native), itself a fork of rengare's project. Its program and launcher for
The Settlers IV are not part of this repository any more. Without this work there would be no Terra Renovata.

## Legal status

**This project owns no rights to *The Settlers*.** The game's code, art, sound, music and videos belong to their rights
holders (Ubisoft / Blue Byte), and *The Settlers* is their trademark. The project is not affiliated with or endorsed by
them. To use it you need your own legally obtained copy of the game.

This is **not a clean-room reimplementation**: the original executable is analysed and mechanically translated. To keep the
publisher's material out of the repository:

- no executables, DLLs, game data, installers, saved games or decompiler output are committed;
- the translated Rust is generated on your machine from your copy and is never committed;
- a built `s3play` contains code translated from the game. **Do not share it.**

Read [docs/LEGAL.md](docs/LEGAL.en.md) for the details. The files in this repository are under the [MIT licence](LICENSE).
That covers neither the game nor what you generate from your copy of it.
