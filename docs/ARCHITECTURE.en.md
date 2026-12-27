# Architecture of Terra Renovata

[Deutsch](ARCHITECTURE.md) · **English**

```
 your copy of the game                         this repository (hand-written)
 ─────────────────────                         ──────────────────────────────
 S3.EXE, ir50_32.dll ──► tools/lift ──► s3/lifted/*  (generated locally, git-ignored)
                                              │
                                              ▼  calls into
                              s4/x86  s4/x87     CPU state, memory, MMX, software FPU
                                              │
                                              ▼  imports resolved by
                                  s4/host        Windows, DirectDraw, GDI, sound, DirectPlay
                                              │
                                              ▼
                                  s3/play        window, input, audio output
```

The runtime and the host were first written for The Settlers IV, hence the `s4/` paths and some examples below.

The idea: do not rewrite the game from what it appears to do; translate what it *is*, check the
translation mechanically, and only then replace parts with readable code where that pays off.

## 1. The lifter (`tools/lift`)

Input: a PE file (executable or DLL). It decodes the code with the `iced-x86` decoder, discovers
functions (exports, entry point, relocations, direct calls, code addresses in data, jump-table targets,
optional Ghidra list), builds each function's control-flow graph and writes one Rust function per
original function:

```rust
pub fn f_18c2be80(c: &mut Cpu) {
    let (mut eax, mut ecx, /* … */) = /* registers from c */;
    let mut fl = Fl::default();
    let mut pc = 0x18c2be80;
    loop { match pc {
        0x18c2be80 => { /* instruction by instruction, flags exact */ … pc = 0x18c2bea3; continue; }
        …
    } }
}
```

Registers and flags are locals; memory, the stack and the FPU go through the runtime. Things that needed
special care, each with its own notes in [`s4/docs/lift.md`](../s4/docs/lift.en.md):

- **Jump tables** (over-wide tables decode garbage past their end; harmless, the real entries are exact).
- **Structured exceptions** (MSVC `__try`/C++ `throw`): functions with exception frames run under
  `catch_unwind`; the runtime raises a `GuestJump` carrying the target address; catch continuations
  are discovered as extra block starts.
- **`setjmp`/`longjmp`**: callers of `_setjmp3` get a re-entry block after the call.
- **Overlapping decodings**: a block that falls into code another instruction stream already decoded
  continues there (needed by a `memcpy` jump table).
- Segment registers are not modelled (flat memory); pushes of them use the Win32 user selectors.
- Instructions the game never executes (privileged ones, port I/O) become traps that fire only if run.

Calls from lifted code first try the lifted dispatchers (one per module) and then the host's shim table.

## 2. The runtime (`s4/x86`, `s4/x87`)

- `Mem`: a flat 32-bit address space inside one reserved 4 GiB host region; every module is mapped at
  its preferred base, as Windows would.
- `alu`: integer operations with every flag exact (the instruction tests compare all defined flags).
- `Fpu`: the x87 register stack with TOP, tags, status/control words and exception flags; MMX registers
  alias the same storage as on hardware. Arithmetic is done in software (`s4/x87`): 64-bit significand,
  every rounding and precision mode, correctly rounded transcendental functions. The game changes
  the control word at run time (a graphics call leaves rounding toward zero), so this is not optional.
- `string`: `rep movs/stos/cmps/scas` with the direction flag; `mmx`: packed integer instructions.
- `cpuid` reports an MMX-capable Pentium (the game refuses to start without MMX).

## 3. The host (`s4/host`)

Imports of the translated modules are bound to *shims*: Rust functions at magic addresses
(`0xfe000000 + 16·n`) that read their arguments from the guest stack and honour stdcall/cdecl.

