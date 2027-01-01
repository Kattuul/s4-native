# The Settlers III

[Deutsch](README.md) · **English**

`s3play`, the program of Terra Renovata, runs the GOG edition of *The Settlers III* (Ultimate Collection 1.60) without Wine: `S3.EXE` is translated to Rust on your machine by `tools/lift` and runs on the host layer
(`s4/host`), with an SDL3 window, mouse, keyboard and sound. You need your own copy of the game; nothing from it
is in this repository.

## Build and run

```sh
tools/lift_s3.sh /path/to/the/game      # S3.EXE and ir50_32.dll -> s3/lifted/*/src (generated, never committed)
cargo build --release -j8
target/release/s3play /path/to/the/game
```

The game folder is the one with `S3.EXE`. The files the installer puts in its `app/` subfolder (the empty marker
files such as `S3MCD1.DAT`) must be next to `S3.EXE`.

Build time and memory: the lifter splits `S3.EXE` into 64 crates (`s3/lifted/s3main-pNN`) that rustc compiles in
parallel; each rustc process needs about 1 GB. Measured on 14 cores (clean build of the game and the front end):

| `-j` | time | peak memory (all rustc) |
|---|---|---|
| 14 | 5 min | 11.4 GB |
| 8 | 7.6 min | 7.4 GB |
| 4 | 12 min | 4.4 GB |

Pick `-j` as about the free memory in GB divided by 1.2. (As one crate it took 45 minutes and did not fit in 16 GB.)

`s3play --resolution auto|keep|640x480|800x600|1024x768|1072x600|1280x720` picks one of the game's own three screen modes (default `auto`: the
biggest that fits the desktop). The game's `Resolution` setting is written to the registry for you.

`--resolution 1072x600` (or `wide`) and `--resolution 1280x720` are 16:9 widescreen: the 800x600 mode's interface with a
bigger map view. 1280x720 is exactly half of 2560x1440; the place below the side panel stays black. The menus stay
at 800x600. Widescreen takes the place of the 1024x768 mode, so F3 does nothing; F1 (640x480) and F2 (back to widescreen) work.
The lifted code reads the sizes from guest memory (`tools/lift_s3.sh`, `s3/play/src/wide.rs`); lift the game again after
updating from a version without them.

`s3play --refresh auto|<Hz>` (or `S3_REFRESH`; default `auto`) sets how often the game draws. By default that is the refresh
rate of the monitor the window is on, also after the window moved to another one; 60 Hz if the system does not tell the
rate. `--refresh 60` is the behaviour before this option. Only drawing and map scrolling get smoother: the game's
own clock keeps its fixed step of 64 ms, so its speed and the settlers' animations stay the same. Edge scrolling (`ScrollMode` 1)
moves the map as fast as at 60 Hz with the default `ScrollSpeed` 5; at the slowest setting, 1, it was about 13 % slower at 144 Hz.

`s3play --output auto|<width>x<height>` (or `S4_OUTPUT`; default `auto`) sets the output size (window/full screen) in pixels,
independently of the game resolution (AP 4K-03). The default `auto` is the previous behaviour: the window is at most as large as
the game picture. `--output 3840x2160` presents the logical 1280×720 picture in 4K: without `--hd` SDL scales it with `--scale`
(letterbox, defined scaling — no native detail level), with `--hd --hd-factor 3` the game composes it natively at 3840×2160.
Game resolution, map section, mouse coordinates and savegames stay unchanged; when the requested size does not fit the monitor
it is capped to the visible area (bilingual message; the `info` row of `S4_PERF_CSV` shows the request (`wanted_output=`) and
the actual state (`output=`, `window=`)). In full screen the mode closest to the requested size is chosen. A physical 4K output
needs a 4K monitor; without one, 3840×2160 remains synthetic/open (see `EVIDENZREGISTER.md` S4-4K-03).

`s3play --preset original|1080p|wqhd|4k` (or `S3_PRESET`) combines the two into one resolution preset:

| Preset | same as |
|---|---|
| `original` | `--resolution auto --output auto` (4:3, up to 1024x768) |
| `1080p` | `--resolution 1280x720 --output 1920x1080` |
| `wqhd` | `--resolution 1280x720 --output 2560x1440` |
| `4k` | `--resolution 1280x720 --output 3840x2160` |

