# Testing and verification

[Deutsch](TESTING.md) · **English**

Nothing here proves the port "perfect"; each layer has a check that would have caught the bugs found
so far, and the places where checks are weaker are listed at the end.

## 1. Instruction conformance (`tools/test_x86.sh`)

For every distinct instruction *form* that occurs in the translated modules (operation,
operand and addressing shape, immediate class), the test runs the instruction on the processor (under
Wine, 32-bit) and as translated Rust, from the same random registers, flags, memory and x87 state, and
requires equal registers, defined flags, memory window and x87 state (registers, tags, TOP, condition
codes, exception flags).

The original project ran it with The Settlers IV (about 7,000 forms, hundreds of thousands of runs per pass). In Terra Renovata
the cases come from `S3.EXE` and `ir50_32.dll`; **that has not been run yet**.

```sh
S3_GAME=/path/to/the/s3/game tools/test_x86.sh   # another game folder than extracted/s3
tools/test_x86.sh                      # regenerate cases from the game's modules if missing, then run
S4_X86_ITERS=200 tools/test_x86.sh     # more runs per form
S4_X86_ONLY=fsub tools/test_x86.sh     # one mnemonic
REGEN=1 tools/test_x86.sh              # regenerate the cases
```

Excluded on purpose (see [`s4/docs/lift.md`](../s4/docs/lift.en.md)): flags the manuals call undefined,
divide errors, x87 values outside the normal range, forms that do not occur in the game.

**Coverage is per module.** Modules added later bring new forms: in The Settlers IV, translating `binkw32.dll` introduced `fsin`, `fcos`, `fpatan` and others the game
itself never executes, and a bug in them (below) went unnoticed until the sound was wrong. To check
another module: `target/release/lift cases s4/x86test/src/cases.rs <module.dll>`, then run with
`S4_X86_FROM`/`S4_X86_TO` around the segment-register push/pop forms, which crash the native side by
design. On `binkw32.dll` the remaining differences are `fprem`/`fprem1`/`fptan`/`fscale`/`fyl2x`/`f2xm1`
on invalid arguments, `fstp m80` of some special values, the memory image written by `fnsave`/`fnstenv`
and the selector values pushed by `push cs/ds/es`.

## 2. The software x87 (`s4/x87`)

`cargo test -p s4-x87` plus `s4/x87/tests/x87.rs` compare against the hardware FPU for arithmetic in all
rounding and precision modes. The transcendental functions are correctly rounded and agree with
hardware to within an ulp or two over their normal ranges (hardware results differ between CPU makers
in the last bit; near zero crossings of `fsin`/`fcos` the hardware loses relative precision because its
internal π is only 66 bits, so those differ more in relative terms, below 1e-15 absolute).
A regression test covers the argument-reduction bug that corrupted Bink's audio.

## 3. Function level and whole frame

- `s4/difftest`: the differential-test harness (loads the original DLLs under Wine and compares translated
  functions with them on random inputs).
- `s4/formats-clean`: its own test suite (`cargo test` inside that directory): specification vectors for every
  format, plus the review and differential-fuzzing record in its `REVIEW.md`.

## 4. The Settlers III

These need no game files, except that the `s3-play` tests need the translated code to be there (`tools/lift_s3.sh`):

```sh
cargo test --release -p s3-play            # front end: display, input, slot names, graphics
cargo test --release -p s4-x87 --lib
cargo test --release -p s4-formats-clean
cargo test -p fsr1probe                     # FSR 1 prototype: CPU reference, patterns, WGSL validation (AP 4K-05)
python3 tools/hd/test_packs.py                              # graphics packs incl. factor 2/3 and Blender export (needs Pillow)
python3 tools/renderer-probe/test_analyze_game.py           # measurement-CSV analyzer (synthetic rows)
python3 tools/renderer-probe/test_fsr1_compare.py           # FSR comparison tool: metrics, IO, sheets (AP 4K-05)
python3 s3/launcher/tests/test_kern.py                      # launcher
bash s3/launcher/tests/oberflaechentest.sh                  # launcher window, on a private display
```

CI runs all but the `s3-play` and launcher tests, and checks that everything compiles with placeholders for the translated code.
`S4_AUTOCLICK`, `S4_FRAME_DUMP` and `S4_AUDIO_DUMP` ([RUNNING.md](RUNNING.en.md)) script the game and capture its picture and
sound; `tools/headless.sh` runs it on a private display.

