# FSR 1 prototype and integration check (AP 4K-05)

[Deutsch](fsr1-prototype.md) · **English**

**Status:** work package 4K-05 of 4K-01 to 4K-06. This prototype is deliberately **not** a
productive renderer change: `s3play`, the presentation boundary (`docs/ARCHITECTURE.en.md`), game
logic, guest coordinates and savegames remain unchanged. It delivers (a) a verifiable FSR 1
implementation, (b) controlled image and runtime comparisons at 3840×2160 and (c) a concrete
integration recommendation. Measurements and their boundaries are in the evidence register
(entry S4-4K-05), the measurement rules in [messgrundlage-4k.en.md](messgrundlage-4k.en.md).
The German version of this document is authoritative if the two diverge.

## 1. Source and license (binding)

The prototype ports **AMD FidelityFX Super Resolution 1** exclusively from the official source:

| Item | Value |
|---|---|
| Repository | <https://github.com/GPUOpen-Effects/FidelityFX-FSR> (AMD GPUOpen) |
| Revision | tag **v1.0.2**, commit **a21ffb8f6c13233ba336352bdff293894c706575** (2021-11-15) |
| Shader version in code | **v1.20210629** (`ffx_fsr1.h`) |
| License | **MIT**, "Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved." |
| License text | `tools/fsr1probe/vendor/license.txt` (unmodified from the repository) |
| Original files | `tools/fsr1probe/vendor/ffx_fsr1.h`, `ffx_a.h` (unmodified, SHA-256 in `tools/fsr1probe/README.en.md`) |

The MIT license permits use, copying, modification and distribution when the copyright and
permission notice are retained; both are provided by the vendor files and the license headers of
the ported sources. No game graphics, models or other local assets were uploaded to external
services; the research covered only the official AMD source.

## 2. What the prototype is

`tools/fsr1probe` (Rust, workspace member, wgpu 30 dependency like the existing `s4/gpu`):

- **CPU reference** (`src/fsr1.rs`): port of the 32-bit ("F") variant of **EASU** (Edge Adaptive
  Spatial Upsampling, 12-tap kernel with four gather footprints, direction/length accumulation,
  lanczos2 approximation, min/max deringing) and **RCAS** (Robust Contrast Adaptive Sharpening,
  5-tap cross, lobe limiter 0.1875, sharpness in stops) from `ffx_fsr1.h` — including the
  bit-trick approximations `APrxLoRcpF1`/`APrxMedRcpF1`/`APrxLoRsqF1` (bit-exact via
  `f32::from_bits`).
- **WGSL GPU pass** (`src/fsr1_easu.wgsl`, `src/fsr1_rcas.wgsl`): the same algorithms as compute
  shaders. EASU uses real `textureGather` calls with a filtering clamp-to-edge sampler (like the
  official Vulkan sample `FSR_Pass.glsl`), RCAS uses `textureLoad`; the EASU intermediate is
  rgba32float (the sample uses rgba32f/rgba16f), the RCAS output rgba8unorm. Compilation happens
  at runtime through naga (via wgpu) — **no external shader compiler needed**.
- **CPU↔GPU cross-check** (`--device both --check`): pixel-wise comparison of the outputs. On the
  reference system (AMD Radeon RX Vega, RADV VEGA10, Vulkan) both agree within at most **1 LSB**
  (hardware rounding of the rgba8unorm output); for most patterns the agreement is bit-exact
  (0 LSB). This verifies both the port and the gather semantics derived from the official code
  (footprint order).
- **Measurement**: `--bench N` measures submit time and total time **including a real GPU
  completion wait** (blocking `device.poll` on the submission) per iteration, serialized
  (single-frame latency, no pipelining); RSS from /proc; optional CSV with the columns
  `device,iteration,submit_ms,total_ms,rss_kb` (the `device` column distinguishes CPU and GPU
  rows, which share iteration numbers).

Port deviations from the official sample (deliberate, documented): RCAS loads clamp at the image
border (sample: raw `texelFetch`, undefined outside); `FSR_RCAS_DENOISE` is inactive exactly as in
the sample; `FsrRcasInputF` is empty (no input transform); alpha is not processed (output alpha
255, guest contract); the CPU evaluates the four EASU gathers as equivalent 12-tap fetches with
clamp-to-edge (GPU: real gathers). Rust `min`/`max` ignore NaN like SPIR-V `FMin`/`FMax` —
relevant for pure-black RCAS neighborhoods (unit test present).

## 3. Actually verified shader features (Vega 56)

