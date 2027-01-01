# Launcher of Terra Renovata

[Deutsch](README.md) · **English**

A small window for choosing the options of `s3play` and starting The Settlers III: original graphics or modernized (HD), 4:3 or
widescreen, mouse scrolling, named saved games, and under "Advanced" the favourite people, monitor, refresh rate, graphics driver,
filter, folders and experimental options (day and night). Its texts are in German or English. It does not install, build or change the game.

## Requirements

- `s3play`, built in this repository (see [../README.md](../README.en.md))
- your copy of the game: the folder with `S3.EXE`
- Python 3.10 or newer, PyGObject, GTK 4 and libadwaita. It has been run with GTK 4.24 and libadwaita 1.10 on Bazzite; older
  versions have not been tried.
- for HD graphics, the packs from `tools/hd/make_packs.py`. Without them the choice "Modernized" is disabled.
- for the redesigned HD ground, a tile file (`ground.bin`, see [../README.md](../README.en.md)). Without it the soft ground is used.

## Start

```sh
s3/launcher/s3-launcher.sh
```

At the first start, choose the game folder. The launcher looks for `s3play` in `target/release` (and in
`target/<host triple>/release`; the newer one wins); for HD packs in the folder chosen under "Advanced", then `S3_HD_DIR`, then
`~/.local/share/s3-native/hd` and its subfolders. If there are several folders with packs, "HD packs" under "Advanced"
switches between them. "HD ground" there chooses the ground: soft, hard or redesigned. The tiles for the redesigned one are
read from `~/.local/share/s3-native/hd/ground.bin`. Its settings are in `~/.config/s3-native/s3-launcher.conf`, the output of the game in
`~/.local/state/s3-native/s3-launcher.log`.

"How should the game look?" switches between "Original" (unchanged graphics) and "Modernized" (HD).

"How large should the picture be?" offers four presets: "Classic" (4:3), "Full HD", "WQHD" and "4K". A preset sets widescreen and the
output size together; those two settings are still what is saved. If no preset matches an older setting or one changed under
"Advanced", none is selected, a note appears below, and the setting stays in effect unchanged.
The preset for the chosen monitor is marked "Fits your monitor". Notes appear when the preset is larger than the monitor, when
"Full HD" is enlarged in full screen on a monitor of 2560×1440 or more, and when the HD detail level does not suit 4K or the packs.

Under "Advanced" (AP 4K-03), "Output size" chooses the window/full screen size independently of the game resolution
(default "Automatic" = `auto`; also Full HD, WQHD and 4K; "4K (3840 × 2160)" goes to `s3play` as `--output 3840x2160` and presents
the logical 1280×720 picture in 4K — without HD SDL scales, with `--hd-factor 3` natively). "HD detail level" chooses how many times HD
composes the picture (default "2×"; "3×" goes to `s3play` as `--hd-factor 3` and needs packs declaring factor 3, format `S3HD0002`).
It can only be changed if the packs contain a level other than the one set. Both options are passed only when deviating from the
default, so the start command stays unchanged at the defaults.
Like all `S3_*`/`S4_*` variables, `S3_HD_FACTOR` and `S4_OUTPUT` are filtered from the inherited environment — the launcher
passes its own settings as options instead of letting environment variables override them.

"Graphics driver" under "Troubleshooting" chooses the game's SDL renderer. The default "Automatic" passes no option, so with HD the chain
`SDL_RENDER_DRIVER=opengl,vulkan,software` applies unchanged; any other choice goes to `s3play` as `--renderer` and takes precedence
over the chain there. `s3play` logs the active renderer in the log.

"Favourite people" under "Advanced" changes the launcher's pictures and colours to the Romans, Egyptians, Asians or Amazons; the
default is "All peoples". None of it is passed to `s3play`.

The switch with the sun and the moon next to "Advanced" makes the launcher light or dark. Until you choose, it follows the system, and
it does so again as soon as you switch back to the system's own appearance. The game does not change.

"Advanced" > "Experimental" holds functions that are not fully tested yet, currently "Day and night" (`--day-night`).
They are off until you turn them on. A setting turned on earlier stays in effect.

"About Terra Renovata" at the end of "Advanced" names the licence and opens the licence text, legal notes and repository in the browser.

### Language

The launcher is in German if the system is set to German or names no language, otherwise in English. "Advanced" >
"Language (Sprache)" sets one; it applies at once, and to the messages of `s3play` too. "Reset everything" leaves it
and the chosen folders as they are. The German texts are in the program, the English ones in `englisch.py`.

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
