# Measurement basis for the 4K comparisons (AP 4K-01)

[Deutsch](messgrundlage-4k.md) · **English**

**Status:** working basis for work packages 4K-01 to 4K-06 (native 4K output with the existing high-resolution graphics, better image quality, refresh-rate-dependent FPS without changing game speed). It replaces no acceptance in `ROADMAP.md`; goal 4 and its frame-time target (under 13 ms at 75 Hz) remain authoritative.

## Goal

A small, reproducible measurement basis so that the later 2×/3×/4K comparisons (packages 02 to 06) rest on the same conditions. Captured — separately as far as technically possible — : CPU/guest and HD composition, pack loads, texture upload, presentation, total frame time, memory usage, output resolution, monitor Hz and VSync. Existing tooling (`tools/renderer-probe/`, the hooks `S4_FPS`, `S4_DRAW_TRACE`, `S4_RENDERER_TRACE`, `S4_FRAME_DUMP`) stays unchanged and is extended, not replaced. Productive render behavior does not change: all new measurements are switched by environment variables and are inert without them.

## Tools

### 1. Real game runs: `S4_PERF_CSV=<file>` (module `s3/play/src/perf.rs`)

With the variable set, `s3play` writes one CSV file (one header line, three row kinds in the `kind` column):

- `info` — the output state SDL reports: renderer, output/window size in pixels, logical presentation, display mode with Hz, VSync read-back; at start, on display/mode changes and after a successful controlled renderer switch (`reason=renderer switch`, before the next frame row). `detail` carries the key=value pairs.
- `frame` — one drawn frame: guest frame sequence (`seq`), guest/texture/window sizes, the front-end phases in ms (`compose_ms`, `update_ms`, `render_ms`, `present_ms`, `total_ms`), the CPU deltas since the previous frame row (`cpu_proc_ms` process, `cpu_guest_ms` main guest thread) and the resident set size (`rss_kb`). `compose_ms` is empty on redraws (the composed frame is reused from the cache); redraws are recognizable by a repeated `seq`.
- `pack` — one graphics pack (`.s3hd`) read on first use: `seq` = file number, `total_ms` = load time, `detail` = file name, season, bytes, graphic count.
- `ground` — one own-ground tile file loaded; `total_ms` = load time.

Analysis: `python3 tools/renderer-probe/analyze_game.py <csv> [<csv>...]` (statistics split into new guest frames and redraws, median/p95/p99, RSS course, pack loads). Synthetic tests: `python3 tools/renderer-probe/test_analyze_game.py`. The CSV is a run artifact and is not committed.

### 2. Synthetic frames: `tools/renderer-probe/` (AP 3.6, extended in AP 4K-01)

- New `probe modes`: every display with all its modes (resolution @ Hz) — the monitor-rate inventory for the measurement conditions; no renderer, read-only.
- `probe bench` now writes a sixth CSV column `rss_kb` (resident set size from /proc, on Linux).
- `run.sh` additionally runs a **synthetic** 2×/3×/4K section: scaling readbacks 1280×720 → 2560×1440 (2×) and → 3840×2160 (3×/4K, nearest/pixelart/linear) plus benches with large source textures (2560×1440, 3840×2160) at VSync 0. These cases measure upload, scaling and memory on the real GPU — **not a physical 4K output and no 4K pacing** and must be labelled synthetic in every statement.
- `analyze.py` evaluates all `bench*.csv` (including the RSS column) and prints the mode inventory (`modes.log`).

## Measurement conditions every comparison must record

- Device and driver (check the device name in the log: reference "AMD Radeon RX Vega (RADV VEGA10)", not "llvmpipe"), SDL/Mesa versions, session (Wayland/X11).
- Monitors and modes per display (from `probe modes`): resolutions and refresh rates.
- Renderer (`--renderer`), VSync (wanted and read-back), window size in pixels, logical presentation, scale mode.
- Guest picture size, texture size (HD factor), frame content (real scene or synthetic), warmup and run counts, timeout/abort conditions.
- Release build; real runs with a temporary copy of the legally owned game files and a fresh `XDG_DATA_HOME` per run; runs one after another, not next to builds or renderings.
- For real runs: savegame/scene and the click sequence are part of the conditions; a single run proves no general validity.

## Acceptance criteria for the 2×/3×/4K comparisons (binding for AP 4K-02 to 06)

1. **Separated phases:** compose/update/render/present/total per frame from `S4_PERF_CSV`, as median and p95/p99 (not only mean), new guest frames and redraws reported separately.
2. **Frame time:** target under 13 ms at 75 Hz (ROADMAP goal 4). With VSync on, the monitor's pacing applies (≈13.33 ms @74.99 Hz); CPU-side total time and pacing are measured separately, VSync off and on never mixed.
3. **Memory:** RSS course (`rss_kb`) and pack bytes per load; compare 2× against 3×/4K with the same scene — no uncontrolled growth.
4. **Pack loads:** load time and bytes per pack (`pack`/`ground` rows); first build-up and steady operation reported separately.
5. **Output resolution, monitor Hz, VSync:** `info` rows at start, on display changes and after a successful controlled renderer switch. A physical 4K output is only claimed with a proven 4K monitor; otherwise 3840×2160 counts as a synthetic/open case.
6. **Image equality:** readback comparisons (`probe format`/`scale`) stay byte-exact on opengl/vulkan/gpu; readback is not the same as physical monitor pixels.
7. **Honesty:** no FPS or 4K claim without measurement; automatically checked, manually checked, injected and not checked clearly separated (AGENTS.md).

## Measurement limits (accompany every statement)