Only what really ran counts as proof (adapter in the log: "AMD Radeon RX Vega (RADV VEGA10)",
driver radv/Mesa, **not** llvmpipe — llvmpipe is also present on the system and is explicitly not
selected):

- Compute pipelines and dispatch on the Vega (EASU and RCAS pass, workgroup 8×8).
- `textureGather` (EASU, three channel gathers per footprint) with a filtering clamp-to-edge
  sampler.
- `textureLoad` (RCAS) on an rgba32float texture (unfilterable float).
- Write-only storage textures: rgba32float (EASU intermediate) and rgba8unorm (RCAS output),
  each with copy-src readback.
- Uniform buffers (EASU constants as uint4 bit patterns like the original, RCAS sharpness) and
  `bitcast` bit tricks in WGSL.
- Readback of the GPU results and pixel-wise comparison against the CPU reference (see above).

Explicitly out of scope: temporal FSR, frame generation, DLSS, Reflex, ray tracing. FSR 1 needs
no ray tracing; the Vega 56 is only cited with the features that actually executed successfully.

## 4. Integration check: where could the pass be built in?

Three obvious paths were checked:

1. **Existing SDL renderer (probe tool / `s3play`)**: SDL's 2D renderer owns window, surface and
   swapchain but offers **no custom shaders/passes** — an FSR pass cannot be built in there, and
   `--renderer vulkan` alone does not make one available. The only option on this path would be
   CPU pre-processing plus upload (the prototype measures that as the CPU reference; productively
   that would be a CPU bottleneck). For comparisons, the probe `scale` mode gained an optional
   input file argument (backward compatible) so SDL nearest/linear readbacks run on the
   **identical input** as FSR.
2. **SDL_GPU**: supports compute/render passes with custom shaders but requires **precompiled
   shader bytecode** (SPIR-V on Vulkan). **No shader compiler is installed locally** (checked:
   glslangValidator, glslc, dxc, spirv-cross all missing); naga in the cargo cache could emit
   SPIR-V, but the wiring (Rust build step plus C SDL_GPU calls) and above all the **own device/
   swapchain chain** next to the SDL renderer that owns presentation and swapchain would not be a
   small change. Therefore not chosen.
3. **wgpu offscreen** (chosen): the repository's own wgpu dependency (`s4/gpu`) compiles WGSL at
   runtime; the prototype thus runs on the real GPU without new system tools, offscreen and
   without touching the game's swapchain.

## 5. Integration recommendation (if a productive option is wanted later)

