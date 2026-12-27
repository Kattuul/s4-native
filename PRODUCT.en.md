# Product

[Deutsch](PRODUCT.md) · **English**

<!-- impeccable:product-schema 1 -->

This file describes Terra Renovata: The Settlers III on Linux.

## Platform

native — Linux desktop (Wayland/X11) on x86-64. First targets: Fedora Workstation and Bazzite DX. Other distributions are
not ruled out. macOS and Windows are not targets at present. No web or mobile surface.

## Stack

Rust workspace. `tools/lift` translates the user's own `S3.EXE` to Rust; `s3/play` (`s3play`) runs it on the shared host
layer and runtime (`s4/host`, `s4/x86`, `s4/x87`) with SDL3 for window, input and sound. The game draws on the CPU. The
launcher (`s3/launcher`) is Python with GTK 4 and libadwaita.

## Users

People who own *The Settlers III Ultimate Collection* (GOG, version 1.60) and want to play it on a current Linux desktop,
where it does not run well enough through Wine or Proton. They know the original and want it to feel the same, on a
widescreen, high-resolution or high-refresh monitor. At present they need to be comfortable with a terminal, because the
game is translated and built on their own machine.

## Product Purpose

Keep The Settlers III playable on modern hardware without changing what makes it The Settlers III. Success is a stable
game that fills a modern screen without distortion, reacts smoothly, and offers modern controls to those who want them.

## Positioning

It runs the original game's own logic, translated from the user's copy. It is neither a remake nor a Wine wrapper. That
makes it possible to change things inside the game, such as the visible part of the map or the save menu, while the rest
behaves as before.

## Operating Context

The user builds `s3play` once from the game folder (`tools/lift_s3.sh`, then `cargo build`) and starts it from the
launcher (`s3/launcher`) or from a terminal with the game folder and options. The game folder can live anywhere and must be
writable: the game saves into its `Save/` folder. Settings the game keeps in the Windows registry are stored in `~/.local/share/s3-native/registry.txt`.

## Capabilities and Constraints

- Picture: the original modes 640×480, 800×600 and 1024×768; 16:9 at 1072×600 and 1280×720 with a larger view of the map.
  The menus stay at 800×600. The result is scaled to the window or screen.
- Graphics: optionally the map at twice the resolution (`--hd`), with larger graphics made on the user's machine; panel and
  menus are only doubled. Season graphics, a redrawn ground and, experimentally, day and night.
- Drawing rate: follows the monitor; the game's speed is unaffected.
- Saves: optional names for the save slots, with a question before overwriting. The save files keep their format.
- Controls: optional map scrolling with the middle mouse button and the wheel.
- Not verified: campaigns, multiplayer and movies in widescreen; real monitors above 75 Hz.
- Launcher: chooses the options and the game folder and starts `s3play`. It does not build the game.
- Language: launcher and messages of `s3play` in German or English, following the system's language or a choice. The game's own texts
  stay as they are.
- Not available: a map view larger than 1280×720, GPU rendering, online play, touch control.
- Constraints: only the GOG edition 1.60 is supported. No game content, translated code or built program may be published.

## Brand Commitments

The project is called Terra Renovata, "the renewed land". "The Settlers III" only describes the game it is for.
The original's look and character are preserved. Artwork made for this project must be original; no game art, logos,
textures or interface graphics may be copied into the repository. *The Settlers* is a trademark of its owners, and the
project must not look like an official product.

## Evidence on Hand

- [EVIDENZREGISTER.md](EVIDENZREGISTER.en.md) records what was tested, how, and where the limits are.
- [s3/README.md](s3/README.en.md) describes every option and its known limits.
- The Settlers IV is not part of Terra Renovata: the maintainer has no copy of it, and its program has been removed. The shared
  code under `s4/` stays because `s3play` runs on it; only The Settlers III is tested.

## Product Principles

1. **The original is the reference.** Its behaviour stays available, and changes to its controls are optional.
2. **More map, not a stretched picture.** Widescreen shows more of the world; distortion and cropping do not count.
3. **Your copy, your machine.** Everything derived from the game is made locally and stays there.
4. **Say what was tested.** Checked, observed and unchecked are kept apart.
5. **Small steps.** Each change can be tried, compared and undone on its own.

## Accessibility & Inclusion

Nothing has been audited yet. The game's own menus have fixed text sizes; scaling enlarges them with the picture. The
launcher for The Settlers III should be fully usable by keyboard and screen reader, with visible focus and sufficient contrast.
Tests operate it by keyboard and read its accessible names; it has not been tried with a screen reader.

## Open Decisions

- Whether the folders named `s3-native` in the home directory are renamed. They hold settings and HD packs, so that needs a
  migration.