- The phase times are CPU-side call times around the SDL calls, not GPU completion.
- `cpu_guest_ms` is the process CPU minus the window thread (the primary thread runs the SDL loop), i.e. all guest threads plus the audio mixer; a per-guest-thread split is not available.
- RSS and CPU counters come from /proc (Linux) and are point-in-time samples per row; empty off Linux.
- `compose_ms` is empty on redraws (cache); the analysis separates redraws via the sequence number.
- A single window on a running desktop session measures under compositor conditions.
- The synthetic 4K cases (3840×2160) measure upload/scaling/memory, not a physical 4K output and no 4K pacing; without a 4K monitor physical 4K output remains open.
- Xvfb/llvmpipe is not a Vega proof.
- Asset basis (AP 4K-01, details in the local inventory outside the repository): all existing motif packs are 2×; only the own ground additionally exists in 3×. **Update AP 4K-02:** the HD factor is no longer hard-wired to 2 — `--hd-factor 3` (default 2) composes the picture natively at 3×, the pack format is extended by `S3HD0002` with a factor field, and a small local proof set (sawmill 13_0/13_1, carrier sequence 0, own ground `kacheln_3.bin`) exists in 3× in the local evidence path of AP 4K-02 outside the repository (not committed). All other motifs fall back to the game's own graphic in a 3× run (documented fallback chain in `s3/play/src/hdpack.rs`); a 2× pack is never silently read as 3×. Real 2×/3× measurements and limits: `EVIDENZREGISTER.md` S4-4K-02. **Update AP 4K-03:** `--output auto|<width>x<height>` (variable `S4_OUTPUT`) selects the output size (window/full screen) explicitly and independently of the game resolution; `--output 3840x2160` presents the logical 1280×720 picture in 4K (without `--hd` SDL scales with `--scale`, with `--hd --hd-factor 3` natively). The `info` row of the measurement CSV now additionally carries `wanted_output=` (requested size) next to `output=`/`window=` (actual state), so a cap on the monitor is visible in the measurement data. The refresh chain was investigated: `pacing(hz)` in `s4/host/src/ddraw.rs` has no 75 Hz cap (20–1000 Hz); rates above 75 Hz are only synthetically proven by unit test for lack of hardware. Real measurements and limits: `EVIDENZREGISTER.md` S4-4K-03. **Update AP 4K-04:** The 2×/3× export pipeline is in place (`tools/hd/make_packs.py --factor 2|3`, new `tools/hd/blender_pack.py` for own renderings; pipeline and schema in `docs/blender-export.md`). First native 3× motif packs exist locally; groups not exported fall back per graphic through the documented chain (`a_partial_pack_falls_back_per_graphic` in `s3/play/src/hdpack.rs`). Each motif's origin (natively rendered / AI-upscaled / resampled) must be stated in the local manifest and not equated. Real measurements and limits: `EVIDENZREGISTER.md` S4-4K-04. **Update AP 4K-05:** The FSR 1 prototype (`tools/fsr1probe`, design and integration check in `docs/fsr1-prototype.en.md`) measures the FSR pass **offscreen incl. a real GPU completion wait** (blocking `device.poll` per iteration, serialized = single-frame latency, no pipelining; check the adapter in the log: "AMD Radeon RX Vega (RADV VEGA10)", not llvmpipe) — **without** window upload/present; upload/present continue to be measured separately with `probe bench` (CPU-side call times, no GPU completion). Image comparisons run through `tools/renderer-probe/fsr1_compare.py`: (a) SDL nearest/linear via the `scale` mode extended by an input file (real GPU readback), (b) FSR 1 (EASU, EASU+RCAS) via fsr1probe (WGSL compute pass on the real GPU or CPU reference; CPU↔GPU cross-check `--device both --check`), (c) a native reference. Synthetic inputs are derived from the native reference by box filter (**labelled as simulation**, not a real lower game resolution); real scenes come from real runs with identical scripts and identical pack sets, frame dumps via `S4_FRAME_SEQ`/`S4_FRAME_DUMP`/`S3_HD_DUMP`. The heritage of each image must be stated (native 3× Blender graphics / downscaled 6× sources / FSR reconstruction); FSR must not be presented as a replacement for missing native details or as automatically better image quality. Contact sheets and comparison images live only in the local evidence path of AP 4K-05 outside the repository (not in the repository); automated metrics (PSNR, edge PSNR, MAE) do not replace the maintainer's judgment. Real measurements and limits: `EVIDENZREGISTER.md` S4-4K-05. **Precision added in the follow-up commit:** bench iteration 0 of the FSR prototype still contains the GPU time of the one-time upload before the loop ("without upload" holds strictly from the second iteration; medians over 30 iterations practically unaffected); further tool corrections and documented limits (among others the RCAS summation order with a possible last-ulp deviation from the official shader, artificial 1-px border edges from `edge_mask`): `docs/fsr1-prototype.en.md` section 7. **Update AP 4K-06 (overall acceptance):** The independent overall acceptance reviewed the chain 4K-01 through 4K-05: commit chain verified, all automated tests repeated on the final state (`101232f`) (137/137 s3-play, 17/17 s4-host, 31/31 fsr1probe, 36/36 test_packs, 6/6 test_analyze_game, 18/18 test_fsr1_compare, 43/43 test_kern), all 13 existing `perf.csv` re-analysed with `analyze_game.py` (all published values reproduce exactly — analysis of existing evidence, not a new measurement), small real smoke test (original default vs. `--hd --hd-factor 3 --output 3840x2160`) confirms native 3× texture size (3840×2160), 4K capping at the monitor (2560×1440) and partial-pack fallbacks. Full requirements matrix and overall recommendation: `docs/abnahme-4k.en.md`, evidence: `EVIDENZREGISTER.md` S4-4K-06.
