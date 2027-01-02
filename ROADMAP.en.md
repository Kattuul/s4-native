# Roadmap of Terra Renovata

[Deutsch](ROADMAP.md) · **English**

Terra Renovata ("the renewed land") makes The Settlers III playable on current Linux systems. This roadmap is expressly **LLM- and harness-agnostic**. Goals and acceptance criteria apply regardless of whether a person or an automated tool works on them; no particular model or execution system is presupposed.

## Guiding principles

1. The original behaviour is preserved as the yardstick and as the default.
2. Modern presentation should keep the charm of the original, not merely reach technical maximum values.
3. Every feature is documented in `EVIDENZREGISTER.md` with reproducible evidence and its limits.
4. Your own game files, generated lifted code and built game binaries stay outside the repository.
5. The order describes technical dependencies; it is not a promise of dates or completion.

## Goal 1: Adaptive widescreen patch

**Intended result:** Supported widescreen formats and resolutions without geometric distortion, unwanted cropping or unusable HUD elements.

**Work packages:**
- Locate hard-coded 4:3 limits in the S3 code, the DirectDraw/GDI layer and the front end.
- Decide whether a widescreen format shows more of the map, and how HUD, menus, cursor and mouse coordinates are anchored.
- Keep the 4:3 behaviour as the default and as a regression test; introduce widescreen step by step and optionally.
- Connect the window, full-screen, monitor and refresh-rate logic with the new render format.

**Acceptance:** A traceable derivation of the changed limits; correct input across the whole visible area; a readable HUD; no stretching or cropping as a substitute; 4:3 and widescreen tests including loading saved games.

**Status (2026-12-27):** Widescreen at 1072×600 and 1280×720 is implemented with `--resolution`; the menus stay at 800×600. With `--refresh` the game draws at the monitor's rate; `--output` (AP 4K-03) selects the output size explicitly and independently of the game resolution (4K presentation of the logical 1280×720 picture). `--preset` (2027-01-01) combines the two into four presets: original, 1080p, WQHD and 4K, also in the launcher (`S3-PRESET`). Open: larger map views for WQHD and 4K, the campaign, multiplayer and movies in widescreen, monitors above 75 Hz (only synthetically proven for lack of hardware, S4-4K-03). Evidence: `S3-WIDE`, `S3-REFRESH`, `S4-4K-03`.

## Goal 2: Optional modernised controls

**Intended result:** An input scheme that can be enabled separately and meets modern expectations without replacing the original behaviour.

**Work packages:**
- Record the existing mouse, keyboard, camera and scrolling assignments completely.
- Decide on concrete modernisations on the basis of this inventory instead of introducing unchecked new assignments.
- Define selection, persistence and visible status of the control variant; the original stays the default.
- Check Wayland/X11, window/full screen, relative mouse movement and right-drag separately.

**Acceptance:** Switching at run time or before the start is documented; no input is lost in original mode; known cursor and right-drag cases are regression-tested; the new assignment is described completely.

**Status (2026-12-27):** The inventory exists (`docs/analyse/`), moving the map with the middle button and the mouse wheel is implemented with `--mouse-scroll`, key repeat is fixed. Open: free key assignment, further mouse gestures, touch and trackpad. Evidence: `S3-MOUSESCROLL`.

## Goal 3: GPU rendering with Vulkan

**Intended result:** An optional Vulkan path with a clearly delimited area of responsibility and the software fallback preserved.

**Current state:** The presentation boundary is defined: the guest publishes RGBA8 pictures (`s4_host::present::Frame`); renderer, scaling, letterbox and mouse coordinates live in the front end.

`s3play --renderer auto|opengl|vulkan|gpu|software` selects the SDL renderer; the format contract, device and VSync tracing, fallback chain and validation opt-in are available.

