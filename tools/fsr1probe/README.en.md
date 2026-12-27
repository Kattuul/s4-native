# fsr1probe — offscreen FSR 1 prototype (AP 4K-05)

[Deutsch](README.md) · **English**

Small measurement tool for the FSR 1 prototype from work package 4K-05. It belongs to the tools,
not to the productive code: `s3play` and the presentation boundary remain unchanged. Design,
integration checks and measurement boundaries are in
[docs/fsr1-prototype.md](../../docs/fsr1-prototype.en.md), measurements in the evidence register
([EVIDENZREGISTER.en.md](../../EVIDENZREGISTER.en.md), entry S4-4K-05).

## What it does

- **CPU reference** (`src/fsr1.rs`): faithful port of the 32-bit variant of EASU and RCAS from the
  official AMD header `ffx_fsr1.h` (see below), including the bit-trick approximations.
- **WGSL GPU pass** (`src/fsr1_easu.wgsl`, `src/fsr1_rcas.wgsl`): the same algorithms as compute
  shaders, compiled at runtime by naga (via wgpu) — no external shader compiler needed. Runs
  offscreen on the real GPU (reference system: AMD Radeon RX Vega, RADV/Vulkan) with readback and
  timing that waits for real GPU completion (blocking `device.poll` per iteration).
- **Cross-check**: `--device both --check` compares CPU and GPU output pixel by pixel; on the
  reference system they agree within at most 1 LSB (hardware rounding of the rgba8unorm output) —
  this is the proof that port and gather semantics are correct.
- **Synthetic patterns** (`pattern`): `scale` (identical to `pattern_scale` from
  `tools/renderer-probe/probe.c`), `pixelart`, `text`, `edges`, `gradient` — deterministic,
  alpha 255.
- **Bench**: `--bench N` measures submit time and total time incl. GPU completion per iteration,
  optionally as CSV (`--csv`); RSS comes from /proc.
- **Tests**: `cargo test -p fsr1probe` contains CPU tests (reference, patterns incl. tiny/portrait
  edge cases, raw/PPM IO incl. malformed headers, CSV/usage rules) as well as GPU tests (Fsr1
  chain, RCAS-only, sharpness update), which really run on an available adapter and otherwise skip
  with a note.

## Usage

```sh
fsr1probe info                                    # list adapters, justify the choice (Vega not llvmpipe)
fsr1probe pattern <kind> <w> <h> <out.raw>         # kind: scale pixelart text edges gradient
fsr1probe run <input> <output> --in-w W --in-h H --out-w W --out-h H \
    [--method easu|rcas|fsr1] [--sharpness <stops>] [--device cpu|gpu|both] \
    [--bench N] [--csv <file>] [--check]
```

Input: raw RGBA8 (needs `--in-w`/`--in-h`) or PPM (P6, the `s3play` frame-dump format,
auto-detected). Output: always raw RGBA8. Diagnostic text is English (debug output, cf. AGENTS.md).
Exit codes: 0 ok, 1 error/check failed, 2 usage error.

Rules: `--device both` requires `--check` and vice versa (with `both` the outputs are compared in
memory and **no** output file is written — `both` without `--check` would be a silent success,
hence a usage error with exit 2). `method rcas` keeps the image size, so `--out-w`/`--out-h` must
then equal the input size. The CSV has the columns `device,iteration,submit_ms,total_ms,rss_kb`;
the `device` column distinguishes CPU and GPU rows, which share iteration numbers (CSVs existing
before this follow-up commit still have the old format without the `device` column).

Image comparisons (metrics, contact sheets) are done by
[tools/renderer-probe/fsr1_compare.py](../renderer-probe/fsr1_compare.py); this tool only produces
the upscaler outputs and timings.

## Source and license (binding)

The algorithm is a port of **AMD FidelityFX Super Resolution 1**:

- Official repository: <https://github.com/GPUOpen-Effects/FidelityFX-FSR>
- Revision: tag **v1.0.2**, commit **a21ffb8f6c13233ba336352bdff293894c706575** (2021-11-15);
  the shader version in the code is **v1.20210629** (`ffx_fsr1.h`).
- License: **MIT**, "Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved."
  (full text: [vendor/license.txt](vendor/license.txt)).
- The unmodified original files are kept for provenance in [vendor/](vendor/):
  `ffx_fsr1.h` (SHA-256 93c3922362ea7fc99cbcc698ca30c98de4f8c246d1fbb0b09e015ddef38ce3a5),
  `ffx_a.h` (SHA-256 f60e2722fcd13989523b9164d776ab382b3692791767f3bf8bb19967f763f3fb),
  `license.txt`. The MIT conditions (retain copyright and permission notice) are met by these
  files and the notices in the ported sources.

Port deviations from the official sample (all justified in docs/fsr1-prototype.md): RCAS loads
clamp at the image border (the sample uses raw `texelFetch` with undefined out-of-bounds reads),
`FSR_RCAS_DENOISE` is inactive exactly as in the sample, alpha is not processed (output alpha 255,
guest contract), the EASU gathers are evaluated on the CPU as equivalent 12-tap fetches with
clamp-to-edge (on the GPU real `textureGather` calls as in the sample).

## Boundaries

- Offscreen, without presentation: the timings measure the FSR pass (submit + GPU completion), not
  window upload/present — for that, `tools/renderer-probe/probe bench` exists. Strictly speaking,
  bench iteration 0 still contains the GPU time of the one-time upload before the loop; "without
  upload" holds from the second iteration on (details: [docs/fsr1-prototype.md](../../docs/fsr1-prototype.en.md), section 7).
- The CPU reference is single-threaded and only measures itself, not a productive integration.
- Readback is not the same as physical monitor pixels; no 4K monitor, no >75 Hz proof (details:
  docs/messgrundlage-4k.en.md).
- FSR 1 reconstructs edges from a lower-resolution input; it does not replace missing native
  details (e.g. native 3× Blender graphics) and is not automatically "better" — the image quality
  judgment remains with the maintainer (contact sheets under the local evidence path, not in the
  repository).