| Area | Notes |
|---|---|
| `kernel32` | files (mapped to host paths, case-insensitively), heap, virtual memory, threads, events, mutexes (owned, recursive), critical sections, TLS, time (one clock for all threads), `GetLocalTime` in the host's time zone |
| threads | each guest thread is a host thread with its own CPU state; `CREATE_SUSPENDED` waits for `ResumeThread` |
| `user32`, `gdi32` | window and message queue, cursors (decoded from the game's resources), GDI bitmaps and text |
| text | GDI text through `ab_glyph` and Liberation Sans (Arial's metric-compatible stand-in); see [host.md](../s4/docs/host.en.md) |
| `ddraw` | DirectDraw surfaces live in guest memory; `Blt` has `memmove` semantics; primary-surface updates are published to the front end |
| `winsock` | Winsock over host sockets, including Windows' rule that a UDP socket bound to an address still receives broadcasts, and `gethostbyname` of the machine's own name |
| Miles (`miles.rs`) | the sound system's API as the game uses it: WAV/IMA-ADPCM samples, MP3 music streams (decoded with `symphonia`), double-buffered samples (for video), end-of-sample/buffer callbacks, a mixer thread whose output goes to the front end's SDL audio stream |
| Video codec | the game's own Indeo codec `ir50_32.dll` is translated like the executable; the host only supplies its imports |
| SEH / `longjmp` | `seh.rs` and the lifter's support, see above |

## 4. The front end (`s3/play`)

SDL3 does the platform work: window (resizable; the game's screen is drawn through an SDL renderer with
a logical size equal to the game's screen mode, letterboxed, with pixel-art scaling), events, cursors
(the images the game selects, as SDL colour cursors), text input and the audio device. The program
turns SDL events into the `WM_*` messages the game's message loop reads (mouse buttons, wheel, keys and
characters; losing focus releases held buttons), and the game's mixer thread plays into an SDL audio
stream (`audio.rs`), which also paces it: the stream is kept about 40 ms full so a click is heard when it
happens. SDL's automatic mouse capture keeps drags working outside the window.

The game moves the cursor itself while the right button is held (the camera drag puts the cursor at the
screen centre every step and reads how far it was moved), which a desktop pointer cannot do. The front
end applies real pointer motion relative to the last warp target, and when the button is released it
moves the real pointer to where the game's cursor is (`SDL_WarpMouseInWindow`; on Wayland SDL emulates
the warp through pointer constraints). A placeholder frame is drawn until the game produces one
(Wayland maps a window only after its first buffer).

Because everything platform-specific in the front end is SDL, a port to another operating system only has
to port the host layer (`s4/host`: address-space reservation, file paths, sockets, threads).

### The presentation boundary

Guest and picture output are separated by a fixed boundary: the guest publishes its picture as
`s4_host::present::Frame` — RGBA8, `w * h * 4` bytes — with the texts on it and the scene number
through `s4_host::present` (`s4/host/src/present.rs`). Everything that turns that into window pixels
lives in the front end: the renderer choice and creation (`s3/play/src/renderer.rs`), scaling and
letterbox (`Scale`), the drawing in `s3/play/src/main.rs` and the mouse-coordinate conversion there.
Game logic, guest coordinates and savegames never see this side; a later backend swap replaces the
SDL calls behind this boundary, not the contract.

The renderer is explicitly selectable: `s3play --renderer auto|opengl|vulkan|gpu|software` (variable
`S4_RENDERER`, likewise in the launcher under "Advanced"; `gpu` is the SDL_GPU renderer, AP 3.5). Precedence is `--renderer` >
`S4_RENDERER` > `SDL_RENDER_DRIVER` > SDL default. `auto` is the default and passes no name to SDL —
then `SDL_RENDER_DRIVER` and afterwards SDL's own order decide exactly as before. A forced choice
beats `SDL_RENDER_DRIVER`, because SDL reads that variable only when no name is passed. If a forced
renderer cannot be created, the program ends with a bilingual message and exit code 1 instead of
silently falling back to another backend; the renderer actually active is logged with
`SDL_GetRendererName`. After a real creation or draw failure of `auto`, the finite fallback chain
opengl → vulkan → gpu → software follows (AP 3.5: `gpu` between vulkan and software, mirroring SDL's
own driver order; software stays the last reference path), each entry at most once, with a bilingual
warning. SDL still owns surface and swapchain; an own Vulkan path is not part of this
boundary.

The state of the boundary can be inspected: `s3play --renderer list` (also `S4_RENDERER=list`) shows
the available SDL render drivers and exits before window or game folder are set up (like
`--display list`, language-independent; the driver list is static in SDL, so it works headless too).
`S4_RENDERER_TRACE=1` logs the output state at start-up and at every window/display event (debug
output, English): active name, available drivers, real output size in pixels
(`SDL_GetRenderOutputSize`), current output size, logical presentation, VSync, maximum texture size,
the natively supported texture formats and the output colorspace; for Vulkan additionally through the
SDL properties and a read-only `vkGetPhysicalDeviceProperties` query (reached through SDL's own Vulkan
loader, `SDL_Vulkan_GetVkGetInstanceProcAddr`): device name, type, vendor/device ID, driver and API
version, graphics/present queue family, swapchain image count and whether a surface exists; for the
SDL_GPU renderer (`gpu`) additionally through SDL's GPU API (renderer property
`SDL.renderer.gpu.device`, `SDL_GetGPUDeviceDriver`, `SDL_GetGPUDeviceProperties`): backend driver,
device name, driver name, version and info (AP 3.5). Raw
pointers (instance, device, surface) never appear in these logs.