Vulkan and SDL_GPU runs as well as read-back comparisons are evidenced on the reference system (details: `S3-RENDERER`, `S3-RENDERER-INFO`, `S3-RENDERER-ROBUST`, `S3-RENDERER-GPU`, `S3-RENDERER-ACCEPT`). The presentation boundary and renderer chain have passed acceptance for the documented conditions.

**The game still draws its graphics on the CPU.** `--renderer vulkan` presents the finished CPU picture through SDL's Vulkan backend; SDL owns the surface and swapchain and offers no custom passes.

A dedicated Vulkan path with device/surface selection and a productive GPU game renderer are still missing. The existing wgpu layer and `tools/fsr1probe` can serve as starting points, but are not a productive S3 integration.

**Recommended work packages:**

1. **Define the scope:** First decide which stages move to Vulkan — presentation, filters/passes, or parts of the actual game drawing. Game logic is explicitly left untouched.

2. **Inventory the drawing path:** Catalogue the DirectDraw/GDI drawing paths used and the HD composition, and define a backend interface for drawing commands. The software path remains the reference and fallback.

3. **Build the Vulkan foundation:** Define and implement devices and queues, surface/swapchain, texture formats and colour space, render passes, pipelines, shaders, synchronisation, resize/monitor changes, VSync, validation, device loss and resource lifetimes. Deliberately choose between a dedicated Vulkan path, SDL_GPU and wgpu.

4. **Migrate incrementally:** First build a dedicated presentation path for existing frames as a technical milestone — this is not yet a GPU game renderer. Then move a first actual drawing pass, for example ground or sprites, followed by further graphics categories, HUD/text, HD composition and filters to the GPU.

5. **Optimise the data path:** Keep GPU intermediate results between passes without CPU read-back and avoidable full-frame uploads wherever possible. Measure upload, presentation and GPU completion end to end; the existing 4K upload measurements identify the relevant bottleneck.

**Open item: HD picture without the detour through a larger intermediate size (2027-01-01).** With `--hd` the CPU always puts the picture together at the integer factor 2 or 3, even if the output is smaller. The `1080p` preset therefore produces 2560×1440 pixels, which are then reduced to 1920×1080; drawing directly at the output size would take about 44 % fewer.