An explicit `--resolution` or `--output` (or its variable) takes precedence over the preset. `1080p`, `wqhd` and `4k` show the same
map section. The preset does not change the HD factor: with `--hd` (factor 2) the picture fits `wqhd` exactly, is scaled down for
`1080p` and scaled up for `4k`; native 4K needs `--hd-factor 3` and matching packs.

`s3play --renderer auto|opengl|vulkan|gpu|software` (or `S4_RENDERER`; default `auto`) chooses the SDL renderer that shows the picture (`gpu` is the SDL_GPU renderer).
`auto` passes no name to SDL, so `SDL_RENDER_DRIVER` and afterwards SDL's own order decide as before; the program logs the renderer
actually active. Precedence is `--renderer` > `S4_RENDERER` > `SDL_RENDER_DRIVER` > SDL default. A forced renderer that SDL cannot
create exits with a message and code 1 instead of silently falling back to another backend. `s3play --renderer list` (also
`S4_RENDERER=list`) shows the available SDL render drivers and exits before window or game folder are set up. With
`S4_RENDERER_TRACE=1` the program logs the state of the active renderer at start-up and at window/display events (debug output,
English): output size, logical presentation, VSync, native texture formats, output colorspace and, for Vulkan, device, queue
families, swapchain image count and surface. If a renderer does not natively list the picture format of the guest frames
(byte-wise RGBA, as an XBGR8888 texture), the program reports that bilingually at start-up; SDL then silently substitutes another
format and converts on every upload (colours stay correct, but it costs CPU time per frame). For the presentation boundary, the
format contract and the limits of device selection in SDL see `docs/ARCHITECTURE.en.md`, section "The presentation boundary".

`s3play --lang auto|de|en` (or `S3_LANG`; default `auto`) chooses the language of the messages, of `--help` and of the lines
`--slot-names` adds to the save menu. `auto` is German if the system is set to German or names no language, otherwise English. The
game's own texts do not change. Debugging output and `--display list` are always in English.

`s3play --slot-names` (or `S3_SLOT_NAMES=1`; off by default) lets you name the save slots in the game's own save menu:
click a slot, type a name, press Enter; Escape cancels. A slot that is in use asks before it is overwritten. The names
also show in the load list. The slots stand a little further apart than in the original. The names are kept in
`Save/slotnames.txt` in the game folder; the saved games themselves are not changed. Single player only, and only with
the S3.EXE of the GOG edition. After updating from a version without this option or with the original's spacing, run
`tools/lift_s3.sh` once more and rebuild.

`s3play --mouse-scroll` (or `S3_MOUSE_SCROLL=1`; off by default) moves the map with the mouse: hold the middle button and
drag, or turn the wheel (up and down; with Shift, or a wheel that tilts, sideways). The game itself knows neither. A middle
drag reaches it as its own right-button drag, but never as a right click: after a very short drag the game's button stays
down until its clock is past the limit for a click (about 0.3 s), and clicks made in that moment follow afterwards. A
middle click without a movement does nothing. The wheel sends arrow keys (`KEYS_PER_NOTCH` in
`s3/play/src/mousescroll.rs`), so the game's scroll speed applies to it. With the registry value `ScrollMode` 1 the right button does
not drag the map, and the middle button is left as it is. Needs the S3.EXE of the GOG edition.

`s3play --day-night` (or `S3_DAY_NIGHT=1`; off by default, experimental) lets night fall on the map along the game's own clock: a
fixed day of 30000 clock units (about 8 minutes at the measured dummy-driver median of 64 ms per +4 step), brightest at clock 0. At
midnight the map keeps 31 % of its red, 39 % of its green and 63 % of its blue, so it is dark and bluish. Panel, minimap, texts and all
else the game draws over the map stay bright (`s3/play/src/daynight.rs`, `hd::Scene::colour`). Works with `--hd` and with the filters.
Only the finished picture is coloured; the module writes neither game state nor save games. While the game is paused its clock stands,
so the time of day stands. In the measured loading cases the clock started at 0 again, so it is day again after loading (S3-CLOCK; no
own time file is kept). Menus, briefings and loading screens without a map stay as the game drew them.
`S3_DAY_NIGHT_AT=<clock>` holds the time of day, to look at it (15000 is midnight). Needs the S3.EXE of the GOG edition.