**Texture format contract.** The guest publishes byte-wise RGBA8 — every pixel the bytes R, G, B, A in
that memory order, the fourth byte is 255 (`s4/host/src/ddraw.rs`). The front end uploads those bytes
unchanged into a streaming texture whose format it chooses per renderer from that renderer's native
format list (`renderer::select_frame_format`, AP 3.5): when the preferred format is listed natively —
on little-endian hosts ABGR8888, whose 32-bit value lies in memory as R, G, B, A, exactly the guest's
byte sequence including alpha —, it is chosen (native on Vulkan and thus without the previous
per-upload conversion; XBGR8888 is not native there). Otherwise the contractual fallback `FRAME_FORMAT`
XBGR8888 stays (memory order R, G, B, X, fourth byte unused). The similarly named RGBA8888 would lie in memory as A, B, G, R and
swap the channels; unit tests secure the memory order, the selection against synthetic format lists
and the format acceptance. If the chosen format is not native (software lists neither), the program
reports that bilingually instead of letting the deviation pass silently: SDL does not fail, but
substitutes a "closest" native format and converts on every upload (SDL_render.c, `GetClosestSupportedFormat`; the
conversion is mask-based, so colours stay correct — checked with an external read-back probe on
Vulkan, OpenGL, SDL_GPU and software, see `EVIDENZREGISTER.en.md`, `S3-RENDERER-INFO` and
`S3-RENDERER-GPU`). The texture explicitly gets `SDL_BLENDMODE_NONE` (checked): an alpha-carrying
format like ABGR8888 would otherwise default to BLEND, the previous XBGR8888 to NONE — identical with
the guest alpha 255, and NONE keeps the rendering bit-exact regardless of the format choice. Not to be confused with
SDL's internal swapchain choice: the Vulkan backend itself prefers `VK_FORMAT_B8G8R8A8_UNORM` with
`VK_COLORSPACE_SRGB_NONLINEAR_KHR` for SDR — a different layer than the texture the front end creates.

**Surface, swapchain, resize and monitor changes.** SDL owns window, surface and swapchain; the front
end owns only the streaming texture. SDL's Vulkan renderer sets `recreateSwapchain` internally on
`SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED` and rebuilds the swapchain at the next present
(SDL_render_vulkan.c, `VULKAN_WindowEvent`); the front end redraws on resize and expose (`redraw`)
and sets the logical presentation anew when the guest picture size changes. A monitor change
(`SDL_EVENT_WINDOW_DISPLAY_CHANGED`) follows the refresh rate of the new monitor (`follow_refresh`).
Under `S4_RENDERER_TRACE=1` the new output state is logged at these events (window and output size,
logical presentation, display mode; for Vulkan swapchain image count and surface).

**Error policy and controlled fallback (AP 3.4).** Drawing evaluates the relevant SDL return
values (`SDL_UpdateTexture`, `SDL_RenderClear`, `SDL_RenderTexture`, `SDL_RenderPresent`, texture
creation): a failure counts as a consecutive draw error (`FailureGuard`, limit 5); the first
report of a streak appears bilingually, every failure under `S4_RENDERER_TRACE=1`, and runtime
errors no longer escalate as `assert`/`panic`. A forced renderer ends at the limit with a clear
bilingual message and exit code 1 — never a silent fallback (AP 3.2 is preserved). With `auto`,
a real creation or present error triggers a controlled switch through the finite chain
`opengl → vulkan → software` (`FALLBACK_ORDER`): each entry at most once, no recursion, bilingual
warning and logging of the new active renderer; the first `auto` attempt stays NULL so the
successful default path is unchanged, and mere format hints never switch. When the chain is
exhausted, the program ends with exit code 1. After a successful switch a redraw is requested
(`redraw = true`), so that even an idle guest does not have to wait for the next frame or window
event (review follow-up to AP 3.4). The policy is unit-tested as pure functions
(`next_fallback`, `choice_of_name`, `mark_tried`, `FailureGuard`). The test hook
`S4_RENDERER_INJECT_PRESENT_FAIL=n|a-b` injects present failures for checking; injected failures
are marked as injection in messages and never as observed errors (device lost / outdated
swapchain were not observed on the reference system).