**Graphics packs (AP 4K-02/04):** `tools/hd/test_packs.py` checks with synthetic pictures and an upscaler stand-in, among other
things, the pack headers (`S3HD0001` with factor 2 bit-compatible, `S3HD0002` with the little-endian factor field), the image
dimensions per factor, clear errors on invalid factors, wrong upscaler size and an existing pack of another factor, repeatability,
and the Blender export (`blender_pack.py`): anchor math `crop // factor - anchor`, clothes channels, plan error cases and the file
check. The fallback chain of partial packs is tested in `s3/play/src/hdpack.rs` (`a_partial_pack_falls_back_per_graphic`).

**Renderer probe (AP 3.6, extended in AP 4K-01):** `tools/renderer-probe/run.sh [result-dir]` builds the probe tool against the system SDL3 and runs the
synthetic image-comparison and runtime matrix on the real display session (one process per case, bounded by `timeout`, cleaned
environment; results by default in a local probe evidence directory outside the repository and not committed). `python3 tools/renderer-probe/analyze.py <result-dir>`
compares the backends (exact equality vs. documented sampling rounding differences) and computes the bench statistics
(median/p95/p99, outliers) separately for VSync off and on. AP 4K-01 added the `modes` mode (monitor-rate inventory), the bench
column `rss_kb` (memory) and a synthetic 2×/3×/4K section in `run.sh`. AP 4K-05 extended the `scale` mode by an optional input-file argument (raw RGBA, backward compatible) so SDL scaling and FSR can be compared on identical input. For real game runs, `s3play` writes a measurement CSV with
`S4_PERF_CSV=<file>`, evaluated by `python3 tools/renderer-probe/analyze_game.py <csv>` (tests:
`python3 tools/renderer-probe/test_analyze_game.py`). Requirements and limits (real surface for vulkan/gpu, readback ≠
physical monitor pixels, Xvfb/llvmpipe not a GPU proof) are in `tools/renderer-probe/README.en.md`; measurement conditions,
acceptance criteria and limits for the 2×/3×/4K comparisons in [messgrundlage-4k.en.md](messgrundlage-4k.en.md); the reference
measurement with all conditions and the acceptance matrix is documented in `EVIDENZREGISTER.en.md` (`S3-RENDERER-ACCEPT`).


**FSR 1 prototype (AP 4K-05, follow-up commit):** `cargo test -p fsr1probe` checks the CPU reference (constant formulas, bit-trick approximations, determinism, flat areas stay flat, quadrant geometry, RCAS sharpens edges, black stays black, roundtrip), the WGSL shaders (parse + validation through naga **without a GPU**), pattern/IO helpers with regression tests for tiny/portrait sizes and malformed PPM headers, and the CSV/usage rules (`device` column, `--device both` ↔ `--check`). In addition there are **GPU tests** (Fsr1 chain, RCAS-only with a not-black check, `set_sharpness`), which really run on an available adapter (reference system: Vega, RADV/Vulkan) and otherwise skip with a note — `cargo test` thus stays green on GPU-less machines too. The **performance** proofs (4K CPU↔GPU cross-check, `--bench N`) still run through the CLI (`fsr1probe run ... --device both --check`, `--bench N`); conditions and results are in the evidence register (S4-4K-05) and in [fsr1-prototype.en.md](fsr1-prototype.en.md) section 7. `python3 tools/renderer-probe/test_fsr1_compare.py` checks the comparison tool (metrics against hand-computed values, PPM/raw IO, box derivation, contact-sheet layout) without a GPU and has been running cleanly with `-W error::ResourceWarning` since the follow-up commit. **AP 4K-06 (overall acceptance):** All named suites were repeated on the final state (`101232f`) — `cargo test -p s3-play -p s4-host --target x86_64-unknown-linux-gnu --offline` (137/137 + 17/17), `cargo test -p fsr1probe … -- --test-threads=1` (31/31, thereof 3 real GPU tests on the Vega), `tools/hd/test_packs.py` (36/36), `tools/renderer-probe/test_analyze_game.py` (6/6), `tools/renderer-probe/test_fsr1_compare.py` (18/18, also with `-W error::ResourceWarning`), `s3/launcher/tests/test_kern.py` (43/43). Environment note: In this sandbox, Python tests without a clean environment (`env -u LD_LIBRARY_PATH -u LD_LIBRARY_PATH_ORIG PATH=/usr/bin:/bin /usr/bin/python3`) and fork start method show environment-caused errors (`sys.executable` points to the Vibe AppImage; forkserver blocked) — repo code unchanged, details in `EVIDENZREGISTER.md` S4-4K-06.

## What is not covered

- Only parts of the game have been *played*; there is no whole-game replay comparison against the original.
- LAN between two real machines, other CPU architectures and operating systems.