`s3play --hd` (or `S3_HD=1`; off by default) shows the map in twice the resolution: buildings, settlers, landscape
objects and shadows are drawn from larger graphics you make beforehand from your own copy, and the ground is smoothed.
Texts are drawn with letters of twice the size in the place of the game's (`s4/host/src/sharptext.rs`; `--hd-text doubled`
or `S3_HD_TEXT=doubled` turns that off). In the panel on the left they keep clear of its frame and of the preview of a
building, which gets a little smaller where there is no room (`s3/play/src/room.rs`); panel and menus are only enlarged.
The game itself draws and computes as before; the window puts the larger picture together (`s3/play/src/hd.rs`).
Scroll Lock or the menu key switches between the original and the large graphics while playing, with Shift between smooth
and hard ground (and your own, see below); `--hd-ground soft|hard|eigen` (or `S3_HD_GROUND`) sets the ground at the start. It cannot be combined with
`--filter` or `--scale integer`. Needs the S3.EXE of the GOG edition; after updating from a version without this option or
without the large texts, run `tools/lift_s3.sh` once more and rebuild.

With `--hd-factor 3` (or `S3_HD_FACTOR=3`; default `2`) the window composes the picture in three times instead of twice
the size — for 4K with a map section of 1280×720 (AP 4K-02). This needs packs that declare their factor (format `S3HD0002`
with the factor in the header; `S3HD0001` still means 2 and keeps working unchanged). A pack whose factor does not match
the setting is not used — a 2× pack is never silently read as a native 3× one — and the game's own graphic applies
instead, enlarged by the factor; the terminal says so once per pack. The fallback chain per graphic is: the season's pack
with matching factor, the pack without a season with matching factor, then the game's own graphic enlarged
(`s3/play/src/hdpack.rs`). Ground, texts, mouse coordinates and pack loading follow the factor as well. A partial pack
(only some motifs) lets each remaining graphic fall back through the chain on its own, not all together. 3× packs are
made by `tools/hd/make_packs.py --factor 3` (upscaled) and `tools/hd/blender_pack.py --factor 3` (own renderings, see
`docs/blender-export.md`); first native 3× motif packs exist locally (AP 4K-04). The launcher does not offer the factor
choice yet and filters out `S3_HD_FACTOR`; start 3× from the command line for now.

The large graphics are made once, on your computer:

```sh
flatpak install flathub io.gitlab.theevilskeleton.Upscaler     # brings upscayl-bin and the models; run without network access
tools/hd/make_packs.py /path/to/the/game                       # needs python3 with Pillow and a graphics card with Vulkan
```

That writes 26 files, 1.9 GB, to `~/.local/share/s3-native/hd` (`--out`; the game looks there or in `S3_HD_DIR`) and took
about 1.5 hours with a Radeon RX Vega and 16 threads. While it runs it needs up to 0.5 GB more. It can be stopped and started
again. `--files 10,11,12,13` makes only the ones named: 10 to 13 are the Romans, 20 to 23 the Egyptians, 30 to 33 the
Asians, 40 to 43 the Amazons (the last of each four are the buildings). Without packs, or where one is missing, the
game's own graphics are enlarged, and the terminal says so. The packs are the game's graphics in another form: do not
share them.

`--factor 3` writes 3× packs in the format `S3HD0002` instead (factor in the header); `--factor 2` is the default and
stays bit-compatible. Since the game reads only one pack per file and checks the factor inside, 2× and 3× packs need
separate `--out` folders; an existing pack of another factor is refused with a message. For own graphics rendered
outside (for example Blender), `tools/hd/blender_pack.py` takes them into a pack — pipeline, plan schema, fallback
rules and the duty to state each motif's origin (natively rendered / AI-upscaled / resampled) are in
`docs/blender-export.md`.

With `--hd-seasons` (or `S3_HD_SEASONS=1`; off by default) the graphics can follow the seasons: the packs of the
current season are taken first from the subfolders `spring`, `summer`, `autumn`, `winter` of the pack folder
(`tools/hd/make_packs.py ... --season winter` writes there), then the packs without a season, then the game's own
graphics, enlarged; only packs whose factor matches `--hd-factor` apply; the terminal says which applies. The season is derived from the game's clock
(`s3/play/src/season.rs`): a year is 16000 clock units by default (`S3_HD_SEASON_YEAR` changes that), a quarter of it
per season. `S3_HD_SEASON=winter` fixes one season instead, which is useful for trying it out. This is only graphics:
the game computes as before, and the savegame is not touched. Known limit: in the G0 loading cases the clock was not restored and started at 0, so the derived season was spring until
the clock advanced; the dummy-driver median was 64 ms per +4 step, but the game's speed setting and real hardware
remain unmeasured, so the real time per season is not defined. Which
motifs a season pack should contain is still open (ROADMAP, goal 6).