**Cleanup/recreation boundary (AP 3.4).** The destruction order is texture → cursor → renderer →
window (a texture belongs to its renderer, a renderer to its window). The pure state machine
`Holdings` (`renderer.rs`) guards the state transitions of the presentation resources: forbidden
transitions (double operation, wrong order, child without parent) are refused as errors, and the
creation sites in `App` make a refused transition loud with `expect` (unit-tested including
repeated cycles and the fallback cycle). The SDL pointers remain mirrored in `App`; the cursor is
protected separately by its null check. `App` routes the destructions of texture and renderer
through `Holdings` (`destroy_texture`, `destroy_renderer`, `shutdown`, `Drop`; a repeated destroy
is a no-op there). The main loop breaks with the guest's exit code, calls
`drop(app)` on the window thread and only then ends the process; the error exits also clean up
in order first. A controlled renderer switch rebuilds texture and renderer on the same window
(the window stays); under `S4_RENDERER_TRACE=1` create/destroy log the boundary in the flow.

**Frame pacing (AP 3.4).** The result of `SDL_SetRenderVSync` is checked, and under
`S4_RENDERER_TRACE=1` the actually read state is logged (`vsync wanted=… setter_ok=… readback=…`
from `SDL_GetRenderVSync`). The previous default behaviour is preserved: VSync on by default,
`S4_VSYNC=0` does not call the setter (SDL's default applies). The front end's waiting behaviour:
the main loop waits with `SDL_WaitEventTimeout` up to 4 ms when no new frame is pending, else
0 ms; only the newest guest frame is drawn (`present::newer_than`, newest-frame-only — no
unbounded front-end queue), and an unchanged picture only on `redraw`. The swapchain depth is
reported by SDL (on the reference system Vulkan: 5 images — an observation). Measurement
comparisons exist since AP 3.6 (`S3-RENDERER-ACCEPT` in `EVIDENZREGISTER.en.md`): vulkan and gpu
pace at VSync on to ≈13.33 ms @74.99 Hz (median of the total time, readback=1); software VSync is
not active on the reference system (setter ok, readback 0) and is excluded from the pacing
evaluation; opengl reports readback=1 but does not visibly block in present in the probe —
reported only as a probe-specific observation under Wayland. The bench numbers measure CPU-side
SDL call times, not GPU completion; VSync off and on were measured separately, never mixed.

**Vulkan validation (AP 3.4, opt-in).** `S4_RENDERER_VALIDATE=1` sets
`VK_INSTANCE_LAYERS=VK_LAYER_KHRONOS_validation` before `SDL_Init` — on the main thread, before
any other thread exists; the Rust 2024 safety argument is documented in
`renderer::validation_env_setup` — so the loader enables the layer when SDL creates the Vulkan
instance inside `SDL_CreateRenderer`. Only when the renderer choice is `auto`/`vulkan` and the
variable is not already set by the user: an existing user setting takes precedence and is never
overwritten. After `SDL_Init` a read-only loader call (`vkEnumerateInstanceLayerProperties`
through SDL's own loader, no instance) checks the layer's presence; a missing layer is reported
bilingually ("no validation takes place") — validation is never claimed without the layer. The
query retries `VK_INCOMPLETE` in a bounded way with the updated count (policy `layer_query_step`);
any other query failure (loader not loadable, entry point missing, VkResult error) is reported as
"presence not checkable" and never misread as "layer missing".
External validation procedure: install the validation layer package or point `VK_LAYER_PATH` at
a directory with manifest and library, then run `S4_RENDERER_VALIDATE=1 s3play --renderer vulkan`
(or set `VK_INSTANCE_LAYERS` directly). Limit: SDL registers no debug callback, so validation
messages do not appear in the log; layer activity is provable through the loader log
(`VK_LOADER_DEBUG=layer`), not through messages. The project integration exists as an opt-in; a
layer run with an installed layer was possible on the reference system without a system package
only via an external `VK_LAYER_PATH`.

**Limits of device selection in SDL.** SDL offers no portable adapter selector:
`VULKAN_FindPhysicalDevice` (SDL_render_vulkan.c) takes the first device in `vkEnumeratePhysicalDevices`
order that has graphics and present queues plus the swapchain extension ("first suitable"). A generic
`--gpu` selection is therefore not pretended. `MESA_VK_DEVICE_SELECT` (respectively the layer
`VK_LAYER_MESA_device_select`) is a Mesa-specific tool hint for device choice under Mesa, not a
project feature and ineffective on other drivers. An own wgpu swapchain is not part of this package.

## 5. File formats

The program needs a few of the game's file formats itself (WAV sound for the Miles shim, PNG for
screenshots). They come from `s4/formats-clean`, a self-contained crate (with its own specification, vectors and process records) written
in a clean-room process (specification plus test vectors, no access to the game's code or data).

The program for The Settlers IV and the hand-written ports of single engine DLLs that came before it are not in the tree.
The game runs entirely on the translated code, which is generated locally from your copy of the game, as in other
static-recompilation projects. `s4/difftest` remains as the differential-test harness for the runtime.
