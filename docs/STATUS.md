# Status

Last updated 2026-12-27. This page is about Terra Renovata, that is The Settlers III. What works for players is in the table of the
[README](../README.md#status), the evidence behind it in [EVIDENZREGISTER.md](../EVIDENZREGISTER.md) (German), the plan in
[ROADMAP.md](../ROADMAP.md) (German).

## Not in this repository any more

The program for The Settlers IV, its launcher, its generated crates and its build and test scripts were removed. The shared
code under `s4/` stays, because `s3play` runs on it. For The Settlers IV use the original project,
[rengare/s4-native](https://github.com/rengare/s4-native).

## Traps worth knowing (found by the original project with The Settlers IV)

| Problem | Cause |
|---|---|
| Intermittent crash entering a multiplayer match | `setjmp`/`longjmp` in the compression library; the lifter now supports it |
| Crash when saving | A jump table decoded over real code; blocks now fall through into already-decoded code |
| LAN discovery found nothing | Windows delivers broadcasts to a UDP socket bound to a unicast address, Linux does not |
| Camera jumped on right-drag | The game warps the cursor each step and reads the offset; the front end now emulates that |
| Terrain smeared while scrolling | Overlapping `Blt` on one surface copied forward instead of like `memmove` |
| Lag and late click sounds | The mixer blocked on a 64 KB pipe while holding its lock |
| Video silent, then distorted | Bink restarts audio if `AIL_sample_buffer_info` returns nonzero; then a carry bug in the 256-bit arithmetic behind `fsin`/`fcos`/`fpatan` corrupted the FFT tables |
| Save times two hours off | `GetLocalTime` returned UTC |

## Known differences from the original

- **x87 transcendental results** are correctly rounded; CPU makers' hardware differs from that in the last bit now and then.
- **Text** is drawn by the host, not by Windows. Which fonts it uses is in [LEGAL.md](LEGAL.md#third-party-material).
- The game's writable files live in the game directory (as in the original).

## Open

- The instruction conformance test (`tools/test_x86.sh`) now takes its cases from The Settlers III, but has not been run with
  it yet; see [TESTING.md](TESTING.md).
- Whole-game comparison with the original.

Notes on the lifter and the host layer: [`s4/docs/lift.md`](../s4/docs/lift.md), [`s4/docs/host.md`](../s4/docs/host.md).
