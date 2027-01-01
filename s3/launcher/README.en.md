# Launcher of Terra Renovata

[Deutsch](README.md) · **English**

A small window for choosing the options of `s3play` and starting The Settlers III: original or HD graphics, 4:3 or widescreen,
mouse scrolling, named save slots, day and night (experimental), and under "Advanced" the monitor, drawing rate, renderer, filter
and folders. Its texts are in German or English. It does not install, build or change the game.

## Requirements

- `s3play`, built in this repository (see [../README.md](../README.en.md))
- your copy of the game: the folder with `S3.EXE`
- Python 3.10 or newer, PyGObject, GTK 4 and libadwaita. It has been run with GTK 4.24 and libadwaita 1.10 on Bazzite; older
  versions have not been tried.
- for HD graphics, the packs from `tools/hd/make_packs.py`. Without them the HD choice is disabled.
- for the redesigned HD ground, a tile file (`ground.bin`, see [../README.md](../README.en.md)). Without it the soft ground is used.

## Start

```sh
s3/launcher/s3-launcher.sh
```

At the first start, choose the game folder. The launcher looks for `s3play` in `target/release` (and in
`target/<host triple>/release`; the newer one wins); for HD packs in the folder chosen under "Advanced", then `S3_HD_DIR`, then
`~/.local/share/s3-native/hd` and its subfolders. If there are several folders with packs, "Graphics packs" under "Advanced"
switches between them. "HD ground" there chooses the ground: soft, hard or redesigned. The tiles for the redesigned one are
read from `~/.local/share/s3-native/hd/ground.bin`. Its settings are in `~/.config/s3-native/s3-launcher.conf`, the output of the game in
`~/.local/state/s3-native/s3-launcher.log`.

Under "Advanced", "Renderer" chooses the game's SDL renderer. The default "As before" passes no option, so with HD the chain
`SDL_RENDER_DRIVER=opengl,vulkan,software` applies unchanged; any other choice goes to `s3play` as `--renderer` and takes precedence
over the chain there. `s3play` logs the active renderer in the log.

"Resolution" on the start page offers four presets: "Original 4:3", "1080p", "WQHD" and "4K (UHD)". A preset sets widescreen and the
output size together; those two settings are still what is saved. If no preset matches an older setting or one changed under
"Advanced", none is selected, a note appears below, and the setting stays in effect unchanged.
A note also appears when "1080p" runs full screen on a monitor of 2560×1440 or more: the picture is enlarged there, and WQHD is sharper.

Also under "Advanced" (AP 4K-03): "Output size" chooses the window/full screen size independently of the game resolution
(default "As before" = `auto`; also 1080p, WQHD and 4K; "4K (3840 × 2160)" goes to `s3play` as `--output 3840x2160` and presents the logical 1280×720
picture in 4K — without HD SDL scales, with `--hd-factor 3` natively). "HD factor" chooses how many times HD composes the
picture (default "2×"; "3×" goes to `s3play` as `--hd-factor 3` and needs packs declaring factor 3, format `S3HD0002`).
Both options are passed only when deviating from the default, so the start command stays unchanged at the defaults.
Like all `S3_*`/`S4_*` variables, `S3_HD_FACTOR` and `S4_OUTPUT` are filtered from the inherited environment — the launcher
passes its own settings as options instead of letting environment variables override them.

### Language

The launcher is in German if the system is set to German or names no language, otherwise in English. "Advanced" >
"Language (Sprache)" sets one; it applies at once, and to the messages of `s3play` too. "Reset everything to original" leaves it
as it is. The German texts are in the program, the English ones in `englisch.py`.

Without the window: `s3/launcher/s3-starten.sh [options of s3play] /path/to/the/game`. That script, which the launcher uses
too, also looks for the bitmap font for the menus in an installed Proton. If there is none, `s3play` uses what it finds itself.

| Variable | Meaning |
|---|---|
| `S3_LAUNCHER_SPIEL` | Game folder, if none is chosen |
| `S3_LAUNCHER_PROGRAMM` | Another `s3play` |
| `S3_LAUNCHER_STARTSKRIPT` | Another start script (for tests) |
| `S3_HD_DIR` | Another folder with HD packs, if none is chosen |
| `S3_HD_BODEN` | Another file with ground tiles |
| `S3_LANG` | `de` or `en`, if "Same as the system" is chosen in the window |
| `S4_BITMAP_FONT_DIR`, `S4_FONT` | Fonts, instead of the ones found |

Other `S3_*` and `S4_*` variables are not passed on to the game, because they could contradict the choice in the window.

## Tests

None of them needs the game; `tests/attrappe.sh` takes its place.

```sh
python3 s3/launcher/tests/test_kern.py           # settings, command, start script, supervision
s3/launcher/tests/oberflaechentest.sh            # the window on an invisible screen; needs xvfb-run and dbus-run-session
s3/launcher/tests/bedientest.sh                  # keyboard and accessible names; also needs xdotool and AT-SPI
S3_LANG=en s3/launcher/tests/bedientest.sh       # the same in English
```

## Limits

- Not checked: a screen reader, other distributions, and the detection of a real crash of the game (only simulated ones).
- The CI does not run these tests.
- The pictures in `bilder/` were drawn for this project. They contain no graphics from the game.
