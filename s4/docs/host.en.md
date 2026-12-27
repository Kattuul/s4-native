# The native host (`s4-host`)

[Deutsch](host.md) · **English**

`s4-host` runs the lifted modules (`s4/docs/lift.md`) natively, on a Unix-like host, with no Wine
and no original code: a 4 GiB guest address space (lazy `mmap`), the PE images mapped at their
preferred bases, imports bound to the lifted modules' exports or to Rust implementations
("shims"), guest threads as host threads (own `Cpu`, shared memory).

The host was written for The Settlers IV by the original project. That game's program (`s4play`) is no longer in this
repository; `s3play` runs on the same host. How to build and run it is in [s3/README.md](../../s3/README.en.md), the debugging
switches are in [docs/RUNNING.md](../../docs/RUNNING.en.md). Where this page names modules such as GfxEngine, RTComp or Bink, it
records what was learned with The Settlers IV.

## What is implemented (`s4/host/src`)
| module | |
|---|---|
| `lib.rs` | loader, import linking (`World::load_game`), shim registry, `GetProcAddress`/`LoadLibrary` tables |
| `kernel32.rs`, `fs.rs` | files (case-insensitive; the guest sees the game directory as `C:\S3`, by default `C:\S4`), heap, threads, events, critical sections, TLS, time, locales, console stubs |
| `user32.rs` | windows, message queue, input state, `wsprintf`; the front end posts messages with `post_message` |
| `cursor.rs` | the game's mouse cursors, decoded from its resources and shown by the front end |
| `gdi.rs`, `text.rs`, `sharptext.rs` | bitmaps/DCs, `GetPixel`/`BitBlt`, text with a system font (not the original's GDI glyphs), a larger copy of the texts for `--hd` |
| `ddraw.rs`, `ddraw/d3d.rs` | DirectDraw 7 (and v1 `DirectDrawCreate`): system-memory surfaces in guest memory, Lock/Blt/Flip; Direct3D 7 through `s4-gpu`, written for The Settlers IV (`S4_D3D=0` turns it off) |
| `dinput.rs` | DirectInput mouse and keyboard |
| `dsound.rs`, `miles.rs`, `cdaudio.rs` | DirectSound and Miles (`mss32`) with a mixer of their own; the CD music from the GOG `Music/TrackNN.ogg` files |
| `avi.rs` | movies and briefing voice-overs through MCI; the video is decoded by the game's lifted `ir50_32.dll` |
| `winsock.rs` | Winsock on BSD sockets (LAN) |
| `dplay.rs` | DirectPlay 4 over the local network |
| `seh.rs` | `RaiseException`/`RtlUnwind`; C++ exceptions work through the lifted MSVCRT `__CxxFrameHandler`, catch continuations are `GuestJump` panics caught by the owning lifted function |
| `registry.rs` | a small registry kept in `registry.txt`, used for The Settlers III |
| `system.rs`, `compat.rs`, `handles.rs`, `audio.rs` | winmm timers, version, oleaut32, shell32 and further calls the games need |
| `present.rs` | the last primary-surface image for the window front end |

## Known deviations / open
* GDI text uses a host font, so text is where the pixels differ from the original's on purpose. Which fonts are used is in
  [docs/LEGAL.md](../../docs/LEGAL.en.md#third-party-material).
* x87 transcendental results are correctly rounded; CPU makers' hardware differs from that in the last bit now and then.
* The game's writable files live in the game directory (as in the original).
* The lifter treats code addresses it cannot see (function pointers in data, catch continuations) heuristically;
  a missed one shows up as "nothing lifted at <address>" or an unowned `GuestJump` (see `S4_JUMP_TRACE`).
* kernel32 and the other system calls are re-implemented, so their edge cases are not proven equal to Windows.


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

## Non-local jumps (`setjmp`/`longjmp`)
A match crashed intermittently at the start with "a jump to 0x10003757 found no owner": RTComp uses `setjmp`/`longjmp`
(error handling around its file reads), and a `longjmp` is a non-local jump to the address after `call _setjmp3`. The lifter
treats functions that call `setjmp` (directly or through an import thunk) like SEH functions: wrapped in `catch_unwind`, with
the address after the call as a block that a `GuestJump` resumes.

## Winsock broadcasts
The Settlers IV binds its UDP sockets to its own address and expects broadcasts on them (Windows semantics); the host binds
such sockets to the wildcard address and reports the original address from `getsockname`. `gethostbyname` of the machine's own
name returns the address of the interface that routes out (UDP connect trick, nothing is sent).

## Over-wide jump tables and local time

- Saving crashed in `memcpy` (MSVCRT 0x7801024a): the jump table is over-wide, so the lifter's
  decode of its garbage entries overlapped the real code, and a block that fell into
  already-decoded code of another instruction stream ended in `panic!("fell off")`. The
  lifter now makes such a join a leader and emits `pc = next; continue` (all modules re-lifted).
- `GetLocalTime` and the file-time conversions returned UTC, so save times were two hours off.
  They now use the host's UTC offset (`GetTimeZoneInformation` bias too).

The lifter also handles `fnstenv`, `fldenv`, `fnsave` and `frstor` now (MSVCRT's trig and
`fmod` slow paths use them); they were the only real x87 gaps. The other `gaps.txt` entries
(`push es`, `pop es`, `les`, `cli`, ...) come from garbage decoded after over-wide jump tables.

## Audio check without a speaker

`S4_AUDIO_DUMP=file.pcm` writes the mixer's raw S16 stereo (paced by the clock) instead of
playing it (the front end now plays through SDL3). A 28 s run through menu music and match start gave non-silent audio
(RMS 1000-3300, peak about 21000 of 32767, no clipping). Not yet listened to by a person.

## Scrolling glitches (overlapping Blt) and right-drag

- The landscape scroll blits a surface onto itself with overlapping rectangles; `copy_rect`
  copied forward pixel by pixel, so each scroll step smeared the image (streaks, wrong tiles).
  It now reads the source rectangle first (memmove semantics). After the fix a scripted
  scroll looks like the original's.
- The game warps the cursor to the screen centre (`SetCursorPos(512, 384)`) on every step of
  a right-drag and reads the pointer's distance from it. The front end now applies real pointer
  motion relative to the last warp target (Wayland cannot warp the pointer), and drops that
  offset when all buttons are released. `S4_INPUT_TRACE` logs the warps.
- The audio thread no longer holds the mixer lock while writing to the sink (the pipe blocked,
  stalling the game thread's Miles calls: visible lag).

## Video (the original binkw32.dll, lifted)

The Settlers IV's `binkw32.dll` was lifted like the other modules; its `Bink*` imports bound to it. It needed, beyond the usual
shims: its window/GDI/waveOut imports (`audio.rs`; waveOut is refused, Bink then uses Miles),
real suspended threads (`CREATE_SUSPENDED` + `ResumeThread`, two worker threads per video),
recursive Windows mutexes with an owner, `WaitForMultipleObjects`, one clock shared by all
threads (`QueryPerformanceCounter`/`timeGetTime` used to be per thread), and the Miles
double-buffer API: `AIL_set_sample_type` (format), `load_sample_buffer`, `sample_buffer_ready`
(a free buffer or -1), `minimum_sample_buffer_size`, `register_EOB_callback`, sample user data.
Playback starts once both buffers are loaded (Bink never calls start). Pitfall: if
`AIL_sample_buffer_info` returns nonzero, Bink restarts its audio at every frame (silence).
Check without a speaker: `S4_AUDIO_DUMP`; `S4_MIX_TRACE=1` traces buffer loads and consumption.

Video sound was distorted because of an x87 bug, not the audio path: `Big::add` in `s4/x87`
(the 256-bit arithmetic behind the transcendental instructions) picked the larger operand
by comparing mantissa limbs from the wrong end, so `fsin`/`fcos`/`fpatan` argument reduction
was wrong just above multiples of pi/2. Bink builds its FFT twiddle tables with them.
Found by decoding the same video's audio with ffmpeg as a reference (a test oracle only) and
comparing sample by sample (`S4_BINK_DUMP=file` writes what Bink hands to Miles); after the
fix the output is bit-identical to ffmpeg's. `tools/test_x86.sh` only covers the instruction
forms of the game modules; to check another module (e.g. binkw32.dll) regenerate cases
(`lift cases s4/x86test/src/cases.rs <dll>`) and skip the segment-register push/pop forms
(`S4_X86_FROM`/`S4_X86_TO`): after the fix only fprem/fprem1/fptan/fscale/fyl2x/f2xm1 on
invalid arguments, fstp m80, fnsave/fnstenv images and the selector pushes differ.