- *Cost today:* Composition takes about as long for `1080p` as for `wqhd`, with medians of 4.8 and 4.4 ms (single runs). The reduction itself is hardly noticeable on the CPU side; GPU time is not captured (`S3-PRESET`). The possible gain has not been measured yet.
- *Preferred route:* Move the HD composition to the GPU as part of work packages 2 to 5 and draw directly at the output size there. This helps every preset and also avoids uploading the finished full picture.
- *Alternative:* A CPU factor of 1.5 with its own graphics packs. It only helps `1080p` and only makes sense once that preset is shown to be too slow in large settlements.
- *Groundwork:* [PR 36](https://github.com/Kattuul/terra-renovata/pull/36) contains the renderer selection including Vulkan and SDL_GPU, the inventory of which stage runs on the CPU or GPU (`S3-RENDERER-GPU`), the acceptance matrix (`S3-RENDERER-ACCEPT`), the measurement baseline (`docs/messgrundlage-4k.en.md`) and `tools/fsr1probe` as an example of custom GPU passes. It does not move the composition to the GPU yet. Its measurements also show that uploading a 4K picture through SDL's Vulkan renderer costs a median of 53.6 ms of CPU time (`docs/abnahme-4k.en.md`); `--renderer vulkan` alone therefore does not solve this item.
- *Done when:* `1080p` no longer needs a larger intermediate picture, the image comparison with today's result shows no visible seams or misplacements, and the end-to-end time in a large settlement has been measured before and after.

**Open item: draw the ground on the GPU during fast map scrolling (2027-01-01).** The own ground (`--hd-ground eigen`) is produced on the CPU. That is enough as long as only narrow strips come into the picture. Fast movements and map jumps need a large part of the picture in a single step.

- *Cost without the interim solution:* In one measured game session (preset `4k`, monitor with 2560×1440 at 75 Hz, single run), 11 to 24 % of the frames in sections with much movement took longer than 13.3 ms, mostly 20 to 40 ms. About 15 frames were around 100 ms; such a frame cost 1.0 to 1.8 s of CPU time across all cores. At rest it is about 7 ms.
- *Preferred route:* Move the ground to the dGPU as the first dedicated drawing pass of work package 4: map corners, light and ground tiles as buffers and textures, colour and water in the shader. Following work package 5, the result stays on the GPU. Without that second part, the upload uses up the gain again.
- *Interim solution on the CPU:* During fast movements, first draw new areas more coarsely and sharpen them over the next frames. This is implemented and measured (`S3-BODEN-SCROLL` in the evidence register), but does not replace the GPU route.
- *Done when:* fast scrolling and map jumps stay below the monitor's frame time without coarse drawing, the image comparison with the CPU ground shows no visible differences, and the software path is preserved as a fallback.

**Acceptance:** Every increment must meet the following criteria:

- Explicit selection and an unchanged software path with fallback.
- Image comparisons against the software reference.
- Resizing/monitor changes and validation, format and resource errors fixed or documented.
- Reproducible end-to-end measurement conditions and results in `EVIDENZREGISTER.en.md`.
- Unchanged game logic, guest coordinates and savegames.
- Synchronised German and English documentation.

**Recommendation:** Evaluate FSR only after work packages 1–5, default off and with a software fallback; until then it remains a prototype.

**Limits of the current evidence:** Read-back is not equivalent to physical monitor pixels.

Real device-loss events, interactive resizing and monitor changes under Wayland, software VSync, OpenGL device assignment and guest-frame lifetime through a clean game exit are not fully evidenced. An optional GPU Scale2x pass also remains open.

FSR measurements are offscreen and do not prove an end-to-end gain. Details and measurement conditions: `S3-RENDERER-ACCEPT`, `S4-4K-05`, `S4-4K-06` and `docs/fsr1-prototype.en.md`.

## Goal 4: High-resolution graphics and text

**Intended result:** Ground, buildings, figures, interface and text optionally appear at a clearly higher resolution and remain recognisable as The Settlers III. The model for how to treat the original is *Age of Empires II: Definitive Edition*.

**Starting point:** The game draws, in software, a picture of at most 1280×720 pixels that is then enlarged. Higher-resolution graphics would only appear larger in it, not sharper. More detail therefore requires renewing the graphics and the drawing path together.

**Chosen approach:** The graphics are upscaled locally by AI from your own copy of the game. Individual important graphics can be improved by hand later. This version is the foundation and fills the gaps until the redesign planned for the long term (see below) replaces a motif.

**Way of working:** The iterations build on one another. Each delivers a visible or measurable result and ends with a decision by the maintainer: continue, adjust or stop. Only then is the next iteration planned in detail.

| Iteration | Content | Result for the decision |
|---|---|---|
| 1. Style sample | One building, one settler with a walking animation and a piece of ground are upscaled locally; nothing changes in the game. | Original and new version side by side: is the style pleasing, does the animation stay calm, are transparency, shadows and player colours right? |
| 2. Feasibility of the drawing path | Find the places in `S3.EXE` where ground, buildings, figures, interface and text are drawn; also clarify which texts are baked into images. | Documented drawing calls and a reasoned assessment of whether they can be intercepted individually. |
| 3. Breakthrough | Output a single kind of graphics in the game at a higher resolution, at first with the original graphics. | Same position, occlusion and game logic as in the software path; measured frame rate. |
| 4. Text | Draw texts that the game outputs through Windows at full resolution. | Readable texts without overflow in the panel and menus. |
| 5. Further kinds of graphics | Convert ground, buildings, figures and interface one after another, each checkable on its own. | For each kind of graphics an image comparison and a measurement of frame rate, memory and disk space. |
| 6. Local generation | A tool that creates the new graphics on your own computer from your own copy. | A repeatable procedure without game content in the repository. |

**Status:** Iterations 1 to 3 have been reached. `s3play --hd` (off by default) draws buildings, figures, landscape objects, shadows and player colours at twice the resolution; iteration 5 is thereby anticipated for these kinds of graphics. The ground is enlarged softly or, with `--hd-ground eigen` and locally generated tiles, redrawn; the interface is only doubled. The graphics are generated by `tools/hd/make_packs.py` locally from your own copy (iteration 6). Open are the text (iteration 4), acceptance of the project's own ground, and the interface. Evidence and limits: `S3-HD` in `EVIDENZREGISTER.md`; use: `s3/README.md`.

**Status of moving graphics (2027-01-02):** An HD pack can hold up to 63 further pictures for a graphic, which `s3play --hd` shows one after another, for example for a waving flag. Implemented and tested with artificial images; the visual check in the game was passed on one building with a waving flag. Format: `docs/blender-export.en.md`; evidence: "S3-HD, moving graphics" in `EVIDENZREGISTER.en.md`.

**4K status (27.12.2026, AP 4K-03):** With `--hd-factor 3` (default stays 2) the window composes the picture natively at three times the size (AP 4K-02). New in AP 4K-03 is `--output auto|<width>x<height>` (variable `S4_OUTPUT`): the output size (window/full screen) is explicitly selectable independently of the game resolution. `--output 3840x2160` presents the logical 1280×720 picture in 4K — without `--hd` SDL scales with `--scale` (letterbox, defined scaling), with `--hd --hd-factor 3` natively at 3840×2160. Guest resolution, map section, mouse coordinates and savegames stay unchanged; when the requested size does not fit the monitor it is capped (message, actual state in the measurement CSV). The refresh chain (`--refresh` → DirectDraw `WaitForVerticalBlank` → SDL VSync) verifiably follows the monitor rate; no 75 Hz cap exists in the code (rates above it only synthetically proven by unit test for lack of hardware). The launcher now offers HD factor and output size as its own settings. Real 2×/3× measurements and limits: `EVIDENZREGISTER.md` S4-4K-03.

**4K status (27.12.2026, AP 4K-04):** The reproducible 2×/3× export pipeline is in place. `tools/hd/make_packs.py --factor 2|3` now writes both factors explicitly: 2 stays `S3HD0001` and bit-compatible, 3 writes `S3HD0002` with the factor as a little-endian u32 in the header; invalid factors, contradictory image dimensions and existing packs of another factor stop with a clear message, and 2× and 3× packs need separate `--out` folders. New is `tools/hd/blender_pack.py`: it takes own renderings (for example Blender, rendered at `render_scale` times the game's pixels, typically 6×) into a pack — reduction by `render_scale // factor`, crop to the contents with the corner rounded to a multiple of the factor (otherwise anchor errors at 3×), anchor `crop // factor - anchor`, plan schema with an optional file check. Without `--keep-unplanned` a partial pack results; the fallback semantics are pinned: a pack of another factor counts as empty, and within a matching pack **each missing graphic falls back on its own** through the chain (season pack → pack without season → game graphic enlarged) — a partial 3× pack therefore does not pull intact graphics back to the original together. This makes the roadmap rule "if a motif is missing, the upscaled version or the original appears" explicit for 3×: for a consistent 3× picture the folder needs a 3× pack per file (upscaled base plus own motifs). Pipeline, schema and the duty to state each motif's origin (natively rendered / AI-upscaled / resampled — not to be equated) are in `docs/blender-export.md`. First native 3× motif packs exist locally (ground, building groups, carrier, trees/objects/wares, pigs, fire/fish); not yet exportable were player-coloured figures (donkeys, boundary stone), composed beehives and the sample-scene buildings that exist only in 2× — details and measurements: `EVIDENZREGISTER.md` S4-4K-04. Open for the following packages: the FSR 1 comparison (05), the overall acceptance (06), the open motif groups, a physical 4K output and rates above 75 Hz (still only synthetically proven for lack of hardware).


**Stand 4K (2026-12-27, AP 4K-05):** The FSR 1 prototype and the controlled 4K comparison are in place, the productive code remains unchanged. `tools/fsr1probe` ports AMD FidelityFX Super Resolution 1 (official GPUOpen-Effects/FidelityFX-FSR, tag v1.0.2, commit a21ffb8f6c13233ba336352bdff293894c706575, shader v1.20210629, **MIT license**, copyright 2021 AMD; original files and license under `tools/fsr1probe/vendor/`) as CPU reference and as WGSL compute pass (EASU + RCAS), offscreen on the Vega 56 with readback and timing incl. a real GPU completion wait; CPU and GPU output agree in the cross-check within 1 LSB. The renderer probe `scale` mode now optionally takes an input file (backward compatible), and the new `tools/renderer-probe/fsr1_compare.py` compares upscalers on identical input at 3840×2160 against a native reference (metrics + contact sheets, outputs only in the local evidence path of AP 4K-05 outside the repository). Results (details and limits: `EVIDENZREGISTER.md` S4-4K-05): FSR pass offscreen 720p/1080p/1440p→4K median 1.06–1.62 ms incl. GPU completion (without window present); real runs reproduce AP 4K-04 (3×: compose 7.22 ms, total 9.94 ms) and show 2× with compose 3.65 ms/total 4.87 ms (−82 MB RSS); in the controlled comparisons EASU leads on PSNR/edge PSNR ahead of linear and nearest (real 1440p→4K: 32.1/26.8 dB vs 31.9/26.7 and 30.8/25.6), FSR1+RCAS trades some PSNR for sharpness, and no upscaler reconstructs missing native pack details (guest frame without HD graphics: only ~18–19 dB). Nearest profits at integer factors from the box derivation of the comparison inputs (metric bias, not a quality judgment); the image quality judgment remains with the maintainer based on the local contact sheets. Still open: the open motif groups, a physical 4K output, rates above 75 Hz, a maintainer judgment on image quality and — if wanted — a productive FSR option (default off, with fallback, behind the presentation boundary; recommendation in `docs/fsr1-prototype.en.md`). **AP 4K-06 (overall acceptance, 2026-12-27):** The independent overall acceptance is documented (`S4-4K-06`, `docs/abnahme-4k.en.md`): commit chain verified, all automated tests repeated on the final state (137/137 s3-play, 17/17 s4-host, 31/31 fsr1probe, 36/36 test_packs, 6/6 test_analyze_game, 18/18 test_fsr1_compare, 43/43 test_kern), existing CSV evidence re-analysed (all published values reproduce exactly), small real smoke test (original default vs. `--hd --hd-factor 3 --output 3840x2160`) confirms native 3× texture size, 4K capping at the monitor and partial-pack fallbacks. **Acceptance-ready:** native 3× path with fallback chain, `--output` with capping, monitor Hz tracking (up to 75 Hz real), export tools, measurement basis. **Only prototypical/synthetic:** FSR-1 as upscaler option (offscreen, productive integration currently not justified), 3840×2160 as output (capped at monitor), rates above 75 Hz. **Open:** missing native 3× motif groups and upscaled 3× base, physical 4K output, rates above 75 Hz, interactive mouse check, save neutrality (inconclusive), maintainer verdict on image quality, p95 just above 13.33 ms at 3× with full packs (single runs).

**Dependencies:** The breakthrough managed without the graphics-card path from goal 3: the larger picture is created on the CPU from the game's object list. For enlargements beyond 2× it must be checked again whether that path is needed.

**Interim solution:** Better filters for the finished picture, computed on the graphics card, can be tried independently. They smooth edges but add no detail and do not replace this goal. Licences of filters, AI models and tools must be checked before they are included.

**Acceptance:** The new graphics can be selected explicitly, the original graphics stay the default; game logic, mouse coordinates and saved games are unchanged; where a new graphic is missing, the original appears; image comparisons and measurement conditions are available; neither original graphics nor graphics upscaled from them are in the repository or in releases.

### Redesigning the graphics in Blender

**Maintainer's decision (2026-12-24):** In the long term all graphics will be modelled anew. The yardstick is display in 4K, that is, three times the original size at a map view of 1280×720. A Roman sawmill and a watchtower have already been made locally as samples.

**Scope:** Without shadows and player colours the graphics files contain about 1,400 images of landscape objects, 2,100 of buildings, 48,100 of figures and 1,200 others (counted locally).

| Step | Content | Result for the decision |
|---|---|---|
| 0. Rules and inventory | A directory of which image sequence shows what; fix viewing angle, sun, scale and colours. | Checked specifications that apply to landscape, buildings and figures. |
| 1. Sample scene | Sawmill and watchtower, plus a tree, a stone, a pile of raw material, a piece of ground and a walking carrier. | Does the style fit together, and do animation and player colour succeed too? |
| 2. General objects | Trees, stones, raw materials, border markers, graves, mushrooms and shared animals. | Comparison in the game for each group. |
| 3. Ground | First a drawing path of its own, then sand, snow, swamp, water and the fog of war. Can run in parallel with step 2. | Same position and transitions as in the original; measured frame time. |
| 4. Romans | Buildings with construction stages, then workers and soldiers. | One complete people in the new style. |
| 5. Further peoples | Egyptians, Asians and Amazons, each as in step 4. | One complete state per people. |
| 6. Ships and interface | Ships, panel, menus and icons. | Comparison in the game. |

**Rules for every step:** Style, tools and acceptance are governed bindingly by the [design guidelines for the graphics](docs/designrichtlinie-grafik.en.md). In addition:
- A model is not tied to any resolution. Rendering is done per screen at a suitable size, twofold for WQHD and threefold for 4K. Before larger quantities are produced, the composition in the game must also handle a factor of 3.
- Every motif goes through the same sequence: measure the original, model, render, compare outline, shadow and position, look at it in the game, judgement by the maintainer.
- Figures are built from a few base bodies with a shared skeleton and exchangeable clothing and tools.
- As long as a new motif is missing, the upscaled version or the original appears.
- The target is a frame time below 13 ms (75 Hz). Disk space and frame time are measured at every step.
- Models of our own also reproduce the original. As long as it is unclear whether they may be passed on, models and rendered images stay local and do not belong in the repository.

> Goals 5–7 added on 2026-12-26; version without binary addresses and original instructions.

## Common first foundation: clarify the semantics of the game clock (before goals 5, 6 and 7)

> **Shortened version – legal review open.** The sections on G0 and goals 5–7 edited in this version contain no original instructions, exact binary addresses or locations in the lifted code. Older documentation, code and history are not automatically cleaned up by this and must still be reviewed separately.

All three goals derive their state from the game clock. The project's own evaluation is done through `gamestate::current()`; `S3_CLOCK_TRACE=1` serves local observation. Measured in 13 SDL dummy runs: starting value 0, exclusively +4 steps, a median of 64 ms per step, a clock that stands still while paused and keeps running in the game menus examined. In the loading cases checked, the clock was not restored from the saved game and started at 0. Still open are practical overflow behaviour, dependence on the speed setting, campaign, briefing and LAN contexts, and real hardware with VSync. Details and limits are in `EVIDENZREGISTER.md`, S3-CLOCK.

## Goal 5: Day-night cycle (presentation only)

Intended result: an optional darkening in the render path, derived from the game clock. The original behaviour stays the default; game logic, guest coordinates and saved games stay unchanged. Work packages: define the time-of-day curve and the behaviour when paused; take the reset on loading observed in G0 into account and decide on an optional time base of our own; implement first in the software path behind `--day-night`/`S3_DAY_NIGHT` (off by default); define the readability of HUD, menus, selection frames and fog; carry out unit tests and frame comparisons. Acceptance: pixel-identical output without the flag, a reproducible series of images with the flag, game logic and saved games demonstrably unchanged, evidence with level and limits. **[Assumption]** A day-night cycle of the original's own is not evidenced in the repository. **[Evidenced for the loading cases checked]** There the clock starts at 0 after loading; a persistent time state of our own remains open.

**Status (2026-12-27):** Implemented as an experimental option: at night only the map becomes darker and bluish, side panel and texts stay bright, with `--hd` too; selectable in the launcher. Still open are acceptance on a real screen, proof that game logic and saved games stay unchanged, and a time base of our own that survives loading. Evidence: `S3-DAYNIGHT`.

## Goal 6: Changing seasons (graphics packs through the HD mechanism)

Intended result: optional season graphics packs through the existing HD pack mechanism; the season is derived from the game clock. Consequences for the game logic are expressly left out. Work packages: define the season curve and the starting season; take inventory of the motifs relevant to seasons; define the pack format and the fallback chain season pack → normal HD pack → doubled original; extend the tool and the run-time change with synthetic tests; measure memory needs and loading times. Existing packs must keep working or receive clearly reported versioning. Acceptance: unchanged behaviour without season packs/flag, with packs a reproducible change at logged clock values, a documented fallback, unchanged saved games and game logic, and evidence S3-SEASONS. **[Open]** motifs relevant to seasons, real packs, memory needs and loading times. In the G0 loading cases the derived season begins with spring after the reset; a persistent time base of our own remains a decision for the maintainer.

**Status (2026-12-27):** The mechanism is implemented with `--hd-seasons` and tested with artificial data, but not in the game. Seasonal graphics do not exist yet. Evidence: `S3-SEASONS`.

## Goal 7: Manual control of workers

Intended result: optional direct orders to individual settlers/carriers; the original AI stays the default. First the questions about saved games and LAN must be settled along with read-only reverse engineering, and only then a small injection of orders behind a flag of its own. **[Evidenced with distinctions]** The hooks of `gamestate`/`mousescroll`/`hd`/`wide` only read during the run; `slotmenu.rs` (`--slot-names`) already contains limited run-time writes and guest calls for menu/save-slot state. Writes to unit/order state are not derived from this and remain a category to be examined separately. Recommended, not proven: orders as synthetic original input, and at first single player only. Acceptance: a documented decision on saved games/LAN, reverse-engineering findings with source and limits, original behaviour as a regression-tested default, a saved-game round trip and clarified publication limits. **[Open]** unit structures, order functions, saved-game content and long-term LAN synchronisation.

**Status (2026-12-27):** Only the read-only preliminary clarification has been done (`S3-UNITCONTROL`).

## Recommended order of priority

The game clock (G0) is clarified; goal 5 and the mechanism of goal 6 exist as options. Next:

1. Continue goal 4: redesign with the sample scene, the project's own ground and the interface.
2. Catch up on open acceptances: goals 1 and 5 on a real screen, campaign and multiplayer in widescreen.
3. Goal 7 only after the questions of saved games, LAN and law are settled; read-only clarification can run in parallel as long as nothing is written.

## Later goals

Still without work packages and order:

- Check multiplayer in the LAN and make online play possible
- Upscale cutscenes losslessly
- Touchscreens and gestures on trackpads
- Ray tracing or path tracing and Lossless Scaling

## Ideas from the brainstorming (2027-01-02)

The maintainer's ideas. They are not committed to, have no order and no work packages yet; those will be put together next, by effort and complexity. The classification is a first estimate without any investigation in the game.

### Presentation only (fits goal 4)

- **Water at the waterworks:** water visibly flows into the basin next to the building. Animated HD graphics already exist.
- **Shipbuilding:** improved animation.
- **Carrying frame:** settlers carry raw materials and goods on a frame instead of in their hands. Decide before the characters are modelled.
- **Faces:** slightly different faces for each character of a people, to make them feel more alive. It is open whether a character can be recognised permanently and whether the difference is visible at this size.

### Seasons (extends goal 6)

- Seasons in a rhythm whose timing is still to be defined; possibly droughts and the like. So far goal 6 changes graphics only; effects on the game would be new game rules.

### New game rules

These ideas change the game logic and therefore go beyond the goals so far. Before any commitment, the following need to be clarified: feasibility in the lifted `S3.EXE`, pathfinding, computer opponents, saved games, multiplayer and legal questions. They would be optional; the original behaviour would remain the default.

- **Walls with gates**, similar to *Age of Empires II*.
- **Road building with bridges**, possibly for the Romans only.
- **Draining swamps** to gain land.
- **Dams** that also act as a weapon: if the enemy tears them down, a flood wave follows.
- **Water mills** that may only be built on flowing water.
- **Quarries in the mountains.**
- **Horse breeding** in addition to donkey breeding.
- **Transport carts** for raw materials and goods, pulled by donkeys or horses.
- **Growing more kinds of food** besides grain.
- **Warships and fishing boats.**
- **Lighthouses** that improve the navigation and speed of ships, especially in the dark.

## Assumptions vs. evidence (overview)

**[Evidenced for the measurement conditions named]** clock starting value 0, +4 steps, median 64 ms under SDL dummy conditions, pause behaviour, the menu cases examined and the reset on loading in the cases checked. **[Evidenced with distinctions]** existing read-only hook paths and the limited writing `slotmenu` precedent. **[Open]** overflow in practice, dependence on the speed setting, further game contexts, motifs relevant to seasons, unit/order structures, saved-game content and long-term LAN synchronisation. **[Assumption]** that the original has no day-night cycle and that goal 7 can be limited to single player. **[Open for legal review]** older analysis documents, address constants in the code, commit messages and Git history.

## Feature requests

Not scheduled yet; scope and order are open.

### Naming save slots yourself

**Request:** Saved games should be able to receive a name of your own when saving, which is also visible when loading. It is entered directly in the game's save menu, not in the launcher.

**Status:** Implemented with `s3play --slot-names` (off by default). The names are in `Save/slotnames.txt`; the format and file names of the saved games stay unchanged. Slots in use ask before they are overwritten. Use: `s3/README.md`.

**Still to be checked:** slot names in widescreen, and ending the game while a name is being typed.

### Program texts in German and English

**Request:** Launcher and messages of `s3play` in both languages of the repository, German first.

**Status (2026-12-27):** Implemented. The language follows the system and can be chosen in the launcher and with `--lang`. Tested automatically without the game, English also by hand with the real game. Evidence: `S3-LAUNCHER`.

**Still to be checked:** a screen reader.

### Styling the launcher after the peoples

**Request:** The launcher should be easy to understand for non-technical players, with pictures and colours based on the peoples of the game.

**Status (2027-01-01):** Implemented: a start page with two questions (look, picture size), favourite people, light and dark view, monitor with model name and refresh rate. The styling changes nothing about the options for `s3play`. Tested automatically with a stand-in for the game, and by hand with the real game in WQHD. Evidence: `S3-LAUNCHER`.

**Still to be checked:** a screen reader, opening the links in the browser, and large system text with the light and dark switch.

## Cross-cutting rules and completion criterion

- Before implementation begins, record the current state and open questions in `EVIDENZREGISTER.md`.
- After every change, report tests, manual checks and remaining limits separately.
- Maintain the published status in the README and in the status paragraphs of this roadmap; the root `STATUS.md` stays strictly local.
- A goal is complete only when code, documentation, regression tests and acceptance criteria are all fulfilled together.

## Explicit non-goals

- Distorting stretching or trimming cropping presented as real widescreen.
- New controls forced by default, or a removed software renderer.
- Publishing game content, graphics upscaled from it, recreations without clarified rights, generated code, saved games, logs or built game binaries.
