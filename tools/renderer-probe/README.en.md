# Renderer probe (AP 3.6, extended with AP 4K-01)

[Deutsch](README.md) · **English**

Source of a reproducible measurement tool for the image and runtime comparisons at the
presentation boundary (`s3play --renderer auto|opengl|vulkan|gpu|software`). Only the source
belongs in the repository; built binaries, logs, raw frames and CSVs stay outside (default:
`/tmp/renderer-probe`) and are never committed. The measurement basis for real game runs
(`S4_PERF_CSV`, analysis `analyze_game.py`) and the acceptance criteria for the 2×/3×/4K
comparisons are in [docs/messgrundlage-4k.en.md](../../docs/messgrundlage-4k.en.md).

## What it measures

- `modes` (AP 4K-01): every display with all its modes (resolution @ Hz) — the monitor-rate
  inventory for the measurement conditions; no renderer and no window, read-only.
- `info`: active renderer, SDL/video driver, native texture formats, the upload format chosen by
  `renderer.rs::select_frame_format` (preferred ABGR8888, else XBGR8888) and whether it is native,
  VSync read-back, display mode; for `gpu` the SDL_GPU device info.
- `format`: upload/readback proof with synthetic byte-wise RGBA frames — guest pattern (alpha
  255), layout pattern (alpha 0/64/128/255, blend mode NONE) and an alpha gradient over odd
  widths (e.g. 7x5, 13x11, 21x9, 640x480). Expectation: colours exact on every backend; ABGR8888
  keeps the alpha byte exactly, XBGR8888 ignores the fourth byte; software converts mask-based and
  stays colour-exact.
- `scale`: scaling readback (nearest/linear/pixelart/integer, letterbox resp. integer scale) with
  a deterministic feature pattern, several frame sizes (8x8, odd 13x11, game-like
  640x480/800x600/1024x768), letterbox geometry, an absolute block check for nearest at an exact
  integer factor, and a raw dump per backend for cross-backend comparison.
- `resize`: window size requests (including odd sizes) with a readback per step; logs which size
  SDL actually reports (on Wayland the compositor decides).
- `bench`: runtime measurement with identical content and identical frame format — warmup, then
  repeated upload/render/present calls, per-frame update/render/present/total times into a CSV
  (AP 4K-01: sixth column `rss_kb`, resident set size from /proc on Linux).
  VSync 0 = raw backend times, VSync 1 = pacing; both are measured separately and never compared
  mixed.
- Synthetic 2×/3×/4K cases (AP 4K-01, in `run.sh`): scaling readbacks 1280×720 → 2560×1440 (2×)
  and → 3840×2160 (3×/4K) plus benches with large source textures at VSync 0. They measure
  upload, scaling and memory on the real GPU — **not a physical 4K output and no 4K pacing** and
  must be labelled synthetic in every statement.

## Limits (stated with every claim)

- `SDL_RenderReadPixels` reads the current render target (offscreen texture or window back
  buffer). That is **not** the same as physical monitor pixels; "identical output" always means
  identical readback.
- Xvfb/llvmpipe is not a Vega proof: check the device name in the `info` logs before trusting any
  number (reference: "AMD Radeon RX Vega (RADV VEGA10)", not "llvmpipe").
- Sampling rounding differences (e.g. linear/pixelart at a non-integer factor on software) are
  documented and distinguished from exactly expected equality; `analyze.py` reports both
  separately.
- A single window on a live desktop session measures under compositor conditions; the measurement
  conditions (window size, mode, VSync, warmup, runs) are in every log and in
  `EVIDENZREGISTER.md`.

## Build and run

```sh
tools/renderer-probe/run.sh [result-dir]     # builds and runs the whole matrix
python3 tools/renderer-probe/analyze.py [result-dir]   # comparisons and statistics
python3 tools/renderer-probe/test_analyze_game.py      # synthetic tests of the game-run analyzer
```

For real game runs, `s3play` writes a measurement CSV with `S4_PERF_CSV=<file>` (schema in
`s3/play/src/perf.rs`); `python3 tools/renderer-probe/analyze_game.py <csv> [<csv>...]` evaluates
it (phases per frame, new guest frames vs. redraws, pack loads, RSS). Details, measurement
conditions, acceptance criteria and limits: [docs/messgrundlage-4k.en.md](../../docs/messgrundlage-4k.en.md).

Requirements: a real display session (Wayland or X11) with the GPU present; `vulkan` and `gpu`
need a real surface. The script finds the SDL3 headers via `pkg-config`, else via the Homebrew
prefix (`/home/linuxbrew/.linuxbrew/include`, reference system Bazzite with SDL 3.4.22 from
Homebrew, runtime `/usr/lib64/libSDL3.so.0`); `SDL_CFLAGS`/`SDL_LIBS` override that. Every case
runs as its own process under `timeout` with a cleaned environment
(`LD_LIBRARY_PATH`/`LD_LIBRARY_PATH_ORIG` removed).

The tool's output is diagnostic output only (English, cf. AGENTS.md); this README exists in both
languages.
