# Running and debugging

[Deutsch](RUNNING.md) · **English**

How to start the game, its options and its controls are in [s3/README.md](../s3/README.en.md); `s3play --help` lists every
option. This page collects the switches of the host layer and the front end that help with debugging. They were written for
The Settlers IV by the original project, and not each of them has been tried with The Settlers III.

## Environment switches

All optional; for debugging and for the scripted tests.

| Variable | Effect |
|---|---|
| `S4_NO_AUDIO=1` | Mix but do not play (the mixer keeps time on the clock) |
| `S4_AUDIO_DUMP=file` | Write the mixer output (raw S16 stereo at the mixer rate) to a file instead of the sound device |
| `SDL_VIDEODRIVER=wayland\|x11`, `SDL_AUDIODRIVER=…` | SDL's own switches for the window system and the sound system |
| `S4_TITLE=text` | Window title (to tell two instances apart) |
| `S4_VSYNC=0` | Do not wait for the display when presenting (default: vsync on) |
| `S4_FONT=path.ttf` | TrueType font for GDI text (default: Liberation Sans, then DejaVu) |
| `S4_FPS=1` | Print frame statistics every second |
| `S4_AUTOCLICK="x,y@t[:l\|r\|m];…"` | Click at game coordinates x,y at time t seconds |
| `S4_AUTOKEY="vk@t;…"` | Press a virtual key at time t (held 1.5 s; letters and digits also send a character) |
| `S4_AUTODRAG="x0,y0,x1,y1@t[:l\|r]"` | Press at x0,y0 and drag to x1,y1 over 2 s |
| `S4_FRAME_DUMP=file` + `S4_FRAME_AT=t` | Save the game's frame as a PPM at time t |
| `S4_CURSOR_DUMP=dir` | Save every decoded cursor as an image |
| `S4_HOST_TRACE=1` | Log every call the game makes to the host (very verbose) |
| `S4_INPUT_TRACE=1` | Log SDL events, game cursor positions and cursor warps |
| `S4_WIN_TRACE=1`, `S4_MSG_TRACE=1` | Log window and message activity |
| `S4_JUMP_TRACE=1` | Log non-local jumps (exceptions, `longjmp`) |
| `S4_FPU_CW=hex` | Initial x87 control word of every thread |
| `S4_GIL=1` | Run one guest thread at a time, switching only at host calls |
| `S4_ZERO_HEAP=1` | Zero recycled heap blocks (to test for reads of uninitialised memory) |
| `S4_STDOUT=1` | Show what the game writes to standard output |

More switches, for DirectPlay, the registry, MCI and `--hd`, are at the end of [s3/README.md](../s3/README.en.md).