A productive FSR 1 option would only make sense after its own small integration phase and would
then have to: be **off by default**, keep an original/software fallback (the fallback chain
`opengl → vulkan → gpu → software` stays untouched), work exclusively behind the presentation
boundary (no changes to game logic, guest coordinates or savegames) and implement the FSR pass as
its own SDL_GPU or wgpu path with its own swapchain attachment — the latter is the real effort,
not the shader. Before that, the open points from the evidence register (among others the missing
native 3× basis for all motifs, the maintainer's image quality judgment on the contact sheets)
must be resolved. Until then the commit is deliberately limited to prototype, tests and docs.

## 6. Measurement boundaries (binding together with messgrundlage-4k.en.md)

- The FSR timings measure the pass offscreen incl. GPU completion, **without** window
  upload/present; upload/present are measured separately with `probe bench` (CPU-side call times
  around the SDL calls, no GPU completion — as fixed in the measurement rules). Precision about
  the prototype bench: the input upload (`write_texture`) is submitted once **before** the bench
  loop, so the completion wait of **iteration 0** can still include that upload's GPU time —
  "without upload" holds strictly from the second iteration on (details and values: section 7).
- Readback comparisons are not physical monitor pixels; there is no 4K monitor and no >75 Hz
  hardware — 3840×2160 is a texture/output size, not a monitor proof.
- Synthetic inputs are derived from the native reference by box filter (labelled as simulation);
  real scenes come from real runs with identical scripts (details per run in the evidence
  register).
- Automated metrics (PSNR, edge PSNR, MAE) do not replace the maintainer's image quality
  judgment; contact sheets live only in the local evidence path of AP 4K-05 outside the repository, not
  in the repository. FSR 1 must not be presented as a replacement for missing native details or
  as automatically better image quality.

## 7. Review follow-up (follow-up commit on `vibe/4k-05-fsr1`)

An independent review of the AP 4K-05 commit confirmed vendor/license, the EASU/RCAS port,
buffer/readback/timing and the limited evidence statements, and reported tool findings. The
follow-up commit fixes them; **productive code `s3/`/`s4/` stays unchanged**, and the published
measurements from section 6 and the evidence register (S4-4K-05) remain unchanged — justified
per finding:

- **RCAS-only binding (`gpu.rs`):** `Method::Rcas` bound binding 0 permanently to the EASU
  intermediate, which the skipped EASU pass never writes — RCAS-only processed zeros. Now a
  dedicated bind group on `input_view` (rgba8unorm, `textureLoad` only; the unfilterable-float
  layout accepts the filterable format). New GPU test plus CLI run `--method rcas --device both
  --check` on the Vega: **max_abs_diff 0** at 320×180 and 1280×720, output not black (maximum
  channel value 255). Previous evidence used RCAS only in the Fsr1 chain (where the binding was
  correct) — no published values affected.
- **Uniform buffers (`gpu.rs`):** `UNIFORM` alone is insufficient for `queue.write_buffer`
  (`set_sharpness`); both constant buffers now have `UNIFORM | COPY_DST`. The new GPU test
  `set_sharpness_reaches_the_gpu` shows on the Vega that the changed sharpness arrives and
  CPU/GPU still agree. Changes no rendering of existing runs (sharpness was previously only set
  at pipeline creation).
- **Pattern edge cases (`patterns.rs`, `probe.c`):** `pattern_scale` wrote the blue neighbour
  pixel out of bounds for w≤2 (in `probe.c` a heap overflow, silent without ASAN — libasan is not
  installed locally), `pattern_pixelart` the staircase pixel for h≥w. Both now skip the pixel;
  the Rust port and C stay byte-identical (cross-check at 1×1/2×2/3×3/8×8), and old and new probe
  produce byte-identical readbacks at 320×180→1280×720. Regression tests for 1×1, 2×2, square
  and portrait; the published pattern sizes (≥320×180, 16:9) are unchanged.
- **CSV (`main.rs`):** new `device` column (`device,iteration,submit_ms,total_ms,rss_kb`), because
  CPU and GPU rows previously carried the same iteration number. The existing local CSVs in the local probe evidence directory of AP 4K-05 outside the
  repository still have the old format (single-device runs) — their values
  remain valid, the format is documented in the tool.
- **Usage rules (`main.rs`):** `--device both` requires `--check` and vice versa; otherwise a
  usage error with exit 2 — no more silent success without an output file. `method rcas` still
  requires `--out-w`/`--out-h` equal to the input size.
- **`rawio.rs`:** the error text now names `--in-w`/`--in-h` (instead of `--width`/`--height`);
  PPM headers with huge dimensions or without image data are rejected cleanly with checked
  arithmetic (previously an underflow in the length message and u32 overflow in `w*h*3`/`w*h*4`
  were possible). Regression tests for malformed headers.
- **RCAS summation order (limit, deliberately no code change):** the official code computes
  `(lobe*b + lobe*d + lobe*h + lobe*f + e) * rcpL` (`ffx_fsr1.h`, lines 766–768 of the F variant),
  the port `(lobe*(b+d+h+f) + e) * rcpL` — mathematically equal, but floating-point addition is
  not associative: **deviations from the official shader in the last ulp are possible.** The
  internal CPU↔GPU cross-check is not affected (both ports use the same factored form); a
  pixel-wise comparison against the official shader was not performed.
- **Bench iteration 0 contains upload GPU time (precision, no re-measurement needed):** the
  upload is submitted once before the loop; the completion wait of iteration 0 (the first
  iteration, 0-based like the CSV column `iteration`) can still include it — "without upload"
  holds strictly from iteration 1 (the second iteration). Directly visible in the spot check (fsr1
  720p→4K: iteration 0 = 3.673 ms, iteration 1 = 1.848 ms); the medians over 30 iterations are
  practically unaffected (spot check 1.616 ms vs published 1.615 ms; EASU 1.052 vs 1.055 ms). No
  measurements were retroactively beautified.
- **`edge_mask` (limit, deliberately no change):** the circular offset in `fsr1_compare.py`
  creates artificial 1-px border edges; negligible at 4K. Not "fixed" so the published metrics do
  not change unclearly — documented here as a limit.
- **CRLF PPM:** not part of the contract (the dump format writes `\n`); no extension.
- **Test tooling:** `ResourceWarning: unclosed file` in `test_fsr1_compare.py` fixed (context
  manager); the suite now also runs cleanly with `-W error::ResourceWarning`.