With tiles for it, `--hd-ground eigen` draws the ground anew instead of smoothing it: grass, sand, earth, rock, snow, mud,
desert, swamp, lava, paths and moving water, with soft borders, from the corners the game computes itself
(`s3/play/src/boden.rs`). The tiles are rendered with Blender from noise alone and then get the mean colours of the game's
ground (about 3 MB; needs python3 with Pillow):

```sh
raw=$(mktemp -d)
blender --background --factory-startup --python tools/hd/render_grass.py -- "$raw"
for kind in sand erde fels schnee schlamm wueste sumpf lava weg wasser; do
  blender --background --factory-startup --python tools/hd/render_ground.py -- $kind "$raw"
done
tools/hd/make_ground.py /path/to/the/game "$raw"                # writes ~/.local/share/s3-native/hd/ground.bin (--out)
S3_HD_BODEN=~/.local/share/s3-native/hd/ground.bin s3play --hd --hd-ground eigen
```

Without `S3_HD_BODEN`, or if the file does not fit, the terminal says so and the ground is smoothed as before. The game's
pictures of the waves are left out on this ground (`S3_HD_WELLEN=1` keeps them). The tiles carry colours of the game: do
not share them either.

Settings (the game keeps them in the Windows registry) live in `~/.local/share/s3-native/registry.txt`; the first
run seeds them from the game's own `regs.cmd`.

## What works

Menus, mouse and keyboard, DirectDraw 16-bit screen, DirectSound (mixed by the host), the CD music (the GOG
`Music/TrackNN.ogg` files answer the game's MCI "cdaudio" commands; the next track starts when one ends), movies
(AVI with Indeo 5 video, decoded by the game's own `ir50_32.dll`, also lifted), the briefing voice-overs, LAN games
(below). Scrolling at the screen edge is the game's own option: it is off while the registry value `ScrollMode` is 0
(`~/.local/share/s3-native/registry.txt`); 1 turns it on.

## LAN

The game plays over DirectPlay; the host implements IDirectPlay4A itself (`s4/host/src/dplay.rs`) on the local
network. Sessions are found by a broadcast on UDP port 47624 (also sent to every interface's broadcast address and,
if the "Host IP Address" field of the LAN screen is filled, straight to that address); the players of a session
connect over TCP to the host, which relays the messages. Both machines need to reach each other on UDP 47624 and the
host's TCP port (any, chosen at start). Create a game with "New Game", join from the other machine with
"Search for games", pick it, "Join Game"; the guest presses the red button next to its name (green = ready), then
the host presses OK. Two instances on one machine find each other too (loopback). `S4_DP_TRACE=1` logs the session.

## Debugging switches

`S4_HOST_TRACE=1` (every host call), `S4_SEH_TRACE=1` (C++ exceptions), `S4_DD_TRACE=1` (surfaces), `S4_REG_TRACE=1`
(registry), `S4_MCI_TRACE=1` (MCI commands and movies), `S4_MISSING=1` (imports nothing implements), `S4_CD_SECONDS=n` (every music track ends after n seconds), `S4_PEEK=hexaddr@secs` (print a guest dword), `S4_FONT_TRACE=1`, `S4_DP_TRACE=1`,
`S4_FRAME_DUMP=<file.ppm> S4_FRAME_AT=<seconds>` (save the screen), `S4_AUDIO_DUMP=<file>` (raw S16 stereo 44.1 kHz).
`S4_PERF_CSV=<file>` (AP 4K-01) writes a measurement CSV of real runs: output state (resolution, monitor Hz, VSync), per drawn
frame the phases composition/texture upload/render/presentation/total time, CPU deltas (whole process and process minus the window thread, i.e. the guest threads) and memory
usage, plus the load times of the graphics packs; evaluated with `tools/renderer-probe/analyze_game.py`, details in
`docs/messgrundlage-4k.en.md`. Without the variable nothing changes.
With `--hd`: `S3_HD_CHECK=1` (uses no packs and compares every picture with the enlarged original), `S3_HD_TRACE=1` (times
of the composing, graphics without a large one), `S3_HD_DUMP=1` (`S4_FRAME_SEQ` also saves the picture in the factor's size,
with large and with enlarged texts), `S3_HD_WELLEN=1` (the game's waves on the own ground too).
`LIFT_TRACE_CALLS=1` when lifting makes every function print its entry (slow; for finding where a codec fails).
