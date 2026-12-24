# The Settlers III on Linux, natively

This fork makes *The Settlers III Ultimate Collection* (GOG edition, version 1.60) run on current Linux systems without
Wine or Proton, and adapts it to modern hardware: widescreen, monitors above 60 Hz, more comfortable mouse control.
It plays the original game from **your own copy**; the game itself is not in this repository.

*Auf Deutsch: Dieser Fork bringt **Die Siedler III** ohne Wine und Proton auf aktuelle Linux-Systeme und passt das Spiel
an moderne Hardware an. Eine eigene, legal erworbene Kopie des Spiels (GOG) ist Voraussetzung. Die Siedler IV wird hier
nicht weiterentwickelt und nicht getestet.*

> **You need your own copy of the game to build or run this.** The program is built *from* your copy's `S3.EXE` and plays
> *with* its data. The game is sold, for example, [at GOG](https://www.gog.com/en/game/the_settlers_3_ultimate_collection).
> See [Legal status](#legal-status).

## Why is it called "s4-native"?

The project began as a port of *The Settlers IV*, and The Settlers III was added to it later. This repository is a fork
that concentrates on The Settlers III, but keeps the name and the code it is built on:

- **The Settlers III needs the shared code.** The directories `s4/host`, `s4/x86` and `s4/x87` are named after the first
  game, but `s3play` runs on them too. They cannot simply be removed.
- **The Settlers IV itself is not worked on here.** The maintainer of this fork neither plays nor owns it, so nothing in this fork
  is tested with it. Its program, launcher and documentation are still in the tree, as they came from the original project.
  If you want to play The Settlers IV, use [rengare/s4-native](https://github.com/rengare/s4-native), the original project.

## Quick start

You need:

- Linux on x86-64 with Wayland or X11. The targets of this fork are Fedora Workstation and Bazzite DX; other
  distributions may work.
- Rust stable, through [rustup](https://rustup.rs)
- SDL3 (Fedora: `sudo dnf install SDL3-devel`, Ubuntu/Debian: `sudo apt install libsdl3-0`)
- about 1 GB of free memory per parallel build job (`-j`)
- your copy of the game, installed or unpacked: the folder that contains `S3.EXE`. Files that the installer put into an
  `app/` subfolder must be moved next to `S3.EXE`.

```sh
git clone https://github.com/Kattuul/s4-native && cd s4-native
tools/lift_s3.sh /path/to/the/s3/game
cargo build --release -j8 --target "$(rustc -vV | sed -n 's/host: //p')" -p s3-play
target/<host triple>/release/s3play /path/to/the/s3/game
```

`<host triple>` is usually `x86_64-unknown-linux-gnu`. A clean build takes about 5 to 12 minutes, depending on `-j`.
After an update, run `tools/lift_s3.sh` again before you build. Back up the game's `Save/` folder before you try things
out: the game saves into its own folder, and without `--slot-names` a click on a slot overwrites it without asking.

(`tools/setup.sh`, `tools/install_*.sh` and `s4launch` are for The Settlers IV only.)

## What this fork adds

| Option of `s3play` | What it does |
|---|---|
| `--resolution 1072x600` or `1280x720` | 16:9 widescreen that shows more of the map instead of stretching the picture. The menus stay at 800×600 |
| `--refresh auto\|<Hz>` | Draws as often as the monitor refreshes (the default). The game's speed does not change; `60` is the earlier behaviour |
| `--slot-names` | Name the save slots in the game's own save menu, and be asked before one is overwritten |
| `--mouse-scroll` | Move the map with the middle mouse button or the wheel |
| `--display list\|primary\|largest\|<index>\|<name>` | Choose the monitor |
| `--filter scale2x\|hq2x` | Optional pixel-art filter |

For example: `s3play /path/to/the/s3/game --resolution 1280x720 --slot-names --mouse-scroll`. `s3play --help` lists every
option, and [s3/README.md](s3/README.md) describes most of them in detail.

`s3/launcher/s3-launcher.sh` opens a window (in German) for choosing these options and starting the game. It needs GTK 4,
libadwaita and PyGObject; see [s3/launcher/README.md](s3/launcher/README.md).

## Status

| Area | State |
|---|---|
| Menus, single-player maps, saving and loading, sound, mouse and keyboard | Work; played by hand on Bazzite |
| Widescreen (1072×600, 1280×720) | Works in single-player maps. Not checked: campaigns, multiplayer, movies |
| Drawing at the monitor's rate | Measured at 75 Hz on a real monitor, and at 144 Hz only without a window. Not checked: a real monitor above 75 Hz |
| Original 4:3 modes (640×480, 800×600, 1024×768) | Work, and stay available |
| Campaign briefings, intro movie, LAN | Reported as working by the original project; not checked again in this fork |

Not there yet: picture sizes above 1280×720 (it is scaled up to fill a WQHD or 4K screen), GPU rendering (the game draws
on the CPU), online play and touch control. macOS and Windows are not targets of this fork. The plan is in
[ROADMAP.md](ROADMAP.md), the evidence behind claims in [EVIDENZREGISTER.md](EVIDENZREGISTER.md) (both in German).

## How it works

The game is a 32-bit Windows program. A lifter (`tools/lift`) translates its executable, instruction by instruction, into
Rust, on your machine and from your files. A runtime (`s4/x86`, `s4/x87`) gives that code a 32-bit address space and
exact integer and floating-point arithmetic. A host layer (`s4/host`) supplies what the game expects from Windows, such as
files, threads, DirectDraw, sound and DirectPlay. A small SDL3 front end (`s3/play`) provides the window, input and audio
output. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), which uses The Settlers IV as its example.

## Repository map

| Path | What it is | Used by |
|---|---|---|
| `s3/play` | `s3play`, the program that runs The Settlers III | S3 |
| `s3/launcher` | Launcher window for `s3play` (Python, GTK 4) | S3 |
| `s3/lifted/*` | Crates the lifter fills in locally (sources are git-ignored) | S3 |
| `tools/lift`, `tools/lift_s3.sh` | The x86 → Rust lifter, and its driver for The Settlers III | S3, S4 (the driver: S3) |
| `s4/host`, `s4/x86`, `s4/x87` | Windows environment and runtime for the translated code | S3, S4 |
| `s4/play`, `s4/lifted/*`, `s4/launcher` | Program, crates and launcher of The Settlers IV | S4 |
| `s4/gpu` | GPU drawing for The Settlers IV; `s4/host` needs it to build | S4 |
| `s4/formats-clean` | Clean-room library for file formats of The Settlers IV; `s4/host` needs it to build | S3, S4 |
| `s4/difftest`, `s4/x86test` | Tests against the original binaries and the processor | development |

## Documentation

For The Settlers III:

- [s3/README.md](s3/README.md): building, options, LAN, debugging
- [s3/launcher/README.md](s3/launcher/README.md): the launcher
- [ROADMAP.md](ROADMAP.md) and [EVIDENZREGISTER.md](EVIDENZREGISTER.md): goals and evidence (German)
- [PRODUCT.md](PRODUCT.md): who this fork is for and what it aims at
- [docs/ziel1-resolution-registry.md](docs/ziel1-resolution-registry.md),
  [docs/ziel1-directdraw-scrollmode.md](docs/ziel1-directdraw-scrollmode.md),
  [docs/ziel2-eingabe-bestandsaufnahme.md](docs/ziel2-eingabe-bestandsaufnahme.md): analysis of the game (German)
- [docs/BUILDING.md](docs/BUILDING.md): requirements, building, troubleshooting
- [docs/LEGAL.md](docs/LEGAL.md): what the repository contains and what it does not

From the original project, written mainly about The Settlers IV: [RUNNING](docs/RUNNING.md),
[ARCHITECTURE](docs/ARCHITECTURE.md), [TESTING](docs/TESTING.md), [STATUS](docs/STATUS.md), [DESIGN.md](DESIGN.md) (its
launcher), [lift.md](s4/docs/lift.md) and [host.md](s4/docs/host.md).

## Origin and credits

The lifter, the runtime, the host layer and the first version of `s3play` come from
[rengare/s4-native](https://github.com/rengare/s4-native). This repository was forked from
[RouHim/s4-native](https://github.com/RouHim/s4-native), itself a fork of rengare's project. The launcher for The Settlers IV
was written there. Without this work there would be no fork for The Settlers III.

## Legal status

**This project owns no rights to *The Settlers*.** The game's code, art, sound, music and videos belong to their rights
holders (Ubisoft / Blue Byte), and *The Settlers* is their trademark. The project is not affiliated with or endorsed by
them. To use it you need your own legally obtained copy of the game.

This is **not a clean-room reimplementation**: the original executable is analysed and mechanically translated. To keep the
publisher's material out of the repository:

- no executables, DLLs, game data, installers, saved games or decompiler output are committed;
- the translated Rust is generated on your machine from your copy and is never committed;
- a built `s3play` contains code translated from the game. **Do not share it.**

Read [docs/LEGAL.md](docs/LEGAL.md) for the details. The files in this repository are under the [MIT licence](LICENSE).
That covers neither the game nor what you generate from your copy of it.
